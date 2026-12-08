# Implementation Plan: The TypeScript Package

**Spec**: [spec.md](spec.md) | **ADR**: ADR-018, ADR-017, ADR-015, ADR-016 | **Branch**: `typescript-package`

## Summary

`typescript/` holds the `relate-gram` package (`src/`) and its tests (`test/`). The package ports the Relate profile, loader and exporter to TypeScript over the frame and provenance returned by `lowerWithProvenance`, using the Python package (`python/src/relate_gram/`) as the nearer reference and the Rust crate as the specification. A conformance runner under `typescript/test/conformance/` ports `python/tests/conformance/` and reads `conformance/`. The library, the Python package, the Rust suite and every file under `conformance/` are untouched (FR-007).

## Technical Context

Node 22.18 and later, ES modules, TypeScript with type declarations emitted. Dependencies: `@gram-data/frame` (exact, 0.1.9+), `@gram-data/value`; peer `@relate/relate` 1.5. Tests: Node's built-in test runner (`node --test`) over the compiled or type-stripped sources (Node 22.18 strips types by default). No compiled code of the package's own.

## Constitution Check

Read-only reuse of Rust and Python behavior as specification; no Rust change. Test-first: the runner (US1) comes before package behavior and each later story begins as failing collection cases. Constitution Rust Constraints name the Rust crate; this package's dependencies are stated in ADR-018 section 2.1 and in the README. No amendment is needed.

## Layout

```
typescript/
  package.json  tsconfig.json  README.md  CHANGELOG.md
  src/
    index.ts         init(), public types
    diagnostics.ts   Diagnostic, codes, LineIndex
    settings.ts      LoadSettings, ExportSettings
    read.ts          bytes -> frame + provenance
    profile.ts       classify rows, strictness rule, LoadPlan
    typed.ts         the nine tags, embedding
    values.ts        gram value -> client parameter
    check.ts  load.ts  export.ts
  test/
    conformance/     runner: gramread, case, expected, value, capabilities, db, graph, reject, load, export, suite, results
    *.test.ts        unit tests per module
```

## Design

See research.md. Order of work: runner (US1), `check` (US2), `load` (US3), `export` and `normalize` (US4), packaging (US5).
