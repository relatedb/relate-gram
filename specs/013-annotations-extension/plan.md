# Implementation Plan: The annotations Extension in the Rust Crate

**Branch**: `annotations-spec` | **Spec**: [spec.md](spec.md) | **Decision**: ADR-019 (accepted)

## Summary

Add a validated extension set to the load and export settings, read annotation rows of the gram-frame frame in the Relate profile into the load plan as relationships, check and write them in the loader, classify, check and write them in the exporter, expose `--extension` on the command, and extend the conformance collection with an `extensions` setting and an `annotations` capability.

## Technical Context

Language Rust 2021, crate `relate-gram` 0.4.0; gram-frame `=0.1.9` (rows, `classify`, provenance, no text scan); Relate public API only. Tests: `cargo test` (unit, `tests/cli.rs`, conformance runner), the Python and TypeScript suites for the collection change. Target: no observable change with an empty extension set; 10,000 annotations under 10 s in release mode.

## Constitution Check

- II (strictness): amended in 2.7.0 for named extensions; the default set is empty and nothing is newly accepted by default. PASS.
- III/IV (identity, round trip): annotations keep `@id`; every `load` annotation case reloads its export to the same graph. PASS.
- V (public API only): `scripts/check-public-api.sh` passes. PASS.
- Parser rule (ADR-016): rows and provenance of gram-frame only. PASS.

## Design

- `settings.rs`: `Extensions` (copy type, `from_names`, `annotations()`), a field on `LoadSettings` and `ExportSettings`. Unknown name: `extension.unknown` listing `Extensions::KNOWN`.
- `profile.rs`: with the extension on, rows of class `annotation` are no longer constructs; `annotations()` runs after nodes and relationships are planned and appends one `PlannedRel` per annotation (type `@Label` or `@`, `annotation: Some(Annotates)`), with `annotation.labels`, `.nested`, `.target` and `.anonymous-target` at the annotation's span. The relationship it annotates is found through a handle-to-plan index.
- `load.rs`: `@of` is added to the relationship's properties; the missing-target check runs in `resolve` against the file's identities and the database scan. `lib.rs` counts annotations on nodes and on relationships.
- `export.rs`: `classify` gives each relationship a role (ordinary, node annotation, relationship annotation) with `annotation.invalid` and `annotation.missing-target`; records strip `@of`; annotations are written last as `[id:Label {record} | target]`. With the extension off, `@of` fails with a message naming the extension.
- `main.rs`: repeatable `--extension`, refused on `fix`.
- Conformance: `extensions` setting (comma-separated string), `annotationsOnNodes` and `annotationsOnRelationships` counts, capability `annotations` (declared; Python and TypeScript remove it), collection version 0.2.0.

## Notes

- `annotation.missing-target` is reached on load only through a target outside the file and the database, which a file cannot express (a referenced relationship with no definition is `id.rel-never-defined`); its cases are export cases.
- `extension.unknown` is raised where names are given, never by a file (listed in the README of the collection).
