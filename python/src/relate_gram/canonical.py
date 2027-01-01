"""The multiline format of a graph kept in a file (ADR-021; ports src/canonical.rs).

A file's elements are read from its own gram-frame lowering, with no database, into the units the
composition operations combine; `write` gives the text.
"""

from __future__ import annotations

import bisect
from dataclasses import dataclass, field, replace

from gram_value import TaggedValue

from .comments import scan
from .export import _canonical, identifier, name
from .profile import _has_record


class NoText(Exception):
    """Why a value or a file cannot be written."""


@dataclass
class Prop:
    key: str
    text: str
    embedding: bool = False
    #: The comments of the property; they play no part in equality.
    notes: list[str] = field(default_factory=list, compare=False)


@dataclass
class Node:
    id: "str | None" = None
    labels: list[str] = field(default_factory=list)
    props: list[Prop] = field(default_factory=list)
    defined: bool = False
    #: Byte offsets of the pattern in its source.
    pos: "tuple[int, int]" = (0, 0)
    notes: list[str] = field(default_factory=list, compare=False)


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
    notes: list[str] = field(default_factory=list, compare=False)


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


@dataclass
class Document:
    """A file's elements, its header record, and the comments that belong to no element."""

    units: list = field(default_factory=list)
    record: "list[Prop] | None" = None
    #: The comments of the header record itself; those of a key are on its property.
    record_notes: list[str] = field(default_factory=list)
    #: The comments after the last element.
    tail: list[str] = field(default_factory=list)


def _lines_of(notes) -> str:
    return "".join(note + "\n" for note in notes)


def _block(head: str, props: list[Prop], tail: str, notes: bool = True) -> str:
    """`head`, the properties in `{ }`, `tail`. The text that orders elements leaves the comments out."""
    if not props:
        return head + tail
    body = "".join(
        "".join(f"  {note}\n" for note in (p.notes if notes else ())) + f"  {name(p.key)}: {p.text},\n" for p in props
    )
    return f"{head} {{\n{body}}}{tail}"


def _node_text(n: Node, notes: bool = True) -> str:
    head = "("
    if n.id is not None:
        head += identifier(n.id)
    head += "".join(":" + name(label) for label in sorted(n.labels))
    props = _ordered(n.props)
    if not props and not n.labels and n.defined and n.id is not None:
        return head + " {})"
    return _block(head, props, ")", notes)


def _end_text(e, notes: bool = True) -> str:
    return f"({identifier(e)})" if isinstance(e, str) else _node_text(e, notes)


def _hop_text(h: Hop, notes: bool = True) -> str:
    head = "["
    if h.id is not None:
        head += identifier(h.id)
    if h.ty is not None:
        head += ":" + name(h.ty)
    body = _block(head, _ordered(h.props), "]", notes)
    return f"<-{body}-" if h.backward else f"-{body}->"


def _unit_text(u, notes: bool = True) -> str:
    if isinstance(u, Node):
        return _node_text(u, notes)
    return _end_text(u.start, notes) + "".join(_hop_text(h, notes) + _end_text(h.to, notes) for h in u.hops)


def _unit_notes(u) -> str:
    """The comments written above a unit."""
    if isinstance(u, Node):
        return _lines_of(u.notes)
    out = list(u.start.notes) if isinstance(u.start, Node) else []
    for h in u.hops:
        out += h.notes
        if isinstance(h.to, Node):
            out += h.to.notes
    return _lines_of(out)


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
        return (1, _unit_text(u, False), False)
    return (0, ident[0], not ident[1])


def write(doc: Document) -> str:
    parts = []
    # With no header record to sit above, its comments lead the first element.
    lead = _lines_of(doc.record_notes)
    if doc.record is not None:
        # `kind` first, the others in order (ADR-021 section 2.2).
        props = sorted(doc.record, key=lambda p: (p.key != "kind", p.key))
        parts.append(lead + (_block("", props, "").lstrip() if props else "{}"))
        lead = ""
    for u in sorted(doc.units, key=_unit_key):
        parts.append(lead + _unit_notes(u) + _unit_text(u))
        lead = ""
    tail = lead + _lines_of(doc.tail)
    if tail:
        parts.append(tail[:-1])
    return "\n\n".join(parts) + "\n" if parts else ""


