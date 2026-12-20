"""SPIKE-018: agent swarms on a 100,000-element graph (scenario series G1 and G2).

usage: run18.py WORK --layout L --n N [--slicing contiguous|scattered] [--overlap F]
                [--order sequential|tree] [--out results.jsonl]

The graph: 50,000 nodes `(p000123:Person {age, city, n, name})` and 50,000 relationships
`(p000123)-[r000123_0:KNOWS {since}]->(p…)`, one from each node.

The swarm: N agents, each given a slice of the nodes (and the relationship that starts at each).
Each agent edits a tenth of its slice, at least one element:
  60% set a node's age; 15% set a relationship's since; 15% create a node and a relationship from a
  node of the slice, identifiers under that node's (`p012300_a17_1`, `r012300_a17_1`, the
  hierarchical prefixes of SPIKE-013); 10% delete a relationship.
With --overlap F (series G2), each agent also edits F of its edit count of nodes another agent
already edited: half set the same property to another value (a real conflict), half set a different
property (`city`; independent, so a clean merge is right).

Each agent's edits are one commit on its own branch from the base, made with `git fast-import`.
The branches are merged into one with `git merge-tree --write-tree` (no checkout), one after another
or as a balanced tree. A conflicted merge is resolved as a careful agent would: every conflicted file
is replaced by its correct content for the branches merged so far (the later agent wins a real
conflict). Each conflict hunk is classed real (it holds an element both sides set the same property
of, to different values) or false. At the end the merged files are read and compared with the
expected graph.

Layouts (all gram, all `cat`-able):
  line          one file, one element per line, nodes then relationships, sorted by identifier
  line-driver   the same, merged with SPIKE-014's merge driver
  parts         256 partition files by identifier prefix, one element per line
  parts-driver  the same, with the driver
  elements      one file per element in 256 fan-out directories, one property per line, sorted keys,
                a blank line between properties (SPIKE-011's best merge form)
"""

import argparse
import bisect
import hashlib
import io
import json
import os
import random
import shutil
import subprocess
import sys
import tarfile
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
SPIKES = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(SPIKES, "SPIKE-012-union-merge", "harness"))
sys.path.insert(0, os.path.join(SPIKES, "SPIKE-011-gram-layouts", "harness"))
sys.path.insert(0, os.path.join(SPIKES, "SPIKE-010-merge-baseline", "harness"))
import layouts  # noqa: E402
import model  # noqa: E402
from run12 import collapse  # noqa: E402

