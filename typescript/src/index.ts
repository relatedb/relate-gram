/**
 * The public interface of the package. STUB: every operation throws "not implemented" until
 * spec 012 tasks T006 onward fill it in; the conformance runner is written against this shape.
 */

import type { Connection } from "@relate/relate";
import type { CheckReport, LoadReport } from "./report.ts";
import type { ExportSettings, LoadSettings } from "./settings.ts";

export { Diagnostic } from "./diagnostics.ts";
export type { Related, Severity } from "./diagnostics.ts";
export { ExportFailure, LoadFailure } from "./report.ts";
export type { CheckReport, LoadCounts, LoadReport } from "./report.ts";
export type { ExportSettings, IdentityMode, LoadSettings, TagPolicy } from "./settings.ts";

export interface RelateGram {
  /** Read gram text and report every error and warning, without a database. */
  check(text: string | Uint8Array, settings?: LoadSettings): CheckReport;
  /** Load gram text into the database; throws `LoadFailure` and leaves the database unchanged. */
  load(conn: Connection, text: string | Uint8Array, settings?: LoadSettings): LoadReport;
  /** Export the database as gram text; throws `ExportFailure`. */
  export(conn: Connection, settings?: ExportSettings): string;
  /** Rewrite gram text in the package's canonical form. */
  normalize(text: string | Uint8Array, settings?: LoadSettings): string;
}

function notImplemented(name: string): never {
  throw new Error(`not implemented: ${name}`);
}

/** Load the WebAssembly once and return the operations. */
export async function init(): Promise<RelateGram> {
  return {
    check: () => notImplemented("check"),
    load: () => notImplemented("load"),
    export: () => notImplemented("export"),
    normalize: () => notImplemented("normalize"),
  };
}
