# Implementation Plan: The Conformance Runner over gram-frame (Stage 3)

**Spec**: [spec.md](spec.md) | **ADR**: ADR-016 section 2.5, ADR-015 | **Branch**: `stage-3-conformance-runner`

## Summary

`tests/conformance/gramread.rs` lowers a case file, an `expected.gram` or a vocabulary with gram-frame and rebuilds the header record and the top-level patterns the runner's rules are written against. `case.rs`, `checks.rs`, `capabilities.rs`, `results.rs`, `expected.rs` and `value.rs` read `gram_value` values from it. `relateby-gram` and `relateby-pattern` leave `Cargo.toml`. The independent checks (`gram lint --strict`, the corpus run) are unchanged.

## Technical Context

Rust 2021, `rust-version` 1.90. Dependencies: `gram-frame =0.1.5` and `gram-value`, both already present. Testing: the 214 cases in both passes, the unit tests, `tests/conformance_checks.rs` with `CONFORMANCE_REQUIRE_LINT=1`. No library code changes.

## Constitution Check

Rust Constraints: the clause for a second gram reader in tests goes, since `gram-frame` reads the collection (constitution 2.6.0). Principle VI (test-first): the differential test was written before the old reader was removed and the unit tests were moved to the new reader before the dependencies were dropped.

## Design

See research.md items 1 to 7 for the reconstruction of patterns and the one weakened rule.
