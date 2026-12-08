# Concatenating files

A gram file without a header record is a list of patterns, so `cat a.gram b.gram > all.gram` is a valid gram file, and
references resolve across the pieces: `assignments.gram` mentions `ada` and `relate`, which the other two files define.

`run.sh` shows four things:

1. `cat` of three files checks clean and loads as one graph.
2. Loading the three files one after another gives the same database (the exports are byte-identical). Order matters in
   one way: define an element before you refer to it.
3. If a file refers to an element that no earlier file defined, the load creates an empty placeholder node and warns
   (`id.reference-only`); the later definition fills it in, so the end state is the same, with warnings.
4. A file with a header record (`{title: "..."}`) cannot be concatenated: a file has at most one record, so two of them
   are a syntax error. See the feature ideas in [the CLI notes](../../design/notes/2026-12-08-gram-cli-ideas-from-demos.md).

```bash
./run.sh      # needs the relate-gram command: cargo build --release
```
