# Feature Specification: The Fixer over gram-frame Provenance (Stage 2)

**Feature Branch**: `stage-2-fixer-over-provenance`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "implement stage 2 of ADR-016: move the fixer (`src/fix.rs`) from the tree-sitter tree to gram-frame provenance, pinned `=0.1.4`, whose `Provenance::string_spans()` lists every multi-line string (SPIKE-008, gram-frame issue #5). Then remove `tree-sitter` and `tree-sitter-gram` as library dependencies."

This specification implements ADR-016 (accepted), the fixer's move of section 2.3 as amended after SPIKE-008. It names the sections of ADR-016 that decide each behavior and does not restate them; where they differ, ADR-016 wins. It changes how the fixer reads a file and nothing a user can observe about what it fixes or annotates, except that a comment line is never placed inside a multi-line string, which holds now only for files the tree-sitter tree could parse. Stage 1 (spec 007) is merged. The conformance runner's move (ADR-016 section 2.5), bindings for other languages (RFC-007 7.6) and any change to what relate-gram accepts or fixes are out of scope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The fixer makes the same fixes at the same positions (Priority: P1)

A person who runs `relate-gram fix` gets the same corrected file and the same remaining-error annotations as before: the same edits at the same byte positions, for every fix kind (a missing relationship type, an undirected or bidirectional arrow, a fat or wavy arrow, a double colon, an octal literal, a mixed array, a tag).

**Why this priority**: the move is only worth taking if it is invisible. ADR-016 section 2.2 treats a case that must change as a defect in the adoption.

**Independent Test**: run the 55 `fix` cases and the whole conformance collection in both passes of the 16-bit flag, and `tests/fix.rs`, with no case or expectation edited.

**Acceptance Scenarios**:

1. **Given** the 55 `fix` cases, **When** each runs, **Then** it passes with an unedited expectation (ADR-016 section 2.3).
2. **Given** the 81 `reject`, 33 `load` and 37 `export` cases, **When** they run, **Then** they pass unchanged in both passes.
3. **Given** `tests/fix.rs`, `tests/cli.rs` and the other Rust-only tests, **When** the suite runs, **Then** each passes with its expectations unedited.
4. **Given** an arrow with brackets, an arrow without, a quoted relationship identifier, an empty `[ ]`, a left arrow and a chain of hops, **When** a type or direction is fixed, **Then** the edit is at the position the tree walk used (SPIKE-008 section 4).

---

### User Story 2 - A comment line never lands inside a multi-line string (Priority: P1)

A person whose file has an error on or after the first line of a multi-line string, in any element, including one gram-frame rejects, gets the remaining-error comment above the whole statement, never inside the string.

**Why this priority**: this is the case that made provenance alone insufficient (SPIKE-008 section 4); gram-frame 0.1.4 lists every multi-line string, kept or dropped (ADR-016 section 2.3).

**Independent Test**: new `fix` cases for a string in each kind of dropped element, with the expected annotated output.

**Acceptance Scenarios**:

1. **Given** `(a {s: ```` ``` ````...text...```` ``` ````, k: 1, k: 2})`, with the duplicate key on the line that closes the string, **When** annotations are added, **Then** the comment line is above the first line of the statement.
2. **Given** a multi-line string in an element dropped for an invalid value, for a second definition of an identifier, and for a containment cycle, **When** annotations are added, **Then** no comment line starts inside the string.
3. **Given** a multi-line string in a file with a syntax error, **When** annotations are added, **Then** the behavior is the same as today, namely nothing is fixed and the syntax error is not annotated (the file is not annotated while its syntax is broken; the case records the current behavior).
4. **Given** a tagged fenced string (```` ```md ````) in a kept element, **When** annotations are added, **Then** the result equals today's.

---

### User Story 3 - The library no longer builds a grammar (Priority: P2)

A maintainer finds that relate-gram's library depends on `gram-frame` and no longer on `tree-sitter` or `tree-sitter-gram`, so the library names the grammar nowhere in its own code or manifest. (The grammar is still compiled, as a dependency of `gram-frame`, so the C compiler stays a build requirement.) The corpus and grammar-guard tests keep the grammar as a test-only dependency.

**Why this priority**: it is the purpose of moving the fixer (ADR-016 section 2.3, and the dependency note of section 4).

**Independent Test**: `cargo tree -e normal` shows neither crate beneath relate-gram directly; `cargo test` passes, including `tests/corpus.rs` and `tests/grammar_kinds.rs`.

**Acceptance Scenarios**:

1. **Given** `Cargo.toml`, **When** it is read, **Then** `tree-sitter` and `tree-sitter-gram` are dev-dependencies, `tree-sitter-gram` keeps its exact pin equal to the version gram-frame pins, and `gram-frame` is pinned `=0.1.4` (ADR-016 section 2.4).
2. **Given** `src/fix_tree.rs`, **When** the stage is done, **Then** it is deleted and no library source names `tree_sitter`.
3. **Given** the corpus run over the tree-sitter-gram submodule, **When** it runs, **Then** it passes at the pinned tag.

---

### User Story 4 - The written rules say what is true (Priority: P3)

A reader of the constitution, ADR-007, `CLAUDE.md` and the docs finds the parser statements match the code: gram-frame reads gram everywhere in the library, and tree-sitter appears only in tests.

**Why this priority**: ADR-016 section 4 lists these updates as follow-up work of the stages.

**Independent Test**: read the four documents against the final code.

**Acceptance Scenarios**:

1. **Given** the constitution's Rust Constraints, **When** the stage merges, **Then** they no longer list `tree-sitter` as a library dependency, say that tests use the grammar for the corpus and the node-kind guard, and the constitution's version is raised as its amendment rule requires.
2. **Given** ADR-007 section 2.1, **When** the stage merges, **Then** its pointer says it no longer holds for any library code.
3. **Given** `CLAUDE.md`, **When** the stage merges, **Then** its Parser bullet no longer says the fixer reads the tree.
4. **Given** `docs/`, **When** the stage merges, **Then** nothing in them mentions the tree-sitter dependency of the fixer, and the supported-gram table is unchanged (no rule or code changed).

---

### Edge Cases

- A leading byte order mark: edit positions count it and columns skip it, as today (ADR-016 section 2.2).
- A file with a syntax error is not fixed, as today.
- A file with CRLF line endings keeps its line ending in the inserted comment lines.
- A multi-line string whose text contains `//` or a fence-like backtick sequence is one string, however many lines.
- A diagnostic on the first line of a statement that begins inside a string (the closing fence line) moves the comment above the string's first line, and repeatedly when strings nest in successive statements on one line.
- An array element with a tag has no tag span in provenance; the tag is read from the element's own text only when it is exact (a symbol before the backtick, or after the fence and before a line break). Otherwise the tag stays unfixed and marked (SPIKE-008 section 4).
- A relationship written without brackets and one written with an empty `[ ]` insert the type at different positions, as today.
- A file with no errors is returned unchanged, as today.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The fixer MUST read gram through gram-frame provenance, and `string_spans()` MUST be the source of the multi-line string ranges for placing comment lines (ADR-016 section 2.3).
- **FR-002**: Every fix and annotation MUST be at the byte position and have the text it has today; all 206 cases and the Rust-only tests MUST pass with unedited expectations.
- **FR-003**: A comment line MUST NOT start inside a multi-line string, in a kept or dropped element; cases for a duplicate key, an invalid value, a second definition and a containment cycle MUST be added to the conformance collection (ADR-015 form).
- **FR-004**: A file with a syntax error MUST behave as today.
- **FR-005**: `gram-frame` MUST be pinned `=0.1.4`, which is already in `Cargo.toml` on this branch; `tree-sitter` and `tree-sitter-gram` MUST move to dev-dependencies and `src/fix_tree.rs` MUST be removed (ADR-016 section 2.4).
- **FR-006**: The constitution's Rust Constraints, ADR-007 section 2.1's pointer, `CLAUDE.md` and the docs MUST be updated as User Story 4 says, and the constitution's version raised.
- **FR-007**: `scripts/check-public-api.sh`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the performance test and the benchmark MUST pass; the fixer's timing on a large file MUST be recorded before and after.
- **FR-008**: A property of provenance the fixer needs and gram-frame 0.1.4 lacks MUST be reported upstream with a failing case, and the fixer MUST NOT keep its own scan (ADR-016 section 2.3).

### Key Entities

- **Provenance**: gram-frame's record of where each element, arrow, property value, tag and array item was written (ADR-016 section 2.3).
- **String span list**: `Provenance::string_spans()`, the byte span of every multi-line string, kept or dropped.
- **Edit**: a replacement of a byte range with text, as the fixer produces today.
- **Fix case**: a conformance case that gives an input, the options, the expected fixed text and the remaining errors (ADR-015).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 206 existing cases pass in both flag passes with none edited; all new cases for strings in dropped elements pass.
- **SC-002**: With the new cases, each of the four dropped-element kinds has at least one case in which the diagnostic's line starts inside a string, and the expected output puts the comment above the statement.
- **SC-003**: The library's normal dependency tree has no `tree-sitter` or `tree-sitter-gram`, and the suite passes including the corpus and the grammar guard.
- **SC-004**: Fixing a 10,000-element file takes no more than 1.5 times the time before the change, and under 10 seconds in release mode.
- **SC-005**: About 70 lines of the tree-walk reading are gone (`src/fix_tree.rs`) and nothing in the library scans for fences itself.
- **SC-006**: `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` pass.

## Assumptions

- `gram-frame` 0.1.4 passes the whole suite unchanged; checked on this branch (commit `e191ed9`) before the spec.
- `string_spans()` covers strings in text with syntax errors (gram-frame 0.1.4 changelog), but the fixer fixes nothing in such a file, so the case records today's behavior.
- A diagnostic span from the check (position and byte range) is enough to find the row to edit by containment in the row's arrow span; if a fix needs a position provenance lacks, FR-008 applies.
- The crate version rises with the stage as a pre-1.0 minor release only at release time, not in this change.
- The fixer's own entry point and options are unchanged; `src/fix.rs` keeps its public items.
