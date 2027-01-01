"""Exporting a Relate database as gram text (ports src/export.rs, src/names.rs; ADR-002, ADR-006, ADR-011, ADR-013, ADR-014).

The database is read in one transaction, nodes and relationships in ``id()`` order. Every problem is
collected before any text is produced.

Transaction state: relate-db keeps no Python-side mirror of a transaction; the engine's own fact is read
through ``Connection._transaction_open()`` (private, but the only accessor: DB-API's public ``autocommit`` says
only how the next statement will run). A connection is "in a transaction" when the engine has one open, which
for a connection with ``autocommit = False`` starts at its first statement and lasts until ``commit()`` or
``rollback()``. If a future relate-db drops that accessor the check falls back to ``not autocommit``, which is
stricter (it also refuses a fresh ``autocommit = False`` connection).

The read transaction is made through the public API: ``autocommit`` is switched off, the queries run (the first
opens the engine transaction), then ``rollback()`` ends it and ``autocommit`` is restored.
"""

from __future__ import annotations

import datetime
import math
import struct
from dataclasses import dataclass, field
from decimal import Decimal
from typing import Any

import gram_frame
import gram_value

from . import diagnostics as codes
from .diagnostics import Diagnostic
from .settings import ExportSettings, IdentityMode
from .typed import TEXT_TAGS


# --- names (ports src/names.rs) -------------------------------------------------------------------

_ASCII_ALNUM = frozenset("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")
_ASCII_ALPHA = frozenset("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")
# Unicode White_Space (what Rust's char::is_whitespace tests); Python's str.isspace adds U+001C to U+001F.
_WHITE_SPACE = frozenset(
    "\t\n\v\f\r \u0085             "
    "    　"
)


def _is_symbol(text: str) -> bool:
    if not text or not (text[0] in _ASCII_ALPHA or text[0] == "_"):
        return False
    return all(c in _ASCII_ALNUM or c in "_.-@" for c in text[1:])


def _is_integer(text: str) -> bool:
    """``-?(0|[1-9][0-9]*)`` with ASCII digits."""
    digits = text[1:] if text.startswith("-") else text
    if not digits:
        return False
    if digits == "0":
        return True
    return digits[0] in "123456789" and all(c in "0123456789" for c in digits[1:])


_CONTROL_ESCAPES = {"\\": "\\\\", "\n": "\\n", "\r": "\\r", "\t": "\\t", "\b": "\\b", "\f": "\\f"}
_BACKTICK_ESCAPES = {"`": "\\`", **_CONTROL_ESCAPES}
_STRING_ESCAPES = {'"': '\\"', **_CONTROL_ESCAPES}


def _backticked(text: str, escape_slashes: bool = True) -> str:
    # With `escape_slashes`, for a name, a "/" in the leading run of blanks and slashes is escaped
    # (SPIKE-003): a comment token can otherwise start where a quoted text starts. A value is
    # written as it is (ADR-013 section 2.5).
    out = ["`"]
    leading = escape_slashes
    for c in text:
        if leading and c == "/":
            out.append("\\/")
            continue
        if c not in _WHITE_SPACE:
            leading = False
        out.append(_BACKTICK_ESCAPES.get(c, c))
    out.append("`")
    return "".join(out)


def identifier(text: str) -> str:
    """An element identifier as gram text: a bare integer or symbol when it can be one, else backticked."""
    if _is_integer(text) or (_is_symbol(text) and text not in ("true", "false")):
        return text
    return _backticked(text)


def name(text: str) -> str:
    """A label, relationship type or property key as gram text."""
    return text if _is_symbol(text) else _backticked(text)


def string_literal(text: str) -> str:
    """A string value as gram text: double quoted (ADR-025 sections 2.2 and 2.7)."""
    return '"' + "".join(_STRING_ESCAPES.get(c, c) for c in text) + '"'


