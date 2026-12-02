# Implementation Plan: The Fixer over gram-frame Provenance (Stage 2)

**Branch**: `stage-2-fixer-over-provenance` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

## Summary

Implement stage 2 of ADR-016 (section 2.3 as amended after SPIKE-008). `src/fix_frame.rs` lowers the file with gram-frame `=0.1.4` and answers the fixer's questions from provenance: the arrow and brackets around a diagnostic, the tag of a tagged string, the elements of an array, and (`Provenance::string_spans()`) every multi-line string. `src/fix.rs` proposes the same edits from those answers. `src/fix_tree.rs` is deleted and `tree-sitter` and `tree-sitter-gram` become dev-dependencies.

## Technical Context

**Language/Version**: Rust 2021, `rust-version` 1.90. **Dependencies**: `gram-frame =0.1.4` (already pinned); `tree-sitter`, `tree-sitter-gram =0.7.0` move to dev-dependencies. **Testing**: the 55 fix cases and the whole collection (both flag passes) unedited, four new fix cases for strings in dropped elements (spec 008 US2), `tests/fix.rs`, `tests/cli.rs`. **Performance**: fixing 10,000 elements within 1.5 times the tree-walk time.

## Constitution Check

| Principle or constraint | Status | Basis |
|---|---|---|
| I. Design before code | Pass | ADR-016 2.3 amended; SPIKE-008 and gram-frame issue 5 precede the spec |
| II. Strict subset, loud failures | Pass | The fixer changes no acceptance rule |
| III. Identity, IV. Round trip | Pass | Unchanged; the fixed file is re-checked as before |
| V. Public interfaces only | Pass | `scripts/check-public-api.sh` passes |
| VI. Test-first | Pass | The four new cases were added and passed on the tree-walk fixer before the move, then guarded the provenance version |
| Rust constraints | Pass after amendment | Constitution 2.5.0 (ADR-016 section 2.6) |

## Project Structure

```text
src/fix_frame.rs   # provenance reader for the fixer (replaces src/fix_tree.rs)
src/fix.rs         # same edits, asked of fix_frame
conformance/fix/annotate-string-in-*-element/   # four new cases
```
