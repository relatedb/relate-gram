"""The fixer (ADR-010): corrections applied to the text of rejected files (ports tests/fix.rs and the unit tests of src/fix.rs)."""

import dataclasses

import pytest

from relate_gram import Direction, Edit, FixOptions, LoadSettings, OctalAs, check, fix
from relate_gram import fix as fix_module  # noqa: F401  (the function shadows the module name in the package)
from relate_gram.fix import _apply, _as_decimal, needs


def typed(t):
    return FixOptions(rel_type=t)


def run(src, o=None, settings=None):
    """Fix `src`; also check that fixing the result changes nothing."""
    o = o or FixOptions()
    settings = settings or LoadSettings()
    out = fix(src, o, settings)
    again = fix(out.text, o, settings)
    assert again.text == out.text, "running the fixer on its own output must change nothing"
    assert not again.applied
    return out


def fixed(src, o=None):
    return run(src, o).text.decode()


def errors(out):
    return [d.code for d in out.remaining if d.is_error()]


def test_a_direction_and_a_type_are_applied_in_rounds():
    o = FixOptions(rel_type="K", direction=Direction.RIGHT)
    for src, want in [("(a:N)--(b:N)", "(a:N)-[:K]->(b:N)"), ("(a:N)<-->(b:N)", "(a:N)-[:K]->(b:N)")]:
        out = run(src, o)
        assert out.text.decode() == want
        assert out.rounds == 2, src
        assert errors(out) == []
    left = dataclasses.replace(o, direction=Direction.LEFT)
    assert fixed("(a:N)--(b:N)", left) == "(a:N)<-[:K]-(b:N)"


def test_fat_and_wavy_arrows_become_thin_ones():
    assert fixed("(a:N)=[:T]=>(b:N)") == "(a:N)-[:T]->(b:N)"
    assert fixed("(a:N)~[:T]~>(b:N)") == "(a:N)-[:T]->(b:N)"
    assert fixed("(a:N)<=[:T]=(b:N)") == "(a:N)<-[:T]-(b:N)"
    # the text inside the brackets is not touched
    assert fixed('(a:N)=[:T {s: "a=b~c"}]=>(b:N)') == '(a:N)-[:T {s: "a=b~c"}]->(b:N)'
    # a bare fat arrow still needs a type, which takes a second round
    out = run("(a:N)==>(b:N)", typed("K"))
    assert out.text.decode() == "(a:N)-[:K]->(b:N)"
    assert out.rounds == 2
    assert fixed("(a:N)~~>(b:N)", typed("K")) == "(a:N)-[:K]->(b:N)"


def test_a_file_with_no_errors_is_unchanged():
    src = "(a:N)-[:T]->(b:N)\n"
    out = run(src, typed("K"))
    assert out.text == src.encode()
    assert not out.applied
    assert out.rounds == 0


def test_a_file_with_every_kind_of_error_loads_after_fixing():
    src = (
        "// a looser style\n"
        "(a::P {o: 010, xs: [1, 2.5]})\n"
        "(b:P)\n"
        "(a)-->(b)\n"
        "(b)--(a)\n"
        "(a)=[:L]=>(b)\n"
        "(b)<-[:L]->(a)\n"
    )
    o = FixOptions(rel_type="KNOWS", direction=Direction.RIGHT, octal=OctalAs.DECIMAL)
    out = run(src, o)
    assert errors(out) == [], out.remaining
    text = out.text.decode()
    assert "(a:P {o: 10, xs: [1.0, 2.5]})" in text, text
    assert "(a)-[:KNOWS]->(b)\n(b)-[:KNOWS]->(a)\n(a)-[:L]->(b)\n(b)-[:L]->(a)" in text, text
    assert not check(out.text).has_errors()
    assert len(out.applied) >= 7
    assert out.rounds >= 2


def test_the_applied_fixes_name_their_code():
    out = run("(a:N)-->(b:N)\n(c:N)-->(d:N)", typed("K"))
    assert len(out.applied) == 2
    assert all(f.code == "rel.no-type" for f in out.applied)
    assert "K" in out.applied[0].description


# --- annotations (ADR-010 section 2.7) ---------------------------------------


def annotating(o=None):
    return dataclasses.replace(o or FixOptions(), annotate=True)


