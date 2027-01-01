/**
 * The Relate profile over the frame returned by `lowerWithProvenance` (ports python/src/relate_gram/profile.py and src/profile.rs).
 *
 * THE LOAD PLAN (what load.ts consumes)
 *
 * `build(frame, source, settings) -> LoadPlan`
 *
 *     LoadPlan
 *         nodes: PlannedNode[]        in order of first appearance
 *         rels: PlannedRel[]          in source order
 *         diagnostics: Diagnostic[]   errors and warnings, sorted by span start (no span last)
 *         planHasErrors(plan)         true when any diagnostic is an error: do not load
 *         nodeIdentity(node, settings) / relIdentity(rel, settings)
 *                                     the identity a loader matches by: the gram identifier, or the text of
 *                                     the configured identity property (`null` for none)
 *
 *     PlannedNode
 *         key: string | null          the gram identifier, null for an anonymous node
 *         labels: string[]
 *         props: [string, Lowered][]  in the order the author wrote them
 *         span: Span | null           the definition (or first reference) in the source
 *         defined: boolean            written with labels or a record; false = reference only
 *         referenceOnlyWarning(node)  the ADR-001 2.3 warning, or null
 *
 *     PlannedRel
 *         key: string | null          the gram identifier, null when anonymous
 *         relType: string | null      null until a definition supplies the type
 *         start, end: number          indexes into LoadPlan.nodes (source and target)
 *         props: [string, Lowered][]
 *         span: Span | null           the arrow
 *         defined: boolean
 *
 *     Lowered
 *         value: Value                an integer, decimal, boolean or string value; a tagged value (a
 *                                     recognized tag, content in normal form); or an array of one kind of
 *                                     those (a big_decimal the float holds is already a decimal)
 *         span: Span | null           where the value was written
 *         items: Span[]               an array's element positions
 *         isTyped(lowered)            a tagged value or an array of tagged values: written with
 *                                     constructor statements after the other properties (ADR-011 2.7)
 *
 * Everything the profile needs beyond the rows (the arrow form, `::`, how a row was spelled, where a value,
 * key or identifier was written, where each identifier is mentioned) is read from gram-frame's provenance, as
 * src/profile.rs reads it (ADR-016, ADR-017 section 2.7). There is no scan of the text for any of it; the few
 * helpers that look at bytes (`hasRecord`, `nodeIdentifier`, `mapStart`) answer questions the provenance does
 * not, as the Rust ones do.
 *
 * All offsets are UTF-8 bytes, so the text is a `Uint8Array`.
 */

import type {
  DetailedDiagnostic,
  ItemProvenance,
  LoweredWithProvenance,
  PropProvenance,
  Row,
  RowProvenance,
  Span as FrameSpan,
} from "@gram-data/frame";
import { floatText, type MapValue, type Value } from "@gram-data/value";
import { Code, Diagnostic, LineIndex, type Span } from "./diagnostics.ts";
import { resolveLoadSettings, type ResolvedLoadSettings } from "./settings.ts";
import { knownTags, tagFromName, TagFault, TEXT_TAGS, validateTag } from "./typed.ts";

const BOM = [0xef, 0xbb, 0xbf];
const ENCODER = new TextEncoder();
const DECODER = new TextDecoder("utf-8", { ignoreBOM: true });

export function startsWithBom(data: Uint8Array): boolean {
  return BOM.every((b, i) => data[i] === b);
}

/** The first `n` characters (code points) of `text` followed by "..." when it is longer than 24. */
function abbreviate(text: string): string {
  const chars = [...text];
  return chars.length <= 24 ? text : chars.slice(0, 24).join("") + "...";
}

/** A property value the loader can store, with where it was written (`null`: unknown). */
export interface Lowered {
  value: Value;
  span: Span | null;
  items: Span[];
}

/** Whether the value is a typed value or an array of them (ADR-011 section 2.7). */
export function isTyped(l: Lowered): boolean {
  const v = l.value;
  if (v.kind === "tagged") return true;
  return v.kind === "array" && v.items.length > 0 && v.items[0].kind === "tagged";
}

export interface PlannedNode {
  key: string | null;
  labels: string[];
  props: [string, Lowered][];
  span: Span | null;
  defined: boolean;
}

/** The warning for a node that is only referenced and never defined (ADR-001 section 2.3). */
export function referenceOnlyWarning(n: PlannedNode): Diagnostic | null {
  if (n.key !== null && !n.defined) {
    return Diagnostic.warning(Code.ID_REFERENCE_ONLY, n.span, `\`${n.key}\` is referenced but never defined; an empty node was created`);
  }
  return null;
}

export interface PlannedRel {
  key: string | null;
  relType: string | null;
  start: number;
  end: number;
  props: [string, Lowered][];
  span: Span | null;
  defined: boolean;
}

