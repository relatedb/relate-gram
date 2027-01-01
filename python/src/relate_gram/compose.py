"""`sum`, `merge` and `part`: graphs combined and divided as text, with no database (ADR-024;
ports src/compose.rs).

An input is the text of one file, or a `Source`: the files of a directory. Each input is first
held to the join rules (ADR-020), its files are parsed into the elements of the multiline format,
and the elements of all inputs are then renamed (`sum`), combined by identifier (`merge`), or
divided into the partition files of a layout directory (`part`). Nothing is read from or written
to disk.
"""

from __future__ import annotations

from dataclasses import dataclass, field, replace

import gram_frame
import gram_value
from gram_value import (
    ArrayValue,
    BigDecimalValue,
    BigIntegerValue,
    BooleanValue,
    DecimalValue,
    IntegerValue,
    MeasurementValue,
    RangeValue,
    StringValue,
    TaggedValue,
)

from . import diagnostics as code
from . import layout
from .canonical import Chain, Document, Hop, Node, NoText, Prop, from_lowering, prop_of, write
from .comments import absorb
from .diagnostics import Diagnostic, LineIndex, Span
from .export import _unwrap, same_value, string_literal, without_text_tag
from .join import InputFile, SetDiagnostic, check_set, record_range, sort_diagnostics
from .read import BOM
from .settings import LoadSettings
from .typed import TEXT_TAGS


@dataclass(frozen=True)
class Source:
    """One input that is a directory: the files that hold elements, in the order they are read,
    and the root file when it is a layout directory."""

    files: list[InputFile]
    root: "InputFile | None" = None


@dataclass(frozen=True)
class Layout:
    """The files of a layout directory: the root file, and the partition files that have elements."""

    root: str
    files: list[tuple[str, str]]


@dataclass
class ComposeResult:
    """What an operation found and, unless it has errors, what it made."""

    #: `input` numbers the files of all inputs in order, each input's root file before its others.
    diagnostics: list[SetDiagnostic] = field(default_factory=list)
    #: The text of `sum` and `merge`.
    text: "str | None" = None
    #: The files of `part`.
    layout: "Layout | None" = None
    #: Identifiers `sum` renamed.
    renamed: int = 0
    #: Property values `merge` replaced with a different one.
    replaced_values: int = 0
    #: Relationship types `merge` replaced with a different one.
    replaced_types: int = 0

    def has_errors(self) -> bool:
        return any(d.diagnostic.is_error() for d in self.diagnostics)


@dataclass(frozen=True)
class _Place:
    """A file, and the bytes of it."""

    file: int
    at: "tuple[int, int]"


@dataclass
class _Read:
    units: list  # (file, unit)
    header: "tuple[_Place, list] | None"  # where, and the (key, value) pairs
    comments: "_Loose"


@dataclass
class _Loose:
    """The comments of the header record, of its keys, and after the last element."""

    record: list = field(default_factory=list)
    keys: list = field(default_factory=list)
    tail: list = field(default_factory=list)

    def take(self, doc: Document) -> None:
        absorb(self.record, doc.record_notes)
        self.keys += [(p.key, p.notes) for p in doc.record or []]
        absorb(self.tail, doc.tail)


def _combined_comments(read: list, record: "list[Prop] | None") -> "tuple[list, list]":
    """Put the comments of every input's header record on `record`, and return those of the record
    itself and of the end of the file. A comment of a key the result lacks stays with the record."""
    own: list = []
    tail: list = []
    by_key = {p.key: p for p in record or []}
    for r in read:
        absorb(own, r.comments.record)
        for key, notes in r.comments.keys:
            absorb(by_key[key].notes if key in by_key else own, notes)
        absorb(tail, r.comments.tail)
    return own, tail


def _root_comments(data: bytes) -> "Document | None":
    """The root file of a layout directory as a document, for its comments."""
    try:
        rows, _, provenance = gram_frame.lower_with_provenance(data.decode("utf-8"))
        return from_lowering(data, rows, provenance)
    except (UnicodeDecodeError, NoText):
        return None


