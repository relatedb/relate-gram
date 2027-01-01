# CSV to nodes and relationships

A table of entities is nodes, one column per property; a join table is relationships. With awk, the easy case is
three lines (see `run.sh`): an id column becomes the gram identifier, so the join table's rows can refer to it, and
a date column is written with the `date` tag.

Where it stops being easy, and what `check` does about it:

- **Quoting.** A comma or a quote inside a field breaks the line-splitting and the string quoting; `check` points at the
  broken line, but a real CSV reader is needed to convert it.
- **Types.** Every cell is text. `born: unknown` is written as a bare word, which is neither a number nor a string,
  so `check` stops there; the converter has to know which columns are numbers, dates or strings, and quote the
  strings.
- **Identity.** The ids of two tables can collide (`1` as a person and `1` as a project), so the demo prefixes them
  (`p1`, `j10`); a converter should do that from a mapping, not by hand.

These are candidates for a converter in the gram command: see
[the CLI notes](../../design/notes/2026-12-08-gram-cli-ideas-from-demos.md).

```bash
./run.sh      # needs the relate-gram command: cargo build --release
```
