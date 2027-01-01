// Each row of the "Rejected" table of docs/supported-gram.md, and the accepted constructs (ports python/tests/test_check_docs.py).
import assert from "node:assert/strict";
import { test } from "node:test";
import { Code } from "../src/diagnostics.ts";
import { pkg } from "./conformance/pkg.ts";

const api = await pkg();

function errors(text: string, settings = {}): string[] {
  return [...new Set(api.check(text, settings).diagnostics.filter((d) => d.isError()).map((d) => d.code))].sort();
}

const REJECTED: [string, string][] = [
  ["(a)-->(b)", "rel.no-type"],
  ["(a)-[{since: 1}]->(b)", "rel.no-type"],
  ["(a)-[:A:B]->(b)", "rel.many-labels"],
  ["(a)--(b)", "rel.undirected"],
  ["(a)-[:T]-(b)", "rel.undirected"],
  ["(a)<-->(b)", "rel.bidirectional"],
  ["(a)<-[:T]->(b)", "rel.bidirectional"],
  ["(a)==>(b)", "rel.arrow-family"],
  ["(a)~~>(b)", "rel.arrow-family"],
  ["[x | (a), (b)]", "construct.subject-pattern"],
  ['@desc("x") (a)', "construct.annotation"],
  ["(a::Label)", "construct.double-colon"],
  ["(a {k:: 1})", "construct.double-colon"],
  ["(a {r: 1..5})", "value.range"],
  ["(a {h: 168cm})", "value.measurement"],
  ["(a {w: 3.5kg})", "value.measurement"],
  ["(a {m: {k: 1}})", "value.map"],
  ["(a {o: 010})", "value.octal"],
  ["(a {n: 9223372036854775808})", "value.integer-range"],
  ['(a {xs: [1, "a"]})', "value.array-mixed"],
  ["(a {xs: [1, 2.5]})", "value.array-mixed"],
  ['(a {xs: [date`2024-01-01`, "x"]})', "value.array-mixed"],
  ["(a {when: date`2024-13-45`})", "value.tag-content"],
  ["(a {t: time`10:30`})", "value.tag-content"],
  ["(a {g: point`SRID=4326;POINT(1 2)`})", "value.tag-content"],
  ["(a {k: 1, k: 2})", "key.duplicate"],
  ['(a {"": 1})', "key.empty"],
  ['(a {"@k": 1})', "key.reserved"],
  ["(a:L)\n(a:M)", "id.duplicate-definition"],
  ["(a)-[a:R]->(b)", "id.kind-conflict"],
  ["(a)-[r:R]->(b)\n(a)-[r]->(c)", "id.endpoints-differ"],
  ["(a)-[r]->(b)", "id.rel-never-defined"],
  ['{kind: "schema"}', "file.kind"],
  ["(a {s: Ann})", "value.string-unquoted"],
  ["(a {s: `Ann`})", "value.string-backticked"],
  ["(a {s: Date`2024-01-15`})", "value.tag-unknown"],
];

for (const [text, expected] of REJECTED) {
  test(`rejected: ${JSON.stringify(text)}`, () => assert.deepEqual(errors(text), [expected]));
}

const ACCEPTED = [
  '(a:Person:Admin {name: "Ada"})',
  '(a)-[k:KNOWS {since: 1840}]->(b)\n(a:A)\n(b:B)',
  "(a:A)<-[:KNOWS]-(b:B)",
  "(a:A)-[:R]->(b:B)-[:S]->(c:C)",
  "(`my id` {a: 1, b: 0x10, c: 1.5, d: true, e: \"active\", f: [1, 2, 3], g: \"s\", h: 't'})",
  "(42)",
  '{kind: "property-graph", name: "roster"}\n(a)',
  "// a comment\n/** another */\n(a)",
  "(a {when: date`2024-01-15`, t: time`10:30:00+01:00`, u: uuid`123e4567-e89b-12d3-a456-426614174000`})",
  "(a {p: point`SRID=4326;-74 40.7`, d: duration`P1Y2M3DT4H5M6.789S`})",
  "(a {xs: [date`2024-01-01`, date`2024-01-02`]})",
  "(a {}) ",
  "()",
  "",
];

for (const text of ACCEPTED) {
  test(`accepted: ${JSON.stringify(text)}`, () => assert.deepEqual(errors(text), []));
}

test("an empty-looking name in a fence is not an octal", () => {
  assert.deepEqual(errors('(a {s: "010", t: "0123"})'), []);
});

test("a text tag is not reported by check, and another tag is an error", () => {
  assert.deepEqual(api.check("(a {s: md`x`})").diagnostics, []);
  assert.deepEqual(api.check("(a {s: Date`x`})").diagnostics.map((d) => [d.code, d.severity]), [["value.tag-unknown", "error"]]);
});

test("a node that is only referenced is not reported by check", () => {
  const r = api.check("(a)-[:K]->(b)\n(a:A)");
  assert.deepEqual(r.diagnostics, []);
});

test("record-not-stored warning", () => {
  const r = api.check('{name: "x", kind: "property-graph"}\n(a:A)');
  assert.deepEqual(r.diagnostics.map((d) => d.code), ["file.record-not-stored"]);
});

test("file name kind", () => {
  assert.deepEqual(api.check("(a:A)", { fileName: "roster.schema.gram" }).diagnostics.map((d) => d.code), ["file.kind"]);
  assert.deepEqual(api.check("(a:A)", { fileName: "roster.property-graph.gram" }).diagnostics, []);
  assert.deepEqual(api.check("(a:A)", { fileName: "roster.gram" }).diagnostics, []);
});

test("identity property", () => {
  const r = api.check('(a:A {email: "x"})\n(b:A {email: "x"})\n(c:A)', { nodeIdProperty: "email" });
  assert.deepEqual(r.diagnostics.map((d) => d.code).sort(), ["id.duplicate-definition", "id.property-missing"]);
});

test("errors inside a construct are not reported twice", () => {
  assert.deepEqual(errors("[g | (a)-->(b)]"), ["construct.subject-pattern"]);
  assert.deepEqual(errors('@d("x") (a)--(b)'), ["construct.annotation"]);
});

test("strings hide arrows and octals", () => {
  assert.deepEqual(errors('(a {s: "(x)--(y) 010 :: [z|w]"})'), []);
});

test("every code of the table is declared", () => {
  assert.equal(new Set(Object.values(Code)).size, 55);
  for (const [, code] of REJECTED) assert.ok(Object.values(Code).includes(code as never), code);
});
