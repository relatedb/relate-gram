/**
 * The elements of a file as the multiline format writes them (ports src/canonical.rs; ADR-021).
 *
 * The model is built from a file's own lowering, with no database, and written in identifier order with one
 * property to a line. `compose.ts` combines and divides graphs on this model.
 */

import type { LoweredWithProvenance, Span as FrameSpan } from "@gram-data/frame";
import { compareUtf8, toText, type Value } from "@gram-data/value";
import { identifier, name } from "./export.ts";
import { hasRecord } from "./profile.ts";

/** One property as written: the key, the text of its value, and whether it is an embedding. */
export interface Prop {
  key: string;
  text: string;
  embedding: boolean;
}

/** Where an element was written: byte offsets of its pattern in its file, a byte order mark included. */
export type Pos = FrameSpan;

/** One end of a relationship: an identifier, or a node with none, written where it stands. */
export type End = { kind: "id"; id: string } | { kind: "anon"; node: Node };

export interface Node {
  id: string | null;
  labels: string[];
  props: Prop[];
  defined: boolean;
  pos: Pos;
}

export interface Hop {
  id: string | null;
  /** `null` when the arrow only restates a relationship defined elsewhere. */
  type: string | null;
  props: Prop[];
  /** A hop of a chain written with a left arrow keeps it; otherwise the arrow points right. */
  backward: boolean;
  to: End;
  pos: Pos;
}

/**
 * One thing written as a statement. A chain has more than one hop only where the hops share an anonymous
 * node, which no second statement could refer to.
 */
export type Unit = { kind: "node"; node: Node } | { kind: "chain"; start: End; hops: Hop[] };

/** A file's elements: an optional record (`null` when the file has none) and the units. */
export interface Document {
  record: Prop[] | null;
  units: Unit[];
}

/** A construct or value the multiline format does not cover; the message says which. */
export class NoText extends Error {}

function ordered(props: readonly Prop[]): Prop[] {
  return [...props].sort((a, b) => Number(a.embedding) - Number(b.embedding) || compareUtf8(a.key, b.key));
}

/** `head`, the properties in `{ }`, `tail`, one property on each line. */
function block(head: string, props: readonly Prop[], tail: string): string {
  if (props.length === 0) return head + tail;
  let out = `${head} {\n`;
  for (const p of props) out += `  ${name(p.key)}: ${p.text},\n`;
  return `${out}}${tail}`;
}

function nodeText(n: Node): string {
  let head = "(";
  if (n.id !== null) head += identifier(n.id);
  for (const l of [...n.labels].sort(compareUtf8)) head += `:${name(l)}`;
  if (n.props.length === 0 && n.labels.length === 0 && n.defined && n.id !== null) return `${head} {})`;
  return block(head, ordered(n.props), ")");
}

function endText(e: End): string {
  return e.kind === "id" ? `(${identifier(e.id)})` : nodeText(e.node);
}

function hopText(h: Hop): string {
  let head = "[";
  if (h.id !== null) head += identifier(h.id);
  if (h.type !== null) head += `:${name(h.type)}`;
  const body = block(head, ordered(h.props), "]");
  return h.backward ? `<-${body}-` : `-${body}->`;
}

function unitText(u: Unit): string {
  if (u.kind === "node") return nodeText(u.node);
  let out = endText(u.start);
  for (const h of u.hops) out += hopText(h) + endText(h.to);
  return out;
}

/** The identifier a unit is ordered by, and whether it is a definition (ADR-021 section 2.2). */
function identity(u: Unit): [string, boolean] | null {
  if (u.kind === "node") return u.node.id === null ? null : [u.node.id, u.node.defined];
  if (u.hops.length !== 1) return null;
  const h = u.hops[0];
  return h.id === null ? null : [h.id, h.type !== null || h.props.length > 0];
}

/** The units in the order of ADR-021 section 2.2. */
function sortedUnits(units: readonly Unit[]): Unit[] {
  const keyed = units.map((u) => {
    const id = identity(u);
    return { u, id, text: id === null ? unitText(u) : "" };
  });
  keyed.sort((a, b) => {
    if (a.id !== null && b.id !== null) return compareUtf8(a.id[0], b.id[0]) || Number(!a.id[1]) - Number(!b.id[1]);
    if (a.id !== null) return -1;
    if (b.id !== null) return 1;
    return compareUtf8(a.text, b.text);
  });
  return keyed.map((k) => k.u);
}

/** `kind` first, the others in byte order (ADR-021 section 2.2). */
function recordText(props: readonly Prop[]): string {
  if (props.length === 0) return "{}";
  const v = [...props].sort((a, b) => Number(a.key !== "kind") - Number(b.key !== "kind") || compareUtf8(a.key, b.key));
  return block("", v, "").trimStart();
}

/** The text of a file in the multiline format. */
export function write(doc: Document): string {
  const parts: string[] = [];
  if (doc.record !== null) parts.push(recordText(doc.record));
  for (const u of sortedUnits(doc.units)) parts.push(unitText(u));
  return parts.length === 0 ? "" : `${parts.join("\n\n")}\n`;
}

