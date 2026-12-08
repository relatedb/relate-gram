/** The reports of check and load, and the errors of load and export (ports python/src/relate_gram/report.py). */

import type { Diagnostic } from "./diagnostics.ts";

/** The result of `check`: every error and warning, in source order. */
export interface CheckReport {
  diagnostics: Diagnostic[];
  hasErrors: boolean;
  /** How many errors were found. */
  total: number;
}

/** What a successful load did. */
export interface LoadCounts {
  nodesCreated: number;
  nodesUpdated: number;
  relationshipsCreated: number;
  relationshipsUpdated: number;
  /** Elements created without an identifier (ADR-004). */
  elementsWithoutIdentifier: number;
  /** Nodes created only because they were referenced (ADR-001 section 2.3). */
  referenceOnlyNodes: number;
  tagsDropped: number;
}

/** A successful load: its counts and warnings. */
export interface LoadReport {
  counts: LoadCounts;
  warnings: Diagnostic[];
}

/**
 * A failed load; the database is unchanged. `diagnostics` is up to `maxDiagnostics` errors in source order,
 * then up to that many warnings; `total` is how many errors were found before the cap.
 */
export class LoadFailure extends Error {
  readonly diagnostics: Diagnostic[];
  readonly total: number;

  constructor(diagnostics: Diagnostic[], total: number) {
    super(`the load failed with ${total} diagnostic(s)`);
    this.name = "LoadFailure";
    this.diagnostics = diagnostics;
    this.total = total;
  }

  /** Errors first (capped, with `total` their number), then warnings (capped). */
  static capped(diagnostics: Diagnostic[], maxDiagnostics: number): LoadFailure {
    const errors = diagnostics.filter((d) => d.isError());
    const warnings = diagnostics.filter((d) => !d.isError());
    return new LoadFailure([...errors.slice(0, maxDiagnostics), ...warnings.slice(0, maxDiagnostics)], errors.length);
  }
}

/** A failed export, with the errors found. */
export class ExportFailure extends Error {
  readonly diagnostics: Diagnostic[];

  constructor(diagnostics: Diagnostic[]) {
    super(`the export failed with ${diagnostics.length} diagnostic(s)`);
    this.name = "ExportFailure";
    this.diagnostics = diagnostics;
  }
}
