"""S3: W writers on a graph of N elements (ADR-022 layout, 4,096 files unless set), topic-shaped
or scattered work. Each writer sets a property on 20 elements, creates 5 nodes (minted ids,
ADR-023) and 5 relationships from nodes it edits (`source~suffix`, in the source's partition).

Model: files touched per writer, files two writers share, files merged by both sides in a tree
of pairwise merges, and "conflict regions" (two writers inserting into the same gap of a file, or
setting a property on one element; git also conflicts on adjacent lines, so the gap model is a
lower bound on a line merge).  --git N: also build the repo and run the tree merge in real git.

usage: s3_swarm.py N FILES W MODE [--git]     MODE: topic | scattered
"""
import bisect, hashlib, json, math, os, random, shutil, subprocess, sys, time
from collections import defaultdict

n, files, W, mode = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
real = "--git" in sys.argv
half = n // 2
K = int(math.log2(files))
rng = random.Random(int(os.environ.get("SEED", "7")))
B32 = "abcdefghijklmnopqrstuvwxyz234567"


def part(text):
    d = int.from_bytes(hashlib.sha256(text.encode()).digest()[:2], "big")
    return (d >> (16 - K)) if K else 0


IDS = os.environ.get("IDS", "sequential")
keys = [f"p{i:08d}" for i in range(half)] if IDS == "sequential" else [
    "w" + "".join(rng.choice(B32) for _ in range(10)) + ".0" for i in range(half)]
pk = [part(k) for k in keys]
city = ["Malmo", "Oslo", "Leeds", "Lyon", "Porto", "Turku", "Gent", "Graz"]
elems = {}   # file -> list of (idtext, line)
for i, k in enumerate(keys):
    elems.setdefault(pk[i], []).append((k, f'({k}:Person {{age: {20 + i % 60}, city: "{city[i % 8]}", n: {i}, name: "Ada {i}"}})'))
for i, k in enumerate(keys):
    rid = f"{k}~0"
    elems[pk[i]].append((rid, f"({k})-[`{rid}`:KNOWS {{since: {1990 + i % 35}}}]->({keys[(i * 7919 + 13) % half]})"))
for f in elems:
    elems[f].sort(key=lambda t: t[0].encode())
ids = {f: [t[0].encode() for t in v] for f, v in elems.items()}


def base_index(f, idtext):
    return bisect.bisect(ids[f], idtext.encode())


def run():
    topics = half // 100
    wr = []
    for w in range(W):
        t = rng.randrange(topics) if W > topics else None
        wr.append(t)
    if W <= topics:
        wr = rng.sample(range(topics), W)
    changes = []          # per writer: {file: {"set": {idtext: tag}, "ins": [(idtext, line)]}}
    gaps = defaultdict(set)
    edited = defaultdict(set)
    for w in range(W):
        ch = defaultdict(lambda: {"set": {}, "ins": []})
        pref = "".join(rng.choice(B32) for _ in range(10))
        if mode == "topic":
            base = wr[w] * 100
            pool = [rng.randrange(base, base + 100) for _ in range(30)]
        else:
            pool = [rng.randrange(half) for _ in range(30)]
        for j in range(20):
            i = pool[j]
            idt = keys[i] if j % 2 == 0 else f"{keys[i]}~0"
            ch[pk[i]]["set"][idt] = f"w{w}"
            edited[idt].add(w)
        for c in range(5):
            nid = f"w{pref}.{c}"
            f = part(nid)
            ch[f]["ins"].append((nid, f"({nid}:Person {{n: {c}}})"))
            gaps[(f, base_index(f, nid))].add(w)
        for c in range(5):
            i = pool[20 + c]
            rid = f"{keys[i]}~w{pref}.{c}"
            f = pk[i]
            ch[f]["ins"].append((rid, f"({keys[i]})-[`{rid}`:KNOWS {{since: 2026}}]->({keys[pool[25 + c]]})"))
            gaps[(f, base_index(f, rid))].add(w)
        changes.append(ch)
    touched = [set(c) for c in changes]
    per_file = defaultdict(int)
    for m in touched:
        for f in m:
            per_file[f] += 1
    level, calls = [set(m) for m in touched], 0
    while len(level) > 1:
        nxt = []
        for a in range(0, len(level) - 1, 2):
            calls += len(level[a] & level[a + 1])
            nxt.append(level[a] | level[a + 1])
        if len(level) % 2:
            nxt.append(level[-1])
        level = nxt
    out = {"ids": IDS, "n": n, "files": files, "base_files": len(elems), "W": W, "mode": mode,
           "files_per_writer": round(sum(len(m) for m in touched) / W, 1),
           "shared_files": sum(1 for c in per_file.values() if c > 1),
           "tree_file_merges": calls,
           "gap_regions": sum(1 for s in gaps.values() if len(s) > 1),
           "same_element": sum(1 for s in edited.values() if len(s) > 1),
           "formula_W2k2_2N": round(W * W * 30 * 30 / (2 * n), 2)}
    if real:
        out["git"] = real_git(changes)
    print(json.dumps(out), flush=True)


