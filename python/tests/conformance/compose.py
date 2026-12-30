"""The `sum`, `merge` and `part` kinds (ADR-024; port of tests/conformance/compose.rs).

The inputs are `input-1.txt`, `input-2.txt` and so on, read as files named `input-N.gram`; `part`
takes one input, so several files make one directory. A success is compared byte for byte with
`composed.txt`, which for `part` is each file of the layout under a `== name` line.
"""

from __future__ import annotations

from . import expect
from .case import Case, Kind


def run_compose(case: Case) -> str | None:
    allowed = {"files"} if case.kind is Kind.PART else set()
    unknown = set(case.settings) - allowed
    if unknown:
        return f"unknown setting for a sum, merge or part case: {sorted(unknown)}"
    from relate_gram import InputFile, Source, merge, part, sum

    inputs = []
    n = 1
    while (path := case.dir / f"input-{n}.txt").exists():
        inputs.append(InputFile(f"input-{n}.gram", path.read_bytes()))
        n += 1
    if case.kind is Kind.PART:
        done = part(Source(inputs), case.settings.get("files", 4096))
    else:
        done = (sum if case.kind is Kind.SUM else merge)(inputs)
    got = done.text
    if done.layout is not None:
        got = f"== root.gram\n{done.layout.root}" + "".join(f"== {name}\n{text}" for name, text in done.layout.files)
    diags = [d.diagnostic for d in done.diagnostics]
    errors, warnings = expect.split(diags)
    problems = []
    for label, want, have in (("Error", case.errors(), errors), ("Warning", case.warnings(), warnings)):
        failed = expect.compare_diagnostics(label, want, have)
        if failed:
            problems.append(failed)
    composed = case.dir / "composed.txt"
    if composed.exists():
        if got is None:
            problems.append("nothing was made, and the case expects a result")
        elif composed.read_bytes() != got.encode("utf-8"):
            problems.append(f"the result differs from composed.txt: {got!r}")
    elif got is not None:
        problems.append("the case expects a refusal")
    return "; ".join(problems) or None
