---
id: RFC-008
title: Extended Gram Constructs as Opt-in Extensions
status: draft
created: 2026-12-08
adrs: []
---

# RFC-008: Extended Gram Constructs as Opt-in Extensions

## 1. Summary

Gram notation describes more than a property graph. A *pattern* is an identifier, labels and a record of properties, together with a sequence of member patterns. The number of members is its *arity*: a pattern with none is a node, and one with two members is a relationship. Gram also has *annotations*, which attach a record, and optionally an identifier and labels, to the pattern they precede (`@k(42) (b)` is `[{k: 42} | (b)]`; `@@me:Thinks @k(42) (b)` is `[me:Thinks {k: 42} | (b)]`). It has *gramdoc*, structured `/** ... */` documentation comments whose tags (`@property`, `@alias`, `@label`) describe the element that follows.

A property graph has nodes and relationships, each with properties, and nothing else. A construct can be loaded into one only if it is expressed as a node or a relationship. Cypher keeps a relationship's two ends in existence, so any link made from a real relationship stays intact; a property that holds another element's identifier is a string the database does not check.

This RFC describes how annotations, gramdoc and patterns of higher arity could load into and export from a Relate database as opt-in extensions to the strict loader. The strict subset stays the default. Each extension is switched on by name and reports what it accepted. Each maps a construct to nodes and relationships, so that the result is queryable and survives a round trip. Where a mapping needs a reference that Cypher cannot enforce, it is limited to one reserved property, checked on load and export.

## 2. Problem / Motivation

The strict loader accepts a gram file only if every construct has a direct Cypher counterpart. Annotations and pattern notation fall outside that rule and are rejected with a located error; the table in `docs/supported-gram.md` lists `@desc("x") (a)` as `construct.annotation`, with the advice to move the information into a property.

Files that use these constructs exist and are growing in number. `movies.ontology.gram` in the gram-ontology repository, a gram translation of the Neo4j ontology-graph-spec example, writes a uniqueness constraint as `@unique(title)` before the `Movie` definition. It documents every definition with a gramdoc comment:

```gram
/**
 * A person who acts in movies.
 *
 * @alias Actor
 * @property name The person's full name.
 */
(Person {
  name:: cypher`STRING!`
})
```

The ecosystem uses annotations to attach meaning from outside an element, so that the same element can carry different meanings in different contexts (a second annotation `[:French {...} | Person]` over the same `Person`). Two other situations make the same demand:

- **Documentation is data.** A description, aliases and per-property notes written in gramdoc are the human-readable layer of a graph. Loaded into Relate, they would be queryable beside the data they describe. Today a loader discards comments, so the description does not survive a load and export.
- **Authors write what gram allows.** A strict subset is the right default, but a user who needs an annotation has no path other than rewriting the file by hand, and the rewrite loses the annotation's meaning.

## 3. Goals

3.1. A file that uses annotations, gramdoc or pattern notation loads into a Relate database when the matching extension is on, and the loaded data can be queried with Cypher.

3.2. A graph loaded with an extension exports back to gram that reloads to an equal graph. Annotations and documentation come back as annotations and documentation, not as plain relationships.

3.3. Strict stays the default. With no extension on, the loader, the fixer and every diagnostic behave as they do now, and a file that needs an extension fails with a located error that names it.

3.4. Referential integrity is enforced by the database wherever the mapping allows it. Any reference the database cannot enforce is limited to one reserved property, which load and export check.

3.5. The reserved vocabulary (relationship types and property keys that the extensions write) is small, documented in one place, and rejected as user input when an extension is off.

## 4. Non-Goals

4.1. Validating what annotations and documentation mean. Whether `@unique(title)` is a legal constraint, or a documented property exists, is the business of a formal profile such as gram-ontology, not of the loader.

4.2. Creating Relate constraints, indexes or an ontology document from annotations. That is the later work of a formal profile.

4.3. Support for the whole gram language. Constructs with no mapping to nodes and relationships, such as ranges, measurements and nested maps in property values, stay rejected (the strictness rule).

4.4. Generating identifiers for anonymous elements. An extension may require an identifier; it does not mint one.

4.5. Named graphs and reloading. Annotations behave as elements of whatever graph space the load uses.

## 5. Proposed Approach (high-level)

### 5.1 Extensions on the one Relate profile

The Relate profile is the mapping from gram to Cypher: what is accepted and what each construct becomes. Extensions are named options on that profile. Each adds mappings and none relaxes the strictness rule, which still reads "reject what does not map to Cypher". An extension can depend on another: gramdoc requires annotations, because it desugars to them; higher arity is independent of both.

A *formal profile* is a different thing: a statement of what content is valid and what it means, for a particular kind of file. gram-ontology is the first. A formal profile can require extensions, and the Relate mapping stays shared.

The caller turns extensions on, not the file. A file that needs one and loads without it fails with an error that names the extension. Reports list what each extension accepted, as the report today lists dropped tags.

### 5.2 Arity

| Arity | Construct | Mapping |
|---|---|---|
| 0 | `(a)` | a node (strict) |
| 1 | `[{k: v} \| (a)]`, `@k(v) (a)` | an annotation on the node or relationship it contains (5.3) |
| 2 | `[r \| (a), (b)]`, `(a)-[r]->(b)` | a relationship; both members must be nodes, written in place or referred to by identifier (strict for the path form) |
| 3 and more | `[p \| x, y, z]` | no direct mapping; see 5.5 |

An arity-2 pattern whose member is a relationship is a relationship of a relationship. It has no mapping and is rejected. A pattern with several labels keeps the existing one-type rule.

### 5.3 Annotations as reserved relationships

An annotation becomes one relationship of a reserved type, written by the loader. Its endpoints are those of the annotated element:

- **On a node:** a self-relationship on that node. Deleting the node deletes its annotations with it.
- **On a relationship:** a relationship between the same two nodes, in the same direction. It carries a reserved property, `annotates`, holding the identifier of the annotated relationship. The annotated relationship must have an identifier; annotating an anonymous relationship is a located error. Endpoints alone cannot name the target when several relationships join the same two nodes.

The annotation's record becomes the relationship's properties; stacked `@k` annotations merge into one record, as the notation defines. An identifier on the annotation (`@@me:...`) is kept as its `@id`. A relationship has one type, so the annotation's labels are stored in a reserved property and the type is the reserved one. A self-relationship of any other type remains an ordinary self-loop.

Annotations are separate records, not merged into the annotated element's properties, because two contexts over one element (`[:French {name: "nom"} | Person]` over a `Person` that already has `name`) would collide.

Load and export check that every `annotates` value resolves to a relationship with that identifier between the same two nodes, and report a located error otherwise. Export refuses to guess. The check covers external edits too: a user who deletes the annotated relationship in Cypher leaves an orphan, and the next export names it.

Nested annotation patterns (`[x | [y | n]]`, an annotation whose member is another annotation) are outside the first mapping.

### 5.4 Gramdoc

A gramdoc comment is semantic: like a Javadoc comment, it describes the element it precedes. With the gramdoc extension on, the loader reads each doc comment through the gramdoc grammar and attaches it to the next element in source order, by the attachment rules of the gramdoc proposal. It becomes an annotation on that element (5.3).

The description, `@alias`, `@label`, `@reference` and `@language` tags, `@property` entries and their attributes are flattened into reserved property keys, since a property value cannot be a map. Repeatable tags become arrays of strings. A document in two languages is two annotations on one element, each with its `@language`.

A doc comment on a relationship definition, as the ontology files write, uses the relationship form of 5.3 and so requires an identifier on that relationship.

Export has two forms to choose between (7.6): regenerating the `/** */` comment from the reserved keys, or writing the annotation in its canonical gram form. A doc comment with no following element, or with a tag the extension does not read, is reported.

### 5.5 Patterns of higher arity

A pattern with three or more members would load as a node of a reserved label, with an ordered member relationship from it to each member. Members must be nodes, which includes other pattern nodes, so nesting works. The database then guarantees that every member exists. A member that is a relationship cannot be an endpoint, so it is rejected.

This is the least settled of the layers. It overlaps with the meta nodes of the third phase of RFC-003, and its first use has yet to appear in a real file. It can ship after annotations and gramdoc.

### 5.6 Cross-cutting concerns

- **Reserved vocabulary.** The relationship type, the label, and the property keys (`annotates`, the annotation's labels, the flattened gramdoc keys) live in one reserved namespace, in the same family as the reserved graph names of RFC-003. With an extension off, a file or database that uses them is reported.
- **Conformance.** The conformance collection (RFC-005) gets cases for each extension, with the extension set recorded per case, as capabilities are today.
- **All three packages.** The Rust crate, the Python package and the TypeScript package take the same extension names, and the conformance collection is the contract.
- **Provenance.** Locating an annotation or a doc comment in a diagnostic needs the semantic layer to expose it (RFC-007).

## 6. Alternatives Considered

6.1. **Merge annotations into the annotated element's properties.** Rejected: contexts collide on shared keys, the annotation's identifier and labels have nowhere to go, and export cannot tell an annotation from a property.

6.2. **An annotation node with an `ANNOTATES` relationship.** Rejected: every annotation adds a node to node counts and label scans, and every documented element gains a second node. The self-relationship leaves the node count unchanged.

6.3. **A property holding the target's identifier as the only link, for nodes and relationships alike.** Rejected for nodes: the self-relationship is exact and deleted with the node. It stays, narrowed to one property, for relationships.

6.4. **Lift annotations on relationships into reserved-prefix properties.** Rejected: the annotation's identifier and labels are lost and contexts collide unless the key carries the context.

6.5. **One profile per construct.** Rejected: constructs combine (gramdoc requires annotations), and a formal profile would then be a different thing under the same name.

6.6. **Accept annotations and comments by default.** Rejected: a default query over a graph that contains annotation relationships sees them, and files that use `@unique(title)` as a constraint would load as plain data with no warning.

6.7. **Leave comments ignored.** Rejected: gramdoc content is the human-readable half of an ontology file, and dropping it breaks the round trip for files that already carry it.

## 7. Open Questions

7.1. What are the reserved relationship type and property keys called, and where does the namespace sit relative to the reserved graph names of RFC-003 (`@@`, `@_`)?

7.2. May a user self-loop coexist with annotation self-relationships, or is the whole self-relationship space reserved when an extension is on?

7.3. What happens to nested annotation patterns: always rejected, or chained by pointing the inner annotation at the outer one with `annotates`?

7.4. What does export do when a database holds reserved relationships and the extension is off: error, export them as plain relationships, or skip them with a report?

7.5. Are an annotation's labels one array property, or does the single-label case get its own key?

7.6. Does export regenerate gramdoc as a comment, or write the canonical annotation? The first round-trips author intent and fixes the comment's layout; the second is simpler and moves comments out of the file.

7.7. How are extensions named and switched on in the CLI, the three packages, and the conformance cases, and does a file's top-level record get any say in which it needs?

7.8. Are patterns of higher arity (5.5) part of this RFC's scope or a separate one?

7.9. Does gram-frame expose annotations and doc comments with spans, or does the loader need a gramdoc reader of its own? How does the Python and TypeScript story differ?

7.10. What are the attachment rules for orphaned doc comments, several in a row, and a doc comment between a property's key and value?

## 8. ADRs

_(none yet)_
