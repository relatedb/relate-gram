"""The format-neutral graph model, operations on it, and the canonical form used to compare graphs.

A graph is {"nodes": {id: {"labels": [...], "props": {...}}}, "rels": {rid: {...}}}. Every node has an
identifier, which every adapter also stores as the property `id`, so that Relate's own stores (which have
no gram identifiers) can be compared with gram files. A relationship whose rid starts with "_" is
anonymous: it gets no `id` property and no gram identifier.
"""

import copy
import re

WORD = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")


def empty():
    return {"nodes": {}, "rels": {}}


def anon(rid):
    return rid.startswith("_")


# ---- operations ---------------------------------------------------------------------------------
# An op is a tuple: (name, *args). The names follow the vocabulary of section 2.3 of the note.
#   ("node", id, [labels], {props})      ("rel", rid, type, src, dst, {props})
#   ("set", id, key, value)              ("unset", id, key)          ("label", id, label)
#   ("delnode", id)                      ("delrel", rid)
#   ("rename", old, new)                 ("retype", rid, type)        ("move", rid, new_dst)


def apply(graph, ops):
    g = copy.deepcopy(graph)
    for op in ops:
        name, args = op[0], op[1:]
        if name == "node":
            i, labels, props = args
            g["nodes"][i] = {"labels": list(labels), "props": {"id": i, **props}}
        elif name == "rel":
            rid, typ, src, dst, props = args
            p = dict(props) if anon(rid) else {"id": rid, **props}
            g["rels"][rid] = {"type": typ, "src": src, "dst": dst, "props": p}
        elif name == "set":
            i, k, v = args
            (g["nodes"].get(i) or g["rels"][i])["props"][k] = v
        elif name == "unset":
            i, k = args
            (g["nodes"].get(i) or g["rels"][i])["props"].pop(k, None)
        elif name == "label":
            i, label = args
            if label not in g["nodes"][i]["labels"]:
                g["nodes"][i]["labels"].append(label)
        elif name == "delnode":
            (i,) = args
            del g["nodes"][i]
            for rid in [r for r, rel in g["rels"].items() if i in (rel["src"], rel["dst"])]:
                del g["rels"][rid]
        elif name == "delrel":
            del g["rels"][args[0]]
        elif name == "rename":
            old, new = args
            n = g["nodes"].pop(old)
            n["props"]["id"] = new
            g["nodes"][new] = n
            for rel in g["rels"].values():
                rel["src"] = new if rel["src"] == old else rel["src"]
                rel["dst"] = new if rel["dst"] == old else rel["dst"]
        elif name == "retype":
            rid, typ = args
            g["rels"][rid]["type"] = typ
        elif name == "move":
            rid, dst = args
            g["rels"][rid]["dst"] = dst
        else:
            raise ValueError(f"unknown op {name}")
    return g


def is_node(graph, i):
    return i in graph["nodes"]


# ---- canonical form ---------------------------------------------------------------------------
# Relationship identifiers are dropped: Relate's own stores have none, and gram export generates them.


def canon(graph):
    nodes = sorted(
        (i, tuple(sorted(n["labels"])), tuple(sorted(n["props"].items())))
        for i, n in graph["nodes"].items()
    )
    rels = sorted(
        (r["type"], r["src"], r["dst"], tuple(sorted(r["props"].items())))
        for r in graph["rels"].values()
    )
    return {"nodes": nodes, "rels": rels}


def diff_canon(got, want):
    """A short description of how two canonical graphs differ."""
    out = []
    for kind in ("nodes", "rels"):
        g, w = list(got[kind]), list(want[kind])
        missing = [x for x in w if x not in g]
        extra = [x for x in g if x not in w]
        for x in g:
            if g.count(x) > w.count(x) and x not in extra:
                extra.append(x)
        if missing:
            out.append(f"missing {kind}: {missing}")
        if extra:
            out.append(f"extra {kind}: {extra}")
    return "; ".join(out)


# ---- reading relate-gram export lines -----------------------------------------------------------

NODE_LINE = re.compile(r"^\((?P<id>[^:\s{)]+)(?P<labels>(?::[A-Za-z_][A-Za-z0-9_]*)*)\s*(?P<rec>\{.*\})?\)$")
REL_LINE = re.compile(
    r"^\((?P<src>[^)]+)\)-\[(?P<rid>[^:\s{\]]*)(?::(?P<type>[A-Za-z_@][A-Za-z0-9_]*))?\s*(?P<rec>\{.*\})?\]->\((?P<dst>[^)]+)\)$"
)


def _unquote_id(s):
    return s[1:-1] if s.startswith("`") and s.endswith("`") else s


def parse_record(text):
    """Parse a gram record of strings, integers and booleans, as relate-gram export writes them."""
    props, i, n = {}, 1, len(text) - 1
    while i < n:
        while i < n and text[i] in " ,":
            i += 1
        if i >= n:
            break
        m = re.match(r"([A-Za-z_][A-Za-z0-9_]*|`[^`]*`)\s*:\s*", text[i:])
        key = _unquote_id(m.group(1))
        i += m.end()
        if text[i] == '"':
            j, buf = i + 1, []
            while text[j] != '"':
                if text[j] == "\\":
                    j += 1
                buf.append(text[j])
                j += 1
            val, i = "".join(buf), j + 1
        else:
            m = re.match(r"[^,}]+", text[i:])
            raw = m.group(0).strip()
            i += m.end()
            if re.fullmatch(r"-?\d+", raw):
                val = int(raw)
            elif raw in ("true", "false"):
                val = raw == "true"
            else:
                val = raw
        props[key] = val
    return props


def parse_export(text):
    """Turn relate-gram export text into a graph. Unparseable lines raise ValueError."""
    g = empty()
    k = 0
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        m = REL_LINE.match(line)
        if m:
            k += 1
            props = parse_record(m.group("rec")) if m.group("rec") else {}
            rid = props.get("id") or f"_anon{k}"
            g["rels"][f"{rid}#{k}"] = {
                "type": m.group("type"),
                "src": _unquote_id(m.group("src")),
                "dst": _unquote_id(m.group("dst")),
                "props": props,
            }
            continue
        m = NODE_LINE.match(line)
        if m:
            props = parse_record(m.group("rec")) if m.group("rec") else {}
            labels = [x for x in m.group("labels").split(":") if x]
            g["nodes"][_unquote_id(m.group("id"))] = {"labels": labels, "props": props}
            continue
        raise ValueError(f"cannot parse export line: {line}")
    return g


# ---- writing gram lines, as a person editing the file would ------------------------------------


def fmt_value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if WORD.match(v) and v not in ("true", "false", "null"):
        return v
    return '"' + v.replace("\\", "\\\\").replace('"', '\\"') + '"'


def fmt_record(props):
    if not props:
        return ""
    return " {" + ", ".join(f"{k}: {fmt_value(v)}" for k, v in props.items()) + "}"


def node_line(i, n):
    return f"({i}{''.join(':' + l for l in n['labels'])}{fmt_record(n['props'])})"


def rel_line(rid, r):
    ident = "" if anon(rid) else rid
    return f"({r['src']})-[{ident}:{r['type']}{fmt_record(r['props'])}]->({r['dst']})"
