---
id: SPIKE-020
title: Identifiers and Partitions - How an Identifier Becomes a File
status: done
rfcs: [RFC-009]
created: 2026-12-20
---

# SPIKE-020: Identifiers and Partitions: How an Identifier Becomes a File

## 1. Question

RFC-009 question 7.17 asks how identifiers and partitions fit together. The layout names a file by an identifier prefix, and identifiers come from three sources: written by people, minted by tools, imported with a natural key. The earlier spikes measured each half apart: SPIKE-013 compared identifier schemes with one file per element or one file per writer, and SPIKE-019 compared granularities with identifiers laid out by prefix or by a hash and with contiguous or scattered edits. Nothing measured an identifier scheme and a partition rule together on work shaped like real tasks (an agent takes a topic and edits inside it).

The spike asks seven things, one for each open point of 7.17 and 7.18:

1. **Distribution.** How evenly do readable, minted, time-ordered, random, writer-prefixed, natural-key and imported identifiers fill 256 and 4,096 partitions, when the partition is a prefix of the identifier and when it is a hash of it?
2. **Where creation lands.** On topic-shaped work, how many files does a writer touch, how many do two writers share, and how many false conflicts come from adding elements next to each other, for each scheme and partition rule?
3. **Where a relationship goes.** With its source node (RFC-009 5.1), with the file its own identifier names, or under an identifier that embeds its source's?
4. **Repartitioning.** What does changing the number of files cost in git, and what happens when branches were made with different settings?
5. **Root writer prefixes.** How long must a random suffix be for independent clones, and which counter state is safe for a writer that restarts?
6. **Natural keys and identity from a property.** What does a file hold when identity comes from a property, and what does a mismatch between the identifier and the property do?
7. **Re-import.** Which identifier schemes give the same identifier to the same source row on a second import?

It also reports, for the merge-driver cost of 7.15, how many files both sides of a merge have changed under each scheme.

## 2. Method

A Python harness (`harness/`, standard library only, fixed seeds) with one script per experiment. Results are in `results/`.

**The graph and the work.** A graph of 100,000 elements (50,000 nodes in 500 topics of 100, and 50,000 relationships, 90% inside a topic). A writer takes a topic and, in its own branch, sets a property on 20 of the topic's elements, creates 5 nodes and 5 relationships inside it (scattered, topic-shaped work). Writers: 32, 1,000, 10,000. Every writer takes its own topic, or with overlap a topic another writer also takes.

**Identifier schemes** (nodes; relationships in 3):
- *readable-topic*: `<topic>_<item>` (`gram_parser`), so an identifier's prefix says its topic;
- *readable-flat*: names with no topic structure (`alice`, `bob_smith`), drawn from a skewed list of names;
- *random*: 12 hexadecimal digits;
- *time-ordered*: a creation-time prefix and a random suffix (as UUIDv7 and ULID);
- *writer-prefixed*: `p<writer>_<counter>`, delegated hierarchically (`p12_3_7`);
- *natural key*: e-mail addresses, UUIDv4, and ISBN-like numbers with a shared constant prefix;
- *imported*: `<namespace>:<source key>`.

**Partition rules.** *Prefix*: the first k characters of the identifier, folded to lower case, with k chosen so that the number of files used is closest to N (a prefix rule has no setting for an exact count, so its file count can differ from N). *Hash*: the top bits of SHA-1 of the identifier, so 4,096 files refine 256. N is 256 and 4,096.

**Experiments.**
- **E1 distribution.** Each scheme × rule × N over the node identifiers: files used, empty files (hash only), largest file against the mean over files used, the share of elements in the largest 1% of files, identifiers needing escaping in a file name.
- **E2 creation and overlap.** For each writer count, scheme and rule, the files a writer touches, the pairs of writers that share a file, and the number of false conflict regions of a tree merge. A region is a gap between two base elements (in one file sorted by identifier) in which two or more writers insert, or an element two writers both set a property on. This models git's line merge on one property per line, and is checked against real `git merge-tree` on 32 writers for the main combinations.
- **E3 relationship placement.** E2 with a relationship written (a) in the partition of its source node, (b) in the partition of its own identifier, (c) under an identifier that embeds its source's (`<source>.<writer>_<n>`), which lands with the source and also names its own file.
- **E4 repartitioning.** With real git on 100,000 elements: the bytes changed by a commit that goes from 256 to 4,096 partitions, by prefix and by hash; and the merge of a branch that edited 100 elements under 256 files into a branch that repartitioned to 4,096.
- **E5 root prefixes.** A Monte Carlo of independent writers choosing a random suffix of 3 to 10 base-32 characters, against the number of writers; and a counter that restarts from zero, from the highest committed counter, and from a session-unique prefix, for a writer that has two sessions on different branches.
- **E6 identity from a property.** With the `relate-gram` command: what an export writes as the identifier when identity comes from a property, what a load does with an identifier that differs from the property, and what the strict check says.
- **E7 re-import.** A first import of 50,000 source rows and a second where 5% of rows changed a value, 2% were removed and 3% were added; the share of surviving rows that keep their identifier under: row number, content hash, source key in a namespace, and a hash of the namespace and the source key.

