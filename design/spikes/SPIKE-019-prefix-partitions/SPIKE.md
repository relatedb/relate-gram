---
id: SPIKE-019
title: Prefix Partitions - One Layout at Several Granularities
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-019: Prefix Partitions: One Layout at Several Granularities

## 1. Question

The design note's summary (its section 5) leaves one main choice between two layouts of gram files in git:
- **element files**: one file per element, with one property per line;
- **partition files**: one file per identifier prefix, with one element per line.

Element files merged best under plain git (no false conflict at any swarm size). Partition files were smallest, fastest to query and kept line tools whole, but conflicted falsely when two edits fell on one element or on neighbouring lines.

The two may be one layout at different granularities: files named by a prefix of the identifier, from a few hundred prefixes down to one element per file. Two choices are then separate:
- how many elements share a file;
- how an element is written: on one line, or one property per line.

This spike asks which of the two removes the false conflicts, and what each costs. It measures the RFC-009 rubric rows R1 (false conflicts), R10 (parallel agents), R11 (query from files) and R13 (size in git). It also records R4 (line tools) and R2 (silent damage).

## 2. Method

**Layouts.** All are gram that `cat` joins, sorted by identifier inside each file. A relationship lives with its source node's prefix, so it sorts beside its source.

| Layout | Files | Inside a file |
| --- | --- | --- |
| `parts` (SPIKE-018) | 256 prefixes, about 196 nodes each | one element per line |
| `props256` | 256 prefixes | one property per line, sorted keys, a blank line between properties, two between elements |
| `parts4096` | 4,096 prefixes, about 12 nodes each | one element per line |
| `props4096` | 4,096 prefixes | one property per line, as `props256` |
| `elements` (SPIKE-018) | one per element, 100,000 | one property per line, as `props256` |

**The swarm** is SPIKE-018's harness (`harness/run19.py` adds the layouts to `run18.py`). The agents are simulated: random edits from a fixed seed, one commit per agent. The graph has 100,000 elements. Agents edit contiguous or scattered slices, and git merges their branches with `git merge-tree` as a tree, for N = 32, 1,000 and 10,000, with 0% and 10% overlap. Only tree order is run: SPIKE-018 found that merging one after another adds no new conflicts, and its extra cost came from unpacked objects.

In the property layouts a conflict hunk may hold only property lines. Such a hunk is assigned to the element whose header line precedes it.

**Series A to C.** SPIKE-011's harness runs the note's 24 two-branch scenarios. Here it adds the same property format in 2, 4 and 16 partition files, chosen by a hash of the node's identifier.

**Opening.** SPIKE-017's codec opens each layout at 100,000 elements, five times.

**History.** SPIKE-018's history run makes 1,000 commits, each setting a property on five nodes, with git's automatic maintenance off.

## 3. Time-box

Half a day, mostly machine time.

## 4. Notes

- **2026-12-19. Changes to SPIKE-018's harness.** Two options were added to `run18.py`, both off for its own layouts, so its results stand:
  - a separator between elements taken from the layout (two blank lines in the property layouts);
  - in the property layouts, a conflict hunk takes the header line of the element it starts in, since its own lines may be only property lines.

  `history18.py` gained a third way to list one element's history: in the property layouts, the element's lines in a shared file, followed with `git log -L`.
- **2026-12-19. What the property layouts still conflict on.** Samples of the remaining false hunks, at N = 32 with scattered slices, were all whole elements added or removed next to each other in one file:
  - two neighbouring relationships deleted on two branches;
  - a new relationship inserted beside one that another branch deleted.

  In one file, separating elements with blank lines does not stop this. git's diff can shift an inserted or removed block along the identical blank and closing lines around it, so the change touches its neighbour's. Element files keep each element in its own file, so there is no neighbour.
- **2026-12-19. Relate will not open a folder through a codec if it has a top-level `nodes/` folder.** The element layout of SPIKE-018 keeps nodes in `nodes/` and relationships in `rels/`. Opening it through SPIKE-017's codec failed with `mixed snapshot codecs: the directory carries snapshot-file evidence`. A one-file folder `nodes/a.gram` failed the same way; `rels/` and any other name opened. Relate takes `nodes/` as the sign of its own snapshot store. For the opening test the element files were written under `n/` and `r/`, as SPIKE-017 did.
- **2026-12-19. Series A to C use readable identifiers.** The scenarios name elements (`ada`, `bob`), so concurrent creations land next to each other in a shared file. With identifiers minted under a writer's prefix, as in the swarm, they land apart (SPIKE-013). The swarm is the better test of creation at scale.

