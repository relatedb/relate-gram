"""SPIKE-014: a gram-aware merge driver, on SPIKE-012's scenarios and SPIKE-013's identity scenarios.

Usage: python3 run14.py GRAMTOOL RELATE_GRAM WORKDIR [CONFIG,...]

Series A to C run on three layouts, each without the driver, with it, and with it detecting renames.
Series I (SPIKE-013) runs on one file with one element per line, for five identity schemes, with and
without the driver. Every result is read with SPIKE-012's strict check.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-013-identity-schemes", "harness"))

import run13  # noqa: E402
from run13 import base_run, layouts, run12  # noqa: E402

DRIVER = os.path.join(HERE, "driver.py")


def install(repo, layout_name, renames):
    """What a clone needs for the driver: a versioned attribute and a local configuration."""
    open(os.path.join(repo, ".gitattributes"), "w").write("*.gram merge=gram\n")
    cmd = f"python3 {DRIVER} --layout {layout_name}{' --renames ' + renames if renames else ''} %O %A %B %P"
    base_run.git(repo, "config", "merge.gram.name", "gram three-way merge")
    base_run.git(repo, "config", "merge.gram.driver", cmd)


class DriverConfig(run12.Config):
    def __init__(self, layout, driver, renames):
        super().__init__(layout, False, False)
        self.driver, self.renames = driver, renames
        self.name = layout.name + ("+driver" if driver else "") + (f"+renames-{renames}" if renames else "")

    def write_base(self, repo, graph, ops):
        super().write_base(repo, graph, ops)
        if self.driver:
            install(repo, self.layout_name, self.renames)


class DriverSetup(run13.Setup):
    def __init__(self, name, layout, scheme, driver, renames):
        super().__init__(name, layout, False, False, scheme)
        self.driver, self.renames = driver, renames

    def write_base(self, repo, graph, ops):
        super().write_base(repo, graph, ops)
        if self.driver:
            install(repo, self.layout_name, self.renames)


# R1: a replacement that looks like a rename. Branch a deletes ada and creates a different person
# who shares half of ada's labels and properties (another engineer); branch b edits ada. The right
# result is a conflict.
R1 = {"id": "R1", "title": "delete a node and create a similar one; edit the deleted node",
      "base": run12.scenarios.BASE,
      "a": [("delnode", "ada"), ("node", "eda", ["Person"], {"name": "Eda", "role": "engineer"})],
      "b": [("set", "ada", "city", "Rome")], "expect": "conflict"}

VARIANTS = [(False, None), (True, None), (True, "exact"), (True, "similar")]
LAYOUT_NAMES = ["line", "props-lead-sorted", "file-per-element-props"]
ISCHEMES = ["sequential", "written", "key-name", "random", "hier-prefix"]


def configs():
    by = {l.name: l for l in layouts.LAYOUTS}
    return [DriverConfig(by[n], d, r) for n in LAYOUT_NAMES for d, r in VARIANTS]


def isetups():
    by = {l.name: l for l in layouts.LAYOUTS}
    schemes = {s.name: s for s in run13.SCHEMES}
    out = []
    for sn in ISCHEMES:
        for d, r in VARIANTS:
            name = "line" + ("+driver" if d else "") + (f"+renames-{r}" if r else "")
            out.append(DriverSetup(name, by["line"], schemes[sn], d, r))
    return out


def conflict_lines(repo):
    files, hunks, lines = base_run.conflict_stats(repo)
    return {"files": files, "hunks": hunks, "lines": lines}


def main():
    tool, run12.RELATE_GRAM, root = (os.path.abspath(a) for a in sys.argv[1:4])
    base_run.TOOL = tool
    only = sys.argv[4].split(",") if len(sys.argv) > 4 else None
    results = []
    for cfg in configs():
        if only and cfg.name not in only:
            continue
        for sid, s in list(run12.scenarios.S.items()) + [("R1", R1)]:
            r = run12.run_one(cfg, s, root)
            r["outcome"] = r["outcomes"]["strict"]
            r["detail"] = r["details"].get("strict", "")
            if r["outcome"] == "git conflict":
                r.update(conflict_lines(os.path.join(root, cfg.name, sid)))
            results.append({k: r[k] for k in ("config", "scenario", "expect", "outcome", "detail") if k in r}
                           | {k: r[k] for k in ("files", "hunks", "lines") if k in r})
            print(f"{cfg.name:36} {sid:4} {r['outcome']:18} {r.get('lines', '')} {r['detail'][:100]}", flush=True)
    iresults = []
    for st in isetups():
        if only and f"I:{st.scheme.name}/{st.setup_name}" not in only and only != ["I"]:
            continue
        for sid, s in run13.S.items():
            r = run13.run_one(st, s, root)
            iresults.append(r)
            print(f"{st.scheme.name:16} {st.setup_name:20} {sid:3} {r['outcome']:20} {r.get('detail', '')[:100]}", flush=True)
    json.dump({"results": results, "iresults": iresults}, open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