class _Files:
    """The files of all inputs, for messages and positions."""

    def __init__(self) -> None:
        self.all: list[InputFile] = []
        self.lines: list[tuple[LineIndex, int]] = []

    def push(self, file: InputFile) -> None:
        data = file.bytes
        base = len(BOM) if data.startswith(BOM) else 0
        self.lines.append((LineIndex(data[base:], base), base))
        self.all.append(file)

    def span(self, p: _Place) -> Span:
        index, base = self.lines[p.file]
        return index.span(max(p.at[0] - base, 0), max(p.at[1] - base, 0))

    def at(self, p: _Place) -> str:
        s = self.span(p)
        return f"{self.all[p.file].name}:{s.line}:{s.column}"

    def error(self, p: _Place, c: str, message: str) -> SetDiagnostic:
        return SetDiagnostic(p.file, Diagnostic.error(c, self.span(p), message))

    def warning(self, p: _Place, c: str, message: str) -> SetDiagnostic:
        return SetDiagnostic(p.file, Diagnostic.warning(c, self.span(p), message))


def _read(sources: list[Source], settings: LoadSettings, open_: bool):
    """Read and gate every input. `open_` holds back the errors for references that no file of the
    input defines, which `merge` decides once the inputs are combined."""
    files = _Files()
    out: list[SetDiagnostic] = []
    read: list[_Read] = []
    for source in sources:
        header = None
        held = None
        loose = _Loose()
        if source.root is not None:
            doc = _root_comments(source.root.bytes)
            if doc is not None:
                loose.take(doc)
            index = len(files.all)
            files.push(source.root)
            out += [SetDiagnostic(index, d) for d in layout.check_root(source.root.bytes) if d.is_error()]
            held = source.root.name
            props = layout.root_header(source.root.bytes)
            if props:
                props.append(("kind", _unwrap(gram_value.string("property-graph"))))
                header = (_Place(index, (0, 0)), props)
        first = len(files.all)
        for f in source.files:
            files.push(f)
        units: list = []
        failures: list[SetDiagnostic] = []

        def seen(i, low) -> None:
            nonlocal header
            try:
                doc = from_lowering(low.data, low.rows, low.provenance)
                loose.take(doc)
                units.extend((first + i, u) for u in doc.units)
            except NoText as reason:
                failures.append(
                    SetDiagnostic(first + i, Diagnostic.error(code.CONSTRUCT_UNSUPPORTED, None, str(reason)))
                )
            if header is None:
                at = record_range(low.data, low.rows, low.provenance)
                if at is not None:
                    header = (_Place(first + i, at), list(low.rows[0][2].entries))

        errors = False
        for d in check_set(source.files, settings, held, seen):
            c = d.diagnostic.code
            if c in (code.FILE_RECORD_NOT_STORED, code.ID_REFERENCE_ONLY):
                continue
            if open_ and c in (code.ID_UNDEFINED_REFERENCE, code.ID_REL_NEVER_DEFINED):
                continue
            errors = errors or d.diagnostic.is_error()
            out.append(SetDiagnostic(d.input + first, d.diagnostic))
        # A file the check rejects has a reason of its own for having no text.
        if not errors:
            out += failures
        read.append(_Read(units, header, loose))
    return files, read, out


# --- walking the elements ------------------------------------------------------------------------


def _end_id(e) -> "str | None":
    return e if isinstance(e, str) else None


def _ends(u: Chain) -> list:
    """The `(start identifier, end identifier)` of each hop, following the arrows."""
    out = []
    left = u.start
    for h in u.hops:
        a, b = (h.to, left) if h.backward else (left, h.to)
        left = h.to
        out.append((_end_id(a), _end_id(b)))
    return out


