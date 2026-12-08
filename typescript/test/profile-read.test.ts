// The reader (encoding, byte order mark, syntax errors) and the load plan (ports python/tests/test_profile_read.py).
import assert from "node:assert/strict";
import { test } from "node:test";
import { init } from "@gram-data/frame";
import { isTyped, nodeIdentity, relIdentity, referenceOnlyWarning, planHasErrors } from "../src/profile.ts";
import { invalidUtf8, Malformed, read } from "../src/read.ts";
import { resolveLoadSettings, type LoadSettings } from "../src/settings.ts";
import { pkg } from "./conformance/pkg.ts";

const frame = await init();
const api = await pkg();
const plan = (text: string, settings: LoadSettings = {}) => read(frame, text, settings);
const errorsOf = (text: string | Uint8Array) => api.check(text).diagnostics.filter((d) => d.isError());

test("bad UTF-8 is an error at its position", () => {
  const d = api.check(Uint8Array.from([...Buffer.from("(a)\n"), 0xff, ...Buffer.from("(b)")])).diagnostics[0];
  assert.deepEqual([d.code, d.line, d.column, d.offset], ["input.encoding", 2, 1, 4]);
});

test("invalid UTF-8 prefixes follow the maximal-subpart rule", () => {
  assert.equal(invalidUtf8(Buffer.from("héllo €")), null);
  assert.deepEqual(invalidUtf8(Uint8Array.from([0x61, 0xe2, 0x82])), { start: 1, length: 2 }); // truncated at the end
  assert.deepEqual(invalidUtf8(Uint8Array.from([0xe2, 0x82, 0x61])), { start: 0, length: 2 });
  assert.deepEqual(invalidUtf8(Uint8Array.from([0xed, 0xa0, 0x80])), { start: 0, length: 1 }); // a surrogate
  assert.deepEqual(invalidUtf8(Uint8Array.from([0xc0, 0x80])), { start: 0, length: 1 });
  assert.deepEqual(invalidUtf8(Uint8Array.from([0x80])), { start: 0, length: 1 });
});

test("a syntax error reports only syntax diagnostics", () => {
  const r = api.check("(a {k: })\n(b)-->(c)");
  assert.deepEqual(r.diagnostics.map((d) => d.code), ["parse.missing"]);
  assert.equal(r.hasErrors, true);
});

test("syntax errors are capped with a total", () => {
  const text = Array.from({ length: 5 }, () => "(a {k: })").join("\n");
  assert.throws(
    () => read(frame, text, { maxDiagnostics: 2 }),
    (e: unknown) => e instanceof Malformed && e.diagnostics.length === 2 && e.total === 5,
  );
});

test("the byte order mark is counted in offsets", () => {
  const d = errorsOf("﻿(a)-->(b)\n")[0];
  assert.deepEqual([d.code, d.line, d.column, d.offset], ["rel.no-type", 1, 4, 6]);
});

test("CRLF columns count bytes", () => {
  const ds = errorsOf("(a)-->(b)\r\n(c)-->(d)\r\n");
  assert.deepEqual(ds.map((d) => [d.line, d.column, d.offset]), [[1, 4, 3], [2, 4, 14]]);
});

test("columns and offsets count bytes, not characters", () => {
  const d = errorsOf("(`é` {k: 1})-->(b)")[0];
  assert.deepEqual([d.code, d.line, d.column, d.offset], ["rel.no-type", 1, 14, 13]);
});

test("the plan lists nodes and relationships in source order", () => {
  const p = plan('(ada:Person {name: "Ada"})\n(ada)-[k:KNOWS {since: 1840}]->(grace)\n(grace:Person)');
  assert.deepEqual(p.nodes.map((n) => n.key), ["ada", "grace"]);
  assert.deepEqual(p.nodes.map((n) => n.defined), [true, true]);
  assert.equal(p.rels.length, 1);
  const r = p.rels[0];
  assert.deepEqual([r.key, r.relType, r.start, r.end, r.defined], ["k", "KNOWS", 0, 1, true]);
  assert.deepEqual(r.props.map(([k, v]) => [k, v.value]), [["since", { kind: "integer", value: 1840n }]]);
  assert.equal(planHasErrors(p), false);
});

test("a left arrow swaps source and target", () => {
  const p = plan("(a:A)<-[:K]-(b:B)");
  const r = p.rels[0];
  assert.deepEqual([p.nodes[r.start].key, p.nodes[r.end].key], ["b", "a"]);
});

test("a chain gives a relationship per hop", () => {
  const p = plan("(a:A)-[:R]->(b:B)-[:S]->(c:C)<-[:T]-(d:D)");
  assert.deepEqual(
    p.rels.map((r) => [p.nodes[r.start].key, r.relType, p.nodes[r.end].key]),
    [["a", "R", "b"], ["b", "S", "c"], ["d", "T", "c"]],
  );
});

test("a reference-only node is not defined", () => {
  const p = plan("(a)-[:K]->(b)\n(a:A)");
  assert.deepEqual(p.nodes.map((n) => [n.key, n.defined]), [["a", true], ["b", false]]);
  assert.equal(referenceOnlyWarning(p.nodes[1])?.code, "id.reference-only");
  assert.equal(referenceOnlyWarning(p.nodes[0]), null);
});

test("an empty record is a definition", () => {
  assert.equal(plan("(a {})").nodes[0].defined, true);
});

