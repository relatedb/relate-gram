# 11: naming new elements with `identify`

Writers who add elements to a graph kept in git do not choose identifiers. They write the element
(`(:Memory {text: "..."})`) and run `relate-gram identify`, which names it under the writer's own prefix
(`<prefix>.<counter>`, ADR-023 section 2.9) and puts it in the partition file its identifier selects. Two
writers use two prefixes, so their new elements never collide, and git merges the branches without a conflict.

This demo loads a small graph as a layout directory, has two writers add a memory each on their own branch,
merges with plain git and checks the result. The prefixes are given with `--prefix` so the output is the same on
every run; normally the first run draws a prefix and records it in the writer's own configuration directory.

```bash
cargo build --release
RELATE_GRAM=target/release/relate-gram demos/11-identify/run.sh
```

`expected.txt` is the output; `demos/run.sh` compares it. Needs `git`.
