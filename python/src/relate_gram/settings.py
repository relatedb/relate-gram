"""Settings for load and export (ports src/settings.rs)."""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class TagPolicy(Enum):
    """What a load does with a tag on a tagged string (ADR-006 section 2.3)."""

    WARN = "warn"
    ERROR = "error"


class IdentityMode(Enum):
    """How an export chooses element identifiers (ADR-002 section 2.1)."""

    AUTO = "auto"
    GENERATE = "generate"
    PROPERTY = "property"


@dataclass(frozen=True)
class LoadSettings:
    node_id_property: str | None = None
    relationship_id_property: str | None = None
    tags: TagPolicy = TagPolicy.WARN
    #: Cap on the errors and positions a report lists (ADR-007 section 2.2).
    max_diagnostics: int = 100
    #: The file's name, used only to check its kind (ADR-003 section 2.1).
    file_name: str | None = None


@dataclass(frozen=True)
class ExportSettings:
    identity: IdentityMode = IdentityMode.AUTO
    node_id_property: str | None = None
    relationship_id_property: str | None = None
