---
id: ADR-016
title: gram-frame Is the Semantic Layer for Reading Gram
status: accepted
rfcs: [RFC-007]
created: 2026-12-02
---

# ADR-016: gram-frame Is the Semantic Layer for Reading Gram

## 1. Context

Reading a gram file for Relate takes two steps. The syntax tree from `tree-sitter-gram` says what was written and where. A semantic step then decides what it means: which identifiers name the same element, what type each value has, which definitions conflict, and which constructs fall outside the subset Relate accepts. relate-gram performs both steps itself. Three modules do the semantic step: `syntax.rs` (140 lines: bytes, byte order mark, malformed-tree errors), `values.rs` (435: literals, escapes, number ranges) and `plan.rs` (661: identifier resolution, endpoints, element kinds, duplicate keys). A fourth, `fix.rs` (587), reads the same tree to propose repairs.

`gram-frame` is a published library (0.1.3, with a command, `gram-frame-cli`, at the same version) that performs the semantic step for any consumer of gram. `lower(src)` returns a frame (a flat table of elements: identifier, labels, properties as `gram-value` values, member handles), diagnostics with codes, locations and help text, and provenance: spans, spellings, arrow family and direction, label separators, and the key, separator and value spans of each property. A consumer's own rules run on top of that result as a profile. It pins `tree-sitter` 0.25, `tree-sitter-gram` 0.7.0 and `gram-value` 0.2, the versions relate-gram already uses, and its `gram-value` values are the model ADR-013 already chose.

A trial in gram-frame's repository (its SPIKE-001) wrote relate-gram's rejection policy over gram-frame with no `tree-sitter` code and ran it against the 81 cases in `conformance/reject/`. With 0.1.2 and again with 0.1.3, all 64 cases a file alone decides match on code, line, column and byte offset. The 17 others need Relate itself: ten tag and embedding rules, five database reload cases, and two cases of input that is not a file (invalid UTF-8, a load inside a transaction). Two things the trial did not test are the load, export and fix behavior and the performance threshold of SC-006 (a 10,000-element file loads in under 10 seconds).

## 2. Decision

### 2.1 What gram-frame reads and what stays in relate-gram

gram-frame performs the semantic step for check, load and fix: reading bytes into a frame with diagnostics and provenance. relate-gram keeps four things:

- **Relate's rules.** The strictness rule (reject anything that does not map directly to Cypher) and every Relate-specific code (`rel.*`, `value.*`, `construct.*`, `key.*`, `file.kind`, and the `id.*` codes below) are a Relate profile over the frame: a pass over the frame and its provenance that returns relate-gram's own diagnostics. gram-frame's built-in `property-graph` profile is not used, because it rejects paths (`pg.unsupported-class`) and treats an unresolved node reference as an error, while relate-gram accepts multi-hop paths as shorthand and reports a reference-only node as a warning (`id.reference-only`, ADR-001).
- **The report's cap.** relate-gram applies `max_diagnostics` and counts the total over gram-frame's diagnostics, as `syntax.rs` does today (ADR-007 2.2).
- **Input handling that is not gram.** Checking that input is valid UTF-8 (`input.encoding`), refusing a load inside a transaction, and the database checks of a reload (`match.*`, ADR-001, RFC-003).
- **The load plan and the exporter.** The checked frame is mapped to the load plan, the list of nodes and relationships the loader already executes, with properties in source order taken from provenance. Export is unchanged: it renders values as text and does not read gram.

### 2.2 Diagnostic codes and positions do not change

Every relate-gram diagnostic keeps its code, message and position (1-based line; 1-based column counted in bytes from the line start, not counting a leading byte order mark; byte offset from the start of the input; ADR-007 2.2). Where a gram-frame diagnostic corresponds to a relate-gram code, relate-gram maps it:

