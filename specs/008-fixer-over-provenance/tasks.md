# Tasks: The Fixer over gram-frame Provenance (Stage 2)

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-016 2.3; SPIKE-008.

- [x] T001 Pin `gram-frame =0.1.4` and run the suite (`Cargo.toml`); all 206 cases pass unchanged (commit e191ed9)
- [x] T002 [US2] Add four fix cases for strings in dropped elements (`conformance/fix/annotate-string-in-{duplicate-key,invalid-value,duplicate-definition,cycle}-element`); they pass on the tree-walk fixer
- [x] T003 [US1] Add `src/fix_frame.rs`: lower once, no syntax errors, `arrow_at`, `tag_at`, `array_at`, `string_spans`
- [x] T004 [US1] Move `propose` and `annotate` in `src/fix.rs` onto `fix_frame`; delete `arrow_of`, `ancestor`, `brackets`
- [x] T005 [US1] All 55 fix cases, 206 cases in both passes and the Rust-only tests pass unedited
- [x] T006 [US3] Delete `src/fix_tree.rs`; move `tree-sitter` and `tree-sitter-gram` to dev-dependencies; `cargo tree -e normal` lists neither under relate-gram
- [x] T007 Index the lookups (binary search over sorted spans) after the first timing was 2.6 times the tree walk; 1.2 times now (research 1)
- [x] T008 [US4] Constitution 2.5.0, ADR-016 2.3, 2.4, 2.6 and section 4 note, ADR-007 pointer, `CLAUDE.md`
- [x] T009 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh`, `tests/perf.rs`

## Notes

- **Corrected claim.** SPIKE-008 and the draft spec said the build would no longer need a C compiler; the grammar is still compiled for gram-frame. Corrected in the spike, the spec and ADR-016.
- **Syntax-error files** keep today's behavior (spec 008 US2 scenario 3).
- **Version** bump is made at release.