def _identifiers(file: int, u):
    """Every identifier of a unit: `(identifier, place, names a relationship)`."""
    if isinstance(u, Node):
        if u.id is not None:
            yield u.id, _Place(file, u.pos), False
        return
    if isinstance(u.start, str):
        yield u.start, _Place(file, u.hops[0].pos if u.hops else (0, 0)), False
    for h in u.hops:
        if isinstance(h.to, str):
            yield h.to, _Place(file, h.pos), False
        if h.id is not None:
            yield h.id, _Place(file, h.pos), True


# --- sum: renaming -------------------------------------------------------------------------------

_DIGITS = frozenset("0123456789")


def _counter(ident: str) -> "tuple[str, str | None]":
    """`name#7` gives `("name", "7")`; anything else is the whole identifier and no counter. The
    digits are kept as text, so a counter has no largest value."""
    base, sep, digits = ident.rpartition("#")
    if sep and digits and digits[0] != "0" and digits != "1" and set(digits) <= _DIGITS:
        return base, digits
    return ident, None


def _next_number(digits: str) -> str:
    """The number after `digits`, in decimal (not `int`, which limits the length it converts)."""
    head = digits.rstrip("9")
    zeros = "0" * (len(digits) - len(head))
    if not head:
        return "1" + zeros
    return head[:-1] + str(int(head[-1]) + 1) + zeros


class _Counters:
    """Free counters. For each base, a number known to be taken points at a later one to try, so
    that a run of taken numbers is walked once and not once for every collision."""

    def __init__(self) -> None:
        self.skip: dict[str, dict[str, str]] = {}

    def free(self, base: str, after: str, taken: set) -> str:
        skip = self.skip.setdefault(base, {})
        n = _next_number(after)
        walked = []
        while True:
            later = skip.get(n)
            if later is None:
                candidate = f"{base}#{n}"
                if candidate not in taken:
                    break
                later = _next_number(n)
            walked.append(n)
            n = later
        for w in walked:
            skip[w] = n
        return candidate


def _rename_unit(u, names: dict) -> None:
    def apply(ident):
        return names.get(ident, ident) if isinstance(ident, str) else ident

    if isinstance(u, Node):
        u.id = apply(u.id)
        return
    u.start = apply(u.start)
    for h in u.hops:
        h.id = apply(h.id)
        h.to = apply(h.to)


def _rename(files: _Files, read: list[_Read], out: list) -> int:
    """Give every identifier that an earlier input already uses a new one (ADR-024 section 2.2)."""
    # Every identifier of every input is reserved before any new one is chosen.
    taken = {ident for r in read for f, u in r.units for ident, _, _ in _identifiers(f, u)}
    originals = set(taken)
    earlier: set = set()
    renamed = 0
    counters = _Counters()
    for r in read:
        ids: dict = {}
        starts: dict = {}
        for f, u in r.units:
            for ident, at, _ in _identifiers(f, u):
                ids.setdefault(ident, at)
            if isinstance(u, Chain):
                for h, (from_, _) in zip(u.hops, _ends(u)):
                    if h.id is not None and from_ is not None:
                        starts[h.id] = from_
        names: dict = {}
        # In order, so that a node is named before the relationships that start at it.
        for ident in sorted(ids):
            wanted = None
            from_ = starts.get(ident)
            if from_ is not None and from_ in names and ident.startswith(from_ + "~"):
                wanted = f"{names[from_]}~{ident[len(from_) + 1:]}"
            elif ident in earlier:
                wanted = ident
            if wanted is None:
                continue
            new = wanted
            if wanted in taken:
                base, n = _counter(wanted)
                new = counters.free(base, n or "1", taken)
                if n is not None and base not in originals:
                    out.append(
                        files.warning(
                            ids[ident],
                            code.ID_COUNTER_WITHOUT_BASE,
                            f"`{wanted}` is in use, so it became `{new}`; no input has `{base}`, "
                            "so the number may be part of the name",
                        )
                    )
            taken.add(new)
            names[ident] = new
        earlier.update(ids)
        renamed += len(names)
        for _, u in r.units:
            _rename_unit(u, names)
    return renamed


