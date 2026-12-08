"""The reader (encoding, byte order mark, syntax errors) and the load plan."""

from __future__ import annotations

import gram_value
import pytest

from relate_gram import profile
from relate_gram.check import check
from relate_gram.read import Malformed, read
from relate_gram.report import LoadCounts, LoadFailure
from relate_gram.settings import LoadSettings
from relate_gram.diagnostics import Diagnostic


def test_bad_utf8_is_an_error_at_its_position():
    f = check(b"(a)\n\xff(b)")
    d = f.diagnostics[0]
    assert (d.code, d.span.line, d.span.column, d.span.start) == ("input.encoding", 2, 1, 4)


def test_syntax_error_reports_only_syntax_diagnostics():
    r = check("(a {k: })\n(b)-->(c)")
    assert [d.code for d in r.diagnostics] == ["parse.missing"]


def test_syntax_errors_are_capped_with_a_total():
    text = "\n".join("(a {k: })" for _ in range(5))
    with pytest.raises(Malformed) as e:
        read(text, LoadSettings(max_diagnostics=2))
    assert len(e.value.diagnostics) == 2 and e.value.total == 5


def test_byte_order_mark_is_counted_in_offsets():
    ds = check("\ufeff(a)-->(b)\n").diagnostics
    d = [d for d in ds if d.is_error()][0]
    assert (d.code, d.span.line, d.span.column, d.span.start) == ("rel.no-type", 1, 4, 6)


def test_crlf_columns_count_bytes():
    ds = [d for d in check("(a)-->(b)\r\n(c)-->(d)\r\n").diagnostics if d.is_error()]
    assert [(d.span.line, d.span.column, d.span.start) for d in ds] == [(1, 4, 3), (2, 4, 14)]


def plan(text, settings=None):
    return read(text, settings or LoadSettings())


def test_plan_nodes_and_rels_in_source_order():
    p = plan('(ada:Person {name: "Ada"})\n(ada)-[k:KNOWS {since: 1840}]->(grace)\n(grace:Person)')
    assert [n.key for n in p.nodes] == ["ada", "grace"]
    assert [n.defined for n in p.nodes] == [True, True]
    (r,) = p.rels
    assert (r.key, r.rel_type, r.start, r.end, r.defined) == ("k", "KNOWS", 0, 1, True)
    assert [(k, v.value.value) for k, v in r.props] == [("since", 1840)]
    assert not p.has_errors()


def test_left_arrow_swaps_source_and_target():
    p = plan("(a:A)<-[:K]-(b:B)")
    (r,) = p.rels
    assert (p.nodes[r.start].key, p.nodes[r.end].key) == ("b", "a")


def test_chain_gives_a_relationship_per_hop():
    p = plan("(a:A)-[:R]->(b:B)-[:S]->(c:C)<-[:T]-(d:D)")
    assert [(p.nodes[r.start].key, r.rel_type, p.nodes[r.end].key) for r in p.rels] == [
        ("a", "R", "b"),
        ("b", "S", "c"),
        ("d", "T", "c"),
    ]


def test_reference_only_node_is_not_defined():
    p = plan("(a)-[:K]->(b)\n(a:A)")
    assert [(n.key, n.defined) for n in p.nodes] == [("a", True), ("b", False)]
    w = p.nodes[1].reference_only_warning()
    assert w is not None and w.code == "id.reference-only"
    assert p.nodes[0].reference_only_warning() is None


def test_empty_record_is_a_definition():
    p = plan("(a {})")
    assert p.nodes[0].defined


def test_anonymous_elements_and_identity():
    s = LoadSettings()
    p = plan("(:A)-[:K]->(:B)")
    assert [profile.node_identity(n, s) for n in p.nodes] == [None, None]
    assert profile.rel_identity(p.rels[0], s) is None
    s2 = LoadSettings(node_id_property="email", relationship_id_property="rid")
    p2 = plan('(a:A {email: "e"})-[:K {rid: 7}]->(b:B {email: 5})', s2)
    assert [profile.node_identity(n, s2) for n in p2.nodes] == ["e", "5"]
    assert profile.rel_identity(p2.rels[0], s2) == "7"


