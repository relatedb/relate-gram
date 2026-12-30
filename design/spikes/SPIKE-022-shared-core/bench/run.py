"""Run every engine on every case, one process per run; print medians and peak memory."""
import hashlib, json, re, statistics, subprocess, sys, time
from pathlib import Path

from gen import graph

here = Path(__file__).resolve().parent
repo = here.parents[3]
data = here / "data"
data.mkdir(exist_ok=True)
ENGINES = {
    "python pure": [str(repo / ".venv/bin/python"), str(here / "one.py"), "pure"],
    "python core": [str(repo / ".venv/bin/python"), str(here / "one.py"), "core"],
    "node pure": ["node", str(here / "one.mjs"), "pure", str(repo)],
    "node core": ["node", str(here / "one.mjs"), "core", str(repo)],
    "node wasm": ["node", str(here / "one.mjs"), "wasm", str(repo)],
    "rust cli": [str(repo / "target/release/relate-gram"), "merge"],
}


def measure(engine, paths, runs):
    out = []
    for _ in range(runs):
        a = time.perf_counter()
        p = subprocess.run(["/usr/bin/time", "-l", *ENGINES[engine], *paths], capture_output=True, check=True)
        wall = time.perf_counter() - a
        rss = int(re.search(rb"(\d+)\s+maximum resident set size", p.stderr)[1])
        if engine == "rust cli":
            r = {"first": wall, "second": None, "hash": hashlib.sha256(p.stdout).hexdigest()}
        else:
            r = json.loads(p.stdout)
        out.append(r | {"rss": rss})
    mid = lambda k: None if out[0][k] is None else statistics.median(x[k] for x in out)
    return {"first": mid("first"), "second": mid("second"), "rss": mid("rss"), "hash": out[0]["hash"]}


sizes = [int(s) for s in sys.argv[1].split(",")]
runs = int(sys.argv[2])
only = sys.argv[3].split(",") if len(sys.argv) > 3 else []
for size in sizes:
    path = data / f"g{size}.gram"
    path.write_text(graph(size))
    for copies in (1, 2):
        print(f"\n## {size} elements, {copies} input(s), {path.stat().st_size / 1e6:.1f} MB each", flush=True)
        hashes = {}
        for engine in [e for e in ENGINES if not only or e in only]:
            try:
                r = measure(engine, [str(path)] * copies, runs)
            except subprocess.CalledProcessError:
                print(f"{engine:12} failed", flush=True)
                continue
            hashes[engine] = r["hash"]
            second = "" if r["second"] is None else f"{r['second']:.3f}"
            print(f"{engine:12} first {r['first']:8.3f} s  second {second:>8}  peak {r['rss'] / 1e6:7.0f} MB", flush=True)
        print("identical output:", len(set(hashes.values())) == 1, {k: v[:8] for k, v in hashes.items()} if len(set(hashes.values())) > 1 else "")