export interface LoadPlan {
  nodes: PlannedNode[];
  rels: PlannedRel[];
  diagnostics: Diagnostic[];
}

export function planHasErrors(plan: LoadPlan): boolean {
  return plan.diagnostics.some((d) => d.isError());
}

/** The text of an identity value: a string as written, an integer in decimal (ADR-001 2.1). */
export function valueText(v: Lowered): string | null {
  if (v.value.kind === "string") return v.value.value;
  if (v.value.kind === "integer") return v.value.value.toString();
  return null;
}

function propertyIdentity(props: [string, Lowered][], prop: string): string | null {
  for (const [k, v] of props) if (k === prop) return valueText(v);
  return null;
}

/** The identity a node is matched by: its gram identifier, or the configured property. */
export function nodeIdentity(n: PlannedNode, settings: ResolvedLoadSettings): string | null {
  return settings.nodeIdProperty === null ? n.key : propertyIdentity(n.props, settings.nodeIdProperty);
}

export function relIdentity(r: PlannedRel, settings: ResolvedLoadSettings): string | null {
  return settings.relationshipIdProperty === null ? r.key : propertyIdentity(r.props, settings.relationshipIdProperty);
}

/** The text, and what maps a frame offset to a position (ports profile::Source). */
export class Source {
  readonly data: Uint8Array;
  /** The length of a leading byte order mark: gram-frame's offsets count it, the index does not. */
  readonly base: number;
  readonly index: LineIndex;

  constructor(text: string | Uint8Array) {
    this.data = typeof text === "string" ? ENCODER.encode(text) : text;
    this.base = startsWithBom(this.data) ? BOM.length : 0;
    this.index = new LineIndex(this.data.subarray(this.base), this.base);
  }

  span(start: number, end: number): Span {
    return this.index.span(Math.max(start - this.base, 0), Math.max(end - this.base, 0));
  }

  slice(r: FrameSpan): string {
    return DECODER.decode(this.data.subarray(r[0], r[1]));
  }
}

function kindMessage(kind: string): string {
  return `relate-gram loads only kind 'property-graph'; this file is kind '${kind}'`;
}

/** The kind of a value for the homogeneous-array rule: the tag for a tagged value. */
function kindName(v: Value): string {
  return v.kind === "tagged" ? v.tag : v.kind;
}

/** Apply the Relate profile to a lowered file and list what the loader writes. */
export function build(
  frame: LoweredWithProvenance,
  source: string | Uint8Array | Source,
  settings: ResolvedLoadSettings = resolveLoadSettings(),
): LoadPlan {
  const src = source instanceof Source ? source : new Source(source);
  return new Profile(frame, src, settings).run();
}

const WHITESPACE = new Set([0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c]);
// ()[]{}:|,"'` and whitespace
const ID_STOP = new Set([...Array.from("()[]{}:|,\"'`", (c) => c.charCodeAt(0)), ...WHITESPACE]);

function startsWith(b: Uint8Array, s: string, at: number, end: number): boolean {
  if (at + s.length > end) return false;
  for (let i = 0; i < s.length; i++) if (b[at + i] !== s.charCodeAt(i)) return false;
  return true;
}

function find(b: Uint8Array, byte: number, from: number, end: number): number {
  for (let i = from; i < end; i++) if (b[i] === byte) return i;
  return -1;
}

function findStarSlash(b: Uint8Array, from: number, end: number): number {
  for (let i = from; i + 1 < end; i++) if (b[i] === 0x2a && b[i + 1] === 0x2f) return i;
  return -1;
}

/** Move `at` past whitespace and comments. */
function skipTrivia(b: Uint8Array, at: number, end: number): number {
  while (at < end) {
    if (WHITESPACE.has(b[at])) at += 1;
    else if (startsWith(b, "//", at, end)) {
      const n = find(b, 0x0a, at, end);
      at = n < 0 ? end : n + 1;
    } else if (startsWith(b, "/*", at, end)) {
      const n = findStarSlash(b, at + 2, end);
      at = n < 0 ? end : n + 2;
    } else break;
  }
  return at;
}

/**
 * Whether the text of an element holds a record `{...}` after `start`, even an empty one. gram-frame
 * stores a row's properties, so `(a {})` and `(a)` give the same row; Relate treats the first as a
 * definition (ADR-001 section 2.3).
 */
export function hasRecord(b: Uint8Array, start: number, end: number): boolean {
  const at = skipTrivia(b, Math.min(start, end), end);
  return at < end ? startsWith(b, "{", at, end) : false;
}

/** The position of the identifier of a bare node reference `(id)` that starts at `start`. */
function referenceStart(b: Uint8Array, start: number, end: number): number {
  return startsWith(b, "(", start, end) ? skipTrivia(b, start + 1, end) : start;
}

