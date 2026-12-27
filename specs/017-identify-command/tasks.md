# Tasks: The `identify` Command (spec 017)

**Input**: `specs/017-identify-command/` (spec.md, plan.md, research.md, data-model.md, contracts/cli.md, quickstart.md)

**Implements**: ADR-023 sections 2.3, 2.4 and 2.9. Commits cite ADR-023.

**Order**: tests are written and seen to fail before the code they cover (constitution VI). A task with `[P]` touches files no other open task touches. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` at the end of each phase.

## Phase 1: Setup

- [X] T001 Add `getrandom = "0.3"` to `[dependencies]` in `Cargo.toml` with a comment citing research D1; confirm `cargo build` adds no new crate to `Cargo.lock` and `scripts/check-public-api.sh` passes
- [X] T002 [P] Create empty modules `src/identify.rs` and `src/writer.rs` with a `//!` header naming ADR-023 2.9 and 2.3, and declare them in `src/lib.rs`
- [X] T003 [P] Create `tests/identify.rs` with the shared helpers (run the binary on a temp directory, read a file, build a layout directory with `export_layout`'s text) and add `mod` wiring as `tests/layout.rs` does

## Phase 2: Foundational (blocks every story)

- [X] T004 Write failing unit tests in `src/writer.rs` for `Prefix`: a root prefix is "`w` + 10 characters of `a-z2-7`"; a delegated prefix appends `_N` to a root or delegated prefix; anything else is rejected with the rule named; 10,000 draws are distinct and of the right alphabet and length (SC-005)
- [X] T005 Implement `Prefix` (parse, display, `draw()` from `getrandom` at 5 bits per character, `delegate(n)`) and the identifier form `<prefix>.<counter>` in `src/writer.rs`
- [X] T006 Write failing unit tests in `src/identify.rs` for the model pass on `canonical::Document`: selection of anonymous nodes, hops and inline ends; stored-direction source of a backward hop; an inline anonymous end becomes its own statement; a multi-hop chain is split one statement per hop; a bare `()` is selected
- [X] T007 Make `sorted_units` and `identity` in `src/canonical.rs` `pub(crate)`, and implement in `src/identify.rs` the selection and the rewrite of `Document` units (`Selection`, `Plan`, the hoisting of inline ends, splitting of chains, stored-direction source), with no generator yet (identifiers supplied by a closure)
- [X] T008 Add `Command::Identify` and the options `--all`, `--generate`, `--prefix`, `--start`, `--delegate`, `--mapping`, `--json` to `src/main.rs` (parse only), with the usage errors of contracts/cli.md (`--start` without `--prefix`, an option the command does not have such as `--some`, `--all` with `--delegate`, `--delegate` with an input, `-o` with a directory, an unknown generator, a malformed prefix, `--mapping -` with a graph on standard output), and the help text; usage-error tests in `tests/identify.rs` first

**Checkpoint**: the modules compile, the prefix and the model pass are tested, the command parses.

## Phase 3: User Story 1 - Name the anonymous elements of a file (P1)

**Goal**: `identify FILE` names every element with no identifier under a prefix, keeps every other identifier, and writes the canonical text.
**Independent test**: a file with anonymous nodes, an anonymous relationship, an inline anonymous end and an element with an identifier; run with `--prefix` and `--start`; read the result; run `check --join --require-ids`; run again.

- [X] T009 [US1] Write failing tests in `tests/identify.rs` for scenarios 1 to 6 of story 1: anonymous node gets `<prefix>.N`; anonymous relationship gets `source~<prefix>.N` with the source's identifier after the run; kept identifiers are untouched ("valid or not", no shape judgment); a graph in which every element has an identifier gives the canonical text with no prefix drawn and no counter used; same input, prefix and start give identical bytes, and the result of a run is unchanged by another run; an anonymous path `(:A)-[:R]->(:B)-[:S]->(:C)` has each element defined once and the loaded output equals the loaded input in labels, types, properties, endpoints and element count (scenario 3; FR-011)
- [X] T010 [P] [US1] Write failing tests in `tests/identify.rs` for the input gate and the canonical refusals: an input with a parse error, an undefined reference, a kind conflict or an identifier defined twice stops with the diagnostics of `check --join`, exit status 2, nothing written; a construct the canonical form does not cover is refused with the reason
- [X] T011 [P] [US1] Write failing tests in `tests/identify.rs` for the report of FR-009: the counts (read, kept, named), the generator, the prefix and counter range and the files changed on standard error; `--json` gives one object with the fields of contracts/cli.md on standard output when the graph goes elsewhere and is refused as a second output when it goes there; nothing else is written to standard output
- [X] T012 [US1] Implement the `prefix-counter` generator in `src/identify.rs`: nodes first in the canonical order of the merged document, then relationships, "one counter for nodes and relationship suffixes, increasing within the run"; the verification of the whole assignment against the identifiers of the input before anything is written (data-model: "no identifier is defined twice")
- [X] T013 [US1] Implement `identify_texts(inputs, options) -> Result<Identified, Failure>` in `src/identify.rs` (the input gate through `strict::check_set`; `from_source` per file; plan; canonical write; report) and export it from `src/lib.rs` with `IdentifyOptions`, `Selection`, `Generator`, `Identified` and the `Report` of plan decision 10
- [X] T014 [US1] Implement `run_identify` for a file in `src/main.rs`: read, run, write in place through `write_atomically`, `-o FILE`, `-` to standard output, the report on standard error, exit statuses 0 and 2, the report lines and `--json`; make T009, T010 and T011 pass
- [X] T015 [P] [US1] Add `tests/positions` cases for the diagnostics the gate reports through `identify` (position of a duplicate definition and of an undefined reference) following the existing pattern in `tests/positions/`

**Checkpoint**: a file can be identified with an explicit prefix.

## Phase 4: User Story 3 - A writer prefix drawn once and never reused (P1)

**Goal**: with no `--prefix`, the writer draws a root prefix, records it with the counter, and continues the counter on the next run; `--delegate` hands out sub-prefixes.
**Independent test**: two runs on one clone continue the counter; a copied state file is refused when it would reissue an identifier; `--delegate` twice gives two prefixes.

- [X] T016 [US3] Write failing unit tests in `src/writer.rs` for the state file: the resolution order "`--prefix` (and `--start`), then `RELATE_GRAM_WRITER` (with `RELATE_GRAM_COUNTER`, else 1), then the state file `relate-gram/writer` in `$XDG_CONFIG_HOME`, else `~/.config`"; the format (prefix line, next counter line, then `<prefix> <next delegation number>` lines); a malformed file is an error naming the file; the lock file `writer.lock` is exclusive; a file holding only delegations has no prefix lines
- [X] T017 [US3] Implement `WriterState`, `Source` and the resolution in `src/writer.rs`; read and write the state through a temporary file and a rename; the exclusive lock held for the run (plan decision 6)
- [X] T018 [US3] Write failing CLI tests in `tests/identify.rs` for story 3 scenarios 1 to 6 with `XDG_CONFIG_HOME` pointed at a temp directory: first run draws and records a prefix and prints it; second run continues the counter; `--prefix` reads and changes no recorded state; `--delegate` prints the next sub-prefix, records it, and a second call prints another; a prefix and counter that would reissue an identifier of the input are refused naming the first one; a lock held by another run fails and says so; `--start` without `--prefix` is a usage error; no file of the input holds a counter or a prefix registry (FR-005); `--prefix X --delegate` with no state file creates a file that holds only that delegation; a graph with nothing to name draws nothing and writes no state
- [X] T019 [US3] Wire the writer state into `run_identify` in `src/main.rs`: the prefix is drawn lazily (plan decision 5); the counter range is reserved in the state file before any graph file is written (plan decision 6); `--delegate` prints and records without reading a graph; make T018 pass

**Checkpoint**: a person can run `identify` repeatedly without naming a prefix.

## Phase 5: User Story 4 - Identify a layout directory (P1)

**Goal**: `identify DIR` writes each element into the partition file its identifier selects and rewrites only files that change.
**Independent test**: export a directory with a key property, add anonymous elements to some partition files, run `identify DIR`, run `check DIR`.

- [X] T020 [US4] Write failing tests in `tests/identify.rs` for story 4: every changed partition file is canonical and holds each element in the file its identifier selects (ADR-022); an unchanged file keeps its bytes and modification time; `root.gram`, dot-files and files that are not partition files are untouched; a relationship whose start node is in another file is placed by its source; a directory with anonymous elements, a misplaced element and an identifier that breaks the shape rules is accepted (the gate is the join rules only), the misplaced element is moved and the report lists its files; an element already in the right file does not move; a directory with files and no layout root is refused with the `export --dir` message; a partition file left with no element is removed; `-o` with a directory is a usage error; after the run `check DIR` reports nothing about identifiers; the loaded directory equals the loaded input in labels, types, properties, endpoints and element count
- [X] T021 [US4] Implement the directory path in `src/identify.rs`: merge the files' documents (in the byte order of the file names), run the plan, group units by `layout::partition_of_identifier(layout::partition_key(id), files)`, name files with `layout::file_name`, return the changed files and the files to remove; the gate is `strict::check_set` over the partition files without `root.gram` (plan decision 8; `check_set_layouts` would refuse the anonymous elements)
- [X] T022 [US4] Implement `run_identify` for a directory in `src/main.rs`: read with the same walk as `check`, write all new texts to temporary files then rename together, remove emptied files, leave everything else; "writes all files or none" on any error before the renames; make T020 pass
- [X] T023 [P] [US4] Add a failure-injection test in `tests/identify.rs`: an unwritable directory leaves every input file byte-identical

## Phase 6: User Story 2 - Natural key as identifier (P1)

**Goal**: `--generate property:NAME` gives nodes the value of a property as their identifier.
**Independent test**: one file with nodes that have the property, one node without it, two nodes that share a value.

- [X] T024 [US2] Write failing tests in `tests/identify.rs` for story 2 scenarios 1 to 6: the value becomes the identifier and the property stays in the record; a node without the property, a value that is "not a string or an integer, empty, containing `~`, or in the minted form", two nodes with one value, and a value equal to another node's identifier (selected or already identified) each exit 2 listing the nodes by position and write nothing; relationships take `source~suffix` with a minted suffix under the writer prefix
- [X] T025 [US2] Implement the `property:NAME` generator and its refusals in `src/identify.rs`; make the `--generate` parse in `src/main.rs` accept `property:NAME`; make T024 pass
- [X] T026 [P] [US2] Add position tests in `tests/positions/` for the node positions listed by each `property:NAME` refusal

## Phase 7: User Story 5 - Rename everything on purpose (P2)

**Goal**: `--all` gives every element a new identifier, rewrites every reference, and keeps the old identifiers only in `--mapping FILE`.
**Independent test**: a file with `n0`, `n1`, `r0` identifiers run with `--all`.

- [X] T027 [US5] Write failing tests in `tests/identify.rs` for story 5 scenarios 1 to 6: every element named and every reference rewritten; the report on standard error says the old identifiers are not recorded when `--mapping` is absent and writes nothing else to standard output; `--mapping FILE` has one `old<TAB>new` line per renamed element in the canonical order of the old identifiers and no line for an element that had none; `--mapping -` writes to standard output and is refused when the graph goes there; `--all --generate property:NAME` applies the refusals of story 2; on a directory every element is in the file its new identifier selects and the loaded graph equals the input's; two runs give different outputs (documented)
- [X] T028 [US5] Implement `Selection::All` and the old-to-new map in `src/identify.rs` (order of assignment: old identifier bytes, nodes first) and the mapping text; add `--mapping` handling and the report note in `src/main.rs`; make T027 pass

## Phase 8: User Story 6 - Concurrent creation merges with plain git (P1)

**Goal**: the writers scenarios with `identify` as the writers' tool give the results of `expected-writers.txt`.
**Independent test**: `WRITERS=8 IDENTIFY=1 scripts/merge-scenarios/writers.sh`.

- [X] T029 [US6] Add the `IDENTIFY=1` mode to `scripts/merge-scenarios/writers.sh`: each writer appends anonymous lines to its branch file(s) and runs `$RELATE_GRAM identify` with its own `RELATE_GRAM_WRITER` (and `RELATE_GRAM_COUNTER=1`) before committing; the default mode keeps the script's own minting; update the header comment
- [X] T030 [US6] Run both modes for the forms `one-file` and `partitioned` with 32 writers; reconcile `scripts/merge-scenarios/expected-writers.txt` (the rows must not change; if a row changes, stop and report it); add the copied-state damage case (two clones with one state file) as the W5 form in `IDENTIFY=1` mode
- [X] T031 [US6] Extend `tests/merge_scenarios.rs` with an ignored-by-default test for `IDENTIFY=1` (8 writers, both forms) comparing with `expected-writers.txt`, following the existing test's pattern; add the layout-directory two-writer scenario (story 6 scenario 2) as a test in `tests/identify.rs` using plain `git merge` in a temp repository
- [X] T032 [P] [US6] Update `scripts/merge-scenarios/README.md`: the `IDENTIFY` mode, the known limit that the same relationship added twice is two relationships (story 6 scenario 4)

## Phase 9: User Story 7 - Export points to the command (P2)

**Goal**: the error of `export --dir` for elements with no identifier names the two ways forward.
**Independent test**: export a graph with anonymous elements to a directory.

- [X] T033 [US7] Update the expectation in `tests/layout.rs` (and any conformance `export` case that quotes the text) to the new message, run to see it fail; then change the messages at `src/export.rs` (the two "a layout directory holds only identified elements" sites) to name `--identity property --node-id-property NAME` and "export to a file and run `relate-gram identify --all` on it (an export writes sequential identifiers)"; codes and exit status unchanged
- [X] T034 [US7] Add a test in `tests/identify.rs`: `export`, `identify --all` (an export writes `n0`/`r0`, so plain `identify` has nothing to name) and `check --join --require-ids` succeed in turn on the demo graph, and the identified file loads to a graph equal to the database (story 7 scenario 2, SC-001)

## Phase 10: User Story 8 - Demo, docs and conformance (P3)

**Goal**: a newcomer can run a demo; Python and TypeScript are held to the cases later.
**Independent test**: `demos/run.sh`; the Rust conformance tests.

- [X] T035 [US8] Add the capability `identify` (`how: "declared"`) to `conformance/capabilities.gram`; document the `identify` case kind in `conformance/README.md` (files `case.gram` with `requires`, settings `prefix`, `start`, `generate`, `all`; `input.txt`; `identified.txt`; optional `mapping.txt`; `Error` nodes for refusals)
- [X] T036 [US8] Write failing runner tests, then implement `tests/conformance/identify.rs` (read through `gram-frame` as the other kinds do; register in `tests/conformance/mod.rs`, `suite.rs` and the checks of `tests/conformance_checks.rs`); add `conformance/identify/` cases: name node, name relationship, inline end, backward hop, chain split, nothing to name, kept invalid identifier, property generator, each refusal, `--all` with mapping
- [X] T037 [P] [US8] Make the Python and TypeScript runners skip `identify` cases by capability name: declare `identify` unsupported in `python/tests/declared-capabilities.gram` and `typescript/test/declared-capabilities.gram` (a declared file may only remove a capability); run `pytest python/tests` (CI only if Python `relate` is missing locally) and `npm test` in `typescript/` and confirm the skips are reported by name (FR-015, SC-007)
- [X] T038 [P] [US8] Add `demos/11-identify/` (`README.md`, input gram file, `run.sh`, `expected.txt`): identify a file, merge two writers' branches with plain git, check; make `demos/run.sh` include it and pass
- [X] T039 [P] [US8] Update `docs/supported-gram.md`: when to use `identify` and when a natural key instead, the options, report and exit statuses, the writer state and "a copy takes a new prefix", the limits (hub relationships, the same relationship added twice, `--all` on a shared graph), the decision that no code of this increment has a fix (ADR-010 section 4), and any row of a diagnostic the increment adds
- [X] T040 [P] [US8] Update `docs/quickstart.md` with the workflow of quickstart.md step 4 (export, `identify --all`, check) and the writer prefix
- [X] T041 [P] [US8] Update `CLAUDE.md` (Command section: `identify`, `src/identify.rs`, `src/writer.rs`, the `identify` case kind, spec 017) (the index tables of `design/*/README.md` are kept by the skills; do not hand-edit them)

## Phase 11: Polish and cross-cutting

- [ ] T042 Perf (SC-004 done, memory budget eased: the input is read once, so `identify` takes 1.19 times the time and 1.40 times the memory of `normalize --canonical` at 100,000 elements, against 1.25 and 1.50; open for later optimization: memory back to 1.25, by a lean plan for the gate and no second copy of the document when naming; the SC-001 check at 100,000 elements is not written, only at 300 nodes in `tests/identify.rs`): add an ignored test to `tests/perf.rs` for SC-004 (100,000 elements, release): `identify` takes no more than 25% longer and 25% more memory than `normalize --canonical`, and add the SC-001 check on the same graph (export to a file, `identify --all`, `check --join --require-ids`, load, compare with the database in labels, types, properties and endpoints); run `cargo test --release --test perf -- --ignored --nocapture` and record the numbers in the plan's notes
- [X] T043 Add `CHANGELOG.md` `[Unreleased]` entries: the `identify` command, the `identify` case kind, the changed `export --dir` message, the `getrandom` dependency
- [X] T044 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `CONFORMANCE_REQUIRE_LINT=1 cargo test --no-fail-fast`, `scripts/check-public-api.sh`, `demos/run.sh`, `scripts/merge-scenarios/run.sh canonical` and `layout` (9 and 11 of 16 unchanged) and the `writers.sh` rows; tick every task above; note in the PR any step that could not run locally (Python `relate` module)
- [X] T045 Run `/speckit-analyze` again, resolve findings, then update the RFC-009 progress memory and the plan note's increment 4 status

## Dependencies and order

- Phase 1 then Phase 2 block all stories. Phases follow dependencies, not priority: US2 is P1 and sits after US3 and US4 only because they share `main.rs`.
- US1 (Phase 3) needs only Phase 2: it runs with `--prefix`. US3 (Phase 4) extends US1 with the state file. US4 (Phase 5) needs US1. US2 (Phase 6) and US5 (Phase 7) need US1; US5 also uses the directory path of US4 for its scenario 4. US6 (Phase 8) needs US3 and US4. US7 needs only US1. US8 needs the commands of the earlier stories.
- Within a phase, tests come first; a task without `[P]` waits for the task before it.

## Parallel opportunities

T002 and T003; T009 and T010 (tests in one file, but written together); T015 beside T014; T023 beside T022; T026 beside T025; T032 beside T031; T037 to T041 in any order after T036.

## Implementation strategy

- **MVP**: Phases 1 to 3 (a file identified under an explicit prefix) is a usable command. The increment's stop point is Phase 8: the 32-writer scenarios give the recorded rows with `identify` as the writers' tool.
- Ship in the order of the phases; each phase ends with fmt, clippy and tests green.
