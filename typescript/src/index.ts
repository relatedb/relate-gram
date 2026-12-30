/**
 * The public interface of the package. The operations of spec 012 and spec 019; the conformance runner is written against this shape.
 */

import { init as initFrame } from "@gram-data/frame";
import type { Connection } from "@relate/relate";
import { check } from "./check.ts";
import { merge, part, sum, type ComposeInput, type ComposeResult } from "./compose.ts";
import { exportGram } from "./export.ts";
import { load } from "./load.ts";
import { normalize } from "./normalize.ts";
import type { CheckReport, LoadReport } from "./report.ts";
import type { ExportSettings, LoadSettings } from "./settings.ts";

export { DEFAULT_FILES, ROOT_FILE } from "./compose.ts";
export type { ComposeInput, ComposeResult, InputFile, Layout, SetDiagnostic, Source } from "./compose.ts";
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
  /** Rewrite gram text in the interchange form. */
  normalize(text: string | Uint8Array, settings?: LoadSettings, exportSettings?: ExportSettings): string;
  /** Every element of every input, renaming identifiers an earlier input uses; no database (ADR-024). */
  sum(inputs: readonly ComposeInput[], settings?: LoadSettings): ComposeResult;
  /** Every input as one graph: the same identifier is the same element. */
  merge(inputs: readonly ComposeInput[], settings?: LoadSettings): ComposeResult;
  /** One input as the files of a layout directory of `files` partitions (default 4096). */
  part(input: ComposeInput, files?: number, settings?: LoadSettings): ComposeResult;
}

/** Load the WebAssembly once and return the operations. The operations themselves are synchronous. */
export async function init(): Promise<RelateGram> {
  const frame = await initFrame();
  return {
    check: (text, settings) => check(frame, text, settings),
    load: (conn, text, settings) => load(frame, conn, text, settings),
    export: (conn, settings) => exportGram(conn, settings),
    normalize: (text, settings, exportSettings) => normalize(frame, text, settings, exportSettings),
    sum: (inputs, settings) => sum(frame, inputs, settings),
    merge: (inputs, settings) => merge(frame, inputs, settings),
    part: (input, files, settings) => part(frame, input, files, settings),
  };
}
