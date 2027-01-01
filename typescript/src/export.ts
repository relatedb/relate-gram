/**
 * Exporting a Relate database as gram text (ports python/src/relate_gram/export.py, src/export.rs, src/names.rs;
 * ADR-002, ADR-006, ADR-011, ADR-013, ADR-014).
 *
 * The database is read in one transaction, nodes and relationships in `id()` order. Every problem is collected
 * before any text is produced.
 *
 * Reading values: a stored FLOAT with an integral value reads back as the JS number `2`, the same as an INTEGER, so
 * the database's own type is read with `valueType()` in the same statement and decides the kind. Dates, times,
 * durations and UUIDs are written from Cypher's `toString` (the client classes carry components, not the text; a
 * UUID arrives as a plain string). Points and vectors are read from the client classes.
 *
 * Transaction state: the client has no accessor, so the export calls `begin()` first. A connection that is already
 * in a transaction throws a `RelateError` whose message says "already in a transaction"; that becomes
 * `export.in-transaction` and the caller's transaction is left untouched. Otherwise the reads run inside the
 * transaction, which is rolled back at the end.
 */

import type { Connection } from "@relate/relate";
import { Embedding, array, boolean, decimal, integer, string, tagged, toText, type EmbeddingDtype, type Result, type Value } from "@gram-data/value";
import { Code, Diagnostic } from "./diagnostics.ts";
import { ExportFailure } from "./report.ts";
import type { ExportSettings } from "./settings.ts";

// --- names (ports src/names.rs) --------------------------------------------------------------------

function isSymbol(text: string): boolean {
  return /^[A-Za-z_][A-Za-z0-9_.@-]*$/.test(text);
}

/** `-?(0|[1-9][0-9]*)` with ASCII digits. */
function isInteger(text: string): boolean {
  return /^-?(0|[1-9][0-9]*)$/.test(text);
}

const WHITE_SPACE = /^[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]$/;

const COMMON_ESCAPES: Record<string, string> = { "\\": "\\\\", "\n": "\\n", "\r": "\\r", "\t": "\\t", "\b": "\\b", "\f": "\\f" };
const BACKTICK_ESCAPES: Record<string, string> = { ...COMMON_ESCAPES, "`": "\\`" };
const QUOTE_ESCAPES: Record<string, string> = { ...COMMON_ESCAPES, '"': '\\"' };

/**
 * `text` with the escapes of a quoted gram text. With `escapeSlashes`, for a name, a "/" in the leading run of
 * blanks and slashes is escaped (SPIKE-003): a comment token can otherwise start where a quoted text starts.
 * A value is written as it is (ADR-013 section 2.5).
 */
function escaped(text: string, escapes: Record<string, string>, escapeSlashes: boolean): string {
  let out = "";
  let leading = escapeSlashes;
  for (const c of text) {
    if (leading && c === "/") {
      out += "\\/";
      continue;
    }
    if (!WHITE_SPACE.test(c)) leading = false;
    out += escapes[c] ?? c;
  }
  return out;
}

function backticked(text: string): string {
  return "`" + escaped(text, BACKTICK_ESCAPES, true) + "`";
}

/** A string value as gram text: double quoted (ADR-025 sections 2.2 and 2.7). */
export function stringLiteral(text: string): string {
  return '"' + escaped(text, QUOTE_ESCAPES, false) + '"';
}

/** The text of a value, or why it has none. */
export type TextResult = { ok: true; value: string } | { ok: false; diagnostics: readonly { message: string }[] };

/**
 * A property value as gram text: every plain string double quoted, a tagged string inline, and anything else as
 * gram-value writes it.
 */
export function valueToText(value: Value): TextResult {
  if (value.kind === "string") return { ok: true, value: stringLiteral(value.value) };
  if (value.kind === "tagged") return { ok: true, value: `${value.tag}\`${escaped(value.content, BACKTICK_ESCAPES, false)}\`` };
  if (value.kind === "array") {
    const parts: string[] = [];
    for (const item of value.items) {
      if (item.kind === "array" || item.kind === "map") return { ok: false, diagnostics: [{ message: "an array holds only scalars" }] };
      const r = valueToText(item);
      if (!r.ok) return r;
      parts.push(r.value);
    }
    return { ok: true, value: `[${parts.join(", ")}]` };
  }
  return toText(value);
}

