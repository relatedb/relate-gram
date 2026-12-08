"""A lexical scan of gram text for what the gram-frame binding does not return (gram-data/gram-frame#21).

This is NOT a reader of gram: the text has already been read by `gram_frame.lower` and has no syntax
error when the scan runs (ADR-017 section 2.3). The scan only finds, outside strings and comments, a few
tokens whose existence the frame rows do not show, and where they are:

- arrows between two nodes: the form (thin, fat or wavy; which heads), whether a record `{...}` is
  written in the brackets, the identifier in the brackets, and the identifiers of the nodes on each side;
- subject patterns `[...]` and annotations `@...` (outermost only);
- a double colon `::` in a header, label or record;
- an octal literal `010` in a record (gram-value reads it as the integer 8);
- every node mention `(id ...)`, with whether it carries labels or a record;
- the leading record of the file.

Offsets are UTF-8 byte offsets into the text given (a byte order mark counts), as gram-frame's are.
When gram-frame returns provenance this module and every use of it in profile.py go away
(`profile.USE_SOURCE_SCAN`).
"""

from __future__ import annotations

from dataclasses import dataclass, field

_WS = b" \t\r\n\f\v"
_QUOTES = b"\"'`"
_STOP = b" \t\r\n\f\v()[]{}:|,\"'`"
_HEAD = b"<-=~"
_TAIL = b"-=~>"
_SYMBOL = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.@-"

CONSTRUCT_SUBJECT_PATTERN = "construct.subject-pattern"
CONSTRUCT_ANNOTATION = "construct.annotation"


@dataclass
class Entry:
    """One `key: value` of a record: the key's range and the value's range, and an array's item ranges."""

    key: str
    key_start: int
    key_end: int
    value_start: int
    value_end: int
    items: list[tuple[int, int]] = field(default_factory=list)


@dataclass
class Mention:
    """A node written `(id ...)`. `start` is the `(`, `end` is after the `)`."""

    id: str | None
    start: int
    end: int
    #: Labels (a `:`) or a record are written: Relate's notion of a definition.
    has_content: bool
    has_record: bool
    id_span: tuple[int, int] | None = None
    entries: dict[str, Entry] | None = None


@dataclass
class Arrow:
    """One hop's arrow, from the first character of its head to the last of its tail."""

    start: int
    end: int
    family: str  # "single", "fat" or "wavy"
    left: bool  # a head points at the node written before it
    right: bool  # a head points at the node written after it
    has_record: bool
    id: str | None
    id_span: tuple[int, int] | None
    left_id: str | None
    right_id: str | None
    entries: dict[str, Entry] | None = None


@dataclass
class Construct:
    start: int
    end: int
    code: str


@dataclass
class Scan:
    mentions: list[Mention] = field(default_factory=list)
    arrows: list[Arrow] = field(default_factory=list)
    constructs: list[Construct] = field(default_factory=list)
    dcolons: list[tuple[int, int]] = field(default_factory=list)
    octals: list[tuple[int, int]] = field(default_factory=list)
    #: The file's leading record, when the file starts with one.
    header: tuple[int, int] | None = None
    header_entries: dict[str, Entry] | None = None


