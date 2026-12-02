# Feature Specification: Reading Gram Through gram-frame (Stage 1)

**Feature Branch**: `spec-007-gram-frame-stage-1`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "implement stage 1 of ADR-016: replace relate-gram's own semantic layer (`syntax.rs`, `values.rs`, `plan.rs`) with gram-frame and a Relate profile, for the check and load path. The fixer stays on the tree-sitter tree, the conformance runner stays on `relateby-gram`, export is unchanged."

This specification implements ADR-016 (accepted), stage 1 of the staging in its section 2.3. It names the sections of ADR-016 that decide each behavior and does not restate them; where they differ, ADR-016 wins. It changes how a gram file is read and nothing a user can observe about what is accepted, rejected, loaded or exported. The fixer's move (ADR-016 section 2.3, second stage), the conformance runner's move (section 2.5, last stage), runners and bindings for other languages (RFC-007 7.6), and any change to what relate-gram accepts are out of scope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A file is checked and loaded with the same results as before (Priority: P1)

A person who checks, loads or fixes gram files gets exactly the diagnostics, graphs and exit codes they got before: the same codes, messages, lines, columns and byte offsets, and the same graph in the database. Nothing in the 206-case conformance collection or the Rust-only tests needs an edit.

**Why this priority**: the stage is only worth taking if it is invisible. ADR-016 section 2.2 makes the collection the check and treats a case that must change as a defect in the adoption.

**Independent Test**: run the conformance collection in both passes of the 16-bit flag and the whole test suite, with no case or expectation edited.

**Acceptance Scenarios**:

1. **Given** the 81 `reject` cases, **When** each is checked and loaded, **Then** the errors equal the case's errors exhaustively, by code, line, column and byte offset (ADR-016 section 2.2).
2. **Given** the 33 `load` cases and the 37 `export` cases, **When** they run, **Then** each loaded graph equals its `expected.gram` and each export equals its `exported.txt`, byte for byte.
3. **Given** the 55 `fix` cases, **When** they run, **Then** each passes with the fixer unchanged, which shows the fixer is unaffected by the new reader (ADR-016 section 2.3).
4. **Given** a Rust-only test of behavior (the contract, position, round-trip, corpus and command tests), **When** the suite runs, **Then** it passes with its expectations unedited.
5. **Given** a test that reached the replaced modules through the crate's test-support re-exports, **When** the modules are gone, **Then** the test is pointed at the same behavior through the check entry point and keeps its expected values.

---

### User Story 2 - Every gram-frame diagnostic has a mapped relate-gram result (Priority: P1)

A maintainer sees one table that says what each gram-frame diagnostic becomes in relate-gram: its code, and the position it is reported at. A gram-frame code with no row is not silently lost, and a gram-frame release that adds a code fails a test until the code is mapped.

**Why this priority**: the mapping is the seam between the two libraries; a gap there shows up as a wrong or missing error only for the input that hits it.

**Independent Test**: run the mapping test; add a code to the list it compares against and see it fail.

**Acceptance Scenarios**:

1. **Given** the mapping table of ADR-016 section 2.2, **When** a gram-frame diagnostic of each listed code occurs, **Then** relate-gram reports the mapped code at the position the table names, with `related` locations carried as the "first defined here" or "first written here" positions the library reports today.
2. **Given** a gram-frame `invalid-value` diagnostic, **When** the check reads the property's provenance, **Then** it reports the matching `value.*` code at the value's span, with Relate's own tag and embedding checks applied on top (ADR-016 section 2.2).
3. **Given** a gram-frame `unresolved-member` diagnostic, **When** it occurs, **Then** relate-gram reports `construct.subject-pattern` (ADR-016 section 2.2).
4. **Given** the list of every code gram-frame can emit, **When** the mapping test runs, **Then** each code is mapped or listed as handled elsewhere, and a code outside the list fails the test.
5. **Given** a syntax error or a missing token, **When** the check runs, **Then** it stops there and reads no value from the malformed tree (ADR-016 section 2.2).
6. **Given** a reference-only node, **When** a file is loaded, **Then** the warning `id.reference-only` is reported at the position the library reports today, which this stage confirms against the cases (ADR-016 section 2.2).

---

### User Story 3 - A construct the grammar adds cannot load unnoticed (Priority: P1)

A maintainer who bumps the tree-sitter-gram pin finds out in the test run, not in a user's data, when the grammar has a syntax node kind the reader has not been checked against.

**Why this priority**: the run-time guard of ADR-007 section 2.4 (`construct.unsupported`) is not available through gram-frame; ADR-016 section 2.2 replaces it with a test.

**Independent Test**: add an unlisted kind to the grammar's node list in a test fixture and see the test fail with the kind named.

**Acceptance Scenarios**:

1. **Given** the node kinds of the pinned grammar, **When** the test runs, **Then** it passes when every named kind is in the list of kinds the reader handles or ignores on purpose, and fails naming each kind outside the list.
2. **Given** a listed kind the grammar no longer has, **When** the test runs, **Then** it fails, so the list does not grow stale.
3. **Given** the `construct.annotation`, `construct.subject-pattern`, `construct.double-colon` and `construct.unsupported` cases of the collection, **When** they run, **Then** they pass with the codes and positions they expect.

