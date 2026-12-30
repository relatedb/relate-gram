# Implementation Plan: `sum`, `merge` and `part`

**Branch**: `018-sum-merge-part` | **Date**: 2026-12-30 | **Spec**: [spec.md](spec.md)

## Summary

Three commands over the text of gram files, with no database (ADR-024), and the one-header-record rule (ADR-020 section 8) for every command that reads several files as one graph.

## Technical Context

- **Language**: Rust (the crate). Python and TypeScript only declare new capabilities unsupported.
- **Dependencies**: none new. `gram-frame` parses, `gram-value` holds header values.
- **Reused**: `canonical::Document` and its writer (the model of `normalize` and `identify`), `strict::check_set_with` (the join rules), `layout` (partitions, file names), the directory writing of `export --dir`.
- **Testing**: unit tests in the new module, `tests/compose.rs` (commands), `tests/strict.rs`/`tests/cli_strict.rs` (header rule), conformance cases, demos 12 and 14, `tests/perf.rs`.
- **Performance**: each command within 2.5 times the time and 2 times the peak memory of `normalize --format multiline` on 100,000 elements.
- **Constraints**: all of the result or nothing; byte-identical results for the same inputs.

## Constitution Check

No new dependency (V: only public Relate items; these commands use no database). Behaviour is decided by accepted ADRs; tests come with the code; rejection codes are documented with a fix decision. No violations.

## Design

- `src/compose.rs` (new): pure functions from parsed inputs to a result or located errors. An **input** is its files (name and bytes) and, for a layout directory, the header keys of its root file. Each input is gated with the join rules; `merge` sets aside the two unresolved-reference codes and decides them on the combined graph.
- `src/strict.rs`: `file.duplicate-record` among the inputs read as one graph.
- `src/main.rs`: the three subcommands; the repair commands printed after `file.duplicate-record`; a record in a later file of a directory is moved to the front of the joined text that `load` and `normalize` read; the directory writing of `export --dir` is shared with `part`.
- `src/identify.rs`: a record in a partition file is reported as `file.duplicate-record`.

## Project Structure

Artifacts: [research.md](research.md), [data-model.md](data-model.md), [contracts/cli.md](contracts/cli.md), [quickstart.md](quickstart.md), `tasks.md`.