| gram-frame | relate-gram | Position |
|---|---|---|
| `syntax-error`, `missing-token` | `parse.error`, `parse.missing` | the diagnostic's span |
| `duplicate-key` | `key.duplicate` | the diagnostic's span |
| `duplicate-definition` | `id.duplicate-definition` | `focus_span` (the identifier); `related` becomes the "first defined here" location |
| `endpoint-conflict` | `id.endpoints-differ` | `focus_span`; `related` as above |
| `containment-cycle` | `id.kind-conflict` | `focus_span` |
| `unresolved-reference` | `id.reference-only` (warning) | the node's span, as `plan.rs` reports it today |

gram-frame's `unresolved-member` (a bare identifier among a pattern's members) arises only in pattern notation, which relate-gram rejects as `construct.subject-pattern`; the profile reports that code. A test lists every gram-frame diagnostic code, so a bump that adds one fails until it is mapped.

A gram-frame `invalid-value` diagnostic (a value `gram-value` rejects) is not mapped one to one: the profile reads the property's provenance and reports the matching `value.*` code at the value's span, with Relate's own tag and embedding checks applied on top. The position of `id.reference-only` is confirmed by the first stage's tests.

`value.array-mixed` is reported at the first element whose kind differs, taken from the per-element spans of a top-level array. A syntax error or a missing token stops the check, as it does now (ADR-007 2.2): no value is read from a malformed tree.

The conformance collection (ADR-015) is the check of this section: every case passes unedited. A case whose expected position would change is a defect in the adoption, not an edit to the case. A position that cannot be kept is changed only by amending this ADR, with the case and the reason.

The guard of ADR-007 2.4, that an unread node kind is an error naming it (`construct.unsupported`), is not given by gram-frame at run time: its lowering has no diagnostic for an unknown kind, and the Relate profile sees the frame, not the tree. gram-frame 0.1.3 added a test of its own that fails when the pinned `tree-sitter-gram` has a node kind the lowering has not been checked against, which holds while the grammar pin is exact. relate-gram keeps its own `tree-sitter-gram` pin (2.4), so it keeps the equivalent test: the corpus run fails when the grammar produces a node kind outside a list kept in the tests, and a grammar bump cannot add a construct unnoticed.

### 2.3 The fixer moves second

`fix.rs` stays on the `tree-sitter` tree in the first stage, so `tree-sitter` and `tree-sitter-gram` remain direct dependencies and ADR-007 2.1 applies to it. The first stage replaces `syntax.rs`, `values.rs` and `plan.rs` and must pass all 206 cases, with the 55 fix cases as the guard that the fixer is unaffected.

The fixer moves to provenance in a later stage, after the first stage has merged, if the arrow brackets (`Arrow.brackets`), tag spans (`tag_span`) and array element spans (`array_items`) that gram-frame 0.1.1 added give the byte positions the fixes edit at, and the check that never puts a `// relate-gram:` comment line inside a multi-line string can be made from provenance. That check needs the span of every multi-line string in the file. gram-frame records the span of each top-level property value, each array element and, since 0.1.3, each entry of a map value (`PropProvenance.map_entries`: key span, value span, node kind, tag span and array items; gram allows a property value to be a map whose entries are scalars or arrays, and maps do not nest in maps). So every multi-line string in a file has a span, and the comment check can be made from provenance. One condition remains, and it is untested: whether the brackets, tag spans and array element spans give the exact positions the 55 fix cases edit at. If they do not, the fixer keeps its tree walk.

SPIKE-008 tested it. The brackets, tag spans, array element spans and identifier spans give every position the fixes edit at. One gap remains: gram-frame drops an element it rejects (a duplicate key, an invalid value, the second of two duplicate definitions) together with its provenance, so a multi-line string inside it has no span, and the comment line could be placed inside that string. The fixer therefore moves when gram-frame provides the span of every multi-line string, kept or dropped (the ask is drafted in `design/notes/2026-12-02-gram-frame-string-spans.md`), and relate-gram bumps its exact pin to that release (2.4). Until then the fixer keeps its tree walk. relate-gram does not write its own scan for fenced strings: the definition of a fenced string belongs with the grammar reader, and each other-language implementation (RFC-005) would otherwise write the scan again.

