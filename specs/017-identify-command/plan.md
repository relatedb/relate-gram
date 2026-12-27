# Implementation Plan: The `identify` Command

**Branch**: `rfc-009-increment-4` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

Implements ADR-023 sections 2.3, 2.4 and 2.9 (amended 2026-12-25), with the canonical writer of ADR-021 and the layout of ADR-022. The plan names the ADRs and does not restate them.

## Summary

Two new modules and a command. `src/identify.rs` holds the pure rules: it takes the parsed documents of a file or of a layout directory, selects elements, gives them identifiers through a generator, rewrites references, and returns the new texts, a report and a mapping. `src/writer.rs` holds the writer's identity: drawing a root prefix, the state file, and the resolution order of the spec. `src/main.rs` gains `identify`, which reads the input, runs the join check as a gate, takes the writer state, and writes files. The canonical writer (`canonical.rs`) is reused unchanged, so the output is the canonical text by construction. The conformance collection gains an `identify` case kind, `writers.sh` gains a mode in which writers create anonymous elements and name them with the command, and a demo and the docs follow.

## Technical Context

- **Language**: Rust 2021. One new direct dependency, `getrandom` 0.3 (already compiled as a dependency of Relate's tree; research D1).
- **Input model**: `canonical::from_source` already turns a file into a `Document` (units with optional identifiers and ends) with no database. `identify` works on that model; nothing is loaded into Relate, and no Relate API is used.
- **Testing**: `tests/identify.rs` (library and CLI), unit tests in `identify.rs` and `writer.rs`, conformance `identify` cases, the `writers` harness, demo `11-identify`, a perf test.
- **Performance goal**: 100,000 elements within 25% of `normalize --canonical` in time and 50% in memory (SC-004; the memory budget is eased for now, see its note in the spec).
- **Constraints**: Relate's public items only (`scripts/check-public-api.sh`); no change to the output of any existing command except the text of one `export --dir` error (spec story 7).

## Constitution Check

| Principle | Result |
|---|---|
| I (design before code) | Pass: ADR-023 2.9 is accepted and reviewed; the plan names sections and does not restate them; commits cite ADR-023. |
| II (strict subset, loud failures) | Pass: an input the join check rejects stops the command with those errors; a generator that cannot name an element fails listing it; nothing is approximated. Constructs the canonical form does not cover are refused as `normalize` refuses them. |
| III (identity preserved), as amended by ADR-004 | Pass: an identifier already written is kept (the canonical writer may spell it differently); new identifiers are written into the file and become the identity; `--all` is the one explicit renaming, and `--mapping FILE` records it. |
| IV (round-trip fidelity) | Pass: the loaded output equals the loaded input in labels, types, properties, endpoints and element count (FR-011), and the output is byte-stable (SC-002). |
| V (Relate's public API only) | Pass: the command reads no database. |
| VI (test-first) | Pass: tasks order the failing tests before each module; position tests for each refusal that has a source position. |
| Rust constraints | Pass: `getrandom` is not a parser and adds no `unsafe` of ours; fmt and clippy gates unchanged. |

No violation; no Complexity Tracking entries.

## Design decisions

1. **Work on the canonical `Document`, not on text.** `canonical::from_source` gives units with `Node`, `Hop` and `End`. `identify` rewrites identifiers in that model and calls the canonical writer, so reference rewriting cannot miss a spelling and the output is canonical by construction. Inputs the form does not cover (`from_source` returns `Err`) are refused with the reason, as `normalize` does.
2. **Inline anonymous ends become definitions.** A node written inside a hop (`(a)-[:R]->()`) has no statement of its own. When it is selected it receives an identifier and is written as its own node statement, and the hop refers to it by identifier. A multi-hop chain, which exists only where hops share an anonymous node, is split into one statement per hop. Both follow from naming the shared node.
3. **Order of assignment.** All files of a directory are merged into one document and sorted as the canonical writer sorts; selected nodes are named in that order, then selected relationships, with one counter. The result depends on the elements and not on how they are spread over files, which gives the same bytes for the same input, prefix and start (SC-002). `--all` names elements in the order of their old identifiers, nodes first.
4. **A relationship's source is its start node in stored direction.** For a backward hop (`<-[:R]-`) that is the hop's other end. The source is the identifier the start node has after the run, so nodes are named before relationships.
5. **The writer prefix is drawn lazily.** The prefix and counter are needed only when a minted identifier is: a graph with nothing to name draws nothing and writes no state (spec story 1, scenario 5). `property:NAME` with relationships to name needs the prefix for their suffixes.
6. **State is reserved before the graph is written.** The counter range is written to the state file (through a temporary file and a rename) before any graph file, under an exclusive lock file; a failed write leaves a gap in the counter and never a reissued identifier. A second `identify` of the same writer that finds the lock fails and says so.
7. **Refusal is checked on the assignment, before any write.** Every identifier the run would write is tested against the identifiers of the input; the first collision is named and nothing is written. A property generator tests its values the same way (ADR-023 2.9).
8. **The input gate is the join rules and nothing more.** `strict::check_set` runs first over the files of the input (the partition files of a directory, without `root.gram`), with the load settings of the command and without `--require-ids`. `check_set_layouts` is not used: it adds `--require-ids`, the layout codes and the shape codes, which would refuse the anonymous elements this command exists to name and would judge identifiers it must leave alone (ADR-023 2.9). Any error of the join check stops the command with those diagnostics and exit status 2; warnings are not shown. A directory that holds files and no layout root is refused as `export --dir` refuses it.
9. **Directory output is by partition.** Each unit is placed by the partition of its identifier's key (`layout::partition_of_identifier`). A unit already in the file its identifier selects stays there; a unit found in another file moves, and the report lists the files changed. A file whose text equals its current bytes is not rewritten; a file left with no element is removed; `root.gram`, dot-files and files that are not partition files are untouched. All new texts are written to temporary files in the directory first and renamed together, so a failure before the renames changes nothing. A failure during the renames is the one residual risk, reported with the files already renamed.
10. **Report.** One `Report` is built by the library and shown as three lines on standard error or as the JSON object of contracts/cli.md; it is what FR-009 tests.
11. **Where output goes.** A file input is rewritten in place through `write_atomically` (the result is meant to be committed); `-o FILE` leaves the input alone; input `-` goes to standard output or `-o`. A directory is rewritten in place only. The report is on standard error; `--json` prints it on standard output only when no graph goes there.
12. **Conformance.** A new case kind `identify` and a capability `identify` (declared in `capabilities.gram`); the Python and TypeScript runners skip it by capability name. Directory behavior stays in Rust tests, as for spec 016 (the collection has no directory case form).
13. **Scenarios.** `writers.sh` gets an `IDENTIFY=1` mode in which each writer appends anonymous lines to its branch and runs `identify` with its own `RELATE_GRAM_WRITER`; the default mode keeps the script's own minting so that both agree with `expected-writers.txt`.
14. **No fix.** `identify` is not part of `fix` (FR-013); the new diagnostics have no fix, and `docs/supported-gram.md` records that decision (ADR-010 section 4).

## Project Structure

### Documentation

```text
specs/017-identify-command/
├── spec.md   plan.md   research.md   data-model.md   quickstart.md
├── contracts/cli.md
└── tasks.md              # created by /speckit-tasks
```

### Source

`src/identify.rs` (new), `src/writer.rs` (new), `src/lib.rs` (public items), `src/main.rs` (command and options), `src/export.rs` (the text of the `export --dir` error), `src/canonical.rs` (`sorted_units` and `identity` become `pub(crate)`: the order of assignment is the canonical order); `Cargo.toml` (`getrandom`); `tests/identify.rs` (new), `tests/conformance/identify.rs` (new case kind), `conformance/identify/` (cases) and `conformance/capabilities.gram`; `scripts/merge-scenarios/writers.sh` and `expected-writers.txt`; `demos/11-identify`; `docs/supported-gram.md`, `docs/quickstart.md`, `CLAUDE.md`; `python/` and `typescript/` runners (skip by capability only).

**Structure decision**: pure rules in `identify.rs` and `writer.rs`, files and process state in `main.rs`, matching the split of `layout.rs` and `run_export_dir` in spec 016.
