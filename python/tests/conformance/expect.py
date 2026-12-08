"""Matching what the package reported against what a case expects (ADR-015 section 2.4; port of expect.rs).

Diagnostics exhaustively by code and position, counts over the keys listed. Message wording and
related positions are not compared.
"""

from __future__ import annotations

from .case import Diag


def describe(d: Diag) -> str:
    if d.position is not None:
        l, c, o = d.position
        return f"{d.code} at {l}:{c} (offset {o})"
    return f"{d.code} (no position)"


def split(ds) -> tuple[list[Diag], list[Diag]]:
    """Split the package's diagnostics into errors and warnings as expectations."""
    errors, warnings = [], []
    for d in ds:
        pos = (d.span.line, d.span.column, d.span.start) if d.span is not None else None
        (errors if d.severity == "error" else warnings).append(Diag(d.code, pos))
    return errors, warnings


def compare_diagnostics(what: str, expected: list[Diag], got: list[Diag]) -> str | None:
    """None when equal exhaustively and in any order; else the message. `what` labels the message."""
    missing = list(expected)
    unexpected: list[Diag] = []
    for g in got:
        if g in missing:
            missing.remove(g)
        else:
            unexpected.append(g)
    if not missing and not unexpected:
        return None
    lines = []
    i = 0
    while i < len(missing):
        j = next((j for j, u in enumerate(unexpected) if u.code == missing[i].code), None)
        if j is None:
            i += 1
            continue
        m, u = missing.pop(i), unexpected.pop(j)
        if m.position is not None and u.position is not None:
            diffs = [
                name for name, a, b in zip(("line", "column", "offset"), m.position, u.position) if a != b
            ]
            part = " and ".join(diffs)
        else:
            part = "position"
        lines.append(f"{what} {m.code}: the {part} differs; expected {describe(m)}, got {describe(u)}")
    lines += [f"{what} missing: expected {describe(m)}" for m in missing]
    lines += [f"{what} unexpected: got {describe(u)}" for u in unexpected]
    return "; ".join(lines)


_COUNT_FIELDS = {
    "nodesCreated": "nodes_created",
    "nodesUpdated": "nodes_updated",
    "relationshipsCreated": "relationships_created",
    "relationshipsUpdated": "relationships_updated",
    "elementsWithoutIdentifier": "elements_without_identifier",
    "referenceOnlyNodes": "reference_only_nodes",
    "tagsDropped": "tags_dropped",
}


def compare_counts(expected: dict[str, int], got, total: int | None) -> str | None:
    """Compare a `Counts` node with the load's counts, over the keys the node lists. `total` is the
    number of errors found before the cap, known only for a failed load. `got` is None for a failed
    load, whose counts are all zero."""
    bad = []
    for k, want in expected.items():
        if k == "total":
            have = total
        elif k in _COUNT_FIELDS:
            have = 0 if got is None else getattr(got, _COUNT_FIELDS[k])
        else:
            have = None
        if have is None:
            bad.append(f"Counts {k}: no value to compare")
        elif have != want:
            bad.append(f"Counts {k}: expected {want}, got {have}")
    return "; ".join(bad) if bad else None
