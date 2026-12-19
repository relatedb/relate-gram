"""SPIKE-015: owned graphs, cross-graph relationships and proposals, under plain git.

Usage: python3 run15.py GRAMTOOL RELATE_GRAM WORKDIR [SCENARIO,...]

The dataset is split into named graphs, one file each (graphs/<g>.gram, one element per line, sorted).
Every identifier is qualified by its graph (`people.ada`), so `cat graphs/*.gram` is the whole dataset
and the strict check sees every reference. A graph that holds only relationships between elements of
other graphs is a bridge (`staffing`).

OWNERS names one writer per file, and `parent` the writer that may act for an absent owner. A writer
edits only its own files. To change an element of a graph it does not own, it appends a proposal to
its outbox (outbox/<w>.gram), a gram subject pattern whose member is the target:

  [a.p1:Proposal {to: hr, op: set, key: role, old: engineer, new: lead, version: 3f2a} | people.ada]

After the branches merge, each owner reads the proposals addressed to it, applies them by
compare-and-set (on the property's old value, or on the element's version), and appends a reply:

  [hr.r1:Reply {status: conflict, reason: "role: base engineer, now lead, proposed manager"} | b.p1]

A writer creates new elements in its own graph (`a.dee`); relationships it creates go there too,
whatever graphs their ends are in. A rename leaves an alias (`(people.ada:Moved {to: people.lovelace})`).
"""

import copy
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-012-union-merge", "harness"))

import run12  # noqa: E402
from run12 import base_run, model  # noqa: E402

scenarios = base_run.scenarios
MISSING = object()
MOVED = "Moved"
PARENT = "steward"


# ---- the world: graphs of qualified elements -------------------------------------------------------

def gname(qid):
    return qid.split(".", 1)[0] if "." in qid else qid


def strip(qid):
    return qid.split(".", 1)[1] if "." in qid else qid


def empty_world(names):
    return {g: model.empty() for g in names}


def find(world, qid):
    """(graph, kind, element) for a qualified identifier, or None."""
    g = world.get(gname(qid))
    if g is None:
        return None
    if qid in g["nodes"]:
        return gname(qid), "nodes", g["nodes"][qid]
    if qid in g["rels"]:
        return gname(qid), "rels", g["rels"][qid]
    return None


def resolve(world, qid, depth=0):
    f = find(world, qid)
    if f and f[1] == "nodes" and MOVED in f[2]["labels"] and depth < 10:
        return resolve(world, f[2]["props"]["to"], depth + 1)
    return qid


def digest(kind, el, end=lambda x: x):
    """A short version of an element's content, the same for a local view and the qualified world."""
    if kind == "nodes":
        body = (sorted(el["labels"]), sorted((k, repr(v)) for k, v in el["props"].items()))
    else:
        body = (el["type"], end(el["src"]), end(el["dst"]), sorted((k, repr(v)) for k, v in el["props"].items()))
    return hashlib.sha1(repr(body).encode()).hexdigest()[:6]


def graph_text(g):
    lines = [model.node_line(i, g["nodes"][i]) for i in sorted(g["nodes"])]
    lines += sorted(model.rel_line(r, g["rels"][r]) for r in g["rels"])
    return "".join(l + "\n" for l in lines)


def parse_graph(text):
    g, k = model.empty(), 0
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        m = model.REL_LINE.match(line)
        if m:
            k += 1
            props = model.parse_record(m.group("rec")) if m.group("rec") else {}
            rid = m.group("rid") or f"_anon{k}"
            g["rels"][rid] = {"type": m.group("type"), "src": m.group("src"), "dst": m.group("dst"), "props": props}
            continue
        m = model.NODE_LINE.match(line)
        if not m:
            raise ValueError(f"cannot read: {line}")
        props = model.parse_record(m.group("rec")) if m.group("rec") else {}
        g["nodes"][m.group("id")] = {"labels": [x for x in m.group("labels").split(":") if x], "props": props}
    return g


# ---- outboxes ----------------------------------------------------------------------------------------

ENTRY = re.compile(r"^\[(?P<id>[^:\s]+):(?P<kind>Proposal|Reply)\s*(?P<rec>\{.*?\})\s*\|\s*(?P<member>.*)\]$")


