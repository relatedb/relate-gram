"""Typed values: the nine tags of ADR-011 section 2.2 and ADR-014 (ports src/typed/).

Everything here works on text with no database, so `check` can find a bad value without one.
`Tag.validate` checks content against gram-value's interpretation of the tag, then against the
Relate profile (a time or datetime needs an offset, a point needs a supported SRID with the matching
number of coordinates and a latitude in range, an embedding has at most 4096 finite elements).
The result is the normal content of the tagged string.
"""

from __future__ import annotations

import math
import struct
from enum import Enum

import gram_value
from gram_value import tags as gv_tags

#: The largest vector dimension Relate stores (ADR-014 section 1).
MAX_VECTOR_DIMENSION = 4096


#: The tags that name the language of a string (ADR-025 section 2.3). The value is a string and
#: its content is not validated.
TEXT_TAGS = ("md", "html", "css", "svg", "json", "yaml", "sql", "cypher", "gram")


def known_tags() -> str:
    """Every tag a data value may carry, for a message."""
    return ", ".join([t.value for t in Tag] + list(TEXT_TAGS))


class TagFault(Exception):
    """The content of a recognized tag is not valid; the message says what is wrong."""


class Tag(Enum):
    DATE = "date"
    TIME = "time"
    LOCALTIME = "localtime"
    DATETIME = "datetime"
    LOCALDATETIME = "localdatetime"
    DURATION = "duration"
    POINT = "point"
    UUID = "uuid"
    EMBEDDING = "embedding"

    @staticmethod
    def from_name(name: str) -> "Tag | None":
        """The tag a name spells (lower case, matched exactly), or None."""
        for t in Tag:
            if t.value == name:
                return t
        return None

    @property
    def tag_name(self) -> str:
        return self.value

    def validate(self, text: str) -> str:
        """Check `text` against this tag's form; return the normal content or raise TagFault."""
        name = self.value
        result = gram_value.interpret_tag(name, text)
        if not result.ok:
            message = result.diagnostics[0].message if result.diagnostics else "invalid content"
            prefix = f"{name}: "
            raise TagFault(message[len(prefix):] if message.startswith(prefix) else message)
        interpretation = result.value
        if interpretation is None:
            raise TagFault(f"`{name}` is not a known tag")
        _check_profile(interpretation)
        return interpretation.normal_content


ALL_TAGS = tuple(Tag)


def _needs(tag: str, what: str) -> TagFault:
    return TagFault(f"a `{tag}` needs {what}; the general tag accepts this text, Relate does not")


def _check_profile(i: "gv_tags.Interpretation") -> None:
    """The Relate profile of gram-value's known tags (ADR-012 section 2.3)."""
    typed = i.typed
    if isinstance(typed, gv_tags.Time) and i.tag == "time" and typed.offset_minutes is None:
        raise _needs("time", "an offset")
    if isinstance(typed, gv_tags.DateTime) and i.tag == "datetime" and typed.time.offset_minutes is None:
        raise _needs("datetime", "an offset")
    if isinstance(typed, gv_tags.Point):
        srid = typed.srid
        if srid is None:
            raise _needs("point", "an SRID, written `SRID=4326;x y`")
        three = typed.z is not None
        if srid in (4326, 7203) and not three or srid in (4979, 9157) and three:
            pass
        elif srid in (4326, 7203, 4979, 9157):
            want = "two" if srid in (4326, 7203) else "three"
            have = "three" if three else "two"
            raise TagFault(f"SRID {srid} needs {want} coordinates, not {have}")
        else:
            raise TagFault(f"SRID {srid} is not supported; use 4326, 7203, 4979 or 9157")
        if srid in (4326, 4979) and not (-90.0 <= typed.y <= 90.0):
            raise TagFault(f"latitude {typed.y:g} is outside -90 to 90")
    if isinstance(typed, gv_tags.Embedding):
        if typed.dimension > MAX_VECTOR_DIMENSION:
            raise TagFault(
                f"the dimension {typed.dimension} is above Relate's limit of {MAX_VECTOR_DIMENSION}; "
                "the general tag allows more, Relate does not"
            )
        for index, v in enumerate(widen(typed.dtype, typed.bytes)):
            if not math.isfinite(v):
                raise TagFault(
                    f"the element at index {index} is not finite; Relate cannot store a vector "
                    "with a NaN or an infinity, though the general tag carries one"
                )


# --- the elements of an embedding payload (ports src/typed/elements.rs) -------------------------

_DT = gv_tags.EmbeddingDtype


def widen(dtype: "gv_tags.EmbeddingDtype", data: bytes) -> list[float]:
    """The elements of a little-endian payload as floats (exact for every dtype)."""
    if dtype == _DT.F64:
        return [v for (v,) in struct.iter_unpack("<d", data)]
    if dtype == _DT.F32:
        return [v for (v,) in struct.iter_unpack("<f", data)]
    if dtype == _DT.F16:
        return [v for (v,) in struct.iter_unpack("<e", data)]
    if dtype == _DT.BF16:
        return [
            struct.unpack("<f", struct.pack("<I", bits << 16))[0]
            for (bits,) in struct.iter_unpack("<H", data)
        ]
    raise ValueError(f"unknown dtype {dtype!r}")


def _f32(v: float) -> float:
    try:
        return struct.unpack("<f", struct.pack("<f", v))[0]
    except OverflowError:
        return math.copysign(math.inf, v)


def _bf16_bits(v: float) -> int:
    f = _f32(v)
    bits = struct.unpack("<I", struct.pack("<f", f))[0]
    if (bits & 0x7FFF_FFFF) > 0x7F80_0000:
        return ((bits >> 16) | 0x0040) & 0xFFFF
    rounded = (bits + 0x7FFF + ((bits >> 16) & 1)) & 0xFFFF_FFFF
    return rounded >> 16


def narrow(dtype: "gv_tags.EmbeddingDtype", values: list[float]) -> bytes:
    """The little-endian payload of `values` in `dtype`, each rounded to nearest, ties to even."""
    out = bytearray()
    for v in values:
        if dtype == _DT.F64:
            out += struct.pack("<d", v)
        elif dtype == _DT.F32:
            out += struct.pack("<f", _f32(v))
        elif dtype == _DT.F16:
            try:
                out += struct.pack("<e", v)
            except OverflowError:
                out += struct.pack("<e", math.copysign(math.inf, v))
        elif dtype == _DT.BF16:
            out += struct.pack("<H", _bf16_bits(v))
        else:
            raise ValueError(f"unknown dtype {dtype!r}")
    return bytes(out)
