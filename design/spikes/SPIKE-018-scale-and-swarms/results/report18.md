# SPIKE-018 results

100,000 elements (50,000 nodes, 50,000 relationships). Each agent edits a tenth of its slice, at least one element. A cell `c/m (f false)` is merges that conflicted out of merges, and how many conflict hunks were false (no element in the hunk set to two values). Every final graph was compared with the expected one; a cell says so only when it was wrong.

## G1, contiguous slices, merged one after another

| Layout | N = 2 | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| line | 0/1 (0 false) | 0/31 (0 false) | 5/999 (5 false) | 227/9999 (227 false) |
| line-driver | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | — |
| parts | 0/1 (0 false) | 0/31 (0 false) | 7/999 (7 false) | 227/9999 (227 false) |
| parts-driver | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | — |
| elements | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G1, scattered slices, merged one after another

| Layout | N = 2 | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| line | 1/1 (136 false) | 29/31 (233 false) | 257/999 (294 false) | 1050/9999 (1050 false) |
| line-driver | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | — |
| parts | 1/1 (134 false) | 29/31 (234 false) | 257/999 (294 false) | 1044/9999 (1044 false) |
| parts-driver | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | — |
| elements | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G1, contiguous slices, merged as a tree

| Layout | N = 2 | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| line | 0/1 (0 false) | 0/31 (0 false) | 5/999 (5 false) | 227/9999 (227 false) |
| line-driver | — | 0/31 (0 false) | — | — |
| parts | 0/1 (0 false) | 0/31 (0 false) | 7/999 (7 false) | 227/9999 (227 false) |
| parts-driver | — | 0/31 (0 false) | — | — |
| elements | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G1, scattered slices, merged as a tree

| Layout | N = 2 | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| line | 1/1 (136 false) | 24/31 (232 false) | 26/999 (289 false) | 61/9999 (1034 false) |
| line-driver | — | 0/31 (0 false) | — | — |
| parts | 1/1 (134 false) | 24/31 (233 false) | 26/999 (288 false) | 61/9999 (1028 false) |
| parts-driver | — | 0/31 (0 false) | — | — |
| elements | 0/1 (0 false) | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G2, overlapping slices (contiguous, one after another)

Half the overlapping edits set the same property (a real conflict), half a different one (should merge).

| Layout | Overlap | N = 2 | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- | --- |
| line | 1% | — | 32/32 caught, 26 false hunks | 49/49 caught, 6 false hunks | — |
| line | 10% | — | 273/273 caught, 276 false hunks | 495/495 caught, 10 false hunks | — |
| line-driver | 1% | — | 32/32 caught, 0 false hunks | 49/49 caught, 0 false hunks | — |
| line-driver | 10% | — | 273/273 caught, 0 false hunks | 495/495 caught, 0 false hunks | — |
| parts | 1% | — | 32/32 caught, 26 false hunks | 49/49 caught, 6 false hunks | — |
| parts | 10% | — | 273/273 caught, 276 false hunks | 495/495 caught, 12 false hunks | — |
| elements | 1% | — | 32/32 caught, 0 false hunks | 49/49 caught, 0 false hunks | — |
| elements | 10% | — | 273/273 caught, 0 false hunks | 495/495 caught, 0 false hunks | — |

G2 as a tree: elements N = 1,000: 495/495 caught, 0 false hunks; line N = 1,000: 495/495 caught, 10 false hunks; parts N = 1,000: 495/495 caught, 12 false hunks; parts N = 10,000: 1026/1026 caught, 206 false hunks; elements N = 10,000: 1026/1026 caught, 0 false hunks; line N = 10,000: 1026/1026 caught, 204 false hunks

## Cost of a merge (ms of git per merge, contiguous, one after another, no overlap)

| Layout | N = 2 | N = 32 | N = 1,000 | N = 10,000 | objects after building the branches, N = 1,000 |
| --- | --- | --- | --- | --- | --- |
| line | 164 | 150 | 226 | 862 | 21.2 MB |
| line-driver | 2368 | 2334 | 2442 | — | 21.2 MB |
| parts | 57 | 58 | 123 | 759 | 3.9 MB |
| parts-driver | 166 | 158 | 217 | — | 3.9 MB |
| elements | 600 | 222 | 129 | 768 | 13.8 MB |

The growth with N in sequential runs comes from the history, not the files. Only the one-file layouts were repacked during a run (above 1 GB of loose objects), so the other runs merged against thousands of loose merge commits. `harness/probe18.py` times one merge against a main line of D merges, with one-line files:

| Depth | merge-tree, loose objects | merge-base, no commit-graph | merge-tree, no commit-graph | merge-base, commit-graph | merge-tree, commit-graph |
| --- | --- | --- | --- | --- | --- |
| 100 | 46 ms | 24 ms | 22 ms | 21 ms | 23 ms |
| 1000 | 266 ms | 26 ms | 27 ms | 28 ms | 25 ms |
| 5000 | 1304 ms | 44 ms | 48 ms | 28 ms | 30 ms |
| 10000 | 1772 ms | 53 ms | 65 ms | 21 ms | 28 ms |

Wall time of the N = 10,000 runs (build, merges, resolution): elements contiguous sequential: 129 min; elements contiguous tree: 13 min; elements contiguous tree 10%: 10 min; elements scattered sequential: 127 min; elements scattered tree: 11 min; line contiguous sequential: 155 min; line contiguous tree: 42 min; line contiguous tree 10%: 27 min; line scattered sequential: 159 min; line scattered tree: 41 min; parts contiguous sequential: 127 min; parts contiguous tree: 12 min; parts contiguous tree 10%: 10 min; parts scattered sequential: 130 min; parts scattered tree: 12 min

## G4, 1,000 commits of five property edits

| Layout | Commit | Objects, base | Before `gc` | After `gc --aggressive` | Fetch of the 1,000 commits (thin pack) | `git log -p` | History of one element |
| --- | --- | --- | --- | --- | --- | --- | --- |
| line | 170 ms | 1.0 MB | 1301.3 MB (+1300 KB a commit) | 2.8 MB | 1.64 MB (1.64 KB a commit) | 15.83 s, 3.2 MB | 15.73 s (101 commits) |
| parts | 102 ms | 1.2 MB | 34.9 MB (+34 KB a commit) | 2.1 MB | 1.32 MB (1.32 KB a commit) | 0.3 s, 3.6 MB | 0.05 s (101 commits) |
| elements | 219 ms | 12.8 MB | 45.4 MB (+33 KB a commit) | 14.3 MB | 1.85 MB (1.85 KB a commit) | 0.16 s, 1.3 MB | 0.04 s (101 commits) |
