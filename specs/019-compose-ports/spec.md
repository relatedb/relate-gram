# Feature Specification: `sum`, `merge` and `part` in the Python and TypeScript packages

**Feature Branch**: `019-compose-ports`
**Created**: 2026-12-30
**Status**: Draft

This specification ports spec 018 to the `relate-gram` Python package and the `@relate/contrib-gram`
package. ADR-024 and ADR-020 section 8 decide the behaviour; the Rust crate (`src/compose.rs`) is the
reference and the `sum`, `merge` and `part` conformance cases are the test.

## Requirements

- **FR-001**: Each package offers `sum`, `merge` and `part` with the results, diagnostics (codes,
  positions and order) and bytes of the Rust library. No database is used.
- **FR-002**: Like the Rust library API, the operations work on text and read and write no files.
  An input is the text of one file, or a directory given as named files and, for a layout directory,
  its root file. `part` returns the root file and the partition files as text.
- **FR-003**: Each input passes the join rules of ADR-020 first, including one header record per graph.
- **FR-004**: Settings that take identity from a property, and a number of files that is not a power of
  two from 1 to 65,536, are refused as usage errors.
- **FR-005**: Both packages declare the `sum`, `merge` and `part` capabilities and pass their cases.

## API

Python:

    sum(inputs, settings=None) -> ComposeResult
    merge(inputs, settings=None) -> ComposeResult
    part(input, files=4096, settings=None) -> ComposeResult
    # input: str | bytes | Source(files=[InputFile(name, data)], root=InputFile | None)
    # ComposeResult: diagnostics=[SetDiagnostic(input, diagnostic)], text, layout=Layout(root, files=[(name, text)]),
    #                renamed, replaced_values, replaced_types, has_errors()

TypeScript: the same on the object `init()` returns, with `Source`, `InputFile`, `ComposeResult`,
`renamed`, `replacedValues`, `replacedTypes` and `hasErrors` (as `CheckReport` has it).

A plain `str` or `bytes` input is named `input-N.gram`, N counting the inputs from 1. `input` in a
diagnostic numbers the files of all inputs in order, each input's root file before its others.

## Success Criteria

- **SC-001**: Every `sum`, `merge` and `part` case passes in all three languages.
- **SC-002**: On the demo graphs the three implementations produce the same bytes.
- **SC-003**: Each operation on 100,000 elements takes no more than 2.5 times the package's own `check`
  of the same text.

## Out of Scope

Reading or writing directories (removing stale partition files included), a command line, repair
commands in messages, the multiline format as a public `normalize` option, `identify`, and
`export` to a layout.
