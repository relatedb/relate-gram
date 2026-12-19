"""Run the merge scenarios against each format under test, with plain `git merge`.

Usage: python3 run.py GRAMTOOL WORKDIR [ADAPTER...] [--only A1,B2]

For every adapter and scenario: write the base, commit; make branch a and branch b from it, apply each
side's operations, commit; merge b into a; then classify the result (section 2.6 of the note).
Writes results.json and results.md to WORKDIR.
"""

import json
import os
import re
import shutil
import subprocess
import sys

import model
import scenarios

TOOL = None


def sh(args, cwd, check=True):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise RuntimeError(f"{' '.join(args)} failed ({p.returncode}):\n{p.stdout}\n{p.stderr}")
    return p


def git(cwd, *args, check=True):
    return sh(["git", *args], cwd, check)


# ---- Cypher for each operation ----------------------------------------------------------------


def lit(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    return "'" + v.replace("\\", "\\\\").replace("'", "\\'") + "'"


def props_map(props, gram_id=None):
    items = [f"`@id`: {lit(gram_id)}"] if gram_id else []
    items += [f"`{k}`: {lit(v)}" for k, v in props.items()]
    return "{" + ", ".join(items) + "}"


def cypher(graph, op, gram):
    """Cypher for one op applied to `graph` (the state before it). `gram` also writes `@id`."""
    name, a = op[0], op[1:]
    if name == "node":
        i, labels, props = a
        return f"CREATE (:{':'.join(labels)} {props_map({'id': i, **props}, i if gram else None)})"
    if name == "rel":
        rid, typ, src, dst, props = a
        p = props if model.anon(rid) else {"id": rid, **props}
        gid = None if model.anon(rid) or not gram else rid
        return (f"MATCH (s {{id: {lit(src)}}}), (d {{id: {lit(dst)}}}) "
                f"CREATE (s)-[:{typ} {props_map(p, gid)}]->(d)")
    if name in ("set", "unset"):
        i = a[0]
        m = f"MATCH (x {{id: {lit(i)}}})" if model.is_node(graph, i) else f"MATCH ()-[x {{id: {lit(i)}}}]->()"
        return f"{m} SET x.`{a[1]}` = {lit(a[2])}" if name == "set" else f"{m} REMOVE x.`{a[1]}`"
    if name == "label":
        return f"MATCH (x {{id: {lit(a[0])}}}) SET x:{a[1]}"
    if name == "delnode":
        return f"MATCH (x {{id: {lit(a[0])}}}) DETACH DELETE x"
    if name == "delrel":
        return f"MATCH ()-[x {{id: {lit(a[0])}}}]->() DELETE x"
    if name == "rename":
        old, new = a
        extra = f", x.`@id` = {lit(new)}" if gram else ""
        return f"MATCH (x {{id: {lit(old)}}}) SET x.id = {lit(new)}{extra}"
    if name in ("retype", "move"):
        rid = a[0]
        r = graph["rels"][rid]
        typ = a[1] if name == "retype" else r["type"]
        dst = lit(a[1]) if name == "move" else lit(r["dst"])
        return (f"MATCH (s)-[x {{id: {lit(rid)}}}]->(), (d {{id: {dst}}}) "
                f"CREATE (s)-[y:{typ}]->(d) SET y = properties(x) DELETE x")
    raise ValueError(name)


# ---- gram text edits, as a person would make them -----------------------------------------------


def line_key(line):
    m = model.REL_LINE.match(line)
    if m:
        return ("rel", m.group("rid"), m.group("src"), m.group("dst"))
    m = model.NODE_LINE.match(line)
    if m:
        return ("node", m.group("id"))
    return None


def text_edit(lines, graph, op, placement):
    """Apply one op to the lines of a gram file. `graph` is the state before the op."""
    after = model.apply(graph, [op])
    name, a = op[0], op[1:]
    keys = [line_key(l) for l in lines]
    node_idx = [k for k, key in enumerate(keys) if key and key[0] == "node"]
    rel_idx = [k for k, key in enumerate(keys) if key and key[0] == "rel"]

    def find_node(i):
        return next(k for k in node_idx if keys[k][1] == i)

    def find_rel(rid):
        return next(k for k in rel_idx if keys[k][1] == rid)

    def insert(kind, key, text):
        idx = node_idx if kind == "node" else rel_idx
        if not idx:
            pos = (node_idx[-1] + 1) if kind == "node" and node_idx else len(lines)
            if kind == "rel":
                lines.append("")
                pos = len(lines)
            lines.insert(pos, text)
            return
        if placement == "sorted":
            sort_key = (lambda k: keys[k][1]) if kind == "node" else (lambda k: (keys[k][2], keys[k][1]))
            pos = next((k for k in idx if sort_key(k) > key), idx[-1] + 1)
        else:
            pos = idx[-1] + 1
        lines.insert(pos, text)

    if name in ("set", "unset", "label") and model.is_node(graph, a[0]):
        lines[find_node(a[0])] = model.node_line(a[0], after["nodes"][a[0]])
    elif name in ("set", "unset", "retype", "move"):
        lines[find_rel(a[0])] = model.rel_line(a[0], after["rels"][a[0]])
    elif name == "node":
        insert("node", a[0], model.node_line(a[0], after["nodes"][a[0]]))
    elif name == "rel":
        r = after["rels"][a[0]]
        insert("rel", (r["src"], a[0]), model.rel_line(a[0], r))
    elif name == "delnode":
        drop = {find_node(a[0])} | {k for k in rel_idx if a[0] in (keys[k][2], keys[k][3])}
        lines[:] = [l for k, l in enumerate(lines) if k not in drop]
    elif name == "delrel":
        del lines[find_rel(a[0])]
    elif name == "rename":
        old, new = a
        lines[find_node(old)] = model.node_line(new, after["nodes"][new])
        for k in rel_idx:
            if old in (keys[k][2], keys[k][3]):
                lines[k] = model.rel_line(keys[k][1], after["rels"][keys[k][1]])
    else:
        raise ValueError(name)


# ---- adapters -------------------------------------------------------------------------------------

GITIGNORE_STORE = ".relate.lock\n.relate.writer\n"


class GramExport:
    """relate-gram as it is today: Cypher on the loaded file, then export."""

    name = "gram-export"
    path = "data.gram"

    def write_base(self, repo, graph, ops):
        open(os.path.join(repo, self.path), "w").close()
        self.apply(repo, model.empty(), ops)

    def apply(self, repo, graph, ops):
        stmts, g = [], graph
        for op in ops:
            stmts.append(cypher(g, op, gram=True))
            g = model.apply(g, [op])
        f = os.path.join(repo, self.path)
        sh([TOOL, "gram-apply", f, f, *stmts], repo)

    def read(self, repo):
        p = sh([TOOL, "gram-dump", os.path.join(repo, self.path)], repo, check=False)
        if p.returncode != 0:
            return None, p.stderr.strip()
        return model.parse_export(p.stdout), ""


class GramText(GramExport):
    """A gram file edited by hand: each operation is a minimal line edit."""

    def __init__(self, placement):
        self.placement = placement
        self.name = f"gram-text-{placement}"

    def apply(self, repo, graph, ops):
        f = os.path.join(repo, self.path)
        lines = open(f).read().splitlines()
        g = graph
        for op in ops:
            text_edit(lines, g, op, self.placement)
            g = model.apply(g, [op])
        open(f, "w").write("\n".join(lines) + "\n")

    def write_base(self, repo, graph, ops):
        GramExport.write_base(self, repo, graph, ops)


class Store:
    """A Relate store written through Cypher (Relate 1.7), committed to git."""

    def __init__(self, codec, ignore_sidecar=False, ignore_views=False):
        self.codec = codec
        self.ignore_sidecar = ignore_sidecar
        self.ignore_views = ignore_views
        self.name = {"json": "relate-json", "markdown": "vault"}[codec] + ("-no-sidecar" if ignore_sidecar else "") + (
            "-no-views" if ignore_views else "")

    def write_base(self, repo, graph, ops):
        ignore = GITIGNORE_STORE + (".relate/\n" if self.ignore_sidecar else "") + (
            "index.md\nlog.md\n" if self.ignore_views else "")
        open(os.path.join(repo, ".gitignore"), "w").write(ignore)
        self.apply(repo, model.empty(), ops)

    def apply(self, repo, graph, ops):
        stmts, g = [], graph
        for op in ops:
            stmts.append(cypher(g, op, gram=False))
            g = model.apply(g, [op])
        sh([TOOL, "store-apply", os.path.join(repo, "store"), self.codec, *stmts], repo)

    def read(self, repo):
        copy = repo + ".read"
        shutil.rmtree(copy, ignore_errors=True)
        shutil.copytree(os.path.join(repo, "store"), copy)
        p = sh([TOOL, "store-dump", copy, self.codec], repo, check=False)
        shutil.rmtree(copy, ignore_errors=True)
        if p.returncode == 4:
            # The store opened, but its graph cannot be written with `id` as the identity: a node without
            # an `id` (a stub) or two nodes with one. The graph is wrong, not unreadable.
            return "wrong", p.stderr.strip()
        if p.returncode != 0:
            return None, p.stderr.strip()
        return model.parse_export(p.stdout), ""


ADAPTERS = {
    a.name: a
    for a in [GramText("end"), GramText("sorted"), GramExport(), Store("json"), Store("markdown"),
              Store("markdown", ignore_sidecar=True), Store("markdown", ignore_sidecar=True, ignore_views=True)]
}


# ---- running one scenario -------------------------------------------------------------------------


def conflict_stats(repo):
    files = git(repo, "diff", "--name-only", "--diff-filter=U").stdout.split()
    hunks = lines = 0
    for f in files:
        try:
            text = open(os.path.join(repo, f), errors="replace").read()
        except (IsADirectoryError, FileNotFoundError):
            continue
        hunks += text.count("\n<<<<<<< ") + text.startswith("<<<<<<< ")
        inside = False
        for l in text.splitlines():
            if l.startswith("<<<<<<< "):
                inside = True
            elif l.startswith(">>>>>>> "):
                inside = False
            elif inside and not l.startswith("=======") and not l.startswith("|||||||"):
                lines += 1
    return files, hunks, lines


def run_one(adapter, s, root):
    repo = os.path.join(root, adapter.name, s["id"])
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q", "-b", "main")
    git(repo, "config", "user.name", "spike")
    git(repo, "config", "user.email", "spike@example.invalid")
    git(repo, "config", "merge.conflictstyle", "merge")
    base = model.apply(model.empty(), s["base"])
    adapter.write_base(repo, model.empty(), s["base"])
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "base")
    for side in ("a", "b"):
        git(repo, "checkout", "-q", "-b", side, "main")
        adapter.apply(repo, base, s[side])
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", side, "--allow-empty")
    git(repo, "checkout", "-q", "a")
    merge = git(repo, "merge", "-q", "--no-edit", "b", check=False)
    result = {"adapter": adapter.name, "scenario": s["id"], "expect": s["expect"] if isinstance(s["expect"], str) else s["expect"][0]}
    if merge.returncode != 0:
        files, hunks, lines = conflict_stats(repo)
        result.update(merged=False, files=files, hunks=hunks, lines=lines)
        result["outcome"] = "false conflict" if result["expect"] == "clean" else "expected conflict"
        return result
    result["merged"] = True
    got, err = adapter.read(repo)
    want = scenarios.expected(s)
    if got == "wrong":
        result.update(outcome="clean, missed conflict" if result["expect"] == "conflict" else "clean and wrong",
                      detail=err.splitlines()[0][:300])
        return result
    if got is None:
        result.update(outcome="clean, does not load", detail=err.splitlines()[0][:300] if err else "")
        return result
    if want is not None and model.canon(got) == model.canon(want):
        result["outcome"] = "clean and correct"
        return result
    result["outcome"] = "clean, missed conflict" if result["expect"] == "conflict" else "clean and wrong"
    ref = want or model.apply(model.apply(base, s["a"]), s["b"])
    result["detail"] = model.diff_canon(model.canon(got), model.canon(ref))[:400]
    return result


