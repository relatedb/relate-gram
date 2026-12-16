"""`check` against the `reject` cases of the conformance collection: the codes and the positions (US2).

A case is skipped when it expects a `match.*` code (needs
a database), requires `!vector-16-bit` or an explicit transaction, or cannot be checked without one.
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

from relate_gram.check import check
from relate_gram.settings import LoadSettings, TagPolicy

ROOT = Path(__file__).resolve().parents[2] / "conformance" / "reject"

CASES = sorted(p for p in ROOT.iterdir() if p.is_dir()) if ROOT.is_dir() else []


def _expected(case: Path) -> tuple[list[tuple], str]:
    """The expected errors: (code, line, column, offset), and the case text."""
    text = (case / "case.gram").read_text()
    errors = []
    for m in re.finditer(r"\(:Error \{([^}]*)\}\)", text):
        f = dict(re.findall(r'(\w+): ("?[^,"]*"?)', m.group(1)))
        errors.append((f["code"].strip('"'), int(f["line"]), int(f["column"]), int(f["offset"])) if "line" in f
                      else (f["code"].strip('"'), None, None, None))
    return errors, text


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


def _skipped(errors: list[tuple], text: str) -> bool:
    return (
        any(e[0].startswith("match.") for e in errors)
        or "!vector-16-bit" in text
        or '"annotations"' in text
        or "transaction: true" in text
        or not errors
    )


def _disagreements() -> tuple[int, list[tuple]]:
    """The cases whose errors (code and position) differ from the case's, and how many were checked."""
    out = []
    checked = 0
    for case in CASES:
        want, text = _expected(case)
        if _skipped(want, text):
            continue
        checked += 1
        got = {
            (d.code, d.span.line, d.span.column, d.span.start) if d.span is not None else (d.code, None, None, None)
            for d in check(_input(case), _settings(text)).diagnostics
            if d.is_error()
        }
        if got != set(want):
            out.append((case.name, sorted(set(want), key=str), sorted(got, key=str)))
    return checked, out


@pytest.mark.skipif(not CASES, reason="conformance/reject is not present")
def test_reject_cases_agree_on_codes_and_positions(capsys):
    checked, bad = _disagreements()
    with capsys.disabled():
        print(f"\nreject cases checked: {checked}; agree: {checked - len(bad)}")
        for name, want, got in bad:
            print(f"  {name:44} want {want} got {got}")
    assert checked >= 75
    assert not bad