def value_text(value: Any) -> str:
    """A gram value as gram text: every plain string double quoted, a tagged string inline, and
    anything else as gram-value writes it."""
    if isinstance(value, gram_value.StringValue):
        return string_literal(value.value)
    if isinstance(value, gram_value.TaggedValue):
        return value.tag + _backticked(value.content, escape_slashes=False)
    if isinstance(value, gram_value.ArrayValue):
        if any(isinstance(i, (gram_value.ArrayValue, gram_value.MapValue)) for i in value.items):
            raise _NoForm("an array holds only scalars")
        return "[" + ", ".join(value_text(i) for i in value.items) + "]"
    return _unwrap(gram_value.to_text(value))


def without_text_tag(value: Any) -> Any:
    """`value` with its text tags left off, in an array too: what it means (ADR-025 section 2.3)."""
    if isinstance(value, gram_value.TaggedValue) and value.tag in TEXT_TAGS:
        return _unwrap(gram_value.string(value.content))
    if isinstance(value, gram_value.ArrayValue):
        return gram_value.array([without_text_tag(i) for i in value.items])
    return value


def same_value(earlier: str, later: str) -> "str | None":
    """The text of the one value that the texts `earlier` and `later` stand for, or None when they
    differ in more than text tags. A tag is kept, and of two the later one."""
    if earlier == later:
        return later
    # Only a tag can make two texts of one value differ, and a tag is written with a backtick.
    if "`" not in earlier and "`" not in later:
        return None
    a, b = _read_value(earlier), _read_value(later)
    if a is None or b is None or without_text_tag(a) != without_text_tag(b):
        return None

    def pick(x: Any, y: Any) -> Any:
        if isinstance(x, gram_value.TaggedValue) and isinstance(y, gram_value.StringValue):
            return x
        return y

    if isinstance(a, gram_value.ArrayValue) and isinstance(b, gram_value.ArrayValue):
        united = gram_value.array([pick(x, y) for x, y in zip(a.items, b.items)])
    else:
        united = pick(a, b)
    return value_text(united)


def _read_value(text: str) -> Any:
    """The value a text written by `value_text` stands for."""
    rows, _ = gram_frame.lower(f"(x {{v: {text}}})")
    for row in rows:
        found = dict(row[2].entries).get("v")
        if found is not None:
            return found
    return None


# --- the failure ----------------------------------------------------------------------------------


class ExportFailure(Exception):
    """A failed export. No text was produced."""

    def __init__(self, diagnostics: list[Diagnostic]) -> None:
        self.diagnostics = list(diagnostics)
        self.total = len(self.diagnostics)
        super().__init__(f"the export failed with {self.total} error(s)")


def _error(code: str, message: str) -> Diagnostic:
    return Diagnostic.error(code, None, message)


def _db_error(e: object) -> Diagnostic:
    return _error(codes.LOAD_DATABASE_ERROR, str(e))


class _NoForm(Exception):
    """A value with no gram form; the text is the reason."""


# --- the read -------------------------------------------------------------------------------------

#: (valueType name, gram tag) of the typed kinds read through Cypher's ``toString`` (the Python
#: objects either lose the kind, a UUID arrives as a ``str``, or drop zero seconds, a ``Temporal``).
_TYPED = (
    ("DATE", "date"),
    ("ZONED TIME", "time"),
    ("LOCAL TIME", "localtime"),
    ("ZONED DATETIME", "datetime"),
    ("LOCAL DATETIME", "localdatetime"),
    ("DURATION", "duration"),
    ("UUID", "uuid"),
)
_TYPED_BY_TYPE: dict[str, tuple[str, bool]] = {}
for _vt, _tag in _TYPED:
    _TYPED_BY_TYPE[f"{_vt} NOT NULL"] = (_tag, False)
    _TYPED_BY_TYPE[f"LIST<{_vt} NOT NULL> NOT NULL"] = (_tag, True)


def _typed_column(var: str) -> str:
    """The Cypher expression listing an element's typed properties as ``[key, valueType, text]``."""
    names = ", ".join(f"'{t}'" for t in _TYPED_BY_TYPE)
    return (
        f"[k IN keys({var}) WHERE valueType({var}[k]) IN [{names}] | [k, valueType({var}[k]), "
        f"CASE WHEN valueType({var}[k]) STARTS WITH 'LIST<' "
        f"THEN [x IN {var}[k] | toString(x)] ELSE toString({var}[k]) END]]"
    )


