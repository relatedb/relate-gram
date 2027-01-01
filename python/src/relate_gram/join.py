"""The join rules: several files read as one graph in one identifier space (ADR-020; ports
`check_set_with` in src/strict.rs, without layout directories and `--require-ids`, which only the
command takes).
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import gram_frame

from . import diagnostics as code
from .diagnostics import Diagnostic, LineIndex, Span
from .profile import LoadPlan, Source, build
from .read import BOM, Malformed, read
from .settings import LoadSettings


@dataclass(frozen=True)
class InputFile:
    """One file: its name (for messages and the file-kind check) and its content."""

    name: str
    data: "bytes | str"

    @property
    def bytes(self) -> bytes:
        return self.data.encode("utf-8") if isinstance(self.data, str) else bytes(self.data)


@dataclass(frozen=True)
class SetDiagnostic:
    """A diagnostic and the file it belongs to: its number among the files given."""

    input: int
    diagnostic: Diagnostic


@dataclass(frozen=True)
class _Place:
    input: int
    span: Span


@dataclass
class Lowering:
    """What one parse of a file gives."""

    data: bytes
    rows: list
    provenance: object


def record_range(data: bytes, rows: list, provenance) -> "tuple[int, int] | None":
    """The source range of the file's header record, when it has one."""
    if not provenance.rows or not rows:
        return None
    at = provenance.rows[0].record_span
    if at is None and not rows[0][2].entries:
        return None
    return tuple(at) if at is not None else (0, 0)


def _lower(data: bytes, settings: LoadSettings) -> "tuple[LoadPlan, Lowering]":
    """`read` and the lowering it read, so a file is parsed once."""
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        read(data, settings)  # raises with the position
        raise
    rows, fdiags, provenance = gram_frame.lower_with_provenance(text)
    if any(d.code in ("syntax-error", "missing-token") for d in fdiags):
        read(data, settings)  # raises with the diagnostics
    plan = build(rows, fdiags, provenance, Source(data), settings)
    return plan, Lowering(data, rows, provenance)


def check_set(
    files: list[InputFile], settings: LoadSettings, header_at: "str | None", seen
) -> list[SetDiagnostic]:
    """Check `files` as one graph. `seen(index, lowering)` is called for each file that was read.

    `header_at` is where the graph's header record already is (a layout's root file).
    """
    out: list[SetDiagnostic] = []
    header = header_at
    plans: list["LoadPlan | None"] = []
    for i, file in enumerate(files):
        data = file.bytes
        s = LoadSettings(max_diagnostics=settings.max_diagnostics, file_name=file.name)
        try:
            plan, low = _lower(data, s)
        except Malformed as e:
            out += [SetDiagnostic(i, d) for d in e.diagnostics]
            plans.append(None)
            continue
        at = record_range(data, low.rows, low.provenance)
        if at is not None:
            base = len(BOM) if data.startswith(BOM) else 0
            span = LineIndex(data[base:], base).span(max(at[0] - base, 0), max(at[1] - base, 0))
            if header is None:
                header = f"{file.name}:{span.line}:{span.column}"
            else:
                out.append(
                    SetDiagnostic(
                        i,
                        Diagnostic.error(
                            code.FILE_DUPLICATE_RECORD,
                            span,
                            f"a second header record: the graph already has one, at {header}; a graph "
                            "read from several files has one header record",
                        ),
                    )
                )
        seen(i, low)
        plans.append(plan)

    def where(p: _Place) -> str:
        return f"{files[p.input].name}:{p.span.line}:{p.span.column}"

    def error(i: int, c: str, span: Span, message: str) -> None:
        out.append(SetDiagnostic(i, Diagnostic.error(c, span, message)))

    # Pass 1: kinds by first appearance, and definitions.
    first: dict[str, tuple[bool, _Place]] = {}
    node_defs: dict[str, _Place] = {}
    rel_defs: dict[str, tuple[_Place, "str | None", "str | None"]] = {}
    for i, plan in enumerate(plans):
        if plan is None:
            continue
        for n in plan.nodes:
            key = n.key
            if key is None:
                continue
            place = _Place(i, n.span)
            seen_as = first.get(key)
            if seen_as is None:
                first[key] = (False, place)
            elif seen_as[0] and seen_as[1].input != i:
                error(
                    i,
                    code.ID_KIND_CONFLICT,
                    n.span,
                    f"`{key}` was first used as a relationship, at {where(seen_as[1])}, and cannot be used as a node",
                )
                continue
            if n.defined:
                d = node_defs.get(key)
                if d is None:
                    node_defs[key] = place
                elif d.input != i:
                    error(
                        i,
                        code.ID_DUPLICATE_DEFINITION,
                        n.span,
                        f"the node `{key}` is already defined at {where(d)}; define it once and refer to it "
                        f"elsewhere as `({key})`",
                    )
        for r in plan.rels:
            key = r.key
            if key is None:
                continue
            place = _Place(i, r.span)
            seen_as = first.get(key)
            if seen_as is None:
                first[key] = (True, place)
            elif not seen_as[0] and seen_as[1].input != i:
                error(
                    i,
                    code.ID_KIND_CONFLICT,
                    r.span,
                    f"`{key}` was first used as a node, at {where(seen_as[1])}, and cannot be used as a relationship",
                )
                continue
            if r.defined:
                d = rel_defs.get(key)
                if d is None:
                    rel_defs[key] = (place, plan.nodes[r.start].key, plan.nodes[r.end].key)
                elif d[0].input != i:
                    error(
                        i,
                        code.ID_DUPLICATE_DEFINITION,
                        r.span,
                        f"the relationship `{key}` is already defined at {where(d[0])}; define it once and "
                        f"refer to it elsewhere as `[{key}]`",
                    )

    # Pass 2: references, and what each file reported on its own.
    for i, plan in enumerate(plans):
        if plan is None:
            continue
        for d in plan.diagnostics:
            # Only a load cannot keep a text tag (ADR-025 section 2.3).
            if d.code == code.VALUE_TAG_DROPPED:
                continue
            if d.code == code.ID_REL_NEVER_DEFINED:
                prefix = "the relationship `"
                if d.message.startswith(prefix) and d.message[len(prefix) :].rpartition("` is referenced")[0] in rel_defs:
                    continue  # defined in another file
            out.append(SetDiagnostic(i, d))
        for n in plan.nodes:
            key = n.key
            if key is not None and not n.defined and key not in node_defs and key not in rel_defs:
                error(
                    i,
                    code.ID_UNDEFINED_REFERENCE,
                    n.span,
                    f"`{key}` is referenced but no input defines it; define the node, or remove the "
                    f"reference (`({key} {{}})` defines a node with no content)",
                )
        for r in plan.rels:
            if r.key is None or r.defined or r.key not in rel_defs:
                continue
            place, start, end = rel_defs[r.key]
            s, e = plan.nodes[r.start].key, plan.nodes[r.end].key
            if s is None or e is None or s != start or e != end:
                error(
                    i,
                    code.ID_ENDPOINTS_DIFFER,
                    r.span,
                    f"this relationship connects different nodes than its definition at {where(place)}",
                )

    sort_diagnostics(out)
    return out


def sort_diagnostics(out: list[SetDiagnostic]) -> None:
    out.sort(key=lambda d: (d.input, d.diagnostic.span.start if d.diagnostic.span is not None else math.inf))
