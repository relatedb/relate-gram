"""S5: the root tree git rewrites on every commit, by number of files. Commit the layout, then make
100 commits that each change one file (plumbing, so the index is not rescanned); report the root
tree's size, loose and zlib-compressed, the time of one commit, and the repository growth packed.

usage: s5_roottree.py WORK SRCDIR     (SRCDIR holds the layout's *.gram files)
"""
import glob, json, os, shutil, subprocess, sys, time, zlib

work, src = sys.argv[1], sys.argv[2]
G = ["git", "-c", "user.name=s", "-c", "user.email=s@example.invalid"]


def git(repo, *a, inp=None, env=None):
    return subprocess.run(G + list(a), cwd=repo, capture_output=True, text=True, input=inp, env=env)


def du(repo):
    return int(subprocess.run(["du", "-sk", f"{repo}/.git"], capture_output=True, text=True).stdout.split()[0]) * 1024


NESTED = os.environ.get("NESTED") == "1"
rel = lambda name: f"{name[1:3]}/{name}" if NESTED else name
repo = f"{work}/s5{'n' if NESTED else ''}-{os.path.basename(src)}"
shutil.rmtree(repo, ignore_errors=True)
os.makedirs(repo)
git(repo, "init", "-q", "-b", "main")
git(repo, "config", "gc.auto", "0")
files = sorted(glob.glob(f"{src}/*.gram"))
for f in files:
    dst = f"{repo}/{rel(os.path.basename(f))}"
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copy(f, dst)
git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", "base")
git(repo, "repack", "-adq")
before = du(repo)
parent = git(repo, "rev-parse", "HEAD").stdout.strip()
times = []
for i in range(100):
    name = os.path.basename(files[(i * 7919) % len(files)])
    p = f"{repo}/{rel(name)}"
    text = open(p).read().replace("})", f", c{i}: 1}})", 1)
    open(p, "w").write(text)
    t = time.perf_counter()
    oid = git(repo, "hash-object", "-w", p).stdout.strip()
    git(repo, "update-index", "--cacheinfo", f"100644,{oid},{rel(name)}")
    tree = git(repo, "write-tree").stdout.strip()
    parent = git(repo, "commit-tree", tree, "-p", parent, "-m", f"c{i}").stdout.strip()
    times.append((time.perf_counter() - t) * 1000)
tree_size = int(git(repo, "cat-file", "-s", tree).stdout)
loose = os.path.getsize(f"{repo}/.git/objects/{tree[:2]}/{tree[2:]}")
git(repo, "repack", "-adq")
times.sort()
print(json.dumps({"nested": NESTED, "files": len(files), "root_tree_bytes": tree_size, "root_tree_loose_zlib_bytes": loose,
                  "commit_ms_median": round(times[50], 1), "growth_100_commits_MB": round((du(repo) - before) / 1e6, 2),
                  "growth_per_commit_KB": round((du(repo) - before) / 100 / 1e3, 1)}), flush=True)
