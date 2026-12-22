# Tasks: The Strict Check and the Merge-Scenario Harness

Implements ADR-020. Tests come before the code they cover (constitution VI).

## Phase 1: Library
- [X] T001 [US1] `tests/strict.rs` (inputs written inline, no fixture directories) with failing cases: undefined node, node defined in another file, duplicate definition, kind conflict, relationship defined/referenced across files (valid, endpoints differ, defined nowhere), `--require-ids`, ordering, parse error in one input, identity-property refusal
- [X] T002 [US1] Codes `id.undefined-reference` and `id.missing` in `src/diagnostics.rs` (and `ALL`)
- [X] T003 [US1] `src/strict.rs`: `Input`, `SetOptions`, `SetReport`, `check_set`, the join; re-export in `src/lib.rs`

## Phase 2: Command
- [X] T004 [US2] Tests in `tests/cli_strict.rs` first: directory expansion and order, dot-entries and symlinks skipped, empty directory, `-` once and twice, `--require-ids` and identity-property usage errors, exit statuses, `--max-errors` across inputs, summary line, unchanged non-strict output
- [X] T005 [US2] `--join`, `--require-ids`, directory expansion and usage errors in `src/main.rs`; help text

## Phase 3: Harness and demo
- [X] T006 [US3] Port the scenarios of SPIKE-010 as `scripts/merge-scenarios/scenarios/<id>/{base,ours,theirs,expected}.gram`, `scenario.txt`, `port-from-spike.py` and `run.sh` (scratch repo outside the tree, real `git merge`, strict check, table); `expected.txt` from the measured run (3 of 16, `tests/merge_scenarios.rs` compares it); README
- [X] T007 [US4] `demos/08-merge-check/` (README, `run.sh`, `expected.txt`), a row in `demos/README.md`; CI already runs `demos/run.sh`

## Phase 4: Performance, docs, checks
- [X] T008 Ignored performance test in `tests/perf.rs` (100,000 elements over files); measured 0.79 s in release for 100,000 elements over 64 files (budget 5 s)
- [X] T009 `docs/supported-gram.md` rows and the joined-check section, `docs/quickstart.md`, `CLAUDE.md`
- [X] T010 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`, `cargo test`, `demos/run.sh`, scenario script run twice

Notes: the Python demos (01, 02, 04) need `pip install ./python` and were not run here; `external/tree-sitter-gram` was initialized for `tests/corpus.rs`.