/** The source range (quotes included) of the identifier written after the `(` at `open`. */
function nodeIdentifier(b: Uint8Array, open: number, end: number): FrameSpan | null {
  if (open >= end || b[open] !== 0x28) return null;
  const start = skipTrivia(b, open + 1, end);
  if (start >= end) return null;
  if (b[start] === 0x60) {
    let at = start + 1;
    while (at < end) {
      if (b[at] === 0x60) return [start, at + 1];
      at += b[at] === 0x5c && at + 1 < end ? 2 : 1;
    }
    return null;
  }
  let stop = start;
  while (stop < end && !ID_STOP.has(b[stop])) stop += 1;
  return stop > start ? [start, stop] : null;
}

/** The `{` of the map that holds the offset `at`: the nearest unmatched open brace before it. */
function mapStart(b: Uint8Array, at: number): number {
  let depth = 0;
  for (let i = at - 1; i >= 0; i--) {
    const c = b[i];
    if (c === 0x7d) depth += 1;
    else if (c === 0x7b) {
      if (depth === 0) return i;
      depth -= 1;
    }
  }
  return at;
}

function byteLength(s: string): number {
  return ENCODER.encode(s).length;
}

interface Construct {
  start: number;
  end: number;
  code: string;
  message: string;
}

/** `[offset, order]`: where a node first appears. */
type Appearance = [number, number];

function before(a: Appearance, b: Appearance): boolean {
  return a[0] < b[0] || (a[0] === b[0] && a[1] < b[1]);
}

function sortKey(d: Diagnostic): number {
  return d.span !== null ? d.span.start : Infinity;
}

class Profile {
  readonly rows: Row[];
  readonly fdiags: DetailedDiagnostic[];
  readonly prov: RowProvenance[];
  readonly byRow = new Map<number, PropProvenance[]>();
  readonly handleOf = new Map<string, number>();
  readonly src: Source;
  readonly settings: ResolvedLoadSettings;
  diags: Diagnostic[] = [];

  constructor(frame: LoweredWithProvenance, src: Source, settings: ResolvedLoadSettings) {
    this.rows = frame.rows;
    this.fdiags = frame.diagnostics;
    this.prov = frame.provenance.rows;
    this.src = src;
    this.settings = settings;
    for (const p of frame.provenance.props) {
      const list = this.byRow.get(p.row);
      if (list === undefined) this.byRow.set(p.row, [p]);
      else list.push(p);
    }
    this.rows.forEach((r, h) => {
      if (h > 0 && r.id !== null && !this.handleOf.has(r.id)) this.handleOf.set(r.id, h);
    });
  }

  // --- helpers ------------------------------------------------------------------------------

  span(r: FrameSpan): Span {
    return this.src.span(r[0], r[1]);
  }

  static inside(constructs: Construct[], r: FrameSpan): boolean {
    return constructs.some((c) => c.start <= r[0] && r[1] <= c.end);
  }

  reject(code: string, message: string, span: Span | null = null): void {
    this.diags.push(Diagnostic.error(code, span, message));
  }

  entries(h: number): ReadonlyMap<string, Value> {
    return (this.rows[h].props as MapValue).entries;
  }

  // --- the file -----------------------------------------------------------------------------

  run(): LoadPlan {
    this.checkFileName();
    const constructs = this.constructs();
    const [plan, extra] = this.plan(constructs);
    this.reportFrameDiagnostics(constructs);
    plan.diagnostics = [...this.diags, ...extra].sort((a, b) => sortKey(a) - sortKey(b));
    return plan;
  }

  /** The kind of file named by its file name, `graph-name.kind.gram` (ADR-003 section 2.1). */
  checkFileName(): void {
    const name = this.settings.fileName;
    if (name === null) return;
    const base = name.replaceAll("\\", "/").split("/").pop() ?? name;
    const stem = base.endsWith(".gram") ? base.slice(0, -".gram".length) : base;
    const dot = stem.lastIndexOf(".");
    if (dot >= 0) {
      const kind = stem.slice(dot + 1);
      if (kind !== "property-graph") this.diags.push(Diagnostic.error(Code.FILE_KIND, null, kindMessage(kind)));
    }
  }

