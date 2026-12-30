# Implementation Plan: compose ports

Each package gets the same four modules, ported from the Rust source of the same name:

| module | Rust source | holds |
|---|---|---|
| canonical | `src/canonical.rs` | the model and the multiline writer, built from the gram-frame lowering with provenance |
| layout | `src/layout.rs` | SHA-256 partition (standard library), file names, root checks |
| join | `src/strict.rs` | the join rules over load plans (no `check --join`, no layout directories) |
| compose | `src/compose.rs` | `sum`, `merge`, `part` |

Value text comes from the gram-value library, names and identifiers from each package's export module.
The conformance runners gain the `sum`, `merge` and `part` kinds, ported from `tests/conformance/compose.rs`.

Constitution check: no database and no Relate item is used (V); behaviour is the ADR's (I).
