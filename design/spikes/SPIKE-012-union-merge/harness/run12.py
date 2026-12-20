"""SPIKE-012: union merging, a check after the merge, and tombstones, on SPIKE-011's layouts.

Usage: python3 run12.py GRAMTOOL RELATE_GRAM WORKDIR [CONFIG,...]

A configuration is a SPIKE-011 layout, a merge (git's default, or `merge=union` for *.gram in
.gitattributes) and whether deletions leave tombstones. Every merged repository is read three ways:
  lenient  today's loader: warnings pass, tombstones are dropped after loading
  strict   also an error: a node referenced but never defined, and anything referring to a tombstone
  combine  strict, but two definitions of one element are combined when they do not contradict
           (labels joined, properties joined, one key with two values is an error)
"""

import copy
import json
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-011-gram-layouts", "harness"))

import layouts  # noqa: E402
from layouts import Layout, base_run, model  # noqa: E402

scenarios = base_run.scenarios
TOMB = "Tombstone"
RELATE_GRAM = None


# ---- writing ---------------------------------------------------------------------------------------

def with_tombstones(before, after, skip=()):
    """`after`, plus a tombstone for every element of `before` that is gone (deleted or renamed),
    except the identifiers in `skip`."""
    g = copy.deepcopy(after)
    for i in before["nodes"]:
        if i not in g["nodes"] and i not in skip:
            g["nodes"][i] = {"labels": [TOMB], "props": {}}
    for rid, r in before["rels"].items():
        if rid not in g["rels"]:
            g["rels"][rid] = {"type": TOMB, "src": r["src"], "dst": r["dst"], "props": {}}
    return g


class Config(Layout):
    def __init__(self, layout, union, tomb):
        super().__init__(layout.name, layout.lines, layout.sep, layout.order, layout.files,
                         layout.keys, layout.spaced)
        self.layout_name, self.union, self.tomb = layout.name, union, tomb
        suffix = {False: "", "all": "+tomb", "delete": "+tomb-del"}[tomb]
        self.name = f"{layout.name}{'+union' if union else ''}{suffix}"

    def next_graph(self, graph, ops):
        after = model.apply(graph, ops)
        if not self.tomb:
            return after
        renamed = {op[1] for op in ops if op[0] == "rename"} if self.tomb == "delete" else set()
        return with_tombstones(graph, after, renamed)

    def write_base(self, repo, graph, ops):
        super().write_base(repo, graph, ops)
        if self.union:
            open(os.path.join(repo, ".gitattributes"), "w").write("*.gram merge=union\n")


# ---- reading ---------------------------------------------------------------------------------------

def check(path):
    p = subprocess.run([RELATE_GRAM, "check", path], capture_output=True, text=True)
    out = p.stdout + p.stderr
    errors = re.findall(r"^error\[([^\]]+)\]", out, re.M)
    warnings = re.findall(r"^warning\[([^\]]+)\]", out, re.M)
    first = next((l for l in out.splitlines() if l.startswith("error[")), "")
    return errors, warnings, first


def dump(path):
    p = subprocess.run([base_run.TOOL, "gram-dump", path], capture_output=True, text=True)
    if p.returncode != 0:
        return None, p.stderr.strip().splitlines()[0] if p.stderr.strip() else "load failed"
    return model.parse_export(p.stdout), ""


def collapse(text):
    """Each element's block as one line (the layouts start every block with `(`)."""
    blocks, cur = [], []
    for line in text.splitlines():
        if not line.strip():
            continue
        if line.startswith("(") and cur:
            blocks.append(" ".join(cur))
            cur = []
        cur.append(line.strip())
    if cur:
        blocks.append(" ".join(cur))
    return blocks


def combine(text):
    """Combine repeated definitions of one element. Returns (gram text, None) or (None, reason)."""
    nodes, rels, order = {}, {}, []
    for line in collapse(text):
        m = model.REL_LINE.match(line)
        if m:
            rid = m.group("rid")
            el = {"type": m.group("type"), "src": m.group("src"), "dst": m.group("dst"),
                  "props": model.parse_record(m.group("rec")) if m.group("rec") else {}}
            if not rid:
                rid = f"_anon{len(order)}"
            if rid in rels:
                old = rels[rid]
                if (old["type"], old["src"], old["dst"]) != (el["type"], el["src"], el["dst"]):
                    return None, f"relationship {rid} defined twice with different type or ends"
                for k, v in el["props"].items():
                    if k in old["props"] and old["props"][k] != v:
                        return None, f"relationship {rid}: {k} is {old['props'][k]!r} and {v!r}"
                    old["props"][k] = v
            else:
                rels[rid] = el
                order.append(("rel", rid))
            continue
        m = model.NODE_LINE.match(line)
        if not m:
            return None, f"cannot read: {line[:80]}"
        i = m.group("id")
        labels = [x for x in m.group("labels").split(":") if x]
        props = model.parse_record(m.group("rec")) if m.group("rec") else {}
        if not labels and not props:
            continue  # a bare reference, not a definition
        if i in nodes:
            old = nodes[i]
            if (TOMB in old["labels"]) != (TOMB in labels):
                return None, f"node {i} is both deleted and defined"
            for k, v in props.items():
                if k in old["props"] and old["props"][k] != v:
                    return None, f"node {i}: {k} is {old['props'][k]!r} and {v!r}"
                old["props"][k] = v
            old["labels"] += [l for l in labels if l not in old["labels"]]
        else:
            nodes[i] = {"labels": labels, "props": props}
            order.append(("node", i))
    out = [model.node_line(k, nodes[k]) if kind == "node" else model.rel_line(k, rels[k]) for kind, k in order]
    return "\n".join(out) + "\n", None


