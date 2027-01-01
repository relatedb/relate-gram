"""Source positions and the diagnostics every check, load and export reports (ports src/diagnostics.rs)."""

from __future__ import annotations

import bisect
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Span:
    """A range of the source: byte offsets plus the 1-based line and column of the start.

    The column counts bytes from the start of the line (ADR-007 section 2.2).
    """

    start: int
    end: int
    line: int
    column: int


class LineIndex:
    """Maps byte offsets of a text to lines and columns.

    `base` is added to every reported offset (the length of a byte order mark skipped before reading).
    """

    def __init__(self, text: bytes, base: int = 0) -> None:
        starts = [0]
        for i, b in enumerate(text):
            if b == 0x0A:
                starts.append(i + 1)
        self._starts = starts
        self._base = base

    def span(self, start: int, end: int) -> Span:
        line = bisect.bisect_right(self._starts, start) - 1
        return Span(start + self._base, end + self._base, line + 1, start - self._starts[line] + 1)


ERROR = "error"
WARNING = "warning"


@dataclass(frozen=True)
class Diagnostic:
    """One error or warning. `span` is None when the source text is not at fault."""

    code: str
    severity: str
    message: str
    span: Span | None = None
    related: tuple[tuple[str, Span], ...] = field(default=())

    @staticmethod
    def error(code: str, span: Span | None, message: str) -> "Diagnostic":
        return Diagnostic(code, ERROR, message, span)

    @staticmethod
    def warning(code: str, span: Span | None, message: str) -> "Diagnostic":
        return Diagnostic(code, WARNING, message, span)

    def with_related(self, label: str, span: Span) -> "Diagnostic":
        return Diagnostic(self.code, self.severity, self.message, self.span, self.related + ((label, span),))

    def is_error(self) -> bool:
        return self.severity == ERROR

    def __str__(self) -> str:
        if self.span is not None:
            return f"{self.severity}[{self.code}] {self.span.line}:{self.span.column}: {self.message}"
        return f"{self.severity}[{self.code}]: {self.message}"


# The stable diagnostic codes (docs/supported-gram.md).
INPUT_ENCODING = "input.encoding"
PARSE_ERROR = "parse.error"
PARSE_MISSING = "parse.missing"
CONSTRUCT_ANNOTATION = "construct.annotation"
CONSTRUCT_SUBJECT_PATTERN = "construct.subject-pattern"
CONSTRUCT_DOUBLE_COLON = "construct.double-colon"
CONSTRUCT_UNSUPPORTED = "construct.unsupported"
REL_UNDIRECTED = "rel.undirected"
REL_BIDIRECTIONAL = "rel.bidirectional"
REL_ARROW_FAMILY = "rel.arrow-family"
REL_NO_TYPE = "rel.no-type"
REL_MANY_LABELS = "rel.many-labels"
VALUE_RANGE = "value.range"
VALUE_MEASUREMENT = "value.measurement"
VALUE_MAP = "value.map"
VALUE_OCTAL = "value.octal"
VALUE_INTEGER_RANGE = "value.integer-range"
VALUE_DECIMAL = "value.decimal"
VALUE_DECIMAL_PRECISION = "value.decimal-precision"
VALUE_ARRAY_MIXED = "value.array-mixed"
VALUE_TAG_DROPPED = "value.tag-dropped"
VALUE_TAG_UNKNOWN = "value.tag-unknown"
VALUE_STRING_UNQUOTED = "value.string-unquoted"
VALUE_STRING_BACKTICKED = "value.string-backticked"
VALUE_TAG_CONTENT = "value.tag-content"
KEY_DUPLICATE = "key.duplicate"
KEY_EMPTY = "key.empty"
KEY_RESERVED = "key.reserved"
ID_KIND_CONFLICT = "id.kind-conflict"
ID_DUPLICATE_DEFINITION = "id.duplicate-definition"
ID_ENDPOINTS_DIFFER = "id.endpoints-differ"
ID_REL_NEVER_DEFINED = "id.rel-never-defined"
ID_REFERENCE_ONLY = "id.reference-only"
ID_PROPERTY_MISSING = "id.property-missing"
MATCH_KIND_DIFFERS = "match.kind-differs"
MATCH_TYPE_DIFFERS = "match.type-differs"
MATCH_DB_DUPLICATE = "match.db-duplicate"
FILE_KIND = "file.kind"
FILE_RECORD_NOT_STORED = "file.record-not-stored"
FILE_DUPLICATE_RECORD = "file.duplicate-record"
HEADER_TYPE_CONFLICT = "header.type-conflict"
HEADER_RESERVED_KEY = "header.reserved-key"
ID_COUNTER_WITHOUT_BASE = "id.counter-without-base"
LAYOUT_ROOT = "layout.root"
ID_UNDEFINED_REFERENCE = "id.undefined-reference"
LOAD_ANONYMOUS = "load.anonymous"
LOAD_IN_TRANSACTION = "load.in-transaction"
LOAD_DATABASE_ERROR = "load.database-error"
EXPORT_CONFIG = "export.config"
EXPORT_ID_MISSING = "export.id-missing"
EXPORT_ID_UNUSABLE = "export.id-unusable"
EXPORT_ID_DUPLICATE = "export.id-duplicate"
EXPORT_VALUE = "export.value"
EXPORT_KEY_RESERVED = "export.key-reserved"
EXPORT_IN_TRANSACTION = "export.in-transaction"

