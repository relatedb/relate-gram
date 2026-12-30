/**
 * The layout of a graph kept as a directory of partition files (ports the parts of src/layout.rs that
 * composition uses; ADR-022). Text only: nothing here reads or writes a file.
 */

import { createHash } from "node:crypto";
import type { Frame } from "@gram-data/frame";
import { toText, type Value } from "@gram-data/value";
import { entriesOf } from "./canonical.ts";
import { Code, Diagnostic } from "./diagnostics.ts";
import { Source } from "./profile.ts";
import { invalidUtf8, Malformed, read } from "./read.ts";

export const ROOT_FILE = "root.gram";
/** The kind of the root file's record (ADR-003 section 2.3). */
export const ROOT_KIND = "composite-property-graph";
/** The only partition rule: SHA-256 of the partition key, top bits (ADR-022 section 2.3). */
export const PARTITION_RULE = "sha256";
/** The number of files of a new layout. */
export const DEFAULT_FILES = 4096;
export const MAX_FILES = 65_536;

const LAYOUT_KEYS = new Set(["kind", "files", "partition"]);
const DECODER = new TextDecoder("utf-8", { ignoreBOM: true });

/** Whether `n` is a number of files a layout may have: a power of two from 1 to 65,536. */
export function validFiles(n: number | bigint): boolean {
  const v = Number(n);
  return Number.isInteger(v) && v >= 1 && v <= MAX_FILES && (v & (v - 1)) === 0;
}

/** The partition number of a key for `files` partitions: the top bits of the digest (ADR-022 section 2.3). */
export function partitionOf(key: string, files: number): number {
  const d = createHash("sha256").update(key, "utf8").digest();
  const k = 31 - Math.clz32(files);
  return k === 0 ? 0 : d.readUInt16BE(0) >> (16 - k);
}

/** `p`, the number in lowercase hexadecimal padded to the width of the largest, and `.gram`. */
export function fileName(n: number, files: number): string {
  const width = Math.max(files - 1, 0).toString(16).length;
  return `p${n.toString(16).padStart(width, "0")}.gram`;
}

function rootRecord(frame: Frame, data: Uint8Array) {
  if (invalidUtf8(data) !== null) return null;
  const low = frame.lowerWithProvenance(DECODER.decode(data));
  return low.rows.length === 0 ? null : low;
}

/** The properties of a root file beyond the three that describe the layout (ADR-024 section 2.4). */
export function rootHeader(frame: Frame, data: Uint8Array): [string, Value][] {
  const low = rootRecord(frame, data);
  return low === null ? [] : entriesOf(low.rows[0].props).filter(([k]) => !LAYOUT_KEYS.has(k));
}

/** What is wrong with a root file (`layout.root`, ADR-022 section 2.6, and the rules of any record). */
export function checkRoot(frame: Frame, data: Uint8Array): Diagnostic[] {
  const out: Diagnostic[] = [];
  const bare = (message: string) => out.push(Diagnostic.error(Code.LAYOUT_ROOT, null, message));
  if (invalidUtf8(data) !== null) {
    bare("the root file is not valid UTF-8");
    return out;
  }
  const source = new Source(data);
  const low = rootRecord(frame, data);
  if (low === null) {
    bare("the root file has no record");
    return out;
  }
  const props = new Map(entriesOf(low.rows[0].props));
  const fail = (key: string, message: string) => {
    const p = low.provenance.props.find((x) => x.row === 0 && x.key === key);
    out.push(Diagnostic.error(Code.LAYOUT_ROOT, p ? source.span(p.valueSpan[0], p.valueSpan[1]) : null, message));
  };
  const text = (v: Value, otherwise: string) => {
    const r = toText(v);
    return r.ok ? r.value : otherwise;
  };

  const kind = props.get("kind");
  if (!(kind?.kind === "string" && kind.value === ROOT_KIND)) {
    const p = low.provenance.props.find((x) => x.row === 0 && x.key === "kind");
    out.push(Diagnostic.error(Code.LAYOUT_ROOT, p ? source.span(p.valueSpan[0], p.valueSpan[1]) : null, `the root file's \`kind\` must be \`${ROOT_KIND}\``));
  }
  const files = props.get("files");
  if (files === undefined) bare("the root file has no `files`: the number of partition files");
  else if (!(files.kind === "integer" && files.value > 0n && validFiles(files.value))) {
    fail("files", `\`files\` must be a power of two from 1 to ${MAX_FILES}, found ${text(files, "that value")}`);
  }
  const rule = props.get("partition");
  if (rule === undefined) bare(`the root file has no \`partition\`; this tool knows only \`${PARTITION_RULE}\``);
  else if (!(rule.kind === "string" && rule.value === PARTITION_RULE)) {
    const shown = rule.kind === "string" ? rule.value : text(rule, "");
    fail("partition", `\`partition\` is \`${shown}\`; this tool knows only \`${PARTITION_RULE}\``);
  }
  // The other keys are the graph's header record: their values follow the rules of any file's record. The kind
  // is the layout's, which no graph file may have.
  try {
    out.push(...read(frame, data).diagnostics.filter((d) => d.isError() && d.code !== Code.FILE_KIND));
  } catch (e) {
    if (!(e instanceof Malformed)) throw e;
    // Nothing else reads the root as a file, so a syntax error after the record is reported here.
    out.push(...e.diagnostics);
  }
  // The root file holds no elements.
  if (low.rows.length > 1) {
    const first = low.provenance.rows[1];
    const span = first ? source.span(first.span[0], first.span[1]) : null;
    out.push(Diagnostic.error(Code.LAYOUT_ROOT, span, "the root file holds the record only; elements belong in partition files"));
  }
  return out;
}
