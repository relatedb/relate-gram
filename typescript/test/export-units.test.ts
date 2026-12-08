// Unit tests of export.ts: names, transaction handling, 16-bit vectors, normalize (ports python/tests/test_export_units.py).
import assert from "node:assert/strict";
import { test } from "node:test";
import { Database } from "@relate/relate";
import * as db from "./conformance/db.ts";
import { ExportFailure, pkg } from "./conformance/pkg.ts";
import { Code } from "../src/diagnostics.ts";
import { identifier, name } from "../src/export.ts";

test("identifier: integers and symbols", () => {
  assert.deepEqual(["42", "0", "-7", "-0", "n0", "_x.y-z@w"].map(identifier), ["42", "0", "-7", "-0", "n0", "_x.y-z@w"]);
  assert.equal(identifier("007"), "`007`");
  assert.equal(identifier("-00"), "`-00`");
});

test("identifier quotes what a symbol cannot hold", () => {
  assert.equal(identifier("my id"), "`my id`");
  assert.equal(identifier("@x"), "`@x`");
  assert.equal(identifier("true"), "`true`");
  assert.equal(identifier("false"), "`false`");
  assert.equal(identifier(""), "``");
  assert.equal(identifier("1a"), "`1a`");
  assert.equal(identifier("é"), "`é`"); // only ASCII letters make a symbol
});

test("identifier escapes", () => {
  assert.equal(identifier("a`b"), "`a\\`b`");
  assert.equal(identifier("a\\b"), "`a\\\\b`");
  assert.equal(identifier("a\nb\rc\td"), "`a\\nb\\rc\\td`");
  assert.equal(identifier("a\x01b"), "`a\x01b`");
  assert.equal(identifier("//x"), "`\\/\\/x`");
  assert.equal(identifier(" /x/"), "` \\/x/`");
});

test("name", () => {
  assert.equal(name("Person"), "Person");
  assert.equal(name("my type"), "`my type`");
  assert.equal(name("@k"), "`@k`");
  assert.equal(name("true"), "true");
});

test("export leaves the connection as it was", async () => {
  const api = await pkg();
  const conn = db.fresh("CREATE (:A {x: 1});");
  assert.equal(api.export(conn), "(n0:A {x: 1})\n");
  // not in a transaction afterwards: a begin works
  conn.begin();
  conn.rollback();
});

test("an open transaction is refused, then allowed after rollback", async () => {
  const api = await pkg();
  const conn = db.fresh("CREATE (:A);");
  conn.begin();
  assert.throws(
    () => api.export(conn),
    (e: unknown) => e instanceof ExportFailure && e.diagnostics.map((d) => d.code).join() === Code.EXPORT_IN_TRANSACTION,
  );
  conn.rollback();
  assert.equal(api.export(conn), "(n0:A)\n");
});

test("configuration errors", async () => {
  const api = await pkg();
  const conn = db.fresh();
  for (const s of [{ identity: "property" as const }, { identity: "generate" as const, nodeIdProperty: "x" }]) {
    assert.throws(
      () => api.export(conn, s),
      (e: unknown) => e instanceof ExportFailure && e.diagnostics.map((d) => d.code).join() === Code.EXPORT_CONFIG,
    );
  }
});

test("float types come from the database, not the JS value", async () => {
  const api = await pkg();
  const conn = db.fresh("CREATE (:A {f: 2.0, i: 2, g: -0.5, big: 9007199254740993, l: [1.0, 2.0], m: [1, 2]});");
  assert.equal(api.export(conn), "(n0:A {big: 9007199254740993, f: 2.0, g: -0.5, i: 2, l: [1.0, 2.0], m: [1, 2]})\n");
});

test("sixteen-bit vectors when the preview is open", async () => {
  process.env.RELATE_PREVIEW = "float16-coordinate-types";
  try {
    const api = await pkg();
    const conn = Database.open(":memory:").connect();
    conn.query("CREATE ({a: vector([1.0, -2.0], 2, FLOAT16), b: vector([1.0, -2.0], 2, BFLOAT16)})");
    const text = api.export(conn);
    const payload = (key: string) => Buffer.from(new RegExp(key + ": embedding`([^`]*)`").exec(text)![1], "base64").subarray(-4);
    // an f16 and a bf16 payload of (1, -2), after the header the writer produces
    assert.deepEqual([...payload("a")], [0x00, 0x3c, 0x00, 0xc0]);
    assert.deepEqual([...payload("b")], [0x80, 0x3f, 0x00, 0xc0]);
  } catch (e) {
    if (String(e).includes("preview")) return; // the engine fixed its flag before this test ran
    throw e;
  } finally {
    delete process.env.RELATE_PREVIEW;
  }
});

test("normalize", async () => {
  const api = await pkg();
  assert.equal(api.normalize("(a:Person {name: 'Ann'})-[:KNOWS]->(b)\n"), "(a:Person {name: Ann})\n(b)\n\n(a)-[r0:KNOWS]->(b)\n");
});
