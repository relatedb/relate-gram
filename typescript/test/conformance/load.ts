// The `load` kind (ADR-015 section 2.2; port of load.rs).
//
// A text that must load into a database made by `start.cypher`, with the warnings and counts expected
// exactly and the graph afterwards equal to `expected.gram`.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { counts as caseCounts, errors as caseErrors, fileExists, warnings as caseWarnings, type Case } from "./case.ts";
import * as db from "./db.ts";
import * as expect from "./expect.ts";
import { firstDifference } from "./export.ts";
import { readExpected } from "./expected.ts";
import { describeDifference, dumpDatabase, graphEquals } from "./graph.ts";
import { ExportFailure, LoadFailure, pkg } from "./pkg.ts";
import { loadSettings } from "./settings.ts";

function describe(ds: readonly expect.Reported[]): string {
  return ds.map((d) => (d.line !== null ? `${d.code} at ${d.line}:${d.column}` : d.code)).join(", ");
}

/**
 * Run a `load` case. With `exported`, also export the loaded database, compare the text byte for byte,
 * and load that text into an empty database to require an equal graph, ignoring generated identifiers
 * (ADR-015 section 2.3).
 */
export async function runLoadExport(
  c: Case,
  text: Uint8Array,
  start: string,
  expectedGram: string,
  exported: Uint8Array | null,
): Promise<string | null> {
  const ls = loadSettings(c.settings);
  const expected = readExpected(expectedGram, { nodeProperty: ls.nodeIdProperty, relationshipProperty: ls.relationshipIdProperty });
  const conn = db.fresh(start);
  const api = await pkg();
  let report;
  try {
    report = api.load(conn, text, ls);
  } catch (e) {
    if (e instanceof LoadFailure) return `the text did not load: ${describe(e.diagnostics)}`;
    throw e;
  }
  const problems: string[] = [];
  const { errors, warnings } = expect.split(report.warnings);
  for (const p of [
    expect.compareDiagnostics("Error", caseErrors(c), errors),
    expect.compareDiagnostics("Warning", caseWarnings(c), warnings),
  ]) {
    if (p) problems.push(p);
  }
  const counts = caseCounts(c);
  if (counts !== null) {
    const p = expect.compareCounts(counts, { ...report.counts }, null);
    if (p) problems.push(p);
  }
  const got = dumpDatabase(conn, false);
  if (!graphEquals(got, expected)) problems.push(describeDifference(expected, got));
  if (exported !== null) {
    let out: string | null = null;
    try {
      out = api.export(conn, {});
    } catch (e) {
      if (!(e instanceof ExportFailure)) throw e;
      problems.push(`the export failed: ${describe(e.diagnostics)}`);
    }
    if (out !== null) {
      const bytes = Buffer.from(out, "utf-8");
      if (Buffer.compare(bytes, exported) !== 0) problems.push(firstDifference(exported, bytes));
      const again = db.fresh("");
      try {
        api.load(again, bytes, {});
        if (!graphEquals(dumpDatabase(again, true), dumpDatabase(conn, true))) {
          problems.push("the exported text loads to a different graph");
        }
      } catch (e) {
        if (!(e instanceof LoadFailure)) throw e;
        problems.push(`the export did not load: ${describe(e.diagnostics)}`);
      }
    }
  }
  return problems.length > 0 ? problems.join("; ") : null;
}

export async function runLoad(c: Case): Promise<string | null> {
  const d = c.dir;
  const text = readFileSync(join(d, "input.txt"));
  const expected = readFileSync(join(d, "expected.gram"), "utf-8");
  const start = fileExists(c, "start.cypher") ? readFileSync(join(d, "start.cypher"), "utf-8") : "";
  const exported = fileExists(c, "exported.txt") ? readFileSync(join(d, "exported.txt")) : null;
  return runLoadExport(c, text, start, expected, exported);
}
