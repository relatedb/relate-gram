// `sum`, `merge` and `part`: what the conformance cases do not cover (the library's own inputs and usage errors).
import assert from "node:assert/strict";
import { test } from "node:test";
import { pkg } from "./conformance/pkg.ts";

const api = await pkg();
const codes = (r: ReturnType<typeof api.merge>) => r.diagnostics.map((d) => [d.input, d.diagnostic.code]);

test("usage errors are thrown", () => {
  assert.throws(() => api.merge(["(a)"], { nodeIdProperty: "email" }), /identity property/);
  assert.throws(() => api.part("(a)", 3), RangeError);
  assert.throws(() => api.part("(a)", 131072), RangeError);
});

test("merge of the parts is the graph, header record included", () => {
  const graph = '{\n  kind: "property-graph",\n  name: "people",\n}\n\n(ada:P)\n\n(ada)-[`ada~k1`:KNOWS]->(bo)\n\n(bo:P)\n';
  const g = api.merge([graph]).text!;
  const made = api.part(g, 4).layout!;
  const back = api.merge([{ root: { name: "d/root.gram", data: made.root }, files: made.files.map(([name, data]) => ({ name: `d/${name}`, data })) }]);
  assert.equal(back.text, g);
  assert.equal(back.hasErrors, false);
});

test("a directory has one header record", () => {
  const two = { files: [{ name: "d/a.gram", data: '{name: "x"}\n(a)' }, { name: "d/b.gram", data: '{name: "x"}\n(b)' }] };
  const r = api.merge([two]);
  assert.deepEqual(codes(r), [[1, "file.duplicate-record"]]);
  assert.match(r.diagnostics[0].diagnostic.message, /at d\/a\.gram:1:1;/);
  assert.equal(r.text, null);
});

test("the root file of a layout is checked and numbered first", () => {
  const root = { name: "d/root.gram", data: '{kind: "composite-property-graph", files: 3, partition: "sha256"}' };
  const r = api.merge(["(z)", { root, files: [{ name: "d/p0.gram", data: '{name: "x"}\n(a)' }] }]);
  assert.deepEqual(codes(r), [[1, "layout.root"], [2, "file.duplicate-record"]]);
});

test("merge counts what it replaces, and sum what it renames", () => {
  const m = api.merge(["(a {k: 1})\n(a)-[r:T]->(a)", "(a {k: 2})\n(a)-[r:U]->(a)"]);
  assert.deepEqual([m.replacedValues, m.replacedTypes], [1, 1]);
  assert.equal(api.sum(["(a {})", "(a {})"]).renamed, 1);
});

test("a counter has no largest value", () => {
  const r = api.sum(["(`x#99999999999999999999` {})", "(`x#99999999999999999999` {})"]);
  assert.match(r.text!, /x#100000000000000000000/);
});

test("a root file with a syntax error is reported", () => {
  const root = { name: "d/root.gram", data: '{kind: "composite-property-graph", files: 4, partition: "sha256"}\n(a\n' };
  const r = api.merge([{ root, files: [] }]);
  assert.equal(r.hasErrors, true);
  assert.equal(r.text, null);
});

test("a syntax error is reported when no diagnostics are wanted", () => {
  const zero = { maxDiagnostics: 0 };
  const done = api.merge(["(a:A)\n", "(b:B\n"], zero);
  assert.equal(done.hasErrors, true);
  assert.equal(done.text, null);
});

test("an identifier with a backtick is found in another file", () => {
  const files = [
    { name: "d/x.gram", data: "(a)-[`r\\`x`]->(b)\n" },
    { name: "d/y.gram", data: "(a)-[`r\\`x`:T]->(b)\n(a:A)\n(b:B)\n" },
  ];
  const done = api.sum([{ files }]);
  assert.deepEqual(codes(done), []);
});

test("a root file of another kind is an error", () => {
  for (const data of ['{kind: "property-graph", files: 1, partition: "sha256"}\n', '{files: 1, partition: "sha256"}\n']) {
    const done = api.merge([{ files: [{ name: "d/p000.gram", data: "(a:A)\n" }], root: { name: "d/root.gram", data } }]);
    assert.equal(done.hasErrors, true, data);
    assert.equal(done.text, null);
  }
});

test("part takes a number of files, not something that converts to one", () => {
  for (const files of [true, "4"]) assert.throws(() => api.part("(a)", files as unknown as number), RangeError);
});

test("values that differ only in a text tag are one value", () => {
  const r = api.merge(["(a {s: md`x`, l: [md`y`, \"z\"]})", '(a {s: "x", l: ["y", sql`z`]})']);
  assert.equal(r.replacedValues, 0);
  assert.equal(r.text, '(a {\n  l: [md`y`, sql`z`],\n  s: md`x`,\n})\n');
});