/** A value as a property; throws `NoText` when the value has no text. */
export function propOf(key: string, value: Value): Prop {
  const r = toText(value);
  if (!r.ok) throw new NoText(r.diagnostics.map((d) => d.message).join("; "));
  return { key, text: r.value, embedding: value.kind === "tagged" && value.tag === "embedding" };
}

/** The entries of a row's property map. */
export function entriesOf(props: Value): [string, Value][] {
  return props.kind === "map" ? [...props.entries] : [];
}

function propsOf(props: Value): Prop[] {
  return entriesOf(props).map(([k, v]) => propOf(k, v));
}

/** Whether `at` lies inside one of `spans`, which are sorted by start. */
function inside(spans: readonly FrameSpan[], at: FrameSpan): boolean {
  let lo = 0;
  let hi = spans.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (spans[mid][0] <= at[0]) lo = mid + 1;
    else hi = mid;
  }
  for (let i = Math.max(lo - 2, 0); i < lo; i++) if (spans[i][0] <= at[0] && at[1] <= spans[i][1]) return true;
  return false;
}

/**
 * A file's elements from its own parse (ADR-021 section 2.4). `data` is the bytes that were lowered. Throws
 * `NoText` for a construct the format does not cover.
 */
export function fromLowering(data: Uint8Array, low: LoweredWithProvenance): Document {
  if (low.diagnostics.some((d) => d.code === "syntax-error" || d.code === "missing-token")) {
    throw new NoText("the file has a syntax error");
  }
  const rows = low.rows;
  const prov = low.provenance.rows;
  const n = rows.length;
  const doc: Document = { record: null, units: [] };
  if (prov[0].recordSpan !== null || entriesOf(rows[0].props).length > 0) doc.record = propsOf(rows[0].props);

  // The spans of the hops: a node inside one is an end of it, not a statement.
  const hopRows: number[] = [];
  for (let h = 1; h < n; h++) if (prov[h].spelling === "arrow") hopRows.push(h);
  hopRows.sort((a, b) => prov[a].span[0] - prov[b].span[0]);
  const hopSpans = hopRows.map((h) => prov[h].span);

  if (prov.slice(1).some((p) => p.spelling === "bracket" || p.spelling === "annotation-shorthand")) {
    throw new NoText("a bracket pattern or an annotation cannot be written in this format");
  }

  const nodeOf = (h: number): Node => {
    const row = rows[h];
    const p = prov[h];
    let defined = false;
    if (p.spelling !== "bare-reference") {
      defined = row.labels.length > 0 || entriesOf(row.props).length > 0;
      if (!defined) {
        // Whether a record (`{}`) follows the identifier.
        const from = p.idSpan === null ? p.span[0] + 1 : p.idSpan[1];
        const to = Math.max(p.span[1] - 1, 0);
        defined = hasRecord(data, from, to);
      }
    }
    return { id: row.id, labels: [...row.labels], props: propsOf(row.props), defined, pos: p.span };
  };
  const endOf = (m: number): End => {
    const id = rows[m].id;
    return id === null ? { kind: "anon", node: nodeOf(m) } : { kind: "id", id };
  };

  // Statements that are nodes.
  const standalone = (s: FrameSpan) => !inside(hopSpans, s);
  for (let h = 1; h < n; h++) {
    const p = prov[h];
    if (p.spelling !== "node" && p.spelling !== "bare-reference") continue;
    const node = nodeOf(h);
    let emit: boolean;
    if (node.id === null) emit = standalone(p.span);
    else if (node.defined) emit = true;
    else emit = p.mentions.some(standalone) || (p.mentions.length === 0 && standalone(p.span));
    if (emit) doc.units.push({ kind: "node", node });
  }

  // Hops, joined where they share an anonymous node.
  interface H {
    left: number;
    right: number;
    source: number;
    target: number;
    hop: Hop;
    leftEnd: End;
  }
  const hops: H[] = [];
  for (const h of hopRows) {
    const row = rows[h];
    if (row.members.length < 2) continue;
    const [s, t] = row.members;
    const backward = prov[h].arrow?.direction === "backward";
    const [left, right] = backward ? [t, s] : [s, t];
    hops.push({
      left,
      right,
      source: s,
      target: t,
      leftEnd: endOf(left),
      hop: { id: row.id, type: row.labels[0] ?? null, props: propsOf(row.props), backward, to: endOf(right), pos: prov[h].span },
    });
  }
  let i = 0;
  while (i < hops.length) {
    let j = i;
    while (j + 1 < hops.length && rows[hops[j].right].id === null && hops[j].right === hops[j + 1].left) j += 1;
    if (i === j) {
      // One hop is written `(source)-[...]->(target)`, whichever way it was written.
      const hop: Hop = { ...hops[i].hop, backward: false, to: endOf(hops[i].target) };
      doc.units.push({ kind: "chain", start: endOf(hops[i].source), hops: [hop] });
    } else {
      doc.units.push({ kind: "chain", start: hops[i].leftEnd, hops: hops.slice(i, j + 1).map((x) => x.hop) });
    }
    i = j + 1;
  }
  return doc;
}
