# Tasks

- [x] T001 Python: canonical, layout, join, compose modules and public names
- [x] T002 Python: runner kinds, capabilities declared, unit tests
- [x] T003 TypeScript: canonical, layout, join, compose modules and public names
- [x] T004 TypeScript: runner kinds, capabilities declared, unit tests
- [x] T005 Compare the three implementations on the demos and on generated graphs
- [x] T006 Docs, CHANGELOG, CLAUDE.md
- [x] T007 SC-003, timed 2026-12-30 on an Apple silicon Mac: 99,000 elements, one input, median of three runs, each operation over the same package's `check`. All are within 2.5.

  | Package | `check` | `sum` | `merge` | `part` |
  |---|---|---|---|---|
  | Python 3.13 | 3.00 s | 1.41 | 1.38 | 1.41 |
  | TypeScript, Node 24.14, after a warm-up `check` | 1.94 s | 1.12 | 1.12 | 1.15 |

  A process's first large call in TypeScript is much slower than these, for `check` as for the rest, while the parser's WebAssembly memory grows (SPIKE-022).
