# Changelog

## [Unreleased]

- `sum`, `merge` and `part` (ADR-024, spec 019): the Rust library's composition operations over text, with the one-header-record rule of ADR-020. New diagnostic codes `file.duplicate-record`, `header.type-conflict`, `header.reserved-key`, `id.counter-without-base`, `id.undefined-reference` and `layout.root`.
- Tested on `@relate/relate` 1.5 and 1.6 (1.6 dropped 16-bit vectors and the preview flag); the conformance runner decides by the collection's capability probes. No change to the package itself.

## [0.1.1] - 2026-12-08

- Published from CI with npm trusted publishing and provenance; no change to the code.

## [0.1.0] - 2026-12-08

First release of `@relate/contrib-gram` (ADR-018, spec 012): `check`, `load`, `export` and `normalize` over a `@relate/relate` connection the program holds, on `@gram-data/frame` 0.1.9 provenance, tested by the conformance collection. No `fix` and no command-line tool yet; Node only (no browser or edge runtime).
