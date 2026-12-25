# Feature Specification: The Layout Directory, `export --dir` and the Storage Rules

**Feature Branch**: `rfc-009-increment-3`

**Created**: 2026-12-23

**Status**: Implemented

**Input**: User description: "Increment 3 of the RFC-009 implementation plan, implementing ADR-022 (accepted, layout) with the storage rules of ADR-023 section 2.7 and the directory amendments of ADR-020 section 7 and ADR-003: a graph kept in git as a directory of partition files. Rust only first."

This specification implements ADR-022 (layout), the storage rules of ADR-023 (section 2.7, and the storage mode of export in 2.6) and the directory reading of ADR-020 (section 2.1 and section 7), in the Rust crate and the `relate-gram` command, as increment 3 of the implementation plan (`design/notes/2026-12-20-rfc-009-implementation-plan.md`). It names the sections that decide each behavior and does not restate them; where a section and this text differ, the ADR wins. It builds on increment 2 (spec 015, the canonical writer), which writes the text of every file. It ends with the first form someone can keep a project in.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Write a graph as a layout directory (Priority: P1)

A person has a graph in a Relate database whose elements all have identifiers. They run `relate-gram export --dir DIR` (optionally `--files N`) and get a directory they can commit: a root file, one canonical partition file for each partition that has elements, and a `.gitignore` for the files Relate keeps beside a graph.

**Why this priority**: nothing else in the increment exists without the directory.

**Independent Test**: export a small graph with `--files 4` and with the default, compare the file names, the files' contents and the graph loaded back.

**Acceptance Scenarios**:

1. **Given** a graph whose elements have identifiers, **When** `export --dir DIR` runs on an empty or missing directory, **Then** `root.gram` has the record of ADR-022 section 2.2 with 4,096 files, each partition file is named by section 2.4 and holds exactly the elements its partition key selects by section 2.3, in the element order of section 2.5, in the canonical form (ADR-021), and a `.gitignore` names `.relate/`, `.relate.lock` and `.relate.writer`.
2. **Given** `--files N`, **When** it runs, **Then** the root file says `files: N` and the names have the width of section 2.4. A count that is not a power of two from 1 to 65,536 is a usage error.
3. **Given** the exported directory, **When** `load DIR` runs into a new database, **Then** the graph equals the one exported.
4. **Given** a partition with no elements, **When** the directory is written, **Then** it has no file; a graph with no elements gives a directory with only the root file and the `.gitignore`.
5. **Given** a relationship, **When** it is written, **Then** it is in the file of its start node (ADR-023 section 2.4).
6. **Given** the same graph exported twice, **When** the outputs are compared, **Then** every file is identical bytes.

---

### User Story 2 - Export refuses what the layout cannot hold (Priority: P1)

Export in the storage mode fails and lists the offending elements, rather than writing identifiers that would break the layout: an element with no identifier (no sequential `n0` or `r0` is written; minting is increment 4), a duplicated or empty identifier, a node identifier that contains `~`, or a relationship identifier that does not have the form of ADR-023 section 2.4. A directory that holds files but no layout root is never written into.

**Why this priority**: a layout that accepts such identifiers collides silently, which is the failure the layout exists to prevent.

**Independent Test**: one graph per refusal, with the exact list of elements in the error, and a directory with unrelated files.

**Acceptance Scenarios**:

1. **Given** a graph with anonymous elements, **When** `export --dir` runs, **Then** nothing is written, the error lists the elements, and the status is non-zero.
2. **Given** identity from a property (`--identity property` with `--node-id-property`), **When** it runs, **Then** each node's property value becomes its identifier (ADR-023 section 2.6) and the property stays in the record.
3. **Given** a non-empty directory with no `root.gram` of the kind, **When** `export --dir` runs, **Then** it refuses and changes nothing.
4. **Given** a layout directory, **When** `export --dir` runs again, **Then** only the partition files and the root file change, files for partitions that became empty are removed, and other files (including `.gitignore` edits and files that do not end in `.gram`) are left alone.
5. **Given** a layout directory with `--files N` that differs from its root file, **When** it runs, **Then** the whole graph is written again under the new count in one step (ADR-022 section 2.7) and no old partition file is left behind.

---

### User Story 3 - Read a layout directory as one graph (Priority: P1)

`load`, `check` and `normalize` take a layout directory and read every `*.gram` file in it as one graph, consuming `root.gram` as the description of the layout. Given `root.gram` alone, they fail with the message that names the directory form.

