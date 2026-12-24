# Data model: the layout directory

- **Layout directory**: `root.gram` plus partition files `p<hex>.gram`, one per partition with elements; nothing else is read (dot names and non-gram files are skipped).
- **Root**: record `{kind: composite-property-graph, files: N, partition: sha256}`; `files` a power of two from 1 to 65,536.
- **Partition key**: the identifier of a node; the text before the first `~` of a relationship identifier.
- **Partition number**: top `log2(files)` bits of the first two bytes of SHA-256(key); file name `p` + number in lowercase hexadecimal, zero-padded to the width of `files - 1`.
- **Element order in a file**: byte order of the identifier, as the canonical writer sorts it.
- **Rules**: `layout.root`, `layout.file-name`, `layout.misplaced`; `id.tilde-in-node`, `id.relationship-shape`, `id.source-mismatch`, `id.prefix-shape`; `--require-ids` implied.
