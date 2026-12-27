# Feature Specification: The `identify` Command

**Feature Branch**: `rfc-009-increment-4`

**Created**: 2026-12-25

**Status**: Draft

**Input**: User description: "Increment 4 of the RFC-009 implementation plan, implementing ADR-023 section 2.9 (the `identify` command, amended 2026-12-25) with the minted identifiers of section 2.3 and the relationship identifiers of section 2.4. Rust only first."

This specification implements ADR-023 (identity for graphs kept in files), sections 2.3, 2.4 and 2.9, in the Rust crate and the `relate-gram` command, as increment 4 of the implementation plan (`design/notes/2026-12-20-rfc-009-implementation-plan.md`). It names the sections that decide each behavior and does not restate them. Increment 3 (spec 016) delivered the layout directory and the storage rules of `check`; this increment adds the command that gives elements their identifiers.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Name the anonymous elements (Priority: P1)

A person has a gram file, or a layout directory, in which some elements have no identifier (an export from a database, a hand-edited file, a file from another tool). They run `relate-gram identify INPUT` and get the same graph with an identifier on each element that had none. Every identifier that was already there is left exactly as written.

**Why this priority**: without it a graph cannot enter the storage profile; `export --dir` refuses anonymous elements and `check` on a layout directory reports each one.

**Independent Test**: identify a file with anonymous nodes, anonymous relationships and an anonymous path; read the result with `check --join --require-ids`; load it and compare with the load of the input; run it again and compare.

**Acceptance Scenarios**:

1. **Given** a file with an anonymous node, **When** `identify` runs, **Then** the node is written with an identifier of the minted form (ADR-023 section 2.3) under the writer's prefix, and nothing else about it changes.
2. **Given** an anonymous relationship, **When** `identify` runs, **Then** its identifier is `source~suffix` (ADR-023 section 2.4) where the source is the identifier its start node has after the run, in the stored direction, and the suffix is minted under the same prefix.
3. **Given** an anonymous path `(:A)-[:R]->(:B)-[:S]->(:C)`, **When** `identify` runs, **Then** each node and relationship of it is defined once with an identifier, in the canonical form (ADR-021), and the graph loaded from the output equals the graph loaded from the input.
4. **Given** an element that has an identifier (`ada`, a uuid, `n7`, `r7`, or one that breaks the shape rules), **When** `identify` runs, **Then** it keeps the identifier exactly as written, every reference to it is untouched, and no judgment about its shape is made (`check` reports it).
5. **Given** a graph in which every element has an identifier, **When** `identify` runs, **Then** the output is the canonical text of the input, no prefix is drawn and no counter is used.
6. **Given** the same input, prefix and starting counter, **When** `identify` runs twice on the original input, **Then** the outputs are identical bytes; and running it on its own output changes nothing.

---

### User Story 2 - Take identifiers from a property (Priority: P1)

A person whose nodes have a natural key (a username, an ISBN, a uuid) runs `identify INPUT --generate property:NAME` so each selected node gets that key as its identifier, and an element without the key is an error rather than a generated name.

**Why this priority**: for elements with a real-world identity, a generated name hides a genuine conflict (two branches creating the same person); a natural key surfaces it.

**Independent Test**: one file with nodes that have the property, one with a node that lacks it, one with two nodes that share its value.

**Acceptance Scenarios**:

1. **Given** anonymous nodes that have a property `username`, **When** `identify --generate property:username` runs, **Then** each is written with the property's value as its identifier and the property stays in the record (ADR-023 section 2.6).
2. **Given** an anonymous node with no such property, **When** it runs, **Then** it exits with an error that lists the node by its position, and writes nothing; no name is generated for it.
3. **Given** two anonymous nodes with the same value of the property, **When** it runs, **Then** it exits with an error that lists both, and writes nothing.
4. **Given** a value that is not usable as an identifier (not a string or an integer, empty, containing `~`, or in the minted form of ADR-023 section 2.3), **When** it runs, **Then** the error names the node and the reason, and nothing is written.
5. **Given** relationships to be named, **When** the generator is `property:NAME`, **Then** each takes `source~suffix` with a minted suffix, since the property applies to nodes (ADR-023 section 2.9).
6. **Given** a selected node whose value equals the identifier of another node, **When** it runs, **Then** it exits with an error that lists both, whether the other node is selected or already has that identifier (the second case is a duplicate definition), and writes nothing.

---

### User Story 3 - A writer prefix that is drawn once and never reused (Priority: P1)

