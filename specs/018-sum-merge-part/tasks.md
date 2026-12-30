# Tasks: `sum`, `merge` and `part`

## Phase 1: one header record (story 4)
- [x] T001 `file.duplicate-record` in `src/diagnostics.rs` and `src/strict.rs`
- [x] T002 A record in any file works for `load`/`normalize` of a directory (`src/main.rs`)
- [x] T003 Repair commands in the message (`src/main.rs`); `identify` partition record (`src/identify.rs`)

## Phase 2: merge (story 1)
- [x] T004 `src/compose.rs`: inputs, gate, combine; `merge`
- [x] T005 `merge` subcommand

## Phase 3: sum (story 2)
- [x] T006 Renaming and header accumulation; `sum` subcommand

## Phase 4: part (story 3)
- [x] T007 Partitioning; `part` subcommand sharing the directory writing

## Phase 5: cases, demos, docs (story 5)
- [x] T008 `tests/compose.rs`
- [x] T009 Conformance cases and capabilities; Python and TypeScript declarations
- [x] T010 Demos 12 and 14
- [x] T011 `docs/`, CHANGELOG, CLAUDE.md
- [x] T012 Performance budget in `tests/perf.rs`; all checks
