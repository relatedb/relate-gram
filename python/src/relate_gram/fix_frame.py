"""What the fixer reads of a gram file: gram-frame provenance (ports src/fix_frame.rs; ADR-016 section 2.3).

The input is lowered once; the fixer asks for the arrow around a diagnostic, the strings to
respell, the elements of an array, and the span of every multi-line string. Spans are byte offsets
and count a leading byte order mark, as a diagnostic's do. A file with a syntax error is not
returned: nothing is fixed in a malformed file.
"""

from __future__ import annotations

import bisect

import gram_frame
from gram_value import StringValue

from .diagnostics import Span
from .export import string_literal

Range = "tuple[int, int]"


class Reading:
    """A lowered, error-free gram file."""

    def __init__(self, data: bytes, provenance) -> None:
        self._data = data
        self._prov = provenance
        # The arrow token of each relationship row, by start: arrows do not overlap.
        arrows = sorted(
            ((tuple(r.arrow.span), i) for i, r in enumerate(provenance.rows) if r.arrow is not None),
            key=lambda x: x[0][0],
        )
        self._arrows = _Sorted(arrows)
        self._literals: list | None = None
        self._arrays: _Sorted | None = None

    def source(self) -> bytes:
        """The text, with any byte order mark."""
        return self._data

    def string_spans(self) -> list[tuple[int, int]]:
        """The span of every multi-line string, wherever it is written."""
        return [tuple(s) for s in self._prov.string_spans]

    def arrow_at(self, span: Span):
        """The relationship row, and its arrow, around a diagnostic's span."""
        i = self._arrows.find(span)
        if i is None:
            return None
        row = self._prov.rows[i]
        return (row, row.arrow) if row.arrow is not None else None

    def literals(self) -> list:
        """The string literals the data profile does not accept, with their quoted spellings."""
        if self._literals is None:
            self._literals = literals(self._data, self._prov)
        return self._literals

    def array_at(self, span: Span):
        """The scalar elements of the array around a diagnostic's span."""
        if self._arrays is None:
            found: list = []
            for p in self._prov.props:
                if p.value_node_kind == "array":
                    found.append((tuple(p.value_span), p.array_items))
                for e in p.map_entries:
                    if e.value_node_kind == "array":
                        found.append((tuple(e.value_span), e.array_items))
            found.sort(key=lambda x: x[0][0])
            self._arrays = _Sorted(found)
        return self._arrays.find(span)


class _Sorted:
    """Entries `(range, value)` by start, not overlapping; finds the one whose range holds a span."""

    def __init__(self, entries: list) -> None:
        self._entries = entries
        self._starts = [r[0] for r, _ in entries]

    def find(self, span: Span):
        after = bisect.bisect_right(self._starts, span.start)
        if after == 0:
            return None
        (start, end), value = self._entries[after - 1]
        return value if start <= span.start and span.end <= end else None


def parse(data: "bytes | str") -> Reading | None:
    """Lower `data`, or None if it is not valid UTF-8 or has a syntax error."""
    raw = data.encode("utf-8") if isinstance(data, str) else bytes(data)
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        return None
    _, diagnostics, provenance = gram_frame.lower_with_provenance(text)
    if any(d.code in ("syntax-error", "missing-token") for d in diagnostics):
        return None
    return Reading(raw, provenance)


def literals(data: bytes, provenance) -> "list[tuple[tuple[int, int], str]]":
    """Every literal of `data` that is a string the data profile does not accept, with its quoted
    spelling, in source order."""
    found: dict = {}

    def add(kind: str, span) -> None:
        start, end = span
        written = data[start:end].decode("utf-8", "replace")
        content = None
        if kind == "symbol":
            content = written
        elif kind == "string_literal" and written.startswith("`"):
            content = _content_of(written)
        if content is not None:
            found.setdefault(start, ((start, end), string_literal(content)))

    for p in provenance.props:
        if p.value_node_kind == "array":
            for item in p.array_items:
                add(item.node_kind, item.span)
        else:
            add(p.value_node_kind, p.value_span)
    return [found[start] for start in sorted(found)]


def _content_of(literal: str) -> "str | None":
    """The string a literal stands for, as the reader reads it."""
    rows, _ = gram_frame.lower(f"(x {{v: {literal}}})")
    for row in rows:
        v = dict(row[2].entries).get("v")
        if isinstance(v, StringValue):
            return v.value
    return None
