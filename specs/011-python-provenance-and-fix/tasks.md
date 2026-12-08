# Tasks: The Python Package on gram-frame Provenance, and fix

**Input**: [spec.md](spec.md), [plan.md](plan.md); ADR-017, ADR-010.

- [ ] T001 Pin `gram-frame==0.1.9`; `read.py` and `profile.py` read `lower_with_provenance`
- [ ] T002 [US1] Map `focus_span`, `related` and `dropped` as the Rust profile does; positions for every `reject` case from provenance
- [ ] T003 [US1] Delete `scan.py`, `USE_SOURCE_SCAN`, `POSITION_DEPENDENT` and the scan-mode test fixtures
- [ ] T004 [US2] `fix_frame.py` (a port of `src/fix_frame.rs`) and `fix.py` (a port of `src/fix.rs`), with `fix` exported from the package
- [ ] T005 [US2] Runner: the `fix` case kind and the fixed-point check; declare `fix`
- [ ] T006 [US3] Amend ADR-017 (2.7 resolved, 2.2, 2.5); README, CHANGELOG, `docs`, `CLAUDE.md`
- [ ] T007 Verify: `pytest python/tests` in both passes; `git diff main -- conformance/ src/` empty; `cargo test`