DRIVER = os.path.abspath(os.path.join(SPIKES, "SPIKE-014-merge-driver", "harness", "driver.py"))
NODES = 50_000
PARTS = 256
PART_SIZE = -(-NODES // PARTS)
CITIES = ["Gent", "Graz", "Leeds", "Lyon", "Malmo", "Oslo", "Porto", "Turku"]
FIRST = ["Ada", "Alan", "Barbara", "Edsger", "Frances", "Grace", "John", "Ken", "Lin", "Mary"]
GIT = ["git", "-c", "user.name=spike", "-c", "user.email=spike@example.invalid", "-c", "gc.auto=0"]


# ---- the graph and its layouts --------------------------------------------------------------------

def base_graph():
    rng = random.Random(18)
    els = {}
    for i in range(NODES):
        els[f"p{i:06d}"] = ("node", {"labels": ["Person"], "props": {
            "age": 20 + i % 60, "city": rng.choice(CITIES), "n": i,
            "name": f"{rng.choice(FIRST)} {i}"}})
    for i in range(NODES):
        els[f"r{i:06d}_0"] = ("rel", {"type": "KNOWS", "src": f"p{i:06d}",
                                      "dst": f"p{rng.randrange(NODES):06d}",
                                      "props": {"since": 1990 + i % 35}})
    return els


class Layout:
    def __init__(self, name):
        self.name = name
        self.files = {"line": "one", "parts": "parts", "elements": "element"}[name.split("-")[0]]
        self.driver = name.endswith("-driver")

    def path(self, eid, kind):
        if self.files == "one":
            return "graph.gram"
        if self.files == "parts":
            return f"parts/{int(eid[1:7]) // PART_SIZE:03d}.gram"
        return f"{'nodes' if kind == 'node' else 'rels'}/{hashlib.sha1(eid.encode()).hexdigest()[:2]}/{eid}.gram"

    def block(self, eid, kind, el):
        if self.files == "element":
            return "\n".join(layouts.render(kind, eid, el, "props-lead", "sorted", True))
        return model.node_line(eid, el) if kind == "node" else model.rel_line(eid, el)

    @staticmethod
    def key(eid, kind):
        return (0 if kind == "node" else 1, eid)


class Files:
    """The base graph rendered by path, and the content of any path after some agents' edits."""

    def __init__(self, layout, els):
        self.layout, self.els = layout, els
        by = {}
        for eid, (kind, el) in els.items():
            by.setdefault(layout.path(eid, kind), []).append((Layout.key(eid, kind), eid))
        self.keys, self.blocks = {}, {}
        for p, items in by.items():
            items.sort()
            self.keys[p] = [k for k, _ in items]
            self.blocks[p] = [layout.block(eid, els[eid][0], els[eid][1]) for _, eid in items]

    def base_text(self, p):
        return getattr(self.layout, "sep", "\n").join(self.blocks[p]) + "\n"

    def text(self, p, ops):
        """Path p after the elementary ops (in order); None if the path ends up empty."""
        keys, blocks = self.keys.get(p, []), self.blocks.get(p, [])
        state = {}
        for op in ops:
            eid = op[1]
            if op[0] == "put":
                state[eid] = (op[2], op[3])
                continue
            cur = state[eid] if eid in state else self.els.get(eid)
            if op[0] == "del":
                state[eid] = None
            elif cur is not None:
                kind, el = cur
                el = {**el, "props": {**el["props"], op[2]: op[3]}}
                state[eid] = (kind, el)
        out = list(blocks)
        inserts = []
        for eid, v in state.items():
            kind = v[0] if v else self.els[eid][0]
            k = Layout.key(eid, kind)
            i = bisect.bisect_left(keys, k)
            if i < len(keys) and keys[i] == k:
                out[i] = None if v is None else self.layout.block(eid, *v)
            elif v is not None:
                inserts.append((i, k, self.layout.block(eid, *v)))
        if inserts:
            inserts.sort()
            merged, last = [], 0
            for i, _, b in inserts:
                merged.extend(out[last:i])
                merged.append(b)
                last = i
            merged.extend(out[last:])
            out = merged
        out = [b for b in out if b is not None]
        return getattr(self.layout, "sep", "\n").join(out) + "\n" if out else None


# ---- the swarm ------------------------------------------------------------------------------------

def swarm(n, slicing, overlap, seed):
    """Each agent's elementary ops: ("set", id, prop, value), ("put", id, kind, el), ("del", id)."""
    rng = random.Random(seed)
    order = list(range(NODES))
    if slicing == "scattered":
        rng.shuffle(order)
    bounds = [round(k * NODES / n) for k in range(n + 1)]
    agents, age_set = [], {}  # age_set: agent -> nodes it set the age of
    for a in range(n):
        sl = order[bounds[a]:bounds[a + 1]]
        k = max(1, round(len(sl) / 10))
        ops, chosen = [], rng.sample(sl, min(k, len(sl)))
        for j, num in enumerate(chosen):
            nid, rid, r = f"p{num:06d}", f"r{num:06d}_0", rng.random()
            if r < 0.6:
                ops.append(("set", nid, "age", 100 + rng.randrange(900)))
                age_set.setdefault(a, []).append(nid)
            elif r < 0.75:
                ops.append(("set", rid, "since", 2030 + rng.randrange(50)))
            elif r < 0.9:
                new = f"p{num:06d}_a{a}_{j}"
                ops.append(("put", new, "node", {"labels": ["Person"], "props": {
                    "age": 30, "city": "Oslo", "n": -1, "name": f"New {a} {j}"}}))
                ops.append(("put", f"r{num:06d}_a{a}_{j}", "rel", {
                    "type": "KNOWS", "src": nid, "dst": new, "props": {"since": 2026}}))
            else:
                ops.append(("del", rid))
        agents.append(ops)
    real, compatible = [], []
    if overlap and n > 1:
        for a in range(n):
            want = overlap * len(agents[a])
            m = int(want) + (rng.random() < want - int(want))
            for t in range(m):
                for _ in range(20):
                    b = rng.randrange(n)
                    if b != a and age_set.get(b):
                        break
                else:
                    continue
                nid = rng.choice(age_set[b])
                if t % 2 == 0:
                    agents[a].append(("set", nid, "age", 1000 + rng.randrange(900)))
                    real.append(nid)
                else:
                    agents[a].append(("set", nid, "city", "Bergen"))
                    compatible.append(nid)
    return agents, real, compatible


def expected_graph(els, agents):
    g = {k: (kind, {**el, "props": dict(el["props"])}) for k, (kind, el) in els.items()}
    for ops in agents:
        for op in ops:
            if op[0] == "put":
                g[op[1]] = (op[2], op[3])
            elif op[0] == "del":
                g.pop(op[1], None)
            elif op[1] in g:
                g[op[1]][1]["props"][op[2]] = op[3]
    return g


# ---- git ------------------------------------------------------------------------------------------

def git(repo, *args, input=None, check=True, env=None):
    r = subprocess.run(GIT + list(args), cwd=repo, input=input, capture_output=True, env=env)
    if check and r.returncode:
        raise SystemExit(f"git {args[:3]}: {r.stderr.decode()[:500]}")
    return r


def fast_import(repo, files, layout, agents, by_agent_path):
    """The base commit and one commit per agent, as one fast-import stream."""
    stamp = b"committer spike <spike@example.invalid> 1797600000 +0000\n"
    p = subprocess.Popen(GIT + ["fast-import", "--quiet", "--done"], cwd=repo, stdin=subprocess.PIPE)
    w = p.stdin.write

    def m(path, text):
        data = text.encode()
        w(b"M 100644 inline " + path.encode() + b"\ndata " + str(len(data)).encode() + b"\n" + data + b"\n")

    w(b"commit refs/heads/base\nmark :1\n" + stamp + b"data 4\nbase\n")
    for path in files.keys:
        m(path, files.base_text(path))
    w(b"\n")
    for a in range(len(agents)):
        w(f"commit refs/heads/a{a}\nmark :{a + 2}\n".encode() + stamp + f"data {len(str(a))}\n{a}\nfrom :1\n".encode())
        for path, ops in by_agent_path[a].items():
            text = files.text(path, ops)
            if text is None:
                w(b"D " + path.encode() + b"\n")
            else:
                m(path, text)
        w(b"\n")
    w(b"done\n")
    p.stdin.close()
    if p.wait():
        raise SystemExit("fast-import failed")


def hunks(text, owners=False):
    """The lines of each conflict hunk. With owners (layouts with one property per line, SPIKE-019),
    a hunk also gets the header line of the element it starts in, since its own lines may be only
    property lines."""
    out, cur, owner = [], None, None
    for line in text.splitlines():
        if line.startswith("<<<<<<< "):
            cur = [owner] if owners and owner else []
        elif line.startswith(">>>>>>> ") and cur is not None:
            out.append(cur)
            cur = None
        else:
            if line.startswith("("):
                owner = line
            if cur is not None:
                cur.append(line)
    return out


def ids_in(lines, path):
    ids = set()
    for line in lines:
        s = line.lstrip()
        if s.startswith("("):
            ids.add(s[1:].split(":")[0].split(")")[0])
        if ")-[" in s:
            ids.add(s.split(")-[")[1].split(":")[0])
    if path.startswith(("nodes/", "rels/")):
        ids.add(path.rsplit("/", 1)[1][:-5])
    return ids


class Merger:
    def __init__(self, repo, files, agents, real_nodes, env):
        self.repo, self.files, self.agents, self.env = repo, files, agents, env
        self.git_s = self.resolve_s = self.repack_s = 0.0
        self.merges = self.conflicted = self.hunks = self.real_hunks = 0
        self.false_hunks = self.tree_conflicts = 0
        self.real_caught = set()
        self.setters = {}  # (node, prop) -> {agent: value}, for the overlapped nodes only
        for a, ops in enumerate(agents):
            for op in ops:
                if op[0] == "set" and op[1] in real_nodes:
                    self.setters.setdefault((op[1], op[2]), {})[a] = op[3]
        self.ops_by_path = {}
        layout = files.layout
        for a, ops in enumerate(agents):
            for op in ops:
                kind = op[2] if op[0] == "put" else files.els.get(op[1], ("node",))[0]
                self.ops_by_path.setdefault(layout.path(op[1], kind), []).append((a, op))

    def is_real(self, ids, left, right):
        """Whether the hunk holds a real conflict; records every real node in it, not only the first."""
        real = False
        for eid in ids:
            for (nid, prop), who in self.setters.items():
                if nid != eid:
                    continue
                lv = {v for a, v in who.items() if a in left}
                rv = {v for a, v in who.items() if a in right}
                if lv and rv and lv != rv:
                    self.real_caught.add(nid)
                    real = True
        return real

    def loose_bytes(self):
        root = os.path.join(self.repo, ".git", "objects")
        return sum(e.stat().st_size for d in os.scandir(root) if len(d.name) == 2
                   for e in os.scandir(d.path))

    def merge(self, c1, c2, left, right):
        self.merges += 1
        if self.merges % 200 == 0 and self.loose_bytes() > 1e9:
            # Merged one-file blobs are 6 MB each: pack them (with deltas) to keep the disk in bounds.
            t = time.perf_counter()
            git(self.repo, "repack", "-d", "-q")
            self.repack_s += time.perf_counter() - t
        t = time.perf_counter()
        r = git(self.repo, "merge-tree", "--write-tree", "--name-only", "--no-messages", c1, c2,
                check=False, env=self.env)
        self.git_s += time.perf_counter() - t
        out = r.stdout.decode().splitlines()
        tree, paths = out[0], [x for x in out[1:] if x]
        if r.returncode not in (0, 1):
            raise SystemExit(r.stderr.decode())
        if r.returncode == 1:
            t = time.perf_counter()
            self.conflicted += 1
            group = left | right
            idx = os.path.join(self.repo, ".git", "spike-index")
            env = {**os.environ, "GIT_INDEX_FILE": idx}
            git(self.repo, "read-tree", tree, env=env)
            info = []
            for p in dict.fromkeys(paths):
                shown = git(self.repo, "cat-file", "-p", f"{tree}:{p}", check=False)
                hs = hunks(shown.stdout.decode(), getattr(self.files.layout, "owners", False)) if shown.returncode == 0 else []
                if not hs:
                    self.tree_conflicts += 1
                    hs = [[]]
                for h in hs:
                    self.hunks += 1
                    if self.is_real(ids_in(h, p), left, right):
                        self.real_hunks += 1
                    else:
                        self.false_hunks += 1
                ops = [op for a, op in sorted(self.ops_by_path.get(p, []), key=lambda x: x[0]) if a in group]
                text = self.files.text(p, ops) if (p in self.files.keys or ops) else None
                if text is None:
                    info.append(f"0 {'0' * 40}\t{p}")
                else:
                    blob = git(self.repo, "hash-object", "-w", "--stdin", input=text.encode()).stdout.decode().strip()
                    info.append(f"100644 {blob}\t{p}")
            git(self.repo, "update-index", "--index-info", input=("\n".join(info) + "\n").encode(), env=env)
            tree = git(self.repo, "write-tree", env=env).stdout.decode().strip()
            self.resolve_s += time.perf_counter() - t
        t = time.perf_counter()
        c = git(self.repo, "commit-tree", tree, "-p", c1, "-p", c2, "-m", "merge").stdout.decode().strip()
        self.git_s += time.perf_counter() - t
        return c


def read_graph(repo, commit):
    """Every element in the merged files, and any identifier defined twice."""
    tar = git(repo, "archive", "--format=tar", commit).stdout
    got, dup = {}, []
    with tarfile.open(fileobj=io.BytesIO(tar)) as tf:
        for m in tf:
            if not m.isfile() or not m.name.endswith(".gram"):
                continue
            for line in collapse(tf.extractfile(m).read().decode()):
                rm = model.REL_LINE.match(line)
                if rm:
                    eid, val = rm.group("rid"), ("rel", {"type": rm.group("type"), "src": rm.group("src"),
                                                        "dst": rm.group("dst"),
                                                        "props": model.parse_record(rm.group("rec"))})
                else:
                    nm = model.NODE_LINE.match(line)
                    if not nm:
                        dup.append(("unreadable", line[:80]))
                        continue
                    eid, val = nm.group("id"), ("node", {"labels": [x for x in nm.group("labels").split(":") if x],
                                                         "props": model.parse_record(nm.group("rec"))})
                if eid in got:
                    dup.append(("twice", eid))
                got[eid] = val
    return got, dup


def compare(got, want, real, agents):
    allowed = {}
    for ops in agents:
        for op in ops:
            if op[0] == "set" and op[1] in real:
                allowed.setdefault((op[1], op[2]), set()).add(op[3])
    wrong = []
    for eid in set(got) | set(want):
        if eid not in got or eid not in want:
            wrong.append(("missing" if eid not in got else "extra", eid))
            continue
        g, w = got[eid][1], want[eid][1]
        for k in set(g["props"]) | set(w["props"]):
            gv, wv = g["props"].get(k), w["props"].get(k)
            if gv != wv and gv not in allowed.get((eid, k), ()):
                wrong.append(("value", eid, k, gv, wv))
        if got[eid][0] == "rel" and (g["src"], g["dst"], g["type"]) != (w["src"], w["dst"], w["type"]):
            wrong.append(("ends", eid))
    return wrong


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--layout", required=True)
    ap.add_argument("--n", type=int, required=True)
    ap.add_argument("--slicing", default="contiguous")
    ap.add_argument("--overlap", type=float, default=0.0)
    ap.add_argument("--order", default="sequential")
    ap.add_argument("--out")
    ap.add_argument("--keep", action="store_true")
    a = ap.parse_args()
    t0 = time.perf_counter()
    layout = Layout(a.layout)
    els = base_graph()
    files = Files(layout, els)
    agents, real, compatible = swarm(a.n, a.slicing, a.overlap, seed=zlib.crc32(f"{a.n}/{a.slicing}/{a.overlap}".encode()))
    by_agent_path = []
    for ops in agents:
        d = {}
        for op in ops:
            kind = op[2] if op[0] == "put" else els.get(op[1], ("node",))[0]
            d.setdefault(layout.path(op[1], kind), []).append(op)
        by_agent_path.append(d)
    repo = os.path.join(a.work, f"{a.layout}-{a.n}-{a.slicing}-{a.overlap}-{a.order}")
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q")
    env = None
    if layout.driver:
        with open(os.path.join(repo, ".gitattributes"), "w") as f:
            f.write("*.gram merge=gram\n")
        env = {**os.environ, "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "merge.gram.driver",
               "GIT_CONFIG_VALUE_0": f"{sys.executable} {DRIVER} --layout line %O %A %B %P"}
    t = time.perf_counter()
    fast_import(repo, files, layout, agents, by_agent_path)
    build_s = time.perf_counter() - t
    pack = sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(os.path.join(repo, ".git", "objects")) for f in fs)
    merger = Merger(repo, files, agents, set(real), env)
    t = time.perf_counter()
    if a.order == "sequential":
        head, merged = "a0", {0}
        for i in range(1, a.n):
            head = merger.merge(head, f"a{i}", merged, {i})
            merged.add(i)
    else:
        level = [(f"a{i}", {i}) for i in range(a.n)]
        while len(level) > 1:
            nxt = []
            for k in range(0, len(level) - 1, 2):
                (c1, g1), (c2, g2) = level[k], level[k + 1]
                nxt.append((merger.merge(c1, c2, g1, g2), g1 | g2))
            if len(level) % 2:
                nxt.append(level[-1])
            level = nxt
        head = level[0][0]
    merge_s = time.perf_counter() - t
    got, dup = read_graph(repo, head)
    wrong = compare(got, expected_graph(els, agents), set(real), agents)
    res = {
        "layout": a.layout, "n": a.n, "slicing": a.slicing, "overlap": a.overlap, "order": a.order,
        "edits": sum(len(x) for x in agents), "real_overlaps": len(set(real)),
        "compatible_overlaps": len(set(compatible)),
        "merges": merger.merges, "conflicted_merges": merger.conflicted, "hunks": merger.hunks,
        "real_hunks": merger.real_hunks, "false_hunks": merger.false_hunks,
        "tree_conflicts": merger.tree_conflicts, "real_caught": len(merger.real_caught),
        "build_s": round(build_s, 2), "objects_mb": round(pack / 1e6, 1), "merge_s": round(merge_s, 2),
        "git_s": round(merger.git_s, 2), "resolve_s": round(merger.resolve_s, 2),
        "per_merge_ms": round(1000 * merger.git_s / max(1, merger.merges), 1),
        "repack_s": round(merger.repack_s, 1),
        "wrong": len(wrong), "wrong_sample": [list(map(str, w)) for w in wrong[:5]],
        "duplicates": len(dup), "dup_sample": [list(map(str, d)) for d in dup[:5]],
        "total_s": round(time.perf_counter() - t0, 1),
    }
    print(json.dumps(res))
    if a.out:
        with open(a.out, "a") as f:
            f.write(json.dumps(res) + "\n")
    if not a.keep:
        shutil.rmtree(repo, ignore_errors=True)


if __name__ == "__main__":
    main()