  /** Annotations and subject patterns, outermost only (ADR-007 section 2.4, ADR-016 section 2.2). */
  constructs(): Construct[] {
    const every: Construct[] = [];
    for (let h = 1; h < this.rows.length; h++) {
      const p = this.prov[h];
      if (p.spelling === "bracket") {
        every.push({ start: p.span[0], end: p.span[1], code: Code.CONSTRUCT_SUBJECT_PATTERN, message: "subject patterns are not supported" });
      } else if (p.spelling === "annotation-shorthand") {
        every.push({ start: p.span[0], end: p.span[1], code: Code.CONSTRUCT_ANNOTATION, message: "annotations are not supported" });
      }
    }
    const outer = (c: Construct): boolean =>
      !every.some(
        (o) =>
          o !== c && o.start <= c.start && c.end <= o.end && (o.start !== c.start || o.end !== c.end || o.start < c.start),
      );
    const kept: Construct[] = [];
    for (const c of every) {
      if (outer(c) && !kept.some((k) => k.start === c.start && k.end === c.end)) kept.push(c);
    }
    for (const c of kept) this.reject(c.code, c.message, this.span([c.start, c.end]));
    return kept;
  }

  /** The double colon is reported wherever it is written outside a construct. */
  doubleColon(constructs: Construct[], at: FrameSpan): void {
    if (!Profile.inside(constructs, at)) {
      this.reject(Code.CONSTRUCT_DOUBLE_COLON, "a double colon is not supported; write a single colon", this.span(at));
    }
  }

  /** Whether the node row was written with labels or a record: Relate's notion of a definition. */
  nodeDefined(h: number): boolean {
    const p = this.prov[h];
    if (p.spelling === "bare-reference") return false;
    const row = this.rows[h];
    if (row.labels.length > 0 || this.entries(h).size > 0) return true;
    const start = p.idSpan !== null ? p.idSpan[1] : p.span[0] + 1;
    return hasRecord(this.src.data, start, Math.max(p.span[1] - 1, 0));
  }

  relHasRecord(h: number): boolean {
    const p = this.prov[h];
    if (this.entries(h).size > 0) return true;
    const brackets = p.arrow !== null ? p.arrow.brackets : null;
    if (brackets === null) return false;
    const start = p.idSpan !== null ? Math.max(p.idSpan[1], brackets[0] + 1) : brackets[0] + 1;
    return hasRecord(this.src.data, start, Math.max(brackets[1] - 1, 0));
  }

  // --- values -------------------------------------------------------------------------------

  convertScalar(kind: string, value: Value, r: FrameSpan): Lowered | null {
    const span = this.span(r);
    const text = this.src.slice(r);
    const reject = (code: string, message: string): null => {
      this.reject(code, message, span);
      return null;
    };
    const lowered = (v: Value): Lowered => ({ value: v, span, items: [] });

    if (kind === "integer" || kind === "hexadecimal") {
      if (value.kind === "integer") return lowered(value);
      return reject(Code.VALUE_INTEGER_RANGE, `the integer \`${abbreviate(text)}\` does not fit in 64 bits`);
    }
    if (kind === "decimal") {
      let lossy = false;
      let f: number;
      if (value.kind === "decimal") f = value.value;
      else if (value.kind === "big_decimal") {
        lossy = true;
        f = Number(value.digits);
        if (Number.isNaN(f)) f = Infinity;
      } else f = Infinity;
      const nonzeroDigits = /[1-9]/.test(text);
      if (!Number.isFinite(f)) {
        return reject(Code.VALUE_DECIMAL, `the decimal \`${abbreviate(text)}\` is not finite as a 64-bit float`);
      }
      if (f === 0 && nonzeroDigits) {
        return reject(Code.VALUE_DECIMAL, `the decimal \`${abbreviate(text)}\` rounds to zero as a 64-bit float`);
      }
      if (lossy) {
        this.diags.push(
          Diagnostic.warning(
            Code.VALUE_DECIMAL_PRECISION,
            span,
            `the decimal \`${abbreviate(text)}\` is stored as the nearest 64-bit float, \`${abbreviate(floatText(f))}\``,
          ),
        );
      }
      return lowered({ kind: "decimal", value: f });
    }
    if (kind === "boolean_literal") return lowered(value);
    // The value is kept beside the error, so that one fault is reported once.
    if (kind === "symbol") {
      this.reject(Code.VALUE_STRING_UNQUOTED, `a string is quoted; write \`"${abbreviate(text)}"\``, span);
      return lowered(value);
    }
    if (kind === "string_literal") {
      if (text.startsWith("`")) this.reject(Code.VALUE_STRING_BACKTICKED, "a string without a tag is written in double or single quotes", span);
      return lowered(value);
    }
    if (kind === "tagged_string") {
      if (value.kind !== "tagged") {
        return reject(Code.CONSTRUCT_UNSUPPORTED, `the value \`${abbreviate(text)}\` (${kind}) is not supported`);
      }
      return this.convertTagged(value.tag, value.content, span);
    }
    if (kind === "range") {
      return reject(Code.VALUE_RANGE, `the range \`${text}\` has no Cypher type; write the bounds as separate properties`);
    }
    if (kind === "measurement") {
      return reject(
        Code.VALUE_MEASUREMENT,
        `the measurement \`${text}\` has no Cypher type; write it as a number and a unit property`,
      );
    }
    if (kind === "map") {
      return reject(Code.VALUE_MAP, "a nested map has no Cypher type; write its entries as separate properties");
    }
    if (kind === "octal") {
      return reject(Code.VALUE_OCTAL, `the octal literal \`${text}\` is ambiguous; write the value in decimal or hexadecimal`);
    }
    return reject(Code.CONSTRUCT_UNSUPPORTED, `the value \`${abbreviate(text)}\` (${kind}) is not supported`);
  }

