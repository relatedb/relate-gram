# Implementation Plan: The Layout Directory, `export --dir` and the Storage Rules

**Branch**: `rfc-009-increment-3` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

Implements ADR-022 (layout), the storage rules of ADR-023 section 2.7 and the directory reading of ADR-020 section 7. The plan names the ADRs and does not restate them.

## Summary

A new module, `src/layout.rs`, holds the pure rules: SHA-256, the partition of a key, the file names, the root file's reading and its `layout.root` checks, and the identifier-shape rules. `export.rs` gains `export_layout` (storage mode, one canonical `Document` per partition, written by the writer of spec 015). `strict.rs` takes the layout directories among the inputs and applies the layout and shape rules to the files below them. `main.rs` reads directories for `check`, `load` and `normalize`, and writes them for `export --dir`.

## Technical Context

- **Language**: Rust 2021, no new dependency; SHA-256 is written in `layout.rs` (about 60 lines), checked against the FIPS vectors and a Python `hashlib` vector file.
- **Testing**: `tests/layout.rs` (library and CLI), unit tests in `layout.rs`, the scenario harness form `layout`, the demo `10-layout-directory`, a perf test.
- **Performance goal**: `check DIR` within 25% of the single-file `check` at 100,000 elements (SC-003).
- **Constraints**: Relate's public items only (`scripts/check-public-api.sh`); no change to the output of any existing command.

## Constitution Check

| Principle | Result |
|---|---|
| II (no behavior change without opt-in) | Pass: a directory input and `export --dir` are new; single-file commands are unchanged. |
| III (identity), as amended by ADR-004 | Pass: the identifier written in the file is the identity; storage mode never generates one. |
| V (Relate's public API only) | Pass: nothing new is read from Relate. |

## Design decisions

1. **The root file is an input of the strict check.** `SetOptions.layouts` names the directories; the root file is read by `check_root` and not as part of the graph, and the other inputs below the directory get `--require-ids`, `layout.file-name`, `layout.misplaced` and the shape codes. Several directories, or a directory with other inputs under `--join`, work the same way.
2. **Storage mode inside `export`.** One function builds the identifiers; the layout path adds the shape check instead of generating identifiers, and `generate` is a usage error.
3. **Writing is the command's job.** The library returns names and texts; `main.rs` refuses a non-layout directory, writes each file through a temporary file, writes `.gitignore` once, and removes partition files of the earlier count.
4. **A directory is loaded as one text** after the check, for the cost reason in the spec.
5. **No fixes** for the new codes (spec, Deviations): the remedy is a new export.
6. **Conformance.** The collection has no directory case form; the partition vectors are a plain file and the layout codes are listed as codes without a case.

## Project Structure

`src/layout.rs` (new), `src/export.rs`, `src/strict.rs`, `src/profile.rs` (the root file's kind message), `src/diagnostics.rs` (seven codes), `src/main.rs`; `tests/layout.rs`; `conformance/layout-vectors.txt`; `scripts/merge-scenarios` (form `layout`); `demos/10-layout-directory`; `docs/`.
