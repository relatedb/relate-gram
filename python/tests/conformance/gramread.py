"""Reading a case file, a vocabulary or an `expected.gram` through gram-frame (ADR-016 section 2.5).

Port of tests/conformance/gramread.rs. The Python binding of gram-frame returns rows only (no spans,
no provenance; SPIKE-009, research item 6), so the top-level patterns are rebuilt from the rows'
order and membership:

- rows come in the order an element is first written, an outer pattern before the members it
  defines inline, so a member whose row follows its parent's was written inline in that parent,
  and a member whose row precedes its parent's was defined earlier and is a reference here;
- a row is a top-level pattern when it is not a member of any row, or when it was defined before the
  first row that holds it.

Limits, until gram-data/gram-frame#21 lands: a header written as `{}` cannot be told from none; a bare
repeated mention of an identifier at top level is not a pattern of its own (so a duplicate
definition without content is not seen here); gram-frame's own `duplicate-definition` error covers
a duplicate with content.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import gram_frame
import gram_value as gv


class CaseFileError(ValueError):
    """A case file that cannot be read, or that breaks the rules for case files."""


@dataclass
class Subject:
    """What the author wrote for one element: identifier ("" when anonymous), labels and record."""

    identity: str
    labels: frozenset[str]
    properties: gv.MapValue


@dataclass
class Pat:
    """A subject and the elements written inside it."""

    value: Subject
    elements: list["Pat"] = field(default_factory=list)


def props_dict(m: gv.MapValue) -> dict[str, gv.Value]:
    return {k: v for k, v in m.entries}


def _message(code: str, line: int, column: int) -> str:
    if code == "syntax-error":
        return f"syntax error at {line}:{column}"
    return f"{code} at {line}:{column}"


_EMPTY = gv.MapValue(entries=())


def _build(rows, h: int, parent: int | None) -> Pat:
    rid, labels, props, members = rows[h]
    if parent is not None and h < parent:
        # defined earlier: a reference, the identifier alone
        return Pat(Subject(rid or "", frozenset(), _EMPTY), [])
    return Pat(
        Subject(rid or "", frozenset(labels), props),
        [_build(rows, m, h) for m in members],
    )


def parse_gram_with_header(text: str) -> tuple[gv.MapValue | None, list[Pat]]:
    """The header record (`None` when it is empty or absent) and the top-level patterns, in order.

    A syntax error or another error of gram-frame raises `CaseFileError`.
    """
    rows, diagnostics = gram_frame.lower(text)
    errors = sorted((d for d in diagnostics if d[1] == "error"), key=lambda d: d[2])
    if errors:
        d = errors[0]
        raise CaseFileError(_message(d[0], d[4], d[5]))
    header = rows[0][2] if rows[0][2].entries else None
    first_parent: dict[int, int] = {}
    for p in range(len(rows)):
        for m in rows[p][3]:
            first_parent.setdefault(m, p)
    patterns = [
        _build(rows, h, None)
        for h in range(1, len(rows))
        if h not in first_parent or first_parent[h] > h
    ]
    return header, patterns