def entry_line(eid, kind, rec, member):
    return f"[{eid}:{kind}{model.fmt_record(rec)} | {member}]"


def read_outbox(text):
    out = []
    for line in text.splitlines():
        if not line.strip():
            continue
        m = ENTRY.match(line.strip())
        if not m:
            raise ValueError(f"cannot read outbox line: {line}")
        out.append({"id": m.group("id"), "kind": m.group("kind"),
                    "rec": model.parse_record(m.group("rec")), "member": m.group("member").strip()})
    return out


# ---- the repository ------------------------------------------------------------------------------------

class Repo:
    def __init__(self, path, graphs, owners, writers):
        self.path, self.owners, self.writers = path, owners, writers
        self.graphs = graphs

    def files(self):
        return {f"graphs/{g}.gram": self.owners[g] for g in self.graphs} | {
            f"outbox/{w}.gram": w for w in self.writers}

    def load(self):
        world = {}
        for g in self.graphs:
            world[g] = parse_graph(open(os.path.join(self.path, "graphs", f"{g}.gram")).read())
        boxes = {w: read_outbox(open(os.path.join(self.path, "outbox", f"{w}.gram")).read()) for w in self.writers}
        return world, boxes

    def save(self, world, appended):
        for g in self.graphs:
            open(os.path.join(self.path, "graphs", f"{g}.gram"), "w").write(graph_text(world[g]))
        for w, lines in appended.items():
            with open(os.path.join(self.path, "outbox", f"{w}.gram"), "a") as f:
                for l in lines:
                    f.write(l + "\n")

    def write_base(self, world):
        os.makedirs(os.path.join(self.path, "graphs"))
        os.makedirs(os.path.join(self.path, "outbox"))
        for w in self.writers:
            open(os.path.join(self.path, "outbox", f"{w}.gram"), "w").write("")
        self.save(world, {})
        lines = [f"{p} {o}" for p, o in sorted(self.files().items())] + [f"parent {PARENT}"]
        open(os.path.join(self.path, "OWNERS"), "w").write("\n".join(lines) + "\n")

    def commit(self, who, msg):
        base_run.git(self.path, "add", "-A")
        base_run.git(self.path, "-c", f"user.name={who}", "-c", f"user.email={who}@example.invalid",
                     "commit", "-q", "--allow-empty", "-m", msg)


# ---- placing the base graph -------------------------------------------------------------------------

def place(local, home=None):
    """Split a local graph into named graphs: people, projects, and the bridge staffing."""
    home = home or {}
    world = empty_world(["people", "projects", "staffing", "a", "b"])
    qmap = {}
    for i, n in local["nodes"].items():
        g = home.get(i) or ("projects" if "Project" in n["labels"] else "people")
        qmap[i] = f"{g}.{i}"
        world[g]["nodes"][qmap[i]] = copy.deepcopy(n)
    for rid, r in local["rels"].items():
        gs, gd = gname(qmap[r["src"]]), gname(qmap[r["dst"]])
        g = gs if gs == gd else "staffing"
        qmap[rid] = f"{g}.{rid}"
        world[g]["rels"][qmap[rid]] = {**copy.deepcopy(r), "src": qmap[r["src"]], "dst": qmap[r["dst"]]}
    return world, qmap


OWNERSHIP = {
    "O1": {"people": "hr", "projects": "pm", "staffing": "pm", "a": "a", "b": "b"},  # neither writer owns the base
    "O2": {"people": "a", "projects": "a", "staffing": "a", "a": "a", "b": "b"},     # writer a owns the base
}
WRITERS = ["a", "b", "hr", "pm", PARENT]


# ---- a writer's branch -----------------------------------------------------------------------------

def direct(world, qop, cascade_owner=None):
    """Apply an operation on qualified identifiers to the world. Returns qualified ids deleted."""
    name, args = qop[0], qop[1:]
    if name in ("set", "unset", "label"):
        f = find(world, args[0])
        el = f[2]
        if name == "set":
            el["props"][args[1]] = args[2]
        elif name == "unset":
            el["props"].pop(args[1], None)
        elif args[1] not in el["labels"]:
            el["labels"].append(args[1])
    elif name == "delete":
        g, kind, _ = find(world, args[0])
        del world[g][kind][args[0]]
    elif name == "retype":
        find(world, args[0])[2]["type"] = args[1]
    elif name == "move":
        find(world, args[0])[2]["dst"] = args[1]
    elif name == "rename":
        old, new = args
        g = gname(old)
        n = world[g]["nodes"].pop(old)
        n["props"]["id"] = strip(new)
        world[gname(new)]["nodes"][new] = n
        world[g]["nodes"][old] = {"labels": [MOVED], "props": {"to": new}}
    elif name == "create":
        qid, kind, el = args
        world[gname(qid)][kind][qid] = el
    else:
        raise ValueError(name)


