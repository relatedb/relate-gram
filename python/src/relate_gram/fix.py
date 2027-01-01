"""Fixing rejected gram files (ports src/fix.rs; ADR-010).

A fix is a set of edits to the source text. Fixes are proposed from a diagnostic and the provenance
of the file (ADR-016 section 2.3), applied in rounds, and verified: the result never has more
errors than the input.
"""

from __future__ import annotations

import bisect
import enum
import re
from dataclasses import dataclass, field

from . import diagnostics as code
from . import fix_frame
from .check import check
from .diagnostics import Diagnostic
from .settings import LoadSettings

#: The most rounds of check, fix and re-check (ADR-010 section 2.3).
MAX_ROUNDS = 10

#: The prefix of a line comment that this tool writes and removes (ADR-010 section 2.7).
MARKER = "// relate-gram:"

_BOM = b"\xef\xbb\xbf"


class Direction(enum.Enum):
    """Which way an undirected or bidirectional arrow points: `RIGHT` keeps the direction from the
    left node to the right node as written."""

    RIGHT = "right"
    LEFT = "left"


class OctalAs(enum.Enum):
    """How to read an octal literal such as `010`."""

    DECIMAL = "decimal"  # `010` is ten
    OCTAL = "octal"  # `010` is eight


@dataclass(frozen=True)
class FixOptions:
    """The decisions only the author can make. A correction that needs one is applied only when it is given."""

    rel_type: str | None = None
    direction: Direction | None = None
    octal: OctalAs | None = None
    #: Write a `// relate-gram:` comment above each line that still has an error (ADR-010 section 2.7).
    #: Earlier markers are always removed first.
    annotate: bool = False


@dataclass(frozen=True)
class Edit:
    """Replace the bytes `start..end` of the input with `replacement`."""

    start: int
    end: int
    replacement: str


@dataclass(frozen=True)
class Fix:
    """A correction for one diagnostic."""

    code: str
    description: str
    edits: tuple[Edit, ...]


@dataclass
class FixResult:
    """The result of `fix`."""

    #: The fixed text (equal to the input if nothing was applied), as bytes.
    text: bytes
    #: Every fix applied, in order.
    applied: list[Fix] = field(default_factory=list)
    #: The diagnostics of the fixed text, with positions in it.
    remaining: list[Diagnostic] = field(default_factory=list)
    #: How many rounds applied something.
    rounds: int = 0
    #: How many earlier `// relate-gram:` markers were removed from the input.
    annotations_removed: int = 0
    #: How many markers were written above lines that still have errors.
    annotations_added: int = 0

    def has_errors(self) -> bool:
        return any(d.is_error() for d in self.remaining)


class FixFailure(Exception):
    """The result would have more errors than the input, so nothing is offered."""

    def __init__(self, before: int, after: int) -> None:
        super().__init__(
            f"the fixes would leave {after} error(s) where the file had {before}; nothing was changed"
        )
        self.before = before
        self.after = after


def needs(diagnostic_code: str) -> str | None:
    """The option that would make a fix possible for `diagnostic_code`, as shown to the user."""
    if diagnostic_code == code.REL_NO_TYPE:
        return "--rel-type NAME"
    if diagnostic_code in (code.REL_UNDIRECTED, code.REL_BIDIRECTIONAL):
        return "--direction right|left"
    if diagnostic_code == code.VALUE_OCTAL:
        return "--octal decimal|octal"
    return None


def _errors_of(diags: list[Diagnostic]) -> int:
    return sum(1 for d in diags if d.is_error())


def _apply(text: bytes, edits: list[tuple[int, Edit]]) -> tuple[bytes, list[int]]:
    """Apply `edits` to `text`. Edits are taken in order of position; one that overlaps an earlier one
    is skipped. Returns the new text and the input index of each edit applied."""
    ordered = sorted(edits, key=lambda x: (x[1].start, x[1].end))
    kept: list[tuple[int, Edit]] = []
    last_end = 0
    for item in ordered:
        if item[1].start >= last_end and item[1].end <= len(text):
            last_end = item[1].end
            kept.append(item)
    out = bytearray()
    at = 0
    for _, e in kept:
        out += text[at : e.start]
        out += e.replacement.encode("utf-8")
        at = e.end
    out += text[at:]
    return bytes(out), [i for i, _ in kept]


