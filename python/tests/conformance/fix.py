"""The `fix` kind (ADR-015 section 2.2; port of fix.rs): the fixer run on `input.txt` with the case's
settings. The output is compared byte for byte with `fixed.txt`; `Applied` nodes give the count of each
code corrected, and `Remaining` nodes the errors left in the output, with their positions in it.

The settings are the fixer's options. A key that only the loader reads (`tags`, which makes a tag an
error to fix) is passed on to the loader settings the fixer checks the text with.
"""

from __future__ import annotations

from collections import Counter

from . import expect, pkg, settings
from .case import Case
from .export import first_difference


def _run(case: Case, text: bytes):
    fix_part, load_part = settings.split_fix(case.settings)
    options = settings.fix_options(fix_part)
    load_settings = settings.load_settings(load_part)
    return pkg.fix()(text, options, load_settings)


def run_fix_text(case: Case, text: bytes, fixed: bytes) -> str | None:
    """Run a `fix` case on its input and expected text. None on success, else the failure message."""
    try:
        out = _run(case, text)
    except pkg.fix_failure() as f:
        return f"the fixer refused: {f}"
    problems = []
    if out.text != fixed:
        problems.append(first_difference(fixed, out.text))
    applied = Counter(f.code for f in out.applied)
    want: Counter = Counter()
    for code, count in case.applied():
        want[code] += count
    if applied != want:
        problems.append(f"Applied: expected {dict(want)}, got {dict(applied)}")
    errors, _ = expect.split(out.remaining)
    p = expect.compare_diagnostics("Remaining", case.remaining(), errors)
    if p:
        problems.append(p)
    return "; ".join(problems) if problems else None


def run_fix(case: Case) -> str | None:
    """Run a `fix` case from its directory."""
    return run_fix_text(case, (case.dir / "input.txt").read_bytes(), (case.dir / "fixed.txt").read_bytes())


def run_fix_is_a_fixed_point(case: Case) -> str | None:
    """Fixing a case's `fixed.txt` again, with the same settings, changes nothing and applies nothing
    (ADR-010: the fixer is idempotent)."""
    if "canonical" in case.settings:
        return None  # the canonical form is not a capability of this package yet (spec 015)
    fixed = (case.dir / "fixed.txt").read_bytes()
    try:
        again = _run(case, fixed)
    except pkg.fix_failure() as f:
        return f"the fixer refused its own output: {f}"
    if again.text != fixed or again.applied:
        return "fixing fixed.txt again changed it"
    return None
