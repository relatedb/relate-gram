/** `check`: parse and plan a file as a load would, without a database (ports python/src/relate_gram/check.py and `check` in src/lib.rs). */

import type { Frame } from "@gram-data/frame";
import { Code, type Diagnostic } from "./diagnostics.ts";
import { Malformed, read } from "./read.ts";
import type { CheckReport } from "./report.ts";
import type { LoadSettings } from "./settings.ts";

function report(diagnostics: Diagnostic[], total?: number): CheckReport {
  const errors = diagnostics.filter((d) => d.isError()).length;
  return { diagnostics, hasErrors: errors > 0, total: total ?? errors };
}

/**
 * Find every error a load finds except those that depend on what a database holds (`match.*`).
 * Diagnostics are in source order, those without a position last.
 */
export function check(frame: Frame, source: string | Uint8Array, settings: LoadSettings = {}): CheckReport {
  let plan;
  try {
    plan = read(frame, source, settings);
  } catch (e) {
    if (e instanceof Malformed) return report([...e.diagnostics], e.total);
    throw e;
  }
  // A node that is only referenced is not reported: gram reads a bare `(a)` as declaring it (load still warns).
  // A text tag is a fault only of a load, which cannot keep it (ADR-025 section 2.3).
  const diagnostics = plan.diagnostics.filter((d) => d.code !== Code.VALUE_TAG_DROPPED);
  diagnostics.sort((a, b) => (a.span?.start ?? Infinity) - (b.span?.start ?? Infinity));
  return report(diagnostics);
}
