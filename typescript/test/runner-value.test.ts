// Unit tests for the value table of ADR-015 section 2.3, the comparison helpers and the results file.
import assert from "node:assert/strict";
import { test } from "node:test";
import { array, decimal, integer, interpretTag, map, range, tagged as makeTagged, toText, unwrap, type Value } from "@gram-data/value";
import * as capabilities from "./conformance/capabilities.ts";
import type { Case } from "./conformance/case.ts";
import * as expect from "./conformance/expect.ts";
import { describeDifference, keyText, makeGraph, nodeLine, propsText } from "./conformance/graph.ts";
import * as results from "./conformance/results.ts";
import { decide } from "./conformance/results.ts";
import * as value from "./conformance/value.ts";

const text = (v: Value): string => unwrap(toText(v));

const SCALARS: [string, string, string][] = [
  ["INTEGER NOT NULL", "5", "5"],
  ["INTEGER", "-0", "0"],
  ["INTEGER", "9223372036854775807", "9223372036854775807"],
  ["FLOAT", "1.5", "1.5"],
  ["FLOAT", "1.0", "1.0"],
  ["FLOAT", "-0.0", "-0.0"],
  ["FLOAT", "1000000000000000000000.0", "1000000000000000000000.0"],
  ["BOOLEAN", "true", "true"],
  ["STRING", "it's", '"it\'s"'],
  ["DATE", "2024-01-15", "date`2024-01-15`"],
  ["ZONED TIME", "10:30:00Z", "time`10:30:00Z`"],
  ["LOCAL TIME", "10:30:00.5", "localtime`10:30:00.5`"],
  ["LOCAL DATETIME", "2024-01-15T10:30:00", "localdatetime`2024-01-15T10:30:00`"],
  ["DURATION", "P1Y2M3DT4H5M6.789S", "duration`P1Y2M3DT4H5M6.789S`"],
  ["UUID", "123E4567-E89B-12D3-A456-426614174000", "uuid`123e4567-e89b-12d3-a456-426614174000`"],
];
for (const [vt, s, want] of SCALARS) {
  test(`database scalar ${vt} ${s}`, () => assert.equal(text(value.databaseScalar(vt, s)), want));
}

test("the database side meets the expected side", () => {
  assert.equal(
    text(value.databaseScalar("ZONED TIME", "10:30:00Z")),
    text(value.expectedValue(unwrap(makeTagged("time", "10:30Z")))),
  );
  assert.equal(text(value.databaseScalar("FLOAT", "2.0")), text(value.expectedValue(unwrap(decimal(2.0)))));
});

test("lists", () => {
  assert.equal(text(value.databaseList("LIST<INTEGER NOT NULL> NOT NULL", ["1", "2"])), "[1, 2]");
  assert.equal(text(value.databaseList("LIST<FLOAT NOT NULL> NOT NULL", ["1.0", "2.5"])), "[1.0, 2.5]");
  assert.equal(text(value.databaseList("LIST<NOTHING NOT NULL> NOT NULL", [])), "[]");
  assert.throws(() => value.databaseList("INTEGER", []));
});

test("points", () => {
  assert.deepEqual(value.databasePoint(4326, 1.5, 2.0, null), value.expectedValue(unwrap(makeTagged("point", "SRID=4326;1.5 2"))));
  assert.deepEqual(value.databasePoint(4979, 1.0, 2.0, 3.0), value.expectedValue(unwrap(makeTagged("point", "SRID=4979;1 2 3"))));
});

for (const [kind, dtype] of [["FLOAT32", "f32"], ["FLOAT", "f64"], ["FLOAT16", "f16"], ["BFLOAT16", "bf16"]]) {
  test(`vectors ${kind}`, () => {
    const v = value.databaseScalar(`VECTOR<${kind} NOT NULL>(2) NOT NULL`, `vector([1.0, 2.5], 2, ${kind})`);
    assert.equal(v.kind, "tagged");
    if (v.kind !== "tagged") return;
    assert.equal(v.tag, "embedding");
    const i = unwrap(interpretTag("embedding", v.content));
    assert.ok(i !== null && i.typed.type === "embedding" && i.typed.embedding.dtype === dtype);
  });
}

test("narrowing to 16 bits", () => {
  const bytes = (d: "f16" | "bf16", f: number) => [...value.narrow(d, [f])];
  assert.deepEqual(bytes("f16", 1.0), [0x00, 0x3c]);
  assert.deepEqual(bytes("f16", 2.5), [0x00, 0x41]);
  assert.deepEqual(bytes("f16", -2.0), [0x00, 0xc0]);
  assert.deepEqual(bytes("f16", 65504), [0xff, 0x7b]);
  assert.deepEqual(bytes("f16", 1e6), [0x00, 0x7c]); // infinity
  assert.deepEqual(bytes("f16", 2 ** -24), [0x01, 0x00]); // least subnormal
  assert.deepEqual(bytes("f16", 0.1), [0x66, 0x2e]);
  assert.deepEqual(bytes("bf16", 1.0), [0x80, 0x3f]);
  assert.deepEqual(bytes("bf16", 2.5), [0x20, 0x40]);
});

test("unknown types and kinds fail", () => {
  assert.throws(() => value.databaseScalar("MAP", "{}"));
  assert.throws(() => value.databaseScalar("VECTOR<INTEGER8 NOT NULL>(1)", "vector([1], 1, INTEGER8)"), /no gram form/);
});

test("the expected side rejects maps, ranges and measurements", () => {
  for (const v of [unwrap(map([])), unwrap(range(integer(1), undefined))]) {
    assert.throws(() => value.expectedValue(v));
  }
});

test("an unknown tag keeps its text", () => {
  assert.equal(text(value.expectedValue(unwrap(makeTagged("note", "hi")))), "note`hi`");
});

