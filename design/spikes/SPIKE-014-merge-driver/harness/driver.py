"""A three-way git merge driver for gram files (SPIKE-014).

git runs it for a file that both sides changed, when `.gitattributes` names it and the clone's git
configuration defines it:

    .gitattributes          *.gram merge=gram
    git config              merge.gram.driver "python3 driver.py --layout LAYOUT [--renames] %O %A %B %P"

It reads the merge base (%O), ours (%A) and theirs (%B) as sets of elements keyed by identifier, and
merges each element three ways:
  - a node's labels as a set, its properties key by key;
  - a relationship's type, ends and properties the same way (type and each end as one value);
  - anonymous relationships as a multiset of whole relationships;
  - an element added on one side, deleted on one side, or changed on one side takes that side;
    deleted on one side and changed on the other is a conflict;
  - a relationship whose end node this file defined in the base and the merge deletes is a conflict.
With --renames exact, a node deleted on one side whose content reappears there under a new identifier
is treated as renamed: the other side's edits and references follow it to the new identifier. With
--renames similar, at least half of its labels and properties must reappear, in exactly one new node
(as git detects a renamed file by similarity).

The result is written to %A in the layout's canonical form. Conflicts are written in git's marker
form, one block per conflicting element, after a `//` comment that names the property; the driver
then exits 1 so git reports the file as conflicted. If any side cannot be read, the driver falls back
to git's own line merge (`git merge-file`).
"""

import argparse
import copy
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-012-union-merge", "harness"))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-011-gram-layouts", "harness"))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-010-merge-baseline", "harness"))

import layouts  # noqa: E402
import model  # noqa: E402
from run12 import collapse  # noqa: E402


class Unreadable(Exception):
    pass


def parse(text):
    """Elements of a gram text: {("node", id): el, ("rel", id): el, ("anon", sig): [el, ...]}."""
    out = {}
    for line in collapse(text):
        if line.startswith("//"):
            continue
        m = model.REL_LINE.match(line)
        if m:
            el = {"type": m.group("type"), "src": m.group("src"), "dst": m.group("dst"),
                  "props": model.parse_record(m.group("rec")) if m.group("rec") else {}}
            rid = m.group("rid")
            if rid:
                if ("rel", rid) in out:
                    raise Unreadable(f"relationship {rid} defined twice")
                out[("rel", rid)] = el
            else:
                sig = (el["type"], el["src"], el["dst"], tuple(sorted(el["props"].items())))
                out.setdefault(("anon", sig), []).append(el)
            continue
        m = model.NODE_LINE.match(line)
        if not m:
            raise Unreadable(line[:80])
        el = {"labels": [x for x in m.group("labels").split(":") if x],
              "props": model.parse_record(m.group("rec")) if m.group("rec") else {}}
        key = ("node", m.group("id"))
        if key in out:
            if not el["labels"] and not el["props"]:
                continue  # a bare reference
            if out[key]["labels"] or out[key]["props"]:
                raise Unreadable(f"node {m.group('id')} defined twice")
        out[key] = el
    return out


MISSING = object()


def merge_value(o, a, b):
    """Three-way merge of one value. Returns (value, conflict?)."""
    if a == b:
        return a, False
    if a == o:
        return b, False
    if b == o:
        return a, False
    return None, True


def merge_element(kind, o, a, b):
    """Merge one element present on both sides. Returns (element, [conflicting fields])."""
    o = o or ({"labels": [], "props": {}} if kind == "node" else {"type": MISSING, "src": MISSING, "dst": MISSING, "props": {}})
    out, conflicts = {}, []
    if kind == "node":
        ol, al, bl = set(o["labels"]), set(a["labels"]), set(b["labels"])
        keep = (ol & al & bl) | (al - ol) | (bl - ol)
        out["labels"] = [l for l in a["labels"] + b["labels"] if l in keep]
        out["labels"] = list(dict.fromkeys(out["labels"]))
    else:
        for f in ("type", "src", "dst"):
            v, c = merge_value(o[f], a[f], b[f])
            if c:
                conflicts.append((f, o[f], a[f], b[f]))
                v = a[f]
            out[f] = v
    props = {}
    for k in list(dict.fromkeys(list(a["props"]) + list(b["props"]) + list(o["props"]))):
        v, c = merge_value(o["props"].get(k, MISSING), a["props"].get(k, MISSING), b["props"].get(k, MISSING))
        if c:
            conflicts.append((k, o["props"].get(k, MISSING), a["props"].get(k, MISSING), b["props"].get(k, MISSING)))
            v = a["props"].get(k, MISSING)
        if v is not MISSING:
            props[k] = v
    out["props"] = props
    return out, conflicts