def test_an_error_that_cannot_be_fixed_gets_a_comment_above_its_line():
    src = "(a:N)-->(b:N)\n(c {r: 1..2})\n"
    out = run(src, annotating(typed("K")))
    lines = out.text.decode().splitlines()
    assert lines[0] == "(a:N)-[:K]->(b:N)"
    assert lines[1].startswith("// relate-gram: error[value.range]: the range `1..2` has no Cypher type"), lines[1]
    assert lines[2] == "(c {r: 1..2})"
    assert out.annotations_added == 1
    rest = [d for d in out.remaining if d.is_error()]
    assert len(rest) == 1
    assert rest[0].span.line == 3


def test_annotations_are_replaced_not_stacked_when_the_fixer_runs_again():
    first = run("(c {r: 1..2})\n", annotating())
    assert first.annotations_added == 1
    second = run(first.text, annotating())
    assert second.text == first.text
    assert second.annotations_removed == 1
    assert second.annotations_added == 1


def test_annotations_of_errors_that_are_now_fixed_are_removed():
    first = run("(a:N)-->(b:N)\n", annotating())
    text = first.text.decode()
    assert text.startswith("// relate-gram: error[rel.no-type]"), text
    second = run(text, annotating(typed("K")))
    assert second.text.decode() == "(a:N)-[:K]->(b:N)\n"
    assert second.annotations_removed == 1
    assert second.annotations_added == 0


def test_without_annotate_old_markers_are_still_removed_and_none_added():
    out = run("// relate-gram: error[value.range]: old\n(c {r: 1..2})\n")
    assert out.text.decode() == "(c {r: 1..2})\n"
    assert out.annotations_removed == 1
    assert out.annotations_added == 0


def test_several_errors_on_one_line_each_get_a_marker():
    out = run("(a {x: 1..2, y: 3..4})\n", annotating())
    text = out.text.decode()
    assert text.count("// relate-gram:") == 2
    assert text.endswith("(a {x: 1..2, y: 3..4})\n")
    assert out.annotations_added == 2


def test_markers_are_comments_so_a_file_loads_the_same_with_or_without_them():
    src = "(a:N)-->(b:N)\n(c {r: 1..2})\n"
    with_markers = run(src, annotating())
    assert [d.code for d in check(src).diagnostics] == [d.code for d in check(with_markers.text).diagnostics]


def test_a_byte_order_mark_stays_first_and_crlf_is_kept():
    out = run(b"\xef\xbb\xbf(c {r: 1..2})\r\n", annotating())
    assert out.text.startswith(b"\xef\xbb\xbf// relate-gram:")
    assert out.text.endswith(b"\r\n(c {r: 1..2})\r\n")


def test_a_file_with_a_syntax_error_is_not_fixed():
    src = b"(a:N)-->(b:N"
    out = fix(src, typed("K"))
    assert out.text == src
    assert not out.applied


# --- the pieces ---------------------------------------------------------------


def e(start, end, r):
    return Edit(start, end, r)


def test_edits_apply_in_position_order_and_overlaps_are_skipped():
    out, used = _apply(b"0123456789", [(1, e(5, 7, "X")), (0, e(1, 3, "ab")), (2, e(2, 4, "!"))])
    assert out == b"0ab34X789"  # edit 2 overlaps edit 0 (1..3) and is skipped
    assert used == [0, 1]


def test_insertions_at_one_position_are_kept():
    assert _apply(b"ab", [(0, e(1, 1, "X"))])[0] == b"aXb"


def test_integers_become_decimals_only_when_exact():
    assert _as_decimal("1") == "1.0"
    assert _as_decimal("-3") == "-3.0"
    assert _as_decimal("0x1F") == "31.0"
    assert _as_decimal("9007199254740993") is None


def test_each_fixable_code_names_the_option_it_needs_or_none():
    assert needs("rel.no-type") == "--rel-type NAME"
    assert needs("rel.arrow-family") is None


def test_strings_are_quoted_and_an_unknown_tag_stays():
    out = run("(a {k: London, m: [`x`, js`y`]})\n", None)
    assert out.text.decode() == '(a {k: "London", m: ["x", js`y`]})\n'
    assert [f.code for f in out.applied] == ["value.string-unquoted", "value.string-backticked"]
    assert [d.code for d in out.remaining if d.is_error()] == ["value.tag-unknown"]
