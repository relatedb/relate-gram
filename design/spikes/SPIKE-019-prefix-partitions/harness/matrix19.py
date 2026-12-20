"""Run SPIKE-019's swarm matrix, several runs at a time, into results/run19.jsonl.

usage: matrix19.py WORK [WORKERS]

Every layout of run19.py, merged as a tree, for N = 32, 1,000 and 10,000, with contiguous and scattered
slices, and with 10% overlap (contiguous) at N = 1,000 and 10,000. `parts` and `elements` repeat
SPIKE-018's runs so that times are taken under the same load. A configuration already in the results
file is skipped.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "results", "run19.jsonl")
work = sys.argv[1]
workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8
LAYOUTS = ("parts", "props256", "parts4096", "props4096", "elements")

runs = []
for layout in LAYOUTS:
    for n in (32, 1000, 10000):
        for slicing in ("contiguous", "scattered"):
            runs.append((layout, n, slicing, 0.0, "tree"))
    for n in (1000, 10000):
        runs.append((layout, n, "contiguous", 0.1, "tree"))

done = set()
if os.path.exists(OUT):
    for line in open(OUT):
        d = json.loads(line)
        done.add((d["layout"], d["n"], d["slicing"], d["overlap"], d["order"]))
todo = sorted((r for r in runs if r not in done), key=lambda r: -r[1])
print(f"{len(todo)} of {len(runs)} runs to do", file=sys.stderr)


def one(r):
    layout, n, slicing, overlap, order = r
    p = subprocess.run([sys.executable, os.path.join(HERE, "run19.py"), work, "--layout", layout,
                        "--n", str(n), "--slicing", slicing, "--overlap", str(overlap),
                        "--order", order, "--out", OUT], capture_output=True, text=True)
    print(("ok  " if p.returncode == 0 else "FAIL") + f" {r} {p.stderr.strip()[-300:]}", file=sys.stderr, flush=True)


os.makedirs(os.path.dirname(OUT), exist_ok=True)
with ThreadPoolExecutor(workers) as ex:
    list(ex.map(one, todo))