# --- combining elements --------------------------------------------------------------------------


@dataclass
class _Rel:
    """The relationship of one identifier, across the files and inputs that mention it."""

    at: _Place
    input: int
    defined: bool
    hop: Hop
    start: object


class _Graph:
    def __init__(self) -> None:
        self.nodes: dict[str, Node] = {}
        self.rels: dict[str, _Rel] = {}
        #: Identified relationships of chains through anonymous nodes: input, place, defined.
        self.chained: dict[str, list] = {}
        #: The first place each node identifier appears.
        self.mentions: dict[str, _Place] = {}
        #: Identifiers of nodes written as statements of their own.
        self.standalone: set = set()
        #: Anonymous elements and chains through anonymous nodes, as written.
        self.rest: list = []
        self.replaced_values = 0
        self.replaced_types = 0

    def unite(self, into: list[Prop], new: list[Prop]) -> None:
        """A later value replaces an earlier one whole."""
        at = {p.key: i for i, p in enumerate(into)}
        for p in new:
            i = at.get(p.key)
            if i is None:
                at[p.key] = len(into)
                into.append(p)
            else:
                notes = into[i].notes
                absorb(notes, p.notes)
                # Values that differ only in a text tag are one value (ADR-025 section 2.3).
                united = same_value(into[i].text, p.text)
                if united is not None:
                    into[i].text = united
                elif into[i] != p:
                    self.replaced_values += 1
                    into[i] = p
                into[i].notes = notes

    def node(self, n: Node) -> None:
        self.standalone.add(n.id)
        have = self.nodes.get(n.id)
        if have is None:
            self.nodes[n.id] = n
            return
        have.labels += [label for label in n.labels if label not in have.labels]
        self.unite(have.props, n.props)
        have.defined = have.defined or n.defined
        absorb(have.notes, n.notes)

    def rel(self, files: _Files, input: int, at: _Place, start, hop: Hop, out: list) -> None:
        ident = hop.id
        defined = hop.ty is not None
        chained = self.chained.get(ident)
        if chained is not None and chained[0] != input:
            out.append(_endpoints_differ(files, at, ident, chained[1]))
            return
        have = self.rels.get(ident)
        if have is None:
            self.rels[ident] = _Rel(at, input, defined, hop, start)
            return

        def same(a, b) -> bool:
            return isinstance(a, str) and a == b

        # Within one input the join rules have already compared the two.
        if have.input != input and not (same(have.start, start) and same(have.hop.to, hop.to)):
            out.append(_endpoints_differ(files, at, ident, have.at))
            return
        have.input = input
        if not defined:
            absorb(have.hop.notes, hop.notes)
            self.unite(have.hop.props, hop.props)
            return
        if not have.defined:
            notes = have.hop.notes
            absorb(notes, hop.notes)
            hop.notes = notes
            have.at, have.start, have.hop, have.defined = at, start, hop, True
            return
        absorb(have.hop.notes, hop.notes)
        if have.hop.ty != hop.ty:
            self.replaced_types += 1
            have.hop.ty = hop.ty
        self.unite(have.hop.props, hop.props)

    def chain(self, files: _Files, input: int, file: int, hops: list, out: list) -> None:
        """The identified relationships of a chain that stays as written: one that another input
        also mentions cannot be the same relationship, since an anonymous node matches no other."""
        for h in hops:
            if h.id is None:
                continue
            at = _Place(file, h.pos)
            other = self.chained.get(h.id)
            if other is None and h.id in self.rels:
                other = [self.rels[h.id].input, self.rels[h.id].at]
            if other is not None and other[0] != input:
                out.append(_endpoints_differ(files, at, h.id, other[1]))
            else:
                have = self.chained.setdefault(h.id, [input, at, False])
                have[2] = have[2] or h.ty is not None

    def unresolved(self, files: _Files, out: list) -> None:
        """Warnings for what no input defines."""
        for ident in sorted(self.mentions):
            n = self.nodes.get(ident)
            if n is None or not n.defined:
                out.append(
                    files.warning(
                        self.mentions[ident],
                        code.ID_UNDEFINED_REFERENCE,
                        f"`{ident}` is referenced but no input defines it",
                    )
                )
        single = [(i, r.at, r.defined) for i, r in sorted(self.rels.items())]
        chained = [(i, c[1], c[2]) for i, c in sorted(self.chained.items()) if i not in self.rels]
        for ident, at, defined in single + chained:
            if not defined:
                out.append(
                    files.warning(
                        at,
                        code.ID_REL_NEVER_DEFINED,
                        f"the relationship `{ident}` is referenced but no input defines it",
                    )
                )

    def units(self) -> list:
        units = list(self.rest)
        ends = {e for r in self.rels.values() for e in (r.start, r.hop.to) if isinstance(e, str)}
        # The first relationship naming each node, in identifier order, built when first needed.
        first: "dict | None" = None
        for ident in sorted(self.nodes):
            n = self.nodes[ident]
            # A reference to an undefined node is a statement only where nothing else names it.
            if n.defined or (ident in self.standalone and ident not in ends):
                units.append(n)
            elif n.notes:
                # The reference is not written, so its comments go to a relationship that names it.
                if first is None:
                    first = {}
                    for _, r in sorted(self.rels.items()):
                        first.setdefault(r.start, r)
                        first.setdefault(r.hop.to, r)
                if ident in first:
                    absorb(first[ident].hop.notes, n.notes)
        for ident in sorted(self.rels):
            r = self.rels[ident]
            r.hop.backward = False
            units.append(Chain(r.start, [r.hop]))
        return units


