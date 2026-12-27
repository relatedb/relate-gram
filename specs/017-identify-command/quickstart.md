# Quickstart: validating `identify`

Prerequisites: `cargo build --release`; the demo graph of `demos/`.

1. **Name anonymous elements.** Take a file with anonymous nodes and relationships, run `relate-gram identify people.gram --prefix w4k2m7qxa3c --start 1`, and read the file: every anonymous element has `w4k2m7qxa3c.N` or `source~w4k2m7qxa3c.N`, everything else is as it was. Run it again: nothing changes, the report says 0 named.
2. **Natural key.** `relate-gram identify people.gram --generate property:username`: nodes take their `username`; remove one `username` and see the error that lists the node.
3. **Check.** `relate-gram check --join --require-ids people.gram` has no findings.
4. **Convert.** `relate-gram export --db demo.db -o graph.gram` (sequential `n0`, `r0`), then `relate-gram identify graph.gram --all --mapping old-new.tsv`; `load` the result into a second database and compare with the first.
5. **Directory.** For a graph whose nodes have a `uuid` property: `relate-gram export --db demo.db --dir graph --identity property --node-id-property uuid`, add an anonymous node to one partition file, run `relate-gram identify graph`, then `relate-gram check graph`: the node is in the file its identifier selects and the check is clean.
6. **Two writers.** `WRITERS=8 IDENTIFY=1 scripts/merge-scenarios/writers.sh` prints the rows of `expected-writers.txt`.

Done when `cargo test`, `demos/run.sh` and the harness agree with the spec's success criteria.