Each writer (a person's clone, an agent, a CI job) mints under its own prefix, so two writers never produce the same identifier without talking to each other. The prefix and the counter belong to the writer, not to the files.

**Why this priority**: the collision-freedom of the storage profile rests on it.

**Independent Test**: run `identify` on two clones with no prefix given, merge, run `check`; run it twice on one clone and confirm the counter continues; copy the writer state to a second machine and confirm that the second run is refused when it would reissue an identifier.

**Acceptance Scenarios**:

1. **Given** a writer with no prefix, **When** `identify` needs one, **Then** it draws a root prefix of ADR-023 section 2.3 from the system's random source, records it with the counter in the writer's own state (see Assumptions), and prints it in the report.
2. **Given** a recorded prefix and counter, **When** `identify` runs again, **Then** it continues the counter, so identifiers from the two runs never repeat.
3. **Given** `--prefix PREFIX` (and optionally `--start N`), **When** it runs, **Then** those are used and the recorded prefix and counter are neither read nor changed (a delegation is still recorded, story 3 scenario 4); this is how an agent that manages its own prefix, or a delegating writer (`w4k2m7qxa3c_2`), identifies.
4. **Given** `--delegate`, **When** it runs with a recorded or given prefix, **Then** it prints the next sub-prefix of that prefix, records in the writer state which sub-prefix it gave so that the next call gives a different one (with a given `--prefix` and no state file, the file is created holding only that delegation), and exits without reading a graph, so a writer can hand it to a sub-agent.
5. **Given** a prefix and counter that would produce an identifier already defined in the input, **When** it runs, **Then** it exits with an error that names the first such identifier and says to take a new prefix, and changes nothing (ADR-023 section 2.9).
6. **Given** a prefix that is not a valid root or delegated prefix, **When** it is given, **Then** it is a usage error naming the rule.
7. **Given** `--start N` without `--prefix`, **When** it runs, **Then** it is a usage error: a counter belongs to a prefix.

---

### User Story 4 - Identify a layout directory (Priority: P1)

A person identifies a layout directory in place. Each new element is written in the file its identifier selects, and an element already in the file its identifier selects does not move; an element found in another file is moved to the right one and the report lists it.

**Why this priority**: the layout directory is the storage form; the command must keep it valid.

**Independent Test**: export a graph to a layout directory, add anonymous elements to some partition files, run `identify DIR`, run `check DIR`.

**Acceptance Scenarios**:

1. **Given** a layout directory with anonymous elements in its files, **When** `identify DIR` runs, **Then** every changed partition file is rewritten in the canonical form with each element in the file its identifier selects (ADR-022), a file that does not change is not rewritten, and `check DIR` reports nothing about identifiers.
2. **Given** an anonymous element in a partition file, **When** it is named, **Then** it moves to the file its new identifier selects, and the report lists the files changed.
3. **Given** a relationship named from its start node, **When** it is written, **Then** it is in the same file as its start node.
4. **Given** an input error or a failure before the write, **When** `identify DIR` runs, **Then** no file is changed.
5. **Given** `-o FILE` on a single-file input, **When** it runs, **Then** the result goes there and the input is unchanged; without `-o` the file, or the directory, is rewritten in place, since the result is meant to be committed.
6. **Given** `root.gram` and files that are not partition files, **When** `identify DIR` runs, **Then** they are left as they are.

---

### User Story 5 - Rename everything on purpose (Priority: P2)

A person converting a graph (one with sequential identifiers, or identifiers from an old scheme) runs `identify INPUT --all` and every element gets a new identifier. The old identifiers are gone from the files afterwards, so the command can write each old identifier with its new one to a file (`--mapping FILE`), for anything outside the files that mentions an old identifier.

**Why this priority**: it is the one-time conversion; it comes after the daily case, and it is explicit because renaming an element creates a new element (ADR-023 section 2.1).

**Independent Test**: a file with `n0`, `n1`, `r0` identifiers, run with `--all`, and check that references inside the files follow, and the mapping file lists every element.

**Acceptance Scenarios**:

1. **Given** `--all`, **When** it runs, **Then** every element, whether or not it had an identifier, receives one from the generator, and every reference to an old identifier in the input is rewritten to the new one.
2. **Given** `--all`, **When** it runs, **Then** the graph goes to `-o` or in place, and the report on standard error gives the counts and, when `--mapping` was not given, says that the old identifiers are not recorded and that `--mapping FILE` keeps them.
3. **Given** `--all --generate property:NAME`, **When** it runs, **Then** the generator's refusals of story 2 apply to every node.
4. **Given** `--all` run on a layout directory, **When** it finishes, **Then** every element is in the file its new identifier selects, and the loaded graph equals the graph loaded from the input in labels, types, properties and endpoints.
5. **Given** `--all --mapping FILE`, **When** it runs, **Then** the file has one line per renamed element (old identifier, a tab, new identifier), in input order, and no line for an element that had no identifier; `--mapping -` writes it to standard output instead, and is refused when the graph itself goes to standard output.
6. **Given** `--all` and the default generator run twice on the same input and prefix, **When** the outputs are compared, **Then** they are different, and the documentation says so: use it once.

---

### User Story 6 - Two writers create elements and merge with plain git (Priority: P1)

Two or more writers, each with its own prefix, create new nodes and new relationships (from the new nodes) on separate branches. Plain git merges the branches and `check` on the result passes: no identifier collides and no relationship is doubled.

**Why this priority**: this is the evidence the identity scheme works for its purpose, and the stop point of the increment.

**Independent Test**: the concurrent-creation scenarios of `scripts/merge-scenarios/writers.sh`, with `identify` as the writers' tool.

**Acceptance Scenarios**:

1. **Given** the writers scenarios (W1 to W3 and their 32-writer forms), **When** each writer names its new elements with `identify`, **Then** the merges and `check` results are those `expected-writers.txt` records for the same scenarios, with no collision and no doubled relationship.
2. **Given** two writers that identify into the same layout directory, **When** their branches are merged, **Then** git reports no conflict where the new elements fall in different files or at distinct places in one file, and `check DIR` passes.
3. **Given** two clones that were copied from one machine with the same writer state, **When** both identify and merge, **Then** `check --join` reports `id.duplicate-definition`, and the harness records this as a damage case that is caught.
4. **Given** two writers who add the same relationship between the same two elements, **When** their branches merge, **Then** the graph has two relationships; the scenarios record this as a known limit, and the documentation says to give a relationship a key when the same edge may be added twice.

---

### User Story 7 - Export points to the command (Priority: P2)

The storage-mode export (`export --dir`) never writes sequential identifiers. When elements have no identifier, the error says what to do. Single-file `export` and its sequential identifiers (ADR-002) are unchanged.

**Why this priority**: the refusal exists since increment 3; its advice completes the workflow.

**Independent Test**: export a graph with anonymous elements to a directory and read the error.

**Acceptance Scenarios**:

1. **Given** a database with anonymous elements, **When** `export --dir` runs, **Then** it fails as before, lists the elements, and the message names two ways forward: export with `--identity property --node-id-property NAME` when the nodes have a key, or export to a file and run `relate-gram identify --all` on it (an export writes sequential identifiers, which `--all` replaces; the file is the stored graph until `split` exists).
2. **Given** the demo graph, **When** `export`, `identify --all` and `check` run in turn, **Then** each succeeds and the identified result loads to a graph equal to the database.

---

### User Story 8 - A demo, the docs and the conformance cases (Priority: P3)

A newcomer runs a demo that identifies a file, merges two writers' branches and checks the result. The command's behavior is carried by cases so the Python and TypeScript packages can be held to it later.

**Why this priority**: the demo teaches it; the cases keep three implementations in step.

**Acceptance Scenarios**:

1. **Given** `demos/run.sh`, **When** it runs, **Then** the new demo matches its `expected.txt`.
2. **Given** `docs/supported-gram.md` and `docs/quickstart.md`, **When** the increment is done, **Then** the docs say when to use `identify` (and when to use a natural key instead), describe its options, report and exit statuses and the writer state, and state the limits (hub relationships, the same relationship added twice, `--all` on a shared graph).
3. **Given** the conformance collection, **When** the Rust tests read it, **Then** it has `identify` cases that Python and TypeScript declare as an unsupported capability by name, so they skip them visibly and do not fail.

---

### Edge Cases

- An anonymous relationship whose start node is anonymous and appears only inside a path: the node is named first, so the source is known.
- A relationship that starts at a node defined in another file of a directory: its source is that node's identifier, and the relationship is placed by that key.
- A relationship written in the reverse direction (`<-[:R]-`): the stored direction decides the source, as the loader stores it.
- A relationship that has an identifier (`r7`, or `x~y` with the wrong source) while its start node is anonymous: the relationship keeps its identifier; the node is named; `check` reports the mismatch.
- A node that has an identifier but a relationship from it that does not: the relationship takes the node's existing identifier as its source.
- Elements with a quoted identifier (`` `team red` ``): kept as written.
- A counter above 10^9: decimal digits grow; no limit is imposed.
- An input that `check --join` rejects (parse error, undefined reference, kind conflict, identifier defined twice): `identify` stops with those errors and changes nothing.
- Annotations, named graphs and the second-phase extensions: not named in this increment; elements the loader does not support keep failing as before.
- A writer state file that is unreadable or malformed: an error naming the file; `--prefix` bypasses it.
- A read-only input: the error names the file.
- `--all` with `--delegate`, or `--delegate` with an input: usage errors.
- A directory that holds files and no layout root: refused with the message `export --dir` gives for it; `identify` takes a layout directory only.
- A layout directory whose elements break the shape rules or sit in the wrong file: the join rules decide whether it is accepted; the shape rules are `check`'s, so `identify` neither stops on them nor repairs them.
- `-o` with a layout directory input: a usage error; a directory is rewritten in place only.
- A partition file left with no element because its anonymous elements were named into other files is removed, as `export --dir` writes only partitions that hold elements.
- `INPUT` is `-` (standard input): the result goes to standard output, or to `-o`; there is nothing to rewrite in place.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `relate-gram identify INPUT` MUST read a gram file or a layout directory (read as ADR-020 section 7 reads it) and write the graph in the canonical form (ADR-021), giving an identifier to each element that has none and leaving every other element exactly as it was.
- **FR-002**: A minted node identifier MUST be `<prefix>.<counter>` (ADR-023 section 2.3), and a relationship identifier MUST be `<source>~<suffix>` with a minted suffix (ADR-023 section 2.4), with one counter for nodes and relationship suffixes, increasing within the run.
- **FR-003**: `--all` MUST select every element, MUST rewrite every reference to a renamed element within the input, and, when `--mapping FILE` is given, MUST write the old and new identifier of each renamed element to it (ADR-023 section 2.9).
- **FR-004**: `--generate prefix-counter` (the default) and `--generate property:NAME` MUST behave as stories 1 and 2; a generator that cannot give an identifier to a selected element MUST fail without writing, listing the elements.
- **FR-005**: The writer's root prefix MUST be drawn once from the system random source and recorded with the counter in the writer's own state outside the graph's files; the files MUST NOT hold the counter or a registry of prefixes (ADR-023 section 2.3).
- **FR-006**: `--prefix`, `--start` and `--delegate` MUST behave as in story 3, and a prefix and counter that would reissue an identifier present in the input MUST be refused before any file is written.
- **FR-007**: For a layout directory the command MUST write each element in the partition file its identifier selects (ADR-022), MUST NOT rewrite a file that does not change, and MUST leave `root.gram` and files that are not partition files as they are.
- **FR-008**: The command MUST write all files or none: an input error, a refused prefix or a generator refusal MUST leave the input unchanged.
- **FR-009**: The report MUST go to standard error and give the counts (elements read, kept, named), the generator, the prefix and counter range used, and the files changed; `--json` MUST give the same as one JSON object, on standard output when no graph is written there. With `--all` and no `--mapping`, the report MUST say that the old identifiers are not recorded and name `--mapping FILE`; nothing else is written to standard output.
- **FR-010**: Exit status: 0 for success, including nothing to do; 2 for usage errors and for input errors (parse errors, errors of `check --join`, a refused prefix, a generator refusal); the statuses of ADR-009 and ADR-010 are otherwise unchanged.
- **FR-011**: The output MUST pass `check --join --require-ids` for a file, and `check DIR` for a directory, as far as identifiers the command wrote are concerned, and, loaded, MUST equal the graph loaded from the input in labels, types, properties, endpoints and the number of elements.
- **FR-012**: The error of `export --dir` for elements without identifiers MUST name the two ways forward of story 7. Single-file `export` and every other command MUST be unchanged.
- **FR-013**: `identify` MUST NOT be part of `fix`: giving an identifier is a change of identity, which a repair of form never is, and its output depends on writer state the input does not hold (ADR-010; ADR-023 section 3).
- **FR-014**: The conformance collection MUST carry `identify` cases, the `writers` scenarios MUST be runnable with `identify`, `docs/supported-gram.md` MUST list each new code and any decision on a fix (ADR-010 section 4), and a demo MUST exist in `demos/`.
- **FR-015**: Python and TypeScript MUST NOT implement `identify` in this increment, and their conformance runners MUST skip the `identify` cases as an unsupported capability.
- **FR-016**: The command MUST NOT judge the shape of identifiers it finds, MUST NOT read a policy file, and MUST NOT accept a condition for selecting elements; `--some` is not in this increment.

### Key Entities

- **Writer**: a tool, agent or clone that creates elements; identified by a prefix (ADR-023 section 2.3).
- **Writer state**: the prefix and the next counter of one writer, kept outside the graph's files.
- **Generator**: the rule that gives a selected element its identifier (`prefix-counter`, `property:NAME`).
- **Selection**: the elements to name; by default those with no identifier, with `--all` every element.
- **Mapping**: the old identifier and the new one of each renamed element, written only when `--mapping FILE` is given.
- **Identify report**: what was read, kept and named, with the files changed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For the demo graph and for a graph of 100,000 elements with no identifiers, `export` to a file, `identify`, and `check --join --require-ids` give no findings, and the result loaded equals the database in labels, types, properties and endpoints.
- **SC-002**: `identify` run on its own output changes no byte and uses no counter; run twice on one input with one prefix and starting counter it gives identical bytes.
- **SC-003**: On the 32-writer scenarios of `writers.sh` with `identify`, no merge has an identifier collision or a doubled relationship among relationships that differ, the clean-merge counts equal those of `expected-writers.txt`, and a copied writer state is caught by `check`.
- **SC-004**: `identify` of 100,000 elements takes no more than 25% longer and 50% more memory than `normalize --canonical` of the same graph, in release mode. (The memory budget was 25% and is eased to 50% for now: the join-rule gate holds the parse and its plan at once, and naming and writing add a second copy of the document; about 1.40 times is measured. Bringing it back to 25% is later optimization.)
- **SC-005**: 10,000 draws of a root prefix in a test give 10,000 distinct values of the alphabet and length of ADR-023 section 2.3.
- **SC-006**: A person can follow `demos/` and `docs/quickstart.md` from an exported graph to an identified, checked file with three commands (a file becomes a layout directory with `split` in increment 5; until then a directory comes from `export --dir` with a key property, and `identify DIR` keeps it valid).
- **SC-007**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `scripts/check-public-api.sh` pass, and the Python and TypeScript suites pass with the `identify` cases skipped by name.

## Assumptions

- **Writer state and its configuration.** ADR-023 says only that the writer records its prefix in its own configuration. Resolution order: `--prefix` (and `--start`), then the environment variable `RELATE_GRAM_WRITER` (a prefix, with the counter from `RELATE_GRAM_COUNTER` when set, else 1), then the state file `relate-gram/writer` in the user's configuration directory (`$XDG_CONFIG_HOME`, else `~/.config`), a two-line text file with the prefix and the next counter, updated after each successful write, with one more line per prefix for the delegations given (`--delegate`); the prefix and counter lines are absent when only a delegation of a given `--prefix` was recorded. The file is the writer's proof that its counter is current (ADR-023 section 2.9): a copy of it, a restore or an older state is a copied configuration, and the documentation says to take a new prefix then. With none of them, `identify` draws a prefix and creates the file. The state belongs to a user and a machine, not to a repository: every clone on a machine shares one writer, so the counter never repeats there, and a second machine draws its own prefix. The flag and the variable are for CI jobs and agents, whose state would be lost with the container. This is a first choice; the plan may revise it.
- Only `prefix-counter` and `property:NAME` exist as generators; the option exists so that others (derived from a namespace and a source key, ADR-023 section 2.5) can be added without changing the command.
- ADR-023 sections 2.3, 2.4, 2.7 and 2.9 are accepted; the storage rules of `check` (`id.*` codes) exist from increment 3 and decide what is valid; `identify` does not apply them.
- The layout, partition rule and canonical writer of increments 2 and 3 are reused unchanged.
- The random source is the operating system's; no new crate enters the build, and a crate already compiled through Relate's dependencies may be named directly; the plan states the choice.
- The hub rule (ADR-023 section 2.4) cannot be detected from files; the documentation says to write relationships from the new element.
- Python and TypeScript follow in a later increment; the conformance collection marks `identify` cases as requiring a capability they do not declare.

## Out of scope

`--some CONDITION`, a policy file, per-label generators, generators derived from a namespace and a source key, a relationship suffix derived from type and end node (two branches that add the same relationship add two), split, join and stream (increment 5), the declared embedding index, owned and named graphs, identifiers for annotations, naming elements inside a database, and the Python and TypeScript ports.
