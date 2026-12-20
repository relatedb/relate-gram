"""Render results/run18.jsonl and results/history18.jsonl as results/report18.md."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
R = os.path.join(HERE, "..", "results")
runs = [json.loads(x) for x in open(os.path.join(R, "run18.jsonl"))]
hist_path = os.path.join(R, "history18.jsonl")
hist = [json.loads(x) for x in open(hist_path)] if os.path.exists(hist_path) else []
LAYOUTS = ["line", "line-driver", "parts", "parts-driver", "elements"]
NS = [2, 32, 1000, 10000]
out = []
w = out.append


def get(**k):
    for r in runs:
        if all(r[a] == b for a, b in k.items()):
            return r
    return None


def cell(r, what):
    if r is None:
        return "—"
    bad = f", **{r['wrong']} wrong**" if r["wrong"] or r["duplicates"] else ""
    if what == "conflicts":
        return f"{r['conflicted_merges']}/{r['merges']} ({r['false_hunks']} false){bad}"
    if what == "ms":
        return f"{r['per_merge_ms']:.0f}"
    if what == "real":
        return (f"{r['real_caught']}/{r['real_overlaps']} caught, {r['false_hunks']} false hunks"
                f"{bad}")
    return str(r[what])


w("# SPIKE-018 results\n")
w("100,000 elements (50,000 nodes, 50,000 relationships). Each agent edits a tenth of its slice, at "
  "least one element. A cell `c/m (f false)` is merges that conflicted out of merges, and how many "
  "conflict hunks were false (no element in the hunk set to two values). Every final graph was "
  "compared with the expected one; a cell says so only when it was wrong.\n")
for order in ("sequential", "tree"):
    for slicing in ("contiguous", "scattered"):
        w(f"## G1, {slicing} slices, merged {'one after another' if order == 'sequential' else 'as a tree'}\n")
        w("| Layout | " + " | ".join(f"N = {n:,}" for n in NS) + " |")
        w("| --- |" + " --- |" * len(NS))
        for lay in LAYOUTS:
            cells = [cell(get(layout=lay, n=n, slicing=slicing, overlap=0.0, order=order), "conflicts") for n in NS]
            if any(c != "—" for c in cells):
                w(f"| {lay} | " + " | ".join(cells) + " |")
        w("")
w("## G2, overlapping slices (contiguous, one after another)\n")
w("Half the overlapping edits set the same property (a real conflict), half a different one (should merge).\n")
w("| Layout | Overlap | " + " | ".join(f"N = {n:,}" for n in NS) + " |")
w("| --- | --- |" + " --- |" * len(NS))
for lay in LAYOUTS:
    for ov in (0.01, 0.1):
        cells = [cell(get(layout=lay, n=n, slicing="contiguous", overlap=ov, order="sequential"), "real") for n in NS]
        if any(c != "—" for c in cells):
            w(f"| {lay} | {ov:.0%} | " + " | ".join(cells) + " |")
w("")
tr = [r for r in runs if r["overlap"] and r["order"] == "tree"]
if tr:
    w("G2 as a tree: " + "; ".join(f"{r['layout']} N = {r['n']:,}: {cell(r, 'real')}" for r in tr) + "\n")
w("## Cost of a merge (ms of git per merge, contiguous, one after another, no overlap)\n")
w("| Layout | " + " | ".join(f"N = {n:,}" for n in NS) + " | objects after building the branches, N = 1,000 |")
w("| --- |" + " --- |" * (len(NS) + 1))
for lay in LAYOUTS:
    cells = [cell(get(layout=lay, n=n, slicing="contiguous", overlap=0.0, order="sequential"), "ms") for n in NS]
    b = get(layout=lay, n=1000, slicing="contiguous", overlap=0.0, order="sequential")
    if any(c != "—" for c in cells):
        w(f"| {lay} | " + " | ".join(cells) + f" | {b['objects_mb'] if b else '—'} MB |")
w("")
probe = os.path.join(R, "probe18.md")
if os.path.exists(probe):
    w("The growth with N in sequential runs comes from the history, not the files. Only the one-file "
      "layouts were repacked during a run (above 1 GB of loose objects), so the other runs merged against "
      "thousands of loose merge commits. `harness/probe18.py` times one merge against a main line of D "
      "merges, with one-line files:\n")
    w(open(probe).read().strip() + "\n")
big = [r for r in runs if r["n"] == 10000]
if big:
    w("Wall time of the N = 10,000 runs (build, merges, resolution): " + "; ".join(
        f"{r['layout']} {r['slicing']} {r['order']}{' ' + format(r['overlap'], '.0%') if r['overlap'] else ''}: "
        f"{r['total_s'] / 60:.0f} min" for r in sorted(big, key=lambda r: (r['layout'], r['slicing'], r['order']))) + "\n")
if hist:
    w("## G4, 1,000 commits of five property edits\n")
    w("| Layout | Commit | Objects, base | Before `gc` | After `gc --aggressive` | Fetch of the 1,000 commits (thin pack) | `git log -p` | History of one element |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for h in sorted(hist, key=lambda h: LAYOUTS.index(h["layout"])):
        w(f"| {h['layout']} | {h['commit_ms']:.0f} ms | {h['base_mb']} MB | {h['before_gc_mb']} MB "
          f"(+{h['growth_before_gc_kb_per_commit']:.0f} KB a commit) | {h['after_gc_mb']} MB | "
          f"{h['thin_pack_mb']} MB ({h['thin_pack_kb_per_commit']} KB a commit) | {h['log_p_s']} s, "
          f"{h['log_p_mb']} MB | {h['one_element_history_s']} s ({h['one_element_history_commits']} commits) |")
open(os.path.join(R, "report18.md"), "w").write("\n".join(out) + "\n")
print("\n".join(out))