class _Scanner:
    def __init__(self, b: bytes, start: int) -> None:
        self.b = b
        self.n = len(b)
        self.out = Scan()
        self.collect = True
        self.start = start

    # --- trivia and strings -------------------------------------------------------------------

    def trivia(self, i: int) -> int:
        b, n = self.b, self.n
        while i < n:
            c = b[i]
            if c in _WS:
                i += 1
            elif b.startswith(b"//", i):
                j = b.find(b"\n", i)
                i = n if j < 0 else j + 1
            elif b.startswith(b"/*", i):
                j = b.find(b"*/", i + 2)
                i = n if j < 0 else j + 2
            else:
                break
        return i

    def quoted(self, i: int) -> int:
        """`i` is at an opening quote; the index after the closing one."""
        b, n = self.b, self.n
        q = b[i]
        i += 1
        while i < n and b[i] != q:
            i += 2 if b[i] == 0x5C else 1
        return min(i + 1, n)

    def identifier(self, i: int) -> tuple[str | None, int, int]:
        """The identifier at `i` (after trivia): its decoded text and its source range."""
        b, n = self.b, self.n
        i = self.trivia(i)
        if i >= n:
            return None, i, i
        if b[i] == 0x60:  # a backtick-quoted identifier
            j = i + 1
            out = bytearray()
            while j < n and b[j] != 0x60:
                if b[j] == 0x5C and j + 1 < n:
                    out.append(b[j + 1])
                    j += 2
                else:
                    out.append(b[j])
                    j += 1
            return out.decode("utf-8", "replace"), i, min(j + 1, n)
        j = i
        while j < n and b[j] not in _STOP:
            j += 1
        if j > i:
            return b[i:j].decode("utf-8", "replace"), i, j
        return None, i, i

    # --- records, nodes, arrows ---------------------------------------------------------------

    def _octal_at(self, i: int) -> int | None:
        """If an octal literal starts at `i` (a `0` before more digits, in value position), its end."""
        b, n = self.b, self.n
        j = i + 1
        if j >= n or not (0x30 <= b[j] <= 0x39):
            return None
        while j < n and 0x30 <= b[j] <= 0x39:
            j += 1
        if j < n and (b[j] in _SYMBOL[:-1] or b[j] == 0x2E):  # 010.5, 0123abc
            return None
        k = i - 1
        if k >= 0 and b[k] == 0x2D:  # a sign
            k -= 1
        if k >= 0 and b[k] in _SYMBOL:
            return None
        while k >= 0 and b[k] in _WS:
            k -= 1
        if k < 0 or b[k] not in b":,[":
            return None
        m = j
        while m < n and b[m] in _WS:
            m += 1
        if m < n and b[m] == 0x3A:  # a key, not a value
            return None
        return j

    def record(self, i: int) -> int:
        """`i` is at `{`: the index after the matching `}`. Finds `::` and octal literals."""
        b, n = self.b, self.n
        depth = 0
        while i < n:
            c = b[i]
            if c in _QUOTES:
                i = self.quoted(i)
                continue
            if c == 0x2F and b.startswith((b"//", b"/*"), i):
                i = self.trivia(i)
                continue
            if c == 0x7B:
                depth += 1
            elif c == 0x7D:
                depth -= 1
                if depth == 0:
                    return i + 1
            elif c == 0x3A and i + 1 < n and b[i + 1] == 0x3A:
                if self.collect:
                    self.out.dcolons.append((i, i + 2))
                i += 2
                continue
            elif c == 0x30:
                end = self._octal_at(i)
                if end is not None:
                    if self.collect:
                        start = i - 1 if i > 0 and b[i - 1] == 0x2D else i
                        self.out.octals.append((start, end))
                    i = end
                    continue
            i += 1
        return n

    def entries(self, i: int, end: int) -> dict[str, Entry]:
        """The `key: value` entries of the record at `i` (a `{`) that ends at `end`, by key."""
        b = self.b
        out: dict[str, Entry] = {}
        last = end - 1  # the closing `}`
        i += 1
        while True:
            i = self.trivia(i)
            if i >= last:
                break
            if b[i] == 0x2C:
                i += 1
                continue
            ks = i
            if b[i] in _QUOTES:
                ke = self.quoted(i)
                key = b[ks + 1 : ke - 1].replace(b"\\", b"").decode("utf-8", "replace")
            else:
                j = i
                while j < last and b[j] not in _STOP:
                    j += 1
                ke = j
                key = b[ks:ke].decode("utf-8", "replace")
                if ke == ks:
                    i += 1
                    continue
            i = self.trivia(ke)
            if i < last and b[i] == 0x3A:
                i += 1
                if i < last and b[i] == 0x3A:
                    i += 1
            else:
                continue
            i = self.trivia(i)
            vs = i
            depth = 0
            j = i
            while j < last:
                c = b[j]
                if c in _QUOTES:
                    j = self.quoted(j)
                    continue
                if c in b"([{":
                    depth += 1
                elif c in b")]}":
                    depth -= 1
                elif c == 0x2C and depth == 0:
                    break
                j += 1
            ve = j
            while ve > vs and b[ve - 1] in _WS:
                ve -= 1
            items: list[tuple[int, int]] = []
            if vs < ve and b[vs] == 0x5B:
                items = self.items(vs + 1, ve - 1)
            out.setdefault(key, Entry(key, ks, ke, vs, ve, items))
            i = j
        return out

    def items(self, i: int, end: int) -> list[tuple[int, int]]:
        """The element ranges of an array whose brackets enclose `i` to `end`."""
        b = self.b
        out: list[tuple[int, int]] = []
        while True:
            i = self.trivia(i)
            if i >= end:
                break
            s = i
            depth = 0
            while i < end:
                c = b[i]
                if c in _QUOTES:
                    i = self.quoted(i)
                    continue
                if c in b"([{":
                    depth += 1
                elif c in b")]}":
                    depth -= 1
                elif c == 0x2C and depth == 0:
                    break
                i += 1
            e = i
            while e > s and b[e - 1] in _WS:
                e -= 1
            if e > s:
                out.append((s, e))
            i += 1
        return out

    def balanced(self, i: int) -> int:
        """`i` is at `(`, `[` or `{`: the index after the matching closer of any nesting."""
        b, n = self.b, self.n
        saved, self.collect = self.collect, False
        depth = 0
        try:
            while i < n:
                c = b[i]
                if c in _QUOTES:
                    i = self.quoted(i)
                    continue
                if c == 0x2F and b.startswith((b"//", b"/*"), i):
                    i = self.trivia(i)
                    continue
                if c in b"([{":
                    depth += 1
                elif c in b")]}":
                    depth -= 1
                    if depth == 0:
                        return i + 1
                i += 1
            return n
        finally:
            self.collect = saved

    def node(self, i: int) -> tuple[int, Mention]:
        """`i` is at `(`: scan the node; the index after its `)` and the mention."""
        b, n = self.b, self.n
        start = i
        node_id, id_s, j = self.identifier(i + 1)
        id_span = (id_s, j) if node_id is not None else None
        i = j if node_id is not None else self.trivia(i + 1)
        content = record = False
        entries: dict[str, Entry] | None = None
        while i < n and b[i] != 0x29:
            c = b[i]
            if c in _QUOTES:
                content = True
                i = self.quoted(i)
            elif c == 0x2F and b.startswith((b"//", b"/*"), i):
                i = self.trivia(i)
            elif c == 0x7B:
                content = record = True
                e = self.record(i)
                if self.collect and entries is None:
                    entries = self.entries(i, e)
                i = e
            elif c == 0x3A:
                content = True
                if i + 1 < n and b[i + 1] == 0x3A:
                    if self.collect:
                        self.out.dcolons.append((i, i + 2))
                    i += 2
                else:
                    i += 1
            else:
                i += 1
        end = min(i + 1, n)
        m = Mention(node_id, start, end, content, record, id_span, entries)
        if self.collect:
            self.out.mentions.append(m)
        return end, m

    def arrow(self, i: int, left_id: str | None) -> tuple[int, Arrow]:
        """`i` is at the first character of an arrow after a node."""
        b, n = self.b, self.n
        start = i
        while i < n and b[i] in _HEAD:
            i += 1
        head = b[start:i]
        tail = b""
        has_record = False
        arrow_id: str | None = None
        id_span: tuple[int, int] | None = None
        entries: dict[str, Entry] | None = None
        if i < n and b[i] == 0x5B:
            aid, s, e = self.identifier(i + 1)
            if aid is not None:
                arrow_id, id_span = aid, (s, e)
                k = e
            else:
                k = i + 1
            while k < n and b[k] != 0x5D:
                c = b[k]
                if c in _QUOTES:
                    k = self.quoted(k)
                elif c == 0x2F and b.startswith((b"//", b"/*"), k):
                    k = self.trivia(k)
                elif c == 0x7B:
                    has_record = True
                    e = self.record(k)
                    if self.collect and entries is None:
                        entries = self.entries(k, e)
                    k = e
                elif c == 0x3A and k + 1 < n and b[k + 1] == 0x3A:
                    if self.collect:
                        self.out.dcolons.append((k, k + 2))
                    k += 2
                else:
                    k += 1
            i = min(k + 1, n)
            ts = i
            while i < n and b[i] in _TAIL:
                i += 1
            tail = b[ts:i]
        else:
            ts = i
            while i < n and b[i] in _TAIL:
                i += 1
            tail = b[ts:i]
        both = head + tail
        family = "fat" if b"=" in both else "wavy" if b"~" in both else "single"
        a = Arrow(
            start,
            i,
            family,
            head.startswith(b"<"),
            tail.endswith(b">"),
            has_record,
            arrow_id,
            id_span,
            left_id,
            None,
            entries,
        )
        return i, a

    def chain(self, i: int) -> int:
        """`i` is at `(`: a node and any `arrow node` hops after it."""
        b, n = self.b, self.n
        i, m = self.node(i)
        while True:
            j = self.trivia(i)
            if j < n and b[j] in _HEAD:
                j2, a = self.arrow(j, m.id)
                k = self.trivia(j2)
                if k < n and b[k] == 0x28:
                    i, m = self.node(k)
                    a.right_id = m.id
                    if self.collect:
                        self.out.arrows.append(a)
                    continue
                if self.collect:
                    self.out.arrows.append(a)
                return j2
            return i

    # --- the top level ------------------------------------------------------------------------

    def annotation(self, i: int) -> int:
        start = i
        b, n = self.b, self.n
        saved, self.collect = self.collect, False
        try:
            while i < n and b[i] == 0x40:
                i += 1
                while i < n and b[i] in _SYMBOL:
                    i += 1
                if i < n and b[i] == 0x28:
                    i = self.balanced(i)
                i = self.trivia(i)
            if i < n and b[i] == 0x28:
                i = self.chain(i)
            elif i < n and b[i] == 0x5B:
                i = self.balanced(i)
        finally:
            self.collect = saved
        if self.collect:
            self.out.constructs.append(Construct(start, i, CONSTRUCT_ANNOTATION))
        return i

    def walk(self) -> Scan:
        b, n = self.b, self.n
        i = self.start
        first = True
        while True:
            i = self.trivia(i)
            if i >= n:
                break
            c = b[i]
            if c == 0x7B:
                e = self.record(i)
                if first:
                    self.out.header = (i, e)
                    self.out.header_entries = self.entries(i, e)
                i = e
            elif c == 0x28:
                i = self.chain(i)
            elif c == 0x5B:
                e = self.balanced(i)
                self.out.constructs.append(Construct(i, e, CONSTRUCT_SUBJECT_PATTERN))
                i = e
            elif c == 0x40:
                i = self.annotation(i)
            elif c in _QUOTES:
                i = self.quoted(i)
            else:
                i += 1
            first = False
        return self.out


BOM = b"\xef\xbb\xbf"


def scan(data: bytes) -> Scan:
    """Scan the UTF-8 bytes of a file that gram-frame read without a syntax error."""
    start = len(BOM) if data.startswith(BOM) else 0
    try:
        return _Scanner(data, start).walk()
    except Exception:  # a scan that fails must never break a check: report nothing from it
        return Scan()
