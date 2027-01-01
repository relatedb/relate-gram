---
id: ADR-022
title: Layout for Graphs Kept in Files
status: accepted
rfcs: [RFC-009]
created: 2026-12-22
---

# ADR-022: Layout for Graphs Kept in Files

> Amended 2026-12-23: the storage checks are done by `check` on a layout directory, not by a `check --storage` flag (ADR-020, section 7; ADR-023, section 2.7). The rules and codes of 2.6 are unchanged.
>
> Amended 2026-12-30 by ADR-024: `part` writes a layout directory from a file, keeps the graph's header keys other than `kind` in `root.gram`, and places anonymous nodes, with the relationships that touch them, in partition 0.

> Amended 2027-01-01 by ADR-025: strings in the root file, `kind` included, are written double-quoted (ADR-025, section 2.2).

## 1. Context

A graph kept in git as one gram file is rewritten and re-merged as a whole: in SPIKE-018 every merge rewrote 6 MB, and listing the history of one element took 16 s. One file per element removes false merge conflicts, but 100,000 files took 2.75 s to open, committed three times slower (SPIKE-017, SPIKE-018), and need file names that are safe on every file system. Between the two, a graph written as a few thousand files opens for a query as fast as one file and stores scattered work in a fifth of the space (SPIKE-019: 11 MB against 55 MB for 10,000 branches at 4,096 against 256 files).

Four properties of the layout are fixed once files exist, because changing them cuts through git history:

- **Which file holds an element.** A prefix of the identifier cannot be set to a file count and skews 3 to 7 times over the files it uses; a hash of the identifier gives exactly the chosen number of files, evenly filled for readable, minted, natural and imported identifiers (SPIKE-020, E1).
- **How many files there are.** Moving 50,000 nodes from 256 to 4,096 files changed every line, grew the repository from 0.8 MB to 14.9 MB, and made a branch edited under the old layout conflict (modify/delete) on all 80 of its files (SPIKE-020, E4, real git).
- **How files are named.** relate-gram reads the second dot-separated part of a file name as the gram kind, so `w1.rel.gram` fails to load as kind `rel` (ADR-020, section 4); Relate refuses a folder named `nodes` at the top of a store; and file systems that ignore case merge names that differ only in case.
- **What a reader of the directory sees.** ADR-020 reads a directory as one graph, and a reader needs to know whether the files follow a layout and which one.

The parent RFC (RFC-009, section 5.1 and questions 7.2, 7.11 and 7.17) points to the same direction. ADR-023 fixes the partition key, the text of an identifier that decides the file, and leaves the hash, the number of files, the bit order, the element order within a file and the file names to this decision.

## 2. Decision

### 2.1 A graph is a directory of partition files

A graph kept in files is one directory. It holds a root file (2.2) and one gram file per **partition** that has elements. A partition is a shard of the graph: its boundary follows a hash and carries no meaning for the data, so no tool loads, edits or owns a single partition as if it were a graph. A partition with no elements has no file. An empty graph is a directory with only the root file.

Every file is the gram of the storage profile (ADR-023) in the canonical form (ADR-021). The directory may hold the files Relate keeps beside a graph (`.relate/`, `.relate.lock`, `.relate.writer`) and other files that are not gram; directory reads skip names that start with a dot and files that do not end in `.gram` (ADR-020).

### 2.2 The root file and its kind

The directory holds a gram file named `root.gram` that contains the graph's top-level record and no elements:

```
{
  kind: composite-property-graph,
  files: 4096,
  partition: sha256,
}
```

The text is the canonical form of ADR-021: a record on lines of its own, `kind` first, then the keys in byte order, each ending with a comma, with the values as the value writer writes them. A reader accepts the quoted forms too.

The kind `composite-property-graph` says that the file describes a graph that is held in other files, and that the parts are of kind `property-graph`. The properties of the record are defined by the kind:

- `partition` names the rule that assigns an element to a file. `"sha256"` is the rule of 2.3: SHA-256 of the partition key, top bits. A different rule has a different name, and a tool that does not know the name rejects the directory (`layout.root`).
- `files` is the number of partitions, a power of two from 1 to 65,536. The default is 4,096, set when the graph is created with `export --dir DIR [--files N]`.
- `name` and other record properties are handled as ADR-003 and ADR-005 say for any record: ADR-003 reports them as not stored, and ADR-005 stores them once it is accepted.

The root file is committed with the partition files. It is the only place the count is kept, and `files` changes only by the procedure in 2.7. A directory is a layout directory when it has a `root.gram` whose kind is `composite-property-graph`. `root.gram` declares its kind in its record.

relate-gram loads only the kind `property-graph` (ADR-003, section 2.1), so `load root.gram` and `check root.gram` on the file alone fail with an error that names the directory form: "this file describes a directory of partition files; pass the directory". Directory reads (ADR-020) consume the root file as the description of the layout and do not load it as a graph. Its `kind`, `partition` and `files` are not reported as unstored; any other record property, `name` included, is reported as ADR-003 requires.

