---
id: ADR-019
title: The annotations Extension
status: accepted
rfcs: [RFC-008]
created: 2026-12-08
---

# ADR-019: The annotations Extension

> **Experimental.** The extension is accepted but marked experimental: the mapping may change after feedback on the first release. Reviewed and kept for now: annotations are ordinary self-loops and parallel relationships, visible to untyped queries (an annotated graph is opt-in); the `@` prefix and its backtick cost in Cypher; no annotation by reference of a relationship that only the database holds (a later `annotate()` layer is expected to cover it).

> Amended 2026-12-16: the link key is `@of`, not `@annotates`. A name with no precedent has one reading, the one defined here; `annotates` on a relationship between the same two nodes as its target could be read as one node annotating the other.

## 1. Context

A gram annotation attaches a record, and optionally an identifier and labels, to the pattern it precedes. `@k(42) (b)` and `[{k: 42} | (b)]` are the same annotation, and so are `@@me:Thinks @k1(42) @k2(37) (b)` and `[me:Thinks {k1: 42, k2: 37} | (b)]`: stacked `@` annotations merge into one record. gram-frame, the library that reads gram for relate-gram (ADR-016), lowers each of these to one row of class `annotation` whose single member is the annotated row, whichever way it was written, and the row's provenance (gram-frame's record of syntax-level facts about each row) still records the spelling. For example, `(a)-[r:R]->(b)` followed by `[x:Note {k: 1} | r]` lowers to a relationship row `r` and an annotation row `x` with label `Note`, record `{k: 1}` and member `r`.

An annotation behaves like a component in an entity-component model: it is attached to an element from outside, has a name (its label) and carries data (its record), and several can sit on one element. The loader rejects every annotation row today (`construct.annotation` for the `@` spelling, `construct.subject-pattern` for the bracket spelling). Accepting them has to fit four constraints:

- **A property graph has nodes and relationships.** An annotation has to become one of them. Merging it into the annotated element's properties collides when two annotations over one element use the same key, and loses the annotation's identifier and label.
- **Cypher enforces relationships, not references.** A relationship cannot outlive its endpoints, and `DETACH DELETE` of a node removes its relationships. A property that holds another element's identifier is a string the database does not check.
- **A relationship cannot be an endpoint.** A relationship has no relationship of its own to carry an annotation of it.
- **The loader already owns the `@` key prefix.** It writes `@id` on every identified element, and rejects any `@`-prefixed property key from a file (ADR-001 2.7 and 2.8), so keys starting with `@` cannot collide with user data.

RFC-008 settles the direction: annotations are an opt-in extension that maps to relationships, and the strict subset stays the default. This ADR fixes the mapping, the checks and the export form. Documentation comments (gramdoc), which RFC-008 reads as annotations, and the bracket spelling of arity 0 and 2 are separate extensions and are not decided here.

## 2. Decision

### 2.1 The extension and its switch

`annotations` is a named extension. The caller names the extensions to use; the set is empty by default, and an empty set leaves every behavior of the strict loader unchanged. Load and export take the same names. An unknown name is an error (`extension.unknown`) that lists the known ones. The command line takes a repeatable `--extension <name>`, and the library and the Python and TypeScript packages take the same names. How a conformance case names the extensions it needs is for the spec.

### 2.2 What counts as an annotation

An annotation is a row of class `annotation` in the frame (one member), in either spelling. It has at most one label (`annotation.labels` lists the labels of one that has more, and says an annotation has at most one). Its target is the member row, and it must be a node or a relationship. Two other shapes are errors:

- a member that is itself an annotation (`[x | [y | n]]`): `annotation.nested`, which reports both and says nesting is not supported;
- a member that is a path or a pattern of more than one member: `annotation.target`, which says an annotation targets one node or one relationship.

A target that is an identifier defined elsewhere in the file resolves as every reference does (ADR-001 2.3 and 2.4), including forward references. A node that is never defined is created empty and reported. A relationship that is only referenced is the error ADR-001 2.4 already gives.

### 2.3 The stored form

An annotation is one relationship whose type is `@` followed by its label, or the bare `@` when it has none. Its endpoints are those of the annotated element:

- **On a node:** a self-relationship on that node. It carries nothing beyond the annotation's record and identifier.
- **On a relationship:** a relationship from the annotated relationship's start node to its end node, carrying the reserved property `@of`. Its value is the annotated relationship's identity as text: its `@id`, or the value of the configured relationship identity property (ADR-001 2.10). A target with neither is an error, `annotation.anonymous-target`. A relationship annotation needs a target's endpoints, which come from the file or, for a target already in the database, from the scan of ADR-001 2.7.

