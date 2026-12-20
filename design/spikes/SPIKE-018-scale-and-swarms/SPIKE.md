---
id: SPIKE-018
title: Scale and Swarms - Many Agents Merging into One Graph
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-018: Scale and Swarms: Many Agents Merging into One Graph

## 1. Question

Agents change how a graph in git is edited. A swarm divides the work among many agents, each on its own branch, and merges their branches back together. The design note's survey (its section 3.5) set three sizes for "many": 32 agents (common today), 1,000 (the documented frontier) and 10,000 (a stress test, about a year out by the trend). The earlier spikes compared layouts on two branches at a time. This one asks whether their results hold when thousands of branches meet, and what the files cost in git over a long history.

It runs the note's scenario series G, on a graph of 100,000 elements:
- **G1.** N agents each change a disjoint slice of the graph on their own branch. The branches are merged one after another and as a tree, for N = 2, 32, 1,000 and 10,000. Measured: conflicts, and merge time, as N grows.
- **G2.** The same, with slices overlapping by 1% and 10%. Measured: conflicts, and whether they are all real.
- **G3.** The time to load for a query, and to reflect a change to one file. SPIKE-017 measured this; this spike only collects it.
- **G4.** 1,000 commits of small edits. Measured: repository size and `git log -p` time.

Rubric rows: R10 (parallel agents), R11 (query from files) and R13 (size in git), with R1 (false conflicts) and R2 (silent damage) along the way. The candidates are the layouts the earlier spikes left standing.

## 2. Method

**The graph.** 50,000 nodes `(p000123:Person {age: 22, city: Oslo, n: 123, name: "Ada 123"})` and 50,000 relationships, one from each node, `(p000123)-[r000123_0:KNOWS {since: 2003}]->(p041577)`. Relationship identifiers start with their source node's number, so a node and its relationship sort into the same region.

**Five layouts**, all gram that `cat` joins:

| Layout | What it is | From |
| --- | --- | --- |
| `line` | one file, one element per line, nodes then relationships, by identifier | SPIKE-011 |
| `line-driver` | the same, merged with the gram merge driver | SPIKE-014 |
| `parts` | 256 partition files by identifier prefix (about 196 nodes and their relationships each), one element per line | SPIKE-013 |
| `parts-driver` | the same, with the driver | SPIKE-013, SPIKE-014 |
| `elements` | one file per element in 256 fan-out directories; one property per line, keys sorted, a blank line between properties | SPIKE-011, SPIKE-012 |

Owned graphs with proposals (SPIKE-015) are not run separately. With contiguous slices, each agent writes only its own region, which is what a partition file owned by one writer gives; their proposals would add steps, not conflicts.

**The swarm** (`harness/run18.py`). The agents are simulated. Each is a list of random edits generated from a fixed seed, written as one commit on its own branch; no model takes part. The spike therefore measures the files and git under N parallel branches. It does not measure how real agents divide work, choose identifiers or resolve conflicts. A conflict is resolved by the harness, which knows the right answer. The nodes are divided into N slices, either *contiguous* (ranges of identifiers, as a planner would hand out partitions) or *scattered* (random, as work arrives). Each agent edits a tenth of its slice, at least one element:
- 60% set a node's `age`;
- 15% set a relationship's `since`;
- 15% create a node and a relationship from a node of the slice, with identifiers under that node's (`p012300_a17_1`, `r012300_a17_1`): SPIKE-013's hierarchical prefixes, so new elements sort into the agent's own region;
- 10% delete a relationship.

That is about 5,800 edits for N up to 1,000, and 10,000 for N = 10,000. For G2, each agent also edits a share of other agents' nodes: half set the same property to another value (a real conflict), half set `city`, a different property (independent, so a clean merge is right).

**Branches and merges.** Each agent's edits are one commit on its own branch from the base. All branches are written in one `git fast-import` stream. They are merged with `git merge-tree --write-tree`, which merges commits without a checkout (git's `ort` strategy, as `git merge` uses), so 10,000 merges stay practical:
- *one after another*: main absorbs agent 1, then 2, and so on;
- *as a tree*: pairs, then pairs of pairs, in a balanced tree.

A conflicted merge is resolved as a careful agent would: each conflicted file is replaced by its correct content for the branches merged so far, with the later agent winning a real conflict. Each conflict hunk is classed *real* if it holds an element that the two sides set the same property of to different values, and *false* otherwise. At the end the merged files are read back and compared, element by element, with the expected graph, allowing either value where two agents really conflicted. Up to 8 runs go at once (`harness/matrix18.py`), each in its own repository. `harness/report18.py` writes `results/report18.md`.

