# Implementation Plan: The Canonical Form, Its Writer, the Drift Check and the Stream

**Branch**: `rfc-009-increment-2-canonical` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

Implements ADR-021 (accepted). The plan names ADR-021 sections and does not restate them.

## Summary

One new module, `src/canonical.rs`, holds the only definition of the canonical text. It takes a small model of parsed elements (identifier, labels or type, ends, properties as already-written value text, definition or reference) and writes an element, a file, or the stream. Two producers build the model: the exporter, from the database it already reads, and a reader of a file's own gram-frame lowering with no database. The command gains `--canonical` on `export` and `normalize`, `--lines` on both, `--canonical` on `check` and on `fix`.

## Technical Context

- **Language**: Rust 2021, the existing crate; no new dependency. `gram-frame` (pinned `=0.1.9`) and `gram-value` are already used.
- **Input to the file-side writer**: `gram_frame::lower`, rows and provenance. A row's spelling says node, arrow (a relationship, a hop of a chain), path, or bare reference; `members` run source to target.
- **Testing**: Rust unit and CLI tests, the conformance collection (a new capability `canonical-form` so the Python and TypeScript runners skip those cases by name), the scenario harness (`scripts/merge-scenarios`), `demos/run.sh`.
- **Performance goal**: `check --canonical` and `normalize --canonical` within 25% of `check --join` on 100,000 elements (SC-006).
- **Constraints**: only Relate's public items; `scripts/check-public-api.sh` stays green. No change to default output of any existing command.

## Constitution Check

| Principle | Result |
|---|---|
| II (no behavior change without opt-in) | Pass: every new behavior is behind `--canonical` or `--lines`; the default of `export` is unchanged until increment 3. |
| V (Relate's public API only) | Pass: the file-side writer needs no database; the exporter reads what it reads today. |
| Others | No conflict found. |

## Design decisions

1. **Model, not text.** The writer takes `Element` values (see [data-model.md](data-model.md)). `export` renders property values with its existing `value_text` and passes the text, so a value is written by one function whichever the source. The file side renders values with `gram_value`'s `to_text`, the same function the exporter ends in (ADR-013).
2. **Order.** Elements, nodes and relationships together, by the bytes of the identifier; a definition before a standalone reference of the same identifier; anonymous elements after, by canonical text (ADR-021 section 2.2). The exporter's current "nodes then relationships" order is not used by the canonical form.
3. **Definition versus reference** (ADR-021 section 2.4). The file side reads `defined` the way the loader does (`node_defined`). A standalone `(a)` that is a reference is found from the row's `mentions` spans: a mention that is not an end of a hop. A node that appears only as a relationship end is written only inside its relationships.
4. **Anonymous paths** (ADR-021 section 2.2). Hops that share an anonymous node are one unit, written left to right with the anonymous node inline; every other hop is its own unit with its ends as identifiers or, for an anonymous end, inline.
5. **Annotations extension.** `--canonical` and `--lines` with `--extension annotations` are a usage error: ADR-021 does not give annotations a place in the form. Recorded in `docs/supported-gram.md`; a later ADR can decide.
6. **Drift check.** `canonical_drift(source)` returns the first differing line and the line expected as one diagnostic, `canonical.drift`, error severity. A file with a parse error returns that error only.
7. **Fix.** `fix --canonical` replaces the text with the canonical text after the other fixes (ADR-010 section 4: a fix that needs a choice is applied only when its option is given; this fix loses comments, so it is opt-in). `check` hints at it when it reports drift.
8. **Conformance.** A setting `form` (`canonical`, `lines`) for `export` cases, `canonical: true` for `fix` cases, and a new `normalize` use through `fix`-style `input.txt` / `fixed.txt`; cases `require` the capability `canonical-form`.
9. **Harness.** `scripts/merge-scenarios/run.sh` gets a `--form canonical` selector that writes the base graph through `normalize --canonical` and applies the same edits.

## Project Structure

```
src/canonical.rs          model, writer, file-side producer, drift
src/export.rs             exporter builds the model when the form asks
src/settings.rs           ExportSettings.form
src/diagnostics.rs        code canonical.drift
src/fix.rs                FixOptions.canonical
src/main.rs               --canonical, --lines
tests/canonical.rs        unit and CLI-level tests
conformance/{export,fix}/ new cases; conformance/README.md; capability canonical-form
scripts/merge-scenarios/  canonical column
demos/09-canonical-form/  demo with expected.txt
docs/supported-gram.md, docs/quickstart.md
```
