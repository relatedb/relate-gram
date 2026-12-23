---
id: SPIKE-021
title: Scaling the Layout - 1 Million and 10 Million Elements
status: done
rfcs: [RFC-009]
created: 2026-12-22
---

# SPIKE-021: Scaling the Layout: 1 Million and 10 Million Elements

## 1. Question

Every layout measurement so far (SPIKE-017, 018, 019, 020) used a graph of 100,000 elements. ADR-022 fixes a default of 4,096 partition files and allows 1 to 65,536. Do the figures that rest on that size hold at 1,000,000 and 10,000,000 elements, and where does the layout first break? Four extrapolations from 100,000 are to be checked (RFC-009 goal G8, rubric rows R10 and R11, open question 7.15):

1. **Open time.** Estimated at 12 µs per element in one thread (1.2 s, 12 s, 2 min) and about 0.4 s per 100,000 with a parallel read of partition files.
2. **Merge cost per file.** Estimated to stay near 100 ms for files of a few KB, and to approach the 6 MB single-file failure (2.4 s per merge in the Python driver) as files grow with a fixed file count. Working ceiling: about 100 KB per file.
3. **Same-gap conflicts.** Estimated at W²k²/2N for scattered edits (W writers, k edits each, N elements), so falling with N.
4. **Repartition cost.** Estimated to grow linearly (about 15 MB of repository growth per 100,000 elements for 256 to 4,096).

Also unmeasured: the size of the root tree a commit rewrites (about 130 KB at 4,096 files, 2 MB at 65,536) and the memory of an open and of `check --join`.

## 2. Method

Reuse the harnesses of SPIKE-017 (`gen17.py`, the folder codec in `tool/`), SPIKE-018 (`run18.py`, `matrix18.py`) and SPIKE-020 (`e2.py`, `e4.py`), with N as the parameter. Data: the same shape as before (nodes with four properties, one relationship per node, `source~suffix` relationship identifiers per ADR-023), partitioned by SHA-256 as ADR-022 fixes. Hardware: one laptop, 18 cores, 64 GB; record it in the report.

| Experiment | Question | Sizes |
|---|---|---|
| **S1 open** | Open time and peak memory in one thread and in parallel; sidecar size; time to reflect one changed file (a full open today) | N = 1M, 10M at 4,096 files; 10M also at 16,384 and 65,536 |
| **S2 file size** | One merge of two writers' branches on one file, in plain git and with the SPIKE-014 driver, against file size | 1.5 KB, 15 KB, 150 KB, 1.5 MB, 6 MB (reached by varying the file count at 10M, and one file at 1M) |
| **S3 swarm** | 32 writers, topic-shaped work as in SPIKE-020: files touched per writer, shared files, conflict regions (gap model), checked against `git merge-tree` for 32 writers | N = 1M, 10M; compare with W²k²/2N |
| **S4 repartition** | Bytes changed and repository growth for 4,096 to 16,384 in real git; time of `export --dir --files` | N = 1M, 10M |
| **S5 root tree** | Size and write time of the root tree object per commit, loose and packed, over 100 commits that each change one file | 4,096; 16,384; 65,536 files |
| **S6 check** | Time and memory of `check --join` over the directory and of `check --storage` (once built; otherwise the ADR-020 check alone) | N = 1M, 10M |

Out of scope: 100M elements (the data is 6 GB, a git repository of that size is a different question) and Python or TypeScript readers.

## 3. Time-box

Two days. Generating 10M elements and the git runs dominate; if S2 or S4 at 10M exceeds a half day, report 1M only and the measured trend.

## 4. Notes

- 2026-12-22. **What ran.** Harnesses in `harness/`, raw output in `results/`. S1 used the SPIKE-017 `gramcodec` tool (Relate 1.7) and S6 the crate's own `relate-gram check --join`; neither tool reads `root.gram`, so the directories hold partition files only. `check --storage` and `export --dir` do not exist yet, so S4 measures the rewrite in git and not the export tool. Machine: 18 cores, 64 GB, one laptop; times are medians of 3 to 5 runs where stated.
- 2026-12-22. **10M was not opened.** S1 at 3M used 22.5 GB, about 7.5 KB per element; 10M would need about 75 GB, over the machine, so the 10M open is a projection and the run was not tried.
- 2026-12-22. **S2 identifiers.** The SPIKE-014 driver reads SPIKE-018's element syntax (`r000123_0`), so S2 uses it; the merge itself does not depend on the identifier form.
- 2026-12-22. **S3 second pass.** The first pass gave 2 to 4 conflicts per 32 writers at every N, against a model that said they should fall with N. Cause: base identifiers `p00000123` all sort before a minted `w...` identifier, so every new node lands at the tail of its file and two writers sharing a file collide there. The second pass uses minted base identifiers (`w` + 10 characters + `.0`) so new and old identifiers interleave. Both are real cases: a graph imported with readable keys and extended by tools has the first shape.
- 2026-12-22. **S5 two-level variant.** Added after the flat result: the same 100 commits with the files in 256 or fewer folders named by the first two hexadecimal digits.

