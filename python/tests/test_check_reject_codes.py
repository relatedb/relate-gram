"""`check` against the `reject` cases of the conformance collection: the SET OF CODES only (US2).

Positions are not compared here (the conformance runner does that; the cases that need provenance
are known failures, gram-data/gram-frame#21). A case is skipped when it expects a `match.*` code (needs
a database), requires `!vector-16-bit` or an explicit transaction, or cannot be checked without one.
"""

from __future__ import annotations

from scan_modes import scan_mode  # noqa: F401
import re
from pathlib import Path

import pytest

from relate_gram import profile
from relate_gram.check import check
from relate_gram.settings import LoadSettings, TagPolicy

ROOT = Path(__file__).resolve().parents[2] / "conformance" / "reject"

CASES = sorted(p for p in ROOT.iterdir() if p.is_dir()) if ROOT.is_dir() else []

#: Cases whose code set differs from the Rust library's, with the reason. Everything else must agree.
KNOWN_CODE_DISAGREEMENTS: dict[str, str] = {}

#: With the scan off (pure frame), the codes the frame cannot decide (gram-data/gram-frame#21).
NOSCAN_CODE_DISAGREEMENTS = {
    "construct-double-colon-key", "construct-double-colon-label", "construct-subject-pattern",
    "rel-arrow-fat", "rel-arrow-wavy", "rel-bidirectional", "rel-bidirectional-bare",
    "rel-undirected", "rel-undirected-bare", "value-octal",
}


def _expected(case: Path) -> tuple[list[str], str]:
    text = (case / "case.gram").read_text()
    return re.findall(r'\(:Error \{code: "([^"]+)"', text), text


def _input(case: Path) -> bytes:
    for name in ("input.txt", "input.bin"):
        if (case / name).exists():
            return (case / name).read_bytes()
    raise FileNotFoundError(case)


def _settings(text: str) -> LoadSettings:
    kwargs: dict = {}
    m = re.search(r'tags:\s*"(\w+)"', text)
    if m:
        kwargs["tags"] = TagPolicy(m.group(1))
    return LoadSettings(**kwargs)


def _skipped(codes: list[str], text: str) -> bool:
    return (
        any(c.startswith("match.") for c in codes)
        or "!vector-16-bit" in text
        or "transaction: true" in text
        or not codes
    )


def _disagreements() -> list[tuple[str, list[str], list[str]]]:
    out = []
    for case in CASES:
        codes, text = _expected(case)
        if _skipped(codes, text):
            continue
        got = [d.code for d in check(_input(case), _settings(text)).diagnostics if d.is_error()]
        if set(got) != set(codes):
            out.append((case.name, sorted(set(codes)), sorted(set(got))))
    return out


@pytest.mark.skipif(not CASES, reason="conformance/reject is not present")
def test_reject_cases_agree_on_codes(capsys, scan_mode):
    bad = _disagreements()
    checked = sum(1 for c in CASES if not _skipped(*_expected(c)[:1], _expected(c)[1]))
    with capsys.disabled():
        print(f"\nreject cases checked: {checked}; code sets agree: {checked - len(bad)}; "
              f"source scan: {profile.USE_SOURCE_SCAN}")
        for name, want, got in bad:
            print(f"  {name:44} want {want} got {got}")
    known = KNOWN_CODE_DISAGREEMENTS if scan_mode else NOSCAN_CODE_DISAGREEMENTS
    unexpected = [b for b in bad if b[0] not in known]
    assert scan_mode or {b[0] for b in bad} == NOSCAN_CODE_DISAGREEMENTS
    assert not unexpected, unexpected
