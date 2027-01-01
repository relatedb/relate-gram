"""The Relate profile over the frame returned by `gram_frame.lower_with_provenance` (ports src/profile.rs).

THE LOAD PLAN (what load.py consumes; the shape of the Rust `LoadPlan`)
-----------------------------------------------------------------------

`build(frame_rows, frame_diagnostics, provenance, source, settings) -> LoadPlan`

    LoadPlan
        nodes: list[PlannedNode]       in order of first appearance
        rels: list[PlannedRel]         in source order
        diagnostics: list[Diagnostic]  errors and warnings, sorted by span start (no span last)
        has_errors() -> bool           True when any diagnostic is an error: do not load
        (module functions) node_identity(node, settings) / rel_identity(rel, settings)
                                       -> str | None: the identity a loader matches by: the gram
                                       identifier, or the text of the configured identity property

    PlannedNode
        key: str | None                the gram identifier, None for an anonymous node
        labels: list[str]
        props: list[tuple[str, Lowered]]   in the order the author wrote them
        span: Span | None              the definition (or first reference) in the source
        defined: bool                  written with labels or a record; False = reference only
        reference_only_warning() -> Diagnostic | None   the ADR-001 2.3 warning

    PlannedRel
        key: str | None                the gram identifier, None when anonymous
        rel_type: str | None           None until a definition supplies the type
        start, end: int                indexes into LoadPlan.nodes (source and target)
        props: list[tuple[str, Lowered]]
        span: Span | None              the arrow
        defined: bool

    Lowered
        value: gram_value.Value        IntegerValue, DecimalValue, BooleanValue, StringValue,
                                       TaggedValue (a recognized tag, content in normal form), or an
                                       ArrayValue of one kind of those (a BigDecimalValue the float
                                       holds is already a DecimalValue)
        span: Span | None              where the value was written
        items: list[Span]              an array's element positions
        is_typed() -> bool             a TaggedValue or an ArrayValue of TaggedValues: written with
                                       constructor statements after the other properties (ADR-011 2.7)

Everything the profile needs beyond the rows (the arrow form, `::`, how a row was spelled, where a
value, key or identifier was written, where each identifier is mentioned) is read from gram-frame's
provenance (`lower_with_provenance`, gram-frame 0.1.11), as src/profile.rs reads it (ADR-016, ADR-017
section 2.7). There is no scan of the text for any of it; the few helpers that look at bytes
(`_has_record`, `_node_identifier`) answer questions the provenance does not, as the Rust ones do.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

import gram_value
from gram_value import (
    ArrayValue,
    BigDecimalValue,
    BigIntegerValue,
    BooleanValue,
    DecimalValue,
    IntegerValue,
    MapValue,
    MeasurementValue,
    RangeValue,
    StringValue,
    TaggedValue,
    Value,
)

from . import diagnostics as code
from .diagnostics import Diagnostic, LineIndex, Span
from .settings import LoadSettings
from .typed import TEXT_TAGS, Tag, TagFault, known_tags

BOM = b"\xef\xbb\xbf"


def _abbreviate(text: str) -> str:
    return text if len(text) <= 24 else text[:24] + "..."


@dataclass
class Lowered:
    """A property value the loader can store, with where it was written (None: unknown)."""

    value: Value
    span: Span | None = None
    items: list[Span] = field(default_factory=list)

    def is_typed(self) -> bool:
        """Whether the value is a typed value or an array of them (ADR-011 section 2.7)."""
        v = self.value
        if isinstance(v, TaggedValue):
            return True
        return isinstance(v, ArrayValue) and bool(v.items) and isinstance(v.items[0], TaggedValue)


@dataclass
class PlannedNode:
    key: str | None
    labels: list[str]
    props: list[tuple[str, Lowered]]
    span: Span | None
    defined: bool

    def reference_only_warning(self) -> Diagnostic | None:
        """The warning for a node that is only referenced and never defined (ADR-001 section 2.3)."""
        if self.key is not None and not self.defined:
            return Diagnostic.warning(
                code.ID_REFERENCE_ONLY,
                self.span,
                f"`{self.key}` is referenced but never defined; an empty node was created",
            )
        return None


@dataclass
class PlannedRel:
    key: str | None
    rel_type: str | None
    start: int
    end: int
    props: list[tuple[str, Lowered]]
    span: Span | None
    defined: bool


@dataclass
class LoadPlan:
    nodes: list[PlannedNode] = field(default_factory=list)
    rels: list[PlannedRel] = field(default_factory=list)
    diagnostics: list[Diagnostic] = field(default_factory=list)

    def has_errors(self) -> bool:
        return any(d.is_error() for d in self.diagnostics)


def value_text(v: Lowered) -> str | None:
    """The text of an identity value: a string as written, an integer in decimal (ADR-001 2.1)."""
    if isinstance(v.value, StringValue):
        return v.value.value
    if isinstance(v.value, IntegerValue):
        return str(v.value.value)
    return None


def _property_identity(props: list[tuple[str, Lowered]], prop: str) -> str | None:
    for k, v in props:
        if k == prop:
            return value_text(v)
    return None


def node_identity(n: PlannedNode, settings: LoadSettings) -> str | None:
    """The identity a node is matched by: its gram identifier, or the configured property."""
    if settings.node_id_property is None:
        return n.key
    return _property_identity(n.props, settings.node_id_property)


def rel_identity(r: PlannedRel, settings: LoadSettings) -> str | None:
    if settings.relationship_id_property is None:
        return r.key
    return _property_identity(r.props, settings.relationship_id_property)


class Source:
    """The text, and what maps a frame offset to a position (ports profile::Source)."""

    def __init__(self, text: "str | bytes") -> None:
        data = text.encode("utf-8") if isinstance(text, str) else bytes(text)
        self.data = data
        #: The length of a leading byte order mark: gram-frame's offsets count it, the index does not.
        self.base = len(BOM) if data.startswith(BOM) else 0
        self.index = LineIndex(data[self.base :], self.base)

    def span(self, start: int, end: int) -> Span:
        return self.index.span(max(start - self.base, 0), max(end - self.base, 0))

    def slice(self, r: "tuple[int, int]") -> str:
        return self.data[r[0] : r[1]].decode("utf-8", "replace")


def _kind_message(kind: str) -> str:
    return f"relate-gram loads only kind 'property-graph'; this file is kind '{kind}'"


def _kind_name(v: Value) -> str:
    """The kind of a value for the homogeneous-array rule: the tag for a tagged value."""
    if isinstance(v, TaggedValue):
        return v.tag
    return v.kind


def _show(v: Value) -> str:
    if isinstance(v, (IntegerValue, DecimalValue)):
        return str(v.value)
    if isinstance(v, BigDecimalValue):
        return v.digits
    if isinstance(v, BigIntegerValue):
        return str(v.value)
    if isinstance(v, MeasurementValue):
        return f"{_show(v.magnitude)}{v.unit}"
    if isinstance(v, RangeValue):
        lo = "" if v.lower is None else _show(v.lower)
        hi = "" if v.upper is None else _show(v.upper)
        return f"{lo}..{hi}"
    return str(getattr(v, "value", v))


def build(
    frame_rows: list,
    frame_diagnostics: list,
    source: "str | bytes | Source",
    settings: LoadSettings,
) -> LoadPlan:
    """Apply the Relate profile to a lowered file and list what the loader writes."""
    src = source if isinstance(source, Source) else Source(source)
    p = _Profile(frame_rows, frame_diagnostics, src, settings)
    return p.run()


_WHITESPACE = b" \t\n\r\x0b\x0c"
_ID_STOP = b"()[]{}:|,\"'`" + _WHITESPACE


def _skip_trivia(b: bytes, at: int, end: int) -> int:
    """Move `at` past whitespace and comments."""
    while at < end:
        if b[at] in _WHITESPACE:
            at += 1
        elif b.startswith(b"//", at, end):
            n = b.find(b"\n", at, end)
            at = end if n < 0 else n + 1
        elif b.startswith(b"/*", at, end):
            n = b.find(b"*/", at + 2, end)
            at = end if n < 0 else n + 2
        else:
            break
    return at


def _has_record(b: bytes, start: int, end: int) -> bool:
    """Whether the text of an element holds a record `{...}` after `start`, even an empty one. gram-frame
    stores a row's properties, so `(a {})` and `(a)` give the same row; Relate treats the first as a
    definition (ADR-001 section 2.3)."""
    at = _skip_trivia(b, min(start, end), end)
    return b.startswith(b"{", at, end) if at < end else False


def _reference_start(b: bytes, start: int, end: int) -> int:
    """The position of the identifier of a bare node reference `(id)` that starts at `start`."""
    if b.startswith(b"(", start, end):
        return _skip_trivia(b, start + 1, end)
    return start


def _node_identifier(b: bytes, open_: int, end: int) -> tuple[int, int] | None:
    """The source range (quotes included) of the identifier written after the `(` at `open_`."""
    if open_ >= end or b[open_] != 0x28:
        return None
    start = _skip_trivia(b, open_ + 1, end)
    if start >= end:
        return None
    if b[start] == 0x60:
        at = start + 1
        while at < end:
            if b[at] == 0x60:
                return (start, at + 1)
            at += 2 if b[at] == 0x5C and at + 1 < end else 1
        return None
    stop = start
    while stop < end and b[stop] not in _ID_STOP:
        stop += 1
    return (start, stop) if stop > start else None


def _map_start(b: bytes, at: int) -> int:
    """The `{` of the map that holds the offset `at`: the nearest unmatched open brace before it."""
    depth = 0
    for i in range(at - 1, -1, -1):
        c = b[i]
        if c == 0x7D:
            depth += 1
        elif c == 0x7B:
            if depth == 0:
                return i
            depth -= 1
    return at


@dataclass
class _Construct:
    start: int
    end: int
    code: str
    message: str


def build(
    frame_rows: list,
    frame_diagnostics: list,
    provenance: object,
    source: "str | bytes | Source",
    settings: LoadSettings,
) -> LoadPlan:
    """Apply the Relate profile to a lowered file and list what the loader writes."""
    src = source if isinstance(source, Source) else Source(source)
    return _Profile(frame_rows, frame_diagnostics, provenance, src, settings).run()


class _Profile:
    def __init__(self, rows: list, fdiags: list, provenance, src: Source, settings: LoadSettings) -> None:
        self.rows = rows
        self.fdiags = fdiags
        self.prov = provenance.rows
        self.props = provenance.props
        self.src = src
        self.settings = settings
        self.diags: list[Diagnostic] = []
        self.by_row: dict[int, list] = {}
        for p in self.props:
            self.by_row.setdefault(p.row, []).append(p)
        self.handle_of: dict[str, int] = {}
        for h, r in enumerate(rows):
            if h > 0 and r[0] is not None:
                self.handle_of.setdefault(r[0], h)

    # --- helpers ------------------------------------------------------------------------------

    def span(self, r: "tuple[int, int]") -> Span:
        return self.src.span(r[0], r[1])

    @staticmethod
    def inside(constructs: list[_Construct], r: "tuple[int, int]") -> bool:
        return any(c.start <= r[0] and r[1] <= c.end for c in constructs)

    def reject(self, c: str, message: str, span: Span | None = None) -> None:
        self.diags.append(Diagnostic.error(c, span, message))

    # --- the file -----------------------------------------------------------------------------

    def run(self) -> LoadPlan:
        self.check_file_name()
        constructs = self.constructs()
        plan, extra = self.plan(constructs)
        self.report_frame_diagnostics(constructs)
        plan.diagnostics = sorted(
            self.diags + extra,
            key=lambda d: d.span.start if d.span is not None else math.inf,
        )
        return plan

    def check_file_name(self) -> None:
        """The kind of file named by its file name, `graph-name.kind.gram` (ADR-003 section 2.1)."""
        name = self.settings.file_name
        if name is None:
            return
        base = name.replace("\\", "/").rsplit("/", 1)[-1]
        stem = base[: -len(".gram")] if base.endswith(".gram") else base
        if "." in stem:
            kind = stem.rsplit(".", 1)[1]
            if kind != "property-graph":
                self.diags.append(Diagnostic.error(code.FILE_KIND, None, _kind_message(kind)))

    def constructs(self) -> list[_Construct]:
        """Annotations and subject patterns, outermost only (ADR-007 section 2.4, ADR-016 section 2.2)."""
        every: list[_Construct] = []
        for h in range(1, len(self.rows)):
            p = self.prov[h]
            if p.spelling == "bracket":
                every.append(_Construct(*p.span, code.CONSTRUCT_SUBJECT_PATTERN, "subject patterns are not supported"))
            elif p.spelling == "annotation-shorthand":
                every.append(_Construct(*p.span, code.CONSTRUCT_ANNOTATION, "annotations are not supported"))

        def outer(c: _Construct) -> bool:
            return not any(
                o is not c
                and o.start <= c.start
                and c.end <= o.end
                and ((o.start, o.end) != (c.start, c.end) or o.start < c.start)
                for o in every
            )

        kept: list[_Construct] = []
        for c in every:
            if outer(c) and not any((k.start, k.end) == (c.start, c.end) for k in kept):
                kept.append(c)
        for c in kept:
            self.reject(c.code, c.message, self.span((c.start, c.end)))
        return kept

    def double_colon(self, constructs: list[_Construct], at: "tuple[int, int]") -> None:
        """The double colon is reported wherever it is written outside a construct."""
        if not self.inside(constructs, at):
            self.reject(
                code.CONSTRUCT_DOUBLE_COLON,
                "a double colon is not supported; write a single colon",
                self.span(at),
            )

    def node_defined(self, h: int) -> bool:
        """Whether the node row was written with labels or a record: Relate's notion of a definition."""
        p = self.prov[h]
        if p.spelling == "bare-reference":
            return False
        row = self.rows[h]
        if row[1] or row[2].entries:
            return True
        start = p.id_span[1] if p.id_span else p.span[0] + 1
        return _has_record(self.src.data, start, max(p.span[1] - 1, 0))

    def rel_has_record(self, h: int) -> bool:
        p = self.prov[h]
        if self.rows[h][2].entries:
            return True
        brackets = p.arrow.brackets if p.arrow is not None else None
        if brackets is None:
            return False
        start = max(p.id_span[1], brackets[0] + 1) if p.id_span else brackets[0] + 1
        return _has_record(self.src.data, start, max(brackets[1] - 1, 0))

    # --- values -------------------------------------------------------------------------------

    def convert_scalar(self, kind: str, value: Value, r: "tuple[int, int]") -> Lowered | None:
        span = self.span(r)
        text = self.src.slice(r)

        def reject(c: str, message: str) -> None:
            self.reject(c, message, span)
            return None

        if kind in ("integer", "hexadecimal"):
            if isinstance(value, IntegerValue):
                return Lowered(value, span)
            return reject(
                code.VALUE_INTEGER_RANGE, f"the integer `{_abbreviate(text)}` does not fit in 64 bits"
            )
        if kind == "decimal":
            lossy = False
            if isinstance(value, DecimalValue):
                f = value.value
            elif isinstance(value, BigDecimalValue):
                lossy = True
                try:
                    f = float(value.digits)
                except (ValueError, OverflowError):
                    f = math.inf
            else:
                f = math.inf
            nonzero_digits = any(c in "123456789" for c in text)
            if not math.isfinite(f):
                return reject(
                    code.VALUE_DECIMAL, f"the decimal `{_abbreviate(text)}` is not finite as a 64-bit float"
                )
            if f == 0.0 and nonzero_digits:
                return reject(
                    code.VALUE_DECIMAL, f"the decimal `{_abbreviate(text)}` rounds to zero as a 64-bit float"
                )
            if lossy:
                self.diags.append(
                    Diagnostic.warning(
                        code.VALUE_DECIMAL_PRECISION,
                        span,
                        f"the decimal `{_abbreviate(text)}` is stored as the nearest 64-bit float, "
                        f"`{_abbreviate(repr(f))}`",
                    )
                )
            return Lowered(DecimalValue(f), span)
        if kind == "boolean_literal":
            return Lowered(value, span)
        # The value is kept beside the error, so that one fault is reported once.
        if kind == "symbol":
            self.reject(
                code.VALUE_STRING_UNQUOTED, f'a string is quoted; write `"{_abbreviate(text)}"`', span
            )
            return Lowered(value, span)
        if kind == "string_literal":
            if text.startswith("`"):
                self.reject(
                    code.VALUE_STRING_BACKTICKED,
                    "a string without a tag is written in double or single quotes",
                    span,
                )
            return Lowered(value, span)
        if kind == "tagged_string":
            if not isinstance(value, TaggedValue):
                return reject(
                    code.CONSTRUCT_UNSUPPORTED, f"the value `{_abbreviate(text)}` ({kind}) is not supported"
                )
            return self.convert_tagged(value, span)
        if kind == "range":
            return reject(
                code.VALUE_RANGE,
                f"the range `{text}` has no Cypher type; write the bounds as separate properties",
            )
        if kind == "measurement":
            return reject(
                code.VALUE_MEASUREMENT,
                f"the measurement `{text}` has no Cypher type; write it as a number and a unit property",
            )
        if kind == "map":
            return reject(
                code.VALUE_MAP, "a nested map has no Cypher type; write its entries as separate properties"
            )
        if kind == "octal":
            return reject(
                code.VALUE_OCTAL,
                f"the octal literal `{text}` is ambiguous; write the value in decimal or hexadecimal",
            )
        return reject(code.CONSTRUCT_UNSUPPORTED, f"the value `{_abbreviate(text)}` ({kind}) is not supported")

    def convert_tagged(self, v: TaggedValue, span: Span) -> Lowered | None:
        tag, body = v.tag, v.content
        # A recognized tag gives a typed value, or an error: never a plain string (ADR-011 2.2, 2.3).
        recognized = Tag.from_name(tag)
        if recognized is not None:
            try:
                content = recognized.validate(body)
            except TagFault as fault:
                self.reject(
                    code.VALUE_TAG_CONTENT, f"the content of the `{tag}` tag is not valid: {fault}", span
                )
                return None
            return Lowered(TaggedValue(tag, content), span)
        if tag in TEXT_TAGS:
            # `check` leaves this one out: only a load has nowhere to keep the tag.
            self.diags.append(
                Diagnostic.warning(
                    code.VALUE_TAG_DROPPED,
                    span,
                    f"the tag `{tag}` is not kept by the database; the content was loaded as a string",
                )
            )
        else:
            self.reject(
                code.VALUE_TAG_UNKNOWN,
                f"`{_abbreviate(tag)}` is not a known tag; the known tags are: {known_tags()}",
                span,
            )
        return Lowered(StringValue(body), span)

    def convert_array(self, value: Value, r: "tuple[int, int]", items: list) -> Lowered | None:
        span = self.span(r)
        if not isinstance(value, ArrayValue):
            return None
        values = list(value.items)
        if values and all(
            i.node_kind == "tagged_string" and isinstance(v, TaggedValue) and v.tag == "embedding"
            for v, i in zip(values, items)
        ):
            self.reject(
                code.VALUE_TAG_CONTENT,
                "an array of embeddings has no Relate type; write one property per vector",
                span,
            )
            return None
        converted: list[tuple[Lowered, object]] = []
        ok = True
        for v, item in zip(values, items):
            low = self.convert_scalar(item.node_kind, v, item.span)
            if low is None:
                ok = False
            else:
                converted.append((low, item))
        if not ok:
            return None
        if converted:
            want = _kind_name(converted[0][0].value)
            for low, item in converted:
                if _kind_name(low.value) != want:
                    self.reject(
                        code.VALUE_ARRAY_MIXED,
                        f"an array holds one kind of value; found a {_kind_name(low.value)} "
                        f"after {want} value(s)",
                        self.span(item.span),
                    )
                    return None
        return Lowered(
            ArrayValue(tuple(low.value for low, _ in converted)),
            span,
            [self.span(item.span) for _, item in converted],
        )

    def convert_value(self, row: tuple, p) -> Lowered | None:
        value = dict(row[2].entries).get(p.key)
        if value is None:
            return None
        if p.value_node_kind == "array":
            return self.convert_array(value, p.value_span, p.array_items)
        return self.convert_scalar(p.value_node_kind, value, p.value_span)

    def convert_props(self, h: int, constructs: list[_Construct]) -> list[tuple[str, Lowered]]:
        """A row's properties as pairs, checking each key (ADR-006 2.4, ADR-001 2.8), in the order the
        author wrote them."""
        out: list[tuple[str, Lowered]] = []
        row = self.rows[h]
        for p in self.by_row.get(h, []):
            if p.sep == "::":
                self.double_colon(constructs, p.sep_span)
            key_span = self.span(p.key_span)
            key_ok = True
            if p.key == "":
                self.reject(code.KEY_EMPTY, "a property key cannot be empty", key_span)
                key_ok = False
            elif p.key.startswith("@"):
                self.reject(
                    code.KEY_RESERVED,
                    f"the key `{p.key}` is reserved: keys that start with `@` are written by the loader",
                    key_span,
                )
                key_ok = False
            converted = self.convert_value(row, p)
            if key_ok and converted is not None:
                out.append((p.key, converted))
        return out

    def header(self, constructs: list[_Construct]) -> None:
        """The top-level record: check `kind`, check the values, report what is not stored (ADR-003)."""
        if not self.rows:
            return
        entries = dict(self.rows[0][2].entries)
        props = self.by_row.get(0, [])
        for p in props:
            if p.key != "kind":
                continue
            v = entries.get("kind")
            kind = None
            if p.value_node_kind in ("string_literal", "symbol") and isinstance(v, StringValue):
                kind = v.value
            elif p.value_node_kind == "tagged_string" and isinstance(v, TaggedValue) and v.tag in TEXT_TAGS:
                kind = v.content
            if kind != "property-graph":
                shown = kind if kind is not None else self.src.slice(p.value_span)
                self.reject(code.FILE_KIND, _kind_message(shown), self.span(p.value_span))
        stored = self.convert_props(0, constructs)
        keys = [k for k, _ in stored if k != "kind"]
        record = self.prov[0].record_span
        if keys and record is not None:
            self.diags.append(
                Diagnostic.warning(
                    code.FILE_RECORD_NOT_STORED,
                    self.span(record),
                    f"the record's properties are not stored: {', '.join(keys)}",
                )
            )

    # --- rows ---------------------------------------------------------------------------------

    def plan(self, constructs: list[_Construct]) -> tuple[LoadPlan, list[Diagnostic]]:
        self.header(constructs)
        rows = self.rows
        n = len(rows)
        skipped = [h == 0 or self.inside(constructs, self.prov[h].span) for h in range(n)]

        # Where each node first appears: its own text, a mention, or the end of a hop that names it.
        # A bare `(a)` before the definition of `a` is not a row of its own: its mention is first.
        appears: list[tuple[float, int]] = [(self.prov[h].span[0], 0) for h in range(n)]
        for h in range(1, n):
            p = self.prov[h]
            if skipped[h] or p.spelling != "arrow":
                continue
            hop = p.span[0]
            backward = p.arrow is not None and p.arrow.direction == "backward"
            for side, m in enumerate(rows[h][3][:2]):
                # The member list runs from source to target; a left arrow writes the target first.
                at = (hop, (1 - side) if backward else side)
                if m < n and at < appears[m]:
                    appears[m] = at
        for h in range(1, n):
            if rows[h][0] is None or self.prov[h].spelling not in ("node", "bare-reference"):
                continue
            for m in self.prov[h].mentions:
                if (m[0], 0) < appears[h]:
                    appears[h] = (m[0], 0)

        plan = LoadPlan()
        extra: list[Diagnostic] = []
        node_index: dict[int, int] = {}
        node_rows = [
            h for h in range(1, n) if not skipped[h] and self.prov[h].spelling in ("node", "bare-reference")
        ]
        node_rows.sort(key=lambda h: appears[h])
        for h in node_rows:
            p = self.prov[h]
            row = rows[h]
            for sep, sp in zip(p.label_seps, p.label_sep_spans):
                if sep == "::":
                    self.double_colon(constructs, sp)
            defined = self.node_defined(h)
            props = self.convert_props(h, constructs)
            node_index[h] = len(plan.nodes)
            plan.nodes.append(
                PlannedNode(
                    key=row[0], labels=list(row[1]), props=props, span=self.span(p.span), defined=defined
                )
            )

        rel_rows = [h for h in range(1, n) if not skipped[h] and self.prov[h].spelling == "arrow"]
        rel_rows.sort(key=lambda h: self.prov[h].span[0])
        for h in rel_rows:
            self.relationship(h, node_index, constructs, plan, extra)

        self.check_identity_properties(plan)
        for r in plan.rels:
            if r.key is not None and r.rel_type is None:
                hh = self.handle_of.get(r.key)
                id_span = self.prov[hh].id_span if hh is not None else None
                at = self.span(id_span) if id_span is not None else r.span
                extra.append(
                    Diagnostic.error(
                        code.ID_REL_NEVER_DEFINED,
                        at,
                        f"the relationship `{r.key}` is referenced but never defined, so it has no type",
                    )
                )
        return plan, extra

    def relationship(
        self, h: int, node_index: dict[int, int], constructs: list[_Construct], plan: LoadPlan, extra: list[Diagnostic]
    ) -> None:
        """One relationship (a hop of a chain): the arrow forms of ADR-008 2.1 to 2.3, and its endpoints."""
        rows = self.rows
        rid, labels, _props, members = rows[h]
        p = self.prov[h]
        arrow = p.arrow
        if arrow is None:
            return
        span = self.span(arrow.span)
        data = self.src.data
        for sep, sp in zip(p.label_seps, p.label_sep_spans):
            if sep == "::":
                self.double_colon(constructs, sp)

        # An endpoint that is not a node is an identifier used as the other kind (ADR-001).
        for side, m in enumerate(members[:2]):
            if not 0 <= m < len(rows):
                continue
            member = rows[m]
            mp = self.prov[m]
            if member[0] is None or mp.spelling in ("node", "bare-reference"):
                continue
            ident = member[0]
            # Members run source to target, so a left arrow writes the target first.
            written_left = (side == 0) != (arrow.direction == "backward")
            open_ = p.span[0] if written_left else _skip_trivia(data, arrow.span[1], p.span[1])
            used = _node_identifier(data, open_, p.span[1])
            if used is None:
                at0 = _reference_start(data, p.span[0], p.span[1])
                used = (at0, at0 + max(len(ident.encode()), 1))
            defined = mp.id_span if mp.id_span is not None else (mp.span[0], mp.span[0] + max(len(ident.encode()), 1))
            first_is_rel = defined[0] < used[0]
            at, first = (used, defined) if first_is_rel else (defined, used)
            was = "a relationship" if first_is_rel else "a node"
            extra.append(
                Diagnostic.error(
                    code.ID_KIND_CONFLICT,
                    self.span(at),
                    f"`{ident}` was first used as {was} and cannot be used as the other kind",
                ).with_related("first used here", self.span(first))
            )

        if arrow.family != "single":
            self.reject(
                code.REL_ARROW_FAMILY,
                "fat and wavy arrows are not data relationships; use a thin arrow (`-->`)",
                span,
            )
            return
        if arrow.direction == "undirected":
            self.reject(
                code.REL_UNDIRECTED,
                "an undirected arrow has no direction in Cypher; write a right or left arrow",
                span,
            )
            return
        if arrow.direction == "both":
            self.reject(
                code.REL_BIDIRECTIONAL,
                "a bidirectional arrow has no direction in Cypher; write a right or left arrow",
                span,
            )
            return
        has_record = self.rel_has_record(h)
        if len(labels) > 1:
            self.reject(
                code.REL_MANY_LABELS,
                f"a relationship has exactly one type; this one has {len(labels)}: {', '.join(labels)}",
                span,
            )
            return
        if not labels and (has_record or rid is None):
            self.reject(
                code.REL_NO_TYPE, "a relationship needs a type; write one, for example `-[:KNOWS]->`", span
            )
            return
        if len(members) < 2:
            return
        left, right = node_index.get(members[0]), node_index.get(members[1])
        if left is None or right is None:
            return
        props = self.convert_props(h, constructs)
        plan.rels.append(
            PlannedRel(
                key=rid,
                rel_type=labels[0] if labels else None,
                start=left,
                end=right,
                props=props,
                span=span,
                defined=bool(labels) or has_record,
            )
        )

    def check_identity_properties(self, plan: LoadPlan) -> None:
        """With an identity property configured: a definition without a usable value is anonymous and
        reported, and two elements with one value are an error (ADR-001 section 2.10)."""
        s = self.settings
        if s.node_id_property is not None:
            p = s.node_id_property
            seen: dict[str, Span | None] = {}
            for n in plan.nodes:
                if not n.defined:
                    continue
                text = node_identity(n, s)
                if text is None:
                    self.diags.append(
                        Diagnostic.warning(
                            code.ID_PROPERTY_MISSING,
                            n.span,
                            f"this node has no usable `{p}` value, so it has no identity and is loaded as a new node",
                        )
                    )
                elif text in seen:
                    d = Diagnostic.error(
                        code.ID_DUPLICATE_DEFINITION,
                        n.span,
                        f"two nodes have the same `{p}` value `{text}`",
                    )
                    if seen[text] is not None:
                        d = d.with_related("first node with this value", seen[text])
                    self.diags.append(d)
                else:
                    seen[text] = n.span
        if s.relationship_id_property is not None:
            p = s.relationship_id_property
            seen = {}
            for r in plan.rels:
                if not r.defined:
                    continue
                text = rel_identity(r, s)
                if text is None:
                    self.diags.append(
                        Diagnostic.warning(
                            code.ID_PROPERTY_MISSING,
                            r.span,
                            f"this relationship has no usable `{p}` value, so it has no identity and is loaded as a new relationship",
                        )
                    )
                elif text in seen:
                    d = Diagnostic.error(
                        code.ID_DUPLICATE_DEFINITION,
                        r.span,
                        f"two relationships have the same `{p}` value `{text}`",
                    )
                    if seen[text] is not None:
                        d = d.with_related("first relationship with this value", seen[text])
                    self.diags.append(d)
                else:
                    seen[text] = r.span

    # --- gram-frame's own diagnostics ---------------------------------------------------------

    def report_frame_diagnostics(self, constructs: list[_Construct]) -> None:
        """The diagnostics gram-frame itself reports that the profile maps (ADR-016 section 2.2)."""
        data = self.src.data
        mapped_invalid: list[tuple[int, int]] = []
        for d in self.fdiags:
            dspan = (d.start, d.end)
            if self.inside(constructs, dspan):
                continue
            at = d.focus_span if d.focus_span is not None else dspan
            first = d.related[0] if d.related else None

            def with_first(diag: Diagnostic, label: str | None = None) -> Diagnostic:
                if first is None:
                    return diag
                return diag.with_related(label or first.label, self.span(first.span))

            c = d.code
            if c == "duplicate-key":
                if "once in a map" in d.help:
                    # A map value is rejected whole; its keys are not read (ADR-006 section 2.1).
                    open_ = _map_start(data, d.start)
                    self.reject(
                        code.VALUE_MAP,
                        "a nested map has no Cypher type; write its entries as separate properties",
                        self.span((open_, open_ + 1)),
                    )
                else:
                    q = d.help.split('"')
                    key = q[1] if len(q) > 2 else ""
                    self.diags.append(
                        with_first(
                            Diagnostic.error(
                                code.KEY_DUPLICATE, self.span(dspan), f"the key `{key}` is repeated in one record"
                            )
                        )
                    )
            elif c == "duplicate-definition":
                if d.dropped in ("node", None):
                    message = "this node is defined twice; define it once and refer to it elsewhere as `(id)`"
                else:
                    message = "this relationship is defined twice; define it once and refer to it elsewhere as `[id]`"
                diag = Diagnostic.error(code.ID_DUPLICATE_DEFINITION, self.span(at), message)
                self.diags.append(with_first(diag, "first defined here"))
            elif c == "endpoint-conflict":
                self.diags.append(
                    with_first(
                        Diagnostic.error(
                            code.ID_ENDPOINTS_DIFFER,
                            self.span(at),
                            "this relationship connects different nodes than its first appearance",
                        )
                    )
                )
            elif c == "containment-cycle":
                ident = self.src.slice(at)
                diag = Diagnostic.error(
                    code.ID_KIND_CONFLICT,
                    self.span(at),
                    f"`{ident}` was first used as a node and cannot be used as the other kind",
                )
                # The relationship names itself as an endpoint: the first use is that node, at the
                # left end of the hop.
                start = _reference_start(data, d.start, d.end)
                self.diags.append(
                    diag.with_related(
                        "first used here", self.span((start, start + max(len(ident.encode()), 1)))
                    )
                )
            elif c == "unresolved-member":
                self.reject(code.CONSTRUCT_SUBJECT_PATTERN, "subject patterns are not supported", self.span(dspan))
            elif c == "invalid-value":
                mapped_invalid.append(dspan)
            elif c == "nesting-too-deep":
                # gram-frame drops a pattern nested past its limit with every element that holds it
                # (gram-frame ADR-010); the load never goes on without them.
                self.reject(
                    code.CONSTRUCT_UNSUPPORTED,
                    "patterns nested this deeply are not supported; flatten the document",
                    self.span(at),
                )
            # Syntax errors are handled before the profile runs; a reference-only node is found from
            # the rows, with Relate's own notion of a definition.
        # A value gram-frame could not lower has no row property to classify; it is never silently
        # accepted.
        for span in mapped_invalid:
            already = any(
                x.is_error() and x.span is not None and span[0] <= x.span.start <= span[1] for x in self.diags
            )
            if not already:
                self.reject(
                    code.CONSTRUCT_UNSUPPORTED,
                    f"the value `{_abbreviate(self.src.slice(span))}` is not supported",
                    self.span(span),
                )
