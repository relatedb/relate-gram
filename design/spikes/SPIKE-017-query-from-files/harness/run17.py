"""SPIKE-017: Relate querying gram files in place through a folder codec.

usage: run17.py WORK N [REPEATS]

Generates the datasets (gen17.py), then for each layout (one, parts,
elements) runs the steps below in a git repository and writes
results/run17.json. gramcodec is the spike's tool (../tool).
"""
import json
import os
import shutil
import statistics
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "../../../.."))
TOOL = os.path.join(ROOT, "target/release/gramcodec")
work, n = sys.argv[1], int(sys.argv[2])
reps = int(sys.argv[3]) if len(sys.argv) > 3 else 3
GIT = ["git", "-c", "user.name=spike", "-c", "user.email=spike@example.invalid"]

Q = [
    "MATCH (n) RETURN count(n)",
    "MATCH ()-[r]->() RETURN count(r)",
    f"MATCH (a:Person {{n: {n // 2}}})-[:KNOWS]->()-[:KNOWS]->(c) RETURN count(c)",
    "MATCH (p:Person) RETURN p.city AS city, count(*) AS k ORDER BY city",
]


def sh(*cmd, cwd=None, check=True):
    r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if check and r.returncode:
        raise SystemExit(f"{cmd}: {r.stderr}")
    return r


TRANSIENT = []  # (command, seconds until it succeeded, error)


def tool(*args, cwd=None):
    """Run gramcodec. An open that fails with "No such file or directory"
    before the codec is called (seen right after a git commit, SPIKE-017
    section 4) is retried every 0.25 s for up to 10 s and recorded."""
    first = time.perf_counter()
    while True:
        t = time.perf_counter()
        r = sh(TOOL, *args, cwd=cwd, check=False)
        wall = (time.perf_counter() - t) * 1000
        if r.returncode and "No such file" in r.stderr and time.perf_counter() - first < 10:
            time.sleep(0.25)
            continue
        break
    waited = t - first
    if waited > 0.001:
        TRANSIENT.append({"cmd": [a for a in args[:2]], "waited_s": round(waited, 2)})
    if r.returncode:
        return {"error": r.stderr.strip()[:400], "wall_ms": wall}
    out = json.loads(r.stdout)
    out["wall_ms"] = round(wall, 1)
    return out


def git(repo, *args, check=True):
    return sh(*GIT, *args, cwd=repo, check=check)


def status(repo):
    return [l for l in git(repo, "status", "--porcelain", "--untracked-files=all").stdout.splitlines()]


def diffstat(repo):
    files = git(repo, "diff", "--numstat").stdout.splitlines()
    added = sum(int(l.split()[0]) for l in files if l.split()[0].isdigit())
    removed = sum(int(l.split()[1]) for l in files if l.split()[1].isdigit())
    new = [l[3:] for l in status(repo) if l.startswith("??")]
    return {"files": len(files), "added": added, "removed": removed, "untracked": new}


def median(xs):
    return round(statistics.median(xs), 1)


def size(path):
    total, count = 0, 0
    for d, _, fs in os.walk(path):
        if "/.git" in d or "/.relate" in d:
            continue
        for f in fs:
            if f.endswith(".gram"):
                total += os.path.getsize(os.path.join(d, f))
                count += 1
    return total, count


def line_of(repo, key):
    r = git(repo, "grep", "-lF", f"({key}:", "--", "*.gram")
    return r.stdout.split()[0]


