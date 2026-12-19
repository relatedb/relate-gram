#!/usr/bin/env python3
"""SPIKE-018 probe: why a merge slows as the history deepens, and whether a commit-graph helps.

Builds, with one fast-import stream, a base commit, D agent branches from it, and a main line that
has merged the first D - 1 of them one after another (as the sequential swarm does). Each file is one
small line, so file merging costs nothing. Then times `git merge-tree` of main with the last agent
branch with every object loose (as the swarm leaves merge commits), then packed, and `git merge-base`,
without and with `git commit-graph write`.

usage: probe18.py WORK [DEPTHS...]
"""
import os
import shutil
import subprocess
import sys
import time

GIT = ["git", "-c", "gc.auto=0", "-c", "maintenance.auto=false"]


def build(repo, depth):
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    subprocess.run(GIT + ["init", "-q"], cwd=repo, check=True)
    stamp = "committer spike <spike@example.invalid> 1797600000 +0000\n"
    out = []
    w = out.append
    w("blob\nmark :1\ndata 5\nbase\n\n")
    w(f"commit refs/heads/base\nmark :2\n{stamp}data 4\nbase\nM 100644 :1 base.txt\n\n")
    # agent branches: marks 10 + a
    for a in range(depth):
        body = f"agent {a}\n"
        w(f"commit refs/heads/a{a}\nmark :{10 + a}\n{stamp}data {len(str(a))}\n{a}\nfrom :2\n"
          f"M 100644 inline f{a}.txt\ndata {len(body)}\n{body}\n")
    # main: merges a0 .. a(depth-2) one after another; marks 10 + depth + k
    prev = 2
    for k in range(depth - 1):
        m = 10 + depth + k
        w(f"commit refs/heads/main\nmark :{m}\n{stamp}data 5\nmerge\nfrom :{prev}\nmerge :{10 + k}\n"
          f"M 100644 inline f{k}.txt\ndata {len(f'agent {k}') + 1}\nagent {k}\n\n")
        prev = m
    w("done\n")
    subprocess.run(GIT + ["fast-import", "--quiet", "--done"], cwd=repo, check=True,
                   input="".join(out).encode())


def timed(repo, *args, runs=5):
    best = None
    for _ in range(runs):
        t = time.perf_counter()
        subprocess.run(GIT + list(args), cwd=repo, capture_output=True)
        dt = time.perf_counter() - t
        best = dt if best is None else min(best, dt)
    return best * 1000


def main():
    work = sys.argv[1]
    depths = [int(x) for x in sys.argv[2:]] or [100, 1000, 5000, 10000]
    print("| Depth | merge-tree, loose objects | merge-base, no commit-graph | merge-tree, no commit-graph | merge-base, commit-graph | merge-tree, commit-graph |")
    print("| --- | --- | --- | --- | --- | --- |")
    for d in depths:
        repo = os.path.join(work, f"probe-{d}")
        build(repo, d)
        last = f"a{d - 1}"
        # As in the swarm, where every merge commit is written loose: unpack the fast-import pack.
        pdir = os.path.join(repo, ".git", "objects", "pack")
        for f in os.listdir(pdir):
            if f.endswith(".pack"):
                data = open(os.path.join(pdir, f), "rb").read()
                for g in os.listdir(pdir):
                    os.remove(os.path.join(pdir, g))
                subprocess.run(GIT + ["unpack-objects", "-q"], cwd=repo, input=data, check=True)
                break
        ml = timed(repo, "merge-tree", "--write-tree", "main", last)
        subprocess.run(GIT + ["repack", "-adq"], cwd=repo, check=True)
        mb0 = timed(repo, "merge-base", "main", last)
        mt0 = timed(repo, "merge-tree", "--write-tree", "main", last)
        subprocess.run(GIT + ["commit-graph", "write", "--reachable"], cwd=repo, check=True,
                       capture_output=True)
        mb1 = timed(repo, "merge-base", "main", last)
        mt1 = timed(repo, "merge-tree", "--write-tree", "main", last)
        print(f"| {d} | {ml:.0f} ms | {mb0:.0f} ms | {mt0:.0f} ms | {mb1:.0f} ms | {mt1:.0f} ms |", flush=True)
        shutil.rmtree(repo, ignore_errors=True)


if __name__ == "__main__":
    main()
