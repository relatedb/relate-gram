"""Reading gram bytes through gram-frame (ports src/read.rs; ADR-016 section 2.1).

Input handling that is not gram stays here: the input must be valid UTF-8 (a bad byte is an error at its
position), and a file with a syntax error or a missing token reports those diagnostics and nothing else,
so no value is read from a malformed tree (ADR-007 section 2.2, ADR-016 section 2.2). A clean file is
lowered to a frame and the Relate profile applied.
"""

from __future__ import annotations

import gram_frame

from . import diagnostics as code
from .diagnostics import Diagnostic, LineIndex
from .profile import LoadPlan, Source, build
from .settings import LoadSettings

BOM = b"\xef\xbb\xbf"


class Malformed(Exception):
    """A file that could not be read: up to the cap of diagnostics, with the total found."""

    def __init__(self, diagnostics: list[Diagnostic], total: int) -> None:
        super().__init__(f"{total} syntax or encoding error(s)")
        self.diagnostics = diagnostics
        self.total = total


def read(source: "bytes | str", settings: LoadSettings | None = None) -> LoadPlan:
    """Read gram text and apply the profile. Raises `Malformed` for bad UTF-8 or a syntax error."""
    settings = settings or LoadSettings()
    data = source.encode("utf-8") if isinstance(source, str) else bytes(source)
    base = len(BOM) if data.startswith(BOM) else 0
    index = LineIndex(data[base:], base)
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as e:
        at = max(e.start - base, 0)
        length = max(e.end - e.start, 1)
        raise Malformed(
            [Diagnostic.error(code.INPUT_ENCODING, index.span(at, at + length), "the input is not valid UTF-8")],
            1,
        ) from None

    rows, fdiags, provenance = gram_frame.lower_with_provenance(text)
    syntax: list[Diagnostic] = []
    for d in fdiags:
        fcode, start, end = d.code, d.start, d.end
        span = index.span(max(start - base, 0), max(end - base, 0))
        if fcode == "syntax-error":
            syntax.append(Diagnostic.error(code.PARSE_ERROR, span, "syntax error"))
        elif fcode == "missing-token":
            syntax.append(Diagnostic.error(code.PARSE_MISSING, span, "expected a token that is missing"))
    if syntax:
        syntax.sort(key=lambda d: d.span.start if d.span is not None else float("inf"))
        total = len(syntax)
        # A failure keeps one diagnostic whatever the cap: callers read an empty list as success.
        raise Malformed(syntax[: max(settings.max_diagnostics, 1)], total)

    return build(rows, fdiags, provenance, Source(data), settings)
