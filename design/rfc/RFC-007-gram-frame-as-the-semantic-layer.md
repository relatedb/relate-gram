---
id: RFC-007
title: gram-frame as the Semantic Layer
status: draft
created: 2026-12-02
adrs: []
---

# RFC-007: gram-frame as the Semantic Layer

## 1. Summary

Reading a gram file (a text notation for property graphs) into something a program can use takes two steps. A syntax tree says what was written: where each node, key, value and arrow sits in the text. A semantic layer says what it means: which elements are the same one, what type each value has, which references dangle, and which definitions conflict. relate-gram, a Rust crate that loads gram files into a Relate database and writes them back out, does both steps itself, on top of the tree-sitter-gram syntax tree. Roughly 1,200 of its 4,700 lines of library code are that semantic layer.

`gram-frame`, published by the gram ecosystem at version 0.1.1, is a separate library that does the semantic step for any consumer: it turns the syntax tree into a flat table of elements (the frame) with typed values, document-wide identifier resolution, located diagnostics and syntax provenance, and it lets a consumer add its own rules on top as a profile. A consumer such as relate-gram would keep only its own rules: which files Relate accepts and how a frame becomes a load.

This RFC asks whether relate-gram should build on gram-frame instead of its own semantic layer, what that would and would not change, and which questions a decision has to settle. Measurements so far say the front half can be replaced with a small policy; the fixer and a few span conventions are the open edges.

## 2. Problem / Motivation

relate-gram's front half is four modules over the syntax tree: `syntax.rs` (140 lines: bytes, byte order mark, error nodes), `values.rs` (435: literals, escapes, number ranges), `plan.rs` (661: identity, endpoints, element kinds, duplicate keys) and `fix.rs` (587: automatic repairs). Each one repeats work that any strict consumer of gram needs, and the cost shows in three places.

- **The same rules are written twice.** A second implementation of the same behavior is planned in Python and TypeScript (RFC-005). Each would need a semantic layer of its own, and the Rust one would be the only specification of it. Resolving `(a)-[:R]->(b)` followed by a bare `(a)` restatement, deciding that a second definition of `a` is dropped and reported, and finding a containment cycle are rules of gram, not of Relate.
- **Diagnostics lose information the library could keep.** relate-gram's duplicate-definition errors point at the identifier and name the first definition because `plan.rs` tracks that itself. Every consumer that wants the same would track it again.
- **The grammar's own readers do not serve.** SPIKE-006 found that the reader in pattern-rs loses repeated keys, fenced tags and arrow kinds and gives no positions, and ADR-007 chose the syntax tree for that reason. The cost of that choice is the semantic layer relate-gram now carries.

