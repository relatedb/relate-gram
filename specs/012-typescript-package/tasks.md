# Tasks: The TypeScript Package

**Input**: [spec.md](spec.md), [plan.md](plan.md), [research.md](research.md); ADR-018, ADR-017, ADR-015.

## Setup

- [ ] T001 `typescript/package.json`, `tsconfig.json`, `.gitignore`, test script, `README.md` skeleton; confirm `@relate/relate` 1.5, `@gram-data/frame` 0.1.9 and `@gram-data/value` install and a probe script runs `lowerWithProvenance` and a query

## US1 - The runner (first, so later stories start as failing cases)

- [ ] T002 [US1] `test/conformance/gramread.ts`: header record and top-level patterns from `lowerWithProvenance`
- [ ] T003 [US1] Case, expected-graph, value-table and capability readers (ports of the Python runner modules)
- [ ] T004 [US1] Database dump, graph comparison, results file, known failures, declared capabilities, two flag passes (second as a child process)
- [ ] T005 [US1] `test/conformance.test.ts`: every case runs; the results file lists all cases

## US2 - check

- [ ] T006 [US2] `diagnostics.ts`, `settings.ts`, `read.ts` (UTF-8, syntax errors, `LineIndex`)
- [ ] T007 [US2] `profile.ts`: row classification and every rejection of `docs/supported-gram.md` from provenance; `check.ts`
- [ ] T008 [US2] All `reject` cases agree on code and position

## US3 - load

- [ ] T009 [US3] `typed.ts`, `values.ts`: parameter binding for every value kind and tag; probe notes
- [ ] T010 [US3] `load.ts`: identity and merge (ADR-001, ADR-004), one transaction, `load.in-transaction` from `begin()`, report
- [ ] T011 [US3] `load` and `reject` cases pass

## US4 - export, normalize

- [ ] T012 [US4] `export.ts` and `normalize`
- [ ] T013 [US4] `export` cases and `exported.txt` round trips pass

## US5 - release

- [ ] T014 [US5] README (collection version, generated skip list), CI job (Node 22.18 and LTS), `RELEASING.md` section, docs link
- [ ] T015 [US5] `npm pack` into a clean directory; quickstart runs in CI

## Verification

- [ ] T016 `git diff main -- conformance/ src/ python/` empty; `cargo test`, `pytest python/tests` and `npm test` (both passes) pass

## Notes

- Held for later: `fix` and a command line tool (ADR-018 2.2); the browser (RFC-005 7.2).
