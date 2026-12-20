# Feature Specification: The Strict Check and the Merge-Scenario Harness

**Feature Branch**: `claude/rfc-009-implementation-plan-6bc012`

**Created**: 2026-12-20

**Status**: Implemented

**Input**: User description: "Increment 1 of the RFC-009 implementation plan, implementing ADR-020: `relate-gram check --strict INPUT...` (files, `-`, directories) as one identifier space with cross-file findings, exit codes, the library function that checks several inputs together, the docs table update, plus the merge-scenario harness in `scripts/` (the independent-edit pairs and the delete-versus-add cases, run with real git and then the strict check) and one demo in `demos/` with an `expected.txt`. Rust only; Python and TypeScript later, with Rust-only conformance cases."

This specification implements ADR-020 (accepted) in the Rust crate and the `relate-gram` command, and adds the scenario harness that the implementation plan (`design/notes/2026-12-20-rfc-009-implementation-plan.md`, increment 1) uses to judge every later increment. It names the sections of ADR-020 that decide each behavior and does not restate them; where they differ, ADR-020 wins. Without `--strict`, nothing a user can observe changes (ADR-020 section 2.1, constitution principle II). The Python and TypeScript packages, the canonical form, the layout, minted identifiers and the merge driver are out of scope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A merge result with damage fails the check (Priority: P1)

A person, or a continuous-integration job, merges two branches of a gram graph kept in files and runs `relate-gram check --strict` on the result. A node that one branch deleted and the other branch used as the end of a new relationship, a reference to an identifier the other branch renamed, and an identifier defined on both branches are each reported with the file, line and column, and the command exits with status 1.

**Why this priority**: this is the reason the feature exists. A merge that git accepts without conflict can still produce a wrong graph, and today nothing says so.

**Independent Test**: conformance-style cases that give a set of files and the expected diagnostics, plus the harness scenarios (User Story 3).

**Acceptance Scenarios**:

1. **Given** two files where a relationship in one ends at a node that no file defines, **When** `check --strict` runs on both, **Then** the node is reported as undefined at the position of the reference and the status is 1 (ADR-020 section 2.3).
2. **Given** a node referenced in one file and defined in another, **When** `check --strict` runs on both, **Then** there is no finding about it, and without `--strict` the first file alone still gets its existing warning.
3. **Given** the same identifier defined in two files, even identically, **When** `check --strict` runs, **Then** both positions and both file names are reported (section 2.2).
4. **Given** an identifier used as a node in one file and as a relationship in another, **When** `check --strict` runs, **Then** the kind conflict names both files (section 2.2).
5. **Given** a relationship defined in one file and referenced as `[r]` in another, with the same endpoints, **When** `check --strict` runs, **Then** it is valid; **Given** different endpoints, **Then** `id.endpoints-differ` is reported with both positions; **Given** it is defined nowhere, **Then** `id.rel-never-defined` is reported (section 2.3).

---

### User Story 2 - Check a whole directory, in a hook or a CI job (Priority: P1)

A team keeps a graph as many gram files in a directory. They run `relate-gram check --strict DIR` as a CI job on the merged result, or from a `pre-merge-commit` hook, and rely on its exit status and on diagnostics that are the same on every run.

**Why this priority**: the check only protects a repository if it can be run on the files as they sit on disk and gate a merge.

**Independent Test**: run the command on a directory fixture and compare standard error and the exit status with the expected text.

**Acceptance Scenarios**:

