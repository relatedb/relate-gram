# Feature Specification: The TypeScript Package (relate-gram for Node.js)

**Feature Branch**: `typescript-package`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Accept ADR-018 and start the spec: the `relate-gram` TypeScript package in `typescript/`: `check`, `load`, `export` and `normalize` over a `@relate/relate` connection the program already holds, on gram-frame provenance, tested by the conformance collection."

This specification implements ADR-018 (accepted) and names the sections of ADR-018, ADR-017, ADR-015 and ADR-016 that decide each behavior; it does not restate them, and where they differ the ADR wins. What the package accepts, rejects, loads and exports is what ADR-001 to ADR-014 decide for the Rust library; the Python package (specs 010 and 011) is the nearer reference for the port. Out of scope: `fix` and a command-line tool (ADR-018 2.2), the browser and edge runtimes (ADR-018 3.4), any change to the Rust library, the Python package or a case in `conformance/`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The collection runs in Node and says where the package stands (Priority: P1)

A maintainer runs the conformance collection against the TypeScript package and gets, for every case in both passes of the 16-bit flag, a status of `passed`, `failed`, `skipped` (a known failure) or `not-applicable`, in `conformance-results.gram` in the shape ADR-015 section 2.6 gives. The runner is written before the package's behavior, so each later story starts as failing cases.

**Why this priority**: the collection is the contract between implementations (ADR-015), and ADR-018 section 2.4 makes the runner the measure of the package.

**Independent Test**: `npm test` in `typescript/` runs every case read from `conformance/`; the results file lists all 215 with the collection version; with no package behavior yet, every case is `failed` or `not-applicable`, none is silently missing.

**Acceptance Scenarios**:

1. **Given** the collection, **When** the runner starts, **Then** it probes the capabilities of ADR-015 section 2.6 over a `@relate/relate` connection, applies the declared capabilities (`check`, `load`, `export`; not `fix`), and marks a case whose requirements are unmet `not-applicable`.
2. **Given** a case in `known-failures.gram` that names this package, **When** it still fails, **Then** it is `skipped`; **When** it unexpectedly passes, **Then** the run fails.
3. **Given** the two passes of the 16-bit flag, **When** the second pass runs as a child process with `RELATE_PREVIEW=float16-coordinate-types` set before the first connection, **Then** each case runs in the pass its `requires` selects.
4. **Given** a case file, **When** the runner reads it, **Then** it reads through `@gram-data/frame` under ADR-015 sections 2.2 and 2.3, with the same messages for a breach as the Rust runner.

---

### User Story 2 - A program checks gram text and gets diagnostics as data (Priority: P1)

A Node program calls `check(text, settings)` and gets a report: the diagnostics (code, severity, line, column, byte offset, message) and whether there are errors, with no database.

**Why this priority**: checking needs no connection and is what a framework does before it trusts a file; it exercises the profile on every `reject` case.

**Independent Test**: the `reject` cases that need no database, in both passes.

**Acceptance Scenarios**:

1. **Given** a text the Rust library rejects, **When** it is checked, **Then** the codes and the line, column and offset equal the case's, with every position read from provenance (ADR-018 2.3).
2. **Given** a file that is not valid UTF-8, a syntax error or a missing token, **When** it is checked, **Then** the report says so at the input's position and reads no value (ADR-016 section 2.2).
3. **Given** the error cap setting, **When** more errors exist than the cap, **Then** the report holds the cap and the total.

---

### User Story 3 - A program loads gram into the connection it holds (Priority: P1)

A Node program holding `Database.open(":memory:").connect()` calls `load(connection, text, settings)`, synchronously, and the graph is created or matched as ADR-001 and ADR-004 decide, in one transaction, with a report of counts and warnings. A failed load changes nothing, and a load inside an open transaction is refused as `load.in-transaction` (ADR-018 2.2).

**Independent Test**: the `load` and `reject` cases, including the reload cases, each result compared to `expected.gram` through the collection's graph comparison.

**Acceptance Scenarios**:

1. **Given** a text that loads, **When** it loads into an empty or a populated database, **Then** the graph equals the case's `expected.gram` and the counts equal its `Counts` node.
2. **Given** a text with an error, **When** it loads, **Then** the database is unchanged and the report holds the errors.
3. **Given** an explicit transaction opened on the connection, **When** `load` is called, **Then** it is refused with `load.in-transaction` and the program's transaction is untouched.
4. **Given** the typed tags of ADR-011 and an `embedding` tag (ADR-014), **When** they load, **Then** the values are the client's typed classes and vectors, and `bigint` covers integers beyond 2^53.

---

### User Story 4 - A program exports and normalizes gram (Priority: P2)

`export(connection, settings)` returns the database as gram text and `normalize(text)` returns the canonical text of a loadable file, with the identifier modes, ordering and quoting the Rust library has (ADR-002 and the export decisions in ADR-009).

**Independent Test**: the `export` cases and the `exported.txt` round trips.

**Acceptance Scenarios**:

1. **Given** each `export` case, **When** it is exported, **Then** the text equals `exported.txt` byte for byte, and loading that text reproduces the graph.
2. **Given** an id-property that is missing or not unique on some elements, **When** the mode is `property`, **Then** export fails and lists the offenders.

---

### User Story 5 - The package can be installed and trusted (Priority: P3)

The package builds, installs into a clean project, runs the quickstart, and states what is true: README with the collection version and skip list, a CI job (Node 22.18 and the current LTS), the `RELEASING.md` section, and a link from the project docs.

**Independent Test**: `npm pack` installs into an empty directory and the quickstart runs; `git diff main -- conformance/ src/ python/` is empty.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The package MUST live in `typescript/`, be ES modules with type declarations, require Node 22.18 or later, depend on `@gram-data/frame` (exact pin, 0.1.9 or later) and `@gram-data/value`, and have `@relate/relate` as a peer dependency (ADR-018 2.1).
- **FR-002**: `check`, `load`, `export` and `normalize` MUST be synchronous, available from an `init()` that loads the WebAssembly once (ADR-018 2.2).
- **FR-003**: `load` MUST run in one transaction, begin with `begin()`, map "already in a transaction" to `load.in-transaction`, and roll back on any failure.
- **FR-004**: The package MUST read gram only through `lowerWithProvenance`, with no lexical scan (ADR-018 2.3, 3.6).
- **FR-005**: The package MUST run the collection in both flag passes, declare `check`, `load`, `export`, and write `conformance-results.gram` (ADR-018 2.4).
- **FR-006**: A case the client cannot express MUST be `not-applicable` by capability or a named known failure with its reason, never approximated.
- **FR-007**: No file under `conformance/`, `src/`, `python/` or the Rust tests may change.

### Key Entities

- **Report types**: `CheckReport`, `LoadReport` (counts, warnings), diagnostics with code, severity and position; thrown `LoadFailure` and `ExportFailure` carry diagnostics and the total (as the Rust `Err` and the Python exceptions).
- **Settings**: `LoadSettings` and `ExportSettings` with the Rust defaults.

## Success Criteria *(mandatory)*

- **SC-001**: Every applicable case of the collection passes in both passes; the known-failures list holds only entries that name a limit of the client or the frame, each with a reason.
- **SC-002**: All `reject` cases agree with the Rust library on code and position.
- **SC-003**: A synchronous load of the collection's largest case completes without opening more than one transaction.
- **SC-004**: `git diff main -- conformance/ src/ python/` is empty and `cargo test` and `pytest python/tests` pass unchanged.

## Assumptions

- `@relate/relate` 1.5 behaves as ADR-018 section 1 says: synchronous `query`, `begin`/`commit`/`rollback`, typed classes, an "already in a transaction" error on a second `begin()`.
- The client may differ from the Python driver on value ranges (dates, 16-bit vectors); each difference found is a known failure with its reason (FR-006).
- Package build tooling (compiler, test runner) is chosen in research.md and carries no behavior.
