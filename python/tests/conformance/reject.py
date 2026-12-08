"""The `reject` kind (ADR-015 section 2.2; port of reject.rs).

A text that must fail, with the errors and warnings expected exactly, the starting graph unchanged,
and the same errors without a database.
"""

from __future__ import annotations

from . import collection, db, expect, graph, pkg, settings
from .case import Case


def run_reject_text(case: Case, text: bytes, start: str) -> str | None:
    """None on success, else the failure message."""
    st = settings.load_settings(case.settings)
    conn = db.fresh(start)
    before = graph.dump_database(conn, False)
    if case.transaction:
        db.begin(conn)
    failure = None
    try:
        pkg.load()(conn, text, st)
    except pkg.load_failure() as f:
        failure = f
    finally:
        if case.transaction:
            try:
                db.end(conn)
            except Exception:
                pass
    if failure is None:
        return "the text loaded; a `reject` case's text should be rejected"
    errors, warnings = expect.split(failure.diagnostics)
    problems = []
    for p in (
        expect.compare_diagnostics("Error", case.errors(), errors),
        expect.compare_diagnostics("Warning", case.warnings(), warnings),
    ):
        if p:
            problems.append(p)
    counts = case.counts()
    if counts is not None:
        p = expect.compare_counts(counts, None, failure.total)
        if p:
            problems.append(p)
    if graph.dump_database(conn, False) != before:
        problems.append("the starting graph changed during a failed load")
    # The same errors without a database. A transaction has no meaning there, and `check` does not
    # apply the cap on reported errors, so a case that sets `maxDiagnostics` compares `load` only.
    # A `match.*` error is found by comparing with stored elements, so `check` cannot report it.
    # A 16-bit embedding is refused by Relate's flag, which `check` cannot know (ADR-014).
    needs_database = any(e.code.startswith("match.") for e in case.errors()) or "!vector-16-bit" in case.requires
    if not case.transaction and not needs_database and "maxDiagnostics" not in case.settings:
        checked = pkg.check()(text, st)
        check_errors, _ = expect.split(checked.diagnostics)
        p = expect.compare_diagnostics("check Error", case.errors(), check_errors)
        if p:
            problems.append(p)
    return "; ".join(problems) if problems else None


def run_reject(case: Case) -> str | None:
    d = case.dir
    if (d / "input.txt").exists():
        text = (d / "input.txt").read_bytes()
    else:
        text = (d / "input.bin").read_bytes()
    sc = d / "start.cypher"
    start = sc.read_text(encoding="utf-8") if sc.exists() else collection.standard_start()
    return run_reject_text(case, text, start)
