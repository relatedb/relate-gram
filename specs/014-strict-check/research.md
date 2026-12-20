# Research: Strict Check

No unknowns remain in the Technical Context. Findings from reading the code:

- **Plans carry what the join needs.** `profile::LoadPlan` has `nodes` (`key`, `defined`, `span`, `labels`, `props`) and `rels` (`key`, `rel_type`, `start`, `end`, `defined`, `span`, `annotation`). A node plan entry exists per identifier per file (appearances merge inside a file), anonymous nodes get one entry per appearance.
- **Two per-file diagnostics must be suppressed under `--strict`.** `id.reference-only` is added by `check` after planning (`reference_only_warning`); `id.rel-never-defined` is pushed by `profile::build` for every relationship with a key and no type. Both are decided after joining.
- **`Diagnostic::related` is single-source.** `render` draws related spans against the same source text, so cross-file positions go in the message.
- **Conformance kinds are fixed** (`reject`, `load`, `export`, `fix`); a multi-input kind amends ADR-015 and the two other runners. Decision: Rust fixtures now (plan decision 6).
- **Scenarios.** SPIKE-010's `harness/scenarios.py` defines A1 to A12 (independent edits), B1 to B6 (true conflicts), C1 to C6 (identity and anonymity). The harness ports the scenarios whose outcome a plain merge decides: A1 to A12 and the independent C cases for the 16 pairs, and B3, B4, C3 for damage. The exact list is fixed in task T-H1 from that file.
- **Decision on the baseline's number.** RFC-009 reports 3 of 16 for "gram as exported"; the harness reports what it measures and the expected output file records it. If it differs, the file records the measured figure and the difference is explained in the scenario README (no fudging of cases).
