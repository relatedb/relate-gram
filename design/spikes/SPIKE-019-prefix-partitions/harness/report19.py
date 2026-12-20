"""Render SPIKE-019's results as results/report19.md."""
import json
import os
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
R = os.path.join(HERE, "..", "results")
LAYOUTS = ["parts", "props256", "parts4096", "props4096", "elements"]
NS = [32, 1000, 10000]
out = []
w = out.append


def load(path):
    return [json.loads(x) for x in open(path)] if os.path.exists(path) else []


runs = load(os.path.join(R, "run19.jsonl"))


def get(**k):
    return next((r for r in runs if all(r[a] == b for a, b in k.items())), None)


def cell(r, real=False):
    if r is None:
        return "—"
    bad = f", **{r['wrong']} wrong, {r['duplicates']} twice**" if r["wrong"] or r["duplicates"] else ""
    s = f"{r['conflicted_merges']}/{r['merges']} ({r['false_hunks']} false)"
    if real:
        s += f", {r['real_caught']}/{r['real_overlaps']} caught"
    return s + bad


w("# SPIKE-019 results\n")
w("100,000 elements; simulated agents; branches merged as a tree. A cell `c/m (f false)` is merges "
  "that conflicted out of merges, and conflict hunks with no element set to two values. Every final "
  "graph was compared with the expected one; a cell says so only when it was wrong.\n")
for title, sl, ov in (("G1, contiguous slices", "contiguous", 0.0), ("G1, scattered slices", "scattered", 0.0),
                      ("G2, 10% overlap, contiguous slices", "contiguous", 0.1)):
    w(f"## {title}\n")
    w("| Layout | " + " | ".join(f"N = {n:,}" for n in NS) + " |")
    w("| --- |" + " --- |" * len(NS))
    for lay in LAYOUTS:
        w(f"| {lay} | " + " | ".join(cell(get(layout=lay, n=n, slicing=sl, overlap=ov), ov > 0) for n in NS) + " |")
    w("")
w("## Cost at N = 10,000 (contiguous, no overlap)\n")
w("| Layout | git per merge | Wall time | Objects after building the branches, contiguous | the same, scattered |")
w("| --- | --- | --- | --- | --- |")
for lay in LAYOUTS:
    c, s = get(layout=lay, n=10000, slicing="contiguous", overlap=0.0), get(layout=lay, n=10000, slicing="scattered", overlap=0.0)
    if c:
        w(f"| {lay} | {c['per_merge_ms']:.0f} ms | {c['total_s'] / 60:.0f} min | {c['objects_mb']} MB | "
          f"{s['objects_mb'] if s else '—'} MB |")
w("")

ac = os.path.join(R, "ac19-results.json")
if os.path.exists(ac):
    res = json.load(open(ac))
    tools = json.load(open(os.path.join(R, "ac19-tools.json")))
    by = defaultdict(list)
    for x in res:
        by[x["adapter"]].append(x)
    w("## Series A to C (two branches, SPIKE-011's harness)\n")
    w("Partition files chosen by a hash of the node's identifier. SPIKE-011's one-file rows: one element "
      "per line 5 clean, one property per line (same format) 11; one file per element with property lines 15.\n")
    w("| Layout | Clean and correct (of 16) | False conflicts | Real conflicts missed | grep whole element (of 10) | split -l 5 pieces that parse |")
    w("| --- | --- | --- | --- | --- | --- |")
    for a, xs in by.items():
        clean = sum(1 for x in xs if x["expect"] == "clean" and x["outcome"] == "clean and correct")
        fc = ", ".join(x["scenario"] for x in xs if x["expect"] == "clean" and x["outcome"] != "clean and correct")
        miss = ", ".join(x["scenario"] for x in xs if x["expect"] != "clean" and x["outcome"] != "expected conflict")
        t = tools[a]
        w(f"| {a} | {clean} | {fc} | {miss} | {t['grep whole element (of 10)']} | "
          f"{next(f'{v} of {k.split("(of ")[1][:-1]}' for k, v in t.items() if k.startswith('split'))} |")
    w("")

op = os.path.join(R, "open19.json")
if os.path.exists(op):
    o = json.load(open(op))
    w("## Opening 100,000 elements through SPIKE-017's codec (median of 5, no sidecar)\n")
    w("| Layout | Files | MB | Lines | Open | Reading files | gram-frame, as one text | gram-frame, one file per thread |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for lay in LAYOUTS:
        if lay in o:
            x = o[lay]
            w(f"| {lay} | {x['files']:,} | {x['mb']} | {x['lines']:,} | {x['open_ms'] / 1000:.2f} s | "
              f"{x['read_ms']:.0f} ms | {x['lower_only_ms'] / 1000:.2f} s | {x['lower_per_file_parallel_ms']:.0f} ms |")
    w("")

hist = load(os.path.join(R, "history19.jsonl"))
if hist:
    w("## 1,000 commits of five property edits (every layout run again here, one after another, on a quiet machine)\n")
    w("| Layout | Commit | Objects, base | Before `gc` | After `gc --aggressive` | Thin pack of the 1,000 commits | `git log -p` | History of one element |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for h in sorted(hist, key=lambda h: LAYOUTS.index(h["layout"])):
        w(f"| {h['layout']} | {h['commit_ms']:.0f} ms | {h['base_mb']} MB | {h['before_gc_mb']} MB | "
          f"{h['after_gc_mb']} MB | {h['thin_pack_mb']} MB | {h['log_p_s']} s | "
          f"{h['one_element_history_s']} s ({h['one_element_history_commits']} commits) |")
open(os.path.join(R, "report19.md"), "w").write("\n".join(out) + "\n")
print("\n".join(out))
