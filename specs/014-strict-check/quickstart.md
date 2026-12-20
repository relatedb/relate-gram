# Quickstart: validating the feature

```bash
cargo build --release
# A merge result with a deleted node that a relationship still ends at:
mkdir -p /tmp/g && printf '(a:P {name:"a"})\n' > /tmp/g/a.gram && printf '(a)-[:KNOWS]->(b)\n' > /tmp/g/b.gram
target/release/relate-gram check --strict /tmp/g        # error[id.undefined-reference] ... b ; status 1
target/release/relate-gram check /tmp/g/b.gram          # warning only; status 0

cargo test --test strict --test cli
scripts/merge-scenarios/run.sh                          # the scenario table
demos/run.sh 08-merge-check
```
