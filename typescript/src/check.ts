/** `check`: parse and plan a file as a load would, without a database (ports python/src/relate_gram/check.py and `check` in src/lib.rs). */

import type { Frame } from "@gram-data/frame";
import type { Diagnostic } from "./diagnostics.ts";
import { referenceOnlyWarning } from "./profile.ts";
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
  const diagnostics = [...plan.diagnostics];
  for (const n of plan.nodes) {
    const w = referenceOnlyWarning(n);
    if (w !== null) diagnostics.push(w);
  }
  diagnostics.sort((a, b) => (a.span?.start ?? Infinity) - (b.span?.start ?? Infinity));
  return report(diagnostics);
}