class Branch:
    """Turns a scenario's operations into direct edits and proposals for one writer."""

    def __init__(self, w, world, qmap, base_local, owners, cas, boxes):
        self.w, self.world, self.qmap, self.owners, self.cas = w, world, dict(qmap), owners, cas
        self.view = copy.deepcopy(base_local)
        self.out = []
        self.seq = len(boxes.get(w, []))  # one sequence over the outbox's entries, without gaps
        self.proposals = 0

    def owns(self, qid):
        return self.owners.get(gname(qid)) == self.w

    def propose(self, qid, rec, member=None, local=None):
        self.seq += 1
        self.proposals += 1
        rec = {"to": self.owners[gname(qid)], **rec}
        if local is not None and "version" not in rec:
            kind = "nodes" if local in self.view["nodes"] else "rels"
            if self.cas == "element" or (self.cas == "hybrid" and kind == "rels"):
                rec["version"] = digest(kind, self.view[kind][local])
        self.out.append(entry_line(f"{self.w}.p{self.seq}", "Proposal", rec, member or qid))

    def edit(self, qid, qop, rec, local, force):
        if force or self.owns(qid):
            direct(self.world, qop)
        else:
            self.propose(qid, rec, local=local)

    def run(self, actions):
        for act in actions:
            kind, op = act[0], act[1]
            force = kind == "force"
            if kind == "move":
                self.move(*act[1:])
                continue
            self.apply(op, force)
            self.view = model.apply(self.view, [op])

    def apply(self, op, force):
        name, w, q = op[0], self.w, self.qmap
        if name == "node":
            i, labels, props = op[1:]
            q[i] = f"{w}.{i}"
            self.world[w]["nodes"][q[i]] = {"labels": list(labels), "props": {"id": i, **props}}
        elif name == "rel":
            rid, typ, src, dst, props = op[1:]
            key = f"_{w}{rid}" if model.anon(rid) else f"{w}.{rid}"
            q[rid] = key
            p = dict(props) if model.anon(rid) else {"id": rid, **props}
            self.world[w]["rels"][key] = {"type": typ, "src": q[src], "dst": q[dst], "props": p}
        elif name in ("set", "unset"):
            t, k = op[1], op[2]
            el = self.view["nodes"].get(t) or self.view["rels"][t]
            rec = {"op": name, "key": k}
            if k in el["props"]:
                rec["old"] = el["props"][k]
            if name == "set":
                rec["new"] = op[3]
            self.edit(q[t], (name, q[t], *op[2:]), rec, t, force)
        elif name == "label":
            self.edit(q[op[1]], ("label", q[op[1]], op[2]), {"op": "label", "new": op[2]}, op[1], force)
        elif name == "delnode":
            t = op[1]
            ver = digest("nodes", self.view["nodes"][t])
            for rid, r in self.view["rels"].items():
                if t in (r["src"], r["dst"]):
                    rv = digest("rels", r)
                    self.edit(q[rid], ("delete", q[rid]), {"op": "delete", "version": rv}, rid, force)
            self.edit(q[t], ("delete", q[t]), {"op": "delete", "version": ver}, t, force)
        elif name == "delrel":
            rid = op[1]
            rv = digest("rels", self.view["rels"][rid])
            self.edit(q[rid], ("delete", q[rid]), {"op": "delete", "version": rv}, rid, force)
        elif name == "retype":
            rid = op[1]
            old = self.view["rels"][rid]["type"]
            self.edit(q[rid], ("retype", q[rid], op[2]), {"op": "retype", "old": old, "new": op[2]}, rid, force)
        elif name == "move":
            rid, dst = op[1], op[2]
            old = q[self.view["rels"][rid]["dst"]]
            self.edit(q[rid], ("move", q[rid], q[dst]), {"op": "move", "old": old, "new": q[dst]}, rid, force)
        elif name == "rename":
            old, new = op[1], op[2]
            qold = q[old]
            qnew = f"{gname(qold)}.{new}"
            q[new] = qnew
            self.edit(qold, ("rename", qold, qnew), {"op": "rename", "new": qnew}, old, force)
        else:
            raise ValueError(name)

    def move(self, local, to_graph):
        """Hand one of the writer's own nodes to another graph: an alias here, a create proposal there."""
        qold = self.qmap[local]
        assert self.owns(qold)
        n = self.world[gname(qold)]["nodes"][qold]
        qnew = f"{to_graph}.{local}"
        self.world[gname(qold)]["nodes"][qold] = {"labels": [MOVED], "props": {"to": qnew}}
        member = model.node_line(qnew, n)
        self.propose(qnew, {"op": "create"}, member=member)
        self.qmap[local] = qnew