**Why this priority**: a directory that cannot be loaded is not a storage form.

**Independent Test**: run the three commands on a directory exported by story 1, and on `root.gram` alone.

**Acceptance Scenarios**:

1. **Given** a layout directory, **When** `load DIR` runs, **Then** the graph in the database is the union of the partition files, and `root.gram`'s `kind`, `partition` and `files` are not reported as unstored (ADR-022 section 2.2).
2. **Given** a layout directory, **When** `check DIR` runs, **Then** it reads the directory as one graph (ADR-020 section 7) with the storage rules of story 4 and reports nothing for a directory the export wrote.
3. **Given** a layout directory, **When** `normalize DIR` runs (`--canonical`, `--lines`, or the interchange form), **Then** the directory is read as one graph (with the checks of story 4) and written to standard output or `-o` as one text of the graph, without the root file; no file of the directory is changed, and the text normalized again is the same bytes. Writing a graph back as a layout, for example under another count, is `export --dir` from a database loaded from the directory.
4. **Given** `root.gram` alone, **When** `load` or `check` runs on it, **Then** it fails with "this file describes a directory of partition files; pass the directory".
5. **Given** a directory with no root file, **When** the commands run, **Then** they read it as ADR-020 reads any directory and the layout rules do not apply.
6. **Given** a directory with a dot-named entry or a file that is not gram, **When** it is read, **Then** the entry is skipped.

---

### User Story 4 - `check` enforces the layout and the storage profile (Priority: P1)

On a layout directory `check` adds three layout codes (ADR-022 section 2.6) and the identifier-shape rules (ADR-023 section 2.7), with `--require-ids` implied, so a merge that left an element in the wrong file, or two writers' identifiers in a broken form, is an error in CI.

**Why this priority**: it is what makes plain git a safe merge tool for the layout, in particular after a change of the file count.

**Independent Test**: one directory per code, made by editing an exported directory.

**Acceptance Scenarios**:

1. **Given** a `root.gram` that has an element, a `partition` other than `"sha256"`, no `files`, or a `files` that is not a power of two from 1 to 65,536, **When** `check` runs, **Then** it reports `layout.root`.
2. **Given** a `*.gram` file at any depth, other than `root.gram` at the top, that is not named by ADR-022 section 2.4 for this `files`, **When** `check` runs, **Then** it reports `layout.file-name`, including a partition number that is not below `files`.
3. **Given** an element in a file other than the one its partition key selects, **When** `check` runs, **Then** it reports `layout.misplaced` with the element, the file it is in and the file it belongs in.
4. **Given** a branch merged across a change of file count that reuses names (2 to 4 files), **When** `check` runs on the result, **Then** it reports `layout.misplaced` for each element left in a file it no longer belongs in.
5. **Given** a node identifier with `~`, or a relationship identifier whose text before `~` is not its start node's identifier, or one with no `~` or more than one, or a minted-form identifier whose prefix is malformed, **When** `check` runs, **Then** it reports the identifier-shape error code of ADR-023 section 2.7 for it.
6. **Given** elements with no identifier, **When** `check` runs, **Then** each is an error (`--require-ids`).
7. **Given** `--node-id-property` or `--relationship-id-property` with a directory input, **When** `check` runs, **Then** it is a usage error (ADR-020 section 7).
8. **Given** a layout directory read with other inputs under `--join`, **When** `check` runs, **Then** the layout rules apply to the directory and the cross-input rules to all of them.

---

### User Story 5 - Merge two branches of a layout directory (Priority: P2)

A team keeps a layout directory in git. Two people edit different elements on two branches and merge with plain git; `check` on the result passes. The merge-scenario harness measures this on the layout and reports the number of files and clean merges.

**Why this priority**: this is the evidence the layout works for its purpose, and the stop point of the increment.

**Independent Test**: the harness's layout form (`scripts/merge-scenarios/run.sh layout`) and a real use: export a graph, branch twice, edit, merge, check.

**Acceptance Scenarios**:

1. **Given** the harness, **When** it runs with the layout as the graph form, **Then** it reports, per scenario, whether git merged cleanly and whether `check` found damage, with no damage case escaping `check`, and the figures are recorded next to those of SPIKE-019 in the harness README.
2. **Given** two branches that edit properties of different elements, **When** they are merged, **Then** git merges without a conflict whenever the elements are in different partitions or at least one line apart (ADR-021 section 4 measures the same-file limit).