#: key -> (tag, text or list of texts)
_Typed = dict[str, tuple[str, "str | list[str]"]]


@dataclass
class _Elem:
    id: int
    props: dict[str, Any]
    typed: _Typed


@dataclass
class _Node(_Elem):
    labels: list[str] = field(default_factory=list)


@dataclass
class _Rel(_Elem):
    type: str = ""
    start: int = 0
    end: int = 0


def _parse_typed(column: Any) -> _Typed:
    def bad() -> Diagnostic:
        return _db_error("unexpected typed column")

    if not isinstance(column, list):
        raise _ReadError(bad())
    out: _Typed = {}
    for entry in column:
        if not (isinstance(entry, list) and len(entry) == 3 and isinstance(entry[0], str) and isinstance(entry[1], str)):
            raise _ReadError(bad())
        key, vt, text = entry
        if vt not in _TYPED_BY_TYPE:
            raise _ReadError(bad())
        tag, is_list = _TYPED_BY_TYPE[vt]
        if is_list:
            if not (isinstance(text, list) and all(isinstance(s, str) for s in text)):
                raise _ReadError(bad())
        elif not isinstance(text, str):
            raise _ReadError(bad())
        out[key] = (tag, text)
    return out


class _ReadError(Exception):
    def __init__(self, diagnostic: Diagnostic) -> None:
        self.diagnostic = diagnostic


def _in_transaction(conn: Any) -> bool:
    probe = getattr(conn, "_transaction_open", None)
    if probe is not None:
        return bool(probe())
    return not conn.autocommit


def _read_graph(conn: Any) -> tuple[list[_Node], list[_Rel]]:
    """Reads nodes and relationships in one read transaction, then rolls it back."""
    was_autocommit = conn.autocommit
    conn.autocommit = False
    try:
        try:
            cur = conn.cursor()
            cur.execute(
                f"MATCH (n) RETURN id(n) AS id, labels(n) AS labels, properties(n) AS props, "
                f"{_typed_column('n')} AS typed ORDER BY id(n)"
            )
            node_rows = cur.fetchall()
            cur.execute(
                f"MATCH (a)-[r]->(b) RETURN id(r) AS id, type(r) AS type, properties(r) AS props, "
                f"id(a) AS a, id(b) AS b, {_typed_column('r')} AS typed ORDER BY id(r)"
            )
            rel_rows = cur.fetchall()
        finally:
            try:
                conn.rollback()
            finally:
                conn.autocommit = was_autocommit
    except _ReadError:
        raise
    except Exception as e:  # a database error of any kind
        raise _ReadError(_db_error(e)) from None

    nodes: list[_Node] = []
    for row in node_rows:
        if not (isinstance(row["id"], int) and isinstance(row["labels"], list) and isinstance(row["props"], dict)):
            raise _ReadError(_db_error("unexpected node row"))
        nodes.append(
            _Node(
                id=row["id"],
                props=row["props"],
                typed=_parse_typed(row["typed"]),
                labels=sorted(label for label in row["labels"] if isinstance(label, str)),
            )
        )
    rels: list[_Rel] = []
    for row in rel_rows:
        if not (
            isinstance(row["id"], int)
            and isinstance(row["type"], str)
            and isinstance(row["props"], dict)
            and isinstance(row["a"], int)
            and isinstance(row["b"], int)
        ):
            raise _ReadError(_db_error("unexpected relationship row"))
        rels.append(
            _Rel(id=row["id"], props=row["props"], typed=_parse_typed(row["typed"]), type=row["type"], start=row["a"], end=row["b"])
        )
    return nodes, rels


# --- values ---------------------------------------------------------------------------------------


