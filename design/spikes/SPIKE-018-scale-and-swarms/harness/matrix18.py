"""Run SPIKE-018's matrix of swarm merges, several at a time, into results/run18.jsonl.

usage: matrix18.py WORK [WORKERS]

A configuration already in the results file is skipped, so the matrix can be resumed.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "results", "run18.jsonl")
work = sys.argv[1]
workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8

runs = []
# G1: disjoint slices, every layout, every N, both slicings, both merge orders.
for n in (2, 32, 1000, 10000):
    for layout in ("line", "parts", "elements"):
        for slicing in ("contiguous", "scattered"):
            for order in ("sequential", "tree"):
                runs.append((layout, n, slicing, 0.0, order))
# G1 with the merge driver (1.5 s a merge of the one file: N = 10,000 is extrapolated).
for n in (2, 32, 1000):
    for layout in ("line-driver", "parts-driver"):
        for slicing in ("contiguous", "scattered"):
            runs.append((layout, n, slicing, 0.0, "sequential"))
            if n == 32:
                runs.append((layout, n, slicing, 0.0, "tree"))
# G2: slices overlapping by 1% and 10%.
for overlap in (0.01, 0.1):
    for n in (32, 1000):
        for layout in ("line", "line-driver", "parts", "elements"):
            runs.append((layout, n, "contiguous", overlap, "sequential"))
for layout in ("line", "parts", "elements"):
    runs.append((layout, 10000, "contiguous", 0.1, "sequential"))
    runs.append((layout, 1000, "contiguous", 0.1, "tree"))

done = set()
if os.path.exists(OUT):
    for line in open(OUT):
        d = json.loads(line)
        done.add((d["layout"], d["n"], d["slicing"], d["overlap"], d["order"]))
todo = [r for r in runs if r not in done]
# Longest first: by N, and the driver's one-file merges are the slowest per merge.
todo.sort(key=lambda r: -(r[1] * (10 if r[0] == "line-driver" else 1)))
print(f"{len(todo)} of {len(runs)} runs to do", file=sys.stderr)


def one(r):
    layout, n, slicing, overlap, order = r
    p = subprocess.run([sys.executable, os.path.join(HERE, "run18.py"), work, "--layout", layout,
                        "--n", str(n), "--slicing", slicing, "--overlap", str(overlap),
                        "--order", order, "--out", OUT], capture_output=True, text=True)
    print(("ok  " if p.returncode == 0 else "FAIL") + f" {r} {p.stderr.strip()[-300:]}", file=sys.stderr, flush=True)


os.makedirs(os.path.dirname(OUT), exist_ok=True)
with ThreadPoolExecutor(workers) as ex:
    list(ex.map(one, todo))
