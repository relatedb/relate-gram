"""The `export` kind (ADR-015 section 2.2; port of export.rs).

A database made by `start.cypher`, exported with the case's settings. The text is compared byte for
byte; a failure is compared by code, as a multiset, because the elements it names have internal
identifiers (section 2.5).
"""

from __future__ import annotations

from . import db, expect, pkg, settings
from .case import Case, Diag


def first_difference(expected: bytes, got: bytes) -> str:
    """The first byte at which two texts differ, for a message."""
    at = next((i for i, (a, b) in enumerate(zip(expected, got)) if a != b), min(len(expected), len(got)))

    def show(t: bytes) -> str:
        return t[max(0, at - 10) : at + 20].decode("utf-8", "replace")

    return (
        f"the text differs at byte {at} (expected {len(expected)} bytes, got {len(got)}): "
        f"expected `{show(expected)}`, got `{show(got)}`"
    )


def run_export_text(case: Case, start: str, exported: bytes | None) -> str | None:
    es = settings.export_settings(case.settings)
    conn = db.fresh(start)
    if case.transaction:
        db.begin(conn)
    try:
        try:
            text = pkg.export()(conn, es)
        except pkg.export_failure() as f:
            errors, _ = expect.split(f.diagnostics)
            # an export failure is compared by code only
            return expect.compare_diagnostics(
                "Error", [Diag(d.code) for d in case.errors()], [Diag(d.code) for d in errors]
            )
    finally:
        if case.transaction:
            try:
                db.end(conn)
            except Exception:
                pass
    if case.errors():
        codes = ", ".join(e.code for e in case.errors())
        return f"expected the export to fail with {codes}, but it wrote {len(text)} bytes"
    if exported is None:
        return "the export succeeded but the case has no exported.txt"
    data = text.encode("utf-8")
    return None if data == exported else first_difference(exported, data)


def run_export(case: Case) -> str | None:
    start = (case.dir / "start.cypher").read_text(encoding="utf-8")
    ex = case.dir / "exported.txt"
    return run_export_text(case, start, ex.read_bytes() if ex.exists() else None)