/** An element identifier as gram text: a bare integer or symbol when it can be one, else backticked. */
export function identifier(text: string): string {
  return isInteger(text) || (isSymbol(text) && text !== "true" && text !== "false") ? text : backticked(text);
}

/** A label, relationship type or property key as gram text. */
export function name(text: string): string {
  return isSymbol(text) ? text : backticked(text);
}

// --- errors ---------------------------------------------------------------------------------------

function error(code: string, message: string): Diagnostic {
  return Diagnostic.error(code, null, message);
}

function message(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

/** A value with no gram form; the text is the reason. */
class NoForm extends Error {}

/** A failure of the read; carries its diagnostic. */
class ReadError extends Error {
  readonly diagnostic: Diagnostic;
  constructor(diagnostic: Diagnostic) {
    super(diagnostic.message);
    this.diagnostic = diagnostic;
  }
}

function dbError(e: unknown): Diagnostic {
  return error(Code.LOAD_DATABASE_ERROR, message(e));
}

// --- the read -------------------------------------------------------------------------------------

/** (valueType name, gram tag) of the typed kinds read through Cypher's `toString`. */
const TYPED: [string, string][] = [
  ["DATE", "date"],
  ["ZONED TIME", "time"],
  ["LOCAL TIME", "localtime"],
  ["ZONED DATETIME", "datetime"],
  ["LOCAL DATETIME", "localdatetime"],
  ["DURATION", "duration"],
  ["UUID", "uuid"],
];
const TYPED_BY_TYPE = new Map<string, { tag: string; isList: boolean }>();
for (const [vt, tag] of TYPED) {
  TYPED_BY_TYPE.set(`${vt} NOT NULL`, { tag, isList: false });
  TYPED_BY_TYPE.set(`LIST<${vt} NOT NULL> NOT NULL`, { tag, isList: true });
}
const TYPED_NAMES = [...TYPED_BY_TYPE.keys()].map((t) => `'${t}'`).join(", ");

/** The Cypher expression listing an element's properties as `[key, valueType, text]` (text only for typed kinds). */
function propertyColumn(v: string): string {
  return (
    `[k IN keys(${v}) | [k, valueType(${v}[k]), CASE WHEN NOT valueType(${v}[k]) IN [${TYPED_NAMES}] THEN null ` +
    `WHEN valueType(${v}[k]) STARTS WITH 'LIST<' THEN [x IN ${v}[k] | toString(x)] ELSE toString(${v}[k]) END]]`
  );
}

interface Prop {
  value: unknown;
  /** The database's type name of the value. */
  type: string;
  /** The `toString` text (or texts, for a list) of a typed kind. */
  text: string | string[] | null;
}

interface Elem {
  id: bigint;
  props: Map<string, Prop>;
}

interface NodeElem extends Elem {
  labels: string[];
}

interface RelElem extends Elem {
  type: string;
  start: bigint;
  end: bigint;
}

/** Code point order, as Rust's string order. */
function compare(a: string, b: string): number {
  return Buffer.compare(Buffer.from(a), Buffer.from(b));
}

function asInt(v: unknown): bigint | null {
  if (typeof v === "bigint") return v;
  if (typeof v === "number" && Number.isInteger(v)) return BigInt(v);
  return null;
}

type Row = Record<string, unknown>;

function parseProps(properties: unknown, column: unknown): Map<string, Prop> {
  const bad = () => new ReadError(dbError("unexpected property column"));
  if (typeof properties !== "object" || properties === null || !Array.isArray(column)) throw bad();
  const values = properties as Record<string, unknown>;
  const entries: [string, Prop][] = [];
  for (const entry of column) {
    if (!Array.isArray(entry) || entry.length !== 3 || typeof entry[0] !== "string" || typeof entry[1] !== "string") throw bad();
    const [key, type, text] = entry as [string, string, unknown];
    const shape = TYPED_BY_TYPE.get(type);
    if (shape !== undefined) {
      if (shape.isList ? !(Array.isArray(text) && text.every((s) => typeof s === "string")) : typeof text !== "string") throw bad();
    }
    entries.push([key, { value: values[key], type, text: shape === undefined ? null : (text as string | string[]) }]);
  }
  entries.sort((a, b) => compare(a[0], b[0]));
  return new Map(entries);
}

function beginTransaction(conn: Connection): void {
  try {
    conn.begin();
  } catch (e) {
    if (/already in a transaction/i.test(message(e))) {
      throw new ReadError(error(Code.EXPORT_IN_TRANSACTION, "the connection is already in a transaction; commit or roll it back first"));
    }
    throw new ReadError(dbError(e));
  }
}

function readGraph(conn: Connection): { nodes: NodeElem[]; rels: RelElem[] } {
  beginTransaction(conn);
  let nodeRows: Row[];
  let relRows: Row[];
  try {
    try {
      nodeRows = conn.query(
        `MATCH (n) RETURN id(n) AS id, labels(n) AS labels, properties(n) AS props, ${propertyColumn("n")} AS typed ORDER BY id(n)`,
      ).rows;
      relRows = conn.query(
        `MATCH (a)-[r]->(b) RETURN id(r) AS id, type(r) AS type, properties(r) AS props, id(a) AS a, id(b) AS b, ` +
          `${propertyColumn("r")} AS typed ORDER BY id(r)`,
      ).rows;
    } finally {
      conn.rollback();
    }
  } catch (e) {
    throw new ReadError(dbError(e));
  }

  const nodes: NodeElem[] = [];
  for (const row of nodeRows) {
    const id = asInt(row.id);
    if (id === null || !Array.isArray(row.labels)) throw new ReadError(dbError("unexpected node row"));
    nodes.push({
      id,
      props: parseProps(row.props, row.typed),
      labels: (row.labels as unknown[]).filter((l): l is string => typeof l === "string").sort(compare),
    });
  }
  const rels: RelElem[] = [];
  for (const row of relRows) {
    const id = asInt(row.id);
    const start = asInt(row.a);
    const end = asInt(row.b);
    if (id === null || start === null || end === null || typeof row.type !== "string") {
      throw new ReadError(dbError("unexpected relationship row"));
    }
    rels.push({ id, type: row.type, start, end, props: parseProps(row.props, row.typed) });
  }
  return { nodes, rels };
}

// --- values ---------------------------------------------------------------------------------------

function unwrap<T>(result: Result<T> | { ok: true; value: T } | { ok: false; diagnostics: readonly { message: string }[] }): T {
  if (result.ok) return result.value;
  throw new NoForm(result.diagnostics.map((d) => d.message).join("; "));
}

function tag(name: string, content: string): Value {
  return unwrap(tagged(name, content));
}

function canonical(v: Value): string {
  return unwrap(valueToText(v));
}

/** The shortest decimal that reads back as the same number, no exponent and no `.0`; `-0` is `0`. */
function coordinateText(v: number): string {
  if (v === 0) return "0";
  const s = String(v); // shortest round-trip; may use an exponent
  const m = /^(-?)(\d+)(?:\.(\d+))?(?:e([+-]\d+))?$/.exec(s);
  if (m === null) throw new NoForm(`the coordinate ${s} has no gram form`);
  const [, sign, whole, frac = "", exp = "0"] = m;
  const digits = whole + frac;
  const point = whole.length + Number(exp);
  let out: string;
  if (point <= 0) out = "0." + "0".repeat(-point) + digits;
  else if (point >= digits.length) out = digits + "0".repeat(point - digits.length);
  else out = digits.slice(0, point) + "." + digits.slice(point);
  if (out.includes(".")) out = out.replace(/0+$/, "").replace(/\.$/, "");
  return sign + out;
}

function pointText(p: { srid: number; x: number; y: number; z?: number }): string {
  const { srid, x, y, z } = p;
  if (![x, y, ...(z === undefined ? [] : [z])].every(Number.isFinite)) {
    throw new NoForm("a point with a coordinate that is not finite has no gram form");
  }
  if ((srid === 4326 || srid === 7203) && z === undefined) return `SRID=${srid};${coordinateText(x)} ${coordinateText(y)}`;
  if ((srid === 4979 || srid === 9157) && z !== undefined) {
    return `SRID=${srid};${coordinateText(x)} ${coordinateText(y)} ${coordinateText(z)}`;
  }
  throw new NoForm(`a point with SRID ${srid} has no gram form`);
}

/** Vector coordinate types that are floats, by the name the client reports (FLOAT is 64-bit). */
const FLOAT_DTYPES: Record<string, EmbeddingDtype> = {
  FLOAT16: "f16",
  BFLOAT16: "bf16",
  FLOAT32: "f32",
  FLOAT: "f64",
  FLOAT64: "f64",
};

const f32 = new Float32Array(1);
const u32 = new Uint32Array(f32.buffer);

function bf16Bits(v: number): number {
  f32[0] = v; // rounds to nearest even; an overflow becomes an infinity
  const bits = u32[0];
  if ((bits & 0x7fffffff) > 0x7f800000) return ((bits >>> 16) | 0x0040) & 0xffff;
  return ((bits + 0x7fff + ((bits >>> 16) & 1)) >>> 0) >>> 16;
}

function roundHalfEven(x: number): number {
  const f = Math.floor(x);
  const d = x - f;
  return d > 0.5 || (d === 0.5 && f % 2 === 1) ? f + 1 : f;
}

/** The IEEE half-precision bits of a double, rounded to nearest, ties to even. */
function f16Bits(v: number): number {
  if (Number.isNaN(v)) return 0x7e00;
  const sign = v < 0 || Object.is(v, -0) ? 0x8000 : 0;
  const a = Math.abs(v);
  if (a === Infinity || a >= 65520) return sign | 0x7c00;
  if (a < 2 ** -14) return sign | roundHalfEven(a / 2 ** -24); // subnormal; 1024 carries into the smallest normal
  let e = Math.floor(Math.log2(a));
  if (2 ** e > a) e--;
  else if (2 ** (e + 1) <= a) e++;
  let m = roundHalfEven((a / 2 ** e) * 1024);
  if (m === 2048) {
    m = 1024;
    e++;
  }
  if (e > 15) return sign | 0x7c00;
  return sign | ((e + 15) << 10) | (m - 1024);
}

/** The little-endian payload of `values` in `dtype`, each rounded to nearest, ties to even. */
function narrow(dtype: EmbeddingDtype, values: number[]): Uint8Array {
  const width = dtype === "f64" ? 8 : dtype === "f32" ? 4 : 2;
  const out = new Uint8Array(values.length * width);
  const view = new DataView(out.buffer);
  values.forEach((v, i) => {
    const at = i * width;
    if (dtype === "f64") view.setFloat64(at, v, true);
    else if (dtype === "f32") view.setFloat32(at, v, true);
    else view.setUint16(at, dtype === "f16" ? f16Bits(v) : bf16Bits(v), true);
  });
  return out;
}

function vectorValue(v: { dtype: string; values: unknown[] }): Value {
  const dtype = FLOAT_DTYPES[v.dtype];
  if (dtype === undefined) {
    throw new NoForm(`a vector of kind ${v.dtype} has no gram form; the embedding tag carries float vectors only`);
  }
  const values = v.values.map((x) => {
    if (typeof x !== "number") throw new NoForm(`a ${v.dtype} vector holds a non-float element`);
    return x;
  });
  return unwrap(Embedding.create(dtype, values.length, narrow(dtype, values))).toValue();
}

/** A scalar of the given database type (`FLOAT NOT NULL`...) as a gram value. */
function scalarValue(type: string, v: unknown): Value {
  switch (type) {
    case "BOOLEAN":
      return boolean(v as boolean);
    case "INTEGER": {
      const n = asInt(v);
      if (n === null) throw new NoForm("an integer that cannot be read");
      return integer(n);
    }
    case "FLOAT": {
      const n = v as number;
      if (Number.isFinite(n)) return unwrap(decimal(n));
      throw new NoForm(`the float ${Number.isNaN(n) ? "NaN" : n > 0 ? "inf" : "-inf"} has no gram spelling`);
    }
    case "STRING": {
      const s = v as string;
      if (s.includes("\0")) throw new NoForm("a string containing a NUL character cannot be written");
      return unwrap(string(s));
    }
    case "POINT":
      return tag("point", pointText(v as { srid: number; x: number; y: number; z?: number }));
    default:
      throw new NoForm(`a value of type ${type} has no gram form`);
  }
}

/** A property value as gram text, or the reason it has none. */
function valueText(p: Prop): string {
  const outer = /^(.*) NOT NULL$/.exec(p.type);
  if (outer === null) throw new NoForm(`a value of type ${p.type} has no gram form`);
  const type = outer[1];
  if (type === "LIST<NOTHING>") return canonical(array([]));
  const list = /^LIST<(.*) NOT NULL>$/.exec(type);
  if (list !== null) {
    const element = list[1];
    if (element.includes(" NOT NULL | ") || element.includes(" | ")) {
      const temporal = element.split(" | ").some((t) => TYPED.some(([vt]) => t.startsWith(vt)));
      throw new NoForm(temporal ? "a temporal value in a list that mixes kinds has no gram form" : "a list of mixed kinds has no gram form");
    }
    if (element.startsWith("LIST<")) throw new NoForm("a nested list has no gram form");
    return canonical(array((p.value as unknown[]).map((item) => scalarValue(element, item))));
  }
  const vector = /^VECTOR<(\w+) NOT NULL>\(\d+\)$/.exec(type);
  if (vector !== null) return canonical(vectorValue(p.value as { dtype: string; values: unknown[] }));
  return canonical(scalarValue(type, p.value));
}

function typedText(tagName: string, text: string | string[]): string {
  if (typeof text === "string") return canonical(tag(tagName, text));
  return canonical(array(text.map((s) => tag(tagName, s))));
}

// --- records and identifiers ----------------------------------------------------------------------

function label(kind: string, id: bigint): string {
  return `${kind} ${id}`;
}

function recordText(kind: string, e: Elem, errors: Diagnostic[]): string {
  const parts: string[] = [];
  for (const [key, p] of e.props) {
    if (key === "@id") continue; // written as the identifier, never as a key
    if (key === "") {
      errors.push(error(Code.EXPORT_VALUE, `${label(kind, e.id)} has a property with an empty key`));
      continue;
    }
    if (key.startsWith("@")) {
      errors.push(
        error(Code.EXPORT_KEY_RESERVED, `${label(kind, e.id)} has the property \`${key}\`: keys that start with \`@\` cannot be written`),
      );
      continue;
    }
    try {
      const shape = TYPED_BY_TYPE.get(p.type);
      parts.push(`${name(key)}: ${shape !== undefined && p.text !== null ? typedText(shape.tag, p.text) : valueText(p)}`);
    } catch (why) {
      if (!(why instanceof NoForm)) throw why;
      errors.push(error(Code.EXPORT_VALUE, `${label(kind, e.id)}, property \`${key}\`: ${why.message}`));
    }
  }
  return parts.length > 0 ? "{" + parts.join(", ") + "}" : "";
}

/** The text of an identity value (a string, or an integer in decimal); throws `NoForm` with why not. */
function identityText(p: Prop): string {
  if (p.type === "STRING NOT NULL") {
    if (p.value === "") throw new NoForm("the value is an empty string");
    return p.value as string;
  }
  if (p.type === "INTEGER NOT NULL") return String(p.value);
  throw new NoForm("the value is not a string or an integer");
}

type Mode = "auto" | "generate" | "property";

/** The identifier an element takes from its stored `@id` or a configured property, or null if generated. */
function deriveIdentity(kind: string, e: Elem, mode: Mode, prop: string | null, errors: Diagnostic[]): string | null {
  if (mode === "generate") return null;
  const stored = e.props.get("@id");
  if (mode === "auto" && stored !== undefined) {
    if (stored.type === "STRING NOT NULL" && stored.value !== "") return stored.value as string;
    errors.push(error(Code.EXPORT_ID_UNUSABLE, `${label(kind, e.id)} has an \`@id\` that is not a non-empty string`));
    return null;
  }
  if (prop === null) return null;
  const p = e.props.get(prop);
  if (p === undefined) {
    errors.push(error(Code.EXPORT_ID_MISSING, `${label(kind, e.id)} has no \`${prop}\` property to use as its identifier`));
    return null;
  }
  try {
    return identityText(p);
  } catch (why) {
    if (!(why instanceof NoForm)) throw why;
    errors.push(error(Code.EXPORT_ID_UNUSABLE, `${label(kind, e.id)}: \`${prop}\` cannot be an identifier: ${why.message}`));
    return null;
  }
}

// --- export ---------------------------------------------------------------------------------------

/** Export the database behind `conn` as gram text; throws `ExportFailure` listing every problem. */
export function exportGram(conn: Connection, settings: ExportSettings = {}): string {
  const mode: Mode = settings.identity ?? "auto";
  const nodeProp = settings.nodeIdProperty ?? null;
  const relProp = settings.relationshipIdProperty ?? null;
  if (mode === "property" && nodeProp === null && relProp === null) {
    throw new ExportFailure([error(Code.EXPORT_CONFIG, "the `property` identity mode needs `nodeIdProperty` or `relationshipIdProperty`")]);
  }
  if (mode === "generate" && (nodeProp !== null || relProp !== null)) {
    throw new ExportFailure([error(Code.EXPORT_CONFIG, "an identity property is set, but the `generate` mode ignores it")]);
  }

  let graph: { nodes: NodeElem[]; rels: RelElem[] };
  try {
    graph = readGraph(conn);
  } catch (e) {
    if (e instanceof ReadError) throw new ExportFailure([e.diagnostic]);
    throw e;
  }
  const { nodes, rels } = graph;

  const errors: Diagnostic[] = [];
  // Records first (they find every value problem), then identifiers.
  const nodeRecords = nodes.map((n) => recordText("node", n, errors));
  const relRecords = rels.map((r) => recordText("relationship", r, errors));
  const nodeIdent = nodes.map((n) => deriveIdentity("node", n, mode, nodeProp, errors));
  const relIdent = rels.map((r) => deriveIdentity("relationship", r, mode, relProp, errors));

  // Uniqueness across nodes and relationships together (ADR-002 section 2.2).
  const owners = new Map<string, string[]>();
  const own = (t: string | null, who: string) => {
    if (t === null) return;
    const list = owners.get(t);
    if (list === undefined) owners.set(t, [who]);
    else list.push(who);
  };
  nodes.forEach((n, i) => own(nodeIdent[i], label("node", n.id)));
  rels.forEach((r, i) => own(relIdent[i], label("relationship", r.id)));
  for (const key of [...owners.keys()].sort(compare)) {
    const everyone = owners.get(key)!;
    if (everyone.length < 2) continue;
    for (const who of everyone) {
      const others = everyone.filter((w) => w !== who).join(", ");
      errors.push(error(Code.EXPORT_ID_DUPLICATE, `${who} has the identifier \`${key}\`, which is also used by ${others}`));
    }
  }
  if (errors.length > 0) throw new ExportFailure(errors);

  // Generated identifiers: n0, n1, ... and r0, r1, ..., skipping any in use.
  const used = new Set<string>([...nodeIdent, ...relIdent].filter((t): t is string => t !== null));
  const generated = (prefix: string, counter: { n: number }): string => {
    for (;;) {
      const candidate = `${prefix}${counter.n++}`;
      if (!used.has(candidate)) {
        used.add(candidate);
        return candidate;
      }
    }
  };
  const nc = { n: 0 };
  const rc = { n: 0 };
  const nodeNames = nodeIdent.map((t) => t ?? generated("n", nc));
  const relNames = relIdent.map((t) => t ?? generated("r", rc));
  const byId = new Map<bigint, string>(nodes.map((n, i) => [n.id, nodeNames[i]]));

  let out = "";
  nodes.forEach((n, i) => {
    out += "(" + identifier(nodeNames[i]) + n.labels.map((l) => ":" + name(l)).join("");
    if (nodeRecords[i] !== "") out += " " + nodeRecords[i];
    out += ")\n";
  });
  if (nodes.length > 0 && rels.length > 0) out += "\n";
  rels.forEach((r, i) => {
    out += `(${identifier(byId.get(r.start) ?? "")})-[${identifier(relNames[i])}:${name(r.type)}`;
    if (relRecords[i] !== "") out += " " + relRecords[i];
    out += `]->(${identifier(byId.get(r.end) ?? "")})\n`;
  });
  return out;
}