The annotation's record becomes its relationship's properties, with values mapped as in ADR-006 and ADR-013. An annotation's identifier is kept as its `@id` and follows the rules of relationship identity: the same `@id` in the database is the same annotation and is updated, with the checks on type and endpoints of ADR-001 2.7. An annotation with no identifier is matched on reload by its target and type, the way a component is matched by entity and kind in an entity-component system: the key is (type, start node, end node, `@of` text or none), and a stored annotation with no identifier and the same key is updated in place. Several stored matches are `match.db-duplicate`. Two anonymous annotations with one key in one file are the error `annotation.duplicate`, since the loader could not tell them apart. Anonymous annotations are not counted by the `load.anonymous` warning. Generated names on export use their own prefix (`a0`, `a1`, ...), so an exported annotation never collides with a relationship name (`r0`).

The reserved names are the key `@of` (a name with no precedent, so that it has only the reading defined here), joining `@id` (ADR-001 2.8 gains it). No relationship type is reserved. A relationship whose type starts with `@` is an ordinary relationship to the loader, so a self-loop written ``(n)-[:`@X`]->(n)`` and the annotation `[:X | n]` store the same relationship, type, endpoints and properties included.

### 2.4 Reading a stored relationship, and integrity checks

Export classifies a relationship whose type starts with `@` by `@of` first and by its endpoints second:

- a relationship that carries `@of` is a relationship annotation. Its endpoints are those of the relationship `@of` names, so it is a self-loop when its target is one;
- a self-loop without `@of` is a node annotation: the label is the type without `@`, and none when the type is `@`;
- a relationship between two different nodes without `@of` is an ordinary relationship;
- `@of` on a relationship whose type does not start with `@`, or whose endpoints differ from its target's, is `annotation.invalid`.

The database does not enforce `@of`, so load and export check it:

- **Load.** Each target is resolved in the file's table of identities and in the database scan of ADR-001 2.7, so a file of annotations can target relationships loaded earlier. A target in neither is `annotation.missing-target`.
- **Export.** `@of` is resolved against `@id`, else against the configured relationship identity property. A value that names no relationship joining the same two nodes in the same direction fails the export and lists the offenders with their elements, with no fallback, as the id-property check of ADR-002 does. This also catches a relationship deleted or changed in Cypher after the load. An export whose settings do not provide the identity the load used reports the same error and names the missing setting.

### 2.5 Export form

With the extension on, export writes each annotation, including a self-loop of an `@` type that was made in Cypher, in the bracket spelling `[id:Label {k: v} | target]`, after all nodes and relationships, in ascending order of Relate's internal id as ADR-002 2.4 orders elements. An annotation takes its identifier by the rules of ADR-002, as any relationship does, so an annotation with no `@id` gets a generated one in the default mode. The target is a reference to the annotated element by its exported identifier. One spelling keeps an export byte-stable and diffable, and it carries the identifier, label and record. The `@` spelling is read on load and never written.

### 2.6 With the extension off

- A load that contains an annotation fails as today, and the error's help adds that the `annotations` extension would accept it. `fix` still offers its existing remedy for `construct.annotation` (ADR-010 section 4).
- A self-loop of an `@` type exports as an ordinary relationship with the type quoted, and reloads to the same relationships and properties, up to generated identifiers.
- An export of a database that holds relationship annotations fails with the list of them and names the extension, since `@of` cannot be written in a file.
- Nothing else about the default profile changes: no relationship type, label or record is newly rejected.

### 2.7 Report and documentation

The load report lists the annotations written, split into those on nodes and those on relationships. `docs/supported-gram.md` moves annotations from the rejected table to an extension section, with the codes `annotation.labels`, `annotation.nested`, `annotation.target`, `annotation.anonymous-target`, `annotation.missing-target`, `annotation.invalid`, `annotation.duplicate` and `extension.unknown`.

### 2.8 Amendments

