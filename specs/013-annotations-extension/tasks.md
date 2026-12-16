# Tasks: The annotations Extension in the Rust Crate

## Phase 1: Settings and diagnostics
- [X] T001 `Extensions` in `src/settings.rs`, field on both settings, `extension.unknown` and the six `annotation.*` codes in `src/diagnostics.rs`

## Phase 2: US1, US2 Load
- [X] T002 [US1] Read annotation rows into the plan in `src/profile.rs` (both spellings, forward references, relationship targets)
- [X] T003 [US2] `annotation.labels`, `.nested`, `.target`, `.anonymous-target`; extension-off messages name the extension
- [X] T004 [US1] `@of` property and missing-target check in `src/load.rs`; counts in `src/lib.rs`

## Phase 3: US3 Export
- [X] T005 [US3] Classification, checks, bracket spelling and extension-off failure in `src/export.rs`

## Phase 4: US4 Command
- [X] T006 [US4] `--extension` in `src/main.rs`, refused on `fix`; report line for annotations

## Phase 5: Conformance and tests
- [X] T007 `extensions` setting, counts keys, capability, version 0.2.0 in the Rust runner and collection files
- [X] T008 Cases: 10 `load`, 6 `reject`, 12 `export`; Python and TypeScript runners skip them by the declared capability
- [X] T009 `tests/cli.rs` tests, settings unit test, `tests/perf.rs` annotation test (SC-004)

## Phase 6: US5 Docs and checks
- [X] T010 `docs/supported-gram.md`, `conformance/README.md`, ADR-015 pointer, `CLAUDE.md`
- [X] T011 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`, `cargo test`, Python and TypeScript suites
