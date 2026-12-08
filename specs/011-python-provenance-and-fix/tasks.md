# Tasks: The Python Package on gram-frame Provenance, and fix

**Input**: [spec.md](spec.md), [plan.md](plan.md); ADR-017, ADR-010.

- [x] T001 Pin `gram-frame==0.1.9`; `read.py` and `profile.py` read `lower_with_provenance`
- [x] T002 [US1] Map `focus_span`, `related` and `dropped` as the Rust profile does; positions for every `reject` case from provenance
- [x] T003 [US1] Delete `scan.py`, `USE_SOURCE_SCAN`, `POSITION_DEPENDENT` and the scan-mode test fixtures
- [x] T004 [US2] `fix_frame.py` (a port of `src/fix_frame.rs`) and `fix.py` (a port of `src/fix.rs`), with `fix` exported from the package
- [x] T005 [US2] Runner: the `fix` case kind and the fixed-point check; declare `fix`
- [x] T006 [US3] Amend ADR-017 (2.7 resolved, 2.2, 2.5); README, CHANGELOG, `docs`, `CLAUDE.md`
- [x] T007 Verify: `pytest python/tests` in both passes; `git diff main -- conformance/ src/` empty; `cargo test`

## Notes

- **Result:** `scan.py` deleted; all 75 checkable `reject` cases agree on code and position; all 63 `fix` cases pass in both passes; 214 of 215 cases pass and 1 is the known failure `load/typed-date`. `git diff main -- conformance/ src/` is empty.
- **Version:** the package is 0.2.0 (it gains `fix`); not published.
