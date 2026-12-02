# Tasks: Reading Gram Through gram-frame (Stage 1)

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-016.

Format: `- [x] T### [P?] [US?] Description with path`. All tasks are done on branch `spec-007-gram-frame-stage-1`.

## Phase 1: Setup

- [x] T001 Add `gram-frame = "=0.1.3"` to `Cargo.toml` with a comment naming ADR-016 section 2.4; update `Cargo.lock`
- [x] T002 Record the timings of `main` before the change (`tests/perf.rs`, `cargo bench --bench load_export`) in `research.md`

## Phase 2: Foundational

- [x] T003 Move the fixer's tree-sitter reading to `src/fix_tree.rs` (was `src/syntax.rs`); point `src/fix.rs` at it
- [x] T004 Add `src/read.rs`: UTF-8 check with `input.encoding`, BOM handling, syntax and missing-token diagnostics, sort, cap at `max_diagnostics` with the total counted
- [x] T005 Add `src/profile.rs`: the load plan types (moved unchanged from `plan.rs` and `values.rs`), the row classifier, the strictness rule and the header check

## Phase 3: US1 Same results through gram-frame (P1)

- [x] T006 [US1] Map every gram-frame diagnostic code in `report_frame_diagnostics` (exhaustive `match`, no wildcard), including `unresolved-member` (ADR-016 2.2)
- [x] T007 [US1] Report constructs (`construct.subject-pattern`, `construct.annotation`, double colon) from provenance, outermost only
- [x] T008 [US1] Convert values (scalars, arrays, tags) and flag range, measurement, map, octal and overflow from `value_node_kind`
- [x] T009 [US1] Route `check` and `load` in `src/lib.rs` through `read::read`; `src/load.rs` imports the plan types from `profile`
- [x] T010 [US1] All 206 conformance cases pass in both flag passes, unedited (`tests/conformance.rs`, `tests/conformance16.rs`)
- [x] T011 [US1] Contract, position, round-trip, corpus, fix and command tests pass; `tests/syntax.rs` is unedited and reads through the `__test_support` shim in `src/lib.rs`

## Phase 4: US2 Untested items established

- [x] T012 [US2] `id.reference-only` position confirmed by the `load/identity` and `load/embedding-f32` cases
- [x] T013 [US2] SC-006 checked with `cargo test --release --test perf -- --ignored --nocapture`; timings in `research.md`
- [x] T014 [US2] The fixer's exact edit positions stay on the tree-sitter tree; the 55 fix cases pass (the provenance question of ADR-016 stays for the fixer's own stage)

## Phase 5: US3 Guards

- [x] T015 [P] [US3] `tests/frame_mapping.rs`: every gram-frame code is listed; unresolved members are one construct error; a rejected value is reported at the value; the cap applies to the combined errors and the total counts all
- [x] T016 [P] [US3] `tests/grammar_kinds.rs`: a grammar node kind neither read nor ignored fails; a stale listed kind fails

## Phase 6: Polish

- [x] T017 Remove `src/plan.rs`, `src/values.rs` (public paths gone; the crate version rises at release as a pre-1.0 minor)
- [x] T018 Update `docs/supported-gram.md` (tag the reader cannot lower) and `CLAUDE.md` (parser bullet)
- [x] T019 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`

## Notes

- **Test-first deviation (Constitution VI).** The collection and contract tests were the failing tests during the work (four conformance cases and three contract tests failed until the profile's arrow-direction handling was fixed). `tests/frame_mapping.rs` and `tests/grammar_kinds.rs` were written after the code; each was checked by mutation (removing a mapping arm, or a kind from a list, makes it fail).
- **Behavior difference.** A tag that gram-value rejects (spelled like `true`) is a `construct.unsupported` error at the value, where it was a `value.tag-dropped` warning (research finding 2). To raise upstream with gram-frame.
- **Benchmark.** `benches/load_export.rs` panicked in its typed section on `main` too: it wrote points as WKT, which the `point` tag rejects. Fixed (research finding 7).
- **Version.** The crate version bump is made at release, not here.
