"""SPIKE-013: identity schemes under concurrent creation and renaming.

Usage: python3 run13.py GRAMTOOL RELATE_GRAM WORKDIR [SCHEME,...] [SCENARIO,...]

A scenario is written once over *handles* (names for entities that exist only in the harness).
An identity scheme turns each handle into a gram identifier when the entity is created, on the
branch that creates it. The same scenario therefore produces different files under each scheme,
and the merged result is compared by meaning: node identifiers and `id` properties are ignored,
nodes are compared by labels and properties, relationships by type, ends and properties.

Merge setups (from SPIKE-012), all read with the strict check:
  elements  one file per element, one property per line, plain git, tombstones for deletions
  line      one file, one element per line, plain git
  union     one file, one element per line, merge=union, tombstones
"""

import collections
import copy
import hashlib
import json
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-012-union-merge", "harness"))

import run12  # noqa: E402
from run12 import base_run, layouts, model  # noqa: E402

ALIAS = "Moved"


def sha(s, n=12):
    return hashlib.sha1(s.encode()).hexdigest()[:n]


def slug(name):
    return re.sub(r"[^a-z0-9_]", "_", name.lower())


# ---- identity schemes --------------------------------------------------------------------------------

# Every writer in the scenarios, in a fixed order. `a1` and `a2` are sub-agents of `a` (scenario I9).
WRITERS = ["m", "a", "b", "a1", "a2", "b1", "b2"]
# A flat allocation: one letter per writer, handed out by a central allocator.
LETTER = dict(zip(WRITERS, "mabcdef"))
# The same without an allocator: each writer names its sub-agents' letters from what it can see,
# so the two writers both pick the next free letters, `c` and `d`.
LOCAL_LETTER = {"m": "m", "a": "a", "b": "b", "a1": "c", "a2": "d", "b1": "c", "b2": "d"}
# A hierarchical allocation: a writer hands its sub-agents prefixes under its own.
PATH = {"m": "p0", "a": "p1", "b": "p2", "a1": "p1_1", "a2": "p1_2", "b1": "p2_1", "b2": "p2_2"}


class Scheme:
    """Mints identifiers. `state` is per branch: a copy is taken when a branch starts."""

    rename_changes_id = False  # True when the identifier is derived from the name

    def __init__(self, name, alias=False):
        self.name, self.alias = name, alias

    def node_id(self, st, writer, labels, props):
        raise NotImplementedError

    def rel_id(self, st, writer, typ, src, dst, props):
        raise NotImplementedError


class Sequential(Scheme):
    """relate-gram export's generated identifiers: one counter per kind, continued on each branch."""

    def node_id(self, st, w, labels, props):
        st["n"] = st.get("n", 0) + 1
        return f"n{st['n'] - 1}"

    def rel_id(self, st, w, typ, src, dst, props):
        st["r"] = st.get("r", 0) + 1
        return f"r{st['r'] - 1}"


class Written(Scheme):
    """A person picks a readable identifier once (here: the name, lowercased) and keeps it.
    Relationships are written without an identifier."""

    def node_id(self, st, w, labels, props):
        return slug(props["name"])

    def rel_id(self, st, w, typ, src, dst, props):
        st["anon"] = st.get("anon", 0) + 1
        return f"_{w}{st['anon']}"  # anonymous: a harness handle, not written to the file


class KeyName(Written):
    """The identifier is the name (as the markdown vault names files): it changes when the name does.
    A relationship's identifier is its natural key."""

    rename_changes_id = True

    def rel_id(self, st, w, typ, src, dst, props):
        return f"{src}_{typ.lower()}_{dst}"


class ContentHash(Scheme):
    """A hash of the element's content when it was created, kept afterwards."""

    def node_id(self, st, w, labels, props):
        return "h" + sha(json.dumps([sorted(labels), sorted(props.items())]))

    def rel_id(self, st, w, typ, src, dst, props):
        return "h" + sha(json.dumps([typ, src, dst, sorted(props.items())]))


class Random(Scheme):
    """A random identifier (reproducible here: a hash of writer and counter)."""

    def node_id(self, st, w, labels, props):
        st["k"] = st.get("k", 0) + 1
        return "x" + sha(f"random|{w}|{st['k']}")

    rel_id = lambda self, st, w, *a: self.node_id(st, w, None, None)  # noqa: E731


