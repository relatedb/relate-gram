"""The Relate profile over the frame returned by `gram_frame.lower` (ports src/profile.rs).

THE LOAD PLAN (what load.py consumes; the shape of the Rust `LoadPlan`)
-----------------------------------------------------------------------

`build(frame_rows, frame_diagnostics, source, settings) -> LoadPlan`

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
        props: list[tuple[str, Lowered]]   keys in alphabetical order (see below)
        span: Span | None              the definition (or first reference) in the source
        defined: bool                  written with labels or a record; False = reference only
        inside_construct: bool         only mentioned inside a rejected construct (file has errors)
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
        span: Span | None              where the value was written (None: not available)
        items: list[Span]              an array's element positions (always empty here)
        is_typed() -> bool             a TaggedValue or an ArrayValue of TaggedValues: written with
                                       constructor statements after the other properties (ADR-011 2.7)

Differences from the Rust plan, all from the frame: `props` are in key order, not the order the
author wrote them (the frame stores a record as a map); `Lowered.span` is None and `items` is empty
(no provenance); a rejected value is reported once with no position.

WHAT THE FRAME GIVES AND WHAT IT DOES NOT
-----------------------------------------

A row is `(id, labels, props, members)`; row 0 is the header. A node row has no members, a relationship
row has two (source, target; a left arrow is already reversed), a chain of two or more hops is wrapped in
an anonymous row of the hops, and a subject pattern or an annotation is a row with other member counts
(or two, which cannot be told from a relationship). gram-value reads `010` as the integer 8; a bare `(a)`
and `(a {})` are one row; `-->`, `--`, `<-->` and `==>` are one row; `::` and `:` are one label; properties
come out in key order. gram-data/gram-frame#21 asks for provenance that would settle all of these.

Until it lands, `scan.py` supplies what it can from the text (`USE_SOURCE_SCAN`): the arrow forms, subject
patterns and annotations, `::`, octal literals, node mentions and the leading record, with positions. A rejection
that Rust places at a value, a key or a focus span stays without a position or at the frame's span: see
`POSITION_DEPENDENT`. With the flag off, the arrow-form, double-colon and octal rejections are not found and
a subject pattern or annotation is recognized only from its row.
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
from .scan import BOM, Arrow, Entry, Scan
from .scan import scan as scan_text
from .settings import LoadSettings, TagPolicy
from .typed import Tag, TagFault

#: Whether profile.build consults `scan.py` for what the frame does not give. See the module docstring.
USE_SOURCE_SCAN = True

#: Functions whose rejection Rust positions from provenance, and that this port cannot position
#: (or positions only at the frame's span), each with the reason.
POSITION_DEPENDENT: list[tuple[str, str]] = [
    ("_Profile.convert_scalar", "value.* and value.tag* errors are placed at the value's span; the frame has no value spans"),
    ("_Profile.convert_array", "value.array-mixed is placed at the first element of another kind; no array item spans"),
    ("_Profile.convert_props", "key.empty and key.reserved are placed at the key's span; no property spans"),
    ("_Profile.header", "file.kind is placed at the kind value's span in the leading record"),
    ("_Profile.frame_diagnostic[duplicate-key in a map]", "value.map is placed at the opening brace of the map; the frame span is the repeated key"),
    ("_Profile.frame_diagnostic[endpoint-conflict]", "id.endpoints-differ is placed at the focus span (the repeated relationship's identifier)"),
    ("_Profile.frame_diagnostic[containment-cycle]", "id.kind-conflict is placed at the focus span (the identifier used as the other kind)"),
    ("_Profile.kind_conflict_endpoint", "id.kind-conflict from an endpoint that names a relationship: placed at the identifier's use"),
    ("_Profile.convert_props[properties of a map-valued key]", "a value inside a rejected nested map is never read"),
]

#: gram-frame diagnostic codes of the Python binding (the Rust `Code`).
_FRAME_IGNORED = {"syntax-error", "missing-token", "unresolved-reference"}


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
    inside_construct: bool = False

    def reference_only_warning(self) -> Diagnostic | None:
        """The warning for a node that is only referenced and never defined (ADR-001 section 2.3)."""
        if self.key is not None and not self.defined and not self.inside_construct:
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


class _Profile:
    def __init__(self, rows: list, fdiags: list, src: Source, settings: LoadSettings) -> None:
        self.rows = rows
        self.fdiags = fdiags
        self.src = src
        self.settings = settings
        self.diags: list[Diagnostic] = []
        self.scan: Scan = scan_text(src.data) if USE_SOURCE_SCAN else Scan()
        # gram-frame drops a pattern nested past its limit with every element that holds it
        # (gram-frame ADR-010): it is reported as that, not as a subject pattern.
        deep = [(d[2], d[3]) for d in fdiags if d[0] == "nesting-too-deep"]
        self.scan.constructs = [
            c for c in self.scan.constructs if not any(c.start <= s and e <= c.end for s, e in deep)
        ]

    # --- helpers ------------------------------------------------------------------------------

    def span(self, start: int, end: int) -> Span:
        return self.src.span(start, end)

    def inside_construct(self, start: int, end: int) -> bool:
        return any(c.start <= start and end <= c.end for c in self.scan.constructs)

    # --- the file -----------------------------------------------------------------------------

    def run(self) -> LoadPlan:
        self.check_file_name()
        self.constructs()
        plan = self.plan()
        self.scan_diagnostics()
        self.report_frame_diagnostics()
        plan.diagnostics = sorted(
            self.diags,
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

    def constructs(self) -> None:
        """Annotations and subject patterns, outermost only (ADR-007 section 2.4)."""
        for c in self.scan.constructs:
            if c.code == "construct.annotation":
                msg = "annotations are not supported"
            else:
                msg = "subject patterns are not supported"
            self.diags.append(Diagnostic.error(c.code, self.span(c.start, c.end), msg))

    def scan_diagnostics(self) -> None:
        """The double colon and the octal literal, wherever they are written outside a construct."""
        for s, e in self.scan.dcolons:
            self.diags.append(
                Diagnostic.error(
                    code.CONSTRUCT_DOUBLE_COLON,
                    self.span(s, e),
                    "a double colon is not supported; write a single colon",
                )
            )
        for s, e in self.scan.octals:
            text = self.src.data[s:e].decode("utf-8", "replace")
            self.diags.append(
                Diagnostic.error(
                    code.VALUE_OCTAL,
                    self.span(s, e),
                    f"the octal literal `{text}` is ambiguous; write the value in decimal or hexadecimal",
                )
            )

    # --- values -------------------------------------------------------------------------------

    def reject(self, c: str, message: str, span: Span | None = None) -> None:
        self.diags.append(Diagnostic.error(c, span, message))

    def entry_span(self, e: Entry | None) -> Span | None:
        return self.span(e.value_start, e.value_end) if e is not None else None

    def convert_scalar(self, v: Value, at: Span | None = None) -> Lowered | None:
        if isinstance(v, IntegerValue):
            return Lowered(v, at)
        if isinstance(v, BigIntegerValue):
            self.reject(
                code.VALUE_INTEGER_RANGE,
                f"the integer `{_abbreviate(str(v.value))}` does not fit in 64 bits",
                at,
            )
            return None
        if isinstance(v, DecimalValue):
            if not math.isfinite(v.value):
                self.reject(code.VALUE_DECIMAL, f"the decimal `{v.value}` is not finite as a 64-bit float", at)
                return None
            return Lowered(v, at)
        if isinstance(v, BigDecimalValue):
            return self.convert_big_decimal(v, at)
        if isinstance(v, (BooleanValue, StringValue)):
            return Lowered(v, at)
        if isinstance(v, TaggedValue):
            return self.convert_tagged(v, at)
        if isinstance(v, RangeValue):
            self.reject(
                code.VALUE_RANGE,
                f"the range `{_show(v)}` has no Cypher type; write the bounds as separate properties",
                at,
            )
            return None
        if isinstance(v, MeasurementValue):
            self.reject(
                code.VALUE_MEASUREMENT,
                f"the measurement `{_show(v)}` has no Cypher type; write it as a number and a unit property",
                at,
            )
            return None
        if isinstance(v, MapValue):
            self.reject(
                code.VALUE_MAP,
                "a nested map has no Cypher type; write its entries as separate properties",
                at,
            )
            return None
        self.reject(
            code.CONSTRUCT_UNSUPPORTED, f"the value `{_abbreviate(_show(v))}` ({v.kind}) is not supported", at
        )
        return None

    def convert_big_decimal(self, v: BigDecimalValue, at: Span | None) -> Lowered | None:
        text = v.digits
        try:
            f = float(text)
        except (ValueError, OverflowError):
            f = math.inf
        nonzero_digits = any(c in "123456789" for c in text.split("e")[0].split("E")[0])
        if not math.isfinite(f):
            self.reject(
                code.VALUE_DECIMAL,
                f"the decimal `{_abbreviate(text)}` is not finite as a 64-bit float",
                at,
            )
            return None
        if f == 0.0 and nonzero_digits:
            self.reject(
                code.VALUE_DECIMAL,
                f"the decimal `{_abbreviate(text)}` rounds to zero as a 64-bit float",
                at,
            )
            return None
        self.diags.append(
            Diagnostic.warning(
                code.VALUE_DECIMAL_PRECISION,
                at,
                f"the decimal `{_abbreviate(text)}` is stored as the nearest 64-bit float, `{_abbreviate(repr(f))}`",
            )
        )
        return Lowered(DecimalValue(f), at)

    def convert_tagged(self, v: TaggedValue, at: Span | None) -> Lowered | None:
        tag, body = v.tag, v.content
        # A recognized tag gives a typed value, or an error: never a plain string (ADR-011 2.2, 2.3).
        recognized = Tag.from_name(tag)
        if recognized is not None:
            try:
                content = recognized.validate(body)
            except TagFault as fault:
                self.reject(
                    code.VALUE_TAG_CONTENT, f"the content of the `{tag}` tag is not valid: {fault}", at
                )
                return None
            return Lowered(TaggedValue(tag, content), at)
        if self.settings.tags == TagPolicy.WARN:
            self.diags.append(
                Diagnostic.warning(
                    code.VALUE_TAG_DROPPED,
                    at,
                    f"the tag `{tag}` was dropped; the content was loaded as a string",
                )
            )
        else:
            self.reject(
                code.VALUE_TAG,
                f"the tag `{tag}` is not supported; remove it to load the content as a string",
                at,
            )
        return Lowered(StringValue(body), at)

    def convert_array(
        self, v: ArrayValue, at: Span | None = None, item_spans: list[Span] | None = None
    ) -> Lowered | None:
        items = list(v.items)
        if items and all(isinstance(i, TaggedValue) and i.tag == "embedding" for i in items):
            self.reject(
                code.VALUE_TAG_CONTENT,
                "an array of embeddings has no Relate type; write one property per vector",
                at,
            )
            return None
        if item_spans is None or len(item_spans) != len(items):
            item_spans = [None] * len(items)  # type: ignore[list-item]
        converted: list[Lowered] = []
        ok = True
        for item, item_at in zip(items, item_spans):
            low = self.convert_scalar(item, item_at)
            if low is None:
                ok = False
            else:
                converted.append(low)
        if not ok:
            return None
        if converted:
            want = _kind_name(converted[0].value)
            for low in converted:
                if _kind_name(low.value) != want:
                    self.reject(
                        code.VALUE_ARRAY_MIXED,
                        f"an array holds one kind of value; found a {_kind_name(low.value)} "
                        f"after {want} value(s)",
                        low.span,
                    )
                    return None
        spans = [i for i in item_spans if i is not None]
        return Lowered(ArrayValue(tuple(c.value for c in converted)), at, spans if len(spans) == len(items) else [])

    def convert_value(self, v: Value, entry: Entry | None = None) -> Lowered | None:
        at = self.entry_span(entry)
        if isinstance(v, ArrayValue):
            items = [self.span(s, e) for s, e in entry.items] if entry is not None else None
            return self.convert_array(v, at, items)
        return self.convert_scalar(v, at)

    def convert_props(
        self, row: tuple, entries: dict[str, Entry] | None = None
    ) -> list[tuple[str, Lowered]]:
        """A row's properties as pairs, checking each key (ADR-006 2.4, ADR-001 2.8).

        `entries` are the written `key: value` ranges of the element's record, when the scan has them.
        """
        out: list[tuple[str, Lowered]] = []
        for key, value in row[2].entries:
            entry = entries.get(key) if entries is not None else None
            key_at = self.span(entry.key_start, entry.key_end) if entry is not None else None
            key_ok = True
            if key == "":
                self.reject(code.KEY_EMPTY, "a property key cannot be empty", key_at)
                key_ok = False
            elif key.startswith("@"):
                self.reject(
                    code.KEY_RESERVED,
                    f"the key `{key}` is reserved: keys that start with `@` are written by the loader",
                    key_at,
                )
                key_ok = False
            converted = self.convert_value(value, entry)
            if key_ok and converted is not None:
                out.append((key, converted))
        return out

    def header(self) -> None:
        """The top-level record: check `kind`, check the values, report what is not stored (ADR-003)."""
        if not self.rows:
            return
        row = self.rows[0]
        entries = dict(row[2].entries)
        if "kind" in entries:
            kind_value = entries["kind"]
            kind = kind_value.value if isinstance(kind_value, StringValue) else None
            if kind != "property-graph":
                shown = kind if kind is not None else _show(kind_value)
                he = self.scan.header_entries
                self.reject(
                    code.FILE_KIND,
                    _kind_message(shown),
                    self.entry_span(he.get("kind") if he else None),
                )
        stored = self.convert_props(row, self.scan.header_entries)
        keys = [k for k, _ in stored if k != "kind"]
        if keys:
            h = self.scan.header
            at = self.span(h[0], h[1]) if h is not None else None
            self.diags.append(
                Diagnostic.warning(
                    code.FILE_RECORD_NOT_STORED,
                    at,
                    f"the record's properties are not stored: {', '.join(keys)}",
                )
            )

    # --- rows ---------------------------------------------------------------------------------

    def classify(self) -> list[str]:
        """'header', 'node', 'rel' (a candidate), 'wrapper' (a chain of hops) or 'pattern'."""
        rows = self.rows
        kinds = ["header"] + [""] * (len(rows) - 1)
        for h in range(1, len(rows)):
            rid, labels, props, members = rows[h]
            if not members:
                kinds[h] = "node"
            elif self.is_wrapper(h):
                kinds[h] = "wrapper"
            elif len(members) == 2:
                kinds[h] = "rel"
            else:
                kinds[h] = "pattern"
        return kinds

    def is_wrapper(self, h: int) -> bool:
        """The anonymous row a chain of two or more hops is wrapped in: its members are hops that
        share an endpoint in turn."""
        rid, labels, props, members = self.rows[h]
        if rid is not None or labels or props.entries or len(members) < 2:
            return False
        if not all(0 <= m < len(self.rows) and self.rows[m][3] for m in members):
            return False
        for a, b in zip(members, members[1:]):
            if not set(self.rows[a][3]) & set(self.rows[b][3]):
                return False
        return True

    def bind_arrows(self, rel_rows: list[int]) -> dict[int, Arrow]:
        """Pair each arrow found in the text with the relationship row it spells, by the identifiers
        of its two endpoints (in either order: the row lists source then target)."""
        bound: dict[int, Arrow] = {}
        free = list(rel_rows)
        for a in self.scan.arrows:
            for h in free:
                m = self.rows[h][3]
                ends = (self.rows[m[0]][0], self.rows[m[1]][0])
                if ends in ((a.left_id, a.right_id), (a.right_id, a.left_id)):
                    bound[h] = a
                    free.remove(h)
                    break
        return bound

    def plan(self) -> LoadPlan:
        rows = self.rows
        plan = LoadPlan()
        self.header()
        if len(rows) <= 1:
            return plan
        kinds = self.classify()
        has_constructs = bool(self.scan.constructs)

        rel_rows = [h for h in range(1, len(rows)) if kinds[h] == "rel"]
        bound = self.bind_arrows(rel_rows)
        if has_constructs:
            # a candidate no arrow in the text spells is a subject pattern with two members
            rel_rows = [h for h in rel_rows if h in bound]
        else:
            for h in range(1, len(rows)):
                if kinds[h] == "pattern":
                    self.pattern_row(h)

        # Mentions: where each identifier is written, and which mention defines it.
        first: dict[str, "object"] = {}
        defining: dict[str, "object"] = {}
        has_record_ids: set[str] = set()
        anon = []
        for m in self.scan.mentions:
            if m.id is None:
                anon.append(m)
                continue
            first.setdefault(m.id, m)
            if m.has_content:
                defining.setdefault(m.id, m)
            if m.has_record:
                has_record_ids.add(m.id)

        node_rows = [h for h in range(1, len(rows)) if kinds[h] == "node"]
        anon_rows = [h for h in node_rows if rows[h][0] is None]
        anon_mentions = anon if len(anon) == len(anon_rows) else []
        anon_at = {h: anon_mentions[k] for k, h in enumerate(anon_rows)} if anon_mentions else {}

        def mention_of(h: int):
            rid = rows[h][0]
            if rid is None:
                return anon_at.get(h)
            return defining.get(rid) or first.get(rid)

        def order(h: int):
            # first appearance: a node's first mention, which may be a bare reference before its definition
            rid = rows[h][0]
            m = first.get(rid) if rid is not None else anon_at.get(h)
            return (m.start if m is not None else math.inf, h)

        node_index: dict[int, int] = {}
        for h in sorted(node_rows, key=order):
            rid, labels, props, _ = rows[h]
            m = mention_of(h)
            defined = bool(labels) or bool(props.entries) or (rid in has_record_ids if rid else bool(m and m.has_record))
            converted = self.convert_props(rows[h], m.entries if m is not None else None)
            node_index[h] = len(plan.nodes)
            plan.nodes.append(
                PlannedNode(
                    key=rid,
                    labels=list(labels),
                    props=converted,
                    span=self.span(m.start, m.end) if m is not None else None,
                    defined=defined,
                    inside_construct=has_constructs and m is None,
                )
            )

        def rel_order(h: int):
            a = bound.get(h)
            return (a.start if a is not None else math.inf, h)

        for h in sorted(rel_rows, key=rel_order):
            self.relationship(h, bound.get(h), node_index, plan)

        # An arrow no row spells still has a form to reject (a repeated reference to a relationship).
        spelled = set(id(a) for a in bound.values())
        for a in self.scan.arrows:
            if id(a) not in spelled:
                self.arrow_form(a)

        self.check_identity_properties(plan)
        for r in plan.rels:
            if r.key is not None and r.rel_type is None:
                at = r.span
                self.diags.append(
                    Diagnostic.error(
                        code.ID_REL_NEVER_DEFINED,
                        at,
                        f"the relationship `{r.key}` is referenced but never defined, so it has no type",
                    )
                )
        return plan

    def pattern_row(self, h: int) -> None:
        """A row that is neither a node nor a hop, found from the row alone (no scan, or no text hit)."""
        rid, labels, props, members = self.rows[h]
        if rid is None and not labels and props.entries and len(members) == 1:
            self.reject(code.CONSTRUCT_ANNOTATION, "annotations are not supported")
        else:
            self.reject(code.CONSTRUCT_SUBJECT_PATTERN, "subject patterns are not supported")

    def arrow_form(self, a: Arrow) -> bool:
        """Reject an arrow that is not a thin, single-headed one; True when it was rejected."""
        span = self.span(a.start, a.end)
        if a.family != "single":
            self.diags.append(
                Diagnostic.error(
                    code.REL_ARROW_FAMILY,
                    span,
                    "fat and wavy arrows are not data relationships; use a thin arrow (`-->`)",
                )
            )
            return True
        if a.left and a.right:
            self.diags.append(
                Diagnostic.error(
                    code.REL_BIDIRECTIONAL,
                    span,
                    "a bidirectional arrow has no direction in Cypher; write a right or left arrow",
                )
            )
            return True
        if not a.left and not a.right:
            self.diags.append(
                Diagnostic.error(
                    code.REL_UNDIRECTED,
                    span,
                    "an undirected arrow has no direction in Cypher; write a right or left arrow",
                )
            )
            return True
        return False

    def relationship(self, h: int, arrow: Arrow | None, node_index: dict[int, int], plan: LoadPlan) -> None:
        """One relationship (a hop of a chain): the arrow forms of ADR-008 2.1 to 2.3, and its endpoints."""
        rows = self.rows
        rid, labels, props, members = rows[h]
        span = self.span(arrow.start, arrow.end) if arrow is not None else None

        # An endpoint that is not a node is an identifier used as the other kind (ADR-001).
        for m in members[:2]:
            member = rows[m] if 0 <= m < len(rows) else None
            if member is None or member[0] is None or not member[3]:
                continue
            self.diags.append(
                Diagnostic.error(
                    code.ID_KIND_CONFLICT,
                    None,
                    f"`{member[0]}` was first used as a relationship and cannot be used as the other kind",
                )
            )

        if arrow is not None and self.arrow_form(arrow):
            return
        has_record = bool(props.entries) or bool(arrow is not None and arrow.has_record)
        if len(labels) > 1:
            self.diags.append(
                Diagnostic.error(
                    code.REL_MANY_LABELS,
                    span,
                    f"a relationship has exactly one type; this one has {len(labels)}: {', '.join(labels)}",
                )
            )
            return
        if not labels and (has_record or rid is None):
            self.diags.append(
                Diagnostic.error(
                    code.REL_NO_TYPE,
                    span,
                    "a relationship needs a type; write one, for example `-[:KNOWS]->`",
                )
            )
            return
        left, right = node_index.get(members[0]), node_index.get(members[1])
        if left is None or right is None:
            return
        converted = self.convert_props(rows[h], arrow.entries if arrow is not None else None)
        if arrow is not None and arrow.id_span is not None:
            rspan = self.span(*arrow.id_span)
        else:
            rspan = span
        plan.rels.append(
            PlannedRel(
                key=rid,
                rel_type=labels[0] if labels else None,
                start=left,
                end=right,
                props=converted,
                span=rspan if not labels and rid is not None else span,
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

    def focus(self, fcode: str, start: int, end: int, help_text: str) -> Span | None:
        """Where Rust's `focus_span` points: the identifier of the element at fault, found in the text."""
        if fcode in ("duplicate-definition", "endpoint-conflict"):
            q = help_text.split('"')
            ident = q[1] if len(q) > 2 else None
            if ident is None:
                return None
            for m in self.scan.mentions:
                if m.id == ident and m.has_content and start <= m.start < end and m.id_span:
                    return self.span(*m.id_span)
            for a in self.scan.arrows:
                if a.id == ident and a.id_span and start <= a.id_span[0] < end:
                    return self.span(*a.id_span)
        elif fcode == "containment-cycle":
            for a in self.scan.arrows:
                if a.id_span and start <= a.id_span[0] < end and a.id in (a.left_id, a.right_id):
                    return self.span(*a.id_span)
        return None

    def report_frame_diagnostics(self) -> None:
        """The diagnostics gram-frame itself reports that the profile maps (ADR-016 section 2.2)."""
        for d in self.fdiags:
            fcode, _severity, start, end = d[0], d[1], d[2], d[3]
            help_text = d[6] if len(d) > 6 else ""
            if fcode in _FRAME_IGNORED:
                continue
            if self.inside_construct(start, end):
                continue
            at = self.span(start, end)
            focus = self.focus(fcode, start, end, help_text)
            if focus is not None:
                at = focus
            if fcode == "duplicate-key":
                if "in a map" in help_text:
                    # A map value is rejected whole; its keys are not read (ADR-006 section 2.1).
                    self.diags.append(
                        Diagnostic.error(
                            code.VALUE_MAP,
                            at,
                            "a nested map has no Cypher type; write its entries as separate properties",
                        )
                    )
                else:
                    self.diags.append(
                        Diagnostic.error(code.KEY_DUPLICATE, at, "a key is repeated in one record")
                    )
            elif fcode == "duplicate-definition":
                self.diags.append(
                    Diagnostic.error(
                        code.ID_DUPLICATE_DEFINITION,
                        at,
                        "this element is defined twice; define it once and refer to it elsewhere by its identifier",
                    )
                )
            elif fcode == "endpoint-conflict":
                self.diags.append(
                    Diagnostic.error(
                        code.ID_ENDPOINTS_DIFFER,
                        at,
                        "this relationship connects different nodes than its first appearance",
                    )
                )
            elif fcode == "containment-cycle":
                self.diags.append(
                    Diagnostic.error(
                        code.ID_KIND_CONFLICT,
                        at,
                        "an identifier was first used as a node and cannot be used as the other kind",
                    )
                )
            elif fcode == "unresolved-member":
                self.diags.append(
                    Diagnostic.error(code.CONSTRUCT_SUBJECT_PATTERN, at, "subject patterns are not supported")
                )
            elif fcode == "nesting-too-deep":
                self.diags.append(
                    Diagnostic.error(
                        code.CONSTRUCT_UNSUPPORTED,
                        at,
                        "patterns nested this deeply are not supported; flatten the document",
                    )
                )
            elif fcode == "invalid-value":
                text = self.src.data[start:end].decode("utf-8", "replace")
                self.diags.append(
                    Diagnostic.error(
                        code.CONSTRUCT_UNSUPPORTED,
                        at,
                        f"the value `{_abbreviate(text)}` is not supported",
                    )
                )
            else:
                # A frame error the profile does not know is never silently accepted.
                if _severity == "error":
                    self.diags.append(
                        Diagnostic.error(code.CONSTRUCT_UNSUPPORTED, at, f"unsupported ({fcode})")
                    )
