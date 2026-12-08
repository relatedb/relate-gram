"""The package under test, reached lazily so that a missing piece fails one case, not the runner.

The runner calls exactly: check, load, export, normalize, fix, FixOptions, Direction, OctalAs, LoadSettings,
ExportSettings from `relate_gram`, and the exception classes LoadFailure and ExportFailure.
"""

from __future__ import annotations

import importlib
import types


def _get(name: str, *modules: str):
    last: Exception | None = None
    for m in modules:
        try:
            got = getattr(importlib.import_module(m), name)
        except (ImportError, AttributeError) as e:
            last = e
            continue
        if isinstance(got, types.ModuleType):  # a submodule of the same name, not the API
            last = ImportError(f"{m}.{name} is a module")
            continue
        return got
    raise ImportError(f"relate_gram.{name} is not available: {last}")


def check():
    return _get("check", "relate_gram")


def load():
    return _get("load", "relate_gram")


def export():
    return _get("export", "relate_gram")


def fix():
    return _get("fix", "relate_gram")


def fix_failure():
    return _get("FixFailure", "relate_gram", "relate_gram.fix")


def load_failure():
    return _get("LoadFailure", "relate_gram", "relate_gram.load")


def export_failure():
    return _get("ExportFailure", "relate_gram", "relate_gram.export")