### 2.3 The partition of an element

1. Take the partition key of the element (ADR-023, section 2.4): the identifier of a node, and the identifier of the start node for a relationship. Use the identifier's value, after unquoting and unescaping, as UTF-8 bytes.
2. Compute the SHA-256 digest of those bytes.
3. Read the first two bytes of the digest as a big-endian integer of 16 bits, and keep its top *k* bits, where `files` is 2^*k*. The result is the partition number, from 0 to `files` − 1; with one file, *k* is 0 and the number is 0.

The top bits make every count refine the next: the number at 2^(*k*+1) files is twice the number at 2^*k* plus the next bit. SHA-256 is in the standard library of Rust, Python and Node, so the three implementations of relate-gram compute the same number from the same bytes. The conformance collection (ADR-015) carries identifier-to-partition vectors for counts 1, 256 and 4,096, so a port is checked on this rule.

### 2.4 File names

A partition file is named `p` followed by the partition number in lowercase hexadecimal, zero-padded to the width of the largest number, and `.gram`: with 4,096 files, `p000.gram` to `pfff.gram`; with 256, `p00.gram` to `pff.gram`; with one file, `p0.gram`. The name has no second dot-separated part, so ADR-003 reads the file as the default kind `property-graph`. It is lowercase ASCII, so it is the same name on file systems that ignore case, and no folder is created, so Relate's `nodes` folder rule is not met. The width is the number of hexadecimal digits of `files` − 1, at least one.

### 2.5 Order inside a file

Elements are written in byte order of the identifier's UTF-8 text (the same text as the partition key uses), nodes and relationships together. Two properties follow and are relied on:

- All relationships with one start node form one contiguous run, since every identifier in it starts with the source and `~` (ADR-023, section 2.4), and no other identifier does.
- A new element that a writer mints under its own prefix lands among that writer's other identifiers, away from other writers' elements, except for relationships written from a shared element (the hub rule of ADR-023, section 2.4).

This ADR fixes the order of elements within a file. ADR-021 takes it as given and fixes the text of one element (one property per line, key order, line breaks).

### 2.6 Reading and checking

`load`, `check` and `normalize` read a layout directory as one graph, as ADR-020 reads any directory. `check` (ADR-020, section 7; ADR-023, section 2.7) applies three further rules to each directory input that holds a root file of kind `composite-property-graph`, with these error codes:

- `layout.root`: `root.gram` has an element, a `partition` other than `"sha256"`, or no `files`, or a `files` that is not a power of two from 1 to 65,536. A file named `root.gram` of another kind is an ordinary file.
- `layout.file-name`: a `*.gram` file at any depth, other than `root.gram` at the top, is not named by 2.4 for this `files`, including a partition number that is not below `files`.
- `layout.misplaced`: an element is in a file other than the one its partition key selects by 2.3. The diagnostic names the element, the file it is in and the file it belongs in.

A directory without a `root.gram` of that kind is read as in ADR-020 and the layout rules do not apply to it. A `*.gram` file named like a partition file in a directory with no layout is an ordinary file.

### 2.7 Changing the number of files

The number of files changes only by writing the whole graph again: `export --dir DIR --files N`, with every branch merged first, replaces the partition files and the root file in one commit. Export refuses a directory that holds files and has no `root.gram` of the kind, and on a layout directory it changes only the partition files and the root file. A branch edited under the old layout then conflicts with the commit on every file it touched, which is the signal to merge the branch before the change. The count is not changed to follow the size of the graph. Merging branches written under different counts is not safe by itself: when the file names change (for example 256 to 4,096 files), an old-layout branch conflicts (modify/delete) on every file it edited, as measured in SPIKE-020, E4; when names are reused (2 to 4 files, where `p0.gram` keeps part of its elements), an old-layout branch can merge without a conflict and leave an element in a file it no longer belongs in. `check` of the directory after the merge reports that as `layout.misplaced`, and is required.

## 3. Alternatives Considered

