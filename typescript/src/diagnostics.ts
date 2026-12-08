/** One error or warning of check, load or export (ports python/src/relate_gram/diagnostics.py; codes in docs/supported-gram.md). */

export type Severity = "error" | "warning";

/** A secondary location of a diagnostic (for example where a duplicated identifier was first defined). */
export interface Related {
  label: string;
  line: number;
  column: number;
  offset: number;
}

/**
 * `line` (1-based), `column` (1-based, counted in bytes from the start of the line) and `offset` (UTF-8
 * bytes from the start of the text, a byte order mark included) are all `null` when the source text is not at fault.
 */
export class Diagnostic {
  readonly code: string;
  readonly severity: Severity;
  readonly message: string;
  readonly line: number | null;
  readonly column: number | null;
  readonly offset: number | null;
  readonly related: readonly Related[];

  constructor(
    code: string,
    severity: Severity,
    message: string,
    position: { line: number; column: number; offset: number } | null = null,
    related: readonly Related[] = [],
  ) {
    this.code = code;
    this.severity = severity;
    this.message = message;
    this.line = position?.line ?? null;
    this.column = position?.column ?? null;
    this.offset = position?.offset ?? null;
    this.related = related;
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