class TimeOrdered(Scheme):
    """A time prefix and a random suffix (ULID, UUIDv7): identifiers sort by creation time.
    The writers' clocks interleave: after the base, each writer creates at its own ticks."""

    def node_id(self, st, w, labels, props):
        key = "t" + w
        start = 0 if w == "m" else 1000 + WRITERS.index(w)
        st[key] = st.get(key, start) + (1 if w == "m" else len(WRITERS))
        return f"u{st[key]:06d}" + sha(f"time|{w}|{st[key]}", 6)

    rel_id = lambda self, st, w, *a: self.node_id(st, w, None, None)  # noqa: E731


class WriterPrefixed(Scheme):
    """A counter per writer, prefixed by a letter a central allocator gave the writer."""

    letters = LETTER

    def node_id(self, st, w, labels, props):
        p = self.letters.get(w, w)
        st[p] = st.get(p, 0) + 1
        return f"{p}{st[p]}"

    def rel_id(self, st, w, *a):
        p = self.letters[w] + "r"
        st[p] = st.get(p, 0) + 1
        return f"{p}{st[p]}"


class WriterPrefixedLocal(WriterPrefixed):
    """Writer-prefixed, with sub-agents' letters chosen by their writer, without an allocator."""

    letters = LOCAL_LETTER


class HierPrefix(Scheme):
    """A counter under a hierarchical prefix: `p1_2_7` is the 7th element of writer `p1`'s second
    sub-agent. A writer delegates prefixes under its own without asking anyone."""

    def node_id(self, st, w, labels, props):
        p = PATH[w]
        st[p] = st.get(p, 0) + 1
        return f"{p}_{st[p]}"

    rel_id = lambda self, st, w, *a: HierPrefix.node_id(self, st, w, None, None)  # noqa: E731


SCHEMES = [
    Sequential("sequential"),
    Written("written"),
    KeyName("key-name"),
    KeyName("key-name+alias", alias=True),
    ContentHash("content-hash"),
    Random("random"),
    TimeOrdered("time-ordered"),
    WriterPrefixed("writer-prefixed"),
    WriterPrefixedLocal("writer-prefixed-local"),
    HierPrefix("hier-prefix"),
]

# Schemes whose identifiers name a partition (the identifier without its final counter).
PARTITIONED = {"writer-prefixed", "writer-prefixed-local", "hier-prefix"}


def partition(i):
    return re.sub(r"_?\d+$", "", i)


# ---- scenarios over handles ---------------------------------------------------------------------------

BASE = [
    ("N", "ada", ["Person"], {"name": "Ada", "city": "London"}),
    ("N", "bob", ["Person"], {"name": "Bob", "city": "Paris"}),
    ("N", "relate", ["Project"], {"name": "Relate"}),
    ("R", "w1", "WORKS_ON", "ada", "relate", {"since": 2025}),
    ("R", "w2", "WORKS_ON", "bob", "relate", {}),
]


def bulk(w, anchor, n=10):
    out = []
    for k in range(n):
        out.append(("N", f"{w}p{k}", ["Person"], {"name": f"{w.upper()}{k:02d}", "city": "Rome"}))
        out.append(("R", f"{w}k{k}", "KNOWS", f"{w}p{k}", anchor, {}))
    return out


S = collections.OrderedDict()


def scenario(sid, title, a, b, either=None):
    S[sid] = {"id": sid, "title": title, "a": a, "b": b, "either": either}


scenario("I1", "both create a different person",
         [("N", "dee", ["Person"], {"name": "Dee", "city": "Oslo"})],
         [("N", "eve", ["Person"], {"name": "Eve", "city": "Lima"})])
scenario("I2", "both create the same person (same content)",
         [("N", "lov_a", ["Person"], {"name": "Lovelace", "city": "London"})],
         [("N", "lov_b", ["Person"], {"name": "Lovelace", "city": "London"})],
         either="dedupe")
scenario("I3", "both create a different person with the same name",
         [("N", "sam_a", ["Person"], {"name": "Sam", "city": "Oslo"})],
         [("N", "sam_b", ["Person"], {"name": "Sam", "city": "Lima"})])
