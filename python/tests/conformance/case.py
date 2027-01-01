"""A case: `case.gram` and the files beside it (ADR-015 section 2.2; port of case.rs)."""

from __future__ import annotations

import enum
from dataclasses import dataclass, field
from pathlib import Path
from typing import Union

import gram_value as gv

from .gramread import CaseFileError, parse_gram_with_header, props_dict

Setting = Union[str, int, bool]


class Kind(enum.Enum):
    REJECT = "reject"
    LOAD = "load"
    EXPORT = "export"
    FIX = "fix"
    IDENTIFY = "identify"
    SUM = "sum"
    MERGE = "merge"
    PART = "part"
    NORMALIZE = "normalize"

    @property
    def dir(self) -> str:
        return self.value

    def files(self) -> tuple[tuple[str, ...], tuple[str, ...]]:
        """The files a case of this kind may hold, and which of them it must hold."""
        if self is Kind.REJECT:
            return ("case.gram", "input.txt", "input.bin", "start.cypher"), ("case.gram",)
        if self is Kind.LOAD:
            return (
                ("case.gram", "input.txt", "expected.gram", "start.cypher", "exported.txt"),
                ("case.gram", "input.txt", "expected.gram"),
            )
        if self is Kind.EXPORT:
            return ("case.gram", "start.cypher", "exported.txt"), ("case.gram", "start.cypher")
        if self is Kind.IDENTIFY:
            return ("case.gram", "input.txt", "identified.txt", "mapping.txt"), ("case.gram", "input.txt")
        if self in (Kind.SUM, Kind.MERGE, Kind.PART):
            inputs = ("input-1.txt", "input-2.txt", "input-3.txt")
            return ("case.gram", *inputs, "composed.txt"), ("case.gram", "input-1.txt")
        if self is Kind.NORMALIZE:
            inputs = ("input.txt", "input-1.txt", "input-2.txt", "input-3.txt")
            return ("case.gram", *inputs, "normalized.txt"), ("case.gram",)
        return ("case.gram", "input.txt", "fixed.txt"), ("case.gram", "input.txt", "fixed.txt")


ALL_KINDS = (
    Kind.REJECT,
    Kind.LOAD,
    Kind.EXPORT,
    Kind.FIX,
    Kind.IDENTIFY,
    Kind.SUM,
    Kind.MERGE,
    Kind.PART,
    Kind.NORMALIZE,
)


@dataclass(frozen=True)
class Diag:
    """An expected diagnostic: a code, and (line, column, byte offset) when it has a position."""

    code: str
    position: tuple[int, int, int] | None = None


@dataclass
class Expectation:
    """`kind` is Error, Warning, Remaining, Counts or Applied."""

    kind: str
    diag: Diag | None = None
    counts: dict[str, int] | None = None
    code: str | None = None
    count: int | None = None


@dataclass
class Case:
    kind: Kind
    id: str
    dir: Path
    requires: list[str]
    settings: dict[str, Setting]
    transaction: bool
    expectations: list[Expectation] = field(default_factory=list)

    @property
    def name(self) -> str:
        return f"{self.kind.dir}/{self.id}"

    def _diags(self, kind: str) -> list[Diag]:
        return [e.diag for e in self.expectations if e.kind == kind and e.diag is not None]

    def errors(self) -> list[Diag]:
        return self._diags("Error")

    def warnings(self) -> list[Diag]:
        return self._diags("Warning")

    def remaining(self) -> list[Diag]:
        return self._diags("Remaining")

    def counts(self) -> dict[str, int] | None:
        for e in self.expectations:
            if e.kind == "Counts":
                return e.counts
        return None

    def applied(self) -> list[tuple[str, int]]:
        return [(e.code, e.count) for e in self.expectations if e.kind == "Applied"]


COUNTS_KEYS = (
    "nodesCreated",
    "nodesUpdated",
    "relationshipsCreated",
    "relationshipsUpdated",
    "elementsWithoutIdentifier",
    "referenceOnlyNodes",
    "tagsDropped",
    "annotationsOnNodes",
    "annotationsOnRelationships",
    "total",
)


def text_of(v) -> str | None:
    return v.value if isinstance(v, gv.StringValue) else None


def setting_of(v) -> Setting | None:
    if isinstance(v, gv.StringValue):
        return v.value
    if isinstance(v, gv.BooleanValue):
        return v.value
    if isinstance(v, gv.IntegerValue):
        return v.value
    return None


