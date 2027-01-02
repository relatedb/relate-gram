# Quickstart: validating `match`

```sh
cargo test --test matching          # behaviour, damaged input, options, comparison with Relate
cargo build --release
RELATE_GRAM=$PWD/target/release/relate-gram demos/run.sh
```

By hand, from `demos/16-match-without-tools`:

```sh
relate-gram match '(:Person)' team.gram                                          # ada, cy, grace
relate-gram match '(:Person {city: "London"})-[:WORKS_ON]->(:Project)' team.gram # 3 nodes, 2 relationships
relate-gram match -n --id ada team.gram                                          # one location
```
