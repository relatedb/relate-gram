"""`check`: parse and plan a file as a load would, without a database (ports `check` in src/lib.rs)."""

from __future__ import annotations

import math

from . import diagnostics as code
from .report import CheckReport
from .read import Malformed, read
from .settings import LoadSettings


def check(source: "bytes | str", settings: LoadSettings | None = None) -> CheckReport:
    """Find every error a load finds except those that depend on what a database holds (`match.*`).

    Diagnostics are in source order, those without a position last.
    """
    settings = settings or LoadSettings()
    try:
        plan = read(source, settings)
    except Malformed as f:
        return CheckReport(list(f.diagnostics))
    # A node that is only referenced is not reported: gram reads a bare `(a)` as declaring it (load still warns).
    # A text tag is a fault only of a load, which cannot keep it (ADR-025 section 2.3).
    diagnostics = [d for d in plan.diagnostics if d.code != code.VALUE_TAG_DROPPED]
    diagnostics.sort(key=lambda d: d.span.start if d.span is not None else math.inf)
    return CheckReport(diagnostics)
