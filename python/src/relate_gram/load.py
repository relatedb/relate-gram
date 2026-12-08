"""Matching a load plan against the database and writing it in one transaction (ports src/load.rs and the
`load` entry of src/lib.rs; ADR-001 section 2.7, ADR-004, ADR-011, ADR-014).

Transaction: the connection must not be in a transaction (see `_in_transaction`, which reads the engine's
fact through ``Connection._transaction_open()`` as export.py does, falling back to ``not conn.autocommit``).
The load then sets ``autocommit = False``, runs every statement (the first opens the engine transaction),
commits on success, rolls back on any failure, and restores the previous ``autocommit`` in every case.
A failed statement leaves the engine transaction unusable, so nothing is retried.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

from . import diagnostics as code
from .diagnostics import Diagnostic, Span
from .profile import LoadPlan, PlannedNode, PlannedRel, Lowered, node_identity, rel_identity
from .read import Malformed, read
from .report import LoadCounts, LoadFailure, LoadReport
from .settings import LoadSettings
from .values import (
    NotStorable,
    NulInName,
    Tag,
    cypher_name,
    embedding_kind,
    group_items,
    to_value,
    typed_expr,
    typed_param,
    typed_tag,
    zone_of,
)
from gram_value import ArrayValue

__all__ = ["load", "LoadFailure", "LoadReport", "LoadCounts"]

#: The most rows one statement carries (research R5).
BATCH = 5_000


class _Errors(Exception):
    """Errors that end the load: rolled back, reported."""

    def __init__(self, diagnostics: list[Diagnostic]) -> None:
        super().__init__("the load failed")
        self.diagnostics = diagnostics


def _db_error(e: object) -> Diagnostic:
    return Diagnostic.error(code.LOAD_DATABASE_ERROR, None, str(e))


@dataclass
class _Written:
    nodes_created: int = 0
    nodes_updated: int = 0
    relationships_created: int = 0
    relationships_updated: int = 0
    #: Warnings that depend on what the database held.
    warnings: list[Diagnostic] = field(default_factory=list)


def _name(text: str) -> str:
    try:
        return cypher_name(text)
    except NulInName:
        raise _Errors([_db_error("a name contains a NUL")]) from None


def _int(v: Any) -> int | None:
    return v if isinstance(v, int) and not isinstance(v, bool) else None


def _stored_text(v: Any) -> str | None:
    """The text of a stored identity value (ADR-001 section 2.1)."""
    if isinstance(v, str):
        return v
    i = _int(v)
    return None if i is None else str(i)


def _props(identity: str | None, props: list[tuple[str, Lowered]]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    if identity is not None:
        out["@id"] = identity
    for k, v in props:
        if not v.is_typed():
            try:
                out[k] = to_value(v.value)
            except NotStorable as e:
                raise _Errors([_db_error(e)]) from None
    return out


def _label_set(n: PlannedNode) -> list[str]:
    return sorted(set(n.labels))


def _label_pattern(var: str, labels: list[str]) -> str:
    return var + "".join(":" + _name(label) for label in labels)


def _run(cur: Any, cypher: str, params: dict[str, Any] | None = None) -> list[list[Any]]:
    try:
        if params is None:
            cur.execute(cypher)
        else:
            cur.execute(cypher, params)
        try:
            return [list(r.values()) if isinstance(r, dict) else list(r) for r in cur.fetchall()]
        except Exception:  # a statement that returns no rows
            return []
    except Exception as e:
        raise _Errors([_db_error(e)]) from None


@dataclass
class _StoredRel:
    id: int
    ty: str
    start: int
    end: int


@dataclass
class _IdentityTable:
    nodes: dict[str, list[int]] = field(default_factory=dict)
    rels: dict[str, list[_StoredRel]] = field(default_factory=dict)


def _scan(cur: Any, settings: LoadSettings) -> _IdentityTable:
    """One scan of the existing elements, as a table from identity text (ADR-001 section 2.7)."""
    node_prop = settings.node_id_property or "@id"
    rel_prop = settings.relationship_id_property or "@id"
    table = _IdentityTable()
    for row in _run(cur, f"MATCH (n) RETURN id(n), n.{_name(node_prop)}"):
        nid, text = _int(row[0]), _stored_text(row[1])
        if nid is not None and text is not None:
            table.nodes.setdefault(text, []).append(nid)
    for row in _run(cur, f"MATCH (a)-[r]->(b) RETURN id(r), r.{_name(rel_prop)}, type(r), id(a), id(b)"):
        text = _stored_text(row[1])
        if text is None:
            continue
        rid, start, end = _int(row[0]), _int(row[3]), _int(row[4])
        if rid is None or start is None or end is None or not isinstance(row[2], str):
            continue
        table.rels.setdefault(text, []).append(_StoredRel(rid, row[2], start, end))
    return table


def _join(ids: list[int]) -> str:
    return ", ".join(str(i) for i in ids)


def _resolve(
    plan: LoadPlan, table: _IdentityTable, settings: LoadSettings
) -> tuple[list[int | None], list[int | None]]:
    """For each planned element, the stored element it matches, if any. Raises `_Errors`."""
    errors: list[Diagnostic] = []
    # Nodes and relationships share the `@id` space only when both use it.
    shared = settings.node_id_property is None and settings.relationship_id_property is None
    node: list[int | None] = []
    for n in plan.nodes:
        text = node_identity(n, settings)
        if text is None:
            node.append(None)
            continue
        found = table.nodes.get(text)
        if not found:
            if shared and text in table.rels:
                errors.append(
                    Diagnostic.error(
                        code.MATCH_KIND_DIFFERS,
                        n.span,
                        f"`{text}` is a stored relationship, and the file uses it as a node",
                    )
                )
            node.append(None)
        elif len(found) == 1:
            node.append(found[0])
        else:
            errors.append(
                Diagnostic.error(
                    code.MATCH_DB_DUPLICATE,
                    n.span,
                    f"{len(found)} stored nodes have the identity `{text}`: ids {_join(found)}",
                )
            )
            node.append(None)
    rel: list[int | None] = []
    for r in plan.rels:
        text = rel_identity(r, settings)
        if text is None:
            rel.append(None)
            continue
        found_r = table.rels.get(text)
        if not found_r:
            if shared and text in table.nodes:
                errors.append(
                    Diagnostic.error(
                        code.MATCH_KIND_DIFFERS,
                        r.span,
                        f"`{text}` is a stored node, and the file uses it as a relationship",
                    )
                )
            rel.append(None)
        elif len(found_r) == 1:
            one = found_r[0]
            ty = r.rel_type or ""
            if one.ty != ty or (node[r.start], node[r.end]) != (one.start, one.end):
                errors.append(
                    Diagnostic.error(
                        code.MATCH_TYPE_DIFFERS,
                        r.span,
                        f"the stored relationship `{text}` is `{one.ty}` from node {one.start} to node "
                        f"{one.end}; the file has `{ty}` between different nodes or a different type",
                    )
                )
            rel.append(one.id)
        else:
            errors.append(
                Diagnostic.error(
                    code.MATCH_DB_DUPLICATE,
                    r.span,
                    f"{len(found_r)} stored relationships have the identity `{text}`: ids "
                    f"{_join([m.id for m in found_r])}",
                )
            )
            rel.append(None)
    if errors:
        raise _Errors(errors)
    return node, rel


def _probe_sixteen_bit(cur: Any, plan: LoadPlan) -> None:
    """Find out, before anything is written, whether the database accepts 16-bit vectors, if the plan holds
    any `F16` or `BF16` embedding (ADR-014 section 2.2). The loader never sets the flag."""
    affected: list[Span | None] = [
        v.span
        for props in [n.props for n in plan.nodes] + [r.props for r in plan.rels]
        for _, v in props
        if embedding_kind(v) in ("FLOAT16", "BFLOAT16")
    ]
    if not affected:
        return
    try:
        cur.execute("RETURN vector([0.0], 1, FLOAT16)")
        cur.fetchall()
    except Exception as e:
        raise _Errors(
            [
                Diagnostic.error(
                    code.VALUE_TAG_CONTENT,
                    span,
                    f"this database does not accept 16-bit vectors ({e}); start the process with "
                    "RELATE_PREVIEW=float16-coordinate-types to load `F16` and `BF16` embeddings",
                )
                for span in affected
            ]
        ) from None


@dataclass(frozen=True)
class _TypedGroup:
    node: bool
    key: str
    tag: str
    kind: str
    list: bool


def _typed_failure(message: str, values: list[Lowered]) -> list[Diagnostic]:
    """Report a database rejection of one group as `value.tag-content` at the values it names, found by
    matching the text the message quotes (ADR-011 section 2.3)."""
    items = group_items(values)
    hits = [
        i
        for i in items
        if i.content and (i.content in message or ((z := zone_of(i.content)) is not None and z in message))
    ]
    if not hits:
        hits = items[:1]
    return [
        Diagnostic.error(
            code.VALUE_TAG_CONTENT,
            i.span,
            f"the database rejected the content of the `{i.tag.tag_name}` tag: {message}",
        )
        for i in hits
    ]


def _write_typed(cur: Any, plan: LoadPlan, node_ids: list[int], rel_ids: list[int]) -> None:
    """One batched statement per (element kind, key, tag, scalar or list) group, by internal id, after the
    basic properties (ADR-011 section 2.7)."""
    writes: list[tuple[bool, int, str, Lowered]] = []
    for k, n in enumerate(plan.nodes):
        writes += [(True, node_ids[k], key, v) for key, v in n.props if v.is_typed()]
    for k, r in enumerate(plan.rels):
        writes += [(False, rel_ids[k], key, v) for key, v in r.props if v.is_typed()]
    groups: dict[_TypedGroup, list[tuple[bool, int, str, Lowered]]] = {}
    for w in writes:
        tag = typed_tag(w[3])
        if tag is None:
            continue
        g = _TypedGroup(w[0], w[2], tag.tag_name, embedding_kind(w[3]), isinstance(w[3].value, ArrayValue))
        groups.setdefault(g, []).append(w)
    # The Rust loader walks its groups in key order (a BTreeMap); keep that order.
    for g in sorted(groups, key=lambda g: (g.node, g.key, g.tag, g.kind, g.list)):
        members = groups[g]
        tag = Tag.from_name(g.tag)
        assert tag is not None
        name = _name(g.key)
        expr = f"[x IN r.v | {typed_expr(tag, g.kind, 'x')}]" if g.list else typed_expr(tag, g.kind, "r.v")
        pattern = "(n)" if g.node else "()-[n]->()"
        cypher = f"UNWIND $rows AS r MATCH {pattern} WHERE id(n) = r.id SET n.{name} = {expr}"
        for at in range(0, len(members), BATCH):
            chunk = members[at : at + BATCH]
            rows = []
            for _, eid, _, lowered in chunk:
                v = lowered.value
                param = [typed_param(i) for i in v.items] if isinstance(v, ArrayValue) else typed_param(v)
                rows.append({"id": eid, "v": param})
            try:
                cur.execute(cypher, {"rows": rows})
                cur.fetchall()
            except Exception as e:
                raise _Errors(_typed_failure(str(e), [m[3] for m in chunk])) from None


def _write_plan(
    cur: Any, plan: LoadPlan, settings: LoadSettings, node_match: list[int | None], rel_match: list[int | None]
) -> tuple[_Written, list[int], list[int]]:
    written = _Written()
    ids: list[int] = [m or 0 for m in node_match]
    # With an identity property the gram identifier is not stored (ADR-001 section 2.10).
    node_stored = (lambda n: None) if settings.node_id_property is not None else (lambda n: n.key)
    rel_stored = (lambda r: None) if settings.relationship_id_property is not None else (lambda r: r.key)

    # Create the unmatched nodes: runs of consecutive nodes with one label set, in order of appearance.
    to_create = [i for i in range(len(plan.nodes)) if node_match[i] is None]
    i = 0
    while i < len(to_create):
        labels = _label_set(plan.nodes[to_create[i]])
        j = i
        while j < len(to_create) and j - i < BATCH and _label_set(plan.nodes[to_create[j]]) == labels:
            j += 1
        pattern = _label_pattern("n", labels)
        rows = [
            {"i": k, "props": _props(node_stored(plan.nodes[k]), plan.nodes[k].props)} for k in to_create[i:j]
        ]
        result = _run(cur, f"UNWIND $rows AS r CREATE ({pattern}) SET n = r.props RETURN r.i, id(n)", {"rows": rows})
        if len(result) != j - i:
            raise _Errors([_db_error("a node batch returned an unexpected number of rows")])
        for row in result:
            k, nid = _int(row[0]), _int(row[1])
            if k is None or nid is None:
                raise _Errors([_db_error("a node batch returned a non-integer id")])
            ids[k] = nid
        written.nodes_created += j - i
        i = j

    # Update the matched nodes the file defines: the file's properties win, stated labels are added,
    # nothing else changes. A matched reference is left alone.
    matched_defined = [i for i in range(len(plan.nodes)) if node_match[i] is not None and plan.nodes[i].defined]
    for at in range(0, len(matched_defined), BATCH):
        rows = [{"id": ids[k], "props": _props(None, plan.nodes[k].props)} for k in matched_defined[at : at + BATCH]]
        _run(cur, "UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET n += r.props", {"rows": rows})
    by_labels: dict[tuple[str, ...], list[dict[str, Any]]] = {}
    for k in matched_defined:
        labels = _label_set(plan.nodes[k])
        if labels:
            by_labels.setdefault(tuple(labels), []).append({"id": ids[k]})
    for labels_t in sorted(by_labels):
        pattern = _label_pattern("n", list(labels_t))
        rows = by_labels[labels_t]
        for at in range(0, len(rows), BATCH):
            _run(
                cur,
                f"UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET {pattern}",
                {"rows": rows[at : at + BATCH]},
            )
    written.nodes_updated = len(matched_defined)

    # Update the matched relationships.
    matched_rels = [i for i in range(len(plan.rels)) if rel_match[i] is not None]
    for at in range(0, len(matched_rels), BATCH):
        rows = [
            {"id": rel_match[k], "props": _props(None, plan.rels[k].props)} for k in matched_rels[at : at + BATCH]
        ]
        _run(cur, "UNWIND $rows AS r MATCH ()-[x]->() WHERE id(x) = r.id SET x += r.props", {"rows": rows})
    written.relationships_updated = len(matched_rels)

    # Create the unmatched relationships: runs with one type, in order of appearance.
    rel_ids: list[int] = [m or 0 for m in rel_match]
    rel_create = [i for i in range(len(plan.rels)) if rel_match[i] is None]

    def ty_of(k: int) -> str:
        return plan.rels[k].rel_type or ""

    i = 0
    while i < len(rel_create):
        ty = ty_of(rel_create[i])
        j = i
        while j < len(rel_create) and j - i < BATCH and ty_of(rel_create[j]) == ty:
            j += 1
        rows = [
            {
                "i": k,
                "s": ids[plan.rels[k].start],
                "e": ids[plan.rels[k].end],
                "props": _props(rel_stored(plan.rels[k]), plan.rels[k].props),
            }
            for k in rel_create[i:j]
        ]
        result = _run(
            cur,
            "UNWIND $rows AS r MATCH (a) WHERE id(a) = r.s MATCH (b) WHERE id(b) = r.e "
            f"CREATE (a)-[x:{_name(ty)}]->(b) SET x = r.props RETURN r.i, id(x)",
            {"rows": rows},
        )
        if len(result) != j - i:
            raise _Errors([_db_error("a relationship batch returned an unexpected number of rows")])
        for row in result:
            k, rid = _int(row[0]), _int(row[1])
            if k is None or rid is None:
                raise _Errors([_db_error("a relationship batch returned a non-integer id")])
            rel_ids[k] = rid
        written.relationships_created += j - i
        i = j

    # Nodes created only because they were referenced (ADR-001 section 2.3).
    for k, n in enumerate(plan.nodes):
        if node_match[k] is None:
            w = n.reference_only_warning()
            if w is not None:
                written.warnings.append(w)
    return written, ids, rel_ids


def _write(conn: Any, plan: LoadPlan, settings: LoadSettings) -> _Written:
    """Match the plan against the database and write it, in one transaction: committed on success, rolled
    back on any failure."""
    was_autocommit = conn.autocommit
    conn.autocommit = False
    try:
        try:
            cur = conn.cursor()
            _probe_sixteen_bit(cur, plan)
            table = _scan(cur, settings)
            node_match, rel_match = _resolve(plan, table, settings)
            written, node_ids, rel_ids = _write_plan(cur, plan, settings, node_match, rel_match)
            _write_typed(cur, plan, node_ids, rel_ids)
            conn.commit()
            return written
        except BaseException as e:
            try:
                conn.rollback()
            except Exception:
                pass
            if isinstance(e, Exception) and not isinstance(e, _Errors):
                raise _Errors([_db_error(e)]) from None
            raise
    finally:
        conn.autocommit = was_autocommit


def _in_transaction(conn: Any) -> bool:
    """Whether the engine has a transaction open on `conn` (the same observation as export.py)."""
    probe = getattr(conn, "_transaction_open", None)
    if probe is not None:
        return bool(probe())
    return not conn.autocommit


def _sort_key(d: Diagnostic) -> float:
    return d.span.start if d.span is not None else float("inf")


def load(conn: Any, source: "bytes | str", settings: LoadSettings | None = None) -> LoadReport:
    """Load gram text into a Relate database in one transaction (ports `relate_gram::load`).

    Raises `LoadFailure` on any error; the database is then unchanged.
    """
    settings = settings or LoadSettings()
    if _in_transaction(conn):
        raise LoadFailure.new(
            [
                Diagnostic.error(
                    code.LOAD_IN_TRANSACTION,
                    None,
                    "the connection is already in a transaction; commit or roll it back first",
                )
            ],
            settings.max_diagnostics,
        )
    try:
        plan = read(source, settings)
    except Malformed as m:
        raise LoadFailure(m.diagnostics, m.total) from None
    if plan.has_errors():
        raise LoadFailure.new(plan.diagnostics, settings.max_diagnostics)
    try:
        written = _write(conn, plan, settings)
    except _Errors as e:
        raise LoadFailure.new(list(plan.diagnostics) + e.diagnostics, settings.max_diagnostics) from None

    diagnostics = list(plan.diagnostics) + written.warnings
    anonymous = sum(1 for n in plan.nodes if node_identity(n, settings) is None) + sum(
        1 for r in plan.rels if rel_identity(r, settings) is None
    )
    if anonymous > 0:
        diagnostics.append(
            Diagnostic.warning(code.LOAD_ANONYMOUS, None, f"{anonymous} element(s) were loaded without an identifier")
        )
    diagnostics.sort(key=_sort_key)
    counts = LoadCounts(
        nodes_created=written.nodes_created,
        nodes_updated=written.nodes_updated,
        relationships_created=written.relationships_created,
        relationships_updated=written.relationships_updated,
        elements_without_identifier=anonymous,
        reference_only_nodes=len(written.warnings),
        tags_dropped=sum(1 for d in diagnostics if d.code == code.VALUE_TAG_DROPPED),
    )
    return LoadReport(diagnostics, counts)
