# Feature Specification: `sum`, `merge` and `part`

**Feature Branch**: `018-sum-merge-part`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Spec 018: the sum, merge and part commands (ADR-024, accepted), in the Rust crate first, including the one-header-record rule of ADR-020 section 8 (file.duplicate-record with repair commands). Python and TypeScript declare the new conformance capabilities unsupported."

This specification implements ADR-024 (composition and division) and ADR-020 section 8 (one header record) in the Rust crate and the `relate-gram` command. It names the sections that decide each behaviour and does not restate them; where the two differ, the ADR wins. It uses these terms: a **header record** is the `{...}` that may open a gram file and describes the graph as a whole; an element is **defined** where its labels and properties are written and **referred to** elsewhere by its identifier; a **layout directory** is a graph written as `root.gram` and partition files (ADR-022).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Combine accounts of one graph with `merge` (Priority: P1)

A person has two files that describe some of the same elements: an older and a newer version, or two parts of a graph. They run `relate-gram merge A B -o graph.gram` and get one graph in which each identifier is one element.

**Why this priority**: nothing combines two definitions of one element today short of editing by hand, and the repair message of story 4 depends on this command.

**Independent Test**: merge the two files of case 6 of `demos/12-compose-without-tools`; merge a graph with itself; merge the parts of a graph.

**Acceptance Scenarios**:

1. **Given** two definitions of one node, **When** `merge` runs, **Then** the node has the labels of both and the properties of both, the later input winning a shared key (ADR-024 section 2.3), and the summary counts the values replaced.
2. **Given** a graph `A` in which every element has an identifier, **When** `merge A A` runs, **Then** the output is `A`.
3. **Given** one identifier used for a node and for a relationship, or one relationship identifier with different end nodes, **When** `merge` runs, **Then** it fails with `id.kind-conflict` or `id.endpoints-differ`, naming both places, and writes nothing.
4. **Given** a relationship referred to in one input and defined in another, **When** `merge` runs, **Then** it succeeds; **Given** a reference that no input defines, **Then** it succeeds with a warning and the reference stays in the output.
5. **Given** differing header records in two inputs, **When** `merge` runs, **Then** the keys are united and the later value wins.

---

### User Story 2 - Keep both graphs with `sum` (Priority: P1)

A person has graphs from separate sources that reuse identifiers, and does not yet know which mean the same thing. They run `relate-gram sum A B` and every element of both is in the result.

**Why this priority**: today such files are refused, and renaming with `sed` also rewrites property values.

**Independent Test**: sum a graph with itself and count the elements; sum files whose identifiers collide, run twice, compare the bytes.

**Acceptance Scenarios**:

1. **Given** `sum A A`, **When** it runs, **Then** the output holds two copies of `A`, the second under renamed identifiers, and passes `check --join`.
2. **Given** colliding identifiers `ada`, `ada#2` and `ada~k1`, **When** `sum` renames them, **Then** the new names are those of ADR-024 section 2.2, the same on every run.
3. **Given** a property value that contains a renamed identifier, **When** `sum` runs, **Then** the value is unchanged.
4. **Given** an incremented identifier whose unsuffixed form is in no input, **When** `sum` runs, **Then** it warns with `id.counter-without-base`.
5. **Given** an input with a reference it does not define, **When** `sum` runs, **Then** it fails with `id.undefined-reference` and writes nothing.
6. **Given** header records with differing values, **When** `sum` runs, **Then** they accumulate as ADR-024 section 2.2 says; values of different types, or differing `embedding` values, fail with `header.type-conflict`.

---

### User Story 3 - Divide a graph into a directory with `part` (Priority: P1)

A person has a graph in one file and wants it in git as a layout directory, with no database. They run `relate-gram part graph.gram -o DIR`.

**Why this priority**: the only route today goes through a database.

**Independent Test**: part a file, `check` the directory, `merge` it back and compare.

**Acceptance Scenarios**:

1. **Given** a file in which every element has an identifier of the storage shape (ADR-023), **When** `part` runs, **Then** `check DIR` passes and `merge DIR` equals the input, header record included.
2. **Given** anonymous elements, **When** `part` runs, **Then** they are placed as ADR-024 section 2.4 says and `merge DIR` still equals the input.
3. **Given** an input that fails the join rules, or a header with a `files` or `partition` key, **When** `part` runs, **Then** it fails and writes nothing.
4. **Given** `--files N`, **When** `part` runs, **Then** it behaves as for `export --dir`, default 4,096; an existing directory is treated as `export --dir` treats it.

---

### User Story 4 - One header record per graph (Priority: P1)

A person has a directory in which two files open with a header record. Every command that reads it as one graph refuses it with a message that says how to repair it.

**Why this priority**: today `check --join` passes such a directory and `load` fails on it with a bare syntax error.

