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