# ---- owners --------------------------------------------------------------------------------------------

def replied(boxes):
    return {e["member"] for es in boxes.values() for e in es if e["kind"] == "Reply"}


def pending(boxes):
    done = replied(boxes)
    return [e for w in sorted(boxes) for e in boxes[w] if e["kind"] == "Proposal" and e["id"] not in done]


def process(world, owners, actor, props, cas, seq0):
    """An owner (or the parent acting for one) applies proposals. Returns new outbox lines."""
    lines, seq, fwd = [], seq0, 0
    deleted_by_this_batch = set()

    def reply(pid, status, reason=None):
        nonlocal seq
        seq += 1
        rec = {"status": status} | ({"reason": reason} if reason else {})
        lines.append(entry_line(f"{actor}.r{seq}", "Reply", rec, pid))

    for p in props:
        rec, op = p["rec"], p["rec"]["op"]
        if op == "create":
            m = model.NODE_LINE.match(p["member"])
            qid = m.group("id")
            if find(world, qid):
                reply(p["id"], "conflict", f"{qid} exists")
                continue
            el = {"labels": [x for x in m.group("labels").split(":") if x],
                  "props": model.parse_record(m.group("rec")) if m.group("rec") else {}}
            direct(world, ("create", qid, "nodes", el))
            reply(p["id"], "applied")
            continue
        target = resolve(world, p["member"])
        if owners.get(gname(target)) != rec["to"]:
            fwd += 1  # the element now lives in another graph: pass the proposal on
            seq += 1
            new_to = owners[gname(target)]
            lines.append(entry_line(f"{actor}.p{seq}", "Proposal", {**rec, "to": new_to, "via": p["id"]}, target))
            reply(p["id"], "forwarded", f"to {new_to}")
            continue
        f = find(world, target)
        if f is None:
            if op == "delete":
                reply(p["id"], "applied", "already gone")
            else:
                reply(p["id"], "conflict", f"{p['member']} is gone")
            continue
        g, kind, el = f
        cas_here = "element" if cas == "element" or (cas == "hybrid" and kind == "rels") else "property"
        end = lambda x: strip(resolve(world, x))  # noqa: E731
        version_ok = "version" not in rec or digest(kind, el, end) == rec["version"]
        if op in ("set", "unset", "label"):
            key = rec.get("key")
            cur = el["props"].get(key, MISSING) if op != "label" else None
            new = rec.get("new", MISSING)
            if op == "label":
                done = new in el["labels"]
                ok = version_ok
            else:
                done = cur == new
                ok = version_ok if cas_here == "element" else cur == rec.get("old", MISSING)
            if done:
                reply(p["id"], "applied", "already so")
            elif ok:
                direct(world, (op, target, key, new) if op == "set" else (op, target, key) if op == "unset"
                       else ("label", target, new))
                reply(p["id"], "applied")
            else:
                show = lambda v: "absent" if v is MISSING else v  # noqa: E731
                why = (f"{key}: base {show(rec.get('old', MISSING))}, now {show(cur)}, proposed {show(new)}"
                       if op != "label" and cas_here == "property" else f"{target} changed since proposed")
                reply(p["id"], "conflict", why)
        elif op == "delete":
            if version_ok:
                direct(world, ("delete", target))
                deleted_by_this_batch.add(target)
                reply(p["id"], "applied")
            else:
                reply(p["id"], "conflict", f"{target} changed since proposed")
        elif op in ("retype", "move"):
            field = "type" if op == "retype" else "dst"
            cur = el[field]
            if cur == rec["new"]:
                reply(p["id"], "applied", "already so")
            elif (version_ok if cas_here == "element" else cur == rec["old"]):
                direct(world, (op, target, rec["new"]))
                reply(p["id"], "applied")
            else:
                reply(p["id"], "conflict", f"{field}: base {rec['old']}, now {cur}, proposed {rec['new']}")
        elif op == "rename":
            if find(world, rec["new"]):
                reply(p["id"], "conflict", f"{rec['new']} exists")
            else:
                direct(world, ("rename", target, rec["new"]))
                reply(p["id"], "applied")
        else:
            reply(p["id"], "conflict", f"unknown op {op}")
    # An owner deleting a node also deletes the relationships to it in graphs it owns.
    on_behalf = props[0]["rec"]["to"] if props else actor
    for g, owner in owners.items():
        if owner != on_behalf:
            continue
        for rid, r in list(world[g]["rels"].items()):
            if r["src"] in deleted_by_this_batch or r["dst"] in deleted_by_this_batch:
                del world[g]["rels"][rid]
    return lines, fwd


