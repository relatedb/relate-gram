# Feature Specification: The Canonical Form, Its Writer, the Drift Check and the Stream

**Feature Branch**: `rfc-009-increment-2-canonical`

**Created**: 2026-12-23

**Status**: Implemented

**Input**: User description: "Increment 2 of the RFC-009 implementation plan, implementing ADR-021 (accepted): the canonical form for graphs kept in files. Rust only first. One canonical writer; `export --canonical` and `normalize --canonical`; the stream with `export --lines` and `normalize --lines`; the drift check `check --canonical` with `canonical.drift` and its fix in `relate-gram fix`; the default of `export` unchanged until increment 3; conformance cases and a demo; the docs table row. Out of scope: the layout directory, `export --dir`, storage rules, directory inputs to `check`, minted identifiers, the declared embedding index."

This specification implements ADR-021 (accepted) in the Rust crate and the `relate-gram` command, as increment 2 of the implementation plan (`design/notes/2026-12-20-rfc-009-implementation-plan.md`). It names the sections of ADR-021 that decide each behavior and does not restate them; where they differ, ADR-021 wins. Without the new options, nothing a user can observe changes, and the default form of `export` does not change in this increment (ADR-021 section 2.6, constitution principle II). The Python and TypeScript packages, the layout directory, the storage rules and minted identifiers are out of scope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A one-property edit is a one-line diff (Priority: P1)

A person keeps a gram graph in git and writes it with `relate-gram export --canonical` or `normalize --canonical`. They change one property of one element and commit. The change is one changed line, and two people who change different properties of the same element merge without a conflict.

**Why this priority**: this is the reason the form exists. The scenario harness of increment 1 measures it against the baseline of 3 clean merges in 16.

**Independent Test**: write a small graph, change one property, compare the two files with `diff`; run the harness with a canonical column.

**Acceptance Scenarios**:

1. **Given** a graph in a database, **When** `export --canonical` runs, **Then** the output is the text of ADR-021 sections 2.1 to 2.3 and parses to the same graph.
2. **Given** a file written by `export --canonical`, **When** one property value changes and the file is written again, **Then** the two files differ in one line.
3. **Given** the scenario harness, **When** it runs with the canonical form as the graph form, **Then** it reports more clean merges than the 3 of 16 on today's export, and the damage cases are still caught by `check --join`.
4. **Given** a file, **When** `normalize --canonical` runs on it twice, **Then** the two outputs are identical bytes.

---

### User Story 2 - A check tells me a file is not canonical (Priority: P1)

A team that keeps canonical files runs `relate-gram check --canonical` on them in a hook or a CI job. A file that someone edited by hand, or wrote with a tool that writes another layout, is reported with the first line that differs and the line expected, and the command exits with status 1.

**Why this priority**: the form only holds if drift is reported; every writer is asked to produce it, and a check is what makes that enforceable (RFC-009 question 7.4).

**Independent Test**: give `check --canonical` a canonical file and a file with one drift of each kind, and compare the diagnostics and statuses.

**Acceptance Scenarios**:

1. **Given** a canonical file, **When** `check --canonical` runs, **Then** it reports nothing and the status is 0.
2. **Given** a file with the same graph in another layout (properties on one line, keys out of order, a comment), **When** it runs, **Then** it reports `canonical.drift` with the file, the first differing line and the line expected, and the status is 1 (ADR-021 section 2.5).
3. **Given** a file with a parse error, **When** it runs, **Then** it reports the parse error and no drift.
4. **Given** several inputs read with `--join`, **When** `--canonical` is also given, **Then** the drift check runs on each file and the cross-file findings are unchanged.
5. **Given** a file that is not canonical, **When** `check` runs without `--canonical`, **Then** the output and status are what they are today.

---

### User Story 3 - Fix a file into canonical form without a database (Priority: P2)

A person has files written by hand or by another tool. They run `relate-gram fix` on a file, or `normalize --canonical`, and get the canonical text. Identifiers, the top-level record, anonymous elements, and the difference between a definition and a reference all stay as they were written.

**Why this priority**: a team adopting the form needs a way to convert what it has; the drift check is only usable with one.

**Independent Test**: fixture files covering the cases below, with expected canonical text, as fix and normalize cases.

**Acceptance Scenarios**:

