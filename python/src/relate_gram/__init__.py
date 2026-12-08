"""relate-gram for Python: load gram into Relate, export a database as gram (ADR-017)."""

from .check import check
from .diagnostics import Diagnostic, LineIndex, Span
from .export import ExportFailure, export, normalize
from .load import load
from .report import CheckReport, LoadCounts, LoadFailure, LoadReport
from .settings import ExportSettings, IdentityMode, LoadSettings, TagPolicy

__version__ = "0.1.0"

__all__ = [
    "check",
    "load",
    "export",
    "normalize",
    "CheckReport",
    "LoadReport",
    "LoadCounts",
    "LoadFailure",
    "ExportFailure",
    "LoadSettings",
    "ExportSettings",
    "IdentityMode",
    "TagPolicy",
    "Diagnostic",
    "LineIndex",
    "Span",
]
