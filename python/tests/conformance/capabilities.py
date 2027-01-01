"""Capabilities decide which cases apply (ADR-015 section 2.6; port of capabilities.rs).

The probes come from `conformance/capabilities.gram` and run at start-up; a declared file may only
remove one. The package declares check, load and export, not fix.
"""

from __future__ import annotations

from . import db
from .case import Case, Kind, text_of
from .gramread import CaseFileError, parse_gram_with_header, props_dict


def _nodes(text: str) -> list[dict]:
    _, patterns = parse_gram_with_header(text)
    return [props_dict(p.value.properties) for p in patterns]


def probe(text: str) -> set[str]:
    """The names this implementation supports, found by running each probe."""
    present: set[str] = set()
    for props in _nodes(text):
        name = text_of(props.get("name"))
        if name is None:
            raise CaseFileError("a Capability needs a `name`")
        how = text_of(props.get("how"))
        if how is None:
            raise CaseFileError(f"capability `{name}` needs `how`")
        if how == "cypher":
            q = text_of(props.get("probe"))
            if q is None:
                raise CaseFileError(f"capability `{name}` needs a `probe`")
            try:
                db.query(db.fresh(""), q)
                ok = True
            except Exception:
                ok = False
        elif how == "transaction":
            try:
                conn = db.fresh("")
                db.begin(conn)
                db.end(conn)
                ok = True
            except Exception:
                ok = False
        elif how in ("reader", "declared"):
            ok = True  # a property of the runner's gram reader; the operations this runner offers
        else:
            raise CaseFileError(f"capability `{name}`: unknown `how` `{how}`")
        if ok:
            present.add(name)
    return present


def apply_declared(present: set[str], declared: str) -> set[str]:
    """Apply a declared file: `(:Capability {name, supported: false, reason})` removes a capability.
    Claiming one the probes did not find, or removing without a reason, is refused."""
    out = set(present)
    for props in _nodes(declared):
        name = text_of(props.get("name"))
        if name is None:
            raise CaseFileError("a Capability needs a `name`")
        sup = props.get("supported")
        value = getattr(sup, "value", None) if sup is not None and sup.kind == "boolean" else None
        if value is False:
            if text_of(props.get("reason")) is None:
                raise CaseFileError(f"removing `{name}` needs a `reason`")
            out.discard(name)
        elif value is True and name not in present:
            raise CaseFileError(
                f"`{name}` cannot be added by a declared file: only a probe can find it"
            )
        elif value is True:
            pass
        else:
            raise CaseFileError(f"capability `{name}` needs `supported: true` or `false`")
    return out


def applicable(requires: list[str], present: set[str]) -> bool:
    """A case applies when every requirement is met; `!name` requires the name to be absent."""
    return all((r[1:] not in present) if r.startswith("!") else (r in present) for r in requires)


def operations(case: Case) -> list[str]:
    """The operations a case runs (ADR-015 section 2.6)."""
    if case.kind is Kind.REJECT:
        return ["check", "load"]
    if case.kind is Kind.LOAD:
        return ["load", "export"] if (case.dir / "exported.txt").exists() else ["load"]
    if case.kind is Kind.EXPORT:
        return ["export"]
    if case.kind is Kind.IDENTIFY:
        return ["identify"]
    if case.kind in (Kind.SUM, Kind.MERGE, Kind.PART, Kind.NORMALIZE):
        return [case.kind.value]
    return ["fix"]
