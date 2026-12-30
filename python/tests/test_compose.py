"""What the conformance cases do not reach in `sum`, `merge` and `part` (spec 019)."""

from __future__ import annotations

import pytest

import relate_gram as rg


def test_inputs_are_text_files_or_directories():
    a, b = '(x:A {v: 1})\n', b'(x:B {v: 2})\n'
    merged = rg.merge([a, rg.InputFile("b.gram", b)])
    assert merged.text == "(x:A:B {\n  v: 2,\n})\n"
    assert merged.replaced_values == 1
    directory = rg.Source([rg.InputFile("d/one.gram", a), rg.InputFile("d/two.gram", "(y)-[:T]->(x)\n")])
    assert rg.merge([directory]).text == "(x:A {\n  v: 1,\n})\n\n(y)-[:T]->(x)\n"


def test_a_part_read_back_is_the_graph():
    graph = '{\n  kind: "property-graph",\n  name: "g",\n}\n\n(a:A)\n\n(b:B)\n\n(a)-[`a~1`:T]->(b)\n'
    parts = rg.part(graph, files=4).layout
    source = rg.Source(
        [rg.InputFile(name, text) for name, text in parts.files], rg.InputFile("root.gram", parts.root)
    )
    assert rg.merge([source]).text == rg.merge([graph]).text


def test_a_root_file_that_does_not_parse_is_an_error():
    root = rg.InputFile("root.gram", '{kind: composite-property-graph, files: 4, partition: sha256}\n(a\n')
    result = rg.merge([rg.Source([], root)])
    assert result.has_errors() and result.text is None


def test_usage_errors():
    with pytest.raises(ValueError):
        rg.part("(a)\n", files=3)
    with pytest.raises(ValueError):
        rg.merge(["(a)\n"], rg.LoadSettings(node_id_property="k"))
    with pytest.raises(TypeError):
        rg.sum("(a)\n")


def test_a_syntax_error_is_reported_when_no_diagnostics_are_wanted():
    zero = rg.LoadSettings(max_diagnostics=0)
    done = rg.merge(["(a:A)\n", "(b:B\n"], zero)
    assert done.has_errors() and done.text is None
    assert rg.check("(b:B\n", zero).has_errors()


def test_an_identifier_with_a_backtick_is_found_in_another_file():
    directory = rg.Source(
        [
            rg.InputFile("d/x.gram", "(a)-[`r\\`x`]->(b)\n"),
            rg.InputFile("d/y.gram", "(a)-[`r\\`x`:T]->(b)\n(a:A)\n(b:B)\n"),
        ]
    )
    done = rg.sum([directory])
    assert not done.has_errors(), done.diagnostics


@pytest.mark.parametrize("record", ['{kind: "property-graph", files: 1, partition: "sha256"}\n', '{files: 1, partition: "sha256"}\n'])
def test_a_root_file_of_another_kind_is_an_error(record):
    root = rg.InputFile("d/root.gram", record)
    done = rg.merge([rg.Source([rg.InputFile("d/p000.gram", "(a:A)\n")], root)])
    assert done.has_errors() and done.text is None