---

### User Story 4 - The cap on reported errors is applied by relate-gram (Priority: P2)

A person who sets `max_diagnostics` gets at most that many errors, in source order, and the total found before the cap is still reported, as it is today.

**Why this priority**: gram-frame reports all of its diagnostics; the cap and the total belong to relate-gram (ADR-016 section 2.1).

**Independent Test**: check a file with more errors than the cap; compare the listed errors and the total with the capped `reject` cases.

**Acceptance Scenarios**:

1. **Given** a file with more errors than `max_diagnostics`, **When** it is checked, **Then** the first errors in source order are listed up to the cap and the total counts all of them.
2. **Given** `max_diagnostics` of 0 or the default, **When** it is checked, **Then** the behavior equals today's (the existing cap cases pass).
3. **Given** the cap, **When** gram-frame's diagnostics and the profile's are combined, **Then** the order is source order and the cap applies to the combined list.

---

### User Story 5 - The cost is measured and stays within the threshold (Priority: P2)

A maintainer sees that reading through gram-frame loads a 10,000-element file, and exports a database of the same size, in under 10 seconds, and sees the timings next to the old ones.

**Why this priority**: ADR-016 section 4 lists the performance threshold as untested over gram-frame and names the fallback if it fails.

**Independent Test**: run the performance test and the benchmark; compare with the numbers recorded before the change.

**Acceptance Scenarios**:

1. **Given** a file of 10,000 elements, **When** it is loaded, **Then** the time is under 10 seconds (SC-006 of spec 001), measured by the existing release-mode test.
2. **Given** `cargo bench --bench load_export`, **When** it runs before and after, **Then** both timings are recorded in `tasks.md`.
3. **Given** the 50,000-element and the typed-value and embedding performance tests, **When** they run, **Then** they pass within their existing limits.
4. **Given** a load that exceeds the threshold, **When** the stage cannot be tuned, **Then** the fallback of ADR-016 section 4 applies and the stage is not merged.

---

### User Story 6 - The dependency is pinned and the old reader is gone (Priority: P3)

A maintainer finds `gram-frame` pinned to one exact version, the three replaced modules removed, and the public-API check, the formatting and the lint checks still passing.

**Why this priority**: the exact pin is what makes each gram-frame change visible (ADR-016 section 2.4), and the removal is what makes the move real.

**Independent Test**: read `Cargo.toml` and run the whole suite plus `scripts/check-public-api.sh`.

**Acceptance Scenarios**:

1. **Given** `Cargo.toml`, **When** it is read, **Then** gram-frame is pinned `=0.1.3`, `tree-sitter` and `tree-sitter-gram` remain direct dependencies for the fixer, and `tree-sitter-gram` stays equal to the version gram-frame pins (ADR-016 section 2.4).
2. **Given** `src/syntax.rs`, `src/values.rs` and `src/plan.rs`, **When** the stage is done, **Then** none of them remains and nothing else duplicates what they did.
3. **Given** the corpus run over the tree-sitter-gram submodule, **When** it runs, **Then** it passes against the submodule at the pinned tag.
4. **Given** the files of the repository that describe the parser (`CLAUDE.md`, `docs/`), **When** the stage merges, **Then** they say which layer does what, and the "migration is staged" note of `CLAUDE.md` records that stage 1 is done.

---

### Edge Cases