test("graph lines", () => {
  assert.equal(keyText("plain"), "plain");
  assert.equal(keyText("two words"), '"two words"');
  assert.equal(keyText("1a"), '"1a"');
  assert.equal(propsText(new Map([["b", integer(2)], ["a", integer(1)]])), "{a: 1, b: 2}");
  assert.equal(nodeLine(["B", "A"], new Map()), ":A:B {}");
  const g1 = makeGraph(["x", "y"], []);
  const g2 = makeGraph(["y"], ["r"]);
  assert.match(describeDifference(g1, g2), /expected node missing: x/);
  assert.match(describeDifference(g1, g2), /unexpected relationship: r/);
  assert.deepEqual(array([]), { kind: "array", items: [] });
});

test("compare diagnostics", () => {
  const a = { code: "c.x", position: [1, 2, 3] as [number, number, number] };
  const b = { code: "c.x", position: [1, 5, 3] as [number, number, number] };
  const d = { code: "d", position: null };
  assert.equal(expect.compareDiagnostics("Error", [a], [a]), null);
  assert.equal(expect.compareDiagnostics("Error", [a, d], [d, a]), null);
  assert.match(expect.compareDiagnostics("Error", [a], [b])!, /the column differs/);
  assert.match(expect.compareDiagnostics("Error", [a], [])!, /missing/);
  assert.match(expect.compareDiagnostics("Error", [], [a])!, /unexpected/);
  assert.match(expect.compareDiagnostics("Error", [{ code: "c.x", position: null }], [a])!, /position differs/);
});

test("compare counts", () => {
  const got = {
    nodesCreated: 2, nodesUpdated: 0, relationshipsCreated: 0, relationshipsUpdated: 0,
    elementsWithoutIdentifier: 1, referenceOnlyNodes: 0, tagsDropped: 0,
  };
  assert.equal(expect.compareCounts({ nodesCreated: 2, elementsWithoutIdentifier: 1 }, got, null), null);
  assert.match(expect.compareCounts({ nodesCreated: 3 }, got, null)!, /expected 3, got 2/);
  assert.match(expect.compareCounts({ total: 1 }, got, null)!, /no value to compare/);
  assert.equal(expect.compareCounts({ total: 2, nodesCreated: 0 }, null, 2), null);
});

test("split reads positions", () => {
  const { errors, warnings } = expect.split([
    { code: "a", severity: "error", line: 1, column: 2, offset: 3 },
    { code: "b", severity: "warning", line: null, column: null, offset: null },
  ]);
  assert.deepEqual(errors, [{ code: "a", position: [1, 2, 3] }]);
  assert.deepEqual(warnings, [{ code: "b", position: null }]);
});

test("decide", () => {
  const known: [string, string] = ["why", "issue"];
  assert.equal(decide(false, null, false, null).status, "not-applicable");
  assert.equal(decide(true, null, true, null).status, "passed");
  assert.deepEqual(decide(true, "boom", true, null), { status: "failed", why: "boom" });
  assert.equal(decide(true, "boom", true, known).status, "skipped");
  const r = decide(true, null, true, known);
  assert.equal(r.status, "failed");
  assert.match(r.why!, /known failure passed/);
});

test("merge and the results text", () => {
  assert.equal(results.merge(["passed", "not-applicable"]), "passed");
  assert.equal(results.merge(["passed", "failed"]), "failed");
  assert.equal(results.merge(["not-applicable"]), "not-applicable");
  assert.equal(
    results.resultsText([["load/x", "skipped"]], "0.1.0"),
    '{kind: "conformance-results"}\n(:Result {case: "load/x", status: "skipped", version: "0.1.0"})\n',
  );
});

test("the known failures file", () => {
  const k = results.knownFailures('{kind: "known-failures"}\n(:KnownFailure {case: "load/x", reason: "r", issue: "i"})\n');
  assert.deepEqual([...k], [["load/x", ["r", "i"]]]);
  assert.throws(() => results.knownFailures('(:KnownFailure {case: "load/x", reason: "r"})\n'), /needs a `issue`/);
  assert.equal(results.knownFailures('{kind: "known-failures"}\n').size, 0);
});

test("capabilities", () => {
  const present = new Set(["load", "check", "vectors"]);
  assert.ok(capabilities.applicable(["load", "!vector-16-bit"], present));
  assert.ok(!capabilities.applicable(["vector-16-bit"], present));
  assert.ok(!capabilities.applicable(["!load"], present));
  const decl = '(:Capability {name: "load", supported: false, reason: "no"})\n';
  assert.deepEqual([...capabilities.applyDeclared(present, decl)].sort(), ["check", "vectors"]);
  assert.throws(() => capabilities.applyDeclared(present, '(:Capability {name: "load", supported: false})\n'), /needs a `reason`/);
  assert.throws(() => capabilities.applyDeclared(present, '(:Capability {name: "fix", supported: true})\n'), /cannot be added/);
  assert.throws(() => capabilities.applyDeclared(present, '(:Capability {name: "fix"})\n'), /needs `supported/);
});

test("a probe decides by running Cypher", () => {
  const caps =
    '{kind: "capabilities"}\n' +
    '(:Capability {name: "temporal-values", how: "cypher", probe: "RETURN date(\'2024-01-01\')"})\n' +
    '(:Capability {name: "broken", how: "cypher", probe: "RETURN nonsense("})\n' +
    '(:Capability {name: "explicit-transactions", how: "transaction"})\n' +
    '(:Capability {name: "load", how: "declared"})\n';
  assert.deepEqual([...capabilities.probe(caps)].sort(), ["explicit-transactions", "load", "temporal-values"]);
  assert.deepEqual(capabilities.operations({ kind: "export", dir: "" } as Case, false), ["export"]);
});