def _kind_name(v: Any) -> str:
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "boolean"
    if isinstance(v, int):
        return "integer"
    if isinstance(v, float):
        return "float"
    if isinstance(v, str):
        return "string"
    if isinstance(v, list):
        return "list"
    if isinstance(v, dict):
        return "map"
    if isinstance(v, (bytes, bytearray)):
        return "byte array"
    cls = type(v).__name__
    if cls == "Node":
        return "node"
    if cls == "Relationship":
        return "relationship"
    if cls == "Path":
        return "path"
    if cls == "Point":
        return "point"
    if cls == "Vector":
        return "vector"
    if _is_temporal(v):
        return "temporal value"
    return cls


def _is_temporal(v: Any) -> bool:
    return isinstance(v, (datetime.date, datetime.time, datetime.timedelta)) or type(v).__name__ in ("Temporal", "Duration")


def _unwrap(result: Any) -> Any:
    """The value of a gram_value ``Result``, or the reason it has none."""
    if result.ok:
        return result.unwrap()
    raise _NoForm("; ".join(d.message for d in result.diagnostics))


def _tagged(tag: str, content: str) -> Any:
    return _unwrap(gram_value.tagged(tag, content))


def _coordinate_text(v: float) -> str:
    """The shortest decimal that reads back as the same number, no exponent and no ``.0``; ``-0`` is ``0``."""
    if v == 0.0:
        return "0"
    return format(Decimal(repr(v)).normalize(), "f")


def _point_text(p: Any) -> str:
    srid, x, y, z = p.srid, float(p.x), float(p.y), (None if p.z is None else float(p.z))
    if not all(math.isfinite(c) for c in (x, y) + (() if z is None else (z,))):
        raise _NoForm("a point with a coordinate that is not finite has no gram form")
    if srid in (4326, 7203) and z is None:
        return f"SRID={srid};{_coordinate_text(x)} {_coordinate_text(y)}"
    if srid in (4979, 9157) and z is not None:
        return f"SRID={srid};{_coordinate_text(x)} {_coordinate_text(y)} {_coordinate_text(z)}"
    raise _NoForm(f"a point with SRID {srid} has no gram form")


def _scalar_value(v: Any) -> Any:
    if isinstance(v, bool):
        return gram_value.boolean(v)
    if isinstance(v, int):
        return gram_value.integer(v)
    if isinstance(v, float):
        if math.isfinite(v):
            return _unwrap(gram_value.decimal(v))
        text = "NaN" if math.isnan(v) else ("inf" if v > 0 else "-inf")
        raise _NoForm(f"the float {text} has no gram spelling")
    if isinstance(v, str):
        if "\0" in v:
            raise _NoForm("a string containing a NUL character cannot be written")
        return _unwrap(gram_value.string(v))
    if type(v).__name__ == "Point":
        return _tagged("point", _point_text(v))
    if _is_temporal(v):
        raise _NoForm("a temporal value in a list that mixes kinds has no gram form")
    raise _NoForm(f"a {_kind_name(v)} has no gram form")


# Vector coordinate types that are floats, by the name relate-db reports (FLOAT is 64-bit).
_FLOAT_DTYPES = {
    "FLOAT16": gram_value.EmbeddingDtype.F16,
    "BFLOAT16": gram_value.EmbeddingDtype.BF16,
    "FLOAT32": gram_value.EmbeddingDtype.F32,
    "FLOAT": gram_value.EmbeddingDtype.F64,
    "FLOAT64": gram_value.EmbeddingDtype.F64,
}


def _bf16_bits(v: float) -> int:
    try:
        bits = struct.unpack("<I", struct.pack("<f", v))[0]
    except OverflowError:
        bits = 0x7F800000 if v > 0 else 0xFF800000
    if (bits & 0x7FFFFFFF) > 0x7F800000:
        return ((bits >> 16) | 0x0040) & 0xFFFF
    rounded = (bits + 0x7FFF + ((bits >> 16) & 1)) & 0xFFFFFFFF
    return rounded >> 16