1. **Given** a file with a top-level record and identified elements in any order and layout, **When** it is fixed, **Then** the output has the record first, the elements in the order of ADR-021 section 2.2, and the same graph (ADR-021 section 2.4).
2. **Given** a node written as a reference, `(a)`, and another written as an empty definition, `(a {})`, **When** the file is fixed, **Then** each keeps its form and the strict check of the result gives the same findings as the strict check of the input.
3. **Given** a path through an anonymous node, **When** it is fixed, **Then** the path is written whole as one unit, and its place among the anonymous elements follows ADR-021 section 2.2.
4. **Given** a file with comments, **When** it is fixed, **Then** they are removed, and the fix is listed as one that loses comments (ADR-021 section 2.5).
5. **Given** a file that is already canonical, **When** it is fixed, **Then** it is unchanged.

---

### User Story 4 - A one-line-per-element stream for line tools (Priority: P2)

A person pipes a graph to `grep`, `sort` or another tool, or hands it to an agent writing in bulk. They run `export --lines` on a database or `normalize --lines` on a file, and get the same elements in the same order with each element on one line.

**Why this priority**: the canonical files have 5.5 lines per element, which line tools do not suit; ADR-021 section 2.6 makes the stream their format.

**Independent Test**: for a graph, compare the stream with the canonical text and with the load of each.

**Acceptance Scenarios**:

1. **Given** a database, **When** `export --lines` runs, **Then** each element is on one line, in the order of the canonical text, with no blank line.
2. **Given** a canonical file, **When** `normalize --lines` runs on it, **Then** the elements are those of the file, in the same order, one per line.
3. **Given** the stream and the canonical text of one graph, **When** both are loaded, **Then** they give the same graph.

---

### User Story 5 - A demo of canonical files and drift (Priority: P3)

A reader of the demos folder runs a short workflow: a graph is exported in canonical form, one property is edited on two branches, git merges them cleanly, and `check --canonical` and `check --join` pass; a hand-edit then makes a file drift and the check shows the line. The demo has an `expected.txt` that `demos/run.sh` and CI compare.

**Why this priority**: the demos show what a feature is for; it follows the writer and the check.

**Independent Test**: `demos/run.sh` on the new demo.

**Acceptance Scenarios**:

1. **Given** the demo's script, **When** it runs, **Then** its output equals `expected.txt`.
2. **Given** the demo's README, **When** a newcomer reads it, **Then** it names what the demo shows and how to run it, in the style of the other demos.

---

### Edge Cases

- An element with no labels and no properties is written `(identifier {})`, a definition, not `(identifier)`, a reference (ADR-021 section 2.1).
- An identifier that is not a symbol is quoted (ADR-021 section 2.1), and a string value that is a symbol is written bare (ADR-013).
- A property with the `embedding` tag is written after the others in its element (ADR-021 section 2.3).
- A string value with a line break is written on one line with the break escaped (ADR-021 section 2.1).
- A file with no elements and a top-level record is the record alone, and an empty file stays empty.
- A file in which the same identifier is a definition and a standalone reference keeps both, the definition first (ADR-021 section 2.4).
- Elements without an identifier follow those with one, in byte order of their canonical text (ADR-021 section 2.2).
- `check --canonical` on standard input names the input as the command already does.
- `fix` on a file that has other fixable findings applies them together with the canonical text.
- A graph exported twice from the same database gives the same bytes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The crate MUST have one definition of the canonical text of an element and of a file, taking parsed elements, that the exporter, the fixer, the drift check and `normalize --canonical` all use (ADR-021 section 2.4). A second implementation of any rule of the form is a defect.
- **FR-002**: The canonical text MUST follow ADR-021 sections 2.1 to 2.3 for the layout of an element and of a file, the order of properties, the order of elements, and the position of embedding-tagged values.
- **FR-003**: A writer reading a file's own parse MUST keep identifiers as written, the top-level record, anonymous elements, and whether each statement defines an element or refers to it, and MUST write a path through an anonymous node whole (ADR-021 section 2.4 and 2.2).
- **FR-004**: `export` and `normalize` MUST accept `--canonical` and write the canonical text. `normalize --canonical` MUST read the file's parse without a database and MUST NOT change the behavior of `normalize` without the option.
- **FR-005**: `export --lines` and `normalize --lines` MUST write the stream of ADR-021 section 2.6: the same elements in the same order as the canonical text, one per line, no blank line.
- **FR-006**: `check --canonical` MUST report each non-canonical file as `canonical.drift`, an error naming the first differing line and showing the line expected, MUST report a parse error and no drift for a file that does not parse, and MUST work on single files and with `--join` (ADR-021 section 2.5). It MUST NOT change what is checked or the output without the option.
- **FR-007**: `relate-gram fix` MUST fix `canonical.drift` by writing the canonical text, and the fix MUST be listed as one that loses comments (ADR-010, ADR-021 section 2.5).
- **FR-008**: The default form of `export`, the output of `normalize` without options, and every existing diagnostic and exit status MUST be unchanged (ADR-021 section 2.6).
- **FR-009**: Writing the canonical text of a graph MUST be idempotent, the same for every way the graph was read, and MUST parse to the graph it was written from (ADR-021 section 2.4).
- **FR-010**: `canonical.drift` MUST be listed with its rule and its fix in `docs/supported-gram.md`, and the new options in the quickstart.
- **FR-011**: The behavior MUST be covered by conformance cases of the `export`, `fix` and `reject` kinds wherever the case form can say it, and by Rust tests where it cannot. Cases that need an option the Python and TypeScript runners do not support yet MUST be flagged so those runners skip them by name and do not fail silently.
- **FR-012**: The scenario harness MUST be able to measure the canonical form as a graph form, and its table MUST show the result next to today's export.
- **FR-013**: One demo in `demos/` MUST show canonical files merging cleanly where today's export conflicts, and a drift report, with an `expected.txt`, a row in `demos/README.md`, and a place in `demos/run.sh` and CI.
- **FR-014**: The behavior MUST use only Relate's public items, and the drift check and the file-based writers MUST NOT need a database (constitution principles II and V).

