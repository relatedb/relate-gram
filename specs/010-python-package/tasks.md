# Tasks: The Python Package

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-017, ADR-015.

## Setup

- [x] T001 `python/pyproject.toml`, package skeleton, `pytest` config, a virtual environment recipe in `python/README.md`

## US1 - The runner (first, so later stories start as failing cases)

- [x] T002 [US1] `tests/conformance/gramread.py`: header record and top-level patterns from `gram_frame.lower`
- [x] T003 [US1] Case, expected-graph, value-table and capability readers (ports of `case.rs`, `expected.rs`, `value.rs`, `capabilities.rs`)
- [x] T004 [US1] Database dump, graph comparison, results file, known failures, declared capabilities, two flag passes
- [x] T005 [US1] `test_conformance.py`: every case runs; the results file lists all cases

## US2 - check

- [x] T006 [US2] `diagnostics.py`, `settings.py`, `read.py` (UTF-8, syntax errors)
- [x] T007 [US2] `profile.py`: row classification and every rejection of `docs/supported-gram.md`; `check`
- [x] T008 [US2] Known failures for position-dependent cases, counted

## US3 - load

- [x] T009 [US3] `values.py`: parameter binding for every value kind and tag
- [x] T010 [US3] `load.py`: identity and merge (ADR-001, ADR-004), one transaction, in-transaction refusal, report
- [x] T011 [US3] `load` and `reject` cases pass

## US4 - export, normalize

- [x] T012 [US4] `export.py` and `normalize`
- [x] T013 [US4] `export` cases and `exported.txt` round trips pass

## US5 - release

- [x] T014 [US5] README (collection version, generated skip list), CI job, `RELEASING.md` section, docs link
- [x] T015 [US5] Clean-environment install; quickstart runs in CI

## Verification

- [x] T016 `git diff main -- conformance/ src/` empty; `cargo test` passes; `pytest` in both passes

## Notes

- **Result:** the collection runs in both passes: 151 cases pass, 1 is a known failure (`load/typed-date`: relate-db's Python driver cannot return a date before year 1), 63 are not applicable (`fix`, and 16-bit cases outside their pass). The Rust sources and `conformance/` are unchanged (SC-004).
- **Scan:** a lexical scan stands in for provenance the frame does not expose (ADR-017 2.7, amended during this work); with it off 76 of 108 checked cases differ (10 in codes).
- **Not verified locally:** Python 3.10 (CI runs it); `twine`/PyPI publication.
- **Open:** `export`/`load` use `Connection._transaction_open()`, a private accessor of relate-db, with a `not autocommit` fallback.