# ---- checks ---------------------------------------------------------------------------------------------

def ownership_violations(repo, owners_file, base_rev):
    owned = {}
    parent = None
    for line in open(owners_file).read().splitlines():
        a, b = line.split()
        if a == "parent":
            parent = b
        else:
            owned[a] = b
    out = base_run.git(repo, "log", "--no-merges", "--format=%H %an", f"{base_rev}..HEAD").stdout.split("\n")
    bad = []
    for line in filter(None, out):
        sha, who = line.split()
        files = base_run.git(repo, "show", "--name-only", "--format=", sha).stdout.split()
        for f in files:
            if who != parent and owned.get(f) != who:
                bad.append(f"{who} changed {f}")
    return bad


def strict(repo_path, graphs):
    """The strict check over all graphs joined by `cat`, plus: every alias points at a defined node.
    Returns (graph with aliases resolved and identifiers qualified, None) or (None, reason)."""
    text = "".join(open(os.path.join(repo_path, "graphs", f"{g}.gram")).read() for g in graphs)
    path = repo_path + "-joined.gram"
    open(path, "w").write(text)
    errors, warnings, first = run12.check(path)
    if errors:
        return None, first
    if "id.reference-only" in warnings:
        p = subprocess.run([run12.RELATE_GRAM, "check", path], capture_output=True, text=True)
        refs = re.findall(r"`([^`]+)` is referenced but never defined", p.stdout + p.stderr)
        return None, "dangling reference: " + ", ".join(refs)
    g, err = run12.dump(path)
    if g is None:
        return None, err
    aliases = {i: n["props"]["to"] for i, n in g["nodes"].items() if MOVED in n["labels"]}
    for i, to in aliases.items():
        seen = 0
        while to in aliases and seen < 10:
            to, seen = aliases[to], seen + 1
        if to not in g["nodes"]:
            return None, f"alias {i} points at {to}, which is not defined"
        aliases[i] = to
    for i in aliases:
        del g["nodes"][i]
    for r in g["rels"].values():
        r["src"], r["dst"] = aliases.get(r["src"], r["src"]), aliases.get(r["dst"], r["dst"])
    return g, None


def canon_stripped(g):
    nodes = sorted((strip(i), tuple(sorted(n["labels"])), tuple(sorted(n["props"].items())))
                   for i, n in g["nodes"].items())
    rels = sorted((r["type"], strip(r["src"]), strip(r["dst"]), tuple(sorted(r["props"].items())))
                  for r in g["rels"].values())
    return {"nodes": nodes, "rels": rels}


# ---- one run ------------------------------------------------------------------------------------------------

class Config:
    def __init__(self, ownership, cas, absent=(), escalate=False):
        self.ownership, self.cas, self.absent, self.escalate = ownership, cas, set(absent), escalate
        self.name = f"{ownership}-{cas}" + (f"-absent-{'-'.join(sorted(absent))}" if absent else "") + (
            "-escalate" if escalate else "")