def _endpoints_differ(files: _Files, at: _Place, ident: str, first: _Place) -> SetDiagnostic:
    return files.error(
        at,
        code.ID_ENDPOINTS_DIFFER,
        f"this relationship connects different nodes than `{ident}` at {files.at(first)}",
    )


def _combine(files: _Files, read: list[_Read], out: list) -> _Graph:
    """Combine the elements of every input, in input order."""
    g = _Graph()
    # A node in one place and a relationship in another cannot be combined.
    kinds: dict = {}
    reported: set = set()
    for input, r in enumerate(read):
        for file, u in r.units:
            for ident, at, rel in _identifiers(file, u):
                known = kinds.get(ident)
                if known is None:
                    kinds[ident] = (rel, at, input)
                elif known[0] != rel and known[2] != input and ident not in reported:
                    reported.add(ident)
                    was, is_ = ("node", "relationship") if rel else ("relationship", "node")
                    out.append(
                        files.error(
                            at,
                            code.ID_KIND_CONFLICT,
                            f"`{ident}` was first used as a {was}, at {files.at(known[1])}, "
                            f"and cannot be used as a {is_}",
                        )
                    )
    for input, r in enumerate(read):
        for file, u in r.units:
            for ident, at, rel in _identifiers(file, u):
                if not rel:
                    g.mentions.setdefault(ident, at)
            if isinstance(u, Node):
                if u.id is None:
                    g.rest.append(u)
                else:
                    g.node(u)
            elif len(u.hops) == 1 and u.hops[0].id is not None:
                g.rel(files, input, _Place(file, u.hops[0].pos), u.start, u.hops[0], out)
            else:
                # A chain through anonymous nodes is written once; its identified relationships
                # still take part in the comparison of endpoints.
                g.chain(files, input, file, u.hops, out)
                g.rest.append(u)
    return g


# --- header records ------------------------------------------------------------------------------


def _type_of(v) -> str:
    """The type of a header value: a gram list holds one."""
    if isinstance(v, (IntegerValue, BigIntegerValue)):
        return "integer"
    if isinstance(v, (DecimalValue, BigDecimalValue)):
        return "float"
    if isinstance(v, BooleanValue):
        return "boolean"
    if isinstance(v, StringValue):
        return "string"
    if isinstance(v, TaggedValue):
        return "string" if v.tag in TEXT_TAGS else f"`{v.tag}` value"
    if isinstance(v, RangeValue):
        return "range"
    if isinstance(v, MeasurementValue):
        return "measurement"
    if isinstance(v, ArrayValue):
        return "list"
    return "map"