### Key Entities

- **Parsed element**: an identifier, labels or a type, ends, properties, whether it defines or refers, and its place in the file.
- **Canonical text**: the one text of a parsed element or file that ADR-021 defines.
- **Drift**: the difference between a file and the canonical text of its own parse.
- **Stream**: the elements of a graph in canonical order, one per line.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Changing one property of one element in a file written by `export --canonical` changes one line.
- **SC-002**: On the harness's scenarios, the canonical form merges cleanly more of the 16 independent pairs than today's export (3), and no damage case escapes `check --join`. *Measured: 8 of 16 with a comma at the start of a line, 9 of 16 after ADR-021's amendment of 2026-12-24, which adds A2 with a comma after every property* (A1, A3, A7, A8, A9, A10, A12, C4). The 10 to 11 that SPIKE-011 reported for the same layout does not hold for gram identifiers: that harness wrote the identifier as a first property (`id`), which anchored the first line of every record, and here the identifier is in the head, so a key that sorts first rewrites the line of the key it displaces (A2). The other non-clean pairs are adjacent property lines (A11, C6), two insertions at one place between identifiers (A4, A5, A6, C1) and a rename against an edit (C2, a correct conflict). A trailing comma in gram (tree-sitter-gram#47) would restore only A2, so about 9 of 16 is the ceiling of this layout.
- **SC-003**: `normalize --canonical` run twice, and `export --canonical` run twice on one database, give identical bytes; the text of a graph is the same whether it came from a database or from a file's parse.
- **SC-004**: Every rule of ADR-021 sections 2.1 to 2.6 has at least one case that fails without the change and passes with it.
- **SC-005**: Every existing test and conformance case passes unedited, and the `expected.txt` of the existing demos is unchanged.
- **SC-006**: `check --canonical` and `normalize --canonical` over 100,000 elements finish within the time and memory of `check --join` on the same graph plus 25%, in release mode (measured at 1,000,000 elements in one file: 13.9 s and 7.2 GB for `check`, 15.0 s and 8.0 GB for `check --canonical`, 13.5 s and 5.7 GB for `normalize --canonical`).
- **SC-007**: `demos/run.sh` passes with the new demo, and the Python and TypeScript conformance runs pass with the new cases skipped by name.
- **SC-008**: `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` pass.

## Assumptions

- The canonical default for `export` stays off until increment 3 (the implementation plan's section 4, decision 4); the amendment of ADR-002 and the changes to the demos' `expected.txt` come with that flip.
- The measured merge gain of SC-002 comes from SPIKE-011 (10 of 16 for the form without blank lines between properties, 11 for the spaced variant, with the identifier as a property); the harness measured 8 on the real implementation.
- The Python and TypeScript packages follow after the layout is in use; their runners skip the new conformance cases by a marker in the case file, named in the plan.
- The conformance case form has a way to give an option to a case; if it does not, that is a change to the form (ADR-015) made here and recorded in `conformance/README.md`.
- Reading the file's own parse reuses the `gram-frame` provenance that the fixer already reads (ADR-016), including whether a statement defines or refers.
- A line-based fix for `canonical.drift` replaces the whole file, not a range; the fixer's existing way of applying several fixes to one file is kept.
- The declared embedding index and the provenance kept beside a vector are not part of the form and are not built here.
