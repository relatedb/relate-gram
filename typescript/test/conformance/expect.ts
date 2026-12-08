// Matching what the package reported against what a case expects (ADR-015 section 2.4; port of expect.rs).
//
// Diagnostics exhaustively by code and position, counts over the keys listed. Message wording and
// related positions are not compared.
import { diagEquals, type Diag } from "./case.ts";

/** The part of a package diagnostic the runner reads. */
export interface Reported {
  code: string;
  severity: "error" | "warning";
  line: number | null;
  column: number | null;
  offset: number | null;
}

export function describe(d: Diag): string {
  if (d.position !== null) {
    const [l, c, o] = d.position;
    return `${d.code} at ${l}:${c} (offset ${o})`;
  }
  return `${d.code} (no position)`;
}

/** Split the package's diagnostics into errors and warnings as expectations. */
export function split(ds: readonly Reported[]): { errors: Diag[]; warnings: Diag[] } {
  const errors: Diag[] = [];
  const warnings: Diag[] = [];
  for (const d of ds) {
    const position: Diag["position"] =
      d.line !== null && d.column !== null && d.offset !== null ? [d.line, d.column, d.offset] : null;
    (d.severity === "error" ? errors : warnings).push({ code: d.code, position });
  }
  return { errors, warnings };
}

/** `null` when equal exhaustively and in any order; else the message. `what` labels the message. */
export function compareDiagnostics(what: string, expected: Diag[], got: Diag[]): string | null {
  const missing = [...expected];
  const unexpected: Diag[] = [];
  for (const g of got) {
    const i = missing.findIndex((m) => diagEquals(m, g));
    if (i >= 0) missing.splice(i, 1);
    else unexpected.push(g);
  }
  if (missing.length === 0 && unexpected.length === 0) return null;
  const lines: string[] = [];
  let i = 0;
  while (i < missing.length) {
    const j = unexpected.findIndex((u) => u.code === missing[i].code);
    if (j < 0) {
      i += 1;
      continue;
    }
    const [m] = missing.splice(i, 1);
    const [u] = unexpected.splice(j, 1);
    let part = "position";
    if (m.position !== null && u.position !== null) {
      const names = ["line", "column", "offset"];
      part = names.filter((_, k) => m.position![k] !== u.position![k]).join(" and ");
    }
    lines.push(`${what} ${m.code}: the ${part} differs; expected ${describe(m)}, got ${describe(u)}`);
  }
  for (const m of missing) lines.push(`${what} missing: expected ${describe(m)}`);
  for (const u of unexpected) lines.push(`${what} unexpected: got ${describe(u)}`);
  return lines.join("; ");
}

const COUNT_FIELDS = [
  "nodesCreated",
  "nodesUpdated",
  "relationshipsCreated",
  "relationshipsUpdated",
  "elementsWithoutIdentifier",
  "referenceOnlyNodes",
  "tagsDropped",
];

/**
 * Compare a `Counts` node with the load's counts, over the keys the node lists. `total` is the number
 * of errors found before the cap, known only for a failed load. `got` is `null` for a failed load,
 * whose counts are all zero.
 */
export function compareCounts(
  expected: Record<string, number>,
  got: Record<string, number> | null,
  total: number | null,
): string | null {
  const bad: string[] = [];
  for (const [k, want] of Object.entries(expected)) {
    let have: number | null;
    if (k === "total") have = total;
    else if (COUNT_FIELDS.includes(k)) have = got === null ? 0 : got[k];
    else have = null;
    if (have === null || have === undefined) bad.push(`Counts ${k}: no value to compare`);
    else if (have !== want) bad.push(`Counts ${k}: expected ${want}, got ${have}`);
  }
  return bad.length > 0 ? bad.join("; ") : null;
}
