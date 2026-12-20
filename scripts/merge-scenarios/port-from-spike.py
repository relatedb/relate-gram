#!/usr/bin/env python3
"""One-off: render the merge scenarios of SPIKE-010 as gram files, for scripts/merge-scenarios/run.sh.

The scenarios are the series A, B and C of design/spikes/SPIKE-010-merge-baseline/harness/scenarios.py: a base
graph and a change on each of two branches. Each becomes a directory scenarios/<id>/ with

  base.gram, ours.gram, theirs.gram   the graph before, and after each branch's change, one element per line
  expected.gram                       the graph a correct merge gives (absent when a conflict is expected)
  scenario.txt                        key=value lines: title, expect (clean|conflict|either), pair (yes|no),
                                      miss (yes when a clean merge into this case is an accepted miss, ADR-020 2.4)

Run from the repository root:  python3 scripts/merge-scenarios/port-from-spike.py
The files are committed; run.sh needs only them.
"""
import os
import shutil
import sys

SPIKE = "design/spikes/SPIKE-010-merge-baseline/harness"
sys.path.insert(0, SPIKE)
import model  # noqa: E402
import scenarios  # noqa: E402

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "scenarios")
# Cases with a conflict expected in the spike, where a clean merge that passes every check is the
# accepted miss of ADR-020 section 2.4 (a relationship's type changed on one branch, a property set on it on the other).
MISS = {"B5"}
# The sixteen independent edit pairs of RFC-009 section 2: series A, and the identity cases C1, C2, C4, C6.
PAIRS = {f"A{i}" for i in range(1, 13)} | {"C1", "C2", "C4", "C6"}


def render(graph):
    lines = []
    for i, n in graph["nodes"].items():
        props = {k: v for k, v in n["props"].items() if k != "id"}
        lines.append(model.node_line(i, {"labels": n["labels"], "props": props}))
    for rid, r in graph["rels"].items():
        props = {k: v for k, v in r["props"].items() if k != "id"}
        lines.append(model.rel_line(rid, {**r, "props": props}))
    return "\n".join(lines) + "\n"


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    for sid, s in scenarios.S.items():
        d = os.path.join(OUT, sid)
        os.makedirs(d)
        base = model.apply(model.empty(), s["base"])
        files = {
            "base.gram": base,
            "ours.gram": model.apply(base, s["a"]),
            "theirs.gram": model.apply(base, s["b"]),
        }
        want = scenarios.expected(s)
        if want is not None:
            files["expected.gram"] = want
        for name, g in files.items():
            with open(os.path.join(d, name), "w") as f:
                f.write(render(g))
        e = s["expect"]
        kind = e if isinstance(e, str) else e[0]
        with open(os.path.join(d, "scenario.txt"), "w") as f:
            f.write(f"title={s['title']}\nexpect={kind}\npair={'yes' if sid in PAIRS else 'no'}\n")
            f.write(f"miss={'yes' if sid in MISS else 'no'}\n")


main()
