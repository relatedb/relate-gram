# 10: a graph as a layout directory

A graph kept in git as a directory (ADR-022): `export --dir` writes a root file and one canonical file for each
partition that has elements; a node and the relationships that start at it are in one file. Two branches that
edit different people merge with plain git, `check` on the directory reads it as one graph, and an element that
ends up in the wrong file (the case after a merge across a change of file count) is reported with both files.

```bash
cargo build --release
RELATE_GRAM=target/release/relate-gram demos/10-layout-directory/run.sh
```

`expected.txt` is the output; `demos/run.sh` compares it. Needs `git`.
