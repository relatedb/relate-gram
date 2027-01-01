# Changelog

## [Unreleased]

- **Breaking** (ADR-025): a string value is quoted or tagged. New errors `value.string-unquoted`, `value.string-backticked` and `value.tag-unknown`; only the text tags (`md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`, `cypher`, `gram`) load as strings with `value.tag-dropped`, which `check` no longer reports. The `tags` setting, `TagPolicy` and `value.tag` are removed.
- **Breaking**: `normalize` is removed. Use the Rust command `relate-gram normalize` to respell strings, or `load` into an in-memory database and `export` for the exported form.
- Changed: `export`, `sum`, `merge` and `part` write plain strings double-quoted and tagged strings inline, the layout root's `kind` and `partition` included; values that differ only in a text tag are equal, and the tag is kept. `fix` quotes refused strings and no longer deletes tags.
- Changed: reads gram with `gram-frame` 0.1.11 (`tree-sitter-gram` 0.9.0), and takes comment locations from it. Some text that loaded before is now a syntax error: anything between a tag and its string (``md `x` ``), a space between a fence and its tag (```` ``` md ````), a comment on a fence's opening line, and `/**/`.
- Fixed: `sum`, `merge` and `part` keep comments (ADR-021 section 2.7). They were dropped.
- Fixed: a file with a syntax error is reported even when `max_diagnostics` is 0 (it was dropped, and the command or call succeeded); a relationship identifier holding a backtick is found when another file defines it; a layout's `root.gram` must be of kind `composite-property-graph`.
- `sum`, `merge` and `part` (ADR-024, spec 019): the Rust library's composition operations over text, with the one-header-record rule of ADR-020. New diagnostic codes `file.duplicate-record`, `header.type-conflict`, `header.reserved-key`, `id.counter-without-base`, `id.undefined-reference` and `layout.root`.
- Runs on `relate-db` 1.5 and 1.6 (1.6 dropped 16-bit vectors and the preview flag, stores mixed lists differently, and returns dates before year 1). The conformance runner decides by the collection's capability probes; the one known failure (`load/typed-date`) is gone, because that case is split by capability. No change to the package itself.

## [0.2.0] - 2026-12-08

- `fix(text, options)` over gram-frame provenance (ADR-010, ADR-017 section 2.7); all 63 `fix` cases pass.
- Reads `gram-frame` 0.1.9 through `lower_with_provenance`; the lexical scan is removed, and every rejection is placed from provenance.

## [0.1.0] - 2026-12-08 (not published separately)

First release (ADR-017, spec 010): `check`, `load`, `export` and `normalize` over a Relate connection the program holds, tested by the conformance collection. No `fix` and no command-line tool yet.
