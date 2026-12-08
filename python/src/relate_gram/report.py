"""The reports of check and load (ports the types in src/lib.rs)."""

from __future__ import annotations

from dataclasses import dataclass, field

from .diagnostics import Diagnostic


@dataclass
class CheckReport:
    """The result of `check`: every error and warning, in source order."""

    diagnostics: list[Diagnostic] = field(default_factory=list)

    def has_errors(self) -> bool:
        return any(d.is_error() for d in self.diagnostics)


@dataclass
class LoadCounts:
    """What a successful load did."""

    nodes_created: int = 0
    nodes_updated: int = 0
    relationships_created: int = 0
    relationships_updated: int = 0
    #: Elements created without an identifier (ADR-004).
    elements_without_identifier: int = 0
    #: Nodes created only because they were referenced (ADR-001 section 2.3).
    reference_only_nodes: int = 0
    tags_dropped: int = 0


@dataclass
class LoadReport:
    """A successful load: warnings and counts."""

    diagnostics: list[Diagnostic] = field(default_factory=list)
    counts: LoadCounts = field(default_factory=LoadCounts)


class LoadFailure(Exception):
    """A failed load. The database is unchanged.

    `diagnostics` is up to `max_diagnostics` errors in source order, then up to that many warnings;
    `total` is how many errors were found before the cap.
    """

    def __init__(self, diagnostics: list[Diagnostic], total: int) -> None:
        super().__init__(f"the load failed with {total} diagnostic(s)")
        self.diagnostics = diagnostics
        self.total = total

    @classmethod
    def new(cls, diagnostics: list[Diagnostic], max_diagnostics: int) -> "LoadFailure":
        """Errors first (capped, with `total` their number), then warnings (capped)."""
        errors = [d for d in diagnostics if d.is_error()]
        warnings = [d for d in diagnostics if not d.is_error()]
        total = len(errors)
        return cls(errors[:max_diagnostics] + warnings[:max_diagnostics], total)