def fix(
    source: "bytes | str",
    options: FixOptions | None = None,
    settings: LoadSettings | None = None,
) -> FixResult:
    """Fix `source` as far as the options allow (ADR-010 sections 2.3 and 2.4).

    Raises `FixFailure` if the result would have more errors than the input.
    """
    options = options or FixOptions()
    settings = settings or LoadSettings()
    data = source.encode("utf-8") if isinstance(source, str) else bytes(source)
    stripped, removed = strip_annotations(data)
    before = _errors_of(check(stripped, settings).diagnostics)
    text = stripped
    applied: list[Fix] = []
    rounds = 0
    for _ in range(MAX_ROUNDS):
        # A file with a syntax error is not fixed: its other errors are not known yet.
        read = fix_frame.parse(text)
        if read is None:
            break
        found = check(text, settings).diagnostics
        fixes = [f for f in (_propose(read, d, options) for d in found if d.is_error()) if f is not None]
        if not fixes:
            break
        # One edit list across the fixes, remembering which fix each edit belongs to.
        edits = [(i, e) for i, f in enumerate(fixes) for e in f.edits]
        new_text, used = _apply(text, edits)
        counts = [0] * len(fixes)
        for i in used:
            counts[i] += 1
        done = [f for i, f in enumerate(fixes) if counts[i] == len(f.edits)]
        if not done or new_text == text:
            break
        text = new_text
        applied.extend(done)
        rounds += 1
    remaining = check(text, settings).diagnostics
    after = _errors_of(remaining)
    if after > before:
        raise FixFailure(before, after)
    added = 0
    if options.annotate:
        result = _annotate(text, remaining)
        if result is not None:
            annotated, n = result
            # Markers are comments, so the errors are the same ones; keep them only if so.
            again = check(annotated, settings).diagnostics
            if _errors_of(again) == after:
                text, remaining, added = annotated, again, n
    return FixResult(text, applied, remaining, rounds, removed, added)


def strip_annotations(text: bytes) -> tuple[bytes, int]:
    """Remove every line that is a `// relate-gram:` marker. Returns the text and how many lines were removed."""
    out = bytearray()
    removed = 0
    for i, line in enumerate(re.findall(rb"[^\n]*\n|[^\n]+", text)):
        body = line[len(_BOM) :] if i == 0 and line.startswith(_BOM) else line
        trimmed = body.lstrip(b" \t")
        if trimmed.startswith(MARKER.encode()):
            if i == 0 and line.startswith(_BOM):
                out += _BOM
            removed += 1
        else:
            out += line
    return bytes(out), removed


def _annotate(text: bytes, diags: list[Diagnostic]) -> tuple[bytes, int] | None:
    """Insert a marker line above the line of each error. A line inside a multi-line string is never
    split: the marker goes above the line where the string starts."""
    errors = [d for d in diags if d.is_error() and d.span is not None]
    if not errors:
        return None
    read = fix_frame.parse(text)
    bom_len = len(_BOM) if text.startswith(_BOM) else 0
    eol = "\r\n" if b"\r\n" in text else "\n"
    # A marker line must not start inside a string that spans lines. A file with a syntax error has
    # none listed, as it is not fixed.
    strings = read.string_spans() if read is not None else []

    def line_start_of(at: int) -> int:
        return text.rfind(b"\n", 0, at) + 1

    inserts: list[tuple[int, int, bytes]] = []
    for order, d in enumerate(errors):
        line_start = line_start_of(min(d.span.start, len(text)))
        # Move up while the line starts inside a multi-line string.
        while True:
            hit = next((s for s in strings if s[0] < line_start < s[1]), None)
            if hit is None:
                break
            line_start = line_start_of(hit[0])
        line_start = max(line_start, bom_len)
        indent = re.match(rb"[ \t]*", text[line_start:]).group(0).decode("latin-1")
        message = d.message.replace("\r", " ").replace("\n", " ")
        line = f"{indent}{MARKER} error[{d.code}]: {message}{eol}".encode("utf-8")
        inserts.append((line_start, order, line))
    inserts.sort(key=lambda x: (x[0], x[1]))
    out = bytearray()
    pos = 0
    for at, _, line in inserts:
        out += text[pos:at]
        out += line
        pos = at
    out += text[pos:]
    return bytes(out), len(inserts)


_INT = re.compile(r"-?[0-9]+\Z")
_HEX = re.compile(r"[0-9a-fA-F]+\Z")
_I64 = (-(2**63), 2**63 - 1)


def _as_decimal(text: str) -> str | None:
    """An integer literal as the text of the same value written as a decimal, if a 64-bit float holds it exactly."""
    if text.startswith("0x"):
        if not _HEX.match(text[2:]):
            return None
        v = int(text[2:], 16)
    elif _INT.match(text):
        v = int(text)
    else:
        return None
    if not _I64[0] <= v <= _I64[1] or not -(2**53) <= v <= 2**53:
        return None
    return f"{v}.0"