---

### User Story 6 - A demo, the docs and the conformance vectors (Priority: P3)

A newcomer runs a demo that exports a graph to a directory, shows the files, edits one, merges two branches and checks the result. The identifier-to-partition rule is carried by vectors in the conformance collection so the Python and TypeScript packages can be held to it later.

**Why this priority**: the demo teaches it; the vectors keep three implementations in step.

**Acceptance Scenarios**:

1. **Given** `demos/run.sh`, **When** it runs, **Then** the new demo matches its `expected.txt`.
2. **Given** `docs/supported-gram.md`, **When** the increment is done, **Then** it has a row for `layout.root`, `layout.file-name`, `layout.misplaced` and each identifier-shape code, and `docs/quickstart.md` shows `export --dir` and `check DIR`.
3. **Given** the conformance collection, **When** the Rust tests read it, **Then** `layout-vectors.txt` has identifier-to-partition vectors for 1, 256 and 4,096 files, and each new code is listed with its reason and its covering test in the README.

---

### Edge Cases

- A graph with one element, `--files 1`: one partition file `p0.gram`.
- Identifiers that are quoted (spaces, `.`, `~`, non-ASCII): the partition key is the unquoted, unescaped text as UTF-8 bytes (ADR-022 section 2.3).
- A relationship whose start node is not in the graph: a dangling reference is an error from the database, so it cannot be exported; in files it is `id.undefined-reference`.
- Partition files at depth below the top, or a `root.gram` below the top: `layout.file-name` for the former; the latter is an ordinary file of another kind (ADR-022 section 2.6).
- Case-insensitive file systems: names are lowercase hexadecimal, so no two names differ only in case.
- Windows line endings or a missing final newline in a hand-edited file: drift reported by `check --canonical`, repaired by `normalize`.
- A concurrent export into the same directory: not supported; the export is the whole graph from one database.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `export --dir DIR [--files N]` MUST write the layout of ADR-022 sections 2.1 to 2.5: the root file, the partition files, the `.gitignore`, and nothing else.
- **FR-002**: Every file written MUST be in the canonical form of ADR-021, and the output for one graph MUST be identical bytes on every run.
- **FR-003**: Export in the layout MUST use the storage mode of ADR-023 section 2.6: it MUST fail without writing, listing the elements, for an anonymous, empty or duplicated identifier, a `~` in a node identifier, or a malformed relationship identifier.
- **FR-004**: Export MUST refuse a non-empty directory with no layout root and, on a layout directory, MUST change only the partition files and the root file (ADR-022 section 2.7).
- **FR-005**: `load`, `check` and `normalize` MUST accept a layout directory and read it as one graph with `root.gram` consumed as the layout description (ADR-020 section 2.1 and section 7; ADR-003 section 2.3).
- **FR-006**: `load` and `check` on `root.gram` alone MUST fail with the message that names the directory form.
- **FR-007**: `check` on a layout directory MUST report `layout.root`, `layout.file-name` and `layout.misplaced` (ADR-022 section 2.6), the identifier-shape codes of ADR-023 section 2.7, and apply `--require-ids`.
- **FR-008**: The partition of an element MUST be computed by ADR-022 section 2.3 and be the same in `export --dir` and in `check`.
- **FR-009**: Directory input to `--node-id-property` and `--relationship-id-property` MUST be a usage error; exit statuses of ADR-020 are unchanged.
- **FR-010**: The default form of single-file `export`, and every command without a directory, MUST be unchanged.
- **FR-011**: Reading a layout directory MUST NOT hold more than the graph in memory beyond what `check --join` holds today for the same elements, and `check` of 100,000 elements MUST finish within the bound of SC-003.
- **FR-012**: The conformance collection MUST carry the partition vectors of story 6 (`conformance/layout-vectors.txt`, computed with an independent SHA-256), read by the Rust tests and by the Python and TypeScript ports when they implement the layout. The collection has no case form for directories, so the layout codes are listed in `conformance/README.md` as codes without a case, with `tests/layout.rs` as their cover.
- **FR-013**: Each new diagnostic code MUST have a row in `docs/supported-gram.md`, and a decision on whether it has a fix (ADR-010 section 4) recorded in the plan; `layout.misplaced` and `layout.file-name` are fixable by `normalize --dir` only if the plan shows the fix cannot lose or merge elements.
- **FR-014**: Minting identifiers, `join`, `split`, `stream`, named graphs and annotations with the layout MUST NOT be part of this increment, and a request for them MUST fail with a located usage error, not be ignored.