  convertTagged(tag: string, body: string, span: Span): Lowered | null {
    // A recognized tag gives a typed value, or an error: never a plain string (ADR-011 2.2, 2.3).
    const recognized = tagFromName(tag);
    if (recognized !== null) {
      let content: string;
      try {
        content = validateTag(recognized, body);
      } catch (e) {
        if (!(e instanceof TagFault)) throw e;
        this.reject(Code.VALUE_TAG_CONTENT, `the content of the \`${tag}\` tag is not valid: ${e.message}`, span);
        return null;
      }
      return { value: { kind: "tagged", tag, content }, span, items: [] };
    }
    if (TEXT_TAGS.includes(tag)) {
      // `check` leaves this one out: only a load has nowhere to keep the tag.
      this.diags.push(
        Diagnostic.warning(Code.VALUE_TAG_DROPPED, span, `the tag \`${tag}\` is not kept by the database; the content was loaded as a string`),
      );
    } else {
      this.reject(Code.VALUE_TAG_UNKNOWN, `\`${abbreviate(tag)}\` is not a known tag; the known tags are: ${knownTags()}`, span);
    }
    return { value: { kind: "string", value: body }, span, items: [] };
  }

  convertArray(value: Value, r: FrameSpan, items: ItemProvenance[]): Lowered | null {
    const span = this.span(r);
    if (value.kind !== "array") return null;
    const values = [...value.items];
    const n = Math.min(values.length, items.length);
    if (
      values.length > 0 &&
      Array.from({ length: n }, (_, k) => k).every((k) => {
        const v = values[k];
        return items[k].nodeKind === "tagged_string" && v.kind === "tagged" && v.tag === "embedding";
      })
    ) {
      this.reject(Code.VALUE_TAG_CONTENT, "an array of embeddings has no Relate type; write one property per vector", span);
      return null;
    }
    const converted: [Lowered, ItemProvenance][] = [];
    let ok = true;
    for (let k = 0; k < n; k++) {
      const low = this.convertScalar(items[k].nodeKind, values[k], items[k].span);
      if (low === null) ok = false;
      else converted.push([low, items[k]]);
    }
    if (!ok) return null;
    if (converted.length > 0) {
      const want = kindName(converted[0][0].value);
      for (const [low, item] of converted) {
        if (kindName(low.value) !== want) {
          this.reject(
            Code.VALUE_ARRAY_MIXED,
            `an array holds one kind of value; found a ${kindName(low.value)} after ${want} value(s)`,
            this.span(item.span),
          );
          return null;
        }
      }
    }
    return { value: { kind: "array", items: converted.map(([low]) => low.value) }, span, items: converted.map(([, item]) => this.span(item.span)) };
  }

  convertValue(h: number, p: PropProvenance): Lowered | null {
    const value = this.entries(h).get(p.key);
    if (value === undefined) return null;
    if (p.valueNodeKind === "array") return this.convertArray(value, p.valueSpan, p.arrayItems);
    return this.convertScalar(p.valueNodeKind, value, p.valueSpan);
  }

  /** A row's properties as pairs, checking each key (ADR-006 2.4, ADR-001 2.8), in the order the author wrote them. */
  convertProps(h: number, constructs: Construct[]): [string, Lowered][] {
    const out: [string, Lowered][] = [];
    for (const p of this.byRow.get(h) ?? []) {
      if (p.sep === "::") this.doubleColon(constructs, p.sepSpan);
      const keySpan = this.span(p.keySpan);
      let keyOk = true;
      if (p.key === "") {
        this.reject(Code.KEY_EMPTY, "a property key cannot be empty", keySpan);
        keyOk = false;
      } else if (p.key.startsWith("@")) {
        this.reject(Code.KEY_RESERVED, `the key \`${p.key}\` is reserved: keys that start with \`@\` are written by the loader`, keySpan);
        keyOk = false;
      }
      const converted = this.convertValue(h, p);
      if (keyOk && converted !== null) out.push([p.key, converted]);
    }
    return out;
  }

