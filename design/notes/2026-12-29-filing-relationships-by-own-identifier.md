# Filing relationships by their own identifier

An alternative to one rule of the storage layout, recorded so it is not lost. relate-gram keeps a graph in git as gram files split by a hash of each element's partition key (ADR-022, ADR-023 section 2.4). A node's key is its identifier. A relationship's identifier is `source~suffix`, and its key is only the text before the `~`, the start node's identifier, so the relationship is filed with that node. The alternative hashes a relationship's whole identifier, which needs no `~`. Nothing is decided, and no work is planned. Written 2026-12-29.

## Why it came up

`~` is wanted in identifiers, such as paths (`2026-12-29-segmented-identifiers.md`), and the storage rules reserve it.

Embedding the source buys co-location of a node with its outgoing relationships. The layout exists to make programmatic changes merge well in git, not to be read by people, so co-location has no value for its own sake. Hashing a relationship's own identifier also needs no lookup.

## What might change

- `~` would be an ordinary character, and the codes `id.tilde-in-node`, `id.relationship-shape` and `id.source-mismatch` would go.
- A relationship's identity would no longer depend on its start node.
- Relationships from a busy node would no longer sort next to each other, so writers might not need to create relationships from the new element to avoid conflicts. This is reasoning, not a measurement.
- A change to a node and its relationships would spread over more files.

SPIKE-020 (E3) compared the two placements with 32 writers and 4096 files. Filing with the source touched 27 files per writer and 74 to 85 shared files; filing by the relationship's own, writer-prefixed identifier touched 30 and 89 to 105. The spike calls the difference small. These are model estimates from a simulation, not validated against real git merges.

## What would settle it

Running the merge scenarios and the 32-writer scenarios (`scripts/merge-scenarios/`) under both rules. Adopting it would amend ADR-022 and ADR-023.

## Set aside

Writing a node inside its first relationship, so that relationships contain nodes. "First" either moves a node's definition when relationships are added or removed, or depends on the order of writing, so one graph would no longer have one text.