### 2.4 Versions

- **Pinning.** `gram-frame` is pinned to an exact version (`=0.1.3` for the first stage, `=0.1.4` for the fixer, `=0.1.5` for the array element tag span, gram-frame#7, `=0.1.6` since the runner moved, gram-frame#8 and #9) while it is 0.x. A bump is a deliberate change that reruns the whole test suite, the conformance collection and the performance check. gram-frame's own policy (`RELEASING.md`) lets a patch release before 1.0 change the public API and reported `line`, `column`, `message` and `help`, listed in its changelog; it keeps diagnostic `code` strings and byte `span`s stable without an ADR, and adds corpus cases only. It made a breaking change between 0.1.0 and 0.1.1 and a reported-column change in 0.1.2, so a range would let a release change relate-gram's positions.
- **tree-sitter-gram.** relate-gram keeps its own exact pin of `tree-sitter-gram`, which must equal the version gram-frame pins. The corpus tests (`tests/corpus.rs`, ADR-007 2.6) keep running against the submodule at that tag. A bump of the grammar is made together with the gram-frame release that adopts it.
- **Bugs.** A gram-frame defect that relate-gram hits is reported upstream with a failing case, and relate-gram stays on the last good pin until a fixed release exists. relate-gram does not carry a vendored copy.

### 2.5 The conformance runner and the two corpora

The conformance runner (ADR-015) moves from `relateby-gram` to gram-frame for reading `case.gram` and `expected.gram` in a last stage, after the first, so that the stages are independent. At the end the dev-dependencies on `relateby-gram` and `relateby-pattern` are removed. The independent checks of the case files remain `gram lint --strict`, run on `case.gram`, `expected.gram` and the vocabulary, and the `tree-sitter-gram` corpus run.

relate-gram's collection and gram-frame's `conformance/` corpus stay separate. They test different things: gram-frame's cases state the semantic rules in frame and diagnostic terms, relate-gram's state what Relate accepts, loads, exports and fixes. Neither is copied into the other. The collection's checks run `gram-frame check --strict` over the same files beside `gram lint --strict` (CI installs the `gram-frame-cli` version the library pins).

### 2.6 Constitution and earlier decisions

On acceptance:

- ADR-007 sections 2.2 to 2.4 (the malformed tree, what the loader reads, constructs outside the subset) are carried out by gram-frame together with the Relate profile for the check and load path, with the behavior of 2.2 and 2.4 unchanged. Section 2.1 (the loader parses with `tree-sitter` and `tree-sitter-gram`) held for `fix.rs` until the fixer moved (spec 008), and holds for no library code since. Section 2.5 (comments are ignored) and 2.6 (the corpus) are unchanged. ADR-007 gets a short pointer to this ADR.
- The Rust Constraints section of the constitution changes to: "The crate MUST depend on `relate` for the engine and on `gram-frame` for reading gram, and, while the fixer uses it, on `tree-sitter` and `tree-sitter-gram` (ADR-007, ADR-016); for the known tags, on `gram-value` (ADR-012) and, in tests only, on a gram reader to read the conformance collection (ADR-015, ADR-016); any other parser requires an ADR." This changes a constraint, so the version becomes 2.4.0.
- When the fixer moves (SPIKE-008, spec 008), the Rust Constraints sentence becomes: "The crate MUST depend on `relate` for the engine and on `gram-frame` for reading gram; for the known tags, on `gram-value` (ADR-012); and, in tests only, on `tree-sitter` and `tree-sitter-gram` (the corpus and the grammar node-kind guard) and on a gram reader to read the conformance collection (ADR-007, ADR-015, ADR-016); any other parser requires an ADR." The version becomes 2.5.0.
- `CLAUDE.md` (its Purpose and Parser bullets) and `docs/supported-gram.md` (if it names the parser) are updated in the same change as the code.
- RFC-005 5.5 describes the gram-frame design as "not yet a decision"; its wording is updated.

### 2.7 Left open

How Python and TypeScript implementations reach a semantic layer (bindings, a port tested against gram-frame's corpus, or neither) stays open (RFC-007 7.6) and belongs with RFC-005.

## 3. Alternatives Considered

3.1. **Keep the semantic layer in relate-gram.** Everything passes today. Rejected: the semantic rules of gram stay stated only as relate-gram's Rust, and each later implementation writes them again (RFC-007 6.1). It stays the fallback if the first stage cannot meet 2.2 or the performance threshold.

3.2. **Use gram-frame's built-in `property-graph` profile as relate-gram's policy.** Rejected: it rejects paths and errors on unresolved references, so it changes which files load (2.1).

3.3. **Move the front half and the fixer in one change.** Rejected: the fixer's provenance needs are only partly confirmed (2.3), and a single change would put 55 fix cases at risk behind an unproven dependency. Two stages isolate the risk and let the first merge without the fixer.

3.4. **Move the fixer first.** Rejected: the front half is most of the code and is the part the trial evidences; the fixer stage comes after it can be tested against a working front half.

3.5. **Put the Relate profile in gram-frame.** Rejected: the policy encodes what Relate accepts, and would then move with gram-frame's releases (RFC-007 6.4).

3.6. **Depend on a version range or a git revision of gram-frame.** Rejected: a 0.x library has already changed its public fields and its reported columns between patch releases, and the collection fixes positions to the byte. An exact pin makes each change visible.

3.7. **Wait for gram-frame 1.0.** Rejected: the first stage is the cheapest way to find what gram-frame still lacks, and an exact pin contains the risk (RFC-007 6.5).

## 4. Consequences

- About 1,240 lines (`syntax.rs`, `values.rs`, `plan.rs`) are replaced by the Relate profile and a mapping of the frame to the load plan. The semantic rules of gram are stated and tested in one place, shared by every consumer.
- relate-gram gains a dependency on a 0.x library maintained by the gram ecosystem. A defect there is outside relate-gram's control (2.4), and every bump needs a full run.
- `tree-sitter` stays a dependency until the fixer moves; the build still needs a C compiler (ADR-007). After the fixer moves, relate-gram names `tree-sitter` and `tree-sitter-gram` only as dev-dependencies; the grammar is still compiled as a dependency of `gram-frame`, so the C compiler stays a build requirement.
- Positions stay as they are, a requirement checked by the existing collection, not by new cases. The performance threshold (SC-006) and the load, export and fix behavior are untested over gram-frame; the first stage's tests establish them. If any fails, 3.1 is the fallback.
- gram-frame's `Frame` and provenance allocate more per element than relate-gram's own plan. The first stage measures the cost against SC-006 and `cargo bench --bench load_export` before merge.
- A defect of the case reader in the last stage could hide the same defect in the loader (both would read through gram-frame); the independent checks in 2.5 limit that.
- Two requests to gram-frame were answered in 0.1.3: provenance for the entries of a map value (2.3), and a grammar guard (a test of gram-frame's, not a run-time diagnostic, so relate-gram keeps its own, 2.2). gram-frame offers no run-time diagnostic for an unread node kind; with an exact grammar pin the test in 2.2 covers it.
- Follow-up work: a specification (Spec Kit, `specs/007-…`) and tasks for the first stage; the later fixer stage and the runner stage each get their own decision when reached, starting from the open check in 2.3; the pointer in ADR-007 and the RFC-005 wording update.

## 5. Related

- RFCs: RFC-007. It resolves RFC-007 7.1 (2.4), 7.2 (2.4), 7.3 (2.3, in part), 7.4 and 7.5 (2.5); 7.6 stays open (2.7).
- ADR-007 (parser path), ADR-013 (gram-value as the value model), ADR-015 (conformance collection), ADR-010 (fixing) and ADR-001 (identity and references) are affected or relied on.
- gram-frame's SPIKE-001 is the evidence for 2.2.
