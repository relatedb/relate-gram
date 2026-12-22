"""S2: cost of one three-way merge on one file, by file size, in plain git
(`git merge-tree --write-tree`) and with the SPIKE-014 driver (layout `line`).

Writer A sets a property on 3 elements near 25% of the file; writer B sets a
property on 3 elements near 75% and adds one node. The merge is clean.
usage: s2_filesize.py WORK [REPS]
"""
import json, os, random, shutil, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
DRIVER = os.path.abspath(os.path.join(HERE, "../../SPIKE-014-merge-driver/harness/driver.py"))
work = sys.argv[1]
reps = int(sys.argv[2]) if len(sys.argv) > 2 else 5
G = ["git", "-c", "user.name=s", "-c", "user.email=s@example.invalid"]
rng = random.Random(2)


def git(repo, *a):
    r = subprocess.run(G + list(a), cwd=repo, capture_output=True, text=True)
    return r


def lines_for(n_elements):
    half = n_elements // 2
    out = []
    for i in range(half):
        out.append((f"p{i:08d}", f'(p{i:08d}:Person {{age: {20 + i % 60}, city: "Oslo", n: {i}, name: "Ada {i}"}})'))
    for i in range(half):
        out.append((f"r{i:08d}_0", f"(p{i:08d})-[r{i:08d}_0:KNOWS {{since: {1990 + i % 35}}}]->(p{rng.randrange(half):08d})"))
    out.sort(key=lambda t: t[0])
    return [l for _, l in out]


def edit(lines, at, count, tag):
    ls = list(lines)
    for i in range(at, at + count):
        ls[i] = ls[i].replace("}]->", f", {tag}: 1}}]->") if "-[" in ls[i] else ls[i].replace("})", f", {tag}: 1}})")
    return ls


results = []
for n_el in [24, 244, 2441, 24414, 97656]:   # ~1.5 KB, 15 KB, 150 KB, 1.5 MB, 6 MB
    base = lines_for(n_el)
    size = sum(len(l) + 1 for l in base)
    row = {"elements": n_el, "bytes": size}
    for mode in ["plain", "driver"]:
        repo = os.path.join(work, f"s2-{n_el}-{mode}")
        shutil.rmtree(repo, ignore_errors=True)
        os.makedirs(repo)
        git(repo, "init", "-q", "-b", "main")
        open(f"{repo}/.gitattributes", "w").write("*.gram merge=gram\n" if mode == "driver" else "")
        if mode == "driver":
            git(repo, "config", "merge.gram.driver", f"python3 {DRIVER} --layout line %O %A %B %P")
        open(f"{repo}/f.gram", "w").write("".join(l + "\n" for l in base))
        git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", "base")
        n = len(base)
        a = edit(base, n // 4, 3, "a")
        b = edit(base, 3 * n // 4, 3, "b")
        b.insert(n // 2, "(p99999999:Person {n: 1})")
        for br, content in (("A", a), ("B", b)):
            git(repo, "checkout", "-q", "-b", br, "main")
            open(f"{repo}/f.gram", "w").write("".join(l + "\n" for l in content))
            git(repo, "commit", "-q", "-am", br)
        ts = []
        for _ in range(reps):
            t = time.perf_counter()
            r = git(repo, "merge-tree", "--write-tree", "A", "B")
            ts.append((time.perf_counter() - t) * 1000)
        row[mode + "_ms"] = round(statistics.median(ts), 1)
        row[mode + "_rc"] = r.returncode
    results.append(row)
    print(json.dumps(row), flush=True)
json.dump(results, open(os.path.join(HERE, "../results/s2.json"), "w"), indent=1)