### Key Entities

- **Layout directory**: a directory with a `root.gram` of kind `composite-property-graph` and the partition files (ADR-022 section 2.1).
- **Root file**: the file that holds the top-level record: `kind`, `files`, `partition`.
- **Partition**: a shard of the graph selected by a hash of an element's partition key (ADR-023 section 2.4; ADR-022 section 2.3).
- **Partition key**: the node identifier, or the text before the first `~` of a relationship identifier.
- **Storage mode of export**: the export that refuses identifiers the layout cannot hold (ADR-023 section 2.6).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A graph exported with `export --dir`, loaded with `load DIR` and exported again produces byte-identical files, for the demo graph and for a graph of 100,000 elements.
- **SC-002**: On the merge-scenario harness the layout merges cleanly at least as many of the 16 independent pairs as the canonical single file (8 of 16), and no damage case escapes `check`. *Measured: 10 of 16 (11 of 16 after the trailing-comma amendment of ADR-021, which adds A2)* at 4,096 and at 16 files (A1, A3, A4, A7, A8, A10, A12, C1, C2, C4); B3 and C3 are caught; no undetected damage. The figures against SPIKE-019 (11 at 16 files, with the identifier as a property) are in the harness README.
- **SC-003**: `check DIR` on a layout directory of 100,000 elements takes no more than 25% longer and 25% more memory than `check --join` of the same graph in one canonical file (1.1 s and 716 MB for `check` at 100,000 elements today, spec 015). *Measured* (50,000 nodes and 50,000 relationships over 4,096 files): `check DIR` 1.11 s and 146 MB, against 1.09 s and 694 MB for one file; `load DIR` 3.3 s; `export --dir` 1.4 s.
- **SC-004**: Every layout code has a case in the conformance collection that fails before the code exists, and the partition vectors for 1, 256 and 4,096 files agree with an independent SHA-256 computation (the `sha256sum` tool) for at least 100 identifiers.
- **SC-005**: A person who has never used the tool can follow `demos/` and `docs/quickstart.md` from a graph in a database to a checked, committed directory with two commands.
- **SC-006**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `scripts/check-public-api.sh` pass, and the Python and TypeScript suites pass with the `layout` cases skipped as unsupported.

## Assumptions

- ADR-020 section 7 (directory read as one graph, implied `--require-ids`) and ADR-023 section 2.7 (identifier-shape codes) are accepted and amend what increment 1 shipped; some of them (directory input to `check`, `--join` over directories) already exist, and the plan starts from the code as it is.
- The identifier-shape error codes are named in ADR-023 section 2.7 (`id.tilde-in-node` and the others there) and are used as written.
- Identifiers reach a database through `@id` (ADR-001) or an identity property (ADR-002, ADR-023 section 2.6). A database whose elements have neither cannot be exported to the layout until increment 4.
- Rust's standard library has no SHA-256, though Python and Node do. The crate carries its own short implementation in `src/layout.rs` (no new dependency), checked against the FIPS 180-4 vectors and, through `conformance/layout-vectors.txt`, against Python's `hashlib`.
- The harness, perf test and demo reuse the machinery of increments 1 and 2.
- Python and TypeScript do not implement the layout in this increment; the conformance cases are declared as an unsupported capability for them.
- The stop point: after this increment the layout is used for a while before increment 4 starts (plan note).

## Deviations and findings

- `load DIR` reads the directory as one text after the check, not file by file: 4,096 separate loads of 100,000 elements took 234 s against 3 s, because each load scans the database for the elements it matches.
- `fix` takes a file, not a directory, and the new codes have no fix: `layout.misplaced` would move an element between files, and `layout.file-name` would rename a file, which no single-file fix can do (ADR-010 section 4). The remedy for both is `export --dir` from a database loaded from the directory.
- ADR-023 section 2.7 says the shape rules "are built with the minting command"; they are built here, since a layout directory needs them to be safe, and `id.prefix-shape` applies to any identifier in the minted form.
- Python and TypeScript read a root file's kind as `file.kind` with the plain message of ADR-003 section 2.1, not the directory message, until they follow the Rust crate.
