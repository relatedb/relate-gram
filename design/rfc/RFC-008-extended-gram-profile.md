---
id: RFC-008
title: Extended Gram Constructs as Opt-in Extensions
status: draft
created: 2026-12-08
adrs: [ADR-019]
---

# RFC-008: Extended Gram Constructs as Opt-in Extensions

## 1. Summary

Gram notation describes more than a property graph. A *pattern* is an identifier, labels and a record of properties, together with a sequence of member patterns. The number of members is its *arity*: a pattern with none is a node, and one with two members is a relationship. Gram also has *annotations*, which attach a record, and optionally an identifier and labels, to the pattern they precede (`@k(42) (b)` is `[{k: 42} | (b)]`; `@@me:Thinks @k(42) (b)` is `[me:Thinks {k: 42} | (b)]`). It has *gramdoc*, structured `/** ... */` documentation comments whose tags (`@property`, `@alias`, `@label`) describe the element that follows.

A property graph has nodes and relationships, each with properties, and nothing else. A construct can be loaded into one only if it is expressed as a node or a relationship. Cypher keeps a relationship's two ends in existence, so any link made from a real relationship stays intact; a property that holds another element's identifier is a string the database does not check.

relate-gram loads a strict subset of gram into Relate, an embedded Cypher graph database, and exports it back: only constructs that map directly to nodes and relationships are accepted, and annotations and pattern notation are rejected. This RFC describes how annotations and gramdoc could load and export as opt-in extensions to that strict subset, which stays the default. Each extension is switched on by name and reports what it accepted. Each maps a construct to nodes and relationships, so that the result is queryable and survives a round trip. Where a mapping needs a reference that Cypher cannot enforce, the reference is kept to one narrow property, checked on load and export.

## 2. Problem / Motivation

The strict loader accepts a gram file only if every construct has a direct Cypher counterpart. Annotations and pattern notation fall outside that rule and are rejected with a located error; the table in `docs/supported-gram.md` lists `@desc("x") (a)` as `construct.annotation`, with the advice to move the information into a property.

RFC-001 put annotations and pattern notation out of scope (§4.1) because no mapping existed that would round-trip (§6.3), and the project constitution (principle II) accepts only constructs that "map directly" and has the loader ignore comments. This RFC proposes such a mapping, with a reserved vocabulary and checks on load and export. The strict subset stays the default, and RFC-001's boundary stays in force for it.

The pressure comes from files in the wider gram ecosystem. `movies.ontology.gram` in the gram-ontology repository (a tool that checks `*.ontology.gram` files) is a gram translation of the Neo4j ontology-graph-spec example. It writes a uniqueness constraint as `@unique(title)` before the `Movie` definition, documents each of its four definitions with a gramdoc comment, and ends with a pattern that lists the graph's members:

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

/**
 * People and the movies they act in.
 */
