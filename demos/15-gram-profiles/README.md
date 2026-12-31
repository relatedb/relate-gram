# 15-gram-profiles

Problem demo for gram profiles ([ADR-025](../../design/adr/ADR-025-gram-profiles.md)): which spellings of a string a data file may use, and what a tag on a string means.

This is the "without the tool" half. It runs plain shell tools against fixture files and records, in `expected.txt`, what works and what fails:

- `grep` cannot find a value that is spelled in several ways, and the fenced spelling is not even the same string (it ends in a newline).
- `sed` and `tr` can change the spellings, but they cannot tell a boolean from a bare word, or a delimiter from a character inside a string or a name.
- A tag that is a misspelled type name is reported in the same way as a language name, and the check succeeds.

Sections 5 and 7 show how `relate-gram` itself behaves today. When ADR-025 ships, its half is added to the same `run.sh`, and `expected.txt` changes where the behaviour does.

```bash
demos/run.sh 15-gram-profiles
```
