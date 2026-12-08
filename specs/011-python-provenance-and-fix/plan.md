# Implementation Plan: The Python Package on gram-frame Provenance, and fix

**Spec**: [spec.md](spec.md) | **ADR**: ADR-017 2.5, 2.7; ADR-010; ADR-015 | **Branch**: `python-provenance-and-fix`

## Summary

`read.py` and `profile.py` switch from `lower` plus `scan.py` to `lower_with_provenance`, reading the provenance as the Rust `src/profile.rs` does; `scan.py` is deleted. `fix.py` and `fix_frame.py` port `src/fix.rs` and `src/fix_frame.rs` over the same provenance. The runner gains `fix` cases (a port of `tests/conformance/fix.rs`), and `declared-capabilities.gram` stops removing `fix`.

## Technical Context

Python 3.10 and later; `gram-frame==0.1.9`, `gram-value`, `relate-db`. The binding's provenance is a namespace with `rows`, `props` and `string_spans`; spans are half-open UTF-8 byte offsets (gram-frame README).

## Constitution Check

No Rust change; test-first: the `fix` cases and the position-dependent `reject` cases exist already and fail first. No amendment.

## Design

Two independent pieces, delivered in parallel on separate files: (1) profile and read on provenance, scan removal, tests; (2) fix, fix_frame and the runner's `fix` kind. ADR-017 is amended to record that section 2.7 is resolved.