class _Conflict(Exception):
    def __init__(self, diagnostic: SetDiagnostic) -> None:
        super().__init__(diagnostic.diagnostic.message)
        self.diagnostic = diagnostic


def _written(files: _Files, key: str, at: _Place, v) -> Prop:
    try:
        return prop_of(key, v)
    except NoText as reason:
        raise _Conflict(files.error(at, code.CONSTRUCT_UNSUPPORTED, str(reason))) from None


def _accumulate(files: _Files, key: str, values: list) -> Prop:
    """The values one key has in the headers, combined as `sum` does (ADR-024 section 2.2)."""
    first_at, first_value = values[0]
    first = _written(files, key, first_at, first_value)
    one = replace(first)
    for at, v in values[1:]:
        nxt = _written(files, key, at, v)
        if one is not None:
            united = same_value(one.text, nxt.text)
            one = None if united is None else replace(one, text=united)
    if one is not None:
        return one

    def conflict(at: _Place, what: str) -> _Conflict:
        return _Conflict(
            files.error(
                at,
                code.HEADER_TYPE_CONFLICT,
                f"the header key `{key}` {what}, unlike its value at {files.at(first_at)}; "
                "one list holds one type",
            )
        )

    items: list = []
    #: The place of each value in `items`, by its text without a text tag.
    seen: dict = {}
    kind = None
    for at, v in values:
        for item in v.items if isinstance(v, ArrayValue) else [v]:
            is_ = _type_of(item)
            if isinstance(item, TaggedValue) and item.tag == "embedding":
                raise conflict(at, "is an `embedding` that differs")
            if isinstance(item, ArrayValue):
                raise conflict(at, "is a list of lists")
            if kind is not None and kind != is_:
                raise conflict(at, f"has type {is_} here and type {kind} before it")
            kind = is_
            plain = _written(files, key, at, without_text_tag(item)).text
            i = seen.get(plain)
            if i is None:
                seen[plain] = len(items)
                items.append(item)
            elif isinstance(item, TaggedValue):
                items[i] = item
    return _written(files, key, first_at, gram_value.array(items))


def _latest(files: _Files, key: str, values: list) -> Prop:
    """The value one key has in the headers where a later value wins. Values that differ only in a
    text tag are one value, which keeps its tag (ADR-025 section 2.3)."""
    one = _written(files, key, *values[0])
    for at, v in values[1:]:
        nxt = _written(files, key, at, v)
        united = same_value(one.text, nxt.text)
        one = nxt if united is None else replace(nxt, text=united)
    return one


def _header(files: _Files, read: list[_Read], is_sum: bool, out: list) -> "list[Prop] | None":
    """The header of the result: the keys of all inputs united. `sum` accumulates differing
    values; otherwise a later value wins. A header with no key but `kind` is the same as none."""
    keys: dict = {}
    for r in read:
        if r.header is None:
            continue
        place, props = r.header
        for k, v in props:
            keys.setdefault(k, []).append((place, v))
    if all(k == "kind" for k in keys):
        return None
    props = []
    for key in sorted(keys):
        values = keys[key]
        try:
            if is_sum and key != "kind":
                props.append(_accumulate(files, key, values))
            else:
                props.append(_latest(files, key, values))
        except _Conflict as c:
            out.append(c.diagnostic)
    return props


# --- the operations ------------------------------------------------------------------------------


def _sources(inputs) -> list[Source]:
    out = []
    for i, x in enumerate(inputs, 1):
        if isinstance(x, Source):
            out.append(x)
        elif isinstance(x, InputFile):
            out.append(Source([x]))
        elif isinstance(x, (str, bytes, bytearray)):
            out.append(Source([InputFile(f"input-{i}.gram", x)]))
        else:
            raise TypeError(f"an input is str, bytes, InputFile or Source, not {type(x).__name__}")
    return out


