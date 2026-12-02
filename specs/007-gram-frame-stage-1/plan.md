# Implementation Plan: Reading Gram Through gram-frame (Stage 1)

**Branch**: `spec-007-gram-frame-stage-1` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/007-gram-frame-stage-1/spec.md`

## Summary

Implement stage 1 of ADR-016. A new `src/read.rs` handles input that is not gram and calls `gram_frame::lower`; a new `src/profile.rs` is the Relate profile that classifies the frame's rows, reports relate-gram's codes at the positions the collection fixes (the mapping of ADR-016 section 2.2) and builds the load plan the loader already executes. `syntax.rs`, `values.rs` and `plan.rs` are removed. The fixer keeps its tree-sitter reading in a fixer-private `src/fix_tree.rs`, and gets its error list from `check`.

## Technical Context

**Language/Version**: Rust, edition 2021, `rust-version` 1.90

**Primary Dependencies**: new `gram-frame = "=0.1.3"` (ADR-016 section 2.4); `tree-sitter`, `tree-sitter-gram` (=0.7.0, equal to gram-frame's pin) stay for the fixer; `gram-value` 0.2 unchanged

**Storage**: none

**Testing**: the conformance collection in both flag passes is the check (ADR-016 section 2.2); the contract, position, round-trip, corpus, fix and command tests; new `tests/frame_mapping.rs` and `tests/grammar_kinds.rs`; `tests/perf.rs` and `cargo bench --bench load_export`

**Target Platform**: native, unchanged

**Project Type**: library plus the `relate-gram` command; no observable behavior change except the finding recorded in `research.md`

**Performance Goals**: SC-006 of spec 001 (10,000 elements load and export in under 10 seconds), compared with the numbers before the change

**Constraints**: public Relate interface only; no `unsafe`; codes, messages and positions unchanged

**Scale/Scope**: about 1,240 lines replaced by about 900 (`read.rs`, `profile.rs`); 206 collection cases

## Constitution Check

| Principle or constraint | Status | Basis |
|---|---|---|
| I. Design before code | Pass | ADR-016 is accepted and cited; spec and plan name its sections |
| II. Strict subset, loud failures | Pass | An element gram-frame cannot lower is reported, never dropped (`research.md` finding 2) |
| III. Identity is preserved | Pass | Identity cases of the collection pass unedited |
| IV. Round-trip fidelity | Pass | Round-trip tests and `load` cases with `exported.txt` pass unedited |
| V. Public interfaces only | Pass | `scripts/check-public-api.sh` passes; gram-frame is a published crate |
| VI. Test-first | Pass with a note | The collection and contract tests were run first and failed (four cases, three contract tests) before the profile was corrected; the mapping and grammar-guard tests were written after the profile and are mutation-checked (`tasks.md`) |
| Rust constraints | Pass | Constitution 2.4.0 names `gram-frame` and the fixer's `tree-sitter` use |
| Workflow | Pass | Feature branch; ADR accepted |

## Project Structure

```text
specs/007-gram-frame-stage-1/
├── plan.md
├── research.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code

```text
src/read.rs        # bytes to a lowered file: UTF-8, syntax errors and the cap
src/profile.rs     # the Relate profile and the load plan types
src/fix_tree.rs    # the fixer's tree-sitter reading (was syntax.rs)
tests/frame_mapping.rs, tests/grammar_kinds.rs
```

**Structure Decision**: single crate; the load plan types move from `plan.rs` and `values.rs` into `profile.rs` unchanged, so `load.rs` changes only its imports.

## Complexity Tracking

No violations.