**History** (`harness/history18.py`, G4). Each layout starts from the base, packed with `git gc --aggressive`, in a working tree. 1,000 commits each set one property on five random nodes, with ordinary `git add` and `git commit`. Measured: time per commit; the object store before and after `git gc --aggressive`; the thin pack of the 1,000 commits against the base (what a clone that has the base fetches); `git log -p` over the 1,000 commits; and the history of one element, edited in every tenth commit.

Times are wall-clock on an 18-core Apple-silicon laptop with git 2.54, while other runs shared the machine.

## 3. Time-box

One day, mostly machine time.

## 4. Notes

- **2026-12-19. Merging without a checkout.** A checkout of 100,000 files for each of 10,000 merges is impractical, so the harness uses `git merge-tree --write-tree`, git's own merge on commits. A probe showed that it runs a custom merge driver named in `.gitattributes` in a repository with a working tree, and ignores it in a bare repository, which is how a hosting service merges. The driver runs here because each repository has a working tree holding only `.gitattributes`.
- **2026-12-19. Packing during long runs.** In the one-file layouts every merge writes a new 6 MB file. The harness packs loose objects (`git repack -d`) whenever they pass 1 GB, so that 10,000 merges fit on disk. The time is reported apart (`repack_s`).
- **2026-12-19. Size after `gc` is noisy.** In the element layout, packing 1,000 more commits with `gc --aggressive` gave a smaller object store than the base alone (git chose better deltas between element files). Growth is measured instead as the thin pack of the new commits against the base.
- **2026-12-19. What resolution hides.** In the one-file layouts a conflict is resolved by rewriting the whole file to its correct content, which would also repair any silent damage from earlier clean merges in that file. The final comparison only checks the end state. Earlier spikes found silent damage only in scenarios that series G does not include (a deleted node against a new reference, a rename against an old name).
- **2026-12-19. Counting caught conflicts.** The first matrix counted a real conflict as caught only if it was the first real element in its hunk, so large hunks in the one-file layouts showed 490 of 495 caught at N = 1,000. Fixed in `run18.py` (every real element in a hunk is counted), and the G2 runs for `line` and `parts` were run again. All real conflicts were caught. The three G2 runs at N = 10,000 one after another had started before the fix and would have taken another hour, so they were stopped; G2 at N = 10,000 was run as a tree instead, after the fix.
- **2026-12-19. git's automatic maintenance corrupted repositories.** The G4 histories in the partition layout failed with `Error building trees` and `bad tree object`. git 2.54 runs maintenance after `git commit`, detached in the background, and its geometric repack starts at 100 loose objects; `gc.auto=0` does not turn it off. Racing with commits made one every 100 ms, it removed objects the next commit still needed. `harness/race18.sh` ran 300 such commits six times each way (`results/race18.txt`):
  - default settings: 5 of 6 repositories broken (a missing tree or a missing commit; twice the commit itself failed);
  - `maintenance.auto=false`: 0 of 3;
  - `maintenance.autoDetach=false` (maintenance in the foreground): 0 of 3.

  The class of race is known: concurrent repacks and writes were reported on the git mailing list in 2022 (https://lore.kernel.org/all/20220613203145.wbpi2m3ys3hchw6c@meerkat.local/), and Gerrit's documentation warns against repacking a repository while it is written (https://gerrit.googlesource.com/gerrit/+/3095d91e172da32cd64571b2e5e6d9def696ea3e/Documentation/repository-maintenance.txt). No report specific to 2.54 was found. The G4 histories were run again with automatic maintenance off. The swarm runs use only plumbing commands, which do not start maintenance.
- **2026-12-19. Why merges one after another slowed down.** At N = 10,000, a merge one after another took about 800 ms in every layout, against 50 to 180 ms in a tree. `harness/probe18.py` built a main line of D merges with one-line files and timed one more merge (`results/probe18.md`). Packed, the merge took 65 ms at D = 10,000, and 28 ms with a commit-graph file. With every object loose, as the swarm leaves its merge commits, it took 1.8 s. The harness repacked only the one-file layouts (over 1 GB of loose objects), so the slowdown measures an unmaintained repository, not the layouts.

## 5. Findings

Every number is in `results/report18.md`; the rows here are the ones the conclusion rests on.

### 5.1 Correctness

**Every final graph was right.** In all 86 runs (73 from the matrix, and 13 G2 runs made after the counting fix, section 4), the merged files, read back, gave the expected graph: no missing, extra or duplicated element, no wrong value. Series G has no deletion against a new reference and no rename, the scenarios where earlier spikes found silent damage, so this says that git's merges of independent edits at scale stay correct; it does not extend SPIKE-012's results.

**Every real conflict was caught**, in every layout, at every N: 495 of 495 at N = 1,000 with 10% overlap, and 1,026 of 1,026 at N = 10,000 (as a tree). Setting a different property of the same node (`city` against `age`) merged cleanly in the driver and element layouts, and conflicted in the line layouts when the two edits were on one line.

### 5.2 G1: false conflicts as N grows

Merges that conflicted, out of merges, one after another; every one of these conflicts was false:

| Layout | Slices | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| line | contiguous | 0/31 | 5/999 | 227/9,999 |
| line | scattered | 29/31 | 257/999 | 1,050/9,999 |
| parts | contiguous | 0/31 | 7/999 | 227/9,999 |
| parts | scattered | 29/31 | 257/999 | 1,044/9,999 |
| line-driver, parts-driver | both | 0/31 | 0/999 | not run |
| elements | both | 0/31 | 0/999 | 0/9,999 |

- **Element files never conflicted**, at any N, with either kind of slice, in either merge order.
- **The merge driver removed every false conflict** in the line and partition layouts, up to N = 1,000.
- **In the line layouts, contiguous slices conflict only at their boundaries.** git's line merge treats changes to adjacent lines as one conflict. At N = 10,000 a slice is five nodes, so two neighbours' edits are often on adjacent lines: 2% of merges.
- **Scattered slices make one-element-per-line files conflict at every scale**: 29 of 31 merges at N = 32, a quarter at N = 1,000. Partition files did no better than one file here, because a scattered slice touches every partition.
- **Merging as a tree did not remove false conflicts; it gathered them.** With scattered slices at N = 1,000, 26 merges conflicted instead of 257, with the same number of false hunks (289 against 294). The conflicts meet in fewer, larger merges near the root.

### 5.3 G2: overlapping slices

| Layout | N = 32, 10% | N = 1,000, 10% | N = 10,000, 10% (tree) |
| --- | --- | --- | --- |
| line | 273/273 caught, 276 false hunks | 495/495 caught, 10 false hunks | 1,026/1,026 caught, 204 false hunks |
| parts | 273/273 caught, 276 false hunks | 495/495 caught, 12 false hunks | 1,026/1,026 caught, 206 false hunks |
| line-driver | 273/273 caught, 0 false hunks | 495/495 caught, 0 false hunks | not run |
| elements | 273/273 caught, 0 false hunks | 495/495 caught, 0 false hunks | 1,026/1,026 caught, 0 false hunks |

The line layouts put the compatible `city` edit and the other edits near it into the real conflict's hunk, and conflict on adjacent lines besides. The driver and element files reported exactly the real conflicts.

### 5.4 Merge cost

| Layout | git per merge, N = 1,000 | git per merge, N = 10,000, as a tree | Wall time, N = 10,000, as a tree | Objects after building the branches, N = 10,000 |
| --- | --- | --- | --- | --- |
| line | 226 ms | 181 ms | 41 min | 208 MB |
| line-driver | 2,442 ms | not run | | |
| parts | 123 ms | 65 ms | 12 min | 7 MB (contiguous), 55 MB (scattered) |
| parts-driver | 217 ms | not run | | |
| elements | 129 ms | 75 ms | 11 to 13 min | 18 MB |

- **10,000 branches merged into 100,000 elements in about 12 minutes** as a tree, in partition and element files, on one laptop. The same merges one after another took over two hours, from loose objects (section 4), not from the files.
- **One file costs more at every step.** Every agent's branch and every merge writes a new 6 MB file: 6.5 minutes to write the 10,000 branches, 4 minutes of repacking, and 12.5 GB of loose objects in a run one after another before they were packed.
- **The driver is too slow on one file.** The SPIKE-014 driver, in Python, reads three 6 MB versions per merge: 2.4 s a merge, about 7 hours for 10,000. On partition files it costs about 100 ms a merge over plain git when each branch edits one contiguous slice. With scattered edits it took 22.8 s a merge at N = 2, 9.7 s at N = 32 and 0.6 s at N = 1,000, because git runs the driver once for every file both sides changed. A driver in Rust on relate-gram's reader would be faster; this one was not built for speed.
- **A hosting service does not run a merge driver.** `git merge-tree` ignores a driver in a bare repository (section 4), and the merge buttons of hosting services work on bare repositories. A swarm that relies on the driver must merge in a clone, an integrator's or each agent's.

### 5.5 G3: querying (from SPIKE-017)

An open of 100,000 elements took 1.2 s from one file or from 64 partition files, and 3.2 s from one file per element. A change to one file costs a full open. Reading partition files in parallel cut the reading of gram ninefold.

### 5.6 G4: size in git over 1,000 commits

| Layout | Commit | Objects, base | Before `gc` | After `gc --aggressive` | Thin pack of the 1,000 commits | `git log -p` | History of one element |
| --- | --- | --- | --- | --- | --- | --- | --- |
| line | 170 ms | 1.0 MB | 1,301 MB | 2.8 MB | 1.6 MB | 15.8 s | 15.7 s |
| parts | 102 ms | 1.2 MB | 35 MB | 2.1 MB | 1.3 MB | 0.3 s | 0.05 s |
| elements | 219 ms | 12.8 MB | 45 MB | 14.3 MB | 1.9 MB | 0.16 s | 0.04 s |

- **Packed, every layout grows by under 2 KB a commit** for five property edits, and fetching the 1,000 commits costs 1.3 to 1.9 MB.
- **Unpacked, one file grows by 1.3 MB a commit**, so a repository that is not maintained fills a disk, and `git log -p` must diff 6 MB files: 16 s for 1,000 commits, and as long for the history of one element.
- **Element files cost ten times the objects of the base** (100,000 small files and 256 directories), and commit a little slower. Partition files are the smallest and fastest in every column.

### 5.7 Scores

| Rubric row | line | line-driver | parts | parts-driver | elements | Why |
| --- | --- | --- | --- | --- | --- | --- |
| R10 Parallel agents | 1 | 1 | 2 | 2 | 3 | Elements merge 10,000 branches with plain git, no conflict, in 12 minutes. Partition files do so when work is handed out by partition (a convention), and with the driver (tooling) without it. One file costs 6 MB a merge, and its driver 2.4 s. |
| R1 False conflicts, at scale | 1 | 2 | 1 | 2 | 3 | Line layouts conflict falsely at slice boundaries and on scattered work at every N; the drivers and element files never did. |
| R2 Silent damage, at scale | 3 | 3 | 3 | 3 | 3 | No wrong graph in any run; series G has none of the scenarios that caused damage in earlier spikes. |
| R11 Query from files | 2 | 2 | 2 | 2 | 1 | From SPIKE-017: 1.2 s per open, 3.2 s for element files. |
| R13 Size in git | 1 | 1 | 3 | 3 | 2 | Partition files are smallest everywhere. Element files cost ten times the objects. One file needs packing to stay usable and still takes 16 s for one element's history. |

## 6. Conclusion

**Gram files in git hold up at swarm scale, if the layout is not one file.** 10,000 simulated agents, each on its own branch, merged into a graph of 100,000 elements in about 12 minutes as a tree, with every real conflict caught and every final graph right. Both candidates that pass are made of many files:
- **Element files** need no tooling and no convention: no false conflict at any N, with any division of work. They cost querying (3.2 s against 1.2 s per open) and ten times the objects.
- **Partition files** are the smallest and fastest to query, and conflict falsely only where work cuts across partitions. They need either work handed out by partition or the merge driver, which removed every false conflict.

One file fails at scale on cost rather than correctness: 6 MB per branch and per merge, a 2.4 s driver, 16 s for one element's history. That weighs against the single stream file as the form a swarm commits, and keeps it as a form for exchange (`cat` of the files).

**Merging as a tree** is how a swarm should combine branches. It is ten times faster here, and it gathers false conflicts into fewer merges. It does not remove them.

**The repository that integrates a swarm needs maintenance, and git's default maintenance is unsafe for it.** Without packing and a commit-graph, merges slowed from 65 ms to 1.8 s at a depth of 10,000. With git's default automatic maintenance, five of six repositories committing every 100 ms were corrupted. Maintenance should run in the foreground (`maintenance.autoDetach=false`) or on a schedule between bursts, followed by `git fsck`.

**The merge driver cannot run on a hosting service's merge**, so it is an upgrade for clones that merge, not for pull requests merged on the service.

**The agents were simulated.** The spike measured the files and git; it says nothing about how real agents divide work or resolve the conflicts they meet.

**Requests and follow-ups this adds** (recorded in the note's section 4.12):
- relate-gram:
  - **Guidance for swarms**: commit partition or element files rather than one file; merge as a tree; turn off detached automatic maintenance (`maintenance.autoDetach=false` or `maintenance.auto=false`) where agents commit quickly, pack and write a commit-graph between bursts, and run `git fsck` in CI. *Measured: SPIKE-018.*
  - **A merge driver fast enough for swarms**, in Rust on relate-gram's reader, if the driver is chosen: the Python driver cost 2.4 s per merge on one file. *Measured: SPIKE-018.*
  - **Say that a hosting service's merge ignores the driver**, wherever the driver is documented. *Measured: SPIKE-018, section 4.*
- Relate: none.
- gram notation: none.

Text for RFC-009 when it is next revised:

> Measured at 100,000 elements (SPIKE-018), with simulated agents: 10,000 branches, each changing a slice of the graph, merged as a tree in about 12 minutes in partition or element files, and every merged graph was right. Element files never conflicted falsely; partition files did only where work crossed partitions, and a merge driver removed those. One file cost 6 MB per branch and merge and 16 s for one element's history, which rules it out as the committed form for swarms. The repository that integrates a swarm must be packed and given a commit-graph, but git's detached automatic maintenance corrupted five of six repositories committing every 100 ms, so it must run in the foreground or between bursts. A hosting service's merge does not run a merge driver.