scenario("I4", "both add a parallel relationship between the same two nodes",
         [("R", "k_a", "KNOWS", "ada", "bob", {"since": 2020})],
         [("R", "k_b", "KNOWS", "ada", "bob", {"since": 2024})])
scenario("I5", "both add a parallel relationship with no properties",
         [("R", "k_a", "KNOWS", "ada", "bob", {})],
         [("R", "k_b", "KNOWS", "ada", "bob", {})],
         either="dedupe")  # plausibly one fact recorded twice
scenario("I6", "bulk: each branch creates 10 people and a relationship from each",
         bulk("a", "ada"), bulk("b", "bob"))
scenario("I7", "change a name; set another property",
         [("NAME", "ada", "Lovelace")], [("SET", "ada", "city", "Rome")])
scenario("I8", "change a name; add a relationship to the node",
         [("NAME", "ada", "Lovelace")],
         [("N", "dee", ["Person"], {"name": "Dee", "city": "Oslo"}), ("R", "k_d", "KNOWS", "dee", "ada", {})])


# ---- compiling a scenario under a scheme --------------------------------------------------------------

def leaves(w, anchor, n=4):
    out = []
    for k in range(n):
        out.append(("N", f"{w}p{k}", ["Person"], {"name": f"{w.upper()}_{k:02d}", "city": "Rome"}))
        out.append(("R", f"{w}k{k}", "KNOWS", f"{w}p{k}", anchor, {}))
    return out


# I9: two writers each split their work between two sub-agents; the sub-agents' branches merge into
# their writer's branch, then the writers' branches merge.
S["I9"] = {"id": "I9", "title": "nested split: two writers, two sub-agents each, merged up the tree",
           "a": [], "b": [], "either": None,
           "tree": {"a": {"a1": leaves("a1", "ada"), "a2": leaves("a2", "ada")},
                    "b": {"b1": leaves("b1", "bob"), "b2": leaves("b2", "bob")}}}


def compile_ops(scheme, spec, writer, st, ids):
    """Turn handle operations into model operations; mint identifiers into `ids` (handle -> id)."""
    ops = []
    names = st.setdefault("_names", {})
    for op in spec:
        if op[0] == "N":
            _, h, labels, props = op
            ids[h] = scheme.node_id(st, writer, labels, props)
            names[h] = props["name"]
            ops.append(("node", ids[h], labels, props))
        elif op[0] == "R":
            _, h, typ, src, dst, props = op
            ids[h] = scheme.rel_id(st, writer, typ, ids[src], ids[dst], props)
            ops.append(("rel", ids[h], typ, ids[src], ids[dst], props))
        elif op[0] == "SET":
            _, h, k, v = op
            ops.append(("set", ids[h], k, v))
        elif op[0] == "NAME":
            _, h, new = op
            if scheme.rename_changes_id:
                new_id = slug(new)
                ops.append(("rename", ids[h], new_id))
                ids[h] = new_id
            ops.append(("set", ids[h], "name", new))
            names[h] = new
    return ops


def compile_scenario(scheme, s):
    st, ids = {}, {}
    base = compile_ops(scheme, BASE, "m", st, ids)
    out = {"id": s["id"], "base": base}
    for side in ("a", "b"):
        st2, ids2 = copy.deepcopy(st), dict(ids)
        out[side] = compile_ops(scheme, s[side], side, st2, ids2)
        out[side + "_ids"] = ids2
        for leaf, spec in s.get("tree", {}).get(side, {}).items():
            st3, ids3 = copy.deepcopy(st2), dict(ids2)  # a sub-agent starts from its writer's state
            out[leaf] = compile_ops(scheme, spec, leaf, st3, ids3)
            out[side + "_ids"].update(ids3)
    return out


def semantic(g):
    """A graph compared by meaning: identifiers and `id` properties dropped."""
    def sig(i):
        n = g["nodes"].get(i)
        if n is None:
            return ("<missing>", i)
        return (tuple(sorted(n["labels"])), tuple(sorted((k, v) for k, v in n["props"].items() if k != "id")))
    nodes = collections.Counter(sig(i) for i in g["nodes"])
    rels = collections.Counter(
        (r["type"], sig(r["src"]), sig(r["dst"]), tuple(sorted((k, v) for k, v in r["props"].items() if k != "id")))
        for r in g["rels"].values())
    return nodes, rels


