"""Unit tests for the value table of ADR-015 section 2.3, the comparison helpers and the results file."""

from __future__ import annotations

import gram_value as gv
import pytest

from conformance import capabilities, expect, results, value
from conformance.case import Case, Diag, Kind
from conformance.graph import Graph, describe_difference, key_text, node_line, props_text
from conformance.results import Status, decide


def text(v: gv.Value) -> str:
    return gv.to_text(v).value


@pytest.mark.parametrize(
    "vt, s, want",
    [
        ("INTEGER NOT NULL", "5", "5"),
        ("INTEGER", "-0", "0"),
        ("FLOAT", "1.5", "1.5"),
        ("FLOAT", "1.0", "1.0"),
        ("FLOAT", "-0.0", "-0.0"),
        ("FLOAT", "1000000000000000000000.0", "1000000000000000000000.0"),
        ("BOOLEAN", "true", "true"),
        ("STRING", "it's", '"it\'s"'),
        ("DATE", "2024-01-15", "date`2024-01-15`"),
        ("ZONED TIME", "10:30:00Z", "time`10:30:00Z`"),
        ("LOCAL TIME", "10:30:00.5", "localtime`10:30:00.5`"),
        ("LOCAL DATETIME", "2024-01-15T10:30:00", "localdatetime`2024-01-15T10:30:00`"),
        ("DURATION", "P1Y2M3DT4H5M6.789S", "duration`P1Y2M3DT4H5M6.789S`"),
        ("UUID", "123E4567-E89B-12D3-A456-426614174000", "uuid`123e4567-e89b-12d3-a456-426614174000`"),
    ],
)
def test_database_scalars(vt, s, want):
    assert text(value.database_scalar(vt, s)) == want


def test_database_side_meets_expected_side():
    assert text(value.database_scalar("ZONED TIME", "10:30:00Z")) == text(
        value.expected_value(gv.tagged("time", "10:30Z").value)
    )
    assert text(value.database_scalar("FLOAT", "2.0")) == text(value.expected_value(gv.decimal(2.0).value))


def test_lists():
    assert text(value.database_list("LIST<INTEGER NOT NULL> NOT NULL", ["1", "2"])) == "[1, 2]"
    assert text(value.database_list("LIST<FLOAT NOT NULL> NOT NULL", ["1.0", "2.5"])) == "[1.0, 2.5]"
    assert text(value.database_list("LIST<NOTHING NOT NULL> NOT NULL", [])) == "[]"
    with pytest.raises(ValueError):
        value.database_list("INTEGER", [])


def test_points():
    p = value.database_point(4326, 1.5, 2.0, None)
    assert p == value.expected_value(gv.tagged("point", "SRID=4326;1.5 2").value)
    p3 = value.database_point(4979, 1.0, 2.0, 3.0)
    assert p3 == value.expected_value(gv.tagged("point", "SRID=4979;1 2 3").value)


@pytest.mark.parametrize("kind, dtype", [("FLOAT32", "f32"), ("FLOAT", "f64"), ("FLOAT16", "f16"), ("BFLOAT16", "bf16")])
def test_vectors(kind, dtype):
    v = value.database_scalar(f"VECTOR<{kind} NOT NULL>(2) NOT NULL", f"vector([1.0, 2.5], 2, {kind})")
    assert v.tag == "embedding"
    assert gv.interpret_tag("embedding", v.content).value.typed.dtype.value == dtype


def test_unknown_types_and_kinds_fail():
    with pytest.raises(ValueError):
        value.database_scalar("MAP", "{}")
    with pytest.raises(ValueError, match="no gram form"):
        value.database_scalar("VECTOR<INTEGER8 NOT NULL>(1)", "vector([1], 1, INTEGER8)")


def test_expected_side_rejects_maps_ranges_measurements():
    for v in (gv.map_({}).value, gv.range_(gv.integer(1), None).value):
        with pytest.raises(ValueError):
            value.expected_value(v)


def test_unknown_tag_keeps_its_text():
    assert text(value.expected_value(gv.tagged("note", "hi").value)) == "note`hi`"


def test_graph_lines():
    assert key_text("plain") == "plain" and key_text("two words") == '"two words"' and key_text("1a") == '"1a"'
    assert props_text({"b": gv.integer(2), "a": gv.integer(1)}) == "{a: 1, b: 2}"
    assert node_line(["B", "A"], {}) == ":A:B {}"
    g1, g2 = Graph(["x", "y"], []), Graph(["y"], ["r"])
    assert "expected node missing: x" in describe_difference(g1, g2)
    assert "unexpected relationship: r" in describe_difference(g1, g2)


