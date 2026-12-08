"""The value table of ADR-015 section 2.3 (port of value.rs).

Both sides of a graph comparison reduce a property value to a `gram_value` Value and the canonical
text of that value is what is compared. The expected side reads the values gram-frame returns. The
database side maps the pair (`valueType()`, `toString()`) of a stored property, with lists and
points read element by element. Neither side uses the exporter.
"""

from __future__ import annotations

import struct
from decimal import Decimal

import gram_value as gv
from gram_value import EmbeddingDtype


def strip_not_null(t: str) -> str:
    return t[: -len(" NOT NULL")] if t.endswith(" NOT NULL") else t


def _unwrap(result):
    if not result.ok:
        raise ValueError("; ".join(d.message for d in result.diagnostics))
    return result.value


def normal(tag: str, text: str) -> str:
    """The normal content of a tag's text, so `10:30Z` and `10:30:00Z` meet. An unknown tag keeps its text."""
    r = gv.interpret_tag(tag, text)
    if not r.ok:
        raise ValueError(f"{tag}`{text}`: {r.diagnostics[0].message}")
    return text if r.value is None else r.value.normal_content


def tagged(tag: str, text: str) -> gv.Value:
    return _unwrap(gv.tagged(tag, normal(tag, text)))


def expected_value(v: gv.Value) -> gv.Value:
    """The expected side: a value read from `expected.gram`."""
    if isinstance(
        v,
        (
            gv.IntegerValue,
            gv.BigIntegerValue,
            gv.DecimalValue,
            gv.BigDecimalValue,
            gv.BooleanValue,
            gv.StringValue,
        ),
    ):
        return v
    if isinstance(v, gv.TaggedValue):
        return tagged(v.tag, v.content)
    if isinstance(v, gv.ArrayValue):
        return gv.array([expected_value(i) for i in v.items])
    if isinstance(v, gv.MapValue):
        raise ValueError("an expected graph holds no map value")
    if isinstance(v, gv.RangeValue):
        raise ValueError("an expected graph holds no range value")
    if isinstance(v, gv.MeasurementValue):
        raise ValueError("an expected graph holds no measurement value")
    raise ValueError(f"unknown value {v!r}")


_TAGS = {
    "DATE": "date",
    "ZONED TIME": "time",
    "LOCAL TIME": "localtime",
    "ZONED DATETIME": "datetime",
    "LOCAL DATETIME": "localdatetime",
    "DURATION": "duration",
    "UUID": "uuid",
}


def database_scalar(value_type: str, text: str) -> gv.Value:
    """The database side for a scalar, or a vector, from its `valueType()` and `toString()`."""
    t = strip_not_null(value_type)
    if t == "INTEGER":
        return gv.integer(int(text))
    if t == "FLOAT":
        return _unwrap(gv.decimal(float(text)))
    if t == "BOOLEAN":
        return gv.boolean(text == "true")
    if t == "STRING":
        return _unwrap(gv.string(text))
    if t in _TAGS:
        return tagged(_TAGS[t], text)
    if t.startswith("VECTOR<"):
        return database_vector(t[len("VECTOR<") :], text)
    raise ValueError(f"no value table entry for the type `{value_type}`")


_DTYPES = {
    "FLOAT32": EmbeddingDtype.F32,
    "FLOAT": EmbeddingDtype.F64,
    "FLOAT16": EmbeddingDtype.F16,
    "BFLOAT16": EmbeddingDtype.BF16,
}


def narrow(dtype: EmbeddingDtype, floats: list[float]) -> bytes:
    """Little-endian bytes of the floats at the width of `dtype`."""
    if dtype is EmbeddingDtype.F64:
        return b"".join(struct.pack("<d", f) for f in floats)
    if dtype is EmbeddingDtype.F32:
        return b"".join(struct.pack("<f", f) for f in floats)
    if dtype is EmbeddingDtype.F16:
        return b"".join(struct.pack("<e", f) for f in floats)
    out = b""
    for f in floats:  # bfloat16: the top half of a float32, rounded to nearest even
        bits = struct.unpack("<I", struct.pack("<f", f))[0]
        bits = (bits + 0x7FFF + ((bits >> 16) & 1)) >> 16 if (bits & 0x7F800000) != 0x7F800000 else bits >> 16
        out += struct.pack("<H", bits & 0xFFFF)
    return out


def database_vector(kind_and_dim: str, text: str) -> gv.Value:
    kind = kind_and_dim.split(" ")[0]
    if kind not in _DTYPES:
        raise ValueError(f"a vector of kind {kind} has no gram form")
    dtype = _DTYPES[kind]
    if not text.startswith("vector(["):
        raise ValueError(f"cannot read the vector `{text}`")
    inner = text[len("vector([") :].split("], ")[0]
    try:
        floats = [float(e) for e in inner.split(", ")]
    except ValueError as e:
        raise ValueError(f"vector element in `{text}`: {e}") from None
    emb = _unwrap(gv.Embedding.create(dtype, len(floats), narrow(dtype, floats)))
    return emb.to_value()


def _plain(x: float) -> str:
    return format(Decimal(repr(float(x))), "f")


def database_point(srid: int, x: float, y: float, z: float | None) -> gv.Value:
    """A point from its parts, read with `.srid`, `.x`, `.y` and `.z`."""
    text = f"SRID={srid};{_plain(x)} {_plain(y)}"
    if z is not None:
        text += f" {_plain(z)}"
    return tagged("point", text)


def database_list(value_type: str, items: list[str]) -> gv.Value:
    """A list from the element type of its `valueType()` and the `toString()` of each element."""
    t = strip_not_null(value_type)
    if not (t.startswith("LIST<") and t.endswith(">")):
        raise ValueError(f"not a list type: `{value_type}`")
    inner = t[len("LIST<") : -1]
    if inner == "NOTHING":
        return gv.array([])
    element = strip_not_null(inner)
    return gv.array([database_scalar(element, i) for i in items])
