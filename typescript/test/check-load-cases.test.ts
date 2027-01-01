// `check` against the `load` cases of the conformance collection: no errors, and the warnings the case lists
// that a check can find (not `load.*`, nor the dropped text tags only a load reports), at their positions (ports python/tests/test_check_load_cases.py).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileExists, readCase, warnings as caseWarnings } from "./conformance/case.ts";
import * as collection from "./conformance/collection.ts";
import * as expect from "./conformance/expect.ts";
import { pkg } from "./conformance/pkg.ts";

for (const [id, dir] of collection.cases("load")) {
  test(`load/${id} checks clean`, async () => {
    const api = await pkg();
    const c = readCase(dir, "load", id);
    if (c.requires.includes("annotations")) return; // the package follows to the annotations extension in its own spec (ADR-019)
    const settings = c.settings.nodeIdProperty !== undefined ? { nodeIdProperty: String(c.settings.nodeIdProperty) } : {};
    const report = api.check(readFileSync(join(dir, "input.txt")), settings);
    const { errors, warnings } = expect.split(report.diagnostics);
    assert.deepEqual(errors, []);
    if (fileExists(c, "start.cypher")) return; // a load against stored data reports reference-only nodes only when it creates them
    const want = caseWarnings(c).filter((w) => !w.code.startsWith("load.") && w.code !== "id.reference-only" && w.code !== "value.tag-dropped");
    const got = warnings.filter((w) => w.position !== null);
    assert.equal(expect.compareDiagnostics("check Warning", want, got), null);
  });
}