EDITS = {
    "E1 no change": [],
    "E3 set one property": [("set", "ada", "role", "lead")],
    "E4 create one node": [("node", "dee", ["Person"], {"name": "Dee"})],
    "E4b create one relationship": [("rel", "k1", "KNOWS", "ada", "cy", {})],
}


def edit_metrics(adapter, root):
    """Files and lines changed in git by one small edit, from the scenario base."""
    out = {}
    base = model.apply(model.empty(), scenarios.BASE)
    for label, ops in EDITS.items():
        repo = os.path.join(root, "edits", adapter.name, label.split()[0])
        shutil.rmtree(repo, ignore_errors=True)
        os.makedirs(repo)
        git(repo, "init", "-q", "-b", "main")
        adapter.write_base(repo, model.empty(), scenarios.BASE)
        git(repo, "add", "-A")
        git(repo, "-c", "user.name=s", "-c", "user.email=s@x.invalid", "commit", "-q", "-m", "base")
        adapter.apply(repo, base, ops)
        git(repo, "add", "-A")
        stat = git(repo, "diff", "--cached", "--numstat").stdout.split("\n")
        rows = [r.split("\t") for r in stat if r.strip()]
        added = sum(int(r[0]) for r in rows if r[0] != "-")
        removed = sum(int(r[1]) for r in rows if r[1] != "-")
        out[label] = {"files": [r[2] for r in rows], "added": added, "removed": removed}
    return out


def main():
    global TOOL
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    only = next((a.split("=", 1)[1].split(",") for a in sys.argv[1:] if a.startswith("--only=")), None)
    TOOL, root = os.path.abspath(args[0]), os.path.abspath(args[1])
    names = args[2:] or list(ADAPTERS)
    if "--edits" in sys.argv:
        m = {n: edit_metrics(ADAPTERS[n], root) for n in names}
        json.dump(m, open(os.path.join(root, "edits.json"), "w"), indent=1)
        for n, e in m.items():
            for label, v in e.items():
                print(f"{n:28} {label:28} +{v['added']} -{v['removed']} {v['files']}")
        return
    results = []
    for n in names:
        for sid, s in scenarios.S.items():
            if only and sid not in only:
                continue
            try:
                r = run_one(ADAPTERS[n], s, root)
            except Exception as e:  # a harness failure is a result too, but a loud one
                r = {"adapter": n, "scenario": sid, "outcome": "HARNESS ERROR", "detail": str(e)[:500]}
            results.append(r)
            print(f"{n:28} {sid:4} {r['outcome']:26} {r.get('detail', '') or r.get('files', '')}", flush=True)
    json.dump(results, open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
