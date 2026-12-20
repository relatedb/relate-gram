#!/usr/bin/env python3
"""SPIKE-019: open each layout of the 100,000-element graph through SPIKE-017's folder codec.

usage: open19.py WORK [REPEATS]

Writes the base graph in each layout of run19.py, then runs `gramcodec open` (no sidecar: Relate's
state is removed before each open) and `gramcodec decode`, REPEATS times each, and writes the medians
to results/open19.json. gramcodec is built from SPIKE-017's tool (`cargo build --release` there puts
it in the repository's target/release).
"""
import json
import os
import shutil
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
import run19  # noqa: E402,F401  (installs the layouts into run18)
from run19 import run18  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "../../../.."))
TOOL = os.path.join(ROOT, "target/release/gramcodec")
LAYOUTS = ("parts", "props256", "parts4096", "props4096", "elements")
Q = ["MATCH (n) RETURN count(n)", "MATCH ()-[r]->() RETURN count(r)"]


def tool(*args):
    r = subprocess.run([TOOL, *args], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"gramcodec {args[:2]}: {r.stderr[-500:]}")
    return json.loads(r.stdout)


def main():
    work = sys.argv[1]
    reps = int(sys.argv[2]) if len(sys.argv) > 2 else 5
    only = sys.argv[3].split(",") if len(sys.argv) > 3 else LAYOUTS
    path = os.path.join(HERE, "..", "results", "open19.json")
    prev = json.load(open(path)) if os.path.exists(path) else {}
    els = run18.base_graph()
    out = dict(prev)
    for name in only:
        layout = run18.Layout(name)
        files = run18.Files(layout, els)
        d = os.path.join(work, name)
        shutil.rmtree(d, ignore_errors=True)
        nbytes = 0
        for p in files.keys:
            # Relate takes top-level `nodes/` and `rels/` folders for its own snapshot store and
            # refuses to open them through a codec (section 4), so element files go under n/ and r/.
            fp = os.path.join(d, p.replace("nodes/", "n/", 1).replace("rels/", "r/", 1))
            os.makedirs(os.path.dirname(fp), exist_ok=True)
            text = files.base_text(p)
            nbytes += len(text.encode())
            open(fp, "w").write(text)
        opens, decodes = [], []
        for _ in range(reps):
            for e in os.listdir(d):
                if e.startswith(".relate"):
                    p = os.path.join(d, e)
                    shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
            opens.append(tool("open", d, *Q))
            decodes.append(tool("decode", d))
        med = lambda rows, k: round(statistics.median(r[k] for r in rows), 1)  # noqa: E731
        out[name] = {
            "files": len(files.keys), "mb": round(nbytes / 1e6, 2),
            "lines": sum(files.base_text(p).count("\n") for p in files.keys),
            "open_ms": med(opens, "open_ms"),
            "answers": [opens[0]["q0"], opens[0]["q1"]],
            "read_ms": med(decodes, "read_ms"), "decode_ms": med(decodes, "decode_ms"),
            "lower_only_ms": med(decodes, "lower_only_ms"),
            "lower_per_file_parallel_ms": med(decodes, "lower_per_file_parallel_ms"),
        }
        print(name, out[name], flush=True)
        shutil.rmtree(d, ignore_errors=True)
        json.dump(out, open(path, "w"), indent=1)


if __name__ == "__main__":
    main()
