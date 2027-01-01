"""Comments of a gram file, and where each belongs (ADR-021 section 2.7; ports src/comments.rs).

gram-frame's provenance says where every comment and element is written. Each comment is given to
one of the patterns a writer moves (the header record, a node, an arrow), or to a property of one.
`canonical.py` then matches the patterns to the elements, by the byte where each pattern starts.
All offsets are bytes.
"""

from __future__ import annotations

from bisect import bisect_left, bisect_right
from dataclasses import dataclass, field


def absorb(into: list[str], other: list[str]) -> None:
    """Add the comments of `other` to `into`, an identical comment once."""
    had = list(into)
    for note in other:
        if into.count(note) < max(had.count(note), other.count(note)):
            into.append(note)


@dataclass
class Pattern:
    start: int
    statement: int
    #: The row of the relationship this arrow writes again.
    restates: "int | None" = None


@dataclass
class Scan:
    patterns: list[Pattern] = field(default_factory=list)
    #: `(kind, pattern index or None, key or None, text)`; the kinds are "element", "property",
    #: "before", "after" and "tail".
    comments: list = field(default_factory=list)


def _trimmed(comment: str) -> str:
    """A comment's text as it is written again: line ends are a newline, no line ends in a blank."""
    return "\n".join(line.rstrip(" \t\r") for line in comment.split("\n"))


def _patterns(provenance) -> "list[tuple[int, int, int, int | None]]":
    """The patterns of a document as `(start, end, statement, restates)`, in source order."""
    rows = provenance.rows
    nodes: set = set()
    arrows: list = []
    # A relationship written again is listed as a whole hop: its arrow lies between the nodes.
    restated: list = []
    for h, row in enumerate(rows[1:], 1):
        if row.spelling == "arrow":
            if row.arrow is not None:
                arrows.append((tuple(row.arrow.span), None))
            restated += [(tuple(m), h) for m in row.mentions if tuple(m) != tuple(row.span)]
        elif row.spelling in ("node", "bare-reference") and row.mentions:
            nodes.update(tuple(m) for m in row.mentions)
        # A "path" row spans a whole chain, whose nodes and arrows have rows of their own.
        elif row.spelling in ("node", "bare-reference"):
            nodes.add(tuple(row.span))
    ordered = sorted(nodes)
    for (start, end), row in restated:
        inside = []
        for node in ordered[bisect_left(ordered, (start,)) :]:
            if node[1] > end:
                break
            inside.append(node)
        arrows += [((left[1], right[0]), row) for left, right in zip(inside, inside[1:])]
    header = rows[0].record_span if rows else None
    every = [(tuple(header), False, None)] if header is not None else []
    every += [(r, False, None) for r in ordered] + [(r, True, row) for r, row in arrows]
    every.sort(key=lambda p: p[0][0])
    # A node after an arrow, and an arrow after a node, continue the statement.
    out, statement, after_arrow = [], 0, False
    for (start, end), arrow, restates in every:
        if not arrow and not after_arrow:
            statement += 1
        after_arrow = arrow
        out.append((start, end, statement, restates))
    return out


def _property_of(code: bytes, pattern: tuple, entries: list, at: int, own_line: bool) -> "str | None":
    """The property a comment inside `pattern` belongs to, or none when it belongs to the element.
    `entries` are `(start, end, key)`, from the key to the end of the value."""
    if not entries:
        return None
    # Only commas and blanks separate the record's braces from its entries.
    opened = code.rfind(b"{", pattern[0], entries[0][0])
    closed = code.find(b"}", entries[-1][1], pattern[1])
    if opened < 0 or closed < 0 or at < opened or at > closed:
        return None
    following = bisect_right(entries, at, key=lambda e: e[0])
    before = entries[following - 1] if following else None
    if before is not None and (not own_line or at < before[1]):
        return before[2]
    if own_line and following < len(entries):
        return entries[following][2]
    return None


def scan(data: bytes, provenance) -> Scan:
    """The patterns of `data` and where each of its comments belongs."""
    comments = [tuple(c) for c in provenance.comment_spans]
    result = Scan()
    if not comments:
        return result
    every = _patterns(provenance)
    result.patterns = [Pattern(start, statement, restates) for start, _, statement, restates in every]
    entries = sorted((p.key_span[0], p.value_span[1], p.key) for p in provenance.props)
    # The text with every comment blanked, its line ends kept.
    code = bytearray(data)
    for start, end in comments:
        code[start:end] = bytes(c if c == 0x0A else 0x20 for c in code[start:end])
    code = bytes(code)
    # The end of the last text before the comment and whether a line ends after it, both carried
    # forward so that a long run of comments is read once.
    written, newline, last = 0, False, 0
    for start, end in comments:
        between = len(code[last:start].rstrip())
        if between:
            written = last + between
            newline = b"\n" in data[written:start]
        else:
            newline = newline or b"\n" in data[last:start]
        last = start
        own_line = written == 0 or newline
        # The first pattern that starts after the comment, and the one before it.
        following = bisect_right(every, start, key=lambda p: p[0])
        previous = following - 1 if following else None
        kind, index, key = "tail", None, None
        if previous is not None and start < every[previous][1]:
            low, high = every[previous][0], every[previous][1]
            inside = entries[bisect_left(entries, (low,)) : bisect_left(entries, (high,))]
            key = _property_of(code, every[previous], inside, start, own_line)
            kind, index = ("element" if key is None else "property"), previous
        elif previous is not None and not own_line:
            kind, index = "after", previous
        elif following < len(every):
            kind, index = "before", following
        result.comments.append((kind, index, key, _trimmed(data[start:end].decode("utf-8", "replace"))))
    return result
