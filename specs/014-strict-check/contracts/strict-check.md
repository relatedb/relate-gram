# Contract: `check --join`

Command: `relate-gram check --join [--require-ids] [--tags ..] [--max-errors N] [--extension NAME] [-q] INPUT...`

- Inputs: file, `-` (once), directory (every `*.gram` below it, byte order of relative paths, no dot-entries, no symlinks).
- Usage errors (status 2): no gram file in a directory; `--require-ids` on a command other than `check`; `--node-id-property` or `--relationship-id-property` with `--join`; `-` twice.
- Standard output (no errors or with): `checked N file(s): E error(s), W warning(s)`.
- Standard error: each diagnostic in the existing `render` form, with its own input's name, ordered by input then position.
- Status: 0 no errors, 1 errors, 2 usage or read problem.

Library: `relate_gram::check_set(inputs: &[Input], settings: &LoadSettings, options: &SetOptions) -> Result<SetReport, String>`; the `Err` is a refusal of settings the strict check does not accept (identity-property options).
