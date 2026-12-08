"""The `load` kind (ADR-015 section 2.2; port of load.rs).

A text that must load into a database made by `start.cypher`, with the warnings and counts expected
exactly and the graph afterwards equal to `expected.gram`.
"""

from __future__ import annotations

from . import db, expect, graph, pkg, settings
from .case import Case
from .export import first_difference
from .expected import Identity, read_expected


def describe(ds) -> str:
    out = []
    for d in ds:
        out.append(f"{d.code} at {d.span.line}:{d.span.column}" if d.span is not None else d.code)
    return ", ".join(out)


def run_load_export(
    case: Case, text: bytes, start: str, expected_gram: str, exported: bytes | None
) -> str | None:
    """Run a `load` case. With `exported`, also export the loaded database, compare the text byte for
    byte, and load that text into an empty database to require an equal graph, ignoring generated
    identifiers (ADR-015 section 2.3)."""
    ls = settings.load_settings(case.settings)
    identity = Identity(ls.node_id_property, ls.relationship_id_property)
    expected = read_expected(expected_gram, identity)
    conn = db.fresh(start)
    try:
        report = pkg.load()(conn, text, ls)
    except pkg.load_failure() as f:
        return f"the text did not load: {describe(f.diagnostics)}"
    problems = []
    errors, warnings = expect.split(report.diagnostics)
    for p in (
        expect.compare_diagnostics("Error", case.errors(), errors),
        expect.compare_diagnostics("Warning", case.warnings(), warnings),
    ):
        if p:
            problems.append(p)
    counts = case.counts()
    if counts is not None:
        p = expect.compare_counts(counts, report.counts, None)
        if p:
            problems.append(p)
    got = graph.dump_database(conn, False)
    if got != expected:
        problems.append(graph.describe_difference(expected, got))
    if exported is not None:
        from relate_gram import ExportSettings

        try:
            out = pkg.export()(conn, ExportSettings())
        except pkg.export_failure() as f:
            problems.append(f"the export failed: {describe(f.diagnostics)}")
        else:
            if out.encode("utf-8") != exported:
                problems.append(first_difference(exported, out.encode("utf-8")))
            again = db.fresh("")
            try:
                from relate_gram import LoadSettings

                pkg.load()(again, out.encode("utf-8"), LoadSettings())
            except pkg.load_failure() as f:
                problems.append(f"the export did not load: {describe(f.diagnostics)}")
            else:
                if graph.dump_database(again, True) != graph.dump_database(conn, True):
                    problems.append("the exported text loads to a different graph")
    return "; ".join(problems) if problems else None


def run_load(case: Case) -> str | None:
    d = case.dir
    text = (d / "input.txt").read_bytes()
    expected = (d / "expected.gram").read_text(encoding="utf-8")
    sc = d / "start.cypher"
    start = sc.read_text(encoding="utf-8") if sc.exists() else ""
    ex = d / "exported.txt"
    exported = ex.read_bytes() if ex.exists() else None
    return run_load_export(case, text, start, expected, exported)
