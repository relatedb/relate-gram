"""Each row of the "Rejected" table of docs/supported-gram.md, and the accepted constructs."""

from __future__ import annotations

from scan_modes import scan_mode  # noqa: F401
import pytest

from relate_gram.check import check
from relate_gram.settings import LoadSettings


def errors(text, settings=None):
    return sorted({d.code for d in check(text, settings).diagnostics if d.is_error()})


REJECTED = [
    ("(a)-->(b)", "rel.no-type"),
    ("(a)-[{since: 1}]->(b)", "rel.no-type"),
    ("(a)-[:A:B]->(b)", "rel.many-labels"),
    ("(a)--(b)", "rel.undirected"),
    ("(a)-[:T]-(b)", "rel.undirected"),
    ("(a)<-->(b)", "rel.bidirectional"),
    ("(a)<-[:T]->(b)", "rel.bidirectional"),
    ("(a)==>(b)", "rel.arrow-family"),
    ("(a)~~>(b)", "rel.arrow-family"),
    ("[x | (a), (b)]", "construct.subject-pattern"),
    ('@desc("x") (a)', "construct.annotation"),
    ("(a::Label)", "construct.double-colon"),
    ("(a {k:: 1})", "construct.double-colon"),
    ("(a {r: 1..5})", "value.range"),
    ("(a {h: 168cm})", "value.measurement"),
    ("(a {w: 3.5kg})", "value.measurement"),
    ("(a {m: {k: 1}})", "value.map"),
    ("(a {o: 010})", "value.octal"),
    ("(a {n: 9223372036854775808})", "value.integer-range"),
    ('(a {xs: [1, "a"]})', "value.array-mixed"),
    ("(a {xs: [1, 2.5]})", "value.array-mixed"),
    ('(a {xs: [date`2024-01-01`, "x"]})', "value.array-mixed"),
    ("(a {when: date`2024-13-45`})", "value.tag-content"),
    ("(a {t: time`10:30`})", "value.tag-content"),
    ("(a {g: point`SRID=4326;POINT(1 2)`})", "value.tag-content"),
    ("(a {k: 1, k: 2})", "key.duplicate"),
    ('(a {"": 1})', "key.empty"),
    ('(a {"@k": 1})', "key.reserved"),
    ("(a:L)\n(a:M)", "id.duplicate-definition"),
    ("(a)-[a:R]->(b)", "id.kind-conflict"),
    ("(a)-[r:R]->(b)\n(a)-[r]->(c)", "id.endpoints-differ"),
    ("(a)-[r]->(b)", "id.rel-never-defined"),
    ('{kind: "schema"}', "file.kind"),
]


#: Rejections the frame alone cannot see (arrow form, `::`, octal, 2-member subject pattern).
NEEDS_SCAN = {"rel.undirected", "rel.bidirectional", "rel.arrow-family", "construct.double-colon", "value.octal"}


@pytest.mark.parametrize("text,expected", REJECTED)
def test_rejected(text, expected, scan_mode):
    if not scan_mode and (expected in NEEDS_SCAN or text.startswith("[x |")):
        pytest.skip("needs gram-frame provenance (gram-data/gram-frame#21)")
    assert errors(text) == [expected]


ACCEPTED = [
    '(a:Person:Admin {name: "Ada"})',
    '(a)-[k:KNOWS {since: 1840}]->(b)\n(a:A)\n(b:B)',
    "(a:A)<-[:KNOWS]-(b:B)",
    "(a:A)-[:R]->(b:B)-[:S]->(c:C)",
    '(`my id` {a: 1, b: 0x10, c: 1.5, d: true, e: active, f: [1, 2, 3], g: "s", h: \'t\'})',
    "(42)",
    '{kind: "property-graph", name: "roster"}\n(a)',
    "// a comment\n/** another */\n(a)",
    "(a {when: date`2024-01-15`, t: time`10:30:00+01:00`, u: uuid`123e4567-e89b-12d3-a456-426614174000`})",
    "(a {p: point`SRID=4326;-74 40.7`, d: duration`P1Y2M3DT4H5M6.789S`})",
    "(a {xs: [date`2024-01-01`, date`2024-01-02`]})",
    "(a {}) ",
    "()",
    "",
]


@pytest.mark.parametrize("text", ACCEPTED)
def test_accepted(text):
    assert errors(text) == []


def test_empty_name_in_fence_is_not_an_octal():
    assert errors('(a {s: "010", t: `0123`})') == []


def test_unrecognized_tag_is_a_warning_or_an_error():
    r = check("(a {s: md`x`})")
    assert [(d.code, d.severity) for d in r.diagnostics] == [("value.tag-dropped", "warning")]
    from relate_gram.settings import TagPolicy

    r = check("(a {s: md`x`})", LoadSettings(tags=TagPolicy.ERROR))
    assert [d.code for d in r.diagnostics] == ["value.tag"]


def test_reference_only_warning(scan_mode):
    r = check("(a)-[:K]->(b)\n(a:A)")
    if not scan_mode:
        assert [(d.code, d.span) for d in r.diagnostics] == [("id.reference-only", None)]
        return
    assert [(d.code, d.span.line, d.span.column) for d in r.diagnostics] == [("id.reference-only", 1, 11)]


def test_record_not_stored_warning():
    r = check('{name: "x", kind: "property-graph"}\n(a:A)')
    assert [d.code for d in r.diagnostics] == ["file.record-not-stored"]


def test_file_name_kind():
    r = check("(a:A)", LoadSettings(file_name="roster.schema.gram"))
    assert [d.code for d in r.diagnostics] == ["file.kind"]
    assert check("(a:A)", LoadSettings(file_name="roster.property-graph.gram")).diagnostics == []
    assert check("(a:A)", LoadSettings(file_name="roster.gram")).diagnostics == []


def test_identity_property():
    s = LoadSettings(node_id_property="email")
    r = check('(a:A {email: "x"})\n(b:A {email: "x"})\n(c:A)', s)
    assert sorted(d.code for d in r.diagnostics) == ["id.duplicate-definition", "id.property-missing"]


def test_errors_inside_a_construct_are_not_reported_twice(scan_mode):
    if not scan_mode:
        pytest.skip("constructs inside constructs need provenance")
    assert errors("[g | (a)-->(b)]") == ["construct.subject-pattern"]
    assert errors('@d("x") (a)--(b)') == ["construct.annotation"]


def test_strings_hide_arrows_and_octals():
    assert errors('(a {s: "(x)--(y) 010 :: [z|w]"})') == []
