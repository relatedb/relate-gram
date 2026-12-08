"""The nine tags (ports the unit tests of src/typed/)."""

from __future__ import annotations

from scan_modes import scan_mode  # noqa: F401
import math

import pytest
from gram_value import tags as gv

from relate_gram.typed import MAX_VECTOR_DIMENSION, Tag, TagFault, narrow, widen


def ok(tag, text):
    return Tag.from_name(tag).validate(text)


def bad(tag, text):
    with pytest.raises(TagFault) as e:
        Tag.from_name(tag).validate(text)
    return str(e.value)


def test_nine_tags():
    assert len(list(Tag)) == 9 and Tag.from_name("embedding") is Tag.EMBEDDING
    assert Tag.from_name("Date") is None and Tag.from_name("week") is None


def test_normal_content():
    assert ok("time", "17:35Z") == "17:35:00Z"
    assert ok("time", "10:30:00+00:00") == "10:30:00Z"
    assert ok("localtime", "10:30:00.50") == "10:30:00.5"
    assert ok("uuid", "123E4567-E89B-12D3-A456-426614174000") == "123e4567-e89b-12d3-a456-426614174000"
    assert "[Europe/Paris]" in ok("datetime", "2024-01-15T10:30+01:00[Europe/Paris]")
    assert ok("point", "SRID=4326;30.0 10") == "SRID=4326;30 10"


def test_profile():
    assert "an offset" in bad("time", "17:35")
    assert "an offset" in bad("datetime", "2024-01-15T10:30")
    assert "an SRID" in bad("point", "30 10")
    assert "not supported" in bad("point", "SRID=3857;1 2")
    assert "two coordinates" in bad("point", "SRID=4326;1 2 3")
    assert "three coordinates" in bad("point", "SRID=4979;1 2")
    assert "latitude" in bad("point", "SRID=4326;1 91")
    assert ok("point", "SRID=7203;1 500")


def test_faults_do_not_repeat_the_tag():
    for tag, text in [("date", "2024-13-45"), ("duration", "P1W"), ("uuid", "xyz")]:
        assert not bad(tag, text).startswith(tag + ": ")


def embedding(dtype, values):
    return gv.Embedding.create(dtype, len(values), narrow(dtype, values)).value.to_normal_content()


def test_embedding_limits():
    F32 = gv.EmbeddingDtype.F32
    n = embedding(F32, [1.0, -2.0])
    assert ok("embedding", n) == n
    assert ok("embedding", embedding(F32, [0.5] * MAX_VECTOR_DIMENSION))
    assert "4096" in bad("embedding", embedding(F32, [0.5] * (MAX_VECTOR_DIMENSION + 1)))
    e = bad("embedding", embedding(F32, [1.0, 2.0, math.nan, math.inf]))
    assert "index 2" in e and "finite" in e
    assert bad("embedding", "QQ==") and bad("embedding", "")


def test_widen_narrow_round_trip():
    v = [1.0, -2.0, 0.5, -0.0]
    for d in gv.EmbeddingDtype:
        w = widen(d, narrow(d, v))
        assert [math.copysign(1, x) for x in w] == [math.copysign(1, x) for x in v]
        assert w == v
    assert narrow(gv.EmbeddingDtype.F16, [1e6]) == narrow(gv.EmbeddingDtype.F16, [math.inf])
    assert math.isnan(widen(gv.EmbeddingDtype.BF16, narrow(gv.EmbeddingDtype.BF16, [math.nan]))[0])
