# Tasks: The Python Package

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-017, ADR-015.

## Setup

- [ ] T001 `python/pyproject.toml`, package skeleton, `pytest` config, a virtual environment recipe in `python/README.md`

## US1 - The runner (first, so later stories start as failing cases)

- [ ] T002 [US1] `tests/conformance/gramread.py`: header record and top-level patterns from `gram_frame.lower`
- [ ] T003 [US1] Case, expected-graph, value-table and capability readers (ports of `case.rs`, `expected.rs`, `value.rs`, `capabilities.rs`)
- [ ] T004 [US1] Database dump, graph comparison, results file, known failures, declared capabilities, two flag passes
- [ ] T005 [US1] `test_conformance.py`: every case runs; the results file lists all cases

## US2 - check

- [ ] T006 [US2] `diagnostics.py`, `settings.py`, `read.py` (UTF-8, syntax errors)
- [ ] T007 [US2] `profile.py`: row classification and every rejection of `docs/supported-gram.md`; `check`
- [ ] T008 [US2] Known failures for position-dependent cases, counted

## US3 - load

- [ ] T009 [US3] `values.py`: parameter binding for every value kind and tag
- [ ] T010 [US3] `load.py`: identity and merge (ADR-001, ADR-004), one transaction, in-transaction refusal, report
- [ ] T011 [US3] `load` and `reject` cases pass

## US4 - export, normalize

- [ ] T012 [US4] `export.py` and `normalize`
- [ ] T013 [US4] `export` cases and `exported.txt` round trips pass

## US5 - release

- [ ] T014 [US5] README (collection version, generated skip list), CI job, `RELEASING.md` section, docs link
- [ ] T015 [US5] Clean-environment install; quickstart runs in CI

## Verification

- [ ] T016 `git diff main -- conformance/ src/` empty; `cargo test` passes; `pytest` in both passes
