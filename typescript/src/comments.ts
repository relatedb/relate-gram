/**
 * Comments of a gram file, and where each belongs (ADR-021 section 2.7; ports src/comments.rs).
 *
 * gram-frame's provenance says where every comment and element is written. Each comment is given to one of the
 * patterns a writer moves (the header record, a node, an arrow), or to a property of one. `canonical.ts` then
 * matches the patterns to the elements, by the byte where each pattern starts. All offsets are bytes.
 */

import type { Provenance, Span } from "@gram-data/frame";

/** Add the comments of `other` to `into`, an identical comment once. */
export function absorb(into: string[], other: readonly string[]): void {
  const had = [...into];
  const count = (list: readonly string[], note: string) => list.reduce((n, x) => n + Number(x === note), 0);
  for (const note of other) if (count(into, note) < Math.max(count(had, note), count(other, note))) into.push(note);
}

export interface Pattern {
  start: number;
  statement: number;
  /** The row of the relationship this arrow writes again. */
  restates: number | null;
}

/** `tail` has no pattern; `property` has a key. */
export interface Comment {
  kind: "element" | "property" | "before" | "after" | "tail";
  pattern: number;
  key: string;
  text: string;
}

export interface Scan {
  patterns: Pattern[];
  comments: Comment[];
}

const code = (c: string) => c.charCodeAt(0);
const DECODER = new TextDecoder("utf-8", { ignoreBOM: true });
const BLANK = new Set([..." \t\n\f\r"].map(code));

/** A comment's text as it is written again: line ends are a newline, no line ends in a blank. */
const trimmed = (comment: string) =>
  comment
    .split("\n")
    .map((l) => l.replace(/[ \t\r]+$/, ""))
    .join("\n");

interface Range extends Pattern {
  end: number;
}

/** The patterns of a document, in source order. */
function patternsOf(provenance: Provenance): Range[] {
  const rows = provenance.rows;
  const nodes = new Map<string, Span>();
  const arrows: { span: Span; restates: number | null }[] = [];
  // A relationship written again is listed as a whole hop: its arrow lies between the nodes.
  const restated: [Span, number][] = [];
  const addNode = (s: Span) => nodes.set(`${s[0]}:${s[1]}`, s);
  for (const [h, row] of rows.entries()) {
    if (h === 0) continue;
    if (row.spelling === "arrow") {
      if (row.arrow !== null) arrows.push({ span: row.arrow.span, restates: null });
      for (const m of row.mentions) if (m[0] !== row.span[0] || m[1] !== row.span[1]) restated.push([m, h]);
    } else if (row.spelling === "node" || row.spelling === "bare-reference") {
      // A "path" row spans a whole chain, whose nodes and arrows have rows of their own.
      if (row.mentions.length > 0) row.mentions.forEach(addNode);
      else addNode(row.span);
    }
  }
  const ordered = [...nodes.values()].sort((a, b) => a[0] - b[0]);
  for (const [[start, end], row] of restated) {
    const inside: Span[] = [];
    for (let i = partition(ordered.length, (k) => ordered[k][0] < start); i < ordered.length && ordered[i][1] <= end; i++)
      inside.push(ordered[i]);
    for (let i = 1; i < inside.length; i++) arrows.push({ span: [inside[i - 1][1], inside[i][0]], restates: row });
  }
  const header = rows[0]?.recordSpan ?? null;
  const every = [
    ...(header === null ? [] : [{ span: header, arrow: false, restates: null }]),
    ...ordered.map((span) => ({ span, arrow: false, restates: null })),
    ...arrows.map((a) => ({ ...a, arrow: true })),
  ].sort((a, b) => a.span[0] - b.span[0]);
  // A node after an arrow, and an arrow after a node, continue the statement.
  let statement = 0;
  let afterArrow = false;
  return every.map(({ span, arrow, restates }) => {
    if (!arrow && !afterArrow) statement++;
    afterArrow = arrow;
    return { start: span[0], end: span[1], statement, restates };
  });
}

/** The number of leading indexes below `length` for which `before` holds. */
function partition(length: number, before: (i: number) => boolean): number {
  let low = 0;
  let high = length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (before(mid)) low = mid + 1;
    else high = mid;
  }
  return low;
}

/** One property as it is written: from its key to the end of its value. */
interface Entry {
  start: number;
  end: number;
  key: string;
}

/** The property a comment inside `pattern` belongs to, or null when it belongs to the element. */
function propertyOf(text: Uint8Array, pattern: Range, entries: Entry[], at: number, ownLine: boolean): string | null {
  if (entries.length === 0) return null;
  // Only commas and blanks separate the record's braces from its entries.
  const open = text.lastIndexOf(code("{"), entries[0].start);
  const close = text.indexOf(code("}"), entries[entries.length - 1].end);
  if (open < pattern.start || close < 0 || close >= pattern.end || at < open || at > close) return null;
  const next = partition(entries.length, (k) => entries[k].start <= at);
  const before = next > 0 ? entries[next - 1] : null;
  if (before !== null && (!ownLine || at < before.end)) return before.key;
  return ownLine && next < entries.length ? entries[next].key : null;
}

/** The patterns of `data` and where each of its comments belongs. */
export function scan(data: Uint8Array, provenance: Provenance): Scan {
  const comments = provenance.commentSpans;
  const result: Scan = { patterns: [], comments: [] };
  if (comments.length === 0) return result;
  const every = patternsOf(provenance);
  result.patterns = every.map(({ start, statement, restates }) => ({ start, statement, restates }));
  const entries: Entry[] = provenance.props
    .map((p) => ({ start: p.keySpan[0], end: p.valueSpan[1], key: p.key }))
    .sort((a, b) => a.start - b.start);
  // The text with every comment blanked, its line ends kept.
  // A copy: `slice` on a Node `Buffer` is a view of the same bytes.
  const text = new Uint8Array(data);
  for (const [start, end] of comments) for (let i = start; i < end; i++) if (text[i] !== code("\n")) text[i] = code(" ");
  // The end of the last text before the comment and whether a line ends after it, both carried forward so
  // that a long run of comments is read once.
  let written = 0;
  let newline = false;
  let last = 0;
  for (const [start, end] of comments) {
    let between = start;
    while (between > last && BLANK.has(text[between - 1])) between--;
    if (between > last) {
      written = between;
      newline = data.subarray(written, start).includes(code("\n"));
    } else newline ||= data.subarray(last, start).includes(code("\n"));
    last = start;
    const ownLine = written === 0 || newline;
    // The first pattern that starts after the comment, and the one before it.
    const next = partition(every.length, (k) => every[k].start <= start);
    const previous = next - 1;
    const comment: Comment = { kind: "tail", pattern: -1, key: "", text: trimmed(DECODER.decode(data.subarray(start, end))) };
    if (previous >= 0 && start < every[previous].end) {
      const pattern = every[previous];
      const inside = entries.slice(
        partition(entries.length, (k) => entries[k].start < pattern.start),
        partition(entries.length, (k) => entries[k].start < pattern.end),
      );
      const key = propertyOf(text, pattern, inside, start, ownLine);
      [comment.kind, comment.pattern, comment.key] = [key === null ? "element" : "property", previous, key ?? ""];
    } else if (previous >= 0 && !ownLine) [comment.kind, comment.pattern] = ["after", previous];
    else if (next < every.length) [comment.kind, comment.pattern] = ["before", next];
    result.comments.push(comment);
  }
  return result;
}
