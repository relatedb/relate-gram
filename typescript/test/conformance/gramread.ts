// Reading a case file, a vocabulary or an `expected.gram` through gram-frame (ADR-016 section 2.5).
//
// Port of tests/conformance/gramread.rs, on the provenance `lowerWithProvenance` returns:
//
// - a row is written at top level when no other row's span holds its span;
// - a member of a row is written inline when its span lies inside the row's span, and is a reference
//   (an identifier alone) when it was defined elsewhere;
// - every other appearance of an identifier written at top level is a pattern of its own, so that
//   "defined once" can be checked;
// - the header record is present when one was written, even as `{}`.
import { init, type DetailedDiagnostic, type Span } from "@gram-data/frame";
import type { MapValue, Value } from "@gram-data/value";

/** A case file that cannot be read, or that breaks the rules for case files. */
export class CaseFileError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "CaseFileError";
  }
}

/** What the author wrote for one element: identifier ("" when anonymous), labels and record. */
export interface Subject {
  identity: string;
  labels: ReadonlySet<string>;
  properties: MapValue;
}

/** A subject and the elements written inside it. */
export interface Pat {
  value: Subject;
  elements: Pat[];
}

export const EMPTY_MAP: MapValue = { kind: "map", entries: new Map() };

/** The frame, loaded once for the process. */
const frame = await init();

export function propsDict(m: MapValue): Map<string, Value> {
  return new Map(m.entries);
}

function contains(outer: Span, inner: Span): boolean {
  const same = outer[0] === inner[0] && outer[1] === inner[1];
  return !same && outer[0] <= inner[0] && inner[1] <= outer[1];
}

function sameSpan(a: Span, b: Span): boolean {
  return a[0] === b[0] && a[1] === b[1];
}

/** The text of a diagnostic that stops a file being read. A second definition of an identifier reads as the rule it breaks. */
function message(d: DetailedDiagnostic): string {
  if (d.code === "duplicate-definition") {
    const id = d.help.split('"')[1] ?? "?";
    return `\`${id}\` is defined more than once`;
  }
  if (d.code === "syntax-error") return "syntax error";
  return `${d.code}: ${d.help}`;
}

/**
 * The header record (`null` when the file has none) and the top-level patterns, in source order.
 * A syntax error or another error of gram-frame throws `CaseFileError`.
 */
export function parseGramWithHeader(text: string): { header: MapValue | null; patterns: Pat[] } {
  const low = frame.lowerWithProvenance(text);
  const errors = low.diagnostics.filter((d) => d.severity === "error").sort((a, b) => a.start - b.start);
  if (errors.length > 0) throw new CaseFileError(message(errors[0]));
  const prov = low.provenance.rows;
  const rows = low.rows;
  const header = prov[0].recordSpan !== null ? (rows[0].props as MapValue) : null;
  const spans = prov.map((r) => r.span);

  function bare(h: number): Pat {
    return { value: { identity: rows[h].id ?? "", labels: new Set(), properties: EMPTY_MAP }, elements: [] };
  }
  function build(h: number, parent: Span | null): Pat {
    const row = rows[h];
    const span = spans[h];
    if (parent !== null && !contains(parent, span)) return bare(h);
    return {
      value: { identity: row.id ?? "", labels: new Set(row.labels), properties: row.props as MapValue },
      elements: row.members.map((m) => build(m, span)),
    };
  }

  const top: number[] = [];
  for (let i = 1; i < prov.length; i++) {
    if (!spans.some((s, j) => j >= 1 && j !== i && contains(s, spans[i]))) top.push(i);
  }
  top.sort((a, b) => spans[a][0] - spans[b][0] || a - b);
  const found: { start: number; pat: Pat }[] = [];
  for (const h of top) {
    found.push({ start: spans[h][0], pat: build(h, null) });
    for (const m of prov[h].mentions) {
      if (sameSpan(m, spans[h])) continue;
      if (!spans.some((s, j) => j >= 1 && contains(s, m))) found.push({ start: m[0], pat: bare(h) });
    }
  }
  found.sort((a, b) => a.start - b.start); // stable
  return { header, patterns: found.map((f) => f.pat) };
}
