# Feature Specification: The Conformance Runner over gram-frame (Stage 3)

**Feature Branch**: `stage-3-conformance-runner`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "implement the last stage of ADR-016 (section 2.5): move the conformance runner (`tests/conformance/`, ADR-015) from `relateby-gram` and `relateby-pattern` to gram-frame for reading `case.gram` and `expected.gram`, then remove both dev-dependencies."

This specification implements ADR-016 (accepted), the conformance runner's move of section 2.5, the last of its stages. It names the sections of ADR-016 and ADR-015 that decide each behavior and does not restate them; where they differ, the ADR wins. It changes how the runner reads the collection and nothing a case states about what relate-gram accepts, rejects, loads, exports or fixes. Stage 1 (spec 007) and stage 2 (spec 008) are merged. Runners and bindings for other languages (RFC-007 7.6), a copy of either corpus into the other, and any change to what relate-gram accepts are out of scope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Every case passes unedited (Priority: P1)

A maintainer who runs the conformance collection gets the same verdict for every case in both passes of the 16-bit flag. No `case.gram`, `expected.gram`, `input.txt`, `exported.txt` or `fixed.txt` is edited, and no case is added to the known-failures list.

**Why this priority**: the move is worth taking only if the collection, which is the contract other language runners will read, stays byte for byte what it is. ADR-016 section 2.2 treats a case that must change as a defect in the adoption.

**Independent Test**: run `tests/conformance.rs` and `tests/conformance16.rs`, and check that `git diff main -- conformance/` is empty.

**Acceptance Scenarios**:

1. **Given** the 214 cases, **When** each runs in both passes, **Then** it passes with the same result as on `main`.
2. **Given** the collection's own checks (`tests/conformance_checks.rs`: vocabulary, capabilities, known failures, `gram lint --strict`), **When** they run, **Then** they pass unchanged.
3. **Given** the Rust-only tests (`conformance_unit.rs`, `conformance_smoke.rs` and the rest), **When** the suite runs, **Then** each passes with its expectations unedited, or, where a test exists only to check the old reader, it is replaced by a test of the same behavior through the new one (US2).

---

### User Story 2 - A case file is read exactly as before (Priority: P1)

A person who writes a case sees the same rules applied to it: the header record gives requirements, settings and options with the same value kinds; an `expected.gram` is read under the rules of ADR-015 section 2.3 (every node defined once at top level, a relationship written singly, no paths, annotations, forward references, header record or map values); and a breach fails the case with the same message.

**Why this priority**: the case reader is the part of the runner that touches the other library, and a quiet difference in it would change what a case means.

**Independent Test**: the unit tests of the case reader and of the expected-graph reader, with every breach of the section 2.3 rules, plus a differential run: for every `case.gram` and `expected.gram` in the collection, the graph and settings read through gram-frame equal those read through `relateby-gram`, before the old reader is removed.

**Acceptance Scenarios**:

1. **Given** each `case.gram` in the collection, **When** its header is read, **Then** the doc comment, `requires`, `settings` and the case's expected results equal the old reader's (ADR-015 section 2.2).
2. **Given** each `expected.gram`, **When** it is read, **Then** the nodes, relationships, labels, properties and `@id`s equal the old reader's, with integers and decimals kept apart and tagged strings, arrays and symbols read as before.
3. **Given** an `expected.gram` that breaches a rule of section 2.3 (a path, a forward reference, an annotation, a header record with properties, a map value, a node defined twice with content), **When** it is read, **Then** the case fails with the message it has today. Two forms gram-frame cannot tell apart are the exception: a bare `(a)` before `(a:N)`, and an empty `{}` header (research items 2 and 6).
4. **Given** a property value on the expected side, **When** it is reduced to a `gram_value::Value` for comparison, **Then** the canonical text equals today's, for every value kind the table of ADR-015 section 2.3 lists.

---

### User Story 3 - The runner depends on one reader (Priority: P2)

A maintainer finds that the test dependencies name no `relateby-gram` and no `relateby-pattern`, so gram is read by one library, `gram-frame`, in the library, the fixer, the loader and the runner. The independent checks of the collection remain independent of the loader and of each other: `gram lint --strict` over `case.gram`, `expected.gram` and the vocabulary, and the `tree-sitter-gram` corpus run.

**Why this priority**: it is the purpose of the stage (ADR-016 section 2.5), and the pattern-rs crates were the second parser the constitution allowed only for the runner (ADR-015).

**Independent Test**: `cargo tree --all-targets` shows neither crate; `cargo test` passes, including `tests/corpus.rs` and the lint check.

**Acceptance Scenarios**:

1. **Given** `Cargo.toml`, **When** it is read, **Then** `relateby-gram` and `relateby-pattern` are gone and nothing under `tests/` names `gram_codec` or `pattern_core`.
2. **Given** `tests/conformance/expected.rs`, **When** it is read, **Then** it uses no `Pattern` or `Subject`.
3. **Given** the checks that need an independent reader, **When** the CI jobs run, **Then** `gram lint --strict` (with `CONFORMANCE_REQUIRE_LINT=1`) and the corpus run still execute.
4. **Given** a defect in how gram-frame reads a case file, **When** the loader would hide it by making the same mistake, **Then** the lint and corpus checks are the ones that expose it (the risk ADR-016 section 4 names, held by section 2.5).

---

### User Story 4 - The written rules say what is true (Priority: P3)

A reader of the constitution, ADR-015, `CLAUDE.md`, `conformance/README.md` and the docs finds the statements about who reads the collection match the code: gram-frame, with the lint and the corpus as independent checks.