def run_one(cfg, s, root):
    owners = OWNERSHIP[cfg.ownership]
    path = os.path.join(root, cfg.name, s["id"])
    shutil.rmtree(path, ignore_errors=True)
    os.makedirs(path)
    git = base_run.git
    git(path, "init", "-q", "-b", "main")
    git(path, "config", "merge.conflictstyle", "merge")
    git(path, "config", "user.name", "integrator")  # who merges; not a writer
    git(path, "config", "user.email", "integrator@example.invalid")
    base_local = model.apply(model.empty(), s["base"])
    world, qmap = place(base_local, s.get("home"))
    repo = Repo(path, list(world), owners, WRITERS)
    repo.write_base(world)
    repo.commit(PARENT, "base")
    base_rev = git(path, "rev-parse", "HEAD").stdout.strip()
    res = {"config": cfg.name, "scenario": s["id"], "expect": s["expect"] if isinstance(s["expect"], str)
           else s["expect"][0], "proposals": 0, "rounds": 0, "owner_commits": 0, "transient": [],
           "conflicts": [], "forwarded": 0}
    for side in ("a", "b"):
        git(path, "checkout", "-q", "-b", side, "main")
        w, boxes = repo.load()
        br = Branch(side, w, qmap, base_local, owners, cfg.cas, boxes)
        br.run(s[side])
        res["proposals"] += br.proposals
        repo.save(br.world, {side: br.out})
        repo.commit(side, f"{side}: {s['title']}")
    git(path, "checkout", "-q", "main")
    git(path, "merge", "-q", "--no-ff", "--no-edit", "a")
    m = git(path, "merge", "-q", "--no-ff", "--no-edit", "b", check=False)
    if m.returncode != 0:
        res["outcome"] = "git conflict"
        return res
    bad = ownership_violations(path, os.path.join(path, "OWNERS"), base_rev)
    res["violations"] = bad
    g0, why0 = strict(path, repo.graphs)
    if g0 is None:
        res["transient"].append(f"after merge: {why0}")
    # Owners take turns, a round at a time, until nothing is pending.
    order = sorted(set(owners.values()))
    for rnd in range(1, 6):
        world, boxes = repo.load()
        if not pending(boxes):
            break
        res["rounds"] = rnd
        for owner in order:
            world, boxes = repo.load()
            mine = [p for p in pending(boxes) if p["rec"]["to"] == owner]
            if not mine:
                continue
            actor = owner
            if owner in cfg.absent:
                if not (cfg.escalate and rnd >= 2):
                    continue
                actor = PARENT
            seq0 = len(boxes[actor])
            lines, fwd = process(world, owners, actor, mine, cfg.cas, seq0)
            res["forwarded"] += fwd
            for l in lines:
                e = read_outbox(l)[0]
                if e["kind"] == "Reply" and e["rec"]["status"] == "conflict":
                    res["conflicts"].append(f"{actor} on {e['member']}: {e['rec'].get('reason', '')}")
            repo.save(world, {actor: lines})
            repo.commit(actor, f"{actor}: proposals, round {rnd}")
            res["owner_commits"] += 1
            g1, why1 = strict(path, repo.graphs)
            if g1 is None:
                res["transient"].append(f"round {rnd}, after {actor}: {why1}")
    world, boxes = repo.load()
    left = pending(boxes)
    res["pending"] = [p["id"] for p in left]
    got, why = strict(path, repo.graphs)
    res["final_check"] = why
    want = s.get("want")
    if want is None:
        want_graph = scenarios.expected({**s, "a": s.get("raw_a", s["a"]), "b": s.get("raw_b", s["b"])})
        want = model.canon(want_graph) if want_graph is not None else None
    if bad:
        res["outcome"] = "ownership check fails"
    elif res["conflicts"]:
        res["outcome"] = "reported to owner"
    elif left:
        res["outcome"] = "pending"
    elif got is None:
        res["outcome"] = "check fails"
        res["detail"] = why[:300]
    elif want is not None and canon_stripped(got) == want:
        res["outcome"] = "clean and correct"
    else:
        res["outcome"] = "clean and wrong"
        if want is not None:
            res["detail"] = model.diff_canon(canon_stripped(got), want)[:300]
        else:
            res["detail"] = "loaded: " + str(sorted(got["nodes"]))[:250]
    return res