test("anonymous elements and identity", () => {
  const s = resolveLoadSettings();
  const p = plan("(:A)-[:K]->(:B)");
  assert.deepEqual(p.nodes.map((n) => nodeIdentity(n, s)), [null, null]);
  assert.equal(relIdentity(p.rels[0], s), null);
  const raw = { nodeIdProperty: "email", relationshipIdProperty: "rid" };
  const s2 = resolveLoadSettings(raw);
  const p2 = plan('(a:A {email: "e"})-[:K {rid: 7}]->(b:B {email: 5})', raw);
  assert.deepEqual(p2.nodes.map((n) => nodeIdentity(n, s2)), ["e", "5"]);
  assert.equal(relIdentity(p2.rels[0], s2), "7");
});

test("values are typed gram values", () => {
  const p = plan(
    '(a {i: 1, f: 1.5, b: true, s: "x", w: bare, d: date`2024-01-15`, t: time`17:35Z`, xs: [1, 2], ds: [date`2024-01-01`], e: []})',
  );
  const props = new Map(p.nodes[0].props);
  assert.deepEqual(props.get("i")!.value, { kind: "integer", value: 1n });
  assert.deepEqual(props.get("f")!.value, { kind: "decimal", value: 1.5 });
  assert.deepEqual(props.get("b")!.value, { kind: "boolean", value: true });
  assert.deepEqual(props.get("w")!.value, { kind: "string", value: "bare" });
  assert.deepEqual(props.get("d")!.value, { kind: "tagged", tag: "date", content: "2024-01-15" });
  assert.deepEqual(props.get("t")!.value, { kind: "tagged", tag: "time", content: "17:35:00Z" }); // normal content
  assert.deepEqual(p.nodes[0].props.filter(([, v]) => isTyped(v)).map(([k]) => k), ["d", "t", "ds"]);
  assert.deepEqual(props.get("e")!.value, { kind: "array", items: [] });
});

test("an unrecognized tag loads as a string with a warning", () => {
  const p = plan("(a {s: md`x`})");
  assert.deepEqual(new Map(p.nodes[0].props).get("s")!.value, { kind: "string", value: "x" });
  assert.deepEqual(p.diagnostics.map((d) => d.code), ["value.tag-dropped"]);
});

test("a long decimal is the nearest float with a warning", () => {
  const p = plan("(a {n: 0.1000000000000000055511151231257827021181583404541015625001})");
  assert.deepEqual(p.diagnostics.map((d) => d.code), ["value.decimal-precision"]);
  assert.equal(new Map(p.nodes[0].props).get("n")!.value.kind, "decimal");
});

test("value positions come from provenance", () => {
  const p = plan('(a {x: [1, 2], y: "s"})');
  const props = new Map(p.nodes[0].props);
  const x = props.get("x")!;
  assert.deepEqual([x.span!.column, x.items.length], [8, 2]);
  assert.equal(props.get("y")!.span!.column, 19);
});

test("properties are in the order the author wrote them", () => {
  assert.deepEqual(plan("(a {z: 1, b: 2, m: 3})").nodes[0].props.map(([k]) => k), ["z", "b", "m"]);
});

test("a node first mentioned as a reference comes first", () => {
  const p = plan("(b)\n(a:A)-[:K]->(b:B)");
  assert.deepEqual(p.nodes.map((n) => n.key), ["b", "a"]);
  assert.deepEqual(p.nodes.map((n) => n.defined), [true, true]);
});

test("a duplicate definition names the first and the kind", () => {
  let [d] = errorsOf("(a:L)\n(a:M)");
  assert.deepEqual([d.code, d.line, d.column], ["id.duplicate-definition", 2, 2]);
  assert.ok(d.message.includes("node"));
  assert.deepEqual(d.related.map((r) => [r.label, r.line]), [["first defined here", 1]]);
  [d] = errorsOf("[r:K]\n(a)-[r:K]->(b)").filter((x) => x.code !== "construct.subject-pattern");
  assert.ok(d.message.includes("relationship"));
});

test("an endpoint conflict is at the repeated identifier with the first", () => {
  const ds = errorsOf("(a)-[r:R]->(b)\n(a)-[r]->(c)");
  assert.equal(ds.length, 1);
  assert.deepEqual([ds[0].code, ds[0].line, ds[0].column], ["id.endpoints-differ", 2, 6]);
  assert.deepEqual(ds[0].related.map((r) => [r.label, r.line]), [["first defined here", 1]]);
});

test("a kind conflict from an endpoint names the first use", () => {
  const ds = errorsOf("(a)-[r:R]->(b)\n(r)-[:Q]->(b)");
  assert.equal(ds.length, 1);
  assert.deepEqual([ds[0].code, ds[0].line, ds[0].column], ["id.kind-conflict", 2, 2]);
  assert.deepEqual(ds[0].related.map((r) => [r.label, r.line, r.column]), [["first used here", 1, 6]]);
  assert.deepEqual(api.check("(a {k: 1, k: 2})").diagnostics.map((d) => d.code), ["key.duplicate"]);
  assert.deepEqual(errorsOf('@d("x") (a)').map((d) => d.code), ["construct.annotation"]);
});

test("a duplicate key in a map value is a map, not a repeated key", () => {
  assert.deepEqual(errorsOf("(a {m: {k: 1, k: 2}})").map((d) => d.code), ["value.map"]);
});
