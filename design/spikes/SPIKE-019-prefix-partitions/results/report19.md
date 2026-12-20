# SPIKE-019 results

100,000 elements; simulated agents; branches merged as a tree. A cell `c/m (f false)` is merges that conflicted out of merges, and conflict hunks with no element set to two values. Every final graph was compared with the expected one; a cell says so only when it was wrong.

## G1, contiguous slices

| Layout | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- |
| parts | 0/31 (0 false) | 7/999 (7 false) | 227/9999 (227 false) |
| props256 | 0/31 (0 false) | 0/999 (0 false) | 9/9999 (9 false) |
| parts4096 | 0/31 (0 false) | 6/999 (6 false) | 231/9999 (231 false) |
| props4096 | 0/31 (0 false) | 0/999 (0 false) | 10/9999 (10 false) |
| elements | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G1, scattered slices

| Layout | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- |
| parts | 24/31 (233 false) | 26/999 (288 false) | 61/9999 (1028 false) |
| props256 | 3/31 (8 false) | 7/999 (12 false) | 15/9999 (47 false) |
| parts4096 | 24/31 (217 false) | 26/999 (277 false) | 59/9999 (970 false) |
| props4096 | 3/31 (8 false) | 8/999 (12 false) | 15/9999 (47 false) |
| elements | 0/31 (0 false) | 0/999 (0 false) | 0/9999 (0 false) |

## G2, 10% overlap, contiguous slices

| Layout | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- |
| parts | — | 57/999 (12 false), 495/495 caught | 267/9999 (206 false), 1026/1026 caught |
| props256 | — | 47/999 (0 false), 495/495 caught | 73/9999 (10 false), 1026/1026 caught |
| parts4096 | — | 56/999 (11 false), 495/495 caught | 265/9999 (203 false), 1026/1026 caught |
| props4096 | — | 48/999 (1 false), 495/495 caught | 75/9999 (12 false), 1026/1026 caught |
| elements | — | 47/999 (0 false), 495/495 caught | 63/9999 (0 false), 1026/1026 caught |

## Cost at N = 10,000 (contiguous, no overlap)

| Layout | git per merge | Wall time | Objects after building the branches, contiguous | the same, scattered |
| --- | --- | --- | --- | --- |
| parts | 71 ms | 13 min | 7.4 MB | 54.6 MB |
| props256 | 71 ms | 12 min | 7.4 MB | 54.4 MB |
| parts4096 | 70 ms | 13 min | 8.6 MB | 11.2 MB |
| props4096 | 71 ms | 12 min | 8.7 MB | 11.3 MB |
| elements | 72 ms | 12 min | 17.8 MB | 17.8 MB |

## Series A to C (two branches, SPIKE-011's harness)

Partition files chosen by a hash of the node's identifier. SPIKE-011's one-file rows: one element per line 5 clean, one property per line (same format) 11; one file per element with property lines 15.

| Layout | Clean and correct (of 16) | False conflicts | Real conflicts missed | grep whole element (of 10) | split -l 5 pieces that parse |
| --- | --- | --- | --- | --- | --- |
| parts-line-2 | 4 | A2, A3, A4, A5, A6, A8, A9, A10, A11, C1, C2, C6 | B3, C3 | 10 | 16 of 16 |
| parts-props-2 | 9 | A4, A5, A6, A9, A11, C1, C2 | B3, B5, C3 | 0 | 8 of 128 |
| parts-line-4 | 6 | A2, A3, A4, A5, A6, A9, A11, C1, C2, C6 | B3, C3 | 10 | 16 of 16 |
| parts-props-4 | 9 | A4, A5, A6, A9, A11, C1, C2 | B3, B5, C3 | 0 | 10 of 127 |
| parts-line-16 | 7 | A2, A3, A4, A5, A6, A9, A11, C2, C6 | B3, C3 | 10 | 16 of 16 |
| parts-props-16 | 11 | A4, A5, A6, A9, A11 | B3, B5, C3 | 0 | 9 of 122 |

## Opening 100,000 elements through SPIKE-017's codec (median of 5, no sidecar)

| Layout | Files | MB | Lines | Open | Reading files | gram-frame, as one text | gram-frame, one file per thread |
| --- | --- | --- | --- | --- | --- | --- | --- |
| parts | 256 | 6.13 | 100,000 | 1.17 s | 14 ms | 0.88 s | 102 ms |
| props256 | 256 | 7.33 | 799,488 | 1.19 s | 14 ms | 0.90 s | 103 ms |
| parts4096 | 4,096 | 6.13 | 100,000 | 1.29 s | 157 ms | 0.91 s | 94 ms |
| props4096 | 4,096 | 7.32 | 791,808 | 1.30 s | 160 ms | 0.92 s | 104 ms |
| elements | 100,000 | 7.13 | 600,000 | 2.75 s | 4105 ms | 0.91 s | 135 ms |

## 1,000 commits of five property edits (every layout run again here, one after another, on a quiet machine)

| Layout | Commit | Objects, base | Before `gc` | After `gc --aggressive` | Thin pack of the 1,000 commits | `git log -p` | History of one element |
| --- | --- | --- | --- | --- | --- | --- | --- |
| parts | 44 ms | 1.2 MB | 34.9 MB | 2.1 MB | 1.31 MB | 0.2 s | 0.03 s (101 commits) |
| props256 | 44 ms | 1.3 MB | 36.6 MB | 2.2 MB | 1.46 MB | 0.34 s | 0.04 s (101 commits) |
| parts4096 | 53 ms | 2.0 MB | 12.9 MB | 3.4 MB | 1.16 MB | 0.08 s | 0.03 s (101 commits) |
| props4096 | 54 ms | 2.1 MB | 13.1 MB | 3.4 MB | 1.17 MB | 0.1 s | 0.03 s (101 commits) |
| elements | 154 ms | 12.8 MB | 45.4 MB | 14.3 MB | 1.85 MB | 0.1 s | 0.03 s (101 commits) |
