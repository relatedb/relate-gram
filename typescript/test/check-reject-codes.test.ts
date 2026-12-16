// `check` against the `reject` cases of the conformance collection: the codes and the positions (ports python/tests/test_check_reject_codes.py).
//
// A case is skipped when it expects a `match.*` code (needs a database), requires `!vector-16-bit` or an
// explicit transaction, or has no errors to compare.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { errors as caseErrors, fileExists, readCase } from "./conformance/case.ts";
import * as collection from "./conformance/collection.ts";
import * as expect from "./conformance/expect.ts";
import { pkg } from "./conformance/pkg.ts";
import { loadSettings } from "./conformance/settings.ts";

test("reject cases agree on codes and positions (no database)", async () => {
  const api = await pkg();
  const checked: string[] = [];
  const bad: string[] = [];
  for (const [id, dir] of collection.cases("reject")) {
    const c = readCase(dir, "reject", id);
    const want = caseErrors(c);
    if (
      want.length === 0 ||
      want.some((e) => e.code.startsWith("match.")) ||
      c.requires.includes("!vector-16-bit") ||
      c.requires.includes("annotations") ||
      c.transaction
    ) {
      continue;
    }
    checked.push(id);
    const text = readFileSync(join(dir, fileExists(c, "input.txt") ? "input.txt" : "input.bin"));
    // check does not apply the cap on reported errors; a case with `maxDiagnostics` is compared by load.
    const settings = loadSettings(c.settings);
    delete settings.maxDiagnostics;
    const got = expect.split(api.check(text, settings).diagnostics).errors;
    const problem = expect.compareDiagnostics("check Error", want, got);
    if (problem) bad.push(`${id}: ${problem}`);
  }
  console.log(`reject cases checked: ${checked.length}; agree: ${checked.length - bad.length}`);
  assert.ok(checked.length >= 75, `only ${checked.length} cases were checked`);
  assert.deepEqual(bad, []);
});