  /** The top-level record: check `kind`, check the values, report what is not stored (ADR-003). */
  header(constructs: Construct[]): void {
    if (this.rows.length === 0) return;
    const entries = this.entries(0);
    for (const p of this.byRow.get(0) ?? []) {
      if (p.key !== "kind") continue;
      const v = entries.get("kind");
      let kind: string | null = null;
      if ((p.valueNodeKind === "string_literal" || p.valueNodeKind === "symbol") && v?.kind === "string") kind = v.value;
      else if (p.valueNodeKind === "tagged_string" && v?.kind === "tagged" && TEXT_TAGS.includes(v.tag)) kind = v.content;
      if (kind !== "property-graph") {
        const shown = kind !== null ? kind : this.src.slice(p.valueSpan);
        this.reject(Code.FILE_KIND, kindMessage(shown), this.span(p.valueSpan));
      }
    }
    const stored = this.convertProps(0, constructs);
    const keys = stored.map(([k]) => k).filter((k) => k !== "kind");
    const record = this.prov[0].recordSpan;
    if (keys.length > 0 && record !== null) {
      this.diags.push(
        Diagnostic.warning(Code.FILE_RECORD_NOT_STORED, this.span(record), `the record's properties are not stored: ${keys.join(", ")}`),
      );
    }
  }

  // --- rows ---------------------------------------------------------------------------------

  plan(constructs: Construct[]): [LoadPlan, Diagnostic[]] {
    this.header(constructs);
    const rows = this.rows;
    const n = rows.length;
    const skipped = rows.map((_, h) => h === 0 || Profile.inside(constructs, this.prov[h].span));

    // Where each node first appears: its own text, a mention, or the end of a hop that names it.
    // A bare `(a)` before the definition of `a` is not a row of its own: its mention is first.
    const appears: Appearance[] = this.prov.map((p) => [p.span[0], 0]);
    for (let h = 1; h < n; h++) {
      const p = this.prov[h];
      if (skipped[h] || p.spelling !== "arrow") continue;
      const hop = p.span[0];
      const backward = p.arrow !== null && p.arrow.direction === "backward";
      rows[h].members.slice(0, 2).forEach((m, side) => {
        // The member list runs from source to target; a left arrow writes the target first.
        const at: Appearance = [hop, backward ? 1 - side : side];
        if (m < n && before(at, appears[m])) appears[m] = at;
      });
    }
    for (let h = 1; h < n; h++) {
      if (rows[h].id === null || (this.prov[h].spelling !== "node" && this.prov[h].spelling !== "bare-reference")) continue;
      for (const m of this.prov[h].mentions) {
        if (before([m[0], 0], appears[h])) appears[h] = [m[0], 0];
      }
    }

    const plan: LoadPlan = { nodes: [], rels: [], diagnostics: [] };
    const extra: Diagnostic[] = [];
    const nodeIndex = new Map<number, number>();
    const nodeRows: number[] = [];
    for (let h = 1; h < n; h++) {
      if (!skipped[h] && (this.prov[h].spelling === "node" || this.prov[h].spelling === "bare-reference")) nodeRows.push(h);
    }
    nodeRows.sort((a, b) => (before(appears[a], appears[b]) ? -1 : before(appears[b], appears[a]) ? 1 : 0));
    for (const h of nodeRows) {
      const p = this.prov[h];
      const row = rows[h];
      p.labelSeps.forEach((sep, k) => {
        if (sep === "::" && k < p.labelSepSpans.length) this.doubleColon(constructs, p.labelSepSpans[k]);
      });
      const defined = this.nodeDefined(h);
      const props = this.convertProps(h, constructs);
      nodeIndex.set(h, plan.nodes.length);
      plan.nodes.push({ key: row.id, labels: [...row.labels], props, span: this.span(p.span), defined });
    }

    const relRows: number[] = [];
    for (let h = 1; h < n; h++) if (!skipped[h] && this.prov[h].spelling === "arrow") relRows.push(h);
    relRows.sort((a, b) => this.prov[a].span[0] - this.prov[b].span[0]);
    for (const h of relRows) this.relationship(h, nodeIndex, constructs, plan, extra);

    this.checkIdentityProperties(plan);
    for (const r of plan.rels) {
      if (r.key !== null && r.relType === null) {
        const hh = this.handleOf.get(r.key);
        const idSpan = hh !== undefined ? this.prov[hh].idSpan : null;
        const at = idSpan !== null ? this.span(idSpan) : r.span;
        extra.push(
          Diagnostic.error(Code.ID_REL_NEVER_DEFINED, at, `the relationship \`${r.key}\` is referenced but never defined, so it has no type`),
        );
      }
    }
    return [plan, extra];
  }