## 3. Time-box

One day, mostly machine time.

## 4. Notes

- **2026-12-20. Plan.** E1, E5 and E7 are arithmetic on generated identifiers. E2 and E3 are a simulation; the planned validation against real git was dropped (see the entry below), so their conflict counts are model estimates. E4 and E6 need real git and the command.

- 2026-12-20: Not run, and why: E3 (placement variants) is folded into E2 as the `source` / `own` / `embedded` column. The git-validation pass (`git merge-file` exit codes per key combination) was dropped: the gap model's conflict regions are few at 32 writers and the claims below do not rest on single conflicts. W=1,000 rows in `results/e2.md` reuse the 500 topics twice over, so they overstate sharing; conclusions use W=32. E6 is a spot check of the binary, not a measurement.

## 5. Findings

Harness: `harness/` (Python, deterministic seeds); results in `results/`. Graph of 50,000 nodes and 50,000 relationships in 500 topics; a writer takes one topic, sets properties on 20 elements and creates 5 nodes and 5 relationships. Files hold elements sorted by identifier, one property per line.

**Distribution (E1, `results/e1.md`).** Partitioning by the top bits of a hash of the identifier fills every scheme evenly over its fixed universe of N files (largest file 1.2-2.4 times the mean, no empty files), at 256 and 4096, and 4096 refines 256. A prefix rule has no fixed universe: the alphabet and the prefix length decide how many files exist, so N cannot be chosen. At a target of 4096 the prefix rule gave 3,692 files for readable-topic, 2,285 for readable-flat, 1,900 for writer-prefixed, 2,245 for natural emails, 3,524 for natural ISBNs and 5,000 for imported ids; at 256 it gave 234 to 500. Over the files it does use, the largest file is 3.2-7.4 times the mean at 4096 for readable, writer-prefixed, email and ISBN ids (hash: 2.0-2.4) and 4.7-6.2 at 256 (hash: 1.2). Random, uuid and time-ordered ids are even under either rule once the prefix is long enough (time-ordered needs 5-6 characters; its leading timestamp bits alone would give 1-2 files). Imported ids (`crm:n000123`) put a constant namespace and a colon in every name (500 of 500 and 5,000 of 5,000 names need escaping at the prefix lengths chosen). Empty files are reported for the hash rule only, where the universe is defined. An earlier version of this table divided prefix files by N and reported empties against it; that overstated prefix skew and is replaced.

**Where work lands (E2, `results/e2.md`, 32 writers). These counts are model estimates: they were not validated against real git merges (section 4), so treat them as direction.**
- Scattered work touches about 25-30 files per writer whatever the scheme once hashed; only a prefix partition over topic-shaped ids keeps a writer to 1 file (256) or 5 (4096), and that is topic locality in the identifiers, which the amended RFC says partitions do not promise.
- Files two writers both changed (what a merge driver or per-file merge must handle): about 220 at 256 partitions and 65-105 at 4096; a balanced tree of pairwise merges merges about 580-660 file pairs at 256 and 80-110 at 4096 (hash rule). 4096 partitions cost a merge about one sixth of the per-file work.
- Same-gap insert conflicts (two writers inserting between the same two base elements): 0-3 for random, readable and natural keys. Time-ordered ids give 7 at 4096 and 30-88 at 256 because new ids sort to the end of the file; writer-prefixed ids under the hash rule give up to 48 at 256 when relationships are filed under the minter.
- Duplicate minted ids: none for any scheme with coordinated minting; 10 in 32 writers for imported ids from an uncoordinated per-source counter.
- Relationship placement: filing with the source (or embedding the source in the relationship id as `source~suffix`) touches 27 files per writer and 74-85 shared at 4096; filing with the minter's own id touches 30 and 89-105. The difference is small. An embedded source makes the file computable from the relationship identifier alone; filing with the source without the embedding needs a lookup from the relationship id to its source.

