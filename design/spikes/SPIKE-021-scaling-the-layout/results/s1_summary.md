# S1: open time and peak memory (gramcodec open, Relate 1.7, 18 cores, 64 GB)

| Elements | Files | Gram | Open (median of 3) | Peak RSS | Sidecar (.relate) | Parallel per-file `lower` |
|---|---|---|---|---|---|---|
| 100,000 | 4,096 | 6.7 MB | 1.35 s | 724 MB | 4.2 MB | 0.11 s |
| 1,000,000 | 4,096 | 68 MB | 15.0 s | 6.8 GB | 39 MB | 0.92 s |
| 1,000,000 | 65,536 | 68 MB | 16.3 s | 6.5 GB | n/a | 0.98 s |
| 3,000,000 | 4,096 | 206 MB | 57.9 s (1 run) | 22.5 GB | n/a | not run |
| 10,000,000 | any | 693 MB | not run: projected 75 GB, over the machine's 64 GB | | | |

Per element: 13.5 / 15.0 / 19.3 µs (100k / 1M / 3M), and 7.2 / 6.8 / 7.5 KB of resident memory.
Raw runs: s1_runs.txt, s1_3m.txt.
