/**
 * Matching a load plan against the database and writing it in one transaction (ports python/src/relate_gram/load.py
 * and src/load.rs; ADR-001 section 2.7, ADR-004, ADR-011, ADR-014, ADR-018 section 2.2).
 *
 * Transaction: the client has no accessor for transaction state, so the load calls `begin()` first. A connection that
 * is already in a transaction throws a `RelateError` whose message says "already in a transaction"; that one error
 * becomes `load.in-transaction` and the caller's transaction is left untouched. Otherwise every statement runs inside
 * the transaction, which is committed on success and rolled back on any failure. A failed statement leaves the engine
 * transaction unusable, so nothing is retried.
 */

import type { Frame } from "@gram-data/frame";
import type { Connection, ParamValue } from "@relate/relate";
import { Code, Diagnostic, type Span } from "./diagnostics.ts";
import {
  nodeIdentity,
  relIdentity,
  isTyped,
  referenceOnlyWarning,
  planHasErrors,
  type LoadPlan,
  type Lowered,
  type PlannedNode,
} from "./profile.ts";
import { Malformed, read } from "./read.ts";
import { LoadFailure, type LoadCounts, type LoadReport } from "./report.ts";
import { resolveLoadSettings, type LoadSettings, type ResolvedLoadSettings } from "./settings.ts";
import { tagFromName } from "./typed.ts";
import { cypherName, embeddingKind, groupItems, NotStorable, NulInName, toValue, typedExpr, typedParam, typedTag, zoneOf } from "./values.ts";

/** The most rows one statement carries (research R5). */
const BATCH = 5_000;

/** Errors that end the load: rolled back, reported. */
class Errors extends Error {
  readonly diagnostics: Diagnostic[];
  constructor(diagnostics: Diagnostic[]) {
    super("the load failed");
    this.diagnostics = diagnostics;
  }
}

