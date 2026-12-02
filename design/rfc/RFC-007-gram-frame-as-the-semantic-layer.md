---
id: RFC-007
title: gram-frame as the Semantic Layer
status: accepted
created: 2026-12-02
adrs: [ADR-016]
---

# RFC-007: gram-frame as the Semantic Layer

## 1. Summary

Reading a gram file (a text notation for property graphs) into something a program can use takes two steps. A syntax tree says what was written: where each node, key, value and arrow sits in the text. A semantic layer says what it means: which elements are the same one, what type each value has, which references dangle, and which definitions conflict. relate-gram, a Rust crate that loads gram files into a Relate database and writes them back out, does both steps itself, on top of the tree-sitter-gram syntax tree. About 1,240 of its 4,700 lines of library code are that semantic layer, and a fourth module of 590 lines, the fixer, builds on it.

`gram-frame`, published by the gram ecosystem (0.1.2 at the time of writing), is a separate library that does the semantic step for any consumer: it turns the syntax tree into a flat table of elements (the frame) with typed values, document-wide identifier resolution, located diagnostics and syntax provenance, and it lets a consumer add its own rules on top as a profile. A consumer such as relate-gram would keep only its own rules: which files Relate accepts and how a frame becomes a load.

Whether relate-gram should build on gram-frame instead of its own semantic layer depends on what that would change, what it would leave alone, and six open questions. Measurements so far say the front half can be replaced with a small policy; the fixer and a few span conventions are the open edges. gram-frame is a Rust library, so the benefit to implementations in other languages is its documented rules and its conformance corpus, not shared code.

## 2. Problem / Motivation

relate-gram's front half is four modules over the syntax tree: `syntax.rs` (140 lines: bytes, byte order mark, error nodes), `values.rs` (435: literals, escapes, number ranges), `plan.rs` (661: identity, endpoints, element kinds, duplicate keys) and `fix.rs` (587: automatic repairs). The first three, about 1,240 lines, are the semantic step; the fixer builds on it. That step is work any strict consumer of gram needs, and the cost shows in three places.

- **Rules of gram are written down only as Rust.** Implementations in Python and TypeScript are planned (RFC-005). Each needs the same semantic rules, and today the only statement of them is relate-gram's Rust. Resolving `(a)-[:R]->(b)` followed by a bare `(a)` restatement, deciding that a second definition of `a` is dropped and reported, and finding a containment cycle are rules of gram, not of Relate. gram-frame states them with a conformance corpus of its own. It is a Rust library and does not run in Python or TypeScript, so what it gives those packages is a documented reference and cases to test against; how they would reach the layer itself is open (7.6).
- **Located diagnostics are built by hand.** `plan.rs` attaches secondary locations such as "first defined here" and "first written here" at five separate sites, and tracks the identifier span of each definition itself. gram-frame produces the same locations as data on its diagnostics, from 0.1.1.
- **The grammar's own readers do not serve.** SPIKE-006 found that the reader in pattern-rs loses repeated keys, fenced tags and arrow kinds and gives no positions, and ADR-007 chose the syntax tree for that reason. The cost of that choice is the semantic layer relate-gram now carries.

A trial in the gram-frame repository (its SPIKE-001) wrote relate-gram's rejection policy as about 175 lines over gram-frame, with no tree-sitter code, and ran it against the 81 cases in `conformance/reject/`. Of the 64 cases a file alone can decide, all 64 were reported with the right code. Against gram-frame 0.1.0, 54 matched the expected line, column and byte offset exactly; the other 10 differed in span only. 0.1.1 added the identifier's own span on duplicate and conflict diagnostics and per-element spans inside arrays, which closed nine of the ten (63 of 64). 0.1.2 made columns skip a leading byte order mark, as relate-gram's do, which closed the last. With gram-frame 0.1.2, all 64 match exactly (re-run from the committed state of the trial). The other 17 cases need Relate itself (its tag rules, a database for reload, byte input) and would stay in relate-gram.

## 3. Goals

3.1. A prototype of relate-gram's front half over gram-frame passes the full conformance collection (the cases that check rejection, load, export and fix behavior, run with and without Relate's `float16-coordinate-types` flag) and meets the success criterion that a 10,000-element file loads in under 10 seconds, with every changed position listed.

3.2. Every case in the 206-case conformance collection, and the Rust-only tests, give the same result after the change: the same errors with the same code, line, column and byte offset, the same loaded graphs, the same exported text, the same fixes. Where a position changes, the change is listed and decided.

3.3. relate-gram's own rules stay in relate-gram and are readable in one place: what Relate accepts that gram allows (the strictness rule), the tag and embedding checks, and how elements map to nodes and relationships.

3.4. The change does not make the other-language work (RFC-005) harder, and leaves it a documented reference for the semantic rules.

## 4. Non-Goals

4.1. Changing what relate-gram accepts or rejects. The scope in the project's guidance (strictness rule, property values, phases) is unchanged.

4.2. Replacing tree-sitter-gram as the grammar. gram-frame sits on it.

4.3. Contributing to or directing gram-frame's design beyond filing what relate-gram needs. It is a separate project with its own releases.

4.4. Python and TypeScript implementations. They are RFC-005's subject, and RFC-006 (Relate result graphs and gram) depends on the same reader.

4.5. The conformance collection's format (ADR-015). It does not change, and gram-frame's own corpus is not merged into it (7.4).

## 5. Proposed Approach (high-level)

### 5.1 Adopt gram-frame for reading, keep a Relate profile for policy