A trial in the gram-frame repository (its SPIKE-001) wrote relate-gram's rejection policy as about 175 lines over gram-frame, with no tree-sitter code, and ran it against the 81 cases in `conformance/reject/`. Of the 64 cases a file alone can decide, all 64 were reported with the right code. Against gram-frame 0.1.0, 54 matched the expected line, column and byte offset exactly; the other 10 differed in span only. Re-running with 0.1.1's new fields (the identifier's own span on duplicate and conflict diagnostics, and per-element spans inside arrays) brought exact matches to 63 of 64. The last case differs by one column because relate-gram skips a leading byte order mark before counting columns. The other 17 cases need Relate itself (its tag rules, a database for reload, byte input) and would stay in relate-gram.

## 3. Goals

3.1. A decision on whether relate-gram's semantic layer comes from gram-frame, made on measured evidence against the existing 206-case conformance collection and not on the shape of the library.

3.2. Every existing conformance case, and the Rust-only tests, give the same result after the change: the same errors with the same code, line, column and byte offset, the same loaded graphs, the same exported text, the same fixes. Where a position changes, the change is listed and decided.

3.3. relate-gram's own rules stay in relate-gram and are readable in one place: what Relate accepts that gram allows (the strictness rule), the tag and embedding checks, and how elements map to nodes and relationships.

3.4. The change leaves other-language implementations (RFC-005) a shared semantic layer to build on, without making them depend on Rust.

## 4. Non-Goals

4.1. Changing what relate-gram accepts or rejects. The scope in the project's guidance (strictness rule, property values, phases) is unchanged.

4.2. Replacing tree-sitter-gram as the grammar. gram-frame sits on it.

4.3. Contributing to or directing gram-frame's design beyond filing what relate-gram needs. It is a separate project with its own releases.

4.4. Python and TypeScript implementations. They are RFC-005's subject; this RFC only notes where the answer helps them.

4.5. The conformance collection's format (ADR-015). It does not change, and gram-frame's own corpus is not merged into it (7.5).

## 5. Proposed Approach (high-level)

### 5.1 Adopt gram-frame for reading, keep a Relate profile for policy

relate-gram would call gram-frame to turn bytes into a frame with diagnostics and provenance, then apply a Relate profile: a post-lowering pass that classifies each element, applies the strictness rule and reports Relate's own codes (`rel.*`, `value.*`, `construct.*`, `id.*`, `key.*`, `file.kind`). A second small step maps the checked frame to the load plan the loader already executes. The export side is unchanged: it renders values as text and does not read gram.

gram-frame ships a built-in property-graph profile. It rejects paths and treats an unresolved node reference as an error, whereas relate-gram accepts multi-hop paths as shorthand and treats a reference-only node as a warning, so a Relate profile of its own is needed.

### 5.2 Positions and spans

The trial shows the 0.1.1 fields reproduce all but one expected position. The remaining choices are conventions: whether a position reported for a duplicate points at the identifier or the whole element, whether `related` locations are kept, and how the byte order mark is counted. Each could be kept as it is today at no cost to users, or adopted from gram-frame at the price of changing a small number of expected positions. This RFC prefers keeping today's positions, since users and fixture files depend on them.

### 5.3 The fixer

`fix.rs` finds arrow brackets, the tag inside a tagged string, and elements of a mixed array by walking the syntax tree, and it avoids editing inside a multi-line string. gram-frame 0.1.1 records the arrow brackets, the tag span and array element spans as provenance, which covers most of that walk. Whether provenance covers all of it, in particular the multi-line string check that places a `// relate-gram:` comment, is untested. Two orders are candidates: move the fixer in the same change, or leave the fixer on the syntax tree first and move it later.

### 5.4 Staging and the conformance collection

The conformance collection and its two flag passes are the check for each stage: the front half can be swapped while the collection stays as written. Any case whose expected position changes is edited in the same change as the code, with the reason, and the Rust-only tests that stand outside the collection are kept.

### 5.5 Cross-cutting concerns

- **Dependency.** gram-frame depends on tree-sitter 0.25, tree-sitter-gram 0.7.0 and gram-value 0.2, the versions relate-gram already pins. Whether relate-gram keeps its own pin of tree-sitter-gram or follows gram-frame's (7.3) matters for the corpus tests.
- **Dependencies removed.** The dev-dependencies on `relateby-gram` and `relateby-pattern`, used only to read case files in the conformance runner, could go if the runner reads cases through gram-frame (7.6).
- **Versioning.** gram-frame is at 0.1.1 and made a breaking change between 0.1.0 and 0.1.1 (public fields on `Diagnostic`, `Arrow`, `PropProvenance`). Pinning policy is open (7.2).
- **Constitution.** Principle III and the parser rule in ADR-007 name the tree-sitter path. A decision here amends ADR-007, and the constitution wording for parsing needs the same amendment.

## 6. Alternatives Considered

6.1. **Keep the semantic layer in relate-gram.** Works today and passes everything. Rejected as the long-term direction because each other-language implementation (RFC-005) would write the layer again and the Rust one would stay the only specification of it. It remains the fallback if the trial results do not hold up (7.1).

6.2. **Use the pattern-rs reader (`relateby-gram`).** Rejected: ADR-007 and SPIKE-006 record the losses (repeated keys, fenced tags, arrow kinds, positions).

6.3. **Take gram-frame's built-in property-graph profile as the policy.** Rejected: it rejects paths and errors on bare references, both of which relate-gram accepts, so it would change what files load.

6.4. **Take only gram-frame's CLI for validation.** `gram-frame check --strict` could run beside `gram lint --strict` in the conformance checks. It is a useful small step and independent of this RFC's question; it does not reduce relate-gram's own code.

## 7. Open Questions

7.1. Does the trial hold up in relate-gram itself? The gram-frame trial reproduced positions for the cases a file alone decides. A real prototype also has to reproduce load results (not only rejections), the 55 fix cases and the performance threshold (SC-006).

7.2. What is the pinning policy for a 0.1.x library that has already made a breaking change? Exact pin, a caret range, or a vendored snapshot until 1.0?

7.3. Does relate-gram keep its own tree-sitter-gram pin, or take whatever gram-frame pins? ADR-007 requires deliberate bumps together with the corpus tests.

7.4. Does the fixer move with the front half or later (5.3)? That depends on whether provenance covers the multi-line string check and the exact edit positions the 55 fix cases fix.

7.5. Should relate-gram's conformance collection and gram-frame's corpus (same intent, different case format) stay separate, or should one reference the other? Combining them is outside this RFC.

7.6. Does the conformance runner read `case.gram` and `expected.gram` through gram-frame instead of `relateby-gram`? That removes two dev-dependencies and a known set of reader gaps in the runner, at the cost of the runner and the loader sharing the same reader.

7.7. Which positions, if any, change for users (5.2)? A list is needed from the prototype, not from the trial.

7.8. Does a gram-frame release process fit relate-gram's? A gram-frame bug that relate-gram hits needs a fix path; the answer shapes 7.2.

## 8. ADRs

_(populated automatically as `/adr-create` links ADRs to this RFC)_
