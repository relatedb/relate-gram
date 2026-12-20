"""SPIKE-018, scenario G4: 1,000 commits of small edits to the 100,000-element graph.

usage: history18.py WORK --layout L [--commits 1000] [--per 5] [--out results.jsonl]

Each commit sets one property on PER random nodes, written into a working tree and committed with
ordinary `git add` and `git commit`, as an agent or a person would. Measured: the time per commit,
the object store before and after `git gc --aggressive` (the base also packed that way), the thin pack of the new commits (what a fetch of them transfers), the time and size of `git log -p`, and the time to list
the history of one element.
"""
import argparse
import json
import os
import random
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import run18  # noqa: E402

GIT = list(run18.GIT)


def git(repo, *args, **kw):
    r = subprocess.run(GIT + list(args), cwd=repo, capture_output=True, **kw)
    if r.returncode:
        raise SystemExit(f"git {' '.join(args[:3])}: {r.stderr.decode()[-800:]}")
    return r


def size(path):
    return sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(path) for f in fs)


def timed(repo, *args):
    t = time.perf_counter()
    r = subprocess.run(GIT + list(args), cwd=repo, capture_output=True, check=True)
    return round(time.perf_counter() - t, 2), r.stdout


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--layout", required=True)
    ap.add_argument("--commits", type=int, default=1000)
    ap.add_argument("--per", type=int, default=5)
    ap.add_argument("--out")
    ap.add_argument("--maintenance", choices=["default", "off", "foreground"], default="off",
                    help="off: -c maintenance.auto=false (git's detached auto-maintenance can race "
                         "with rapid commits; SPIKE-018 section 4)")
    ap.add_argument("--stop-after-commits", action="store_true",
                    help="only make the commits, then run git fsck and report it")
    a = ap.parse_args()
    if a.maintenance == "off":
        GIT.extend(["-c", "maintenance.auto=false"])
    elif a.maintenance == "foreground":
        GIT.extend(["-c", "maintenance.autoDetach=false"])
    layout = run18.Layout(a.layout)
    els = run18.base_graph()
    files = run18.Files(layout, els)
    repo = os.path.join(a.work, f"history-{a.layout}")
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q")
    for p in files.keys:
        full = os.path.join(repo, p)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(files.base_text(p))
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "base")
    git(repo, "gc", "-q", "--aggressive")
    base_bytes = size(os.path.join(repo, ".git", "objects"))
    git(repo, "tag", "base")

    rng = random.Random(4)
    pending = {}  # path -> ops so far
    target = "p012345"
    t0 = time.perf_counter()
    for c in range(a.commits):
        touched = set()
        nodes = rng.sample(range(run18.NODES), a.per)
        if c % 10 == 0:
            nodes[0] = int(target[1:])  # one element with a history worth listing
        for num in nodes:
            nid = f"p{num:06d}"
            p = layout.path(nid, "node")
            pending.setdefault(p, []).append(("set", nid, "age", 100 + rng.randrange(900)))
            touched.add(p)
        for p in touched:
            with open(os.path.join(repo, p), "w") as f:
                f.write(files.text(p, pending[p]))
        git(repo, "add", "--", *sorted(touched))
        git(repo, "commit", "-q", "--allow-empty", "-m", f"edit {c}")
    commit_s = time.perf_counter() - t0
    fsck = subprocess.run(GIT + ["fsck", "--no-progress", "--connectivity-only"], cwd=repo, capture_output=True)
    fsck_ok = fsck.returncode == 0
    if a.stop_after_commits:
        print(json.dumps({"layout": a.layout, "maintenance": a.maintenance, "commits": a.commits,
                          "fsck_ok": fsck_ok, "fsck": fsck.stdout.decode()[:300] + fsck.stderr.decode()[:300]}))
        shutil.rmtree(repo, ignore_errors=True)
        return
    loose_bytes = size(os.path.join(repo, ".git", "objects"))
    t = time.perf_counter()
    git(repo, "gc", "-q", "--aggressive")
    gc_s = time.perf_counter() - t
    packed_bytes = size(os.path.join(repo, ".git", "objects"))

    thin = subprocess.run(GIT + ["pack-objects", "--revs", "--thin", "--stdout", "--window=250", "--depth=50"],
                          cwd=repo, input=b"HEAD\n^base\n", capture_output=True, check=True).stdout
    log_p_s, log_p_bytes = timed(repo, "log", "-p", "base..HEAD")
    tp = layout.path(target, "node")
    if layout.files == "element":
        hist_s, hist_bytes = timed(repo, "log", "--format=%h", "--", tp)
        hist_commits = len(hist_bytes.split())
    elif getattr(layout, "props", False):
        # SPIKE-019: an element spread over property lines in a shared file; follow its block.
        hist_s, hist_bytes = timed(repo, "log", "--format=@@C %h", "-L", rf"/^.{target}:/,/^}}/:{tp}")
        hist_commits = sum(1 for x in hist_bytes.splitlines() if x.startswith(b"@@C "))
    else:
        hist_s, hist_bytes = timed(repo, "log", "--format=%h", "-G", rf"^\({target}:", "--", tp)
        hist_commits = len(hist_bytes.split())
    res = {
        "layout": a.layout, "maintenance": a.maintenance, "fsck_ok": fsck_ok, "commits": a.commits, "per_commit_edits": a.per,
        "commit_ms": round(1000 * commit_s / a.commits, 1),
        "base_mb": round(base_bytes / 1e6, 1),
        "before_gc_mb": round(loose_bytes / 1e6, 1),
        "growth_before_gc_kb_per_commit": round((loose_bytes - base_bytes) / a.commits / 1e3, 1),
        "gc_s": round(gc_s, 1), "after_gc_mb": round(packed_bytes / 1e6, 1),
        "growth_after_gc_kb_per_commit": round((packed_bytes - base_bytes) / a.commits / 1e3, 2),
        "thin_pack_mb": round(len(thin) / 1e6, 2),
        "thin_pack_kb_per_commit": round(len(thin) / a.commits / 1e3, 2),
        "log_p_s": log_p_s, "log_p_mb": round(len(log_p_bytes) / 1e6, 1),
        "one_element_history_s": hist_s, "one_element_history_commits": hist_commits,
    }
    print(json.dumps(res))
    if a.out:
        with open(a.out, "a") as f:
            f.write(json.dumps(res) + "\n")
    shutil.rmtree(repo, ignore_errors=True)


if __name__ == "__main__":
    main()