[movies:Graph { name: "Movies", version: "1.0.0" } |
  Person, Movie,
  ACTED_IN
]
```

The file is evidence of the constructs, not a load target. Its `::` property slots, fat-arrow relationships (`(Person)=[ACTED_IN {...}]=>(Movie)`) and `kind: "ontology"` belong to a formal profile (4.1, 4.2) and stay rejected. What the extensions would let Relate read from it are the annotations and the doc comments. Its closing `Graph` pattern lists nodes and a relationship as members of a pattern of arity 3, which stays rejected (4.8).

The gramdoc proposal states the idea behind annotations: meaning attaches from outside an element, so the same element can carry different meanings in different contexts. Its example is a second pattern `[:French {name: "nom"} | Person]` over the same `Person`. Two situations show the cost of the strict rule today:

- **Documentation is data.** A description, aliases and per-property notes written in gramdoc are the human-readable layer of a graph. A tool that reads a database to write Cypher, such as an agent, needs them beside the labels and properties they describe. Today the loader ignores comments, so the description does not survive a load and export.
- **Instance data carries context.** A relationship asserted by one source and not another, a value with a provenance, or a translation of a name are annotations over an element. For example, `@@s1:Source @origin("crm") (alice)` says where `alice` came from without changing `alice`. The strict rule's only offered route is the fixer's "put the information in a property", which cannot express two contexts over one element.

## 3. Goals

3.1. With an extension on, the examples of its constructs in the conformance collection load, and a Cypher query returns the annotation or the documentation as the mapping defines.

3.2. A graph loaded with an extension exports to gram that reloads to a graph with the same elements, identifiers, labels, properties and annotations, as compared by the conformance runner. Annotations and documentation come back as annotations and documentation, not as plain relationships.

3.3. Strict stays the default. With no extension on, every existing conformance case gives the same result as before, and a file that needs an extension fails with a located error that names it.

3.4. Referential integrity is enforced by the database wherever the mapping allows it. Any reference the database cannot enforce is named, narrow and checked on load and export.

3.5. The reserved vocabulary (the property keys, and any relationship type, that the extensions write) is a closed list documented in one place, and a name that no valid use needs is rejected as user input.

## 4. Non-Goals

4.1. Validating what annotations and documentation mean. Whether `@unique(title)` is a legal constraint, or a documented property exists, is the business of a formal profile such as gram-ontology, not of the loader.

4.2. Creating Relate constraints, indexes or an ontology document from annotations. That is the later work of a formal profile.

4.3. Support for the whole gram language. Constructs with no mapping to nodes and relationships, such as ranges, measurements and nested maps in property values, stay rejected (the strictness rule).

4.4. Generating identifiers for anonymous elements. An extension may require an identifier; it does not mint one.

4.5. Named graphs and reloading. Annotations behave as elements of whatever graph space the load uses.

4.6. The schema constructs of the wider ecosystem: `::` labels and property slots, fat-arrow relationships, and file kinds other than `property-graph`. They stay rejected as RFC-001 §5 decides, with or without an extension.

4.7. Changing the default. A load with no extension on is unchanged.

4.8. Patterns of arity above 2. Storing a pattern's members means linking to each by something a database can enforce. Nodes can be linked by relationships, but a member that is a relationship cannot be an endpoint, so storing those would fall back to identifiers held in properties, which nothing checks and which go stale on edit. Such patterns stay rejected with a located error, in every profile of the loader.

## 5. Proposed Approach (high-level)

### 5.1 Extensions on the one Relate profile

The Relate profile is the mapping from gram to Cypher: what is accepted and what each construct becomes. The proposed direction is that extensions are named options on that profile (7.8). Each adds mappings and none relaxes the strictness rule, which still reads "reject what does not map to Cypher". Two extensions and one spelling option are candidates:

- `annotations`: the `@` notation and bracket patterns of arity 1 (5.3).
- `gramdoc`: documentation comments, read as annotations (5.4). It requires `annotations`.
- `patterns`: bracket notation of arity 0 and 2, which is a different spelling of nodes and of relationships. It adds no new kind of element and is independent of the other two.

A *formal profile* is a different thing: a statement of what content is valid and what it means, for a particular kind of file. gram-ontology is the first. A formal profile can require extensions, and the Relate mapping stays shared.

The caller turns extensions on, not the file. A file that needs one and loads without it fails with an error that names the extension. Reports list what each extension accepted, as the report today lists dropped tags.

### 5.2 Arity

| Arity | Construct | Extension | Mapping |
|---|---|---|---|
| 0 | `(a)` | none | a node |
| 0 | `[a]` | `patterns` | a node |
| 1 | `[{k: v} \| (a)]`, `@k(v) (a)` | `annotations` | an annotation on the node or relationship it contains (5.3) |
| 2 | `(a)-[r]->(b)` | none | a relationship |
| 2 | `[r \| (a), (b)]` | `patterns` | a relationship; both members must be nodes, written in place or referred to by identifier |
| 3 and more | `[p \| x, y, z]` | none | rejected (4.8) |

An arity-2 pattern whose member is a relationship is a relationship of a relationship. It has no mapping and is rejected. A pattern with several labels keeps the existing one-type rule.

### 5.3 Annotations as `@`-typed relationships

The leading candidate is that an annotation becomes one relationship whose type is `@` followed by its label, or the bare `@` when it has none, in the manner of a component attached to an entity. Its endpoints are those of the annotated element:

- **On a node:** a self-relationship on that node. `DETACH DELETE` of the node removes its annotations with it.
- **On a relationship:** a relationship between the same two nodes, in the same direction. It carries a reserved property, provisionally `annotates`, holding the identifier of the annotated relationship. The annotated relationship must have an identifier; annotating an anonymous relationship is a located error. Endpoints alone cannot name the target when several relationships join the same two nodes.

The annotation's record becomes the relationship's properties; stacked `@k` annotations merge into one record, as the notation defines. An identifier on the annotation (`@@me:...`) is kept as its `@id`. An annotation has at most one label, which becomes the type, so a relationship's one-type rule holds; an annotation with several labels is rejected. A relationship whose type starts with `@` is an ordinary relationship to the loader, so a self-loop of such a type and the annotation of the same name store the same graph.

Annotations are separate records, not merged into the annotated element's properties, because two contexts over one element (`[:French {name: "nom"} | Person]` over a `Person` that already has `name`) would collide.

Load and export check that every `annotates` value resolves to a relationship with that identifier between the same two nodes, and report a located error otherwise. The check covers external edits too: a user who deletes the annotated relationship in Cypher leaves an orphan, and the next export names it.

Nested annotation patterns (`[x | [y | n]]`, an annotation whose member is another annotation) are outside the first mapping (7.3).

### 5.4 Gramdoc

A gramdoc comment is semantic: like a Javadoc comment, it describes the element it precedes. With the `gramdoc` extension on, the loader reads each doc comment through the gramdoc grammar and attaches it to the next element in source order. It becomes an annotation on that element (5.3). Edge cases of attachment are open (7.12).

The description, `@alias`, `@label`, `@reference` and `@language` tags, `@property` entries and their attributes would be flattened into reserved property keys, since a property value cannot be a map. Repeatable tags become arrays of strings. A document in two languages is two annotations on one element, each with its `@language`. The exact key vocabulary is for an ADR.

A doc comment on a relationship definition, as the ontology files write, uses the relationship form of 5.3 and so requires an identifier on that relationship.

Export has two forms to choose between (7.6). A doc comment with no following element, or with a tag the extension does not read, is reported.

### 5.5 Cross-cutting concerns

- **Reserved vocabulary.** The property keys (the annotation link, the flattened gramdoc keys) live in one reserved namespace, in the same family as the reserved graph names of RFC-003 (`@@` for graph metadata and `@_` for the catch-all graph). With the extension that writes them off, a file or database that uses them is reported.
- **Conformance.** The conformance collection (RFC-005) gets cases for each extension, with the extension set recorded per case, as capabilities are today.
- **All three packages.** The Rust crate, the Python package and the TypeScript package take the same extension names, and the conformance collection is the contract.
- **Provenance.** Locating an annotation or a doc comment in a diagnostic needs the semantic layer to expose it (RFC-007, 7.11).
- **Constitution.** Principle II (accept only direct mappings; a loader ignores comments) needs amending for the extensions, as ADR-004 amended principle III (7.9).

## 6. Alternatives Considered

6.1. **Merge annotations into the annotated element's properties.** Rejected: contexts collide on shared keys, the annotation's identifier and labels have nowhere to go, and export cannot tell an annotation from a property.

6.2. **An annotation node with an `ANNOTATES` relationship.** Rejected: every annotation adds a node to node counts and label scans, and every documented element gains a second node. The self-relationship leaves the node count unchanged.

6.3. **A property holding the target's identifier as the only link, for nodes and relationships alike.** Rejected for nodes, where the self-relationship is exact and goes with the node. It is the proposal for relationships (5.3), narrowed to one property that is checked.

6.4. **Lift annotations on relationships into reserved-prefix properties.** Rejected: the annotation's identifier and labels are lost and contexts collide unless the key carries the context.

6.5. **One profile per construct.** Set aside because mapping and validity are different questions (5.1): a profile that decides what a file means should not also be the switch for how a construct maps, and gram-ontology needs the second without redefining the first. Whether extensions are options or profiles is still open (7.8).

6.6. **Accept annotations and comments by default.** Rejected: a default query over a graph that contains annotation relationships sees them as ordinary relationships, and every default-profile consumer would have to filter them.

6.7. **Leave comments ignored.** Rejected: gramdoc content is the human-readable half of an ontology file, and ignoring it loses information the files already carry.

6.8. **Store annotations and documentation in Relate's ontology document instead of the graph.** Set aside for annotations on data elements, which have no place in an ontology document. Also set aside for now for documentation of schema, for the reasons RFC-003 records (7.18 there): `db.ontology.set` replaces the whole single document, and the ontology feature is a preview whose specification is not final. Whether documentation of schema belongs in the document later is open (7.10).

6.9. **Store patterns of higher arity as pattern nodes with member relationships.** Rejected (4.8): it works for node members, but a pattern with a relationship member, as in the `Graph` pattern of `movies.ontology.gram`, needs an identifier held in a property.

6.10. **Desugar offline.** A rewrite step like the fixer, turning annotations into plain properties and nodes before the strict loader sees them, needs no reserved vocabulary in the database. It is the route the fixer already offers for annotations, and it is lossy: contexts collide (6.1), and the exported graph no longer reads as the file that went in.

## 7. Open Questions

7.1. What are the reserved property keys called, and where does the namespace sit relative to the reserved graph names of RFC-003? (ADR-019 proposes `@annotates` for annotations.)

7.2. Is a self-loop of an `@` type a node annotation by shape, whoever wrote it? ADR-019 proposes yes, since the stored graph is identical.

7.3. What happens to nested annotation patterns: always rejected, or chained by pointing the inner annotation at the outer one with `annotates`?

7.4. What does export do when a database holds annotations and the extension is off? ADR-019 proposes plain quoted relationships for node annotations and an error for relationship annotations, whose link key cannot be written in a file.

7.5. Is at most one label per annotation enough, given that gram allows several? ADR-019 proposes it, with the label as the type.

7.6. Does export regenerate gramdoc as a comment, or write the canonical annotation? The first round-trips author intent and fixes the comment's layout; the second is simpler and moves comments out of the file.

7.7. How are extensions named and switched on in the CLI, the three packages and the conformance cases, and does a file's top-level record get any say in which it needs?

7.8. Are extensions options on the one Relate profile, as proposed in 5.1, or profiles of their own?

7.9. How does the constitution change? Principle II accepts only constructs that map directly and has loaders ignore comments; does the amendment redefine "maps directly" to include a documented mapping and limit the comment sentence to the default?

7.10. Where does gramdoc content go for a file that defines schema: the graph, as proposed, or the ontology document once its specification settles?

7.11. What do gram-frame 0.1.9 and its provenance expose for annotations and doc comments, and with what spans? This is answerable by a spike; if it falls short, the loader needs its own gramdoc reader, and the Python and TypeScript packages need the same.

7.12. What are the attachment rules for orphaned doc comments, several in a row, and a doc comment between a property's key and value?

7.13. How are annotations over a reference handled, such as `[:French {...} | Person]` where `Person` is defined elsewhere or later in the file, or never? Does an annotation's identifier share the identifier space of elements, and can an annotation be the target of another?

## 8. ADRs

- [ADR-019](../adr/ADR-019-annotations-extension.md): The annotations Extension
