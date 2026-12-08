# Changelog

## [0.2.0] - unreleased

- `fix(text, options)` over gram-frame provenance (ADR-010, ADR-017 section 2.7); all 63 `fix` cases pass.
- Reads `gram-frame` 0.1.9 through `lower_with_provenance`; the lexical scan is removed, and every rejection is placed from provenance.

## [0.1.0] - unreleased

First release (ADR-017, spec 010): `check`, `load`, `export` and `normalize` over a Relate connection the program holds, tested by the conformance collection. No `fix` and no command-line tool yet.