## 5. Findings

Every number is in `results/report19.md`.

### 5.1 The swarm: the format decides, the granularity does not

Merges that conflicted, out of merges, as a tree. Every one of these conflicts was false:

| Layout | Contiguous, N = 1,000 | Contiguous, N = 10,000 | Scattered, N = 32 | Scattered, N = 1,000 | Scattered, N = 10,000 |
| --- | --- | --- | --- | --- | --- |
| `parts` (256, one element per line) | 7 | 227 | 24/31 (233 false hunks) | 26 (288) | 61 (1,028) |
| `parts4096` (one element per line) | 6 | 231 | 24/31 (217) | 26 (277) | 59 (970) |
| `props256` (one property per line) | 0 | 9 | 3/31 (8) | 7 (12) | 15 (47) |
| `props4096` (one property per line) | 0 | 10 | 3/31 (8) | 8 (12) | 15 (47) |
| `elements` | 0 | 0 | 0 | 0 | 0 |

With 10% overlap, every layout caught every real conflict (495 of 495 at N = 1,000, 1,026 of 1,026 at N = 10,000). False hunks beside them at N = 10,000: 206 and 203 with one element per line, 10 and 12 with one property per line, none in element files.

- **One property per line removed about 95% of the false conflicts**: 47 false hunks against about 1,000 at N = 10,000 with scattered work, and none at N = 1,000 with contiguous work.
- **16 times more files changed nothing.** 4,096 partitions gave the same false conflicts as 256, in both formats. Neighbours on the same file are neighbours on the same lines either way.
- **What remains is structural.** The remaining hunks were whole elements added or removed next to each other (section 4). Element files have none, because each element is its own file.
- **Every final graph was right**, in all 40 runs.
- **Merging cost the same**, about 70 ms a merge and 12 to 14 minutes for 10,000 branches, in every layout.
- **Smaller files store scattered work more cheaply.** After the 10,000 branches were written with scattered slices, the objects held 11 MB with 4,096 partitions, 55 MB with 256, and 18 MB with element files. Each agent's commit rewrites only the files it touches, and smaller files cost less to rewrite.

### 5.2 Series A to C

| Layout | Clean and correct, of 16 | False conflicts |
| --- | --- | --- |
| One file, one element per line (SPIKE-011) | 5 | 11 |
| Partition files, one element per line (2, 4, 16 files) | 4, 6, 7 | A2, A3 and A11 (two edits to one element), creations, neighbours |
| One file, one property per line (SPIKE-011) | 11 | A4, A5, A6, A11, C1 |
| Partition files, one property per line (2, 4, 16 files) | 9, 9, 11 | creations (A4, A5, A6, A9), A11, and with 2 or 4 files C1, C2 |
| One file per element, one property per line (SPIKE-011) | 15 | A11 |

- **In the property format, the remaining false conflicts are concurrent creations, and A11.** The scenarios' readable identifiers place new elements side by side. Element files avoid this, and so would identifiers minted under a writer's prefix (SPIKE-013).
- **A11** (one branch removes a property, the other sets the next one) conflicts in element files too.
- **Real conflicts missed** without the strict check: B3 and C3 in every layout, and B5 in the property format, as in element files (SPIKE-012).

### 5.3 Opening for a query

| Layout | Files | Lines | Open |
| --- | --- | --- | --- |
| `parts` | 256 | 100,000 | 1.17 s |
| `props256` | 256 | 799,488 | 1.19 s |
| `parts4096` | 4,096 | 100,000 | 1.29 s |
| `props4096` | 4,096 | 791,808 | 1.30 s |
| `elements` | 100,000 | 600,000 | 2.75 s |

- **The property format costs nothing to read.** gram-frame read either format in 0.9 s as one text, and in about 0.1 s with one file per thread.
- **The file count is what costs.** 4,096 files added 0.13 s to an open; 100,000 files added 1.6 s, almost all of it walking the folder.

### 5.4 History

