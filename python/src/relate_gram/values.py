"""Binding gram values as Cypher parameters (ports the value half of src/load.rs; ADR-006, ADR-011, ADR-013, ADR-014).

What probing relate-db 1.5.0 showed, each kind sent as a parameter of ``cursor.execute(cypher, params)``
(including inside a map, a list of maps and a list, which is how the batches carry them):

* ``int`` binds as a 64-bit integer. A value outside the 64-bit range raises ``DataError`` at the call
  (the lowering already rejects it with ``value.integer-range``). A ``bool`` is an ``int`` subclass in
  Python but binds as a Cypher boolean; it is never mistaken for an integer here, and the identity scan
  treats it as no identity.
* ``float`` binds as a Cypher float (``nan`` and infinities survive; the lowering keeps them out of
  properties). ``str`` binds as a string, ``None`` as null.
* ``list`` binds as a Cypher list, ``[]`` as ``LIST<NOTHING>``, a homogeneous list as ``LIST<T NOT NULL>``.
  A ``dict`` binds as a map, nested to any depth, so a batch ``{"rows": [{"i": 0, "props": {...}}]}`` works
  and ``SET n = r.props`` / ``SET n += r.props`` accept the map. Keys are any string, including ``@id``.
* Temporal kinds, ``uuid``: the parameter is the normal content as a string and the statement builds the
  value, ``date($x)``, ``time($x)``, ``localtime($x)``, ``datetime($x)``, ``localdatetime($x)``,
  ``duration($x)``, ``uuid($x)`` (a Python ``datetime`` parameter would lose the kind or the zone, and a
  UUID parameter would arrive as a plain string).
* ``point``: a map ``{x, y, z, srid}`` with ``z`` null for two coordinates, built with
  ``point({x: .., y: .., srid: ..})`` (``z`` in the map only when present).
* ``embedding``: the floats as a list of Python floats, built with ``vector(list, size(list), KIND)`` where
  ``KIND`` is a literal in the statement: ``FLOAT32``, ``FLOAT64``. ``FLOAT16`` and ``BFLOAT16`` raise an
  ``OperationalError`` (a semantic error naming the preview flag) unless ``RELATE_PREVIEW=
  float16-coordinate-types`` is set in the process before the first connection. Relate reads the flag from
  the statement text, so a failing batch quotes no content; the loader probes once with
  ``RETURN vector([0.0], 1, FLOAT16)`` first (ADR-014 section 2.2). The loader never sets the flag.
* A failed statement leaves the transaction unusable (``transaction failed; rollback required``), so the
  loader rolls back at the first failure and never retries a row.
"""

from __future__ import annotations

from dataclasses import dataclass

import gram_value
from gram_value import (
    ArrayValue,
    BooleanValue,
    DecimalValue,
    IntegerValue,
    StringValue,
    TaggedValue,
    Value,
)
from gram_value import tags as gv_tags

from .profile import Lowered
from .typed import Tag, widen


class NulInName(Exception):
    """A label, type or key contains a NUL, which Cypher text cannot carry."""


def cypher_name(text: str) -> str:
    """A label, relationship type or property key as a backtick-quoted Cypher name (ports names::cypher_name)."""
    if "\0" in text:
        raise NulInName(text)
    return "`" + text.replace("`", "``") + "`"


class NotStorable(Exception):
    """A value kind the lowering should have excluded."""


def to_value(v: Value) -> object:
    """The Python value for a lowered value that is not typed (ADR-013 section 2.4)."""
    if isinstance(v, IntegerValue):
        return int(v.value)
    if isinstance(v, DecimalValue):
        return float(v.value)
    if isinstance(v, BooleanValue):
        return bool(v.value)
    if isinstance(v, StringValue):
        return v.value
    if isinstance(v, ArrayValue):
        return [to_value(i) for i in v.items]
    raise NotStorable(f"a {getattr(v, 'kind', type(v).__name__)} value cannot be stored as a property")


def typed_tag(v: Lowered) -> Tag | None:
    """The tag of a typed value, or of the first element of an array of them."""
    value = v.value
    if isinstance(value, TaggedValue):
        return Tag.from_name(value.tag)
    if isinstance(value, ArrayValue) and value.items and isinstance(value.items[0], TaggedValue):
        return Tag.from_name(value.items[0].tag)
    return None


def _interpret(tag: str, content: str):
    result = gram_value.interpret_tag(tag, content)
    return result.value if result.ok else None


def typed_param(v: Value) -> object:
    """The parameter for one typed value: its normal content; for a point its numbers; for an embedding
    its elements as floats."""
    if not isinstance(v, TaggedValue):
        return None
    if v.tag == "point":
        i = _interpret("point", v.content)
        if i is not None and isinstance(i.typed, gv_tags.Point):
            p = i.typed
            return {
                "x": float(p.x),
                "y": float(p.y),
                "z": None if p.z is None else float(p.z),
                "srid": int(p.srid or 0),
            }
    if v.tag == "embedding":
        i = _interpret("embedding", v.content)
        if i is not None and isinstance(i.typed, gv_tags.Embedding):
            return [float(x) for x in widen(i.typed.dtype, i.typed.bytes)]
    return v.content


_KINDS = {
    gv_tags.EmbeddingDtype.F16: "FLOAT16",
    gv_tags.EmbeddingDtype.BF16: "BFLOAT16",
    gv_tags.EmbeddingDtype.F32: "FLOAT32",
    gv_tags.EmbeddingDtype.F64: "FLOAT64",
}


def embedding_kind(v: Lowered) -> str:
    """The Cypher vector kind an embedding's dtype is stored as; empty if `v` is not a (scalar) embedding."""
    value = v.value
    if not isinstance(value, TaggedValue) or value.tag != "embedding":
        return ""
    i = _interpret("embedding", value.content)
    if i is not None and isinstance(i.typed, gv_tags.Embedding):
        return _KINDS[i.typed.dtype]
    return ""


def typed_expr(tag: Tag, kind: str, var: str) -> str:
    """The Cypher expression that builds a typed value from `var` (a row's `v`, or a list element)."""
    if tag is Tag.EMBEDDING:
        return f"vector({var}, size({var}), {kind})"
    if tag is Tag.POINT:
        return (
            f"CASE WHEN {var}.z IS NULL THEN point({{x: {var}.x, y: {var}.y, srid: {var}.srid}}) "
            f"ELSE point({{x: {var}.x, y: {var}.y, z: {var}.z, srid: {var}.srid}}) END"
        )
    return f"{tag.tag_name}({var})"


@dataclass(frozen=True)
class TypedItem:
    """One typed value: the tag, where it was written, and the content it was written as."""

    tag: Tag
    span: object
    content: str


def group_items(values: list[Lowered]) -> list[TypedItem]:
    """Every typed value in a group, for reporting."""
    out: list[TypedItem] = []
    for v in values:
        if isinstance(v.value, TaggedValue):
            tag = Tag.from_name(v.value.tag)
            if tag is not None:
                out.append(TypedItem(tag, v.span, v.value.content))
        elif isinstance(v.value, ArrayValue):
            for n, item in enumerate(v.value.items):
                if isinstance(item, TaggedValue):
                    tag = Tag.from_name(item.tag)
                    if tag is not None:
                        span = v.items[n] if n < len(v.items) else v.span
                        out.append(TypedItem(tag, span, item.content))
    return out


def zone_of(text: str) -> str | None:
    """The zone name inside the brackets of a datetime text, if any."""
    open_ = text.find("[")
    if open_ < 0 or not text.endswith("]"):
        return None
    return text[open_ + 1 : -1]
