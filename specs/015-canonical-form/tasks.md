# Tasks: The Canonical Form (spec 015)

- [x] T001 `src/canonical.rs`: model and writer (element, file, stream), unit tests
- [x] T002 `src/canonical.rs`: file-side producer from gram-frame (record, nodes, hops, anonymous chains, definition vs reference)
- [x] T003 `src/canonical.rs`: drift (first differing line); code `canonical.drift` in `src/diagnostics.rs`
- [x] T004 `src/settings.rs` + `src/export.rs`: `ExportSettings.form`; exporter builds the model
- [x] T005 `src/fix.rs`: `FixOptions.canonical`
- [x] T006 `src/main.rs`: `--canonical`, `--lines` on export, normalize, check, fix; usage errors; help text
- [x] T007 `tests/canonical.rs`: idempotence, graph equality, one-line diff, definition/reference, paths, drift, CLI
- [x] T008 Conformance: capability `canonical-form`, settings `form`, `fix` `canonical`; cases; README
- [x] T009 Harness: canonical form column in `scripts/merge-scenarios`
- [x] T010 Demo `demos/09-canonical-form`, `demos/README.md`, `demos/run.sh`
- [x] T011 Docs: `docs/supported-gram.md` (canonical.drift, usage), `docs/quickstart.md`
- [x] T012 `cargo fmt`, clippy, full tests, `scripts/check-public-api.sh`, perf check; CLAUDE.md note; tick tasks

Notes: the annotations extension is a usage error with `--canonical` and `--lines` (ADR-021 section 2.1 says annotations follow the same rules; their form is left to a later spec). SC-002 measured 8 of 16, not 10 to 11 (see spec).