# ---- scenarios --------------------------------------------------------------------------------------------

def series_ac():
    """Series A to C of the note, each operation wrapped as an action."""
    out = {}
    for sid, s in scenarios.S.items():
        t = dict(s)
        t["a"] = [("op", op) for op in s["a"]]
        t["b"] = [("op", op) for op in s["b"]]
        t["raw_a"], t["raw_b"] = s["a"], s["b"]
        if sid == "B4":  # two writers, two graphs: a.dee and b.dee are two elements
            base = model.apply(model.empty(), s["base"])
            ga = model.canon(model.apply(base, s["a"]))
            gb = model.canon(model.apply(base, s["b"]))
            t["want"] = {"nodes": sorted(set(ga["nodes"]) | set(gb["nodes"])), "rels": ga["rels"]}
            t["expect"] = "clean"
        out[sid] = t
    return out


def expected_from(base_ops, ops):
    return model.canon(model.apply(model.apply(model.empty(), base_ops), ops))


B = scenarios.BASE
P5_BASE = B + [("node", "dee", ["Person"], {"name": "Dee"}), ("rel", "w5", "WORKS_ON", "dee", "gram", {})]
EXTRA = {
    # an element moves to another owner while another writer refers to it and edits it
    "P5": {"id": "P5", "title": "a hands its node dee to people; b relates to it and edits it",
           "base": P5_BASE, "home": {"dee": "a"}, "expect": "clean",
           "a": [("move", "dee", "people")],
           "b": [("op", ("rel", "k1", "KNOWS", "cy", "dee", {})), ("op", ("set", "dee", "role", "lead"))],
           "want": expected_from(P5_BASE, [("rel", "k1", "KNOWS", "cy", "dee", {}), ("set", "dee", "role", "lead")])},
    # a commit that changes a graph its writer does not own
    "P7": {"id": "P7", "title": "a edits people directly; b proposes as usual",
           "base": B, "expect": "conflict",
           "a": [("force", ("set", "ada", "role", "lead"))],
           "b": [("op", ("set", "relate", "status", "active"))]},
    # annotations as a graph of their own: a annotates ada, b has ada deleted
    "D8": {"id": "D8", "title": "a annotates ada from its own graph; b proposes deleting ada",
           "base": B, "expect": "conflict",
           "a": [("op", ("node", "n1", ["Note"], {"text": "check role"})),
                 ("op", ("rel", "k1", "ANNOTATES", "n1", "ada", {}))],
           "b": [("op", ("delnode", "ada"))]},
}


def configs():
    return [Config(o, c) for o in ("O1", "O2") for c in ("property", "hybrid", "element")]


def main():
    tool, rg, root = (os.path.abspath(a) for a in sys.argv[1:4])
    base_run.TOOL, run12.RELATE_GRAM = tool, rg
    only = sys.argv[4].split(",") if len(sys.argv) > 4 else None
    jobs = []
    ac = series_ac()
    for cfg in configs():
        for sid, s in ac.items():
            jobs.append((cfg, s))
        if cfg.ownership == "O1":
            for sid, s in EXTRA.items():
                jobs.append((cfg, s))
    # an absent owner, with and without escalation to the parent (A1, where hr must apply a's proposal)
    for esc in (False, True):
        jobs.append((Config("O1", "property", absent={"hr"}, escalate=esc), {**ac["A1"], "id": "P4"}))
    results = []
    for cfg, s in jobs:
        if only and s["id"] not in only:
            continue
        try:
            r = run_one(cfg, s, root)
        except Exception as e:  # noqa: BLE001
            import traceback
            r = {"config": cfg.name, "scenario": s["id"], "outcome": "HARNESS ERROR",
                 "detail": traceback.format_exc()[-600:]}
        results.append(r)
        print(f"{cfg.name:28} {s['id']:4} {r['outcome']:22} rounds={r.get('rounds')} "
              f"commits={r.get('owner_commits')} props={r.get('proposals')} "
              f"transient={len(r.get('transient', []))} {r.get('conflicts') or r.get('detail') or ''}"[:260],
              flush=True)
    json.dump(results, open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