G = ["git", "-c", "user.name=s", "-c", "user.email=s@example.invalid"]


def git(repo, *a, env=None, inp=None):
    return subprocess.run(G + list(a), cwd=repo, capture_output=True, text=True, env=env, input=inp)


def render(f, ch):
    rows = list(elems[f])
    for idt, tag in ch["set"].items():
        for j, (k, line) in enumerate(rows):
            pass
    d = {k: line for k, line in rows}
    for idt, tag in ch["set"].items():
        line = d[idt]
        d[idt] = line.replace("}]->", f", {tag}: 1}}]->") if "-[" in line else line.replace("})", f", {tag}: 1}})")
    for idt, line in ch["ins"]:
        d[idt] = line
    return "".join(d[k] + "\n" for k in sorted(d, key=lambda s: s.encode()))


def real_git(changes):
    repo = f"{os.environ['S21']}/s3-{n}-{files}-{mode}"
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q", "-b", "main")
    width = max(1, (K + 3) // 4)
    name = lambda f: f"p{f:0{width}x}.gram"
    for f, rows in elems.items():
        open(f"{repo}/{name(f)}", "w").write("".join(l + "\n" for _, l in rows))
    git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", "base")
    base = git(repo, "rev-parse", "HEAD").stdout.strip()
    commits = []
    for w, ch in enumerate(changes):
        env = dict(os.environ, GIT_INDEX_FILE=f"{repo}/.git/idx{w}")
        git(repo, "read-tree", base, env=env)
        for f, c in ch.items():
            oid = git(repo, "hash-object", "-w", "--stdin", inp=render(f, c)).stdout.strip()
            git(repo, "update-index", "--add", "--cacheinfo", f"100644,{oid},{name(f)}", env=env)
        tree = git(repo, "write-tree", env=env).stdout.strip()
        commits.append(git(repo, "commit-tree", tree, "-p", base, "-m", f"w{w}").stdout.strip())
    level, conflicts, conflicted_files, times = commits, 0, 0, []
    while len(level) > 1:
        nxt = []
        for a in range(0, len(level) - 1, 2):
            t = time.perf_counter()
            r = git(repo, "merge-tree", "--write-tree", "--name-only", level[a], level[a + 1])
            times.append((time.perf_counter() - t) * 1000)
            lines = r.stdout.split("\n")
            tree = lines[0]
            if r.returncode:
                conflicts += 1
                conflicted_files += len([l for l in lines[1:] if l.endswith(".gram")]) // 2 or 1
                nxt.append(level[a])      # keep ours, drop theirs
            else:
                nxt.append(git(repo, "commit-tree", tree, "-p", level[a], "-p", level[a + 1], "-m", "m").stdout.strip())
        if len(level) % 2:
            nxt.append(level[-1])
        level = nxt
    times.sort()
    return {"merges": len(times), "merges_with_conflict": conflicts,
            "median_merge_ms": round(times[len(times) // 2], 1), "max_merge_ms": round(times[-1], 1),
            "total_merge_s": round(sum(times) / 1000, 1)}


run()