**Why this priority**: ADR-016 section 4 lists these updates as follow-up work of the stages.

**Independent Test**: read the documents against the final code.

**Acceptance Scenarios**:

1. **Given** the constitution's Rust Constraints, **When** the stage merges, **Then** the clause for a gram reader that reads the conformance collection is removed because `gram-frame` already covers it, and the version is raised as the amendment rule requires.
2. **Given** ADR-015, **When** the stage merges, **Then** a short pointer to ADR-016 section 2.5 says the Rust runner reads the collection through gram-frame (the decision of ADR-015 stands).
3. **Given** `CLAUDE.md`, **When** the stage merges, **Then** its Parser bullet no longer says the runner reads case files with `relateby-gram`.
4. **Given** `conformance/README.md`, **When** the stage merges, **Then** it says what a runner needs to read the collection without naming the pattern-rs crate as the Rust runner's reader.

---

### Edge Cases

- A `case.gram` with a leading doc comment: the comment is the case's description and is not part of the record.
- A `case.gram` whose header record is absent or empty is read as no requirements and no settings, as today.
- A setting or `requires` value that is an integer, a string or an array keeps its kind; an integer is never read as a decimal.
- A property whose value is a map, a range or a measurement in `expected.gram` is a breach with today's message; gram-frame reads a map value, so the check moves to the reader's output, not to the parser.
- An `expected.gram` identifier written as a symbol or as a quoted string reads as the same `@id`.
- A relationship in `expected.gram` written with a non-forward arrow or a chain is a breach of the single-relationship rule, as today.
- A `case.gram` or `expected.gram` with a syntax error fails the case with the file's name and the diagnostic, as today.
- The vocabulary and capabilities files are checked by the lint and by their own test and are not read by the runner through gram-frame unless they are today.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The runner MUST read `case.gram` and `expected.gram` through `gram-frame` (ADR-016 section 2.5), and MUST NOT depend on `relateby-gram` or `relateby-pattern` after the stage.
- **FR-002**: Every case in both passes MUST give the verdict it gives on `main`; nothing under `conformance/` MUST change (apart from the README), and the known-failures list MUST NOT grow (ADR-015). The one reader behavior that differs is on input no case contains: gram-frame does not see a bare `(a)` before `(a:N)` as a second definition, nor an empty `{}` header, so `expected.gram` accepts both (research items 2 and 6).
- **FR-003**: The rules for reading `expected.gram` (ADR-015 section 2.3) MUST be enforced on gram-frame's output with the same failures and messages.
- **FR-004**: The reduction of an expected-side property value to a `gram_value::Value` MUST give the same canonical text as today for every value kind.
- **FR-005**: `gram lint --strict` over the case files and the vocabulary, and the `tree-sitter-gram` corpus run, MUST remain, and CI MUST still require the lint (ADR-016 section 2.5).
- **FR-006**: The constitution's Rust Constraints, ADR-015's pointer, `CLAUDE.md` and `conformance/README.md` MUST be updated as User Story 4 says, and the constitution's version raised.
- **FR-007**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` MUST pass.
- **FR-008**: A property of gram-frame the runner needs and the pinned version lacks MUST be written up for gram-frame with an example, and the runner MUST NOT keep its own scan (as FR-008 of spec 008). The two such properties (every appearance of an identifier; whether a header record was written) are drafted in `design/notes/2026-12-03-gram-frame-presence-facts.md`; filing them is the owner's decision, so until then their two checks are the documented limits above.

### Key Entities

- **Case**: a directory of `case.gram` and the files beside it, of kind `reject`, `load`, `export` or `fix` (ADR-015 section 2.2).
- **Header record**: row 0 of the frame for a case file; it holds `requires`, `settings` and the case's expected results.
- **Expected graph**: the nodes and relationships read from `expected.gram` and compared with the loaded database through canonical value text (ADR-015 section 2.3).
- **Independent check**: a check of the case files that does not read them through gram-frame: `gram lint --strict` and the `tree-sitter-gram` corpus.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 214 cases pass in both passes, and `git diff main -- conformance/` is empty apart from `conformance/README.md`.
- **SC-002**: For every `case.gram` and `expected.gram` in the collection, the new reader's result equals the old reader's (checked once, before the old reader is removed, and recorded in the plan's research).
- **SC-003**: `cargo tree --all-targets` lists neither `relateby-gram` nor `relateby-pattern`, and no file under `tests/` names `gram_codec` or `pattern_core`.
- **SC-004**: The independent checks run: the lint check passes with `CONFORMANCE_REQUIRE_LINT=1` and `tests/corpus.rs` passes.
- **SC-005**: `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` pass.

## Assumptions

- gram-frame 0.1.5 reads a case file: row 0 holds the header record (a `gram_value::Map`), the other rows are the elements, and property values are `gram-value` values, so the expected-side value table shrinks to a check that the value is allowed (a map, range or measurement is a breach).
- The pattern-rs reader and gram-frame read integers and decimals, tagged strings, arrays and symbols in the same way for the shapes a case uses; the differential run of SC-002 checks it before the old reader goes.
- A symbol value (`k: abc`) read by gram-frame is a string or a distinct kind in `gram-value`; the plan settles which, and the reduction matches today's canonical text.
- The crate version rises with the stage only at release time, not in this change.
- The `gram` tool stays a CI prerequisite for the lint check (`cargo install gram-data --locked --version 0.7.0`).
