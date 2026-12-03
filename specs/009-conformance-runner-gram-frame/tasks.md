# Tasks: The Conformance Runner over gram-frame (Stage 3)

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-016 2.5; ADR-015.

- [x] T001 Add `tests/conformance/gramread.rs`: header record and top-level patterns from a gram-frame lowering
- [x] T002 Differential test of the old and new readers over every `.gram` file under `conformance/`: all 250 equal (research 1)
- [x] T003 [US2] Point `case.rs`, `checks.rs`, `capabilities.rs`, `results.rs` and `expected.rs` at the new reader; `value.rs` reads `gram_value` values
- [x] T004 [US2] Move `conformance_smoke.rs` and the reader-facing unit tests; record the weakened duplicate rule (research 2)
- [x] T005 [US3] Remove `relateby-gram` and `relateby-pattern`; `cargo tree --all-targets` lists neither
- [x] T006 [US1] 214 cases in both passes, the Rust-only tests, lint (`CONFORMANCE_REQUIRE_LINT=1`) and the corpus pass; `git diff main -- conformance/` is empty
- [x] T007 [US4] Constitution 2.6.0, ADR-015 pointer, `CLAUDE.md`, `conformance/README.md`
- [x] T008 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`

## Notes

- **Version** bump is made at release.
- **Not filed:** two asks for gram-frame, drafted in `design/notes/2026-12-03-gram-frame-presence-facts.md`: every appearance of an identifier (restores "defined more than once" for a bare `(a)` before `(a:N)`), and whether a header record was written (restores the header rule for `{}`). See research items 2 and 6.
