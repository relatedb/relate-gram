"""Finding the collection and its cases (port of collection.rs)."""

from __future__ import annotations

from pathlib import Path

from .case import Kind

#: The repository root: python/tests/conformance/collection.py is three levels below python/.
REPO = Path(__file__).resolve().parents[3]
PYTHON_DIR = REPO / "python"
TESTS_DIR = PYTHON_DIR / "tests"


def root() -> Path:
    """The `conformance/` directory of the repository."""
    return REPO / "conformance"


def cases(kind: Kind) -> list[tuple[str, Path]]:
    """The cases of one kind, by identifier, in order."""
    d = root() / kind.dir
    if not d.is_dir():
        return []
    return sorted((p.name, p) for p in d.iterdir() if p.is_dir())


def standard_start() -> str:
    """The standard starting database of a `reject` case (ADR-015 section 2.2)."""
    return (root() / "start.cypher").read_text(encoding="utf-8")
