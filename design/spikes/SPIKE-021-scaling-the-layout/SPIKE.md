---
id: SPIKE-021
title: Scaling the Layout - 1 Million and 10 Million Elements
status: planned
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

_(dated entries while the spike runs)_

## 5. Findings

_(filled in when the spike concludes)_

## 6. Conclusion

_(filled in when the spike concludes: whether the default of 4,096 and the cap of 65,536 hold, and text for a sizing table in ADR-022, or an ADR amendment if one number changes)_
