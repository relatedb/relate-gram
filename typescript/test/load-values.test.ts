// Parameter binding of values.ts, and the loader's transaction handling (ports python/tests/test_load_values.py).
import assert from "node:assert/strict";
import { test } from "node:test";
import * as db from "./conformance/db.ts";
import { LoadFailure, pkg } from "./conformance/pkg.ts";
import { cypherName, typedParam } from "../src/values.ts";

test("cypherName doubles backticks", () => {
  assert.equal(cypherName("a`b"), "`a``b`");
  assert.throws(() => cypherName("a\0b"));
});

test("a point parameter has null for two dimensions", () => {
  const p = typedParam({ kind: "tagged", tag: "point", content: "SRID=4326;1 2" }) as any;
  assert.equal(p.x.value, 1);
  assert.equal(p.y.value, 2);
  assert.equal(p.z, null);
  assert.equal(p.srid, 4326n);
});

test("scalars and lists round trip", async () => {
  const api = await pkg();
  const conn = db.fresh("");
  api.load(conn, '(a:A {i: 1, f: 2.0, b: true, s: "x", l: [1, 2], e: []})');
  const r = conn.query("MATCH (n:A) RETURN n.i AS i, toString(n.f) AS f, n.b AS b, n.s AS s, n.l AS l, n.e AS e, n.`@id` AS id, n.i IS :: INTEGER AS isint");
  assert.deepEqual(r.rows, [{ i: 1, f: "2.0", b: true, s: "x", l: [1, 2], e: [], id: "a", isint: true }]);
});

test("a failed load rolls back everything", async () => {
  const api = await pkg();
  const conn = db.fresh("CREATE (:X {`@id`: 'a'}), (:X {`@id`: 'a'});");
  assert.throws(
    () => api.load(conn, "(a:A) (b:B)"),
    (e: unknown) => e instanceof LoadFailure && e.diagnostics.map((d) => d.code).join() === "match.db-duplicate",
  );
  assert.deepEqual(conn.query("MATCH (n) RETURN count(n) AS c").rows, [{ c: 2 }]);
  // the connection is usable and in no transaction afterwards
  api.load(conn, "(c:C)");
  assert.deepEqual(conn.query("MATCH (n) RETURN count(n) AS c").rows, [{ c: 3 }]);
});

test("a load inside a transaction is refused and leaves the transaction open", async () => {
  const api = await pkg();
  const conn = db.fresh("");
  conn.begin();
  conn.query("CREATE (:Mine)");
  assert.throws(
    () => api.load(conn, "(a:A)"),
    (e: unknown) => e instanceof LoadFailure && e.diagnostics.map((d) => d.code).join() === "load.in-transaction",
  );
  assert.deepEqual(conn.query("MATCH (n) RETURN count(n) AS c").rows, [{ c: 1 }]);
  conn.commit();
  assert.deepEqual(conn.query("MATCH (n:Mine) RETURN count(n) AS c").rows, [{ c: 1 }]);
});

test("a malformed file leaves no transaction open", async () => {
  const api = await pkg();
  const conn = db.fresh("");
  assert.throws(() => api.load(conn, "(a"), LoadFailure);
  api.load(conn, "(a:A)");
});

test("a database error after earlier writes rolls them back", async () => {
  const api = await pkg();
  const conn = db.fresh("");
  assert.throws(
    () => api.load(conn, '(a:A)-[:R]->(b:B {t: datetime`2024-01-15T10:30:00+01:00[Not/AZone]`})'),
    (e: unknown) => e instanceof LoadFailure && e.diagnostics.every((d) => d.code === "value.tag-content" || d.code === "load.database-error"),
  );
  assert.deepEqual(conn.query("MATCH (n) RETURN count(n) AS c").rows, [{ c: 0 }]);
});
