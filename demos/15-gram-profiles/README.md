# 15-gram-profiles

Problem demo for gram profiles ([ADR-025](../../design/adr/ADR-025-gram-profiles.md)): which spellings of a string a data file may use, and what a tag on a string means.

Sections 1 to 5 are the "without the tool" half. They run plain shell tools against fixture files and record, in `expected.txt`, what works and what fails, which ADR-025 argues from:

- `grep` cannot find a value that is spelled in several ways, and the fenced spelling is not even the same string (it ends in a newline).
- `sed` and `tr` can change the spellings, but they cannot tell a boolean from a bare word, or a delimiter from a character inside a string or a name.

Sections 6 to 9 use `relate-gram`: `check` takes one form of a string, `normalize` rewrites the others and leaves everything else as written, `fix` makes the same corrections, and a misspelled type name is an error while a language name such as `md` is data.

```bash
demos/run.sh 15-gram-profiles
```