1. **Given** a directory with gram files below it and a `.git` folder, **When** `check --strict DIR` runs, **Then** every `*.gram` file is read in the byte order of the relative paths, dot-entries and symbolic links are skipped, and the output is identical on repeated runs (section 2.1).
2. **Given** a directory with no gram file, **When** it runs, **Then** the status is 2 (section 2.1).
3. **Given** `--require-ids`, **When** a file has an element with no identifier, **Then** it is reported at its position; without `--require-ids` it is not (section 2.5).
4. **Given** `--require-ids` without `--strict`, or `--node-id-property` or `--relationship-id-property` with `--strict`, **When** the command runs, **Then** it is a usage error with status 2 (section 2.1).
5. **Given** `-` as an input, used once, **When** the command runs, **Then** standard input is one of the inputs; used twice, **Then** it is a usage error.
6. **Given** `--max-errors N`, **When** the inputs hold more errors, **Then** the count is across all inputs and the report says it stopped early (section 2.6).
7. **Given** no errors, **When** the command runs, **Then** the status is 0 and standard output has the summary line with the number of files, errors and warnings (section 2.6).

---

### User Story 3 - A measured baseline for every later increment (Priority: P2)

A maintainer runs one script that applies the independent-edit pairs and the delete-versus-add cases to a scratch git repository with real `git merge`, then runs the strict check on each result, and prints a table of what merged cleanly, what conflicted and what damaged the graph. The table on today's export is the baseline the layout, canonical form and identity increments are judged against.

**Why this priority**: the implementation plan judges each increment by these numbers; without the harness the later work cannot be measured. It does not block the check itself.

**Independent Test**: run the script and compare its table with the committed expected output.

**Acceptance Scenarios**:

1. **Given** today's export of the scenario base graph, **When** the script runs, **Then** it reports 3 of the 16 independent edit pairs merging without conflict, the figure in RFC-009 section 2.
2. **Given** the cases where one branch deletes a node and the other adds a relationship to it, or renames an identifier the other still references, **When** git merges cleanly, **Then** the strict check fails the result and the table says damage was caught.
3. **Given** the case where one branch changes a relationship's type and the other sets a property on it, **When** the merge is clean, **Then** the table lists it as an expected miss with a note naming ADR-020 section 2.4.
4. **Given** the script is run twice, **When** nothing changed, **Then** the output is identical.

---

### User Story 4 - A demo of a merge that the check stops (Priority: P3)

A reader of the demos folder runs a short workflow: two branches edit a graph, git merges them cleanly, and `check --strict` fails the merge and shows the line. The demo has an `expected.txt` that `demos/run.sh` and CI compare.

**Why this priority**: the demos are how the project shows what a feature is for; it follows the harness.

**Independent Test**: `demos/run.sh` on the new demo.

**Acceptance Scenarios**:

1. **Given** the demo's script, **When** it runs, **Then** its output equals `expected.txt` and the check's status is 1 on the merged graph.
2. **Given** the demo's README, **When** a newcomer reads it, **Then** it names what the demo shows and how to run it, in the style of the other demos.

---

### Edge Cases