def expected(s, dedupe=False):
    """The intended graph, built with identifiers that never collide."""
    ref = WriterPrefixed("ref")
    st, ids = {}, {}
    g = model.apply(model.empty(), compile_ops(ref, BASE, "m", st, ids))
    for side in ("a", "b"):
        if dedupe and side == "b":
            continue
        g = model.apply(g, compile_ops(ref, s[side], side, st, ids))
        for leaf, spec in s.get("tree", {}).get(side, {}).items():
            g = model.apply(g, compile_ops(ref, spec, leaf, st, ids))
    return semantic(g)


# ---- merge setups -------------------------------------------------------------------------------------

class Setup(run12.Config):
    def __init__(self, name, layout, union, tomb, scheme):
        super().__init__(layout, union, tomb)
        self.name, self.scheme = f"{scheme.name}/{name}", scheme
        self.setup_name = name

    def next_graph(self, graph, ops):
        after = model.apply(graph, ops)
        renamed = {op[1]: op[2] for op in ops if op[0] == "rename"}
        g = copy.deepcopy(after)
        if self.scheme.alias:
            for old, new in renamed.items():
                g["nodes"][old] = {"labels": [ALIAS], "props": {"to": new}}
        if self.tomb:
            skip = set(renamed) if (self.tomb == "delete" or self.scheme.alias) else set()
            g = run12.with_tombstones(graph, g, skip)
        return g


class PartitionSetup(Setup):
    """One file per partition of the identifier space, one element per line, plain git: a writer
    only ever adds lines to its own files. Elements are edited where their creator's file holds them."""

    def file_of(self, kind, key, el):
        return f"parts/{partition(key)}.gram"


def setups(scheme):
    by = {l.name: l for l in layouts.LAYOUTS}
    out = [
        Setup("elements", by["file-per-element-props"], False, "delete", scheme),
        Setup("line", by["line"], False, False, scheme),
        Setup("union", by["line"], True, "all", scheme),
    ]
    if scheme.name in PARTITIONED:
        out.append(PartitionSetup("partition", by["line"], False, False, scheme))
        out.append(PartitionSetup("partition-props", by["props-lead-sorted-spaced"], False, False, scheme))
    return out


class AliasError(Exception):
    pass


def resolve_aliases(text):
    """Rewrite references to a renamed identifier to its new one, and drop the alias records.
    Done on the text, before loading, so the strict check sees the resolved references."""
    blocks = run12.collapse(text)
    pat = re.compile(rf"^\((\w+):{ALIAS} \{{\s*to: (\w+)\s*\}}\)$")
    aliases = dict(m.groups() for m in map(pat.match, blocks) if m)
    if not aliases:
        return text, aliases
    lines = [b for b in blocks if not pat.match(b)]
    for b in lines:
        m = re.match(r"^\((\w+)[:\s{)]", b)
        if m and m.group(1) in aliases and not b.startswith(f"({m.group(1)})-"):
            raise AliasError(f"{m.group(1)} is both moved to {aliases[m.group(1)]} and defined")
    out = []
    for l in lines:
        for old, new in aliases.items():
            l = re.sub(rf"\(({re.escape(old)})\)", f"({new})", l)
        out.append(l)
    return "\n".join(out) + "\n", aliases


def read(setup, repo):
    text = setup.gram_text(repo)
    try:
        text, _ = resolve_aliases(text)
    except AliasError as e:
        return None, f"alias: {e}"
    path = repo + "-joined.gram"
    open(path, "w").write(text)
    errors, warnings, first = run12.check(path)
    if errors:
        return None, first
    if "id.reference-only" in warnings:
        return None, "strict: a node is referenced but never defined"
    g, err = run12.dump(path)
    if g is None:
        return None, err
    return run12.drop_tombstones(g, strict=True)