# Every code, for tests that check coverage.
ALL = (
    INPUT_ENCODING,
    PARSE_ERROR,
    PARSE_MISSING,
    CONSTRUCT_ANNOTATION,
    CONSTRUCT_SUBJECT_PATTERN,
    CONSTRUCT_DOUBLE_COLON,
    CONSTRUCT_UNSUPPORTED,
    REL_UNDIRECTED,
    REL_BIDIRECTIONAL,
    REL_ARROW_FAMILY,
    REL_NO_TYPE,
    REL_MANY_LABELS,
    VALUE_RANGE,
    VALUE_MEASUREMENT,
    VALUE_MAP,
    VALUE_OCTAL,
    VALUE_INTEGER_RANGE,
    VALUE_DECIMAL,
    VALUE_DECIMAL_PRECISION,
    VALUE_ARRAY_MIXED,
    VALUE_TAG_DROPPED,
    VALUE_TAG_UNKNOWN,
    VALUE_STRING_UNQUOTED,
    VALUE_STRING_BACKTICKED,
    VALUE_TAG_CONTENT,
    KEY_DUPLICATE,
    KEY_EMPTY,
    KEY_RESERVED,
    ID_KIND_CONFLICT,
    ID_DUPLICATE_DEFINITION,
    ID_ENDPOINTS_DIFFER,
    ID_REL_NEVER_DEFINED,
    ID_REFERENCE_ONLY,
    ID_PROPERTY_MISSING,
    MATCH_KIND_DIFFERS,
    MATCH_TYPE_DIFFERS,
    MATCH_DB_DUPLICATE,
    FILE_KIND,
    FILE_RECORD_NOT_STORED,
    FILE_DUPLICATE_RECORD,
    HEADER_TYPE_CONFLICT,
    HEADER_RESERVED_KEY,
    ID_COUNTER_WITHOUT_BASE,
    LAYOUT_ROOT,
    ID_UNDEFINED_REFERENCE,
    LOAD_ANONYMOUS,
    LOAD_IN_TRANSACTION,
    LOAD_DATABASE_ERROR,
    EXPORT_CONFIG,
    EXPORT_ID_MISSING,
    EXPORT_ID_UNUSABLE,
    EXPORT_ID_DUPLICATE,
    EXPORT_VALUE,
    EXPORT_KEY_RESERVED,
    EXPORT_IN_TRANSACTION,
)
