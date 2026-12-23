# 09: the canonical form

Two branches change different properties of one node: one the age, the other the role. On the one-line-per-element
export, git stops with a conflict; on the canonical form (one property per line, ADR-021) it merges them. Then a
file that drifts from the canonical form is stopped by `check --canonical`, and `fix --canonical` writes the
canonical text.

```bash
cargo build --release
RELATE_GRAM=target/release/relate-gram demos/09-canonical-form/run.sh
```

`expected.txt` is the output; `demos/run.sh` compares it. Needs `git`.
