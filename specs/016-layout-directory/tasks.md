# Tasks: The Layout Directory (spec 016)

- [x] T001 `src/layout.rs`: SHA-256, partition, file names, root reading and `layout.root`, shape rules; unit tests
- [x] T002 `src/diagnostics.rs`: seven codes; `src/profile.rs`: the directory message for the root file alone
- [x] T003 `src/export.rs`: `export_layout`, storage mode, partition documents, root text
- [x] T004 `src/strict.rs`: layout directories among the inputs; file-name, misplaced and shape rules
- [x] T005 `src/main.rs`: `export --dir`, `--files`; directory inputs of `check`, `load`, `normalize`; usage errors; help
- [x] T006 `tests/layout.rs`: layout, refusals, round trip, check codes, root alone, normalize, load, usage
- [x] T007 `conformance/layout-vectors.txt` (129 keys, 1, 256, 4096 files) and README (codes without a case, vectors)
- [x] T008 Harness: form `layout`; `expected-layout.txt`; test in `tests/merge_scenarios.rs`; README
- [x] T009 Demo `demos/10-layout-directory`
- [x] T010 Docs: `docs/supported-gram.md` (seven rows, Layout directories), `docs/quickstart.md`
- [x] T011 Perf: `tests/perf.rs`; the whole-directory load found at 100,000 elements
- [x] T012 fmt, clippy, full tests, `scripts/check-public-api.sh`, demos; CLAUDE.md note; ADR-002 note
