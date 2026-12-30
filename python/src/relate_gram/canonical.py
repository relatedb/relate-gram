"""The multiline format of a graph kept in a file (ADR-021; ports src/canonical.rs).

A file's elements are read from its own gram-frame lowering, with no database, into the units the
composition operations combine; `write` gives the text.
"""

from __future__ import annotations

import bisect
from dataclasses import dataclass, field, replace

from gram_value import TaggedValue

from .export import _canonical, identifier, name
from .profile import _has_record


class NoText(Exception):
    """Why a value or a file cannot be written."""


@dataclass
class Prop:
    key: str
    text: str
    embedding: bool = False


@dataclass
class Node:
    id: "str | None" = None
    labels: list[str] = field(default_factory=list)
    props: list[Prop] = field(default_factory=list)
    defined: bool = False
    #: Byte offsets of the pattern in its source.
    pos: "tuple[int, int]" = (0, 0)


#: One end of a relationship: an identifier, or an anonymous node written where it stands.
End = "str | Node"


@dataclass
class Hop:
    id: "str | None"
    ty: "str | None"
    props: list[Prop]
    backward: bool
    to: "str | Node"
    pos: "tuple[int, int]" = (0, 0)


@dataclass
class Chain:
    start: "str | Node"
    hops: list[Hop]


#: One thing written as a statement: a `Node` or a `Chain`.
Unit = "Node | Chain"


def prop_of(key: str, value) -> Prop:
    try:
        text = _canonical(value)
    except Exception as e:  # noqa: BLE001 - the reason becomes a diagnostic
        raise NoText(str(e)) from None
    return Prop(key, text, isinstance(value, TaggedValue) and value.tag == "embedding")


def _ordered(props: list[Prop]) -> list[Prop]:
    return sorted(props, key=lambda p: (p.embedding, p.key))


def _block(head: str, props: list[Prop], tail: str) -> str:
    if not props:
        return head + tail
    body = "".join(f"  {name(p.key)}: {p.text},\n" for p in props)
    return f"{head} {{\n{body}}}{tail}"


def _node_text(n: Node) -> str:
    head = "("
    if n.id is not None:
        head += identifier(n.id)
    head += "".join(":" + name(label) for label in sorted(n.labels))
    props = _ordered(n.props)
    if not props and not n.labels and n.defined and n.id is not None:
        return head + " {})"
    return _block(head, props, ")")


def _end_text(e) -> str:
    return f"({identifier(e)})" if isinstance(e, str) else _node_text(e)


def _hop_text(h: Hop) -> str:
    head = "["
    if h.id is not None:
        head += identifier(h.id)
    if h.ty is not None:
        head += ":" + name(h.ty)
    body = _block(head, _ordered(h.props), "]")
    return f"<-{body}-" if h.backward else f"-{body}->"


def _unit_text(u) -> str:
    if isinstance(u, Node):
        return _node_text(u)
    return _end_text(u.start) + "".join(_hop_text(h) + _end_text(h.to) for h in u.hops)


def _unit_key(u):
    """The order of ADR-021 section 2.2: identified units by identifier, definitions first, then
    the others by their text."""
    ident = None
    if isinstance(u, Node):
        if u.id is not None:
            ident = (u.id, u.defined)
    elif len(u.hops) == 1 and u.hops[0].id is not None:
        h = u.hops[0]
        ident = (h.id, h.ty is not None or bool(h.props))
    if ident is None:
        return (1, _unit_text(u), False)
    return (0, ident[0], not ident[1])


def write(record: "list[Prop] | None", units: list) -> str:
    parts = []
    if record is not None:
        # `kind` first, the others in order (ADR-021 section 2.2).
        props = sorted(record, key=lambda p: (p.key != "kind", p.key))
        parts.append(_block("", props, "").lstrip() if props else "{}")
    parts += [_unit_text(u) for u in sorted(units, key=_unit_key)]
    return "\n\n".join(parts) + "\n" if parts else ""


# --- the file side -------------------------------------------------------------------------------


def _props_of(entries) -> list[Prop]:
    return [prop_of(k, v) for k, v in entries]


def from_lowering(data: bytes, rows: list, provenance) -> "list":
    """The units of a file's elements, from a lowering of `data` that has no syntax error.

    Raises `NoText` for a construct the format does not cover.
    """
    prov = provenance.rows
    n = len(rows)

    # The spans of the hops: a node inside one is an end of it, not a statement.
    hop_rows = sorted((h for h in range(1, n) if prov[h].spelling == "arrow"), key=lambda h: prov[h].span[0])
    hop_spans = [tuple(prov[h].span) for h in hop_rows]
    starts = [s for s, _ in hop_spans]

    def standalone(at) -> bool:
        i = bisect.bisect_right(starts, at[0])
        return not any(s <= at[0] and at[1] <= e for s, e in hop_spans[max(i - 2, 0) : i])

    if any(p.spelling in ("bracket", "annotation-shorthand") for p in prov[1:]):
        raise NoText("a bracket pattern or an annotation cannot be written in this format")

    def node_of(h: int) -> Node:
        ident, labels, props, _ = rows[h]
        p = prov[h]
        defined = False
        if p.spelling != "bare-reference":
            start = p.id_span[1] if p.id_span else p.span[0] + 1
            defined = bool(labels) or bool(props.entries) or _has_record(data, start, max(p.span[1] - 1, 0))
        return Node(ident, list(labels), _props_of(props.entries), defined, tuple(p.span))

    def end_of(m: int):
        return rows[m][0] if rows[m][0] is not None else node_of(m)

    units: list = []
    for h in range(1, n):
        if prov[h].spelling not in ("node", "bare-reference"):
            continue
        node = node_of(h)
        p = prov[h]
        if node.id is None:
            emit = standalone(p.span)
        elif node.defined:
            emit = True
        else:
            mentions = p.mentions
            emit = any(standalone(m) for m in mentions) or (not mentions and standalone(p.span))
        if emit:
            units.append(node)

    # Hops, joined where they share an anonymous node.
    hops = []  # (left, right, source, target, Hop, left_end)
    for h in hop_rows:
        ident, labels, props, members = rows[h]
        if len(members) < 2:
            continue
        s, t = members[0], members[1]
        arrow = prov[h].arrow
        backward = arrow is not None and arrow.direction == "backward"
        left, right = (t, s) if backward else (s, t)
        left_end = end_of(left)
        hop = Hop(
            ident,
            labels[0] if labels else None,
            _props_of(props.entries),
            backward,
            end_of(right),
            tuple(prov[h].span),
        )
        hops.append((left, right, s, t, hop, left_end))
    i = 0
    while i < len(hops):
        j = i
        while j + 1 < len(hops) and rows[hops[j][1]][0] is None and hops[j][1] == hops[j + 1][0]:
            j += 1
        if i == j:
            # One hop is written `(source)-[...]->(target)`, whichever way it was written.
            _, _, source, target, hop, _ = hops[i]
            units.append(Chain(end_of(source), [replace(hop, backward=False, to=end_of(target))]))
        else:
            units.append(Chain(hops[i][5], [h[4] for h in hops[i : j + 1]]))
        i = j + 1
    return units