def _narrow(dtype: Any, values: list[float]) -> bytes:
    """The little-endian payload of ``values`` in ``dtype``, each rounded to nearest, ties to even."""
    E = gram_value.EmbeddingDtype
    out = bytearray()
    for v in values:
        if dtype == E.F64:
            out += struct.pack("<d", v)
        elif dtype == E.F32:
            try:
                out += struct.pack("<f", v)
            except OverflowError:
                out += struct.pack("<f", math.copysign(math.inf, v))
        elif dtype == E.F16:
            try:
                out += struct.pack("<e", v)
            except OverflowError:
                out += struct.pack("<e", math.copysign(math.inf, v))
        else:
            out += struct.pack("<H", _bf16_bits(v))
    return bytes(out)


def _vector_value(v: Any) -> Any:
    kind = v.coordinate_type
    dtype = _FLOAT_DTYPES.get(kind)
    if dtype is None:
        raise _NoForm(f"a vector of kind {kind} has no gram form; the embedding tag carries float vectors only")
    values = list(v.values)
    for x in values:
        if not isinstance(x, float):
            raise _NoForm(f"a {kind} vector holds a {_kind_name(x)} element")
    emb = _unwrap(gram_value.Embedding.create(dtype, len(values), _narrow(dtype, values)))
    return emb.to_value()


def _value_text(v: Any) -> str:
    """A property value as gram text, or the reason it has none."""
    if isinstance(v, list):
        parts = []
        for item in v:
            if isinstance(item, list):
                raise _NoForm("a nested list has no gram form")
            parts.append(_scalar_value(item))
        if len({_kind_name(i) for i in v}) > 1:
            raise _NoForm("a list of mixed kinds has no gram form")
        return value_text(gram_value.array(parts))
    if type(v).__name__ == "Vector":
        return value_text(_vector_value(v))
    return value_text(_scalar_value(v))


def _typed_text(tag: str, text: "str | list[str]") -> str:
    if isinstance(text, str):
        return value_text(_tagged(tag, text))
    return value_text(gram_value.array([_tagged(tag, s) for s in text]))


# --- records and identifiers ----------------------------------------------------------------------


def _label(kind: str, id: int) -> str:
    return f"{kind} {id}"


def _record_text(kind: str, e: _Elem, errors: list[Diagnostic]) -> str:
    parts = []
    for key in sorted(e.props):
        value = e.props[key]
        if key == "@id":
            continue  # written as the identifier, never as a key
        if key == "":
            errors.append(_error(codes.EXPORT_VALUE, f"{_label(kind, e.id)} has a property with an empty key"))
            continue
        if key.startswith("@"):
            errors.append(
                _error(
                    codes.EXPORT_KEY_RESERVED,
                    f"{_label(kind, e.id)} has the property `{key}`: keys that start with `@` cannot be written",
                )
            )
            continue
        try:
            if key in e.typed:
                tag, text = e.typed[key]
                parts.append(f"{name(key)}: {_typed_text(tag, text)}")
            else:
                parts.append(f"{name(key)}: {_value_text(value)}")
        except _NoForm as why:
            errors.append(_error(codes.EXPORT_VALUE, f"{_label(kind, e.id)}, property `{key}`: {why}"))
    return "{" + ", ".join(parts) + "}" if parts else ""


def _identity_text(e: _Elem, key: str) -> str:
    """The text of an identity value (a string, or an integer in decimal); raises ``_NoForm`` with why not."""
    v = e.props[key]
    if key not in e.typed:
        if isinstance(v, str):
            if v == "":
                raise _NoForm("the value is an empty string")
            return v
        if isinstance(v, int) and not isinstance(v, bool):
            return str(v)
    raise _NoForm("the value is not a string or an integer")


def _derive_identity(
    kind: str, e: _Elem, mode: IdentityMode, prop: str | None, errors: list[Diagnostic]
) -> str | None:
    """The identifier an element takes from its stored ``@id`` or a configured property, or None if generated."""
    if mode == IdentityMode.GENERATE:
        return None
    if mode == IdentityMode.AUTO and "@id" in e.props:
        v = e.props["@id"]
        if isinstance(v, str) and v and "@id" not in e.typed:
            return v
        errors.append(
            _error(codes.EXPORT_ID_UNUSABLE, f"{_label(kind, e.id)} has an `@id` that is not a non-empty string")
        )
        return None
    if prop is None:
        return None
    if prop not in e.props:
        errors.append(
            _error(
                codes.EXPORT_ID_MISSING,
                f"{_label(kind, e.id)} has no `{prop}` property to use as its identifier",
            )
        )
        return None
    try:
        return _identity_text(e, prop)
    except _NoForm as why:
        errors.append(
            _error(codes.EXPORT_ID_UNUSABLE, f"{_label(kind, e.id)}: `{prop}` cannot be an identifier: {why}")
        )
        return None


