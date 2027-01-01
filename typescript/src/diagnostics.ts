/** Source positions and the diagnostics every check, load and export reports (ports python/src/relate_gram/diagnostics.py; codes in docs/supported-gram.md). */

export type Severity = "error" | "warning";

/**
 * A range of the source: UTF-8 byte offsets (half-open, a byte order mark included) plus the 1-based line
 * and column of the start. The column counts bytes from the start of the line (ADR-007 section 2.2).
 */
export interface Span {
  start: number;
  end: number;
  line: number;
  column: number;
}

/** Maps byte offsets of a text to lines and columns. `base` is added to every reported offset (the length of a byte order mark skipped before reading). */
export class LineIndex {
  readonly #starts: number[];
  readonly #base: number;

  constructor(text: Uint8Array, base = 0) {
    const starts = [0];
    for (let i = 0; i < text.length; i++) if (text[i] === 0x0a) starts.push(i + 1);
    this.#starts = starts;
    this.#base = base;
  }

  span(start: number, end: number): Span {
    // the last line start that is <= start
    let lo = 0;
    let hi = this.#starts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (this.#starts[mid] <= start) lo = mid;
      else hi = mid - 1;
    }
    return { start: start + this.#base, end: end + this.#base, line: lo + 1, column: start - this.#starts[lo] + 1 };
  }
}

/** A secondary location of a diagnostic (for example where a duplicated identifier was first defined). */
export interface Related {
  label: string;
  line: number;
  column: number;
  offset: number;
  /** The end of the range, in the same offsets as `offset`. */
  end: number;
}

/**
 * `line` (1-based), `column` (1-based, counted in bytes from the start of the line) and `offset` (UTF-8
 * bytes from the start of the text, a byte order mark included) are all `null` when the source text is not at fault.
 */
export class Diagnostic {
  readonly code: string;
  readonly severity: Severity;
  readonly message: string;
  readonly span: Span | null;
  readonly line: number | null;
  readonly column: number | null;
  readonly offset: number | null;
  readonly related: readonly Related[];

  constructor(code: string, severity: Severity, message: string, span: Span | null = null, related: readonly Related[] = []) {
    this.code = code;
    this.severity = severity;
    this.message = message;
    this.span = span;
    this.line = span?.line ?? null;
    this.column = span?.column ?? null;
    this.offset = span?.start ?? null;
    this.related = related;
  }

  static error(code: string, span: Span | null, message: string): Diagnostic {
    return new Diagnostic(code, "error", message, span);
  }

  static warning(code: string, span: Span | null, message: string): Diagnostic {
    return new Diagnostic(code, "warning", message, span);
  }

  /** A copy with one more secondary location. */
  withRelated(label: string, span: Span): Diagnostic {
    const r: Related = { label, line: span.line, column: span.column, offset: span.start, end: span.end };
    return new Diagnostic(this.code, this.severity, this.message, this.span, [...this.related, r]);
  }

  isError(): boolean {
    return this.severity === "error";
  }

  toString(): string {
    return this.line !== null
      ? `${this.severity}[${this.code}] ${this.line}:${this.column}: ${this.message}`
      : `${this.severity}[${this.code}]: ${this.message}`;
  }
}

/** The stable diagnostic codes (docs/supported-gram.md). */
export const Code = {
  INPUT_ENCODING: "input.encoding",
  PARSE_ERROR: "parse.error",
  PARSE_MISSING: "parse.missing",
  CONSTRUCT_ANNOTATION: "construct.annotation",
  CONSTRUCT_SUBJECT_PATTERN: "construct.subject-pattern",
  CONSTRUCT_DOUBLE_COLON: "construct.double-colon",
  CONSTRUCT_UNSUPPORTED: "construct.unsupported",
  REL_UNDIRECTED: "rel.undirected",
  REL_BIDIRECTIONAL: "rel.bidirectional",
  REL_ARROW_FAMILY: "rel.arrow-family",
  REL_NO_TYPE: "rel.no-type",
  REL_MANY_LABELS: "rel.many-labels",
  VALUE_RANGE: "value.range",
  VALUE_MEASUREMENT: "value.measurement",
  VALUE_MAP: "value.map",
  VALUE_OCTAL: "value.octal",
  VALUE_INTEGER_RANGE: "value.integer-range",
  VALUE_DECIMAL: "value.decimal",
  VALUE_DECIMAL_PRECISION: "value.decimal-precision",
  VALUE_ARRAY_MIXED: "value.array-mixed",
  VALUE_TAG_DROPPED: "value.tag-dropped",
  VALUE_TAG_UNKNOWN: "value.tag-unknown",
  VALUE_STRING_UNQUOTED: "value.string-unquoted",
  VALUE_STRING_BACKTICKED: "value.string-backticked",
  VALUE_TAG_CONTENT: "value.tag-content",
  KEY_DUPLICATE: "key.duplicate",
  KEY_EMPTY: "key.empty",
  KEY_RESERVED: "key.reserved",
  ID_KIND_CONFLICT: "id.kind-conflict",
  ID_DUPLICATE_DEFINITION: "id.duplicate-definition",
  ID_ENDPOINTS_DIFFER: "id.endpoints-differ",
  ID_REL_NEVER_DEFINED: "id.rel-never-defined",
  ID_REFERENCE_ONLY: "id.reference-only",
  ID_UNDEFINED_REFERENCE: "id.undefined-reference",
  ID_COUNTER_WITHOUT_BASE: "id.counter-without-base",
  ID_PROPERTY_MISSING: "id.property-missing",
  MATCH_KIND_DIFFERS: "match.kind-differs",
  MATCH_TYPE_DIFFERS: "match.type-differs",
  MATCH_DB_DUPLICATE: "match.db-duplicate",
  FILE_KIND: "file.kind",
  FILE_RECORD_NOT_STORED: "file.record-not-stored",
  FILE_DUPLICATE_RECORD: "file.duplicate-record",
  HEADER_TYPE_CONFLICT: "header.type-conflict",
  HEADER_RESERVED_KEY: "header.reserved-key",
  LAYOUT_ROOT: "layout.root",
  LOAD_ANONYMOUS: "load.anonymous",
  LOAD_IN_TRANSACTION: "load.in-transaction",
  LOAD_DATABASE_ERROR: "load.database-error",
  EXPORT_CONFIG: "export.config",
  EXPORT_ID_MISSING: "export.id-missing",
  EXPORT_ID_UNUSABLE: "export.id-unusable",
  EXPORT_ID_DUPLICATE: "export.id-duplicate",
  EXPORT_VALUE: "export.value",
  EXPORT_KEY_RESERVED: "export.key-reserved",
  EXPORT_IN_TRANSACTION: "export.in-transaction",
} as const;

/** Every code, for tests that check coverage. */
export const ALL_CODES: readonly string[] = Object.values(Code);