  /** One relationship (a hop of a chain): the arrow forms of ADR-008 2.1 to 2.3, and its endpoints. */
  relationship(h: number, nodeIndex: Map<number, number>, constructs: Construct[], plan: LoadPlan, extra: Diagnostic[]): void {
    const rows = this.rows;
    const { id: rid, labels, members } = rows[h];
    const p = this.prov[h];
    const arrow = p.arrow;
    if (arrow === null) return;
    const span = this.span(arrow.span);
    const data = this.src.data;
    p.labelSeps.forEach((sep, k) => {
      if (sep === "::" && k < p.labelSepSpans.length) this.doubleColon(constructs, p.labelSepSpans[k]);
    });

    // An endpoint that is not a node is an identifier used as the other kind (ADR-001).
    members.slice(0, 2).forEach((m, side) => {
      if (!(m >= 0 && m < rows.length)) return;
      const member = rows[m];
      const mp = this.prov[m];
      if (member.id === null || mp.spelling === "node" || mp.spelling === "bare-reference") return;
      const ident = member.id;
      // Members run source to target, so a left arrow writes the target first.
      const writtenLeft = (side === 0) !== (arrow.direction === "backward");
      const open = writtenLeft ? p.span[0] : skipTrivia(data, arrow.span[1], p.span[1]);
      let used = nodeIdentifier(data, open, p.span[1]);
      if (used === null) {
        const at0 = referenceStart(data, p.span[0], p.span[1]);
        used = [at0, at0 + Math.max(byteLength(ident), 1)];
      }
      const defined: FrameSpan = mp.idSpan !== null ? mp.idSpan : [mp.span[0], mp.span[0] + Math.max(byteLength(ident), 1)];
      const firstIsRel = defined[0] < used[0];
      const [at, first] = firstIsRel ? [used, defined] : [defined, used];
      const was = firstIsRel ? "a relationship" : "a node";
      extra.push(
        Diagnostic.error(
          Code.ID_KIND_CONFLICT,
          this.span(at),
          `\`${ident}\` was first used as ${was} and cannot be used as the other kind`,
        ).withRelated("first used here", this.span(first)),
      );
    });

    if (arrow.family !== "single") {
      this.reject(Code.REL_ARROW_FAMILY, "fat and wavy arrows are not data relationships; use a thin arrow (`-->`)", span);
      return;
    }
    if (arrow.direction === "undirected") {
      this.reject(Code.REL_UNDIRECTED, "an undirected arrow has no direction in Cypher; write a right or left arrow", span);
      return;
    }
    if (arrow.direction === "both") {
      this.reject(Code.REL_BIDIRECTIONAL, "a bidirectional arrow has no direction in Cypher; write a right or left arrow", span);
      return;
    }
    const hasRec = this.relHasRecord(h);
    if (labels.length > 1) {
      this.reject(Code.REL_MANY_LABELS, `a relationship has exactly one type; this one has ${labels.length}: ${labels.join(", ")}`, span);
      return;
    }
    if (labels.length === 0 && (hasRec || rid === null)) {
      this.reject(Code.REL_NO_TYPE, "a relationship needs a type; write one, for example `-[:KNOWS]->`", span);
      return;
    }
    if (members.length < 2) return;
    const left = nodeIndex.get(members[0]);
    const right = nodeIndex.get(members[1]);
    if (left === undefined || right === undefined) return;
    const props = this.convertProps(h, constructs);
    plan.rels.push({
      key: rid,
      relType: labels.length > 0 ? labels[0] : null,
      start: left,
      end: right,
      props,
      span,
      defined: labels.length > 0 || hasRec,
    });
  }

  /**
   * With an identity property configured: a definition without a usable value is anonymous and
   * reported, and two elements with one value are an error (ADR-001 section 2.10).
   */
  checkIdentityProperties(plan: LoadPlan): void {
    const s = this.settings;
    if (s.nodeIdProperty !== null) {
      const p = s.nodeIdProperty;
      const seen = new Map<string, Span | null>();
      for (const n of plan.nodes) {
        if (!n.defined) continue;
        const text = nodeIdentity(n, s);
        if (text === null) {
          this.diags.push(
            Diagnostic.warning(
              Code.ID_PROPERTY_MISSING,
              n.span,
              `this node has no usable \`${p}\` value, so it has no identity and is loaded as a new node`,
            ),
          );
        } else if (seen.has(text)) {
          let d = Diagnostic.error(Code.ID_DUPLICATE_DEFINITION, n.span, `two nodes have the same \`${p}\` value \`${text}\``);
          const first = seen.get(text) ?? null;
          if (first !== null) d = d.withRelated("first node with this value", first);
          this.diags.push(d);
        } else seen.set(text, n.span);
      }
    }
    if (s.relationshipIdProperty !== null) {
      const p = s.relationshipIdProperty;
      const seen = new Map<string, Span | null>();
      for (const r of plan.rels) {
        if (!r.defined) continue;
        const text = relIdentity(r, s);
        if (text === null) {
          this.diags.push(
            Diagnostic.warning(
              Code.ID_PROPERTY_MISSING,
              r.span,
              `this relationship has no usable \`${p}\` value, so it has no identity and is loaded as a new relationship`,
            ),
          );
        } else if (seen.has(text)) {
          let d = Diagnostic.error(Code.ID_DUPLICATE_DEFINITION, r.span, `two relationships have the same \`${p}\` value \`${text}\``);
          const first = seen.get(text) ?? null;
          if (first !== null) d = d.withRelated("first relationship with this value", first);
          this.diags.push(d);
        } else seen.set(text, r.span);
      }
    }
  }