**Independent Test**: directories with differing, identical, `kind`-only and second-file records; run `check`, `check --join`, `load`, `normalize` and `identify` on each; then run the commands the message prints.

**Acceptance Scenarios**:

1. **Given** two records in a directory or in the inputs of `check --join`, identical or not, **When** any command reads them as one graph, **Then** it fails with `file.duplicate-record`, naming both places (ADR-020 section 8).
2. **Given** one record in any file of a directory, **When** `load` or `normalize` runs, **Then** it succeeds.
3. **Given** the error, **When** the person runs the commands it prints, **Then** they succeed and the result has one record.
4. **Given** a record in a partition file of a layout directory, **Then** it is a second record.
5. **Given** files checked one at a time, **Then** nothing changes.

---

### User Story 5 - Demos, documentation and conformance cases (Priority: P2)

A newcomer runs demos 12 and 14 and sees the plain-tool failures followed by the commands that solve them. The cases hold the Python and TypeScript packages to the same behaviour later.

**Acceptance Scenarios**:

1. **Given** `demos/run.sh`, **Then** demos 12 and 14 show both halves and match their `expected.txt`.
2. **Given** `docs/supported-gram.md` and `docs/quickstart.md`, **Then** they describe the three commands, each new code and its fix decision, and say to run `identify` before `part` for a graph with anonymous elements.
3. **Given** the conformance collection, **Then** it has `sum`, `merge` and `part` cases, which the Python and TypeScript runners skip by name.

---

### Edge Cases

- `-` given twice: a usage error. A directory is one input.
- One input: `sum` and `merge` accept it.
- `-o` naming one of the inputs: the inputs are read in full before anything is written.
- `--extension`, `--node-id-property`, `--relationship-id-property`: usage errors.
- A renamed identifier that needs backticks: written with them.
- A taken `source~suffix` after renaming: ADR-024 section 2.2, rule 4.
- An anonymous end node on an identified relationship defined twice under `merge`: `id.endpoints-differ`, even for `merge A A`.
- A layout directory as input: its root record counts only when it has keys beyond `kind`, `files` and `partition`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The command MUST offer `sum INPUT... [-o FILE]`, `merge INPUT... [-o FILE]` and `part INPUT [--files N] -o DIR`, with the common rules of ADR-024 section 2.1.
- **FR-002**: `sum` MUST behave as ADR-024 section 2.2.
- **FR-003**: `merge` MUST behave as ADR-024 section 2.3.
- **FR-004**: `part` MUST behave as ADR-024 section 2.4.
- **FR-005**: Each command MUST write all of its result or nothing, write `sum` and `merge` results in the multiline format, and put diagnostics and summaries on standard error.
- **FR-006**: Every error about two places MUST name both, with file, line and column.
- **FR-007**: A graph read from several files MUST have at most one header record, as ADR-020 section 8 says, in every command that reads one.
- **FR-008**: The `file.duplicate-record` message MUST write out the repair commands with the user's paths: `merge`, then `identify` only when an element has no identifier, then `part` only when the input was a directory.
- **FR-009**: `check --join` MUST keep its other rules unchanged (ADR-024 section 2.5).
- **FR-010**: New codes MUST be listed in `docs/supported-gram.md` with a fix decision (ADR-010 section 4); none of the header or identity errors has an automatic fix.
- **FR-011**: The conformance collection MUST carry cases for the three commands under new capabilities, which the Python and TypeScript packages declare unsupported.

### Key Entities

- **Input**: a file, standard input or a directory, read alone before being combined.
- **Element**: a node or relationship, with or without an identifier.
- **Header record**: the graph's own definition; at most one per graph read.
- **Combination summary**: what `sum` renamed and `merge` replaced.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every demo graph, `merge` of the parts that `part` makes equals the original, and `merge A A` equals `A` when every element has an identifier.
- **SC-002**: The same inputs in the same order give identical bytes on every run.
- **SC-003**: A person can repair a directory with two header records by running only the commands the message prints.
- **SC-004**: Every directory that loads before this change still loads.
- **SC-005**: Each command completes on a graph of 100,000 elements within the time and memory budget the plan sets against `normalize --format multiline`.

## Assumptions

- A result's header record is written only when it has a key other than `kind`; equality already treats the two alike (ADR-024 section 2).
- A `files` or `partition` key in an input to `part` is reported as `header.reserved-key`; ADR-024 names no code.
- The summary counts a property value or type as replaced only when it changes.
- When a repair involves several inputs, the printed `merge` lists the files of the directory that has two records and the other inputs as given.
- A number after `#` is treated as a counter; the warning is the only signal (ADR-024 section 4).

## Out of Scope

The Python and TypeScript implementations, partitioning schemes other than hashing, combining annotations, naming a graph from a list-valued `name`, and recording old identifiers.
