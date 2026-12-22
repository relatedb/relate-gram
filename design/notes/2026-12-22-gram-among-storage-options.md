# Gram among the storage options, by size of graph

Date: 2026-12-22. Freeform and non-binding. Inputs: SPIKE-017, 018, 020 and 021 (measured), Relate's own docs (read), and the author's general knowledge of the other formats (not measured here, marked below).

## Why this note exists

Gram files in git are one way to keep a property graph. The other ways differ in what they cost to diff, merge, read and hold in memory, and the answer changes with the number of elements (nodes plus relationships). This note puts gram next to the alternatives by size band so that the documentation and later decisions can say where gram fits and where it does not.

## JSON, which Relate also uses

Relate uses JSON in four places: the small `manifest.json` of every snapshot; the `properties` column of its default Parquet snapshot, a tagged JSON string per node or relationship (the tags let one key hold int, float, string and other types); a legacy `graph.json` snapshot that is rewritten in full at every checkpoint, the fallback when a build has no Parquet; and the ontology document. Query results can also be JSON or JSONL. JSON is Relate's metadata and property encoding and a fallback codec; Parquet is its scale path.

Practical limits of JSON as a graph store:

- **One document is all or nothing.** It is parsed whole, has no random access and cannot be appended to, so a change rewrites it (O(N) per checkpoint, as in `graph.json`). JSONL (one object per line) removes the rewrite and the parse-whole limit and keeps the rest.
- **Git.** Compact JSON diffs as one huge line. Indented JSON with sorted keys diffs per property and costs more space; merges still collide on commas and brackets. JSONL diffs and merges per element, like gram.
- **Types.** No dates, points or vectors; integers beyond 2^53 are unsafe in JavaScript; no NaN or Infinity; duplicate keys are undefined; no comments. Relate works around the first with `__type` tags.
- **Size.** A single document is comfortable to tens of MB and strained from hundreds of MB (browsers and Node cap a string near 0.5 to 1 GB). JSONL streams to many GB. (General knowledge.)

Measured on the SPIKE-021 graph (1M elements; `harness/json_vs_gram.py`):

| Form | Bytes per element | Gzip bytes per element |
|---|---|---|
| Gram, partition files | 68 | 13.3 |
| JSON or JSONL, compact | 105 | 11.5 |
| JSON, indented | 155 | 12.0 |

Zlib is what git stores, so in a repository gram has no space advantage over JSON. Parsing one 105 MB JSON document took 0.72 s and 0.93 GB in Python's C parser; `gram-frame`'s `lower` took 11.6 s for the same 1M elements, about 16 times longer, though it also builds typed graph elements.

## Gram, as measured

- **Reading:** Relate's open of gram files takes 1.35 s at 100,000 elements, 15 s at 1M and 58 s at 3M, and uses about 7 KB of memory per element (22.5 GB at 3M); 10M would need about 75 GB. Reading the gram text in parallel by file cuts the parsing share 8 to 13 times.
- **Checking:** `relate-gram check --join` is linear, 11 µs and 1.4 KB per element: 108 s and 14.5 GB at 10M.
- **Merging (ADR-022 layout, 4,096 partition files):** a 32-writer tree merge in plain git takes 0.7 s at 100k and 1.2 s at 10M; a writer touches 27 to 30 files whatever the size; with minted identifiers conflicts fall with size (0 of 31 merges at 10M).
- **History:** a flat directory of 4,096 files adds 100 KB of directory listing to every commit; folders of two hex digits cut that to 6 to 12 KB (SPIKE-021, S5). The layout stays flat: the cost is tolerable to about 1M elements, and above that concurrent writing is a database concern.
- **Repository:** 10M elements are 693 MB of gram and 135 MB packed.

## By size

| Elements | Gram | JSON or JSONL | CSV | Relate store (Parquet) |
|---|---|---|---|---|
| Up to about 10,000 | The fit: one file (`--files 1`), edited by hand, reviewed in a pull request, typed values kept | Works; diffs are weaker, types need tags | Flat tables only; relationships and properties are awkward | More than needed |
| 10,000 to about 300,000 | Partition files in git; Relate opens them on every invocation (under 5 s); merges are flat in cost | JSONL works; types and identifiers are the weaker points | Bulk import only | A query copy, not required |
| 300,000 to about 1M | Source of truth in git; the store is the query copy because Relate's open holds the whole graph in memory. The upper end of the band: merging still works well and history growth is tolerable | Exchange and streaming | Bulk import | The place to query and serve |
| Over about 1M | Source, exchange and slices. Merging still worked to 10M for 32 writers, but many writers on a graph this size need a database's concurrency control; a clone of a repository this size is also heavy | Streaming exchange | Bulk load | The main store, or a database |

Reading across the bands, gram's strengths are line-per-element diffs and merges, typed values, element identifiers and being readable and editable by a person; its weaknesses are parse speed, no space advantage once compressed, and a ceiling near 10M elements for git.

## Not compared yet

GraphML and GEXF (XML; heavy and not line-oriented), RDF in N-Triples or Turtle (line-based like gram, but a relationship with properties needs reification or RDF-star), a Cypher dump script, and a binary database file such as SQLite (no useful diff or merge). Parquet's bytes per element and read speed through Relate are also unmeasured; the table above treats it by what Relate's docs say. Each would need a measurement on the same graph before this note becomes a design document.

## Decision (2026-12-22)

Gram in git is for graphs up to about 1M elements; above that, concurrent writers are a database concern (see the table). SPIKE-021 had suggested a folder level in the layout to cut history growth; that is not pursued.

## Open questions

- Does the page for this belong with the quickstart, or with the RFC-009 layout documentation?