def test_compare_diagnostics():
    a, b = Diag("c.x", (1, 2, 3)), Diag("c.x", (1, 5, 3))
    assert expect.compare_diagnostics("Error", [a], [a]) is None
    assert expect.compare_diagnostics("Error", [a, Diag("d")], [Diag("d"), a]) is None
    assert "the column differs" in expect.compare_diagnostics("Error", [a], [b])
    assert "missing" in expect.compare_diagnostics("Error", [a], [])
    assert "unexpected" in expect.compare_diagnostics("Error", [], [a])
    assert "position differs" in expect.compare_diagnostics("Error", [Diag("c.x")], [a])


def test_compare_counts():
    class C:
        nodes_created = 2
        nodes_updated = 0
        relationships_created = 0
        relationships_updated = 0
        elements_without_identifier = 1
        reference_only_nodes = 0
        tags_dropped = 0

    assert expect.compare_counts({"nodesCreated": 2, "elementsWithoutIdentifier": 1}, C, None) is None
    assert "expected 3, got 2" in expect.compare_counts({"nodesCreated": 3}, C, None)
    assert "no value to compare" in expect.compare_counts({"total": 1}, C, None)
    assert expect.compare_counts({"total": 2, "nodesCreated": 0}, None, 2) is None


def test_decide():
    known = ("why", "issue")
    assert decide(False, None, False, None)[0] is Status.NOT_APPLICABLE
    assert decide(True, None, True, None)[0] is Status.PASSED
    assert decide(True, "boom", True, None) == (Status.FAILED, "boom")
    assert decide(True, "boom", True, known)[0] is Status.SKIPPED
    s, why = decide(True, None, True, known)
    assert s is Status.FAILED and "known failure passed" in why


def test_merge_and_results_text():
    assert results.merge([Status.PASSED, Status.NOT_APPLICABLE]) is Status.PASSED
    assert results.merge([Status.PASSED, Status.FAILED]) is Status.FAILED
    assert results.merge([Status.NOT_APPLICABLE]) is Status.NOT_APPLICABLE
    out = results.results_text([("load/x", Status.SKIPPED)], "0.1.0")
    assert out == '{kind: "conformance-results"}\n(:Result {case: "load/x", status: "skipped", version: "0.1.0"})\n'


def test_known_failures_file():
    k = results.known_failures('{kind: "known-failures"}\n(:KnownFailure {case: "load/x", reason: "r", issue: "i"})\n')
    assert k == {"load/x": ("r", "i")}
    with pytest.raises(ValueError, match="needs a `issue`"):
        results.known_failures('(:KnownFailure {case: "load/x", reason: "r"})\n')
    assert results.known_failures('{kind: "known-failures"}\n') == {}


def test_capabilities():
    present = {"load", "check", "vectors"}
    assert capabilities.applicable(["load", "!vector-16-bit"], present)
    assert not capabilities.applicable(["vector-16-bit"], present)
    assert not capabilities.applicable(["!load"], present)
    decl = '(:Capability {name: "load", supported: false, reason: "no"})\n'
    assert capabilities.apply_declared(present, decl) == {"check", "vectors"}
    with pytest.raises(ValueError, match="needs a `reason`"):
        capabilities.apply_declared(present, '(:Capability {name: "load", supported: false})\n')
    with pytest.raises(ValueError, match="cannot be added"):
        capabilities.apply_declared(present, '(:Capability {name: "fix", supported: true})\n')
    with pytest.raises(ValueError, match="needs `supported"):
        capabilities.apply_declared(present, '(:Capability {name: "fix"})\n')


def test_probe_decides_by_running_cypher():
    caps = (
        '{kind: "capabilities"}\n'
        '(:Capability {name: "temporal-values", how: "cypher", probe: "RETURN date(\'2024-01-01\')"})\n'
        '(:Capability {name: "broken", how: "cypher", probe: "RETURN nonsense("})\n'
        '(:Capability {name: "explicit-transactions", how: "transaction"})\n'
        '(:Capability {name: "load", how: "declared"})\n'
    )
    assert capabilities.probe(caps) == {"temporal-values", "explicit-transactions", "load"}
    assert capabilities.operations(Case(Kind.EXPORT, "x", None, [], {}, False)) == ["export"]
