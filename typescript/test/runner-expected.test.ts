// Unit tests for expected.gram (ADR-015 section 2.3): the accepted form and each breach.
import assert from "node:assert/strict";
import { test } from "node:test";
import { CaseFileError } from "./conformance/gramread.ts";
import { readExpected } from "./conformance/expected.ts";

test("nodes and a relationship", () => {
  const g = readExpected("(a:X {k: 1})\n(b:Y)\n(a)-[:T {w: 2.5}]->(b)\n");
  assert.deepEqual(g.nodes, [":X {@id: a, k: 1}", ":Y {@id: b}"]);
  assert.deepEqual(g.relationships, ["(:X {@id: a, k: 1}) -[T {w: 2.5}]-> (:Y {@id: b})"]);
});

test("a relationship identifier is its id", () => {
  assert.deepEqual(readExpected("(a)\n(b)\n(a)-[r:T]->(b)\n").relationships, ["({@id: a}) -[T {@id: r}]-> ({@id: b})"]);
});

test("an identity property makes the identifier a handle", () => {
  assert.deepEqual(readExpected('(a:X {key: "a"})\n', { nodeProperty: "key" }).nodes, [":X {key: a}"]);
});

test("anonymous nodes, lists and tags", () => {
  const g = readExpected("(:X {l: [1, 2], d: date`2024-01-15`, t: time`10:30Z`})\n");
  assert.deepEqual(g.nodes, [":X {d: date`2024-01-15`, l: [1, 2], t: time`10:30:00Z`}"]);
});

test("tags meet their normal content", () => {
  assert.deepEqual(readExpected("(:X {t: time`10:30Z`})\n"), readExpected("(:X {t: time`10:30:00Z`})\n"));
});

const BREACHES: [string, RegExp][] = [
  ["(a", /does not parse/],
  ["{k: 1}\n(a)\n", /header record/],
  ["{}\n(a)\n", /header record/], // an empty header record is still one
  ["(a:X)\n(a:Y)\n", /defined more than once/],
  ["(a:X)\n(a)\n", /defined more than once/], // a bare repeated mention
  ["(a)\n[x | (a)]\n", /annotation/],
  ["(a)\n(b)\n(c)\n(a)-[:T]->(b)-[:U]->(c)\n", /path/],
  ["(a)\n(b)\n(c)\n[:T | (a), (b), (c)]\n", /at most two elements/],
  ["(a)-[:T]->(b)\n(a:X)\n(b:Y)\n", /defined|identifier alone/], // forward reference
  ["(a:X)-[:T]->(b:Y)\n", /identifier alone/],
  ["(a)\n(a)-[:T]->(b)\n", /not defined before the relationship/],
  ["(a)\n(b)\n(a)-->(b)\n", /exactly one type/],
  ["(a)\n(b)\n(a)-[:T:U]->(b)\n", /exactly one type/],
  ["(:X {m: {k: 1}})\n", /map value|does not parse/],
];
for (const [text, message] of BREACHES) {
  test(`breach: ${JSON.stringify(text)}`, () => {
    assert.throws(() => readExpected(text), (e) => e instanceof CaseFileError && message.test(e.message));
  });
}