- 2026-12-23. **Canonical text.** The spike's files hold one element per line; the canonical form of ADR-021 (one property per line) is larger. `harness/canon_fmt.py` rewrites the same graph in it, and `results/canon_size.txt` has the size and the `check --join` time at 100k and 1M: 13% more bytes, the same after gzip, and the check time and memory within 1%. The other figures (merge costs, repartition line counts, git history growth) were not repeated and are one-element-per-line measurements.

## 5. Findings

Every number is in `results/` (`s1_summary.md`, `s2.json`, `s3_summary.txt`, `s4.jsonl`, `s5.jsonl`, `s6.txt`).

### 5.1 Estimates against measurements

| Estimate from 100,000 | Measured | Verdict |
|---|---|---|
| Open: 12 µs per element, so 12 s at 1M | 13.5 / 15.0 / 19.3 µs per element at 100k / 1M / 3M: 15 s at 1M, 58 s at 3M | Optimistic, and per-element cost rises with size |
| (no memory estimate) | 7.2 / 6.8 / 7.5 KB resident per element: 6.8 GB at 1M, 22.5 GB at 3M | **A new limit**: about 75 GB at 10M |
| Parallel read of partition files about 0.4 s per 100k | Per-file parallel `lower` 0.11 s at 100k, 0.92 s at 1M (single thread 0.99 s and 11.6 s) | Holds for the parsing share, which is 8 to 13 times faster; Relate's own share grew from 0.3 s to 2.6 s |
| A merge of one file stays near 100 ms until files near 6 MB | Driver: 82, 90, 121, 404, 1,495 ms for 1.5 KB to 6.4 MB; plain git 14 to 54 ms | Holds, and the ceiling is higher: 1.5 MB costs 0.4 s |
| Same-gap conflicts fall as W²k²/2N | With minted identifiers: real git conflicts per 32-writer tree merge (31 merges) 2.5 / 0.2 / 0 at 100k / 1M / 10M (topic work), 3.8 / 1.0 (scattered at 100k / 1M). With sequential base identifiers: 3.0 / 2.2 / 2.0 | Holds for interleaved identifiers; **does not fall** when new identifiers sort after the base's |
| Repartition grows linearly, about 150 MB at 1M, 1.5 GB at 10M | 4,096 to 16,384 files: +38 MB at 1M (15 to 53 MB), +304 MB at 10M (135 to 439 MB); every line rewritten; 80 of 80 old-layout edits conflict | Linear in N, about 4 times smaller than estimated |
| Root tree about 130 KB at 4,096 files, 2 MB at 65,536 | 152 KB and 2.5 MB; packed growth per commit 103 KB and 1.6 MB | Larger than estimated, and not delta-compressed |

### 5.2 S1: open

| Elements | Files | Gram | Open | Peak memory | Sidecar |
|---|---|---|---|---|---|
| 100,000 | 4,096 | 6.7 MB | 1.35 s | 724 MB | 4.2 MB |
| 1,000,000 | 4,096 | 68 MB | 15.0 s | 6.8 GB | 39 MB |
| 1,000,000 | 65,536 | 68 MB | 16.3 s | 6.5 GB | n/a |
| 3,000,000 | 4,096 | 206 MB | 57.9 s | 22.5 GB | n/a |

