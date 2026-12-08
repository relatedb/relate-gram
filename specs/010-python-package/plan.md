# Implementation Plan: The Python Package

**Spec**: [spec.md](spec.md) | **ADR**: ADR-017, ADR-015, ADR-016 | **Branch**: `python-package`

## Summary

`python/` holds the `relate-gram` package (`src/relate_gram/`) and its tests (`tests/`). The package ports the Relate profile (`src/profile.rs`, `src/typed/`), the loader (`src/load.rs`) and the exporter (`src/export.rs`) to Python over the frame returned by `gram_frame.lower`. A conformance runner under `python/tests/conformance/` ports `tests/conformance/` and reads the collection in `conformance/`. The library, the Rust suite and every file under `conformance/` are untouched (FR-008).

## Technical Context

Python 3.10 and later. Dependencies: `gram-frame` 0.1.8, `gram-value` (Python), `relate-db` 1.5. Tests: `pytest`. No compiled code of the package's own. The DB-API connection of `relate-db` runs Cypher with parameters; `connection.autocommit`, `commit` and `rollback` bound the transaction.

## Constitution Check

Read-only reuse of Rust behavior as specification (Principle on the library's public surface: no Rust change). Principle VI (test-first): the runner (US1) comes before the package behavior; each later story begins as failing collection cases. Constitution Rust Constraints name the Rust crate; the Python package's dependencies are stated in ADR-017 section 2.1 and in the README. No amendment is needed.

## Layout

```
python/
  pyproject.toml
  README.md
  src/relate_gram/
    __init__.py       public API: check, load, export, normalize, settings, report types
    diagnostics.py    Diagnostic, codes, line/column from offsets
    settings.py       LoadSettings, ExportSettings
    read.py           bytes -> frame (UTF-8 check, syntax errors only), then profile
    profile.py        classify rows, strictness rule, LoadPlan
    values.py         gram_value -> Cypher parameter (tags, vectors)
    load.py           plan -> Cypher in one transaction
    export.py         database -> gram text
  tests/
    conformance/      runner: gramread, case, expected, value, capabilities, db, graph, reject, load, export, results
    test_*.py         unit tests per module
```

## Design

See research.md. Order of work: runner first (US1), then `check` (US2), `load` (US3), `export` and `normalize` (US4), then packaging (US5).
