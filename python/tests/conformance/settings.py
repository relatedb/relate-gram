"""`settings` of a case to the package's settings (ADR-015 section 2.2; port of settings.rs).

lowerCamelCase keys; an absent key means the package's default; an unknown or ill-typed key fails.
"""

from __future__ import annotations

from .gramread import CaseFileError

Settings = dict


def _string(s: Settings, key: str) -> str | None:
    if key not in s:
        return None
    v = s[key]
    if isinstance(v, str):
        return v
    raise CaseFileError(f"setting `{key}` must be a string, found {v!r}")


def _check_keys(s: Settings, allowed: tuple[str, ...], operation: str) -> None:
    for k in s:
        if k not in allowed:
            raise CaseFileError(f"`{k}` is not a setting of {operation}")


def load_settings(s: Settings):
    from relate_gram.settings import LoadSettings, TagPolicy

    _check_keys(s, ("nodeIdProperty", "relationshipIdProperty", "tags", "maxDiagnostics", "fileName"), "a load")
    kwargs: dict = {
        "node_id_property": _string(s, "nodeIdProperty"),
        "relationship_id_property": _string(s, "relationshipIdProperty"),
        "file_name": _string(s, "fileName"),
    }
    t = _string(s, "tags")
    if t is not None:
        if t not in ("warn", "error"):
            raise CaseFileError(f"setting `tags` is `warn` or `error`, found `{t}`")
        kwargs["tags"] = TagPolicy(t)
    if "maxDiagnostics" in s:
        v = s["maxDiagnostics"]
        if isinstance(v, bool) or not isinstance(v, int) or v < 0:
            raise CaseFileError(f"setting `maxDiagnostics` must be a non-negative integer, found {v!r}")
        kwargs["max_diagnostics"] = v
    return LoadSettings(**kwargs)


def export_settings(s: Settings):
    from relate_gram.settings import ExportSettings, IdentityMode

    _check_keys(s, ("identity", "nodeIdProperty", "relationshipIdProperty"), "an export")
    kwargs: dict = {
        "node_id_property": _string(s, "nodeIdProperty"),
        "relationship_id_property": _string(s, "relationshipIdProperty"),
    }
    i = _string(s, "identity")
    if i is not None:
        if i not in ("auto", "generate", "property"):
            raise CaseFileError(f"setting `identity` is `auto`, `generate` or `property`, found `{i}`")
        kwargs["identity"] = IdentityMode(i)
    return ExportSettings(**kwargs)


FIX_KEYS = ("relType", "direction", "octal", "annotate")


def split_fix(s: Settings) -> tuple[Settings, Settings]:
    """The keys the fixer reads, and the rest (a key only the loader reads, as `tags`, is passed on to
    the loader settings the fixer checks the text with)."""
    return {k: v for k, v in s.items() if k in FIX_KEYS}, {k: v for k, v in s.items() if k not in FIX_KEYS}


def fix_options(s: Settings):
    from relate_gram import Direction, FixOptions, OctalAs

    _check_keys(s, FIX_KEYS, "a fix")
    kwargs: dict = {"rel_type": _string(s, "relType")}
    d = _string(s, "direction")
    if d is not None:
        if d not in ("right", "left"):
            raise CaseFileError(f"setting `direction` is `right` or `left`, found `{d}`")
        kwargs["direction"] = Direction(d)
    o = _string(s, "octal")
    if o is not None:
        if o not in ("decimal", "octal"):
            raise CaseFileError(f"setting `octal` is `decimal` or `octal`, found `{o}`")
        kwargs["octal"] = OctalAs(o)
    if "annotate" in s:
        a = s["annotate"]
        if not isinstance(a, bool):
            raise CaseFileError(f"setting `annotate` must be a boolean, found {a!r}")
        kwargs["annotate"] = a
    return FixOptions(**kwargs)
