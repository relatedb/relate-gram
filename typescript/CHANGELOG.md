# Changelog

## [Unreleased]

- Changed: reads gram with `gram-frame` 0.1.11 (`tree-sitter-gram` 0.9.0), and takes comment locations from it. Some text that loaded before is now a syntax error: anything between a tag and its string (``md `x` ``), a space between a fence and its tag (```` ``` md ````), a comment on a fence's opening line, and `/**/`.
- Fixed: `sum`, `merge` and `part` keep comments (ADR-021 section 2.7). They were dropped.
- Fixed: a file with a syntax error is reported even when `maxDiagnostics` is 0 (it was dropped, and the command or call succeeded); `merge`, `sum` and the multiline form no longer read a `{` inside a comment as a node's record; a relationship identifier holding a backtick is found when another file defines it; a layout's `root.gram` must be of kind `composite-property-graph`; `part` refuses a number of files that is not a number.
- `sum`, `merge` and `part` (ADR-024, spec 019): the Rust library's composition operations over text, with the one-header-record rule of ADR-020. New diagnostic codes `file.duplicate-record`, `header.type-conflict`, `header.reserved-key`, `id.counter-without-base`, `id.undefined-reference` and `layout.root`.
- Tested on `@relate/relate` 1.5 and 1.6 (1.6 dropped 16-bit vectors and the preview flag); the conformance runner decides by the collection's capability probes. No change to the package itself.

## [0.1.1] - 2026-12-08

- Published from CI with npm trusted publishing and provenance; no change to the code.

## [0.1.0] - 2026-12-08

First release of `@relate/contrib-gram` (ADR-018, spec 012): `check`, `load`, `export` and `normalize` over a `@relate/relate` connection the program holds, on `@gram-data/frame` 0.1.9 provenance, tested by the conformance collection. No `fix` and no command-line tool yet; Node only (no browser or edge runtime).
