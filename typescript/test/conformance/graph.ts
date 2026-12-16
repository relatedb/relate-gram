// Graphs as sorted lines (ADR-015 section 2.3; port of graph.rs).
//
// A node is its sorted labels and its properties by sorted key, with each value as gram-value
// canonical text; a relationship is its type, its properties and the lines of its end nodes. Two
// graphs are equal when the sorted line lists are equal, which depends on no internal identifier and
// on no order.
import { array, compareUtf8, string as makeString, toText, unwrap, type Value } from "@gram-data/value";
import type { Connection } from "@relate/relate";
import { query } from "./db.ts";
import * as value from "./value.ts";

export interface Graph {
  nodes: string[];
  relationships: string[];
}

/** A graph with its lines sorted (by UTF-8 bytes, which is the order of code points). */
export function makeGraph(nodes: string[], relationships: string[]): Graph {
  return { nodes: [...nodes].sort(compareUtf8), relationships: [...relationships].sort(compareUtf8) };
}

export function graphEquals(a: Graph, b: Graph): boolean {
  const same = (x: string[], y: string[]) => x.length === y.length && x.every((l, i) => l === y[i]);
  return same(a.nodes, b.nodes) && same(a.relationships, b.relationships);
}

const PLAIN_KEY = /^[A-Za-z_.@-][A-Za-z0-9_.@-]*$/;

function text(v: Value): string {
  const r = toText(v);
  if (!r.ok) throw new Error(r.diagnostics.map((d) => d.message).join("; "));
  return r.value;
}

export function keyText(k: string): string {
  return PLAIN_KEY.test(k) ? k : text(unwrap(makeString(k)));
}

export function propsText(props: ReadonlyMap<string, Value>): string {
  const parts = [...props.entries()]
    .sort(([a], [b]) => compareUtf8(a, b))
    .map(([k, v]) => `${keyText(k)}: ${text(v)}`);
  return "{" + parts.join(", ") + "}";
}

export function nodeLine(labels: string[], props: ReadonlyMap<string, Value>): string {
  const ls = [...labels].sort(compareUtf8).map((x) => `:${x}`).join("");
  return `${ls}${ls ? " " : ""}${propsText(props)}`;
}

export function relationshipLine(ty: string, props: ReadonlyMap<string, Value>, start: string, end: string): string {
  return `(${start}) -[${ty} ${propsText(props)}]-> (${end})`;
}

function isGenerated(id: string): boolean {
  return id.length > 1 && (id[0] === "n" || id[0] === "r" || id[0] === "a") && /^[0-9]+$/.test(id.slice(1));
}

function float(v: unknown): number {
  if (typeof v === "number") return v;
  if (typeof v === "bigint") return Number(v);
  throw new Error(`expected a number, found ${String(v)}`);
}

function zOf(v: unknown): number | null {
  return v === null || v === undefined ? null : float(v);
}

type Id = number | bigint;

/** The properties of the node or relationship with internal id `id` as gram values. */
export function properties(conn: Connection, entity: string, id: Id, stripGenerated: boolean): Map<string, Value> {
  const rows = query(conn, `MATCH ${entity} WHERE id(e) = $id RETURN keys(e)`, { id });
  const keys = rows.length > 0 && rows[0][0] != null ? (rows[0][0] as string[]) : [];
  const out = new Map<string, Value>();
  for (const k of keys) {
    const p = { id, k };
    const r = query(conn, `MATCH ${entity} WHERE id(e) = $id RETURN valueType(e[$k]), toString(e[$k])`, p);
    const vt = r[0][0] as string;
    const txt = r[0][1] as string;
    const t = value.stripNotNull(vt);
    let val: Value;
    if (t.startsWith("LIST<POINT")) {
      const r2 = query(
        conn,
        `MATCH ${entity} WHERE id(e) = $id RETURN [x IN e[$k] | [x.srid, x.x, x.y, ` +
          "CASE WHEN x.srid IN [4979, 9157] THEN x.z ELSE null END]]",
        p,
      );
      val = array(
        (r2[0][0] as unknown[][]).map((f) => value.databasePoint(Number(f[0]), float(f[1]), float(f[2]), zOf(f[3]))),
      );
    } else if (t.startsWith("LIST<")) {
      const r2 = query(conn, `MATCH ${entity} WHERE id(e) = $id RETURN [x IN e[$k] | toString(x)]`, p);
      val = value.databaseList(vt, r2[0][0] as string[]);
    } else if (t === "POINT") {
      const r2 = query(
        conn,
        `MATCH ${entity} WHERE id(e) = $id RETURN e[$k].srid, e[$k].x, e[$k].y, ` +
          "CASE WHEN e[$k].srid IN [4979, 9157] THEN e[$k].z ELSE null END",
        p,
      );
      const f = r2[0];
      val = value.databasePoint(Number(f[0]), float(f[1]), float(f[2]), zOf(f[3]));
    } else {
      val = value.databaseScalar(vt, txt);
    }
    if (stripGenerated && k === "@id" && t === "STRING" && isGenerated(txt)) continue; // a generated identifier is compared without its `@id`
    out.set(k, val);
  }
  return out;
}

/**
 * Read the whole database as lines. With `stripGenerated`, an `@id` like `n0`, `r0` or `a0` is left out, so a
 * reload of an export equals the original (ADR-015 section 2.3).
 */
export function dumpDatabase(conn: Connection, stripGenerated = false): Graph {
  const lines = new Map<string, string>(); // keyed by the internal id's text (a number or a bigint)
  for (const [id, labels] of query(conn, "MATCH (e) RETURN id(e), labels(e) ORDER BY id(e)")) {
    const props = properties(conn, "(e)", id as Id, stripGenerated);
    lines.set(String(id), nodeLine(labels as string[], props));
  }
  const rels: string[] = [];
  for (const [id, ty, a, b] of query(conn, "MATCH (a)-[e]->(b) RETURN id(e), type(e), id(a), id(b) ORDER BY id(e)")) {
    const props = properties(conn, "()-[e]->()", id as Id, stripGenerated);
    rels.push(relationshipLine(ty as string, props, lines.get(String(a))!, lines.get(String(b))!));
  }
  return makeGraph([...lines.values()], rels);
}

function onlyIn(a: string[], b: string[]): string[] {
  const rest = [...b];
  const out: string[] = [];
  for (const x of a) {
    const i = rest.indexOf(x);
    if (i >= 0) rest.splice(i, 1);
    else out.push(x);
  }
  return out;
}

/** What differs between an expected graph and the one read from the database, as a message. */
export function describeDifference(expected: Graph, got: Graph): string {
  return [
    ...onlyIn(expected.nodes, got.nodes).map((l) => `expected node missing: ${l}`),
    ...onlyIn(got.nodes, expected.nodes).map((l) => `unexpected node: ${l}`),
    ...onlyIn(expected.relationships, got.relationships).map((l) => `expected relationship missing: ${l}`),
    ...onlyIn(got.relationships, expected.relationships).map((l) => `unexpected relationship: ${l}`),
  ].join("; ");
}