| Layout | Commit | Packed, after 1,000 commits | Unpacked | Thin pack of the commits | `git log -p` |
| --- | --- | --- | --- | --- | --- |
| `parts` | 44 ms | 2.1 MB | 35 MB | 1.31 MB | 0.2 s |
| `props256` | 44 ms | 2.2 MB | 37 MB | 1.46 MB | 0.34 s |
| `parts4096` | 53 ms | 3.4 MB | 13 MB | 1.16 MB | 0.08 s |
| `props4096` | 54 ms | 3.4 MB | 13 MB | 1.17 MB | 0.1 s |
| `elements` | 154 ms | 14.3 MB | 45 MB | 1.85 MB | 0.1 s |

One element's history took 0.03 to 0.04 s in every layout. In the property layouts it is listed with `git log -L`, following the element's lines in its file.

### 5.5 Line tools

The property format gives up what one element per line gives:
- `grep` for an identifier returned no whole element in 10 tries;
- about one in twelve pieces of `split -l 5` parsed;
- the files hold eight times as many lines.

Element files give these up too, but there the file is the element, so `ls`, `cat`, `mv` and `grep -l` work on whole elements. In a partition file of property lines, neither the line nor the file is the element.

### 5.6 Scores

| Rubric row | `parts`, `parts4096` | `props256`, `props4096` | `elements` | Why |
| --- | --- | --- | --- | --- |
| R1 False conflicts | 1 | 2 | 3 | The property format kept about 5% of the false conflicts of one element per line; element files none. With minted identifiers under a writer's prefix, creations land apart. |
| R4 Line tools | 3 | 1 | 2 | In partition files of property lines, neither a line nor a file is an element. |
| R10 Parallel agents | 2 | 2 | 3 | 10,000 branches in 12 to 14 minutes in every layout. 15 merges of 9,999 conflicted falsely in the property format with scattered work, against about 60 with one element per line and none with element files. |
| R11 Query from files | 2 | 2 | 1 | 1.2 to 1.3 s per open, against 2.75 s for 100,000 files. |
| R13 Size in git | 3 | 3 | 2 | Packed, partition files take a quarter of the space of element files or less (2.1 to 3.4 MB against 14.3 MB), and commit three times as fast. |

## 6. Conclusion

**The fork between element files and partition files was two choices in one.** The granularity barely matters, from 256 files to 4,096:
- the same false conflicts;
- 0.1 s more to open;
- the same size packed;
- smaller files store scattered work more cheaply.

The format matters:
- One property per line, in partition files, gives most of what element files give in merging: 47 false hunks against about 1,000 for one element per line, at 10,000 branches.
- It keeps what partition files give in querying (1.2 to 1.3 s, against 2.75 s) and in size (a quarter of the packed size of element files or less; commits three times as fast).
- What it gives up is line tools, more completely than element files do: neither a line nor a file is an element.

**So the layout can be one rule with a setting:**
- files named by a prefix of the identifier, one property per line, sorted keys;
- the setting is the number of prefixes, from a few hundred to one per element. At the largest setting the rule gives element files: no false conflict at all, at the cost of opening and size.

**The one-element-per-line stream file stays the form for line tools and exchange**, produced by a joiner. Line tools then work on a stream, not on the committed files.

**The choice left for an ADR** is the default for the setting. On these measurements, a few thousand partitions at 100,000 elements, a dozen elements to a file, costs nothing measurable over 256. It also stores scattered work more cheaply, and leaves the structural conflicts as the remaining false ones.

**Requests and follow-ups this adds** (recorded in the note's section 4.12):
- Relate:
  - **Do not take a folder opened through a codec for a snapshot store** because it has a top-level `nodes/` folder; or document the reserved names. *Measured: SPIKE-019, section 4.*
- relate-gram:
  - **A layout rule with a granularity setting**: files by identifier prefix, one property per line, sorted keys. Its limit is one file per element, and a joiner turns it into the one-element-per-line stream file. *Measured: SPIKE-019.*
  - **Avoid `nodes/` as a top-level folder name** in any layout Relate may open. *Measured: SPIKE-019.*
- gram notation: none.

Text for RFC-009 when it is next revised:

> Measured at 100,000 elements (SPIKE-019): in files named by identifier prefix, one property per line removed about 95% of the false conflicts of one element per line, with 10,000 simulated agents on scattered work. Every merged graph was right, and the files still opened in 1.2 to 1.3 s, against 2.75 s for one file per element. The number of files, from 256 to 4,096, changed neither. The remaining false conflicts were whole elements added or removed side by side, which only one file per element avoids. The layout can be one rule (files by identifier prefix, one property per line) with the number of prefixes as a setting whose limit is one file per element. Line tools then work on a joined stream file rather than on the committed files.
