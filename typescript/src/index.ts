/**
 * The public interface of the package. `check` and `load` are implemented (spec 012 T006-T011); `export` and
 * `normalize` throw "not implemented" until their tasks; the conformance runner is written against this shape.
 */

import { init as initFrame } from "@gram-data/frame";
import type { Connection } from "@relate/relate";
import { check } from "./check.ts";
import { load } from "./load.ts";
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

/** Load the WebAssembly once and return the operations. The operations themselves are synchronous. */
export async function init(): Promise<RelateGram> {
  const frame = await initFrame();
  return {
    check: (text, settings) => check(frame, text, settings),
    load: (conn, text, settings) => load(frame, conn, text, settings),
    export: () => notImplemented("export"),
    normalize: () => notImplemented("normalize"),
  };
}
