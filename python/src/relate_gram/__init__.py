"""relate-gram for Python: load gram into Relate, export a database as gram (ADR-017)."""

from .check import check
from .compose import ComposeResult, Layout, Source, merge, part, sum
from .join import InputFile, SetDiagnostic
from .diagnostics import Diagnostic, LineIndex, Span
from .fix import Direction, Edit, Fix, FixFailure, FixOptions, FixResult, OctalAs, fix
from .export import ExportFailure, export, normalize
from .load import load
from .report import CheckReport, LoadCounts, LoadFailure, LoadReport
from .settings import ExportSettings, IdentityMode, LoadSettings, TagPolicy

__version__ = "0.2.0"

__all__ = [
    "check",
    "load",
    "export",
    "fix",
    "sum",
    "merge",
    "part",
    "ComposeResult",
    "Source",
    "InputFile",
    "Layout",
    "SetDiagnostic",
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
    "FixOptions",
    "FixResult",
    "FixFailure",
    "Fix",
    "Edit",
    "Direction",
    "OctalAs",
]