def run_one(setup, s, root):
    git = base_run.git
    cs = compile_scenario(setup.scheme, s)
    repo = os.path.join(root, setup.scheme.name, setup.setup_name, s["id"])
    shutil.rmtree(repo, ignore_errors=True)
    os.makedirs(repo)
    git(repo, "init", "-q", "-b", "main")
    git(repo, "config", "user.name", "spike")
    git(repo, "config", "user.email", "spike@example.invalid")
    base = model.apply(model.empty(), cs["base"])
    setup.write_base(repo, model.empty(), cs["base"])
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "base")
    res = {"scheme": setup.scheme.name, "setup": setup.setup_name, "scenario": s["id"],
           "ids": sorted(set(cs["a_ids"].values()) | set(cs["b_ids"].values()))[:6]}
    for side in ("a", "b"):
        git(repo, "checkout", "-q", "-b", side, "main")
        setup.apply(repo, base, cs[side])
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", side, "--allow-empty")
        # Sub-agents branch from their writer, work, and merge back into it, one after another.
        side_graph = model.apply(base, cs[side])
        tree = s.get("tree", {}).get(side, {})
        for leaf in tree:
            git(repo, "checkout", "-q", "-b", leaf, side)
            setup.apply(repo, side_graph, cs[leaf])
            git(repo, "add", "-A")
            git(repo, "commit", "-q", "-m", leaf, "--allow-empty")
        git(repo, "checkout", "-q", side)
        for leaf in tree:
            m = git(repo, "merge", "-q", "--no-edit", leaf, check=False)
            if m.returncode != 0:
                res.update(outcome="git conflict",
                           detail=f"merging {leaf} into {side}: " + ", ".join(base_run.conflict_stats(repo)[0]))
                return res
        if tree:
            got, err = read(setup, repo)
            if got is None:
                res.update(outcome="check fails", detail=f"after merging into {side}: {err[:160]}")
                return res
    git(repo, "checkout", "-q", "a")
    merge = git(repo, "merge", "-q", "--no-edit", "b", check=False)
    if merge.returncode != 0:
        res.update(outcome="git conflict", detail=", ".join(base_run.conflict_stats(repo)[0]))
        return res
    got, err = read(setup, repo)
    if got is None:
        res.update(outcome="check fails", detail=err[:200])
        return res
    sem = semantic(got)
    if sem == expected(s):
        res["outcome"] = "clean and correct"
    elif s["either"] == "dedupe" and sem == expected(s, dedupe=True):
        res["outcome"] = "clean, deduplicated"
    else:
        want = expected(s)
        res["outcome"] = "clean and wrong"
        res["detail"] = (f"nodes {sum(sem[0].values())} (want {sum(want[0].values())}), "
                         f"rels {sum(sem[1].values())} (want {sum(want[1].values())}); "
                         f"missing {list((want[0] - sem[0]) + (want[1] - sem[1]))[:2]}")[:300]
    return res


def id_samples():
    """Identifiers each scheme gives the base graph's nodes and one relationship."""
    out = {}
    for sc in SCHEMES:
        st, ids = {}, {}
        compile_ops(sc, BASE, "m", st, ids)
        out[sc.name] = [ids["ada"], ids["relate"], ids["w1"]]
        cs = compile_scenario(sc, S["I9"])
        out[sc.name].append(sorted(v for k, v in cs["a_ids"].items() if k.startswith("a1p"))[0])
    return out


def main():
    tool, run12.RELATE_GRAM, root = (os.path.abspath(a) for a in sys.argv[1:4])
    base_run.TOOL = tool
    only = sys.argv[4].split(",") if len(sys.argv) > 4 and sys.argv[4] else None
    sonly = sys.argv[5].split(",") if len(sys.argv) > 5 else None
    results = []
    for sc in SCHEMES:
        if only and sc.name not in only:
            continue
        for setup in setups(sc):
            for sid, s in S.items():
                if sonly and sid not in sonly:
                    continue
                try:
                    r = run_one(setup, s, root)
                except Exception as e:  # noqa: BLE001
                    r = {"scheme": sc.name, "setup": setup.setup_name, "scenario": sid,
                         "outcome": "HARNESS ERROR", "detail": repr(e)[:300]}
                results.append(r)
                print(f"{sc.name:16} {setup.setup_name:9} {sid:3} {r['outcome']:20} {r.get('detail', '')}"[:230],
                      flush=True)
    json.dump({"results": results, "ids": id_samples()}, open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
