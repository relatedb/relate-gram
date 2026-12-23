# Quickstart

```bash
cargo build --release
./target/release/relate-gram normalize --canonical people.gram > canonical.gram
./target/release/relate-gram check --canonical canonical.gram        # exit 0
./target/release/relate-gram normalize --lines canonical.gram        # one element per line
./target/release/relate-gram fix --canonical hand-edited.gram        # writes hand-edited.fixed.gram
./target/release/relate-gram export --db DB --canonical
scripts/merge-scenarios/run.sh --form canonical
demos/run.sh
```