def test_values_are_typed_gram_values():
    p = plan(
        '(a {i: 1, f: 1.5, b: true, s: "x", w: bare, d: date`2024-01-15`, '
        't: time`17:35Z`, xs: [1, 2], ds: [date`2024-01-01`], e: []})'
    )
    props = dict(p.nodes[0].props)
    assert props["i"].value == gram_value.IntegerValue(1)
    assert props["f"].value == gram_value.DecimalValue(1.5)
    assert props["b"].value == gram_value.BooleanValue(True)
    assert props["w"].value == gram_value.StringValue("bare")
    assert props["d"].value == gram_value.TaggedValue("date", "2024-01-15")
    assert props["t"].value == gram_value.TaggedValue("time", "17:35:00Z")  # normal content
    assert [k for k, v in p.nodes[0].props if v.is_typed()] == ["d", "t", "ds"]
    assert props["e"].value == gram_value.ArrayValue(())


def test_unrecognized_tag_loads_as_string_with_a_warning():
    p = plan("(a {s: md`x`})")
    assert dict(p.nodes[0].props)["s"].value == gram_value.StringValue("x")
    assert [d.code for d in p.diagnostics] == ["value.tag-dropped"]


def test_long_decimal_is_the_nearest_float_with_a_warning():
    p = plan("(a {n: 0.1000000000000000055511151231257827021181583404541015625001})")
    assert [d.code for d in p.diagnostics] == ["value.decimal-precision"]
    assert isinstance(dict(p.nodes[0].props)["n"].value, gram_value.DecimalValue)


def test_value_positions_come_from_provenance():
    p = plan('(a {x: [1, 2], y: "s"})')
    x = dict(p.nodes[0].props)["x"]
    assert (x.span.column, len(x.items)) == (8, 2)
    assert dict(p.nodes[0].props)["y"].span.column == 19


def test_load_failure_orders_errors_before_warnings_and_caps_each():
    ds = [Diagnostic.warning("w", None, "w")] * 3 + [Diagnostic.error("e", None, "e")] * 4
    f = LoadFailure.new(ds, 2)
    assert f.total == 4
    assert [d.code for d in f.diagnostics] == ["e", "e", "w", "w"]


def test_counts_default_to_zero():
    assert LoadCounts() == LoadCounts(0, 0, 0, 0, 0, 0, 0)


def test_properties_are_in_the_order_the_author_wrote_them():
    p = plan("(a {z: 1, b: 2, m: 3})")
    assert [k for k, _ in p.nodes[0].props] == ["z", "b", "m"]


def test_a_node_first_mentioned_as_a_reference_comes_first():
    p = plan("(b)\n(a:A)-[:K]->(b:B)")
    assert [n.key for n in p.nodes] == ["b", "a"]
    assert [n.defined for n in p.nodes] == [True, True]  # the row is the definition, placed by first mention


def test_duplicate_definition_names_the_first_and_the_kind():
    (d,) = [d for d in check("(a:L)\n(a:M)").diagnostics if d.is_error()]
    assert (d.code, d.span.line, d.span.column) == ("id.duplicate-definition", 2, 2)
    assert "node" in d.message and [(lab, s.line) for lab, s in d.related] == [("first defined here", 1)]
    (d,) = [d for d in check("[r:K]\n(a)-[r:K]->(b)").diagnostics if d.is_error() and d.code != "construct.subject-pattern"]
    assert "relationship" in d.message


def test_endpoint_conflict_is_at_the_repeated_identifier_with_the_first():
    (d,) = [d for d in check("(a)-[r:R]->(b)\n(a)-[r]->(c)").diagnostics if d.is_error()]
    assert (d.code, d.span.line, d.span.column) == ("id.endpoints-differ", 2, 6)
    assert [(lab, s.line) for lab, s in d.related] == [("first defined here", 1)]


def test_kind_conflict_from_an_endpoint_names_the_first_use():
    (d,) = [d for d in check("(a)-[r:R]->(b)\n(r)-[:Q]->(b)").diagnostics if d.is_error()]
    assert (d.code, d.span.line, d.span.column) == ("id.kind-conflict", 2, 2)
    assert [(lab, s.line, s.column) for lab, s in d.related] == [("first used here", 1, 6)]
    assert [d.code for d in check("(a {k: 1, k: 2})").diagnostics] == ["key.duplicate"]
    assert [d.code for d in check('@d("x") (a)').diagnostics if d.is_error()] == ["construct.annotation"]