def content(el):
    return (tuple(el["labels"]), tuple(sorted((k, v) for k, v in el["props"].items() if k != "id")))


def apply_rename(g, old, new):
    """Rename node `old` to `new` in one side's elements, with its references."""
    g = copy.deepcopy(g)
    if ("node", old) in g:
        el = g.pop(("node", old))
        if el["props"].get("id") == old:
            el["props"]["id"] = new
        g[("node", new)] = el
    for key in list(g):
        if key[0] == "rel":
            for end in ("src", "dst"):
                if g[key][end] == old:
                    g[key][end] = new
        elif key[0] == "anon":
            els = g.pop(key)
            for el in els:
                for end in ("src", "dst"):
                    if el[end] == old:
                        el[end] = new
                sig = (el["type"], el["src"], el["dst"], tuple(sorted(el["props"].items())))
                g.setdefault(("anon", sig), []).append(el)
    return g


def similarity(x, y):
    """The share of labels-as-a-whole and properties (other than `id`) two nodes have in common."""
    kx = {("labels", tuple(sorted(x["labels"])))} | {(k, repr(v)) for k, v in x["props"].items() if k != "id"}
    ky = {("labels", tuple(sorted(y["labels"])))} | {(k, repr(v)) for k, v in y["props"].items() if k != "id"}
    return len(kx & ky) / max(len(kx | ky), 1)


def detect_renames(o, side, mode):
    """Nodes this side deleted that it added again under a new identifier: {old: new}.
    mode "exact": the same content; "similar": at least half the same, and the only such match."""
    gone = [k[1] for k in o if k[0] == "node" and k not in side]
    new = [k[1] for k in side if k[0] == "node" and k not in o]
    found = {}
    for old in gone:
        if mode == "exact":
            match = [n for n in new if content(side[("node", n)]) == content(o[("node", old)])]
        else:
            match = [n for n in new if similarity(side[("node", n)], o[("node", old)]) >= 0.5]
        match = [n for n in match if n not in found.values()]
        if len(match) == 1:
            found[old] = match[0]
    return found