**Repartitioning (E4, `results/e4.txt`, real git).** Moving 50,000 nodes from 256 to 4096 files changes 4,352 files and every line (200,000 insertions and 200,000 deletions); the repository grows from 780 KB to 14.9 MB packed. A branch that edited 80 old-layout files merged into the repartitioned branch conflicts on all 80 (modify/delete); git cannot follow a split.

**Root prefixes (E5, `results/e5e7.md`).** Random suffixes: 24 bits give a 3% collision chance at 1,000 writers and 95% at 10,000; 32 bits give 0.01% at 1,000 and 1.2% at 10,000; 40 bits give 4.5e-5 at 10,000 and 37% at a million writers; 48 bits give 1.8e-3 at a million. A counter has no collisions but loses state: a restarted counter reissues every id already pushed.

**Natural keys and property identity (E6 spot check, binary at this commit).** With `--node-id-property email`, a gram identifier is still a reference within its own file (`(a:P {email: "a@x"})` then `(a)-[:R]->(b)` loads, as `tests/roundtrip/fixtures.rs` exercises), but it means nothing outside that file. Repeating the property value on a second, distinct definition is `id.duplicate-definition`, which is how my first probe read: it repeated a value on a distinct definition and was not a reference. Because the identifier is file-local under identity from a property, cross-file references cannot resolve, so `check --join` refuses the option (the flag was `--strict` when measured). A natural key written as the gram identifier (`("ann@x.org" :Person)`) needs no option, resolves across files, and is covered by the join check. E1/E2 show natural keys scatter under a hash and skew under a prefix like any other id.

**Re-import (E7).** Row number: 1.6% of unchanged records keep their id and 9,841 ids end up naming a different record. Content hash: unchanged records keep ids, every changed record gets a new id (a delete and an add). Namespaced source key and a hash of namespace plus key: 100% stable, including changed records. The hash keeps names a fixed width and escape-free.

## 6. Conclusion

1. **Partition by a hash of the identifier, not by a prefix.** It gives exactly the chosen number of files, even for every scheme (largest 1.2-2.4 times the mean), refines from 256 to 4096 by taking more bits, and makes file names independent of how readable the identifiers are. A prefix rule cannot be set to a file count, and over the files it uses it is 1.5-3 times more skewed than the hash for readable, writer-prefixed, natural and imported ids.
2. **Plan for 4096 partitions from the start, or never repartition a live graph.** Repartitioning cuts through git history (all lines move, merge of old-layout branches conflicts everywhere). If the count must change, do it as a coordinated flag day with all branches merged first; the layout ADR should state this and keep the count in the layout record. Merge work at 4096 is about a sixth of that at 256.
3. **Identifier scheme: random or hash-derived suffix under a writer prefix is fine, time-ordered is not.** Time-ordered ids put every new element at the end of its file (7-88 insert conflicts against 0-3). Writer-prefixed ids with a counter have no duplicates while the counter is kept; use a random suffix of at least 40 bits (48 for open-ended writers) if the prefix is not delegated, and treat a lost counter as a duplicate-definition risk that the strict check catches.
4. **A relationship identifier embeds its source** (`source~suffix`, with `~` reserved) so its file is computable from the identifier alone; the cost over filing by the relationship's own identifier is nil.
5. **Natural keys are written as the gram identifier, never as property identity, under the storage profile.** Under property identity a gram identifier is file-local, so it cannot resolve references across files, and the join check refuses it (RFC open question 7.18: answer, interchange only). Natural keys must be immutable; a changed key is a new element.
6. **Re-import derives ids from a namespace and the source's own key** (hash of both, or the namespaced key quoted); never from row position, and not from content.

Text for RFC-009 open question 7.17: partitioning is by identifier hash at 4096 buckets fixed at creation; identifiers are minted with a writer prefix and a random suffix of at least 40 bits, relationships embed their source; time-ordered and positional identifiers are excluded; natural keys are identifiers; the partition count changes only by a merge-everything-first flag day. For 7.15: at 4096 partitions a 32-writer merge needs about 100 per-file merges, so a merge driver is not required for cost, only for same-gap conflicts (0-3 expected).

Limits: one synthetic workload shape; the conflict counts are model estimates and not validated against `git merge-file`; W=1,000 results are inflated by topic reuse.
