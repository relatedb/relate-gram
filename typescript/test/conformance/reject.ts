// The `reject` kind (ADR-015 section 2.2; port of reject.rs).
//
// A text that must fail, with the errors and warnings expected exactly, the starting graph unchanged,
// and the same errors without a database.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { counts as caseCounts, errors as caseErrors, fileExists, warnings as caseWarnings, type Case } from "./case.ts";
import { standardStart } from "./collection.ts";
import * as db from "./db.ts";
import * as expect from "./expect.ts";
import { dumpDatabase, graphEquals } from "./graph.ts";
import { LoadFailure, pkg } from "./pkg.ts";
import { loadSettings } from "./settings.ts";

/** `null` on success, else the failure message. */
export async function runRejectText(c: Case, text: Uint8Array, start: string): Promise<string | null> {
  const st = loadSettings(c.settings);
  const conn = db.fresh(start);
  const before = dumpDatabase(conn, false);
  const api = await pkg();
  if (c.transaction) db.begin(conn);
  let failure: LoadFailure | null = null;
  try {
    api.load(conn, text, st);
  } catch (e) {
    if (!(e instanceof LoadFailure)) throw e;
    failure = e;
  } finally {
    if (c.transaction) {
      try {
        db.end(conn);
      } catch {
        // nothing to roll back
      }
    }
  }
  if (failure === null) return "the text loaded; a `reject` case's text should be rejected";
  const { errors, warnings } = expect.split(failure.diagnostics);
  const problems: string[] = [];
  for (const p of [
    expect.compareDiagnostics("Error", caseErrors(c), errors),
    expect.compareDiagnostics("Warning", caseWarnings(c), warnings),
  ]) {
    if (p) problems.push(p);
  }
  const counts = caseCounts(c);
  if (counts !== null) {
    const p = expect.compareCounts(counts, null, failure.total);
    if (p) problems.push(p);
  }
  if (!graphEquals(dumpDatabase(conn, false), before)) problems.push("the starting graph changed during a failed load");
  // The same errors without a database. A transaction has no meaning there, and `check` does not
  // apply the cap on reported errors, so a case that sets `maxDiagnostics` compares `load` only.
  // A `match.*` error is found by comparing with stored elements, so `check` cannot report it.
  // A 16-bit embedding is refused by Relate's flag, which `check` cannot know (ADR-014).
  const needsDatabase = caseErrors(c).some((e) => e.code.startsWith("match.")) || c.requires.includes("!vector-16-bit");
  if (!c.transaction && !needsDatabase && !("maxDiagnostics" in c.settings)) {
    const checked = api.check(text, st);
    const p = expect.compareDiagnostics("check Error", caseErrors(c), expect.split(checked.diagnostics).errors);
    if (p) problems.push(p);
  }
  return problems.length > 0 ? problems.join("; ") : null;
}

export async function runReject(c: Case): Promise<string | null> {
  const text = readFileSync(join(c.dir, fileExists(c, "input.txt") ? "input.txt" : "input.bin"));
  const start = fileExists(c, "start.cypher") ? readFileSync(join(c.dir, "start.cypher"), "utf-8") : standardStart();
  return runRejectText(c, text, start);
}
