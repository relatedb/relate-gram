"""Graphs as sorted lines (ADR-015 section 2.3; port of graph.rs).

A node is its sorted labels and its properties by sorted key, with each value as gram-value canonical
text; a relationship is its type, its properties and the lines of its end nodes. Two graphs are
equal when the sorted line lists are equal, which depends on no internal identifier and on no order.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

import gram_value as gv

from . import value
from .db import query


@dataclass
class Graph:
    nodes: list[str] = field(default_factory=list)
    relationships: list[str] = field(default_factory=list)

    def __post_init__(self) -> None:
        self.nodes = sorted(self.nodes)
        self.relationships = sorted(self.relationships)


_PLAIN_KEY = re.compile(r"[A-Za-z_.@\-][A-Za-z0-9_.@\-]*\Z")


def _text(v: gv.Value) -> str:
    r = gv.to_text(v)
    if not r.ok:
        raise ValueError("; ".join(d.message for d in r.diagnostics))
    return r.value


def key_text(k: str) -> str:
    if _PLAIN_KEY.match(k):
        return k
    return _text(gv.string(k).unwrap())


def props_text(props: dict[str, gv.Value]) -> str:
    parts = [f"{key_text(k)}: {_text(v)}" for k, v in sorted(props.items())]
    return "{" + ", ".join(parts) + "}"


def node_line(labels: list[str], props: dict[str, gv.Value]) -> str:
    ls = "".join(f":{x}" for x in sorted(labels))
    sep = " " if ls else ""
    return f"{ls}{sep}{props_text(props)}"


def relationship_line(ty: str, props: dict[str, gv.Value], start: str, end: str) -> str:
    return f"({start}) -[{ty} {props_text(props)}]-> ({end})"


def _is_generated(id_: str) -> bool:
    return len(id_) > 1 and id_[0] in "nra" and id_[1:].isascii() and id_[1:].isdigit()


def _float(v) -> float:
    if isinstance(v, (int, float)) and not isinstance(v, bool):
        return float(v)
    raise ValueError(f"expected a number, found {v!r}")


def _z(v) -> float | None:
    return None if v is None else _float(v)


def properties(conn, entity: str, id_: int, strip_generated: bool) -> dict[str, gv.Value]:
    """The properties of the node or relationship with internal id `id_` as gram values."""
    rows = query(conn, f"MATCH {entity} WHERE id(e) = $id RETURN keys(e)", {"id": id_})
    keys = list(rows[0][0]) if rows and rows[0][0] is not None else []
    out: dict[str, gv.Value] = {}
    for k in keys:
        p = {"id": id_, "k": k}
        r = query(
            conn,
            f"MATCH {entity} WHERE id(e) = $id RETURN valueType(e[$k]), toString(e[$k])",
            p,
        )
        vt, text = r[0][0], r[0][1]
        t = value.strip_not_null(vt)
        if t.startswith("LIST<POINT"):
            r2 = query(
                conn,
                f"MATCH {entity} WHERE id(e) = $id RETURN [x IN e[$k] | [x.srid, x.x, x.y, "
                "CASE WHEN x.srid IN [4979, 9157] THEN x.z ELSE null END]]",
                p,
            )
            items = [
                value.database_point(int(f[0]), _float(f[1]), _float(f[2]), _z(f[3])) for f in r2[0][0]
            ]
            val = gv.array(items)
        elif t.startswith("LIST<"):
            r2 = query(
                conn,
                f"MATCH {entity} WHERE id(e) = $id RETURN [x IN e[$k] | toString(x)]",
                p,
            )
            val = value.database_list(vt, list(r2[0][0]))
        elif t == "POINT":
            r2 = query(
                conn,
                f"MATCH {entity} WHERE id(e) = $id RETURN e[$k].srid, e[$k].x, e[$k].y, "
                "CASE WHEN e[$k].srid IN [4979, 9157] THEN e[$k].z ELSE null END",
                p,
            )
            f = r2[0]
            val = value.database_point(int(f[0]), _float(f[1]), _float(f[2]), _z(f[3]))
        else:
            val = value.database_scalar(vt, text)
        if strip_generated and k == "@id" and t == "STRING" and _is_generated(text):
            continue  # a generated identifier is compared without its `@id`
        out[k] = val
    return out


def dump_database(conn, strip_generated: bool = False) -> Graph:
    """Read the whole database as lines. With `strip_generated`, an `@id` like `n0`, `r0` or `a0` is left out,
    so a reload of an export equals the original (ADR-015 section 2.3)."""
    lines: dict[int, str] = {}
    for id_, labels in query(conn, "MATCH (e) RETURN id(e), labels(e) ORDER BY id(e)"):
        props = properties(conn, "(e)", id_, strip_generated)
        lines[id_] = node_line(list(labels), props)
    rels = []
    for id_, ty, a, b in query(
        conn, "MATCH (a)-[e]->(b) RETURN id(e), type(e), id(a), id(b) ORDER BY id(e)"
    ):
        props = properties(conn, "()-[e]->()", id_, strip_generated)
        rels.append(relationship_line(ty, props, lines[a], lines[b]))
    return Graph(list(lines.values()), rels)


def _only_in(a: list[str], b: list[str]) -> list[str]:
    rest = list(b)
    out = []
    for x in a:
        if x in rest:
            rest.remove(x)
        else:
            out.append(x)
    return out


def describe_difference(expected: Graph, got: Graph) -> str:
    """What differs between an expected graph and the one read from the database, as a message."""
    parts = []
    parts += [f"expected node missing: {l}" for l in _only_in(expected.nodes, got.nodes)]
    parts += [f"unexpected node: {l}" for l in _only_in(got.nodes, expected.nodes)]
    parts += [
        f"expected relationship missing: {l}"
        for l in _only_in(expected.relationships, got.relationships)
    ]
    parts += [
        f"unexpected relationship: {l}" for l in _only_in(got.relationships, expected.relationships)
    ]
    return "; ".join(parts)