Constitution principle II is amended when this decision is accepted, as ADR-004 amended principle III. The loader accepts only constructs that map directly to Cypher's property graph model, or that map by the documented mapping of an extension the caller names; nothing is dropped or approximated silently, and the report lists what each extension accepted. The sentence that a loader ignores comments now reads "unless an extension that reads them is named"; the gramdoc ADR decides which extension that is. The change adds a named, opt-in path to principle II and leaves its default untouched, so the constitution's version becomes 2.7.0 when this ADR is accepted, and its last-amended date is that day. The key `@of` is added to the reserved keys of ADR-001 2.8, and the graph-membership keys that RFC-003's second phase will add must not use the same name.

## 3. Alternatives Considered

3.1. **One reserved type, `@annotation`, with the labels in an `@labels` array.** Rejected: the kind of annotation moves out of the relationship type into a list, so a query for one kind unpacks a property instead of filtering by type, and the loader needs a reserved type, a reserved key and a rule rejecting that type from user input. Naming the type after the label removes all three.

3.2. **A node per annotation, linked to its target by a relationship.** Rejected: it adds nodes to every node count and label scan, and every documented element gains a second node.

3.3. **Pair a relationship annotation with its target by order or by endpoints alone.** Rejected: several relationships can join the same two nodes, and neither order nor endpoints names one.

3.4. **Merge the record into the annotated element's properties.** Rejected: keys from two contexts collide, and the identifier and label have nowhere to go.

3.5. **Store relationship annotations as reserved-prefix properties on the relationship.** Rejected: the annotation's identifier and label are lost, and contexts collide unless the key carries the context.

3.6. **Several labels on one annotation, stored as an array or as one relationship per label.** Rejected: an array hides the kinds from type filters, and one relationship per label copies the record and the identifier. At most one label matches the one-type rule of relationships (ADR-008).

3.7. **Reject user relationships whose type starts with `@`.** Rejected: a self-loop of such a type is stored exactly as the annotation is, so the prohibition protects nothing, and it would refuse graphs built in Cypher in the same style.

3.8. **Write the `@` spelling on export when the annotation has no identifier or label.** Rejected: two spellings of one graph make the export depend on which form an annotation happens to qualify for, and the bracket form carries every case.

3.9. **Chain nested annotations by pointing the inner one at the outer with `@of`.** Not chosen for the first mapping: the target of `@of` would be a relationship or an annotation, and no file in view needs it. The error leaves room to add it.

## 4. Consequences

- **The `@` prefix is shared.** The loader reserves it for property keys and no longer reserves any relationship type, so a user's self-loop with an `@` type is a node annotation by shape and exports in the annotation spelling when the extension is on. The graph is the same either way.
- **Queries see annotations.** Untyped patterns such as `MATCH (n)-[r]-()` return annotation relationships, and a relationship annotation doubles the paths between its two nodes. Each type needs backticks (`` `@Doc` ``), and excluding annotations is `NOT type(r) STARTS WITH '@'`. The documentation says so.
- **An annotation has at most one label.** Gram permits several. Files that use more are rejected with `annotation.labels` until a later decision.
- **`@of` is a reference the database does not enforce.** Deleting the annotated relationship in Cypher leaves an orphan that only the next export reports. It is the one such reference, and it exists because a relationship cannot carry a relationship.
- **An annotation is one per target and type** unless it has an identifier: a second anonymous annotation of one type on one target is refused (`annotation.duplicate`); give each an identifier to keep several.
- **Export without the extension fails only for relationship annotations.**
- **Follow-up work.** A spec for this decision; conformance cases with a per-case extension set, which changes the case format of ADR-015, including the annotation of a self-loop relationship and of a relationship whose type starts with `@`; the Python and TypeScript packages; an ADR for gramdoc, which depends on the gram-frame RFC that lowers doc comments to annotation rows and is still in review; an ADR for the bracket spelling of arity 0 and 2 (`patterns`).
- **Open questions of RFC-008.** The proposed answers are: 7.2 (self-loops of `@` types are annotations by shape), 7.3 (nesting is rejected), 7.4 (export fails only for relationship annotations), 7.5 (at most one label, in the type), 7.8 (options, not profiles), 7.9 (the amendment in 2.8) and the identifier part of 7.13. It settles 7.1 for annotations only, and leaves 7.6 to the gramdoc ADR and 7.7 to the spelling of a case file's extensions.

## 5. Related

- RFCs: RFC-008
- ADRs: ADR-001 (identity, the `@` prefix), ADR-002 (export order and checks), ADR-004 (the precedent for amending the constitution), ADR-006 and ADR-013 (values), ADR-008 (relationship forms), ADR-010 (fixes), ADR-015 (conformance), ADR-016 (gram-frame)