- A file with a leading byte order mark reports columns that skip it and byte offsets that count it, as today (gram-frame 0.1.2 and ADR-016 section 2.2).
- Input that is not valid UTF-8 is refused with `input.encoding` before gram-frame reads anything, and a load inside a transaction is refused with `load.in-transaction`; neither is a gram-frame diagnostic (ADR-016 section 2.1).
- A reload that meets an existing database element reports the `match.*` codes from the database check, which gram-frame does not know about.
- A path of several hops loads as shorthand, and a bare reference to a node never defined loads as a warning, not an error, though gram-frame's own property-graph profile would reject both (ADR-016 section 2.1).
- A file with a top-level record is checked for its `kind` and its properties are reported as not stored, as today.
- Properties of an element load in source order, taken from provenance, including repeated keys reported as `key.duplicate`.
- A value `gram-value` rejects is reported as the `value.*` code of the same case, not as a generic error (ADR-016 section 2.2).
- A syntax error inside a file that also has valid parts reports the syntax error only; no partial load happens.
- A gram-frame diagnostic whose span is empty or on a line break is reported at the position of today's equivalent, found by the collection.
- The `max_diagnostics` cap and the total count agree when there is exactly one error more than the cap, and when there are none.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The check and load path MUST read gram through gram-frame, then apply a Relate profile, as ADR-016 section 2.1 divides the work; the fixer, the exporter and the conformance runner MUST NOT change.
- **FR-002**: Every diagnostic MUST keep its code, message and position, and every case of the collection and every Rust-only test MUST pass with its expectations unedited, except the re-pointing of tests that reached the replaced modules (ADR-016 section 2.2).
- **FR-003**: The mapping of gram-frame diagnostics to relate-gram codes MUST be the table of ADR-016 section 2.2, with `unresolved-member` mapped to `construct.subject-pattern` and `invalid-value` read through provenance.
- **FR-004**: A test MUST list every code gram-frame emits and fail when one is neither mapped nor listed as handled elsewhere.
- **FR-005**: The guard of ADR-007 section 2.4 MUST be kept by a test over the pinned grammar's node kinds that fails naming a kind outside the handled list and a listed kind the grammar lacks (ADR-016 section 2.2).
- **FR-006**: relate-gram MUST apply `max_diagnostics` and count the total over the combined diagnostics of gram-frame and the profile, in source order (ADR-016 section 2.1).
- **FR-007**: Input handling that is not gram (UTF-8 validity, refusal inside a transaction, the `match.*` database checks) MUST stay in relate-gram and run as before (ADR-016 section 2.1).
- **FR-008**: The checked frame MUST be mapped to the load plan the loader already executes, with properties in source order from provenance; load and export results MUST equal today's (ADR-016 section 2.1).
- **FR-009**: The position of `id.reference-only`, and each position the trial did not cover, MUST be confirmed by the cases; one that cannot be kept MUST be changed only by amending ADR-016, with the case and the reason (ADR-016 section 2.2).
- **FR-010**: `gram-frame` MUST be pinned `=0.1.3`; `tree-sitter-gram` MUST keep an exact pin equal to gram-frame's, and the corpus tests MUST keep running against the submodule at that tag (ADR-016 section 2.4).
- **FR-011**: `src/syntax.rs`, `src/values.rs` and `src/plan.rs` MUST be removed in the same change, and `scripts/check-public-api.sh`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` MUST pass.
- **FR-012**: The performance test, the benchmark and the typed-value and embedding limits MUST pass, and the timings before and after MUST be recorded in `tasks.md` (ADR-016 section 4).
- **FR-013**: `docs/supported-gram.md` MUST be unchanged unless a rejection rule or diagnostic code changed, and `CLAUDE.md` MUST record that stage 1 is done.

### Key Entities

- **Frame**: gram-frame's flat table of the elements of a file, with typed values, resolved identifiers and provenance (ADR-016 section 1).
- **Relate profile**: the pass over the frame that applies the strictness rule and reports relate-gram's own diagnostics (ADR-016 section 2.1).
- **Mapping table**: the correspondence of gram-frame diagnostic codes to relate-gram codes and positions (ADR-016 section 2.2).
- **Load plan**: the list of nodes and relationships the loader executes, built from the checked frame (ADR-016 section 2.1).
- **Handled-kind list**: the list of grammar node kinds the reader reads or ignores on purpose, which the guard test compares with the grammar (ADR-016 section 2.2).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 206 cases of the conformance collection pass in both passes of the 16-bit flag, and none is edited; the 81 `reject` cases match on code, line, column and byte offset.
- **SC-002**: The Rust-only tests pass with their expectations unedited; the count of tests re-pointed away from the replaced modules is recorded in `tasks.md` with each reason.
- **SC-003**: A 10,000-element file loads, and a database of the same size exports, in under 10 seconds in release mode, and the benchmark timings before and after are recorded.
- **SC-004**: Every code gram-frame emits is mapped or listed, the grammar guard names an unlisted kind, and each test fails when its input is altered to a fault.
- **SC-005**: `src/syntax.rs`, `src/values.rs` and `src/plan.rs` are gone, about 1,240 lines fewer, and the Relate profile and the plan mapping are the only new reading code.
- **SC-006**: The full suite (`cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`) passes, and the corpus run passes at the pinned grammar tag.
- **SC-007**: Each position the trial did not cover (`id.reference-only` and the load, export and fix behavior) is confirmed by a passing case, or listed with a proposed ADR amendment.

## Assumptions

- gram-frame 0.1.3 and `gram-value` 0.2 resolve beside `relate`, `tree-sitter` 0.25 and `tree-sitter-gram` 0.7.0 (checked by gram-frame's own pins; not yet compiled into this crate).
- The modules `syntax`, `values` and `plan` are public in the crate today. They are removed with this stage; library users of those paths are not kept, and the crate's version is raised as a pre-1.0 minor release. This is a default; if the paths must stay as thin wrappers, the plan records it.
- The test-support re-exports (`parse`, `Syntax`, `SyntaxFailure`) are test-only; re-pointing the one test that uses them is not an edit of an expectation.
- A gram-frame diagnostic position that differs from today's for a case the trial did not cover is a defect in the profile until proven otherwise (ADR-016 section 2.2), and is fixed in the profile or reported upstream with a failing case (ADR-016 section 2.4).
- The fixer keeps its own tree walk and reads the same grammar; nothing in this stage depends on the second-stage question of whether provenance gives its edit positions (ADR-016 section 2.3).
- The release-mode performance test measures 10,000 elements as spec 001's SC-006 defines it; the before timings are taken from the current `main` before any change.
