# Feature Specification: The Python Package (relate-gram for Python)

**Feature Branch**: `python-package`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Start with Python: implement ADR-017, the `relate-gram` Python package, in `python/` of this repository: `check`, `load`, `export` and `normalize` over a Relate connection the program already holds, tested by the conformance collection."

This specification implements ADR-017 (accepted) and names the sections of ADR-017, ADR-015, ADR-016 and SPIKE-009 that decide each behavior; it does not restate them, and where they differ the ADR wins. What the package accepts, rejects, loads and exports is what ADR-001 to ADR-014 decide for the Rust library. Out of scope: `fix` and a command-line tool (ADR-017 2.2, 2.5), the TypeScript package, any change to the Rust library or to a case in `conformance/`, and the gram-frame request for provenance (gram-data/gram-frame#21).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The collection runs in Python and says where the package stands (Priority: P1)

A maintainer runs the conformance collection against the Python package and gets, for every case in both passes of the 16-bit flag, a status of `passed`, `failed`, `skipped` (a known failure) or `not-applicable`, in `conformance-results.gram` in the shape ADR-015 section 2.6 gives. The runner is written before the package's behavior, so each later story starts as failing cases.

**Why this priority**: the collection is the contract between implementations (ADR-015), and ADR-017 section 2.4 makes the runner the measure of the package.

**Independent Test**: `pytest python/tests/test_conformance.py` runs every case read from `conformance/`; the results file lists all 215 with the collection version; with no package behavior yet, every case is `failed` or `not-applicable`, none is silently missing.

**Acceptance Scenarios**:

1. **Given** the collection, **When** the runner starts, **Then** it probes the capabilities of ADR-015 section 2.6 over a `relate-db` connection, applies the package's declared capabilities, and marks a case whose requirements are unmet `not-applicable`.
2. **Given** a case in `known-failures.gram` that names the package's own known failures, **When** it still fails, **Then** it is `skipped`; **When** it unexpectedly passes, **Then** the run fails.
3. **Given** the two passes of the 16-bit flag, **When** the runner sets `RELATE_PREVIEW=float16-coordinate-types` before its first connection in the second pass, **Then** each case runs in the pass its `requires` selects.
4. **Given** a case file, **When** the runner reads it, **Then** it reads through `gram-frame` under the rules of ADR-015 sections 2.2 and 2.3 and the value table of the collection's documentation, with the same messages for a breach as the Rust runner.

---

### User Story 2 - A program checks gram text and gets diagnostics as data (Priority: P1)

A Python program calls `check(text, settings)` and gets a report: the diagnostics (code, severity, line, column, byte offset, message) and whether there are errors, with no database.

**Why this priority**: checking needs no connection and is what a framework does before it trusts a file; it also exercises the profile on every `reject` case.

**Independent Test**: the `reject` cases that need no database, in both passes.

**Acceptance Scenarios**:

1. **Given** a text the Rust library rejects, **When** it is checked, **Then** the diagnostic codes equal the case's, and a case that names a position passes where the frame gives one and is a known failure naming gram-data/gram-frame#21 where it does not (ADR-017 section 2.4).
2. **Given** a file that is not valid UTF-8, a syntax error, or a missing token, **When** it is checked, **Then** the report says so at the input's position and reads no value (ADR-016 section 2.2).
3. **Given** the error cap setting, **When** more errors exist than the cap, **Then** the report holds the cap and the total.

---

### User Story 3 - A program loads gram into the connection it holds (Priority: P1)

A Python program holding `relate.connect(":memory:")` or a connection to a database on disk calls `load(connection, text, settings)` and the graph is created or matched as ADR-001 and ADR-004 decide, in one transaction, with a report of counts and warnings. A failed load changes nothing, and a load inside an open transaction is refused.

**Why this priority**: this is the capability the package exists for (ADR-017 section 1).

**Independent Test**: the `load` and `reject` cases, including the reload cases, with each result compared to `expected.gram` through the collection's graph comparison.

**Acceptance Scenarios**:

1. **Given** a text that loads, **When** it loads into an empty or a populated database, **Then** the graph equals the case's `expected.gram` and the counts equal its `Counts` node.
2. **Given** a text with an error, **When** it loads, **Then** the database is unchanged and the report holds the errors.
3. **Given** an open explicit transaction on the connection, **When** `load` is called, **Then** it is refused as in the Rust library.
4. **Given** a tagged value of one of the nine tags, **When** it loads, **Then** the stored value has the Relate type of ADR-011 and ADR-014, or the case is `not-applicable` by capability.

---

### User Story 4 - A program exports a database as gram and normalizes gram text (Priority: P2)

`export(connection, settings)` returns the gram text of the database, and `normalize(text)` returns the text a load and an export of it would give, byte for byte as the Rust library does (ADR-002, ADR-006 and ADR-011).

**Why this priority**: it completes the round trip, but a program can load without it.

**Independent Test**: the `export` cases, and the `load` cases that carry `exported.txt`.

**Acceptance Scenarios**:

1. **Given** a database built by the case's `start.cypher`, **When** it is exported, **Then** the text equals `exported.txt` and failures equal the case's error codes as a multiset (ADR-015 section 2.5).
2. **Given** an exported text, **When** it is loaded into an empty database, **Then** the graph equals the original (a reload of an export).

---

### User Story 5 - The package can be installed, documented and released (Priority: P3)

A person finds `python/` with a `pyproject.toml`, a README that states the collection version passed and the skipped cases generated from the results file, a quickstart, and a CI job that runs the suite; `RELEASING.md` says how the package is published.

**Why this priority**: ADR-017 sections 2.1, 2.5 and 2.6 and its consequences list these.

**Independent Test**: a fresh virtual environment installs the package from `python/` and runs the quickstart's example.

**Acceptance Scenarios**:

1. **Given** a clean environment, **When** `pip install ./python` runs, **Then** the three dependencies resolve to wheels and `import relate_gram` works.
2. **Given** the CI workflow, **When** it runs, **Then** it runs the package's tests, in both flag passes, beside the Rust jobs.

---

### Edge Cases

- A row the frame lists twice among members, a self-loop, and a member before its container (walk with a visited set, ADR-017 section 2.3).
- A property value the profile rejects (map, range, measurement, nested array, mixed array) at the position the frame gives.
- An integer outside 64 bits, a decimal, and a tagged value of an unknown tag (dropped and reported, ADR-006).
- Identifiers that need quoting on export (ADR-002).
- A connection that is closed, read-only, or already inside a transaction.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The package MUST be `relate-gram` in `python/`, imported as `relate_gram`, depending on `gram-frame`, `gram-value` and `relate-db`, with no compiled code of its own (ADR-017 section 2.1).
- **FR-002**: It MUST offer `check`, `load`, `export` and `normalize` with the settings, report and diagnostics of the Rust library, and `load` and `export` MUST take the connection the program holds (ADR-017 section 2.2).
- **FR-003**: It MUST read gram only through `gram-frame`, walking `members` as a graph (ADR-017 section 2.3).
- **FR-004**: `load` MUST run in one transaction, leave the database unchanged on failure, and be refused inside an open transaction.
- **FR-005**: The runner MUST read the collection through `gram-frame`, apply the probes, the two flag passes, the known failures and the declared capabilities, and write `conformance-results.gram` (ADR-017 section 2.4, ADR-015 section 2.6).
- **FR-006**: The package MUST declare `check`, `load` and `export`, not `fix`; a case it cannot pass for want of provenance MUST be a known failure naming gram-data/gram-frame#21.
- **FR-007**: The package MUST NOT approximate a case: a Relate type it cannot express is `not-applicable` by capability, never a weaker result.
- **FR-008**: No case, `expected.gram`, `input.txt`, `exported.txt` or `fixed.txt` in `conformance/` may be edited, and the Rust suite MUST be unaffected.

### Key Entities

- **Settings**: the load settings (error cap, identity properties, file name, tags) and export settings of the Rust library (ADR-001, ADR-002, ADR-009).
- **Report**: counts of created and updated elements, warnings and the diagnostics.
- **Diagnostic**: code, severity, message, and an optional position (line, column, byte offset), with the codes of `docs/supported-gram.md`.
- **Result**: `(:Result {case, status, version})` per case (ADR-015 section 2.6).

## Success Criteria *(mandatory)*

- **SC-001**: Every case of the collection has a result in both passes; each is `passed`, `skipped` or `not-applicable`, and none `failed`.
- **SC-002**: Every `load`, `export` and `fix`-free case that does not depend on a position of the package's own rejection passes; the number of known failures is stated in the README and equals the count in the results file.
- **SC-003**: A program with an in-memory connection loads a file into it and exports it back, in a documented example that the CI runs.
- **SC-004**: `git diff main -- conformance/ src/` is empty, and the Rust suite passes unchanged.
- **SC-005**: `pip install ./python` in a clean environment succeeds with wheels only.

## Assumptions

- `gram-frame` 0.1.8 is the pin until provenance reaches the binding (ADR-017 section 2.5); a bump is a separate change.
- `relate-db` 1.5.0's DB-API connection is the connection type; a cursor runs Cypher with parameters, and `autocommit` and `commit` give the transaction.
- Python 3.10 and later; CI tests 3.10 and 3.14.
