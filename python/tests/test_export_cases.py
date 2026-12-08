"""The conformance `export` cases (ADR-015 section 2.2), run on export() (US4, spec 010 T013).

`start.cypher` builds an in-memory database; the text is compared byte for byte, a failure by the multiset
of codes (the elements it names have internal identifiers). The reader of `case.gram` is local and small:
the full runner is under tests/conformance/.
"""

from __future__ import annotations

from collections import Counter
from pathlib import Path

import gram_frame
import gram_value
import pytest
import relate

from conformance import capabilities, suite
from relate_gram.export import ExportFailure, export
from relate_gram.settings import ExportSettings, IdentityMode

CASES = Path(__file__).resolve().parents[2] / "conformance" / "export"


def _plain(v):
    if isinstance(v, gram_value.MapValue):
        return {k: _plain(x) for k, x in v.entries}
    if isinstance(v, gram_value.ArrayValue):
        return [_plain(x) for x in v.items]
    return v.value


def read_case(directory: Path):
    """(header, error codes) of a case.gram: the label-less first record, and the (:Error {code}) nodes."""
    rows, diags = gram_frame.lower((directory / "case.gram").read_text(encoding="utf-8"))
    assert not diags, diags
    header: dict = {}
    codes: list[str] = []
    for _id, labels, props, _members in rows:
        p = _plain(props)
        if not labels and not header:
            header = p
        elif labels == ["Error"]:
            codes.append(p["code"])
    return header, codes


def export_settings(raw: dict) -> ExportSettings:
    allowed = {"identity", "nodeIdProperty", "relationshipIdProperty"}
    unknown = set(raw) - allowed
    assert not unknown, f"not a setting of an export: {unknown}"
    return ExportSettings(
        identity=IdentityMode(raw["identity"]) if "identity" in raw else IdentityMode.AUTO,
        node_id_property=raw.get("nodeIdProperty"),
        relationship_id_property=raw.get("relationshipIdProperty"),
    )


def apply_start(conn, text: str) -> None:
    """Statements each end in a semicolon at the end of a line (tests/conformance/db.rs)."""
    cur = conn.cursor()
    statement = ""
    for line in text.splitlines():
        if not line.strip() and not statement:
            continue
        statement += line + "\n"
        if line.rstrip().endswith(";"):
            cur.execute(statement.strip().rstrip(";"))
            statement = ""
    assert not statement.strip(), f"a statement does not end in `;`: {statement.strip()}"


def case_dirs():
    return sorted(p for p in CASES.iterdir() if p.is_dir())


@pytest.mark.parametrize("directory", case_dirs(), ids=lambda p: p.name)
def test_export_case(directory: Path):
    header, expected_codes = read_case(directory)
    settings = export_settings(header.get("settings", {}))
    # A case whose capabilities this process's Relate lacks (16-bit vectors, mixed lists) is skipped, not failed.
    start = (directory / "start.cypher").read_text(encoding="utf-8")
    if not capabilities.applicable(list(header.get("requires", [])), suite.probed_capabilities()) or "FLOAT16" in start:
        pytest.skip("the case needs a capability this Relate lacks")
    conn = relate.connect(":memory:")
    try:
        apply_start(conn, start)
        if header.get("transaction"):
            conn.autocommit = False
            conn.cursor().execute("RETURN 1")  # the first statement opens the transaction
        exported = directory / "exported.txt"
        try:
            text = export(conn, settings)
        except ExportFailure as f:
            assert expected_codes, f"unexpected failure: {[str(d) for d in f.diagnostics]}"
            assert Counter(d.code for d in f.diagnostics) == Counter(expected_codes)
            assert f.total == len(f.diagnostics)
            return
        assert not expected_codes, f"expected the export to fail with {expected_codes}, but it wrote {len(text)} chars"
        assert exported.exists(), "the export succeeded but the case has no exported.txt"
        assert text.encode("utf-8") == exported.read_bytes()
    finally:
        conn.close()