# --- export ---------------------------------------------------------------------------------------


def export(conn: Any, settings: ExportSettings | None = None) -> str:
    """Export the database behind ``conn`` as gram text; raises ``ExportFailure`` listing every problem."""
    settings = settings or ExportSettings()
    if _in_transaction(conn):
        raise ExportFailure(
            [_error(codes.EXPORT_IN_TRANSACTION, "the connection is already in a transaction; commit or roll it back first")]
        )
    node_prop, rel_prop = settings.node_id_property, settings.relationship_id_property
    if settings.identity == IdentityMode.PROPERTY and node_prop is None and rel_prop is None:
        raise ExportFailure(
            [_error(codes.EXPORT_CONFIG, "the `property` identity mode needs `node_id_property` or `relationship_id_property`")]
        )
    if settings.identity == IdentityMode.GENERATE and (node_prop is not None or rel_prop is not None):
        raise ExportFailure(
            [_error(codes.EXPORT_CONFIG, "an identity property is set, but the `generate` mode ignores it")]
        )

    try:
        nodes, rels = _read_graph(conn)
    except _ReadError as e:
        raise ExportFailure([e.diagnostic]) from None

    errors: list[Diagnostic] = []
    # Records first (they find every value problem), then identifiers.
    node_records = [_record_text("node", n, errors) for n in nodes]
    rel_records = [_record_text("relationship", r, errors) for r in rels]
    node_ident = [_derive_identity("node", n, settings.identity, node_prop, errors) for n in nodes]
    rel_ident = [_derive_identity("relationship", r, settings.identity, rel_prop, errors) for r in rels]

    # Uniqueness across nodes and relationships together (ADR-002 section 2.2).
    owners: dict[str, list[str]] = {}
    for n, t in zip(nodes, node_ident):
        if t is not None:
            owners.setdefault(t, []).append(_label("node", n.id))
    for r, t in zip(rels, rel_ident):
        if t is not None:
            owners.setdefault(t, []).append(_label("relationship", r.id))
    for key in sorted(k for k, v in owners.items() if len(v) > 1):
        everyone = owners[key]
        for who in everyone:
            others = ", ".join(w for w in everyone if w != who)
            errors.append(
                _error(codes.EXPORT_ID_DUPLICATE, f"{who} has the identifier `{key}`, which is also used by {others}")
            )
    if errors:
        raise ExportFailure(errors)

    # Generated identifiers: n0, n1, ... and r0, r1, ..., skipping any in use.
    used = {t for t in node_ident + rel_ident if t is not None}

    def generated(prefix: str, counter: list[int]) -> str:
        while True:
            candidate = f"{prefix}{counter[0]}"
            counter[0] += 1
            if candidate not in used:
                used.add(candidate)
                return candidate

    nc, rc = [0], [0]
    node_names = [t if t is not None else generated("n", nc) for t in node_ident]
    rel_names = [t if t is not None else generated("r", rc) for t in rel_ident]
    by_id = {n.id: nm for n, nm in zip(nodes, node_names)}

    out: list[str] = []
    for n, ident, record in zip(nodes, node_names, node_records):
        text = "(" + identifier(ident) + "".join(":" + name(label) for label in n.labels)
        if record:
            text += " " + record
        out.append(text + ")\n")
    if nodes and rels:
        out.append("\n")
    for r, ident, record in zip(rels, rel_names, rel_records):
        text = f"({identifier(by_id.get(r.start, ''))})-[{identifier(ident)}:{name(r.type)}"
        if record:
            text += " " + record
        out.append(text + f"]->({identifier(by_id.get(r.end, ''))})\n")
    return "".join(out)
