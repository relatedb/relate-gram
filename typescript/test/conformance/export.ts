// The `export` kind (ADR-015 section 2.2; port of export.rs).
//
// A database made by `start.cypher`, exported with the case's settings. The text is compared byte for
// byte; a failure is compared by code, as a multiset, because the elements it names have internal
// identifiers (section 2.5).
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { errors as caseErrors, fileExists, type Case } from "./case.ts";
import * as db from "./db.ts";
import * as expect from "./expect.ts";
import { ExportFailure, pkg } from "./pkg.ts";
import { exportSettings } from "./settings.ts";

/** The first byte at which two texts differ, for a message. */
export function firstDifference(expected: Uint8Array, got: Uint8Array): string {
  let at = 0;
  const n = Math.min(expected.length, got.length);
  while (at < n && expected[at] === got[at]) at++;
  const show = (t: Uint8Array) => Buffer.from(t.subarray(Math.max(0, at - 10), at + 20)).toString("utf-8");
  return (
    `the text differs at byte ${at} (expected ${expected.length} bytes, got ${got.length}): ` +
    `expected \`${show(expected)}\`, got \`${show(got)}\``
  );
}

export async function runExportText(c: Case, start: string, exported: Uint8Array | null): Promise<string | null> {
  const es = exportSettings(c.settings);
  const conn = db.fresh(start);
  const api = await pkg();
  if (c.transaction) db.begin(conn);
  let text: string;
  try {
    try {
      text = api.export(conn, es);
    } catch (e) {
      if (!(e instanceof ExportFailure)) throw e;
      const { errors } = expect.split(e.diagnostics);
      // an export failure is compared by code only
      return expect.compareDiagnostics(
        "Error",
        caseErrors(c).map((d) => ({ code: d.code, position: null })),
        errors.map((d) => ({ code: d.code, position: null })),
      );
    }
  } finally {
    if (c.transaction) {
      try {
        db.end(conn);
      } catch {
        // nothing to roll back
      }
    }
  }
  const expectedErrors = caseErrors(c);
  if (expectedErrors.length > 0) {
    const codes = expectedErrors.map((e) => e.code).join(", ");
    return `expected the export to fail with ${codes}, but it wrote ${text.length} bytes`;
  }
  if (exported === null) return "the export succeeded but the case has no exported.txt";
  const data = Buffer.from(text, "utf-8");
  return Buffer.compare(data, exported) === 0 ? null : firstDifference(exported, data);
}

export async function runExport(c: Case): Promise<string | null> {
  const start = readFileSync(join(c.dir, "start.cypher"), "utf-8");
  return runExportText(c, start, fileExists(c, "exported.txt") ? readFileSync(join(c.dir, "exported.txt")) : null);
}
