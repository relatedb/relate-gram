"""S4: repartitioning in real git. Commit the 4,096-file layout, repack, then commit the
16,384-file layout of the same graph; report files and lines changed, repository size before and
after (packed), and what a branch that edited 80 old-layout files does when merged into it.

usage: s4_repartition.py WORK SRC    (SRC holds f4096/ and f16384/)
"""
import glob, json, os, shutil, subprocess, sys, time

work, src = sys.argv[1], sys.argv[2]
G = ["git", "-c", "user.name=s", "-c", "user.email=s@example.invalid"]


def git(repo, *a):
    return subprocess.run(G + list(a), cwd=repo, capture_output=True, text=True)


def du(repo):
    return int(subprocess.run(["du", "-sk", f"{repo}/.git"], capture_output=True, text=True).stdout.split()[0]) * 1024


def put(repo, layout):
    for f in glob.glob(f"{repo}/*.gram"):
        os.remove(f)
    for f in glob.glob(f"{src}/{layout}/*.gram"):
        shutil.copy(f, repo)


repo = f"{work}/s4-{os.path.basename(src)}"
shutil.rmtree(repo, ignore_errors=True)
os.makedirs(repo)
git(repo, "init", "-q", "-b", "main")
git(repo, "config", "gc.auto", "0")
out = {"src": src}
put(repo, "f4096")
t = time.perf_counter(); git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", "base4096"); out["commit_base_s"] = round(time.perf_counter() - t, 1)
git(repo, "repack", "-adq"); out["repo_before_MB"] = round(du(repo) / 1e6, 1)
old = git(repo, "rev-parse", "HEAD").stdout.strip()
# a branch editing 80 old-layout files (the first line of each gets a property)
git(repo, "checkout", "-q", "-b", "old")
for f in sorted(glob.glob(f"{repo}/*.gram"))[:80]:
    lines = open(f).read().split("\n")
    lines[0] = lines[0].replace("})", ", edited: 1})", 1)
    open(f, "w").write("\n".join(lines))
git(repo, "commit", "-qam", "edits")
git(repo, "checkout", "-q", "main")
put(repo, "f16384")
t = time.perf_counter(); git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", "repartition16384"); out["commit_repartition_s"] = round(time.perf_counter() - t, 1)
st = git(repo, "diff", "--shortstat", "--no-renames", old, "HEAD").stdout.strip()
out["diffstat"] = st
git(repo, "repack", "-adq"); out["repo_after_MB"] = round(du(repo) / 1e6, 1)
r = git(repo, "merge-tree", "--write-tree", "--name-only", "main", "old")
out["merge_old_into_new_rc"] = r.returncode
out["merge_conflicted_files"] = len([l for l in r.stdout.split("\n")[1:] if l.endswith(".gram")])
print(json.dumps(out), flush=True)