def _int_prop(props: dict, key: str) -> int | None:
    v = props.get(key)
    if v is None:
        return None
    if isinstance(v, gv.IntegerValue) and v.value >= 0:
        return v.value
    raise CaseFileError(f"`{key}` must be a non-negative integer, found {v!r}")


def diag_of(label: str, props: dict) -> Diag:
    code = text_of(props.get("code"))
    if code is None:
        raise CaseFileError(f"{label} needs a `code`")
    line, column, offset = (_int_prop(props, k) for k in ("line", "column", "offset"))
    if line is not None and column is not None and offset is not None:
        position = (line, column, offset)
    elif line is None and column is None and offset is None:
        position = None
    else:
        raise CaseFileError(f"{label} `{code}` needs all of `line`, `column` and `offset`, or none")
    for k in props:
        if k not in ("code", "line", "column", "offset"):
            raise CaseFileError(f"{label} has an unknown key `{k}`")
    return Diag(code, position)


def parse_case(kind: Kind, id: str, text: str) -> Case:
    """Read the text of a `case.gram`. The error names the case."""
    try:
        return _parse_case(kind, id, text)
    except CaseFileError as e:
        raise CaseFileError(f"case {kind.dir}/{id}: {e}") from None


def _parse_case(kind: Kind, id: str, text: str) -> Case:
    try:
        header, patterns = parse_gram_with_header(text)
    except CaseFileError as e:
        raise CaseFileError(f"case.gram does not parse: {e}") from None
    if header is None:
        raise CaseFileError("case.gram has no header record with `requires`")
    requires = None
    settings: dict[str, Setting] = {}
    transaction = False
    for k, v in header.entries:
        if k == "requires" and isinstance(v, gv.ArrayValue):
            names = []
            for i in v.items:
                t = text_of(i)
                if t is None:
                    raise CaseFileError("`requires` holds only names")
                names.append(t)
            requires = names
        elif k == "settings" and isinstance(v, gv.MapValue):
            for sk, sv in v.entries:
                s = setting_of(sv)
                if s is None:
                    raise CaseFileError(f"setting `{sk}` must be a string, integer or boolean")
                settings[sk] = s
        elif k == "transaction" and isinstance(v, gv.BooleanValue):
            transaction = v.value
        else:
            raise CaseFileError(f"unknown or ill-typed header key `{k}`")
    if requires is None:
        raise CaseFileError("case.gram has no `requires`")
    expectations = []
    for p in patterns:
        s = p.value
        labels = sorted(s.labels)
        if len(labels) != 1:
            raise CaseFileError(f"an expectation node has exactly one label, found {labels}")
        label = labels[0]
        props = props_dict(s.properties)
        if label in ("Error", "Warning", "Remaining"):
            expectations.append(Expectation(label, diag=diag_of(label, props)))
        elif label == "Counts":
            m: dict[str, int] = {}
            for k, v in props.items():
                if k not in COUNTS_KEYS:
                    raise CaseFileError(f"Counts has an unknown key `{k}`")
                if not isinstance(v, gv.IntegerValue):
                    raise CaseFileError(f"Counts `{k}` must be an integer, found {v!r}")
                m[k] = v.value
            expectations.append(Expectation("Counts", counts=m))
        elif label == "Applied":
            code = text_of(props.get("code"))
            if code is None:
                raise CaseFileError("Applied needs a `code`")
            c = props.get("count")
            if not isinstance(c, gv.IntegerValue):
                raise CaseFileError("Applied needs an integer `count`")
            expectations.append(Expectation("Applied", code=code, count=c.value))
        else:
            raise CaseFileError(f"unknown label `{label}`")
    return Case(kind, id, Path(), requires, settings, transaction, expectations)


def read_case(dir: Path, kind: Kind, id: str) -> Case:
    """Read a case directory: check its files against its kind, then read `case.gram`."""
    allowed, required = kind.files()
    present = [p.name for p in dir.iterdir()]
    for f in present:
        if f not in allowed:
            raise CaseFileError(f"case {kind.dir}/{id}: the file `{f}` is not used by a `{kind.dir}` case")
    for r in required:
        if r == "input.txt" and kind is Kind.REJECT:
            continue
        if r not in present:
            raise CaseFileError(f"case {kind.dir}/{id}: the file `{r}` is missing")
    if kind is Kind.REJECT and "input.txt" not in present and "input.bin" not in present:
        raise CaseFileError(f"case reject/{id}: the text under test (`input.txt` or `input.bin`) is missing")
    case = parse_case(kind, id, (dir / "case.gram").read_text(encoding="utf-8"))
    case.dir = dir
    return case
