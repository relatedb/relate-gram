# Command contract: the layout directory

```
relate-gram export --db PATH --dir DIR [--files N] [--node-id-property K] [--identity auto|property]
relate-gram check DIR... | check --join INPUT...        # a directory is one graph
relate-gram load DIR --db PATH
relate-gram normalize [--canonical|--lines] DIR [-o FILE]
```

- `export --dir`: exit 0 and `DIR: wrote N partition file(s) of FILES and root.gram[; removed M file(s) of the earlier layout]`; 1 with the offending elements listed and nothing written; 2 for a usage error or a directory that holds files and no layout root. Usage errors: `--files` without `--dir`, a count that is not a power of two from 1 to 65,536, `--dir` with `--canonical`, `--lines`, `-o`, `--extension` or `--identity generate`.
- `check DIR`: the diagnostics of `check --join` for the directory; for a layout directory also the codes of the data model. `--node-id-property` and `--relationship-id-property` with a directory are an error (exit 2).
- `check root.gram`, `load root.gram`: exit 1, "this file describes a directory of partition files; pass the directory".
- `load DIR`: the directory is checked first; with errors nothing is loaded.
- `normalize DIR`: one text of the graph, the root file left out; no file is changed.
