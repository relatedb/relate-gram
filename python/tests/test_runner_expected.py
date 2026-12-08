"""Unit tests for expected.gram (ADR-015 section 2.3): the accepted form and each breach."""

from __future__ import annotations

import pytest

from conformance.expected import Identity, read_expected
from conformance.gramread import CaseFileError


def test_nodes_and_a_relationship():
    g = read_expected('(a:X {k: 1})\n(b:Y)\n(a)-[:T {w: 2.5}]->(b)\n')
    assert g.nodes == [":X {@id: a, k: 1}", ":Y {@id: b}"]
    assert g.relationships == ["(:X {@id: a, k: 1}) -[T {w: 2.5}]-> (:Y {@id: b})"]


def test_relationship_identifier_is_its_id():
    g = read_expected("(a)\n(b)\n(a)-[r:T]->(b)\n")
    assert g.relationships == ["({@id: a}) -[T {@id: r}]-> ({@id: b})"]


def test_identity_property_makes_the_identifier_a_handle():
    g = read_expected('(a:X {key: "a"})\n', Identity(node_property="key"))
    assert g.nodes == [':X {key: a}']


def test_anonymous_nodes_and_lists_and_tags():
    g = read_expected('(:X {l: [1, 2], d: date`2024-01-15`, t: time`10:30Z`})\n')
    assert g.nodes == [":X {d: date`2024-01-15`, l: [1, 2], t: time`10:30:00Z`}"]


def test_tags_meet_their_normal_content():
    a = read_expected("(:X {t: time`10:30Z`})\n")
    b = read_expected("(:X {t: time`10:30:00Z`})\n")
    assert a == b


@pytest.mark.parametrize(
    "text, message",
    [
        ("(a", "does not parse"),
        ("{k: 1}\n(a)\n", "header record"),
        ("(a:X)\n(a:Y)\n", "does not parse"),  # gram-frame's duplicate-definition error
        ("(a)\n[x | (a)]\n", "annotation"),
        ("(a)\n(b)\n(c)\n(a)-[:T]->(b)-[:U]->(c)\n", "path"),
        ("(a)\n(b)\n(c)\n[:T | (a), (b), (c)]\n", "at most two elements"),
        ("(a)-[:T]->(b)\n(a:X)\n(b:Y)\n", "defined|identifier alone"),  # forward reference
        ("(a:X)-[:T]->(b:Y)\n", "identifier alone"),
        ("(a)\n(a)-[:T]->(b)\n", "not defined before the relationship"),
        ("(a)\n(b)\n(a)-->(b)\n", "exactly one type"),
        ("(a)\n(b)\n(a)-[:T:U]->(b)\n", "exactly one type"),
        ('(:X {m: {k: 1}})\n', "map value|does not parse"),
    ],
)
def test_breaches(text, message):
    with pytest.raises(CaseFileError, match=message):
        read_expected(text)