def _settings(settings: "LoadSettings | None") -> LoadSettings:
    settings = settings or LoadSettings()
    if settings.node_id_property is not None or settings.relationship_id_property is not None:
        raise ValueError(
            "the strict check does not take an identity property: a gram identifier resolves references "
            "within its own file when identity comes from a property"
        )
    return settings


def _has_errors(out: list) -> bool:
    return any(d.diagnostic.is_error() for d in out)


def _compose(inputs, settings, is_sum: bool) -> ComposeResult:
    if isinstance(inputs, (str, bytes, bytearray)):
        raise TypeError("inputs is a sequence of inputs, not one text")
    files, read, out = _read(_sources(inputs), _settings(settings), not is_sum)
    result = ComposeResult()
    if not _has_errors(out):
        record = _header(files, read, is_sum, out)
        record_notes, tail = _combined_comments(read, record)
        if is_sum:
            result.renamed = _rename(files, read, out)
        graph = _combine(files, read, out)
        if not is_sum:
            graph.unresolved(files, out)
        result.replaced_values = graph.replaced_values
        result.replaced_types = graph.replaced_types
        if not _has_errors(out):
            result.text = write(Document(graph.units(), record, record_notes, tail))
    sort_diagnostics(out)
    result.diagnostics = out
    return result


def sum(inputs, settings: "LoadSettings | None" = None) -> ComposeResult:  # noqa: A001 - the command's name
    """Every element of every input; an identifier that an earlier input uses is renamed."""
    return _compose(inputs, settings, True)


def merge(inputs, settings: "LoadSettings | None" = None) -> ComposeResult:
    """Every input as one graph; elements with the same identifier are one element."""
    return _compose(inputs, settings, False)


def _partition(u, files: int) -> int:
    """The partition of a unit (ADR-024 section 2.4). A node's key is its identifier, whole."""

    def of(ident):
        return 0 if ident is None else layout.partition_of(ident, files)

    if isinstance(u, Node):
        return of(u.id)
    if isinstance(u.start, Node) or any(isinstance(h.to, Node) for h in u.hops):
        return 0
    return of(_ends(u)[0][0])


def part(input, files: int = layout.DEFAULT_FILES, settings: "LoadSettings | None" = None) -> ComposeResult:
    """One input as a layout directory of `files` partition files."""
    if not layout.valid_files(files):
        raise ValueError(f"the number of files must be a power of two from 1 to {layout.MAX_FILES}")
    found, read, out = _read(_sources([input]), _settings(settings), False)
    result = ComposeResult()
    if not _has_errors(out):
        record = _header(found, read, False, out)
        record_notes, tail = _combined_comments(read, record)
        at = read[0].header[0] if read[0].header is not None else _Place(0, (0, 0))
        root = [
            Prop("kind", string_literal(layout.ROOT_KIND)),
            Prop("files", str(files)),
            Prop("partition", string_literal(layout.PARTITION_RULE)),
        ]
        for p in record or []:
            if p.key == "kind":
                absorb(record_notes, p.notes)
                continue
            if p.key in ("files", "partition"):
                out.append(
                    found.error(
                        at,
                        code.HEADER_RESERVED_KEY,
                        f"the header key `{p.key}` describes the layout in a root file; rename it",
                    )
                )
            else:
                root.append(p)
        graph = _combine(found, read, out)
        if not _has_errors(out):
            parts: dict[int, list] = {}
            for u in graph.units():
                parts.setdefault(_partition(u, files), []).append(u)
            result.layout = Layout(
                write(Document([], root, record_notes, tail)),
                [(layout.file_name(n, files), write(Document(parts[n]))) for n in sorted(parts)],
            )
    sort_diagnostics(out)
    result.diagnostics = out
    return result
