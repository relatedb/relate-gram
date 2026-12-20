N = 1000 documents, 384 dimensions, F32.

## Merge scenarios

| Layout | F1 | F1t | F2 | F3 | F4 |
| --- | --- | --- | --- | --- | --- |
| line | conflict: 1 file(s), 2000 lines | conflict: 1 file(s), 2000 lines | conflict: 1 file(s), 2000 lines | clean, stale detected (1 stale or mixed, 1 detected) | conflict: 1 file(s), 2010 lines |
| line-bare | conflict: 1 file(s), 2000 lines | conflict: 1 file(s), 2000 lines | conflict: 1 file(s), 2000 lines | clean, stale silent (1 stale or mixed, 0 detected) | conflict: 1 file(s), 2010 lines |
| line+driver | clean, stale detected (10 stale or mixed, 10 detected) | conflict: 1 file(s), 20 lines | conflict: 1 file(s), 2000 lines | clean, stale detected (1 stale or mixed, 1 detected) | clean, stale detected (10 stale or mixed, 10 detected) |
| wrapped | conflict: 1 file(s), 58 lines | conflict: 1 file(s), 98 lines | conflict: 1 file(s), 8704 lines | clean, stale detected (1 stale or mixed, 1 detected) | conflict: 1 file(s), 42 lines |
| element-files | clean, stale detected (10 stale or mixed, 10 detected) | conflict: 10 file(s), 20 lines | conflict: 1000 file(s), 10000 lines | clean, stale detected (1 stale or mixed, 1 detected) | clean, stale detected (10 stale or mixed, 10 detected) |
| vector-graph | clean, stale detected (10 stale or mixed, 10 detected) | conflict: 1 file(s), 2000 lines | conflict: 1 file(s), 2000 lines | clean, stale detected (1 stale or mixed, 1 detected) | conflict: 1 file(s), 2010 lines |
| cache | clean and fresh, 1000 recomputed | clean and fresh, 1000 recomputed | conflict: 1 file(s), 2 lines | clean and fresh, 1 recomputed | clean and fresh, 1010 recomputed |

## Size, diffs and line tools

| Layout | Files | Lines | Bytes | Vector share | Lines over 100 | Pack after base | Pack after one re-embedding | Diff of 10 text edits (lines, bytes) | grep hits per absent 3-letter token | Vectors identical after normalize |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| line | 1 | 1000 | 2,310,659 | 94% | 1000 | 1,584,128 | 3,167,232 | 20, 185,317 | 5.2 | 1000 of 1000 |
| line-bare | 1 | 1000 | 2,275,469 | 95% | 1000 | 1,573,888 | 3,146,752 | 20, 182,489 | 5.2 | 1000 of 1000 |
| line+driver | 1 | 1000 | 2,310,659 | 94% | 1000 | 1,584,128 | 3,167,232 | 20, 185,317 | 5.2 | 1000 of 1000 |
| wrapped | 1 | 4353 | 2,317,365 | 94% | 1000 | 1,584,128 | 3,168,256 | 26, 46,589 | 5.2 | – |
| element-files | 1000 | 13000 | 2,329,659 | 93% | 1000 | 1,831,936 | 5,494,784 | 20, 3,164 | 5.2 | – |
| vector-graph | 2 | 2000 | 2,344,659 | 92% | 1476 | 1,572,864 | 3,125,248 | 20, 8,569 | 5.2 | – |
| cache | 2 | 1001 | 101,544 | 0% | 476 | 20,480 | 20,480 | 20, 8,569 | 0.0 | – |

## At 1536 dimensions

- line: 8,454,659 bytes, pack 6,187,008 after base and 12,374,016 after one re-embedding; grep hits per absent token 20.2.
- cache: 101,545 bytes, pack 20,480 after base and 20,480 after one re-embedding; grep hits per absent token 0.0.
