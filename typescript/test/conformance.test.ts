// Runs the conformance collection (ADR-015, ADR-018 section 2.4) against the package, in both passes of the 16-bit flag.
//
// Rules: a case that fails and is not a known failure fails its test; a known failure that passes
// fails its test (it is reported `failed` with the reason to remove it). CONFORMANCE_REPORT_ONLY=1
// only writes `conformance-results.gram` and prints a summary, without failing, for use while the
// package is incomplete.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "node:test";
import { ALL_KINDS } from "./conformance/case.ts";
import * as collection from "./conformance/collection.ts";
import * as suite from "./conformance/suite.ts";

const REPORT_ONLY = process.env.CONFORMANCE_REPORT_ONLY === "1";
const CASE_IDS = ALL_KINDS.flatMap((k) => collection.cases(k).map(([id]) => `${k}/${id}`));

const results = await suite.runPasses();
const { rows, failures } = suite.combine(results);
suite.writeResults(rows, results);
const status = new Map(rows);

test("summary and results file", () => {
  console.log(suite.summary(rows));
  for (const [name, r] of Object.entries(results)) {
    const counts = suite.countStatuses(r.rows);
    console.log(`  ${name}: ` + Object.entries(counts).filter(([, n]) => n > 0).map(([s, n]) => `${n} ${s}`).join(", "));
  }
  if (REPORT_ONLY) {
    const failing = rows.filter(([, s]) => s === "failed").map(([c]) => c);
    console.log(`failing cases (${failing.length}):`);
    for (const c of failing) console.log(`  ${c}`);
  }
  const listed = readFileSync(suite.RESULTS, "utf-8")
    .split("\n")
    .filter((l) => l.startsWith("(:Result"))
    .map((l) => l.split('case: "')[1].split('"')[0]);
  assert.deepEqual(listed, CASE_IDS, "the results file must list every case, in collection order");
});

describe("cases", { skip: REPORT_ONLY ? "CONFORMANCE_REPORT_ONLY=1" : false }, () => {
  for (const id of CASE_IDS) {
    test(id, () => {
      assert.notEqual(status.get(id), "failed", failures[id] ?? "failed");
    });
  }
});