relate-gram would use gram-frame to turn bytes into a frame with diagnostics and provenance, then apply a Relate profile: a pass over the frame that classifies each element, applies the strictness rule (reject anything that does not map directly to Cypher) and reports Relate's own error codes. A second small step maps the checked frame to the list of nodes and relationships the loader already executes (the load plan). The export side is unchanged: it renders values as text and does not read gram.

gram-frame ships a built-in property-graph profile. It rejects paths and treats an unresolved node reference as an error, whereas relate-gram accepts multi-hop paths as shorthand and treats a reference-only node as a warning, so a Relate profile of its own is needed.

### 5.2 Positions and spans

With gram-frame 0.1.2 the trial reproduces every expected position of the cases a file alone decides: the identifier span, the per-element array spans and the byte order mark column are all available. The positions therefore need no convention change for those cases. What the trial did not cover is load, export and fix behavior, so the prototype (3.1) is where a position that has to change would show up.

### 5.3 The fixer

`fix.rs` finds arrow brackets, the tag inside a tagged string, and elements of a mixed array by walking the syntax tree, and it avoids editing inside a multi-line string. gram-frame 0.1.1 records the arrow brackets, the tag span and array element spans as provenance, which covers most of that walk. It records the span of each top-level property value and of each element of an array value, but not of the entries inside a map value (gram allows a property value to be a map whose entries are scalars or arrays; maps do not nest in maps). The fixer needs to know every multi-line string in the file, so that a comment line is never placed inside one, and a string inside a map-valued property is the one case provenance does not locate (gram-frame's own documents call this "nested in maps"). relate-gram rejects map values (`value.map`), so the case arises only in a file that contains a map, with a multi-line string inside it and another error on the line where that string ends. Whether the rest of the fixer's reads are covered is untested. Two orders are candidates: move the fixer in the same change, or leave the fixer on the syntax tree first and move it later.

### 5.4 Staging and the conformance collection

The conformance collection and its two flag passes are the check for each stage: the front half can be swapped while the collection stays as written. Any case whose expected position changes is edited in the same change as the code, with the reason, and the Rust-only tests that stand outside the collection are kept.

### 5.5 Cross-cutting concerns

- **Dependency.** gram-frame depends on tree-sitter 0.25, tree-sitter-gram 0.7.0 and gram-value 0.2, the versions relate-gram already pins. Whether relate-gram keeps its own pin of tree-sitter-gram or follows gram-frame's (7.2) matters for the corpus tests.
- **Case reader.** The conformance runner's reader of case files could change too (7.5).
- **CLI check.** `gram-frame check --strict` could run beside `gram lint --strict` in the collection checks. That is a small step independent of this question.
- **Versioning.** gram-frame made a breaking change between 0.1.0 and 0.1.1 (public fields on `Diagnostic`, `Arrow`, `PropProvenance`), and 0.1.2 changed the columns it reports. Pinning policy is open (7.1).
- **Constitution and earlier decisions.** The Rust Constraints section of the constitution and ADR-007 name the tree-sitter path (and, since ADR-015, the conformance runner's reader). A decision here amends both. RFC-005 5.5 calls the gram-frame design "not yet a decision"; that wording is stale now that gram-frame is released.

## 6. Alternatives Considered

6.1. **Keep the semantic layer in relate-gram.** Works today and passes everything. Rejected as the long-term direction because each other-language implementation (RFC-005) would write the layer again and the Rust one would stay the only specification of it. It remains the fallback if the prototype does not meet 3.1.

6.2. **Use the pattern-rs reader (`relateby-gram`).** Rejected: ADR-007 and SPIKE-006 record the losses (repeated keys, fenced tags, arrow kinds, positions).

6.3. **Take gram-frame's built-in property-graph profile as the policy.** Rejected: it rejects paths and errors on bare references, both of which relate-gram accepts, so it would change what files load.

6.4. **Put the Relate profile in gram-frame.** The strict-subset policy would live upstream and relate-gram would call it. Rejected for now: the policy encodes what Relate accepts (its tag rules, its single-type relationships), which are Relate's decisions to change, and the policy would then move at gram-frame's release pace.

6.5. **Wait for gram-frame 1.0.** Avoids tracking breaking changes (7.1). Rejected: it delays the prototype, which is the cheapest way to find what gram-frame still lacks.

## 7. Open Questions

7.1. What is the pinning policy for a 0.1.x library that has already made a breaking change, and what is the path for a gram-frame bug that relate-gram hits? Options: an exact pin, a caret range, or a vendored snapshot until 1.0.

7.2. Does relate-gram keep its own tree-sitter-gram pin, or take whatever gram-frame pins? ADR-007 requires deliberate bumps together with the corpus tests.

7.3. Does the fixer move with the front half or later (5.3)? That depends on whether provenance covers the multi-line string check, which today it does not for strings inside a map value, and the exact edit positions the 55 fix cases fix.

7.4. Should relate-gram's conformance collection and gram-frame's corpus (same intent, different case format) stay separate, or should one reference the other?

7.5. Does the conformance runner read `case.gram` and `expected.gram` through gram-frame instead of `relateby-gram`? That removes two dev-dependencies and a known set of reader gaps in the runner, at the cost of the runner and the loader sharing the same reader.

7.6. How would a Python or TypeScript implementation reach the semantic layer: bindings to gram-frame, a port that tests against its corpus, or neither?

## 8. ADRs

- ADR-016: gram-frame Is the Semantic Layer for Reading Gram. Resolves 7.1, 7.2, 7.4 and 7.5, and 7.3 in part; 7.6 stays open.
