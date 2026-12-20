"""Render results/run17-N.json as results/report17-N.md.

usage: report17.py N
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
n = sys.argv[1]
d = json.load(open(os.path.join(HERE, f"../results/run17-{n}.json")))
b = d["baselines"]
out = []
w = out.append


def s(ms):
    return "—" if ms in (None, 0) else f"{ms / 1000:.2f} s" if ms >= 1000 else f"{ms:.0f} ms"


def diff(x):
    if x.get("error"):
        return "error: " + x["error"][:60]
    df = x["diff"]
    u = f", new file {', '.join(df['untracked'])}" if df["untracked"] else ""
    return f"{df['files']} file(s), +{df['added']} −{df['removed']}{u}"


w(f"# SPIKE-017 results, {int(n):,} nodes and {int(n):,} relationships\n")
w("Medians of the repeated runs. Queries:\n")
for i, q in enumerate(d["queries"]):
    w(f"- q{i}: `{q}`")
w("")
w("## Opening and querying\n")
w("| Layout | Files | Bytes | Open, no sidecar | Open, sidecar | Open after an outside edit | q0 | q1 | q2 | q3 |")
w("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
for l in d["layouts"]:
    q = l["query_ms"]
    w(f"| {l['layout']} | {l['files']:,} | {l['bytes']:,} | {s(l['cold_open_ms'])} | {s(l['warm_open_ms'])} | "
      f"{s(l['external_edit']['open_ms'])} | {s(q['q0'])} | {s(q['q1'])} | {s(q['q2'])} | {s(q['q3'])} |")
mq = b["mem"][0]
w(f"| baseline: `relate_gram::load` into `:memory:` (one file) | 1 | | {s(b['mem_load_ms'])} (load) | | | "
  f"{s(mq.get('q0_ms'))} | {s(mq.get('q1_ms'))} | {s(mq.get('q2_ms'))} | {s(mq.get('q3_ms'))} |")
so = b["store_open"][-1]
w(f"| baseline: Relate's own store, loaded once ({s(b['store_load'].get('load_ms'))} + checkpoint "
  f"{s(b['store_load'].get('checkpoint_ms'))}) | | | | {s(b['store_open_ms'])} | | "
  f"{s(so.get('q0_ms'))} | {s(so.get('q1_ms'))} | {s(so.get('q2_ms'))} | {s(so.get('q3_ms'))} |")
w("")
w("Answers: " + ", ".join(f"{k} = {v}" for k, v in d["layouts"][0]["answers"].items()))
w("")
w("## Writing back and git\n")
w("| Layout | Open + checkpoint, no change | Cypher SET one property | CREATE a node and a relationship | DETACH DELETE a node | Outside edit seen | Two branches merged, both seen | Fresh clone opens | Sidecar |")
w("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
for l in d["layouts"]:
    nc = l["noop_checkpoint"]
    noop = ("error: " + nc["error"][:40]) if nc.get("error") else (
        f"{s(nc['checkpoint_ms'])}, " + ("files unchanged" if not nc["status"] else f"{len(nc['status'])} changed"))
    m = l["merge"]
    c = l["clone"]
    w(f"| {l['layout']} | {noop} | {s(l['set']['checkpoint_ms'])}; {diff(l['set'])} | "
      f"{s(l['create']['checkpoint_ms'])}; {diff(l['create'])} | {s(l['delete']['checkpoint_ms'])}; {diff(l['delete'])} | "
      f"{l['external_edit']['seen']} | {'yes' if m['merged'] else 'conflict'}: {m['seen']} | "
      f"{s(c['open_ms'])}, {c['q0']} nodes, {c['q1']} rels, status {c['status'] or 'clean'} | "
      f"{l['sidecar_bytes'] / 1e6:.1f} MB |")
w("")
for l in d["layouts"]:
    if l["create"]["new_lines"]:
        w(f"New lines in `{l['layout']}`: " + "; ".join(f"`{x[1:]}`" for x in l["create"]["new_lines"]))
w("")
tr = [t for t in d.get("transient", []) if t["waited_s"] > 0.001]
w("## Transient open failures\n")
if tr:
    w("An open or checkpoint that failed with `No such file or directory` before the codec was called, retried every 0.25 s:\n")
    for t in tr:
        w(f"- {t.get('layout', 'baseline')}: `{' '.join(t['cmd'][:1])}` succeeded after {t['waited_s']} s")
else:
    w("None in this run.")
open(os.path.join(HERE, f"../results/report17-{n}.md"), "w").write("\n".join(out) + "\n")
print("\n".join(out))