- **Prefix partitions** (the file is chosen by the first characters of the identifier, SPIKE-019). Rejected: the number of files follows the alphabet and the prefix length and cannot be set, and over the files it does use the largest is 3 to 7 times the mean for readable, writer-prefixed, natural and imported identifiers, against 1.2 to 2.4 for the hash. Names also need escaping for identifiers such as `crm:n000123`.
- **One file per element.** Rejected: 100,000 files took 2.75 s to open against 1.2 to 1.3 s for a few thousand, committed three times slower, and stored 14.3 MB against 3.4 MB at 4,096 files after a short history. This layout does not offer one file per element: a relationship shares the partition of its start node, distinct node keys can share a partition, and the count stops at 65,536. A layout with one file per element is a different layout (RFC-009, section 6.6) and is not decided here.
- **One file for the graph.** Rejected: every merge rewrote 6 MB and an element's history took 16 s.
- **256 files as the default.** Rejected: SPIKE-020 simulated about 600 per-file merges for a 32-writer tree merge at 256 files against about 100 at 4,096, and the simulated work per merge is a sixth at 4,096. Both counts open as fast as one file.
- **A count that follows the size of the graph.** Rejected: each step repartitions, which rewrites the lines that move (every line in the 256 to 4,096 case measured in SPIKE-020, E4) and leaves old-layout branches to conflict or to merge into misplaced elements. A small graph with 4,096 buckets holds at most one file per element it has, since empty buckets have no file.
- **Partition by label or relationship type.** Rejected: labels change and an element can have several, so an element would move between files, and a graph with few labels would have few, very uneven files.
- **File names from the identifier or its prefix.** Rejected: identifiers contain `.`, `_`, `~` and mixed case, so names would need escaping, could differ only in case, and could contain a second dot-separated part that is read as a kind.
- **A two-level directory (a folder per leading hexadecimal digit).** Rejected: 4,096 files in one directory worked in every run, and a second level adds a path rule. It would cut the root tree a commit rewrites from 100 KB to about 12 KB at 4,096 files (SPIKE-021, S5), but that cost is tolerable in the size band of section 4, and above it the concern is concurrent writers, not the directory. A count above 65,536 would need it.
- **A faster non-cryptographic hash (SipHash, CRC, FNV).** Rejected: each needs a dependency or hand-written code in Python and Node, and a mistake in one port moves elements between files. The cost of SHA-256 on a short key is small beside reading the files. The spike measured evenness with SHA-1; SHA-256 has the same property.
- **Recording the count in the file names only.** Rejected: the width of the names fixes the count only to a range (`p000` to `pfff` fit 512 to 4,096 files), and an empty directory or one with few files could not tell its count.
- **A record in a format other than gram.** Rejected: it is a second syntax for three implementations to parse, and gram already has a place for facts about the whole graph, the top-level record.

## 4. Consequences

- The layout is meant for graphs of up to about 1M elements kept in git. SPIKE-021 measured it to 10M: files per writer, per-file merges and swarm merge time do not depend on the size, but Relate's open reads about 7 KB and 15 to 20 µs per element, so querying needs a store from about 300,000 elements, and every commit adds a root tree of 100 KB at 4,096 files. Above about 1M, concurrent writers are a database concern, and gram is the source, exchange and slice format.
- A small graph under the default count writes at most one file per element, so a graph of 50 elements may be 50 small files. A person keeping a small graph in git chooses `--files 1`. The count is the one decision a graph's creator makes about size.
- Changing the count is a flag day with a measured cost in one case (256 to 4,096 files: a repository about 19 times larger, every old-layout file in conflict, SPIKE-020, E4) and no tool support for old branches. Where file names are reused, an old branch can merge cleanly into misplaced elements, so `check` runs on the directory after every merge across a change of count. A graph that outgrows its count lives with it or pays the change once.
- The hash rule and the partition key are part of the format. A change to either moves elements between files, so it needs a new `partition` name.
- The root file holds the graph's top-level record, which is where ADR-005 keeps graph metadata later, so the layout adds no second place for facts about the graph. A new kind, `composite-property-graph`, marks it. ADR-003 gets an amendment that names the kind, and ADR-020 one that says directory reads consume the root file and skip `file.kind` for it. `load` and `check` of the file alone give the error that points to the directory.
- A tool that does not know the layout stops at `root.gram` with `file.kind` and loads nothing. The partition files are plain gram, so `check` on each of them still works.
- The hub rule (ADR-023, section 2.4) relies on the byte order of 2.5.
- Where RFC-003 adds named graphs, one such directory per graph is the form that keeps a partition from spanning graphs (RFC-009, section 5.1). How a graph's name appears in the path is RFC-003's open question 7.1 and is not settled here.
- The ports of Python and TypeScript need the vectors of 2.3, and `check` needs the three codes of 2.6 with a row each in `docs/supported-gram.md`.
- Follow-up work: `export --dir` and `--files`; reading and writing the root file and recognising its kind, with the amendments to ADR-003 and ADR-020; the storage rules in `check` for layout directories; the identifier-to-partition conformance cases; a `.gitignore` for Relate's own files written once by `export --dir`; the canonical form (ADR-021), on which the text of every file depends. RFC-009 questions 7.2 and 7.11 are answered here, and the layout half of 7.17.

## 5. Related

- RFCs: RFC-009. Answers 7.2, 7.11 and the layout half of 7.17; its section 5.1 is the direction.
- ADR-020 (directory reads, `file.kind`), ADR-023 (partition key, storage profile and check), ADR-021 (canonical form, to be decided and accepted before the layout is built), ADR-003 (file kind and record; amended as 2.2 says), ADR-005 (graph metadata), ADR-015 (conformance collection).
- SPIKE-019: prefix partitions and the swarm. SPIKE-017 and SPIKE-018: opening and merging many files and one file. SPIKE-020: the measurements behind 2.1 to 2.3 and 2.7. SPIKE-021: the same measurements at 1M and 10M elements.