  // --- gram-frame's own diagnostics ---------------------------------------------------------

  /** The diagnostics gram-frame itself reports that the profile maps (ADR-016 section 2.2). */
  reportFrameDiagnostics(constructs: Construct[]): void {
    const data = this.src.data;
    const mappedInvalid: FrameSpan[] = [];
    for (const d of this.fdiags) {
      const dspan: FrameSpan = [d.start, d.end];
      if (Profile.inside(constructs, dspan)) continue;
      const at: FrameSpan = d.focusSpan !== null ? d.focusSpan : dspan;
      const first = d.related.length > 0 ? d.related[0] : null;
      const withFirst = (diag: Diagnostic, label?: string): Diagnostic =>
        first === null ? diag : diag.withRelated(label ?? first.label, this.span(first.span));

      switch (d.code) {
        case "duplicate-key":
          // NOTE (research.md item 3): gram-frame 0.1.9's DetailedDiagnostic carries no separate code for
          // a repeated key inside a map value; the two are told apart by the wording of `help`, as Python does.
          if (d.help.includes("once in a map")) {
            // A map value is rejected whole; its keys are not read (ADR-006 section 2.1).
            const open = mapStart(data, d.start);
            this.reject(
              Code.VALUE_MAP,
              "a nested map has no Cypher type; write its entries as separate properties",
              this.span([open, open + 1]),
            );
          } else {
            const q = d.help.split('"');
            const key = q.length > 2 ? q[1] : "";
            this.diags.push(
              withFirst(Diagnostic.error(Code.KEY_DUPLICATE, this.span(dspan), `the key \`${key}\` is repeated in one record`)),
            );
          }
          break;
        case "duplicate-definition": {
          const message =
            d.dropped === "node" || d.dropped === null
              ? "this node is defined twice; define it once and refer to it elsewhere as `(id)`"
              : "this relationship is defined twice; define it once and refer to it elsewhere as `[id]`";
          this.diags.push(withFirst(Diagnostic.error(Code.ID_DUPLICATE_DEFINITION, this.span(at), message), "first defined here"));
          break;
        }
        case "endpoint-conflict":
          this.diags.push(
            withFirst(
              Diagnostic.error(
                Code.ID_ENDPOINTS_DIFFER,
                this.span(at),
                "this relationship connects different nodes than its first appearance",
              ),
            ),
          );
          break;
        case "containment-cycle": {
          const ident = this.src.slice(at);
          const diag = Diagnostic.error(
            Code.ID_KIND_CONFLICT,
            this.span(at),
            `\`${ident}\` was first used as a node and cannot be used as the other kind`,
          );
          // The relationship names itself as an endpoint: the first use is that node, at the left end of the hop.
          const start = referenceStart(data, d.start, d.end);
          this.diags.push(diag.withRelated("first used here", this.span([start, start + Math.max(byteLength(ident), 1)])));
          break;
        }
        case "unresolved-member":
          this.reject(Code.CONSTRUCT_SUBJECT_PATTERN, "subject patterns are not supported", this.span(dspan));
          break;
        case "invalid-value":
          mappedInvalid.push(dspan);
          break;
        case "nesting-too-deep":
          // gram-frame drops a pattern nested past its limit with every element that holds it
          // (gram-frame ADR-010); the load never goes on without them.
          this.reject(Code.CONSTRUCT_UNSUPPORTED, "patterns nested this deeply are not supported; flatten the document", this.span(at));
          break;
        default:
          // Syntax errors are handled before the profile runs; a reference-only node is found from
          // the rows, with Relate's own notion of a definition.
          break;
      }
    }
    // A value gram-frame could not lower has no row property to classify; it is never silently accepted.
    for (const span of mappedInvalid) {
      const already = this.diags.some((x) => x.isError() && x.span !== null && span[0] <= x.span.start && x.span.start <= span[1]);
      if (!already) {
        this.reject(Code.CONSTRUCT_UNSUPPORTED, `the value \`${abbreviate(this.src.slice(span))}\` is not supported`, this.span(span));
      }
    }
  }
}
