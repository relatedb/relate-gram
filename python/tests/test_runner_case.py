"""Unit tests for the case and gram readers of the conformance runner (ports of case.rs, gramread.rs tests)."""

from __future__ import annotations

import pytest

from conformance import collection
from conformance.case import Diag, Kind, parse_case, read_case
from conformance.gramread import CaseFileError, parse_gram_with_header, props_dict


def case(text: str, kind: Kind = Kind.REJECT):
    return parse_case(kind, "t", text)


def test_header_and_top_level_patterns_in_order():
    header, pats = parse_gram_with_header('{requires: []}\n(:A {k: 1})\n(:B)\n')
    assert dict(header.entries).keys() == {"requires"}
    assert [sorted(p.value.labels) for p in pats] == [["A"], ["B"]]
    assert props_dict(pats[0].value.properties)["k"].value == 1


def test_no_header_is_none():
    header, pats = parse_gram_with_header("(a)\n")
    assert header is None and [p.value.identity for p in pats] == ["a"]


def test_relationship_ends_defined_earlier_are_references_not_patterns():
    _, pats = parse_gram_with_header("(a:X)\n(b:Y)\n(a)-[:T]->(b)\n")
    assert [len(p.elements) for p in pats] == [0, 0, 2]
    end = pats[2].elements[0]
    assert end.value.identity == "a" and not end.value.labels  # a reference


def test_inline_end_keeps_its_definition():
    _, pats = parse_gram_with_header("(a:X)-[:T]->(b)\n")
    assert len(pats) == 1 and pats[0].elements[0].value.labels == {"X"}


def test_syntax_error_is_reported():
    with pytest.raises(CaseFileError, match="syntax error|missing-token"):
        parse_gram_with_header("(a")


def test_duplicate_definition_with_content_is_an_error():
    with pytest.raises(CaseFileError, match="duplicate-definition"):
        parse_gram_with_header("(a:X)\n(a:Y)\n")


def test_case_reads_every_expectation():
    c = case(
        '{requires: ["load"], settings: {tags: "error", maxDiagnostics: 3, flag: true}, transaction: true}\n'
        '(:Error {code: "a.b", line: 1, column: 2, offset: 3})\n(:Error {code: "c.d"})\n'
        '(:Warning {code: "w.x"})\n(:Remaining {code: "r.y"})\n'
        '(:Counts {nodesCreated: 1, total: 2})\n(:Applied {code: "k.l", count: 4})\n'
    )
    assert c.requires == ["load"] and c.transaction
    assert c.settings == {"tags": "error", "maxDiagnostics": 3, "flag": True}
    assert c.errors() == [Diag("a.b", (1, 2, 3)), Diag("c.d", None)]
    assert c.warnings() == [Diag("w.x")] and c.remaining() == [Diag("r.y")]
    assert c.counts() == {"nodesCreated": 1, "total": 2}
    assert c.applied() == [("k.l", 4)]


@pytest.mark.parametrize(
    "text, message",
    [
        ("(:Error {code: 'a'})\n", "no header record"),
        ("{settings: {}}\n(:Error {code: 'a'})\n", "no header record|no `requires`"),
        ('{requires: [], other: 1}\n', "unknown or ill-typed header key `other`"),
        ("{requires: [1]}\n", "holds only names"),
        ('{requires: [], settings: {a: [1]}}\n', "must be a string, integer or boolean"),
        ('{requires: []}\n(:Mystery {code: "a"})\n', "unknown label `Mystery`"),
        ('{requires: []}\n(:Error:Warning {code: "a"})\n', "exactly one label"),
        ('{requires: []}\n(:Error {line: 1})\n', "needs a `code`"),
        ('{requires: []}\n(:Error {code: "a", line: 1})\n', "all of `line`, `column` and `offset`"),
        ('{requires: []}\n(:Error {code: "a", line: -1, column: 1, offset: 1})\n', "non-negative integer"),
        ('{requires: []}\n(:Error {code: "a", extra: 1})\n', "unknown key `extra`"),
        ('{requires: []}\n(:Counts {bogus: 1})\n', "unknown key `bogus`"),
        ('{requires: []}\n(:Counts {nodesCreated: "1"})\n', "must be an integer"),
        ('{requires: []}\n(:Applied {code: "a"})\n', "needs an integer `count`"),
        ('{requires: []}\n(:Applied {count: 1})\n', "needs a `code`"),
    ],
)
def test_case_breaches(text, message):
    with pytest.raises(CaseFileError, match=message):
        case(text)


def test_error_names_the_case():
    with pytest.raises(CaseFileError, match="case reject/t:"):
        case("(a")


def test_read_case_checks_files(tmp_path):
    (tmp_path / "case.gram").write_text("{requires: []}\n")
    with pytest.raises(CaseFileError, match="text under test"):
        read_case(tmp_path, Kind.REJECT, "t")
    (tmp_path / "input.txt").write_text("(a)")
    assert read_case(tmp_path, Kind.REJECT, "t").dir == tmp_path
    (tmp_path / "stray.txt").write_text("")
    with pytest.raises(CaseFileError, match="`stray.txt` is not used"):
        read_case(tmp_path, Kind.REJECT, "t")
    (tmp_path / "stray.txt").unlink()
    with pytest.raises(CaseFileError, match="`expected.gram` is missing|`input.txt` is missing"):
        read_case(tmp_path, Kind.LOAD, "t")


def test_every_collection_case_reads():
    n = 0
    for kind in Kind:
        for id_, d in collection.cases(kind):
            read_case(d, kind, id_)
            n += 1
    assert n == 218
