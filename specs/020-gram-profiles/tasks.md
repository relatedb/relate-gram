# Tasks: Gram profiles (ADR-025)

## Cases first

- [X] T001 Conformance cases for string spellings, tags, escapes (US1)
- [X] T002 Conformance cases for `normalize` default form and `--strip-comments` (US2)
- [X] T003 Conformance cases for `fix` corrections (US3) and writer output (US4)

## Rust

- [X] T004 Strict strings and known tags in `profile`; remove the `tags` setting
- [X] T005 One value writer: double-quoted strings, inline tags, escapes
- [X] T006 Text-tag equality in `merge` and `sum`
- [X] T007 `normalize` default form, header joining, `--strip-comments`, removed options
- [X] T008 `fix` corrections; removed `--format` and tag deletion; usage errors
- [X] T009 Help text, `check --format` message

## Ports

- [X] T010 Python
- [X] T011 TypeScript

## Repository

- [X] T012 Convert data files, fixtures, demos; demos/15 tool half
- [X] T013 Docs, changelogs, READMEs, CLAUDE.md, Constitution II, amendment notes
- [X] T014 Full checks and three-way comparison