The file count changes an open by 9% at 1M (reading 65,536 files takes 2.5 s against 0.16 s for 4,096). The bulk is gram decoding (12.1 s of the 14.7 s at 1M). With the per-file parallel read the parsing would take about 0.9 s and an open about 3.5 s at 1M (an estimate: the tool's `open` reads in one thread).

### 5.3 S2: one merge of one file, by file size

| File size | 1.5 KB | 15 KB | 155 KB | 1.6 MB | 6.4 MB |
|---|---|---|---|---|---|
| `git merge-tree`, plain | 14 ms | 17 ms | 20 ms | 27 ms | 54 ms |
| With the SPIKE-014 driver (Python) | 82 ms | 90 ms | 121 ms | 404 ms | 1,495 ms |

At 4,096 files the files are 17 KB at 1M elements and 170 KB at 10M, so a per-file driver merge costs about 90 and 125 ms.

### 5.4 S3: 32 writers, real git, tree of pairwise merges (31 merges)

Each writer sets a property on 20 elements, creates 5 nodes and 5 relationships. Means over 4 to 5 seeds (one at 10M with git, three in the model).

| Ids | Work | N | Files per writer | Files two writers share | Per-file merges in the tree | Merges with a conflict (of 31) | Median merge |
|---|---|---|---|---|---|---|---|
| minted | topic | 100k | 27.1 | 79 | 85 | 2.5 | 22 ms |
| minted | topic | 1M | 27.2 | 76 | 80 | 0.2 | 23 ms |
| minted | topic | 10M | 27.2 | 85 | 94 | 0 | 32 ms |
| minted | scattered | 100k | 29.8 | 96 | 102 | 3.8 | 22 ms |
| minted | scattered | 1M | 29.9 | 90 | 96 | 1.0 | 23 ms |
| sequential | topic | 100k | 27.1 | 81 | 86 | 3.0 | 22 ms |
| sequential | topic | 1M | 27.0 | 77 | 83 | 2.2 | 23 ms |
| sequential | topic | 10M | 27.2 | 95 | 98 | 2.0 | 30 ms |

Files per writer and per-file merges do not depend on N (about 27 to 30 files, 80 to 100 per-file merges), as SPIKE-020 found at 100k. A 32-writer tree merge in plain git takes 0.7 s at 100k and 1.2 s at 10M.

### 5.5 S4: repartition from 4,096 to 16,384 files

| Elements | Files changed | Lines changed | Repository before / after (packed) | Commit | Old-layout branch of 80 edited files |
|---|---|---|---|---|---|
| 1,000,000 | 20,480 | 1M added, 1M deleted | 15.2 to 53.4 MB | 7.7 s | 80 of 80 conflict |
| 10,000,000 | 20,480 | 10M added, 10M deleted | 135 to 439 MB | 11.7 s | 80 of 80 conflict |

### 5.6 S5: the root tree

A commit that changes one file rewrites the directory that lists the files. 100 such commits, then a repack (an aggressive repack, `--window=250 --depth=250`, changed nothing):

| Files | Flat: root tree | Flat: repository growth per commit | Two-level (folders named by the first two hex digits): growth per commit |
|---|---|---|---|
| 4,096 | 152 KB | 103 KB | 12 KB |
| 16,384 | 623 KB | 404 KB | 5.9 KB |
| 65,508 | 2.5 MB | 1.6 MB | 6.1 KB |

Median time of a one-file commit (plumbing): 68, 87 and 136 ms flat; 69, 75 and 95 ms two-level. At 4,096 files a thousand commits add about 100 MB of history, more than the 68 MB graph at 1M elements; at 65,536 files, 1.6 GB.

### 5.7 S6: `check --join` over the directory

| Elements | Files | Time | Peak memory |
|---|---|---|---|
| 100,000 | 4,096 | 1.15 s | 141 MB |
| 1,000,000 | 4,096 | 10.3 s | 1.5 GB |
| 3,000,000 | 4,096 | 31.4 s | 4.0 GB |
| 10,000,000 | 4,096 / 16,384 / 65,536 | 108 / 106 / 112 s | 14.5 / 14.5 / 14.4 GB |

Linear: about 11 µs and 1.4 KB per element, one thread, with no dependence on the file count.

## 6. Conclusion

**The partition rule and the default hold to 10 million elements.** Files per writer, per-file merges per swarm and the cost of a merge do not depend on N, a 32-writer tree merge in plain git takes 1.2 s at 10M elements, and a Python merge driver costs 125 ms for a 170 KB file. The working ceiling of 100 KB per file proposed before the spike is not needed: merge cost is acceptable to 1.5 MB per file. The count of 4,096 can stay the default for graphs up to about 100M elements by file size alone.

**What limits the size is reading, not the layout.** Relate's open builds the whole graph at about 7 KB per element and 15 to 20 µs per element, so a 64 GB machine cannot open 10M elements and an open takes 15 s at 1M. `check --join` is linear and fits (108 s and 14.5 GB at 10M). RFC-009 goal G8 (query on every invocation) holds to roughly 300,000 elements (under 5 s). Beyond that, reloading only the changed files in Relate is a requirement; no layout change helps.

**Flat directories cost history, and that is left alone.** At 4,096 files a one-file commit adds 100 KB of root tree that git does not delta; at 65,536 it adds 1.6 MB; two levels of folders cut that to 6 to 12 KB. The layout stays flat. The cost is tolerable up to about 1M elements (a thousand commits add about 100 MB), and above that size the problem is no longer git's: many writers on a graph of millions of elements need a database's concurrency control, not a better directory layout (decision of 2026-12-22, after this spike).

**Conflicts fall with N only when identifiers interleave.** Where a graph's identifiers are sequential and new ones are minted with a different leading letter, every new node lands at the tail of a file and 2 to 3 of 31 merges conflict at any size. ADR-023 could say that minted identifiers should not sort after readable ones in the same graph (or that a readable-key graph accepts tail conflicts, which a merge driver resolves).

**Repartitioning is a rewrite proportional to N** (+38 MB per million elements here) and stays a flag day with all old-layout branches in conflict. At 10M it takes 12 s and adds 300 MB; it is not a reason to pick a larger count at the start.

Text for ADR-022's Consequences: *Measured at 1M and 10M elements (SPIKE-021): the per-file merge cost, files per writer and swarm merge time do not depend on the size of the graph up to 10M, but reading does (7 KB and 15 to 20 µs per element in Relate's open), and a flat directory adds 100 KB of root tree to every commit at 4,096 files. The layout is meant for graphs up to about 1M elements kept in git. Above that, concurrent writers are a database concern, and gram is the source, exchange and slice format.*

Follow-up, none started: a statement of the size band in ADR-022; a Relate request for reloading one changed file and for a lower memory cost per element; an ADR-023 note on identifier order; a re-measurement of the 10M open when either lands.