function message(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

function dbError(e: unknown): Diagnostic {
  return Diagnostic.error(Code.LOAD_DATABASE_ERROR, null, message(e));
}

function name(text: string): string {
  try {
    return cypherName(text);
  } catch (e) {
    if (e instanceof NulInName) throw new Errors([dbError("a name contains a NUL")]);
    throw e;
  }
}

/** Code point order, as Rust's string order and Python's. */
function compare(a: string, b: string): number {
  return Buffer.compare(Buffer.from(a), Buffer.from(b));
}

function sortedUnique(items: readonly string[]): string[] {
  return [...new Set(items)].sort(compare);
}

type Row = Record<string, unknown>;

/** An integer read back from the database (`number` when safe, `bigint` beyond), as a `bigint`. */
function int(v: unknown): bigint | null {
  if (typeof v === "bigint") return v;
  if (typeof v === "number" && Number.isInteger(v)) return BigInt(v);
  return null;
}

function text(v: unknown): string | null {
  return typeof v === "string" ? v : null;
}

function labelPattern(v: string, labels: string[]): string {
  return v + labels.map((l) => ":" + name(l)).join("");
}

function run(conn: Connection, cypher: string, params?: Record<string, ParamValue>): Row[] {
  try {
    return (params === undefined ? conn.query(cypher) : conn.query(cypher, params)).rows;
  } catch (e) {
    throw new Errors([dbError(e)]);
  }
}

function props(identity: string | null, list: [string, Lowered][]): Record<string, ParamValue> {
  const out: Record<string, ParamValue> = {};
  if (identity !== null) out["@id"] = identity;
  for (const [k, v] of list) {
    if (isTyped(v)) continue;
    try {
      out[k] = toValue(v.value);
    } catch (e) {
      if (e instanceof NotStorable) throw new Errors([dbError(e)]);
      throw e;
    }
  }
  return out;
}

interface StoredRel {
  id: bigint;
  ty: string;
  start: bigint;
  end: bigint;
}

interface IdentityTable {
  nodes: Map<string, bigint[]>;
  rels: Map<string, StoredRel[]>;
}

function push<K, V>(m: Map<K, V[]>, k: K, v: V): void {
  const list = m.get(k);
  if (list === undefined) m.set(k, [v]);
  else list.push(v);
}

/**
 * One scan of the existing elements, as a table from identity text (ADR-001 section 2.7). A stored identity is a
 * string or an integer; the database decides which (a FLOAT 2.0 reads back as the number 2).
 */
function scan(conn: Connection, s: ResolvedLoadSettings): IdentityTable {
  const nodeProp = name(s.nodeIdProperty ?? "@id");
  const relProp = name(s.relationshipIdProperty ?? "@id");
  const table: IdentityTable = { nodes: new Map(), rels: new Map() };
  const as = (v: string) => `CASE WHEN ${v} IS :: STRING THEN ${v} WHEN ${v} IS :: INTEGER THEN toString(${v}) ELSE null END`;
  for (const row of run(conn, `MATCH (n) RETURN id(n) AS id, ${as(`n.${nodeProp}`)} AS t`)) {
    const id = int(row.id);
    const t = text(row.t);
    if (id !== null && t !== null) push(table.nodes, t, id);
  }
  for (const row of run(
    conn,
    `MATCH (a)-[r]->(b) RETURN id(r) AS id, ${as(`r.${relProp}`)} AS t, type(r) AS ty, id(a) AS s, id(b) AS e`,
  )) {
    const t = text(row.t);
    if (t === null) continue;
    const id = int(row.id);
    const start = int(row.s);
    const end = int(row.e);
    const ty = text(row.ty);
    if (id === null || start === null || end === null || ty === null) continue;
    push(table.rels, t, { id, ty, start, end });
  }
  return table;
}

/** For each planned element, the stored element it matches, if any. Throws `Errors`. */
function resolve(plan: LoadPlan, table: IdentityTable, s: ResolvedLoadSettings): [(bigint | null)[], (bigint | null)[]] {
  const errors: Diagnostic[] = [];
  // Nodes and relationships share the `@id` space only when both use it.
  const shared = s.nodeIdProperty === null && s.relationshipIdProperty === null;
  const node: (bigint | null)[] = [];
  for (const n of plan.nodes) {
    const t = nodeIdentity(n, s);
    if (t === null) {
      node.push(null);
      continue;
    }
    const found = table.nodes.get(t);
    if (found === undefined || found.length === 0) {
      if (shared && table.rels.has(t)) {
        errors.push(Diagnostic.error(Code.MATCH_KIND_DIFFERS, n.span, `\`${t}\` is a stored relationship, and the file uses it as a node`));
      }
      node.push(null);
    } else if (found.length === 1) {
      node.push(found[0]);
    } else {
      errors.push(
        Diagnostic.error(Code.MATCH_DB_DUPLICATE, n.span, `${found.length} stored nodes have the identity \`${t}\`: ids ${found.join(", ")}`),
      );
      node.push(null);
    }
  }
  const rel: (bigint | null)[] = [];
  for (const r of plan.rels) {
    const t = relIdentity(r, s);
    if (t === null) {
      rel.push(null);
      continue;
    }
    const found = table.rels.get(t);
    if (found === undefined || found.length === 0) {
      if (shared && table.nodes.has(t)) {
        errors.push(Diagnostic.error(Code.MATCH_KIND_DIFFERS, r.span, `\`${t}\` is a stored node, and the file uses it as a relationship`));
      }
      rel.push(null);
    } else if (found.length === 1) {
      const one = found[0];
      const ty = r.relType ?? "";
      if (one.ty !== ty || node[r.start] !== one.start || node[r.end] !== one.end) {
        errors.push(
          Diagnostic.error(
            Code.MATCH_TYPE_DIFFERS,
            r.span,
            `the stored relationship \`${t}\` is \`${one.ty}\` from node ${one.start} to node ${one.end}; ` +
              `the file has \`${ty}\` between different nodes or a different type`,
          ),
        );
      }
      rel.push(one.id);
    } else {
      errors.push(
        Diagnostic.error(
          Code.MATCH_DB_DUPLICATE,
          r.span,
          `${found.length} stored relationships have the identity \`${t}\`: ids ${found.map((m) => m.id).join(", ")}`,
        ),
      );
      rel.push(null);
    }
  }
  if (errors.length > 0) throw new Errors(errors);
  return [node, rel];
}

/**
 * Find out, before anything is written, whether the database accepts 16-bit vectors, if the plan holds any `F16`
 * or `BF16` embedding (ADR-014 section 2.2). The loader never sets the flag.
 */
function probeSixteenBit(conn: Connection, plan: LoadPlan): void {
  const affected: (Span | null)[] = [];
  for (const list of [...plan.nodes.map((n) => n.props), ...plan.rels.map((r) => r.props)]) {
    for (const [, v] of list) {
      const kind = embeddingKind(v);
      if (kind === "FLOAT16" || kind === "BFLOAT16") affected.push(v.span);
    }
  }
  if (affected.length === 0) return;
  try {
    conn.query("RETURN vector([0.0], 1, FLOAT16)");
  } catch (e) {
    throw new Errors(
      affected.map((span) =>
        Diagnostic.error(
          Code.VALUE_TAG_CONTENT,
          span,
          `this database does not accept 16-bit vectors (${message(e)}); start the process with ` +
            "RELATE_PREVIEW=float16-coordinate-types to load `F16` and `BF16` embeddings",
        ),
      ),
    );
  }
}

/**
 * Report a database rejection of one group as `value.tag-content` at the values it names, found by matching the text
 * the message quotes (ADR-011 section 2.3).
 */
function typedFailure(msg: string, values: Lowered[]): Diagnostic[] {
  const items = groupItems(values);
  let hits = items.filter((i) => {
    if (i.content === "") return false;
    if (msg.includes(i.content)) return true;
    const z = zoneOf(i.content);
    return z !== null && msg.includes(z);
  });
  if (hits.length === 0) hits = items.slice(0, 1);
  return hits.map((i) =>
    Diagnostic.error(Code.VALUE_TAG_CONTENT, i.span, `the database rejected the content of the \`${i.tag}\` tag: ${msg}`),
  );
}

interface TypedWrite {
  node: boolean;
  id: bigint;
  key: string;
  value: Lowered;
}

/** One batched statement per (element kind, key, tag, scalar or list) group, by internal id, after the basic properties (ADR-011 section 2.7). */
function writeTyped(conn: Connection, plan: LoadPlan, nodeIds: bigint[], relIds: bigint[]): void {
  const writes: TypedWrite[] = [];
  plan.nodes.forEach((n, k) => {
    for (const [key, v] of n.props) if (isTyped(v)) writes.push({ node: true, id: nodeIds[k], key, value: v });
  });
  plan.rels.forEach((r, k) => {
    for (const [key, v] of r.props) if (isTyped(v)) writes.push({ node: false, id: relIds[k], key, value: v });
  });
  interface Group {
    node: boolean;
    key: string;
    tag: string;
    kind: string;
    list: boolean;
    members: TypedWrite[];
  }
  const groups = new Map<string, Group>();
  for (const w of writes) {
    const tag = typedTag(w.value);
    if (tag === null) continue;
    const kind = embeddingKind(w.value);
    const list = w.value.value.kind === "array";
    const id = JSON.stringify([w.node, w.key, tag, kind, list]);
    const g = groups.get(id);
    if (g === undefined) groups.set(id, { node: w.node, key: w.key, tag, kind, list, members: [w] });
    else g.members.push(w);
  }
  // The Rust loader walks its groups in key order (a BTreeMap); keep that order.
  const ordered = [...groups.values()].sort(
    (a, b) =>
      Number(a.node) - Number(b.node) ||
      compare(a.key, b.key) ||
      compare(a.tag, b.tag) ||
      compare(a.kind, b.kind) ||
      Number(a.list) - Number(b.list),
  );
  for (const g of ordered) {
    const tag = tagFromName(g.tag)!;
    const nm = name(g.key);
    const expr = g.list ? `[x IN r.v | ${typedExpr(tag, g.kind, "x")}]` : typedExpr(tag, g.kind, "r.v");
    const pattern = g.node ? "(n)" : "()-[n]->()";
    const cypher = `UNWIND $rows AS r MATCH ${pattern} WHERE id(n) = r.id SET n.${nm} = ${expr}`;
    for (let at = 0; at < g.members.length; at += BATCH) {
      const chunk = g.members.slice(at, at + BATCH);
      const rows = chunk.map((m) => {
        const v = m.value.value;
        return { id: m.id, v: v.kind === "array" ? v.items.map(typedParam) : typedParam(v) };
      });
      try {
        run(conn, cypher, { rows });
      } catch (e) {
        if (e instanceof Errors) throw new Errors(typedFailure(e.diagnostics[0].message, chunk.map((m) => m.value)));
        throw e;
      }
    }
  }
}

interface Written {
  nodesCreated: number;
  nodesUpdated: number;
  relationshipsCreated: number;
  relationshipsUpdated: number;
  /** Warnings that depend on what the database held. */
  warnings: Diagnostic[];
}

function labelSet(n: PlannedNode): string[] {
  return sortedUnique(n.labels);
}

function sameList(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((x, i) => x === b[i]);
}

function writePlan(
  conn: Connection,
  plan: LoadPlan,
  s: ResolvedLoadSettings,
  nodeMatch: (bigint | null)[],
  relMatch: (bigint | null)[],
): { written: Written; nodeIds: bigint[]; relIds: bigint[] } {
  const written: Written = { nodesCreated: 0, nodesUpdated: 0, relationshipsCreated: 0, relationshipsUpdated: 0, warnings: [] };
  const ids: bigint[] = nodeMatch.map((m) => m ?? 0n);
  // With an identity property the gram identifier is not stored (ADR-001 section 2.10).
  const nodeStored = (n: { key: string | null }) => (s.nodeIdProperty !== null ? null : n.key);
  const relStored = (r: { key: string | null }) => (s.relationshipIdProperty !== null ? null : r.key);

  // Create the unmatched nodes: runs of consecutive nodes with one label set, in order of appearance.
  const toCreate = plan.nodes.map((_, i) => i).filter((i) => nodeMatch[i] === null);
  for (let i = 0; i < toCreate.length; ) {
    const labels = labelSet(plan.nodes[toCreate[i]]);
    let j = i;
    while (j < toCreate.length && j - i < BATCH && sameList(labelSet(plan.nodes[toCreate[j]]), labels)) j++;
    const pattern = labelPattern("n", labels);
    const rows = toCreate.slice(i, j).map((k) => ({ i: k, props: props(nodeStored(plan.nodes[k]), plan.nodes[k].props) }));
    const result = run(conn, `UNWIND $rows AS r CREATE (${pattern}) SET n = r.props RETURN r.i AS i, id(n) AS id`, { rows });
    if (result.length !== j - i) throw new Errors([dbError("a node batch returned an unexpected number of rows")]);
    for (const row of result) {
      const k = int(row.i);
      const nid = int(row.id);
      if (k === null || nid === null) throw new Errors([dbError("a node batch returned a non-integer id")]);
      ids[Number(k)] = nid;
    }
    written.nodesCreated += j - i;
    i = j;
  }

  // Update the matched nodes the file defines: the file's properties win, stated labels are added, nothing else
  // changes. A matched reference is left alone.
  const matchedDefined = plan.nodes.map((_, i) => i).filter((i) => nodeMatch[i] !== null && plan.nodes[i].defined);
  for (let at = 0; at < matchedDefined.length; at += BATCH) {
    const rows = matchedDefined.slice(at, at + BATCH).map((k) => ({ id: ids[k], props: props(null, plan.nodes[k].props) }));
    run(conn, "UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET n += r.props", { rows });
  }
  const byLabels = new Map<string, { labels: string[]; rows: { id: bigint }[] }>();
  for (const k of matchedDefined) {
    const labels = labelSet(plan.nodes[k]);
    if (labels.length === 0) continue;
    const key = JSON.stringify(labels);
    const g = byLabels.get(key);
    if (g === undefined) byLabels.set(key, { labels, rows: [{ id: ids[k] }] });
    else g.rows.push({ id: ids[k] });
  }
  for (const key of [...byLabels.keys()].sort(compare)) {
    const { labels, rows } = byLabels.get(key)!;
    const pattern = labelPattern("n", labels);
    for (let at = 0; at < rows.length; at += BATCH) {
      run(conn, `UNWIND $rows AS r MATCH (n) WHERE id(n) = r.id SET ${pattern}`, { rows: rows.slice(at, at + BATCH) });
    }
  }
  written.nodesUpdated = matchedDefined.length;

  // Update the matched relationships.
  const matchedRels = plan.rels.map((_, i) => i).filter((i) => relMatch[i] !== null);
  for (let at = 0; at < matchedRels.length; at += BATCH) {
    const rows = matchedRels.slice(at, at + BATCH).map((k) => ({ id: relMatch[k]!, props: props(null, plan.rels[k].props) }));
    run(conn, "UNWIND $rows AS r MATCH ()-[x]->() WHERE id(x) = r.id SET x += r.props", { rows });
  }
  written.relationshipsUpdated = matchedRels.length;

  // Create the unmatched relationships: runs with one type, in order of appearance.
  const relIds: bigint[] = relMatch.map((m) => m ?? 0n);
  const relCreate = plan.rels.map((_, i) => i).filter((i) => relMatch[i] === null);
  const tyOf = (k: number) => plan.rels[k].relType ?? "";
  for (let i = 0; i < relCreate.length; ) {
    const ty = tyOf(relCreate[i]);
    let j = i;
    while (j < relCreate.length && j - i < BATCH && tyOf(relCreate[j]) === ty) j++;
    const rows = relCreate.slice(i, j).map((k) => ({
      i: k,
      s: ids[plan.rels[k].start],
      e: ids[plan.rels[k].end],
      props: props(relStored(plan.rels[k]), plan.rels[k].props),
    }));
    const result = run(
      conn,
      "UNWIND $rows AS r MATCH (a) WHERE id(a) = r.s MATCH (b) WHERE id(b) = r.e " +
        `CREATE (a)-[x:${name(ty)}]->(b) SET x = r.props RETURN r.i AS i, id(x) AS id`,
      { rows },
    );
    if (result.length !== j - i) throw new Errors([dbError("a relationship batch returned an unexpected number of rows")]);
    for (const row of result) {
      const k = int(row.i);
      const rid = int(row.id);
      if (k === null || rid === null) throw new Errors([dbError("a relationship batch returned a non-integer id")]);
      relIds[Number(k)] = rid;
    }
    written.relationshipsCreated += j - i;
    i = j;
  }

  // Nodes created only because they were referenced (ADR-001 section 2.3).
  plan.nodes.forEach((n, k) => {
    if (nodeMatch[k] === null) {
      const w = referenceOnlyWarning(n);
      if (w !== null) written.warnings.push(w);
    }
  });
  return { written, nodeIds: ids, relIds };
}

/** Match the plan against the database and write it; the caller owns the transaction. */
function write(conn: Connection, plan: LoadPlan, s: ResolvedLoadSettings): Written {
  probeSixteenBit(conn, plan);
  const table = scan(conn, s);
  const [nodeMatch, relMatch] = resolve(plan, table, s);
  const { written, nodeIds, relIds } = writePlan(conn, plan, s, nodeMatch, relMatch);
  writeTyped(conn, plan, nodeIds, relIds);
  return written;
}

function rollbackQuietly(conn: Connection): void {
  try {
    conn.rollback();
  } catch {
    // the transaction is already gone
  }
}

function sortKey(d: Diagnostic): number {
  return d.span !== null ? d.span.start : Infinity;
}

/**
 * Load gram text into a Relate database in one transaction (ports `relate_gram::load`). Throws `LoadFailure` on any
 * error; the database is then unchanged. A connection already in a transaction is refused with `load.in-transaction`
 * and left as it was.
 */
export function load(frame: Frame, conn: Connection, source: string | Uint8Array, settings: LoadSettings = {}): LoadReport {
  const s = resolveLoadSettings(settings);
  try {
    conn.begin();
  } catch (e) {
    if (message(e).includes("already in a transaction")) {
      throw LoadFailure.capped(
        [Diagnostic.error(Code.LOAD_IN_TRANSACTION, null, "the connection is already in a transaction; commit or roll it back first")],
        s.maxDiagnostics,
      );
    }
    throw LoadFailure.capped([dbError(e)], s.maxDiagnostics);
  }
  let plan: LoadPlan;
  let written: Written;
  try {
    try {
      plan = read(frame, source, settings);
    } catch (e) {
      if (e instanceof Malformed) throw new LoadFailure(e.diagnostics, e.total);
      throw e;
    }
    if (planHasErrors(plan)) throw LoadFailure.capped(plan.diagnostics, s.maxDiagnostics);
    try {
      written = write(conn, plan, s);
      conn.commit();
    } catch (e) {
      if (e instanceof Errors) throw LoadFailure.capped([...plan.diagnostics, ...e.diagnostics], s.maxDiagnostics);
      throw LoadFailure.capped([...plan.diagnostics, dbError(e)], s.maxDiagnostics);
    }
  } catch (e) {
    rollbackQuietly(conn);
    throw e;
  }

  const diagnostics = [...plan.diagnostics, ...written.warnings];
  const anonymous =
    plan.nodes.filter((n) => nodeIdentity(n, s) === null).length + plan.rels.filter((r) => relIdentity(r, s) === null).length;
  if (anonymous > 0) {
    diagnostics.push(Diagnostic.warning(Code.LOAD_ANONYMOUS, null, `${anonymous} element(s) were loaded without an identifier`));
  }
  diagnostics.sort((a, b) => (sortKey(a) < sortKey(b) ? -1 : sortKey(a) > sortKey(b) ? 1 : 0));
  const counts: LoadCounts = {
    nodesCreated: written.nodesCreated,
    nodesUpdated: written.nodesUpdated,
    relationshipsCreated: written.relationshipsCreated,
    relationshipsUpdated: written.relationshipsUpdated,
    elementsWithoutIdentifier: anonymous,
    referenceOnlyNodes: written.warnings.length,
    tagsDropped: diagnostics.filter((d) => d.code === Code.VALUE_TAG_DROPPED).length,
  };
  return { counts, warnings: diagnostics };
}
