"""`check` against the `load` cases of the conformance collection: no errors, and the warnings the
case lists that a check can find (those that are not `load.*`), at their positions."""

from __future__ import annotations

from scan_modes import scan_mode  # noqa: F401
import re
from pathlib import Path

import pytest

from relate_gram.check import check
from relate_gram.settings import LoadSettings

ROOT = Path(__file__).resolve().parents[2] / "conformance" / "load"
CASES = sorted(p for p in ROOT.iterdir() if p.is_dir()) if ROOT.is_dir() else []


def _warnings(text: str) -> set[tuple]:
    out = set()
    for m in re.finditer(r"\(:Warning \{([^}]*)\}\)", text):
        f = dict(re.findall(r'(\w+): ("?[^,"]*"?)', m.group(1)))
        c = f["code"].strip('"')
        if c.startswith("load."):
            continue
        out.add((c, int(f["line"]), int(f["column"]), int(f["offset"])))
    return out


def _settings(text: str) -> LoadSettings:
    m = re.search(r'nodeIdProperty:\s*"([^"]+)"', text)
    return LoadSettings(node_id_property=m.group(1) if m else None)


@pytest.mark.skipif(not CASES, reason="conformance/load is not present")
@pytest.mark.parametrize("case", CASES, ids=lambda p: p.name)
def test_load_case_checks_clean(case: Path, scan_mode):
    text = (case / "case.gram").read_text()
    report = check((case / "input.txt").read_bytes(), _settings(text))
    errors = [str(d) for d in report.diagnostics if d.is_error()]
    assert errors == []
    if (case / "start.cypher").exists():
        return  # a load against stored data reports reference-only nodes only when it creates them
    if not scan_mode:  # positions need the scan; the codes do not
        assert {d.code for d in report.diagnostics} == {w[0] for w in _warnings(text)}
        return
    got = {
        (d.code, d.span.line, d.span.column, d.span.start)
        for d in report.diagnostics
        if d.span is not None
    }
    assert got == _warnings(text)
