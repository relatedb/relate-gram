"""Parameter binding of values.py, and the loader's transaction handling."""

from __future__ import annotations

import pytest
import relate

from relate_gram.load import LoadFailure, load
from relate_gram.values import cypher_name, typed_param
from gram_value import TaggedValue


def test_cypher_name_doubles_backticks():
    assert cypher_name("a`b") == "`a``b`"
    with pytest.raises(Exception):
        cypher_name("a\0b")


def test_point_param_has_nulls_for_two_dimensions():
    p = typed_param(TaggedValue("point", "SRID=4326;1 2"))
    assert p == {"x": 1.0, "y": 2.0, "z": None, "srid": 4326}


def test_scalars_and_lists_round_trip():
    conn = relate.connect(":memory:")
    load(conn, b'(a:A {i: 1, f: 1.5, b: true, s: "x", l: [1, 2], e: []})')
    cur = conn.cursor()
    cur.execute("MATCH (n:A) RETURN n.i AS i, n.f AS f, n.b AS b, n.s AS s, n.l AS l, n.e AS e, n.`@id` AS id")
    assert cur.fetchall() == [{"i": 1, "f": 1.5, "b": True, "s": "x", "l": [1, 2], "e": [], "id": "a"}]


def test_failed_load_rolls_back_everything():
    conn = relate.connect(":memory:")
    # the second node's tag content is accepted by the profile but one statement fails late: use a duplicate
    conn.cursor().execute("CREATE (:X {`@id`: 'a'}), (:X {`@id`: 'a'})")
    with pytest.raises(LoadFailure) as info:
        load(conn, b"(a:A) (b:B)")
    assert [d.code for d in info.value.diagnostics] == ["match.db-duplicate"]
    cur = conn.cursor()
    cur.execute("MATCH (n) RETURN count(n) AS c")
    assert cur.fetchall() == [{"c": 2}]