def drop_tombstones(g, strict):
    """Remove tombstones from a loaded graph. In strict mode a reference to one is an error."""
    dead = {i for i, n in g["nodes"].items() if TOMB in n["labels"]}
    for rid, r in list(g["rels"].items()):
        if r["type"] == TOMB:
            del g["rels"][rid]
        elif r["src"] in dead or r["dst"] in dead:
            if strict:
                return None, f"relationship {rid.split('#')[0]} refers to deleted node"
            for end in ("src", "dst"):
                if r[end] in dead:
                    g["nodes"][r[end]] = {"labels": [], "props": {}}  # comes back as a placeholder
    for i in dead:
        if TOMB in g["nodes"][i]["labels"]:
            del g["nodes"][i]
    return g, ""


def read(cfg, repo, mode):
    text = cfg.gram_text(repo)
    path = repo + "-joined.gram"
    open(path, "w").write(text)
    errors, warnings, first = check(path)
    if mode == "combine" and errors and set(errors) == {"id.duplicate-definition"}:
        text, why = combine(text)
        if text is None:
            return None, "combine: " + why
        open(path, "w").write(text)
        errors, warnings, first = check(path)
    if errors:
        return None, first
    if mode != "lenient" and "id.reference-only" in warnings:
        return None, "strict: a node is referenced but never defined"
    g, err = dump(path)
    if g is None:
        return None, err
    return drop_tombstones(g, strict=(mode != "lenient"))


# ---- one run ---------------------------------------------------------------------------------------

MODES = ["lenient", "strict", "combine"]


def run_one(cfg, s, root):
    git = base_run.git
    repo = os.path.join(root, cfg.name, s["id"])
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q", "-b", "main")
    git(repo, "config", "user.name", "spike")
    git(repo, "config", "user.email", "spike@example.invalid")
    git(repo, "config", "merge.conflictstyle", "merge")
    base = model.apply(model.empty(), s["base"])
    cfg.write_base(repo, model.empty(), s["base"])
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "base")
    for side in ("a", "b"):
        git(repo, "checkout", "-q", "-b", side, "main")
        cfg.apply(repo, base, s[side])
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", side, "--allow-empty")
    git(repo, "checkout", "-q", "a")
    merge = git(repo, "merge", "-q", "--no-edit", "b", check=False)
    expect = s["expect"] if isinstance(s["expect"], str) else s["expect"][0]
    res = {"config": cfg.name, "layout": cfg.layout_name, "union": cfg.union, "tomb": cfg.tomb,
           "scenario": s["id"], "expect": expect, "outcomes": {}, "details": {}}
    if merge.returncode != 0:
        files, hunks, lines = base_run.conflict_stats(repo)
        res.update(merged=False, conflict_files=files)
        for m in MODES:
            res["outcomes"][m] = "git conflict"
        return res
    res["merged"] = True
    want = scenarios.expected(s)
    for m in MODES:
        got, err = read(cfg, repo, m)
        if got is None:
            res["outcomes"][m] = "check fails"
            res["details"][m] = err[:300]
        elif want is not None and model.canon(got) == model.canon(want):
            res["outcomes"][m] = "clean and correct"
        else:
            res["outcomes"][m] = "clean and wrong"
            try:
                ref = want or model.apply(model.apply(base, s["a"]), s["b"])
                res["details"][m] = model.diff_canon(model.canon(got), model.canon(ref))[:300]
            except KeyError:  # b's operations do not apply after a's (B2: edit a deleted node)
                res["details"][m] = "loaded: " + str(sorted(got["nodes"]))[:250]
    return res


LAYOUT_NAMES = ["line", "props-lead-sorted", "file-per-element", "file-per-element-props"]


def configs():
    by = {l.name: l for l in layouts.LAYOUTS}
    out = [Config(by[n], u, t) for n in LAYOUT_NAMES for u in (False, True) for t in (False, "all")]
    # Tombstones for deletions only: a rename leaves none, so git's rename detection can follow it.
    out += [Config(by[n], u, "delete") for n in LAYOUT_NAMES for u in (False, True)]
    return out


def main():
    global RELATE_GRAM
    tool, RELATE_GRAM, root = (os.path.abspath(a) for a in sys.argv[1:4])
    base_run.TOOL = tool
    only = sys.argv[4].split(",") if len(sys.argv) > 4 else None
    sonly = sys.argv[5].split(",") if len(sys.argv) > 5 else None
    results = []
    for cfg in configs():
        if only and cfg.name not in only:
            continue
        for sid, s in scenarios.S.items():
            if sonly and sid not in sonly:
                continue
            try:
                r = run_one(cfg, s, root)
            except Exception as e:  # noqa: BLE001
                r = {"config": cfg.name, "scenario": sid, "outcomes": {m: "HARNESS ERROR" for m in MODES},
                     "details": {"lenient": repr(e)[:400]}}
            results.append(r)
            print(f"{cfg.name:36} {sid:4} " + " | ".join(f"{r['outcomes'][m]:17}" for m in MODES)
                  + f"  {r.get('details', {})}"[:220], flush=True)
    json.dump(results, open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