# --- the file side -------------------------------------------------------------------------------


def _props_of(entries) -> list[Prop]:
    return [prop_of(k, v) for k, v in entries]


def from_lowering(data: bytes, rows: list, provenance) -> Document:
    """A file's elements, from a lowering of `data` that has no syntax error.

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
    record = None
    if prov[0].record_span is not None or rows[0][2].entries:
        record = _props_of(rows[0][2].entries)
    doc = Document(units, record)
    mentions = [(m[0], rows[h][0]) for h in range(1, n) if rows[h][0] is not None for m in prov[h].mentions]
    _attach(doc, scan(data, provenance), mentions, [row[0] for row in rows])
    return doc


def _nodes(u) -> list:
    """The nodes a unit writes."""
    if isinstance(u, Node):
        return [u]
    ends = [u.start] + [h.to for h in u.hops]
    return [e for e in ends if isinstance(e, Node)]


def _give(bag: "tuple[list, dict]", notes: list, props: list) -> None:
    element, by_key = bag
    notes += element
    for p in props:
        p.notes += by_key.pop(p.key, [])
    # A comment of a property the element does not have stays with the element.
    for key in sorted(by_key):
        notes += by_key[key]


def _attach(doc: Document, found, mentions: list, ids: list) -> None:
    """Give each comment to the header record, an element or a property of `doc` (ADR-021 section
    2.7). `mentions` are the places an identifier appears."""
    if not found.comments:
        return
    patterns = found.patterns
    starts = [p.start for p in patterns]
    # The patterns that have an element of their own, by where they start.
    slots: set = set()
    by_id: dict = {}
    for u in doc.units:
        for node in _nodes(u):
            slots.add(node.pos[0])
            if node.id is not None:
                by_id[node.id] = node.pos[0]

    def arrow_of(h: Hop) -> "int | None":
        i = bisect.bisect_right(starts, h.pos[0])
        return starts[i] if i < len(starts) and starts[i] < h.pos[1] else None

    for u in doc.units:
        if isinstance(u, Chain):
            for h in u.hops:
                at = arrow_of(h)
                if at is not None:
                    slots.add(at)
                    if h.id is not None:
                        by_id[h.id] = at
    # The header record is the pattern that starts where no element does, at the front.
    header = starts[0] if doc.record is not None and starts and starts[0] not in slots else None
    if header is not None:
        slots.add(header)
    mentioned = {at: by_id[ident] for at, ident in mentions if ident in by_id}

    def slot(i: int, after: bool) -> "int | None":
        """The slot for pattern `i`: its own, or that of the relationship it writes again; else one
        of its statement, looking forward first for a comment before it and backward first for one
        after it; else the element it names."""
        p = patterns[i]
        if p.start in slots:
            return p.start
        if p.restates is not None and ids[p.restates] in by_id:
            return by_id[ids[p.restates]]

        def own(indexes):
            for j in indexes:
                if patterns[j].statement != p.statement:
                    break
                if patterns[j].start in slots:
                    return patterns[j].start
            return None

        forward, backward = range(i + 1, len(patterns)), range(i - 1, -1, -1)
        first, second = (backward, forward) if after else (forward, backward)
        at = own(first)
        if at is None:
            at = own(second)
        return mentioned.get(p.start) if at is None else at

    bags: dict = {}
    for kind, index, key, note in found.comments:
        at = None if kind == "tail" else slot(index, kind == "after")
        if at is None:
            doc.tail.append(note)
            continue
        bag = bags.setdefault(at, ([], {}))
        if kind == "property" and patterns[index].start in slots:
            bag[1].setdefault(key, []).append(note)
        else:
            bag[0].append(note)
    if header is not None and header in bags:
        _give(bags.pop(header), doc.record_notes, doc.record)
    for u in doc.units:
        for node in _nodes(u):
            if node.pos[0] in bags:
                _give(bags.pop(node.pos[0]), node.notes, node.props)
        if isinstance(u, Chain):
            for h in u.hops:
                at = arrow_of(h)
                if at in bags:
                    _give(bags.pop(at), h.notes, h.props)
