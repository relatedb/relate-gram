"""SPIKE-011: run the SPIKE-010 merge scenarios, edit sizes and line-tool checks on each gram layout.

Usage: python3 run11.py GRAMTOOL RELATE_GRAM WORKDIR
"""

import json
import os
import shutil
import subprocess
import sys

import layouts
from layouts import base_run, model

scenarios = base_run.scenarios


def line_tools(layout, relate_gram, root):
    """Line-tool checks (scenario series D of the note) on a graph of 40 nodes and 40 relationships."""
    ops = [("node", f"p{k:02d}", ["Person"], {"name": f"P{k:02d}", "role": "x"}) for k in range(40)]
    ops += [("rel", f"k{k:02d}", "KNOWS", f"p{k:02d}", f"p{(k * 7 + 3) % 40:02d}", {"since": 2000 + k}) for k in range(40)]
    graph = model.apply(model.empty(), ops)
    d = os.path.join(root, "tools", layout.name)
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d)
    layout.write_all(d, graph)
    text = layout.gram_text(d)
    lines = text.splitlines()
    scratch = os.path.join(root, "tools", layout.name + "-piece.gram")

    def parses(t):
        open(scratch, "w").write(t)
        p = subprocess.run([relate_gram, "check", scratch], capture_output=True, text=True)
        return p.returncode == 0

    def node_complete(t, i):
        open(scratch, "w").write(t)
        p = subprocess.run([base_run.TOOL, "gram-dump", scratch], capture_output=True, text=True)
        if p.returncode != 0:
            return False
        g = model.parse_export(p.stdout)
        return g["nodes"].get(i, {}).get("props") == graph["nodes"][i]["props"]

    # D4: grep for a node's identifier returns its whole element, which loads.
    grep_ok = 0
    for k in range(0, 40, 4):
        i = f"p{k:02d}"
        hits = "\n".join(l for l in lines if l.startswith(f"({i}:") or l.startswith(f"({i} ")) + "\n"
        grep_ok += node_complete(hits, i)
    # D6: every prefix of the first 30 lines (head -n K) parses.
    head_ok = sum(parses("\n".join(lines[:k]) + "\n") for k in range(1, 31))
    # D2: split -l 5 gives pieces that parse on their own.
    pieces = ["\n".join(lines[i:i + 5]) + "\n" for i in range(0, len(lines), 5)]
    split_ok = sum(parses(p) for p in pieces)
    # D1: two halves written separately, joined with cat, give the whole graph.
    half = [model.apply(model.empty(), ops[:20] + ops[40:60]), model.apply(model.empty(), ops[20:40] + ops[60:])]
    joined = ""
    for n, g in enumerate(half):
        hd = os.path.join(root, "tools", f"{layout.name}.half{n}")
        shutil.rmtree(hd, ignore_errors=True)
        os.makedirs(hd)
        layout.write_all(hd, g)
        joined += layout.gram_text(hd)
    open(scratch, "w").write(joined)
    p = subprocess.run([base_run.TOOL, "gram-dump", scratch], capture_output=True, text=True)
    cat_ok = p.returncode == 0 and model.canon(model.parse_export(p.stdout)) == model.canon(graph)
    files = sum(len([f for f in fs if f.endswith(".gram")]) for _, _, fs in os.walk(d))
    return {
        "files": files,
        "lines": len(lines),
        "grep whole element (of 10)": grep_ok,
        "head -n K parses (of 30)": head_ok,
        f"split -l 5 pieces parse (of {len(pieces)})": split_ok,
        "cat of two halves": cat_ok,
    }


def main():
    tool, relate_gram, root = (os.path.abspath(a) for a in sys.argv[1:4])
    base_run.TOOL = tool
    only = sys.argv[4].split(",") if len(sys.argv) > 4 else None
    results, edits, tools = [], {}, {}
    for layout in layouts.LAYOUTS:
        if only and layout.name not in only:
            continue
        for sid, s in scenarios.S.items():
            try:
                r = base_run.run_one(layout, s, root)
            except Exception as e:
                r = {"adapter": layout.name, "scenario": sid, "outcome": "HARNESS ERROR", "detail": str(e)[:600]}
            results.append(r)
            print(f"{layout.name:22} {sid:4} {r['outcome']:24} {r.get('detail', '') or r.get('files', '')}", flush=True)
        edits[layout.name] = base_run.edit_metrics(layout, root)
        tools[layout.name] = line_tools(layout, relate_gram, root)
        print(layout.name, edits[layout.name], tools[layout.name], flush=True)
    json.dump(results, open(os.path.join(root, "results.json"), "w"), indent=1)
    json.dump(edits, open(os.path.join(root, "edits.json"), "w"), indent=1)
    json.dump(tools, open(os.path.join(root, "tools.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
