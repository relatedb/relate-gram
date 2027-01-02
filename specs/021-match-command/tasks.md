# Tasks: The match command

**Input**: `specs/021-match-command/` (spec, plan, research, data-model, contracts/cli.md); ADR-026.
**Tests**: required and written first (Constitution VI). Each is run and seen to fail before the code it covers.

## Phase 1: Setup

- [X] T001 Create `src/matching/{mod,pattern,graph}.rs` skeletons and `pub mod matching;` in `src/lib.rs`

## Phase 2: Foundational

- [X] T002 Add a pattern mode to `src/profile.rs` (`build_pattern`): undirected arrow kept, no type allowed (research R3)
- [X] T003 Add the `match` command to `src/main.rs`: parse `-e`, `-f`, `--id`, refuse the options of contracts/cli.md,
      read patterns then inputs; add its help in `src/help.rs` and the top-level help

## Phase 3: User Story 1 - node patterns, gram output (P1) (MVP)

- [X] T004 [US1] Tests in `tests/matching.rs`: labels, properties, value comparison, the four written forms give one
      output, no match, idempotence, usage errors of patterns with positions, limits of 1,000 patterns and 64 KiB
- [X] T005 [US1] Pattern splitting and reading in `src/matching/pattern.rs` (research R2)
- [X] T006 [US1] Read inputs into definitions in `src/matching/graph.rs`, and node matching and output through the
      writer in `src/matching/mod.rs`

## Phase 4: User Story 2 - relationship patterns (P1)

- [X] T007 [US2] Tests in `tests/matching.rs`: direction, undirected, type, ends, `-e` and `-f` union, self-loops,
      anonymous paths, output passes `check --join`
- [X] T008 [US2] Relationship matching and chain output in `src/matching/mod.rs`

## Phase 5: User Story 3 - damaged input (P2)

- [X] T009 [US3] Tests in `tests/matching.rs`: dropped node, dropped relationship, inline ends, relationship on a
      dropped node, comments and positions, undefined references, syntax error and within-file kind conflict
      (not searched), cross-file kind conflict, exit status 2
- [X] T010 [US3] Blank-and-read-again and the searched/skipped rule in `src/matching/graph.rs` (research R1, R4)

## Phase 6: User Story 4 - locations, count, files, quiet (P2)

- [X] T011 [US4] Tests in `tests/matching.rs`: `-n`, `-c`, `-l`, `-q`, `-o`, standard input, directory paths,
      exclusive options
- [X] T012 [US4] The report forms in `src/matching/mod.rs` and `src/main.rs`

## Phase 7: User Story 5 - `--id` and `--empty-ends` (P3)

- [X] T013 [US5] Tests in `tests/matching.rs`: node and relationship ids, unknown id, empty ends, anonymous ends
- [X] T014 [US5] `--id` and `--empty-ends` in `src/matching/mod.rs`

## Phase 8: Polish

- [X] T015 Comparison with Relate in `tests/matching_relate.rs` (ADR-026 2.3, SC-003)
- [ ] T016 [P] Add the `match` half to `demos/16-match-without-tools/` (`run.sh`, `expected.txt`, `README.md`) and
      `demos/README.md`
- [ ] T017 [P] Document in `docs/supported-gram.md`, `docs/quickstart.md`, `README.md`, `CHANGELOG.md`, `CLAUDE.md`
- [ ] T018 Performance check against `check --join` (SC-006) in `tests/perf.rs`
- [ ] T019 `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --release`, `demos/run.sh`,
      `scripts/check-public-api.sh`; walk `specs/021-match-command/quickstart.md`

## Dependencies

T001-T003, then US1, US2, US3, US4, US5, then Polish. US3 to US5 each depend only on US1 and US2.
