# Quickstart: validating the layout directory

```bash
cargo build --release
RELATE_GRAM=target/release/relate-gram demos/run.sh 10-layout-directory
scripts/merge-scenarios/run.sh layout            # 10 of 16, as expected-layout.txt
cargo test --test layout
cargo test --release --test perf a_layout -- --ignored --nocapture
```