def layout_run(name):
    src = f"{work}/data/{name}"
    repo = f"{work}/{name}"
    shutil.rmtree(repo, ignore_errors=True)
    shutil.copytree(src, repo)
    with open(f"{repo}/.gitignore", "w") as f:
        f.write(".relate/\n.relate.lock\n.relate.writer\n")
    git(repo, "init", "-q", "-b", "main")
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "base")
    res = {"layout": name}
    res["bytes"], res["files"] = size(repo)

    # 1. cold: no sidecar
    cold = []
    for _ in range(reps):
        shutil.rmtree(f"{repo}/.relate", ignore_errors=True)
        cold.append(tool("open", repo, *Q))
    res["cold"] = cold
    res["cold_open_ms"] = median([c["open_ms"] for c in cold if "open_ms" in c] or [0])
    res["answers"] = {k: cold[0].get(k) for k in ("q0", "q1", "q2")}
    # 2. warm: the sidecar from the last open
    warm = [tool("open", repo, *Q) for _ in range(reps)]
    res["warm"] = warm
    res["warm_open_ms"] = median([w["open_ms"] for w in warm if "open_ms" in w] or [0])
    res["query_ms"] = {f"q{i}": median([w[f"q{i}_ms"] for w in warm if f"q{i}_ms" in w] or [0])
                       for i in range(len(Q))}
    res["status_after_opens"] = status(repo)

    # 3. an outside edit to one line, then open: is it reflected?
    key = f"p{n // 3:06d}"
    path = line_of(repo, key)
    sh("sed", "-i", "", f"s/^({key}:Person {{age: [0-9]*/({key}:Person {{age: 777/", path, cwd=repo)
    r = tool("open", repo, f"MATCH (p:Person {{n: {n // 3}}}) RETURN p.age")
    res["external_edit"] = {"open_ms": r.get("open_ms"), "seen": r.get("q0"), "error": r.get("error")}
    git(repo, "commit", "-qam", "outside edit")

    # 4. a no-op open and checkpoint: byte identical?
    r = tool("write", repo)
    res["noop_checkpoint"] = {"checkpoint_ms": r.get("checkpoint_ms"), "error": r.get("error"),
                              "status": status(repo)}
    git(repo, "checkout", "-q", "--", ".")

    # 5. a Cypher SET and checkpoint: what changes on disk?
    r = tool("write", repo, f"MATCH (p:Person {{n: {n // 4}}}) SET p.age = 55")
    res["set"] = {"open_ms": r.get("open_ms"), "checkpoint_ms": r.get("checkpoint_ms"),
                  "error": r.get("error"), "diff": diffstat(repo)}
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "set", check=False)

    # 6. create a node and a relationship to an existing one
    r = tool("write", repo,
             f"MATCH (a:Person {{n: 1}}) CREATE (a)-[:KNOWS {{since: 2026}}]->(:Person {{n: {n}, name: \"New\"}})")
    res["create"] = {"checkpoint_ms": r.get("checkpoint_ms"), "error": r.get("error"),
                     "diff": diffstat(repo),
                     "new_lines": [l for l in git(repo, "diff", "-U0").stdout.splitlines()
                                   if l.startswith("+(")][:4]}
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "create", check=False)

    # 7. delete a node and its relationships
    r = tool("write", repo, f"MATCH (p:Person {{n: 2}}) DETACH DELETE p")
    res["delete"] = {"checkpoint_ms": r.get("checkpoint_ms"), "error": r.get("error"),
                     "diff": diffstat(repo)}
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "delete", check=False)

    # 8. a merge of two branches that each edit one line, then open
    git(repo, "checkout", "-qb", "a")
    ka, kb = f"p{n // 5:06d}", f"p{(n // 5) * 4 + 1:06d}"
    sh("sed", "-i", "", f"s/^({ka}:Person {{age: [0-9]*/({ka}:Person {{age: 501/", line_of(repo, ka), cwd=repo)
    git(repo, "commit", "-qam", "a")
    git(repo, "checkout", "-q", "main")
    sh("sed", "-i", "", f"s/^({kb}:Person {{age: [0-9]*/({kb}:Person {{age: 502/", line_of(repo, kb), cwd=repo)
    git(repo, "commit", "-qam", "b")
    m = git(repo, "merge", "-q", "--no-edit", "a", check=False)
    r = tool("open", repo,
             f"MATCH (p:Person) WHERE p.n IN [{n // 5}, {(n // 5) * 4 + 1}] RETURN p.n, p.age ORDER BY p.n")
    res["merge"] = {"merged": m.returncode == 0, "open_ms": r.get("open_ms"),
                    "seen": r.get("q0"), "error": r.get("error")}

    # 9. a fresh clone has no sidecar
    clone = f"{work}/{name}-clone"
    shutil.rmtree(clone, ignore_errors=True)
    sh("git", "clone", "-q", repo, clone)
    r = tool("open", clone, Q[0], Q[1])
    res["clone"] = {"open_ms": r.get("open_ms"), "q0": r.get("q0"), "q1": r.get("q1"),
                    "error": r.get("error"), "status": status(clone)}
    sidecar = 0
    for d, _, fs in os.walk(f"{repo}/.relate"):
        sidecar += sum(os.path.getsize(os.path.join(d, f)) for f in fs)
    res["sidecar_bytes"] = sidecar
    return res


def baselines():
    one = f"{work}/data/one/graph.gram"
    mem = [tool("mem", *Q, "--", one) for _ in range(reps)]
    store = f"{work}/store"
    shutil.rmtree(store, ignore_errors=True)
    sl = tool("store-load", store, one)
    so = [tool("store-open", store, *Q) for _ in range(reps)]
    return {
        "mem": mem,
        "mem_load_ms": median([m["load_ms"] for m in mem if "load_ms" in m] or [0]),
        "store_load": sl,
        "store_open": so,
        "store_open_ms": median([s["open_ms"] for s in so if "open_ms" in s] or [0]),
    }


os.makedirs(work, exist_ok=True)
shutil.rmtree(f"{work}/data", ignore_errors=True)
sh(sys.executable, os.path.join(HERE, "gen17.py"), f"{work}/data", str(n))
layouts = sys.argv[4].split(",") if len(sys.argv) > 4 else ["one", "parts", "elements"]
out = {"n": n, "queries": Q, "layouts": [], "baselines": baselines(), "transient": TRANSIENT}
for name in layouts:
    print("layout", name, file=sys.stderr)
    before = len(TRANSIENT)
    out["layouts"].append(layout_run(name))
    for t in TRANSIENT[before:]:
        t["layout"] = name
os.makedirs(os.path.join(HERE, "../results"), exist_ok=True)
dest = os.path.join(HERE, f"../results/run17-{n}.json")
with open(dest, "w") as f:
    json.dump(out, f, indent=1)
print(dest)