def merge(o, a, b, renames=None):
    """Merge three parsed files. Returns (merged elements, conflicts)."""
    if renames:
        ra, rb = detect_renames(o, a, renames), detect_renames(o, b, renames)
        for old, new in ra.items():
            if old not in rb:
                o, b = apply_rename(o, old, new), apply_rename(b, old, new)
        for old, new in rb.items():
            if old not in ra:
                o, a = apply_rename(o, old, new), apply_rename(a, old, new)
    out, conflicts = {}, []
    for key in list(dict.fromkeys(list(o) + list(a) + list(b))):
        if key[0] == "anon":
            # A multiset: each copy is kept unless one side removed it and the other did not add it.
            no, na, nb = len(o.get(key, [])), len(a.get(key, [])), len(b.get(key, []))
            n = na + nb - no
            if n > 0:
                out[key] = (a.get(key) or b.get(key))[:1] * n
            continue
        eo, ea, eb = o.get(key), a.get(key), b.get(key)
        if ea is None and eb is None:
            continue
        if eo is not None and (ea is None or eb is None):
            kept = ea if ea is not None else eb
            if kept == eo:
                continue  # deleted on one side, untouched on the other
            conflicts.append({"key": key, "why": "deleted on one side and changed on the other",
                              "a": ea, "b": eb})
            continue
        if ea is None or eb is None:
            out[key] = ea if ea is not None else eb
            continue
        el, fields = merge_element(key[0], eo, ea, eb)
        if fields:
            conflicts.append({"key": key, "why": "; ".join(
                f"{f}: base {fmt(vo)}, ours {fmt(va)}, theirs {fmt(vb)}" for f, vo, va, vb in fields),
                "a": ea, "b": eb})
        else:
            out[key] = el
    # A relationship to a node this file defined in the base, and the merge removed, is a conflict.
    defined_before = {k[1] for k, el in o.items() if k[0] == "node" and (el["labels"] or el["props"])}
    defined_now = {k[1] for k in out if k[0] == "node"} | {c["key"][1] for c in conflicts if c["key"][0] == "node"}
    for key, el in list(out.items()):
        if key[0] == "node":
            continue
        els = el if key[0] == "anon" else [el]
        for e in els:
            for end in ("src", "dst"):
                if e[end] in defined_before and e[end] not in defined_now:
                    conflicts.append({"key": key, "why": f"refers to {e[end]}, which the merge deletes",
                                      "a": e if key in a else None, "b": e if key in b else None})
                    out.pop(key, None)
    return out, conflicts


def fmt(v):
    return "(none)" if v is MISSING or v is None else repr(v)


def render(layout, elements):
    """The elements in the layout's canonical form."""
    blocks = []
    for key, el in elements.items():
        if key[0] == "anon":
            for k, e in enumerate(el):
                rk = "_" + layouts.h(f"{e['src']}|{e['type']}|{e['dst']}|{k}")
                blocks.append((layout.sort_key("rel", rk, e), layouts.render("rel", rk, e, layout.lines, layout.keys, layout.spaced)))
        else:
            kind = "node" if key[0] == "node" else "rel"
            blocks.append((layout.sort_key(kind, key[1], el),
                           layouts.render(kind, key[1], el, layout.lines, layout.keys, layout.spaced)))
    blocks.sort(key=lambda b: b[0])
    return blocks


def write(path, layout, elements, conflicts, names):
    blocks = [lines for _, lines in render(layout, elements)]
    for c in conflicts:
        kind = {"node": "node", "rel": "rel", "anon": "rel"}[c["key"][0]]
        ident = c["key"][1] if c["key"][0] != "anon" else "_"

        def side(el, who):
            if el is None:
                return [f"// ({who} deleted it)"]
            return layouts.render(kind, ident, el, layout.lines, layout.keys, layout.spaced)

        blocks.append([f"// relate-gram merge conflict: {kind} {ident}: {c['why']}", "<<<<<<< " + names[0]]
                      + side(c["a"], "ours") + ["======="] + side(c["b"], "theirs") + [">>>>>>> " + names[1]])
    text = layout.sep.join("\n".join(b) for b in blocks)
    open(path, "w").write(text + ("\n" if text else ""))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--layout", required=True)
    ap.add_argument("--renames", choices=["exact", "similar"])
    ap.add_argument("base")
    ap.add_argument("ours")
    ap.add_argument("theirs")
    ap.add_argument("path", nargs="?", default="")
    args = ap.parse_args()
    layout = {l.name: l for l in layouts.LAYOUTS}[args.layout]
    try:
        o, a, b = (parse(open(p).read()) for p in (args.base, args.ours, args.theirs))
    except Unreadable as e:
        sys.stderr.write(f"gram merge driver: cannot read {args.path}: {e}; using git's line merge\n")
        return subprocess.run(["git", "merge-file", "-L", "ours", "-L", "base", "-L", "theirs",
                               args.ours, args.base, args.theirs]).returncode and 1
    merged, conflicts = merge(o, a, b, renames=args.renames)
    write(args.ours, layout, merged, conflicts, ("ours", "theirs"))
    return 1 if conflicts else 0


if __name__ == "__main__":
    sys.exit(main())