def _propose(read: fix_frame.Reading, d: Diagnostic, options: FixOptions) -> Fix | None:
    """Propose a fix for `d`, or None if it has none (or needs an option that was not given)."""
    from .export import name

    span = d.span
    if span is None:
        return None
    source = read.source()

    def piece(start: int, end: int) -> str:
        return source[start:end].decode("utf-8")

    if d.code == code.REL_NO_TYPE:
        if options.rel_type is None:
            return None
        ty = name(options.rel_type)
        hit = read.arrow_at(span)
        if hit is None:
            return None
        row, arrow = hit
        a_start, a_end = arrow.span
        if arrow.brackets is None:
            if arrow.direction == "forward":
                new = f"-[:{ty}]->"
            elif arrow.direction == "backward":
                new = f"<-[:{ty}]-"
            else:
                return None
            edits = [Edit(a_start, a_end, new)]
        elif row.id_span is not None:
            edits = [Edit(row.id_span[1], row.id_span[1], f":{ty}")]
        else:
            at = arrow.brackets[0] + 1
            nxt = source[at : at + 1]
            # Rust reads a missing byte as `]`: no pad.
            pad = "" if (nxt == b"" or nxt in (b" ", b"\t", b"\n", b"\r", b"\x0c", b"]")) else " "
            edits = [Edit(at, at, f":{ty}{pad}")]
        return Fix(d.code, f"insert the relationship type {options.rel_type}", tuple(edits))

    if d.code in (code.REL_UNDIRECTED, code.REL_BIDIRECTIONAL):
        if options.direction is None:
            return None
        hit = read.arrow_at(span)
        if hit is None:
            return None
        start, end = hit[1].span
        text = piece(start, end)
        right = options.direction is Direction.RIGHT
        if d.code == code.REL_UNDIRECTED:
            new = f"{text}>" if right else f"<{text}"
        else:
            if len(text) < 1:
                return None
            new = text[1:] if right else text[:-1]
        return Fix(d.code, "point the arrow right" if right else "point the arrow left", (Edit(start, end, new),))

    if d.code == code.REL_ARROW_FAMILY:
        hit = read.arrow_at(span)
        if hit is None:
            return None
        arrow = hit[1]
        text = piece(*arrow.span)

        def thin(s: str) -> str:
            return s.replace("=", "-").replace("~", "-")

        if arrow.brackets is None:
            new = thin(text)
        else:
            rel_open = len(source[arrow.span[0] : arrow.brackets[0]].decode("utf-8"))
            rel_close = len(source[arrow.span[0] : arrow.brackets[1]].decode("utf-8"))
            new = thin(text[:rel_open]) + text[rel_open:rel_close] + thin(text[rel_close:])
        return Fix(d.code, "write a thin arrow", (Edit(arrow.span[0], arrow.span[1], new),))

    if d.code == code.CONSTRUCT_DOUBLE_COLON:
        return Fix(d.code, "write a single colon", (Edit(span.start, span.end, ":"),))

    if d.code == code.VALUE_OCTAL:
        if options.octal is None:
            return None
        text = piece(span.start, span.end)
        if not re.fullmatch(r"[+-]?[0-9]+", text):
            return None
        try:
            v = int(text) if options.octal is OctalAs.DECIMAL else int(text, 8)
        except ValueError:
            return None
        if not _I64[0] <= v <= _I64[1]:
            return None
        return Fix(d.code, f"write the octal literal {text} as {v}", (Edit(span.start, span.end, str(v)),))

    if d.code == code.VALUE_ARRAY_MIXED:
        items = read.array_at(span)
        if items is None:
            return None
        edits = []
        saw_decimal = False
        for el in items:
            if el.node_kind == "decimal":
                saw_decimal = True
            elif el.node_kind in ("integer", "hexadecimal"):
                new = _as_decimal(piece(*el.span))
                if new is None:
                    return None
                edits.append(Edit(el.span[0], el.span[1], new))
            else:
                return None
        if not saw_decimal or not edits:
            return None
        return Fix(d.code, "write the integers of the array as decimals", tuple(edits))

    if d.code in (code.VALUE_STRING_UNQUOTED, code.VALUE_STRING_BACKTICKED):
        literals = read.literals()  # in source order
        at = bisect.bisect_left(literals, span.start, key=lambda x: x[0][0])
        if at < len(literals) and literals[at][0][0] == span.start:
            (start, end), quoted = literals[at]
            return Fix(d.code, "quote the string", (Edit(start, end, quoted),))

    return None