- A directory holds two files that define the same identifier, one of them through a path (`(a)-->(b)`): the definition is the appearance that carries labels or a record (ADR-001, section 2.3), so a bare path endpoint is a reference.
- A file in the directory fails to parse: the parse error is reported for that file and the other inputs are still combined and checked.
- A file whose name carries a second dot-separated part (`w1.rel.gram`) is reported by the existing `file.kind` check; the layout decision resolves partition file names later (ADR-020 section 4).
- `--extension annotations` given with `--strict`: annotation relationships are read as in a load, and the cross-file rules apply to their identifiers.
- Standard input contributes an input with the name the existing command already gives it in messages.
- The same file named twice on the command line is read twice, and its definitions then conflict.
- An empty file contributes nothing and is not an error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `relate-gram check` MUST accept `--strict` and `--require-ids`, with the input rules, the one identifier space, the findings, the severities, the exit statuses and the usage errors of ADR-020 sections 2.1 to 2.6.
- **FR-002**: Without `--strict`, every input, option, diagnostic and exit status of `check` MUST be unchanged.
- **FR-003**: Diagnostics under `--strict` MUST be rendered with their own file name, line, column and source line, ordered by path and then position, with the same output on every run for the same inputs.
- **FR-004**: The two new diagnostic codes, `id.undefined-reference` and `id.missing`, MUST be listed with their rule in `docs/supported-gram.md`, with the decision of ADR-010 section 4 recorded: neither has a fix.
- **FR-005**: The library MUST offer a way to check a list of named inputs together, returning diagnostics that identify their input, and `render` MUST be usable with that identification (ADR-020 section 2.8). The existing `check` MUST keep its behavior.
- **FR-006**: The harness MUST run the scenario suite of SPIKE-010 (the independent-edit pairs, the delete-versus-add and rename-versus-reference cases) against real `git merge` in a scratch repository it creates and removes, and MUST print, per scenario, whether git merged cleanly, conflicted, or merged cleanly into a graph the strict check rejects.
- **FR-007**: The harness MUST take the graph form to measure as a parameter, so later increments add a column for each layout without changing the scenarios, and MUST list the case in ADR-020 section 2.4 as an expected miss.
- **FR-008**: The harness MUST NOT touch the repository it runs from: its scratch repository is outside the working tree and its output is deterministic.
- **FR-009**: One demo in `demos/` MUST show a clean git merge that `check --strict` rejects, with an `expected.txt`, a README row in `demos/README.md`, and a place in `demos/run.sh` and CI.
- **FR-010**: The strict cases MUST be tests of the Rust crate over fixture directories, one per finding, usage error and ordering rule. A conformance-collection case form for several inputs is out of scope: it amends ADR-015 and the Python and TypeScript runners, and comes with their follow-up.
- **FR-011**: The new behavior MUST use only Relate's public items and add no dependency on a database: `check --strict` reads text only (constitution principles II and V).

### Key Entities

- **Input set**: the files, standard input and directories named on one `check --strict` invocation, read in a fixed order as one graph.
- **Combined plan**: the result of reading each input and joining them by identifier, from which cross-file findings come.
- **Finding**: a diagnostic with a code, a severity, a file, a position and a message.
- **Scenario**: a base graph, two edits and an expected outcome, applied on two branches of a scratch repository.
- **Scenario table**: the harness output, one row per scenario and one column per graph form.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every existing test and conformance case passes unedited, in both flag passes where they apply, with `--strict` not given.
- **SC-002**: Each finding and each usage error in ADR-020 sections 2.1 to 2.6 has at least one case that fails without the change and passes with it.
- **SC-003**: On today's export, the harness reports 3 of the 16 independent edit pairs merging cleanly, the delete-versus-add and rename-versus-reference cases failing the strict check, and the relationship-type case listed as the one expected miss.
- **SC-004**: `check --strict` on 100,000 elements over files finishes within 5 seconds in release mode (`tests/perf.rs`; measured 0.79 s on 64 files).
- **SC-005**: The check's output and the harness's table are byte-identical across two runs on the same inputs.
- **SC-006**: `demos/run.sh` passes with the new demo, and the Python and TypeScript conformance runs are unchanged.
- **SC-007**: `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` pass.

## Assumptions

- The scenario suite of SPIKE-010 (`design/spikes/SPIKE-010-merge-baseline/harness/scenarios.py`) is the source of the scenarios; the harness ports them as data and does not import Python from the spike folder.
- The base graph for the harness is generated by the exporter from a small graph the harness owns, so the baseline is on today's export.
- The scratch repository uses the system `git`; the harness requires git 2.24 or later for the `pre-merge-commit` hook case in the demo.
- Reading files for `--strict` reuses the per-file read and plan step of `check`; the combining step is new.
- The performance budget in SC-004 is provisional: the spike measured gram reading at about one second per 100,000 elements, and this feature reads text without a database.
- The Python and TypeScript packages follow after the layout is in use (the implementation plan's section 4), and their runners skip the new cases.
- The harness lives in `scripts/` (decided in the plan's section 4) and is a shell script with case data files, with Python only if the case files cannot be handled in shell.
