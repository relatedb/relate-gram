"""E2 and E3: where new elements and edits land on topic-shaped work, for each identifier scheme,
partition rule and relationship placement; and the false conflicts and merge work that follow.

A writer takes a topic and, on its own branch, sets a property on 20 elements of the topic, creates 5
nodes and 5 relationships in it. Files hold elements sorted by identifier, one property per line, so
git conflicts only where two writers insert into the same gap between base elements, or set a property
on the same element. These counts are a model, not measurements: they were not checked against real
git merges (the validation pass was dropped, see SPIKE.md section 4).

Usage: python3 e2.py [W ...]     (default 32 1000)
"""
import bisect
import sys
from collections import defaultdict
from itertools import combinations
from common import (NODES, PER_TOPIC, TOPICS, hash_rule, hex_id, key_of, prefix_k, prefix_rule, rng, topic_graph)
import schemes

SETS, NEW_NODES, NEW_RELS = 20, 5, 5
PLACEMENTS = ("source", "own", "embedded")


class World:
    """The base graph for one scheme: identifiers, the topic of each element, and sort keys per placement."""

    def __init__(self, cls):
        self.topic_of, self.rels = topic_graph()
        self.cls = cls
        self.s = cls(self.topic_of, self.rels)
        self.nodes, self.own_rel_ids = self.s.base()
        self.base_counters = dict(self.s.writer_counter)
        r = rng(11)
        self.embedded_ids = [f"{self.nodes[src]}~{hex_id(r, 4)}" for src, _ in self.rels]
        self.topic_elements = defaultdict(list)  # topic -> [("n", i) | ("r", i)]
        for i, t in enumerate(self.topic_of):
            self.topic_elements[t].append(("n", i))
        for i, (src, _) in enumerate(self.rels):
            self.topic_elements[self.topic_of[src]].append(("r", i))

    def rel_id(self, i, placement):
        return self.embedded_ids[i] if placement == "embedded" else self.own_rel_ids[i]

    def rel_sort_key(self, rid, src_id, placement):
        return src_id + "\x01" + rid if placement == "source" else rid

    def rel_file_key(self, rid, src_id, placement):
        return src_id if placement == "source" else rid


def make_rule(world, kind, n, placement):
    if kind == "hash":
        return hash_rule(n)
    keys = list(world.nodes)
    if placement == "own":
        keys += world.own_rel_ids
    return prefix_rule(prefix_k(keys, n))


def tree_merge_calls(leaves):
    """Files merged by a balanced tree of pairwise merges: at each merge, the files both sides changed."""
    level, total = [set(f) for f in leaves], 0
    while len(level) > 1:
        nxt = []
        for a in range(0, len(level) - 1, 2):
            total += len(level[a] & level[a + 1])
            nxt.append(level[a] | level[a + 1])
        if len(level) % 2:
            nxt.append(level[-1])
        level = nxt
    return total


def simulate(world, kind, n, W, placement, seed=5):
    s = world.s
    s.r = rng(seed)
    s.writer_counter = dict(world.base_counters)
    rule = make_rule(world, kind, n, placement)
    # base files: sorted keys per file
    files = defaultdict(list)
    for i, nid in enumerate(world.nodes):
        files[rule(nid)].append(nid)
    for i, (src, _) in enumerate(world.rels):
        rid, sid = world.rel_id(i, placement), world.nodes[src]
        files[rule(world.rel_file_key(rid, sid, placement))].append(world.rel_sort_key(rid, sid, placement))
    for f in files.values():
        f.sort()
    r = rng(seed + 1)
    topics = r.sample(range(TOPICS), W) if W <= TOPICS else [r.randrange(TOPICS) for _ in range(W)]
    touched = []                       # per writer: set of files
    gaps = defaultdict(set)            # (file, gap) -> writers inserting
    edited = defaultdict(set)          # element -> writers setting a property
    minted = defaultdict(set)          # identifier -> writers minting it
    for w, t in enumerate(topics):
        mine = set()
        pool = world.topic_elements[t]
        for kind_i in r.sample(pool, min(SETS, len(pool))):
            k, i = kind_i
            if k == "n":
                f = rule(world.nodes[i])
            else:
                sid = world.nodes[world.rels[i][0]]
                f = rule(world.rel_file_key(world.rel_id(i, placement), sid, placement))
            mine.add(f)
            edited[kind_i].add(w)
        for _ in range(NEW_NODES):
            nid = s.mint_node(w, t)
            minted[nid].add(w)
            f = rule(nid)
            mine.add(f)
            gaps[(f, bisect.bisect(files.get(f, []), nid))].add(w)
        for _ in range(NEW_RELS):
            sid = world.nodes[t * PER_TOPIC + r.randrange(PER_TOPIC)]
            rid = s.mint_rel(w, sid, t)
            if placement == "embedded":
                rid = f"{sid}~{rid}"
            minted[rid].add(w)
            f = rule(world.rel_file_key(rid, sid, placement))
            mine.add(f)
            gaps[(f, bisect.bisect(files.get(f, []), world.rel_sort_key(rid, sid, placement)))].add(w)
        touched.append(mine)
    per_file = defaultdict(int)
    for m in touched:
        for f in m:
            per_file[f] += 1
    incidences = sum(c * (c - 1) // 2 for c in per_file.values())
    pairs = W * (W - 1) // 2
    return {
        "files_per_writer": sum(len(m) for m in touched) / W,
        "shared_files": sum(1 for c in per_file.values() if c > 1),
        "pair_calls": incidences / pairs if pairs else 0,
        "tree_calls": tree_merge_calls(touched),
        "insert_regions": sum(1 for ws in gaps.values() if len(ws) > 1),
        "same_element": sum(1 for ws in edited.values() if len(ws) > 1),
        "dup_ids": sum(1 for ws in minted.values() if len(ws) > 1),
        "base_files": len(files),
    }


def main():
    Ws = [int(x) for x in sys.argv[1:]] or [32, 1000]
    rows = ["| Scheme | Rule | N | Placement | Writers | Base files | Files per writer | Files two writers share | "
            "Tree merge: files merged by both sides | Same-gap insert regions | Same element set | Duplicate ids |",
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for cls in schemes.ALL:
        world = World(cls)
        for kind, n in (("prefix", 256), ("prefix", 4096), ("hash", 256), ("hash", 4096)):
            for placement in PLACEMENTS:
                for W in Ws:
                    m = simulate(world, kind, n, W, placement)
                    rows.append(f"| {cls.name} | {kind} | {n} | {placement} | {W} | {m['base_files']} | "
                                f"{m['files_per_writer']:.1f} | {m['shared_files']} | {m['tree_calls']} | "
                                f"{m['insert_regions']} | {m['same_element']} | {m['dup_ids']} |")
        print(cls.name, "done", file=sys.stderr)
    text = "\n".join(rows)
    open(sys.path[0] + "/../results/e2.md", "w").write(text + "\n")
    print(text)


main()
