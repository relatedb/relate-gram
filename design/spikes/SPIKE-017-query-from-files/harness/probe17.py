"""SPIKE-017 probe: what a checkpoint does to a line that is valid gram
but not in the codec's canonical form (record keys out of order).

usage: probe17.py WORK      (writes results/probe17.txt)
"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "../../../.."))
TOOL = os.path.join(ROOT, "target/release/gramcodec")
GIT = ["git", "-c", "user.name=spike", "-c", "user.email=spike@example.invalid"]
work = sys.argv[1]
out = []


def sh(*cmd, cwd=None):
    r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"{cmd}: {r.stderr}")
    return r.stdout


shutil.rmtree(work, ignore_errors=True)
sh(sys.executable, os.path.join(HERE, "gen17.py"), f"{work}/data", "1000")
repo = f"{work}/one"
shutil.copytree(f"{work}/data/one", repo)
path = f"{repo}/graph.gram"
text = open(path).read()
# Write node p000900's record keys in reverse order: valid gram, not canonical.
line = re.search(r"^\(p000900:Person \{(.*)\}\)$", text, re.M)
entries = line.group(1).split(", ")
hand = "(p000900:Person {" + ", ".join(reversed(entries)) + "})"
open(path, "w").write(text.replace(line.group(0), hand))
open(f"{repo}/.gitignore", "w").write(".relate/\n.relate.lock\n.relate.writer\n")
sh(*GIT, "init", "-q", cwd=repo)
sh(*GIT, "add", "-A", cwd=repo)
sh(*GIT, "commit", "-qm", "base, one line written by hand", cwd=repo)
out.append(f"hand-written line: {hand}\n")

sh(TOOL, "write", repo)
out.append("1. open and checkpoint, no Cypher write:")
out.append(sh(*GIT, "diff", "-U0", cwd=repo))
sh(*GIT, "checkout", "-q", "--", ".", cwd=repo)
shutil.rmtree(f"{repo}/.relate")

sh(TOOL, "write", repo, "MATCH (p:Person {n: 3}) SET p.age = 1")
out.append("2. open, SET one property of p000003, checkpoint:")
out.append(sh(*GIT, "diff", "-U0", cwd=repo))
os.makedirs(os.path.join(HERE, "../results"), exist_ok=True)
open(os.path.join(HERE, "../results/probe17.txt"), "w").write("\n".join(out))
print("\n".join(out))
