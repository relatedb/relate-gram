# Tasks: The Conformance Runner over gram-frame (Stage 3)

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-016 2.5; ADR-015.

- [x] T001 Add `tests/conformance/gramread.rs`: header record and top-level patterns from a gram-frame lowering
- [x] T002 Differential test of the old and new readers over every `.gram` file under `conformance/`: all 250 equal (research 1)
- [x] T003 [US2] Point `case.rs`, `checks.rs`, `capabilities.rs`, `results.rs` and `expected.rs` at the new reader; `value.rs` reads `gram_value` values
- [x] T004 [US2] Move `conformance_smoke.rs` and the reader-facing unit tests
- [x] T005 [US3] Remove `relateby-gram` and `relateby-pattern`; `cargo tree --all-targets` lists neither
- [x] T006 [US1] 214 cases in both passes, the Rust-only tests, lint (`CONFORMANCE_REQUIRE_LINT=1`) and the corpus pass; `git diff main -- conformance/` is empty
- [x] T007 [US4] Constitution 2.6.0, ADR-015 pointer, `CLAUDE.md`, `conformance/README.md`
- [x] T008 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`

## Notes

- **Version** bump is made at release.
- **Upstream:** the two facts the runner needed, every appearance of an identifier and whether a header was written, were filed as gram-frame#8 and #9 and shipped in 0.1.6 (research items 2 and 6; note `design/notes/2026-12-03-gram-frame-presence-facts.md`); the runner pins `=0.1.6`.
- [x] T009 Pin `gram-frame =0.1.6`; restore the duplicate-definition and empty-header rules from `mentions` and `record_span`
