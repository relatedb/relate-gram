/**
 * Reading gram bytes through gram-frame (ports python/src/relate_gram/read.py and src/read.rs; ADR-016 section 2.1).
 *
 * Input handling that is not gram stays here: the input must be valid UTF-8 (a bad byte is an error at its
 * position), and a file with a syntax error or a missing token reports those diagnostics and nothing else,
 * so no value is read from a malformed tree (ADR-007 section 2.2, ADR-016 section 2.2). A clean file is
 * lowered to a frame and the Relate profile applied.
 */

import type { Frame, LoweredWithProvenance } from "@gram-data/frame";
import { Code, Diagnostic, LineIndex } from "./diagnostics.ts";
import { build, Source, startsWithBom, type LoadPlan } from "./profile.ts";
import { resolveLoadSettings, type LoadSettings } from "./settings.ts";

const ENCODER = new TextEncoder();
const DECODER = new TextDecoder("utf-8", { ignoreBOM: true });
const BOM_LENGTH = 3;

/** A file that could not be read: up to the cap of diagnostics, with the total found. */
export class Malformed extends Error {
  readonly diagnostics: Diagnostic[];
  readonly total: number;

  constructor(diagnostics: Diagnostic[], total: number) {
    super(`${total} syntax or encoding error(s)`);
    this.name = "Malformed";
    this.diagnostics = diagnostics;
    this.total = total;
  }
}

/**
 * The first invalid byte of `data` as UTF-8: its offset and the length of the invalid prefix (the way
 * Rust's `Utf8Error` and Python's decoder report it), or `null` when the bytes are valid.
 */
export function invalidUtf8(data: Uint8Array): { start: number; length: number } | null {
  const n = data.length;
  let i = 0;
  const cont = (at: number, lo = 0x80, hi = 0xbf): boolean => at < n && data[at] >= lo && data[at] <= hi;
  while (i < n) {
    const b = data[i];
    if (b < 0x80) {
      i += 1;
      continue;
    }
    let width: number;
    let lo = 0x80;
    let hi = 0xbf;
    if (b >= 0xc2 && b <= 0xdf) width = 2;
    else if (b >= 0xe0 && b <= 0xef) {
      width = 3;
      if (b === 0xe0) lo = 0xa0;
      if (b === 0xed) hi = 0x9f;
    } else if (b >= 0xf0 && b <= 0xf4) {
      width = 4;
      if (b === 0xf0) lo = 0x90;
      if (b === 0xf4) hi = 0x8f;
    } else return { start: i, length: 1 };
    let k = 1;
    for (; k < width; k++) {
      const ok = k === 1 ? cont(i + k, lo, hi) : cont(i + k);
      if (!ok) return { start: i, length: i + k >= n ? n - i : k };
    }
    i += width;
  }
  return null;
}

/** Read gram text and apply the profile. Throws `Malformed` for bad UTF-8 or a syntax error. */
export function read(frame: Frame, source: string | Uint8Array, settings: LoadSettings = {}): LoadPlan {
  return readLowered(frame, source, settings).plan;
}

/** As `read`, with the lowering the plan was built from. */
export function readLowered(
  frame: Frame,
  source: string | Uint8Array,
  settings: LoadSettings = {},
): { plan: LoadPlan; lowered: LoweredWithProvenance } {
  const s = resolveLoadSettings(settings);
  const data = typeof source === "string" ? ENCODER.encode(source) : source;
  const base = startsWithBom(data) ? BOM_LENGTH : 0;
  const index = new LineIndex(data.subarray(base), base);
  const bad = invalidUtf8(data);
  if (bad !== null) {
    const at = Math.max(bad.start - base, 0);
    throw new Malformed([Diagnostic.error(Code.INPUT_ENCODING, index.span(at, at + Math.max(bad.length, 1)), "the input is not valid UTF-8")], 1);
  }
  const text = DECODER.decode(data);

  const lowered = frame.lowerWithProvenance(text);
  const syntax: Diagnostic[] = [];
  for (const d of lowered.diagnostics) {
    const span = index.span(Math.max(d.start - base, 0), Math.max(d.end - base, 0));
    if (d.code === "syntax-error") syntax.push(Diagnostic.error(Code.PARSE_ERROR, span, "syntax error"));
    else if (d.code === "missing-token") syntax.push(Diagnostic.error(Code.PARSE_MISSING, span, "expected a token that is missing"));
  }
  if (syntax.length > 0) {
    syntax.sort((a, b) => (a.span?.start ?? Infinity) - (b.span?.start ?? Infinity));
    // A failure keeps one diagnostic whatever the cap: callers read an empty list as success.
    throw new Malformed(syntax.slice(0, Math.max(s.maxDiagnostics, 1)), syntax.length);
  }
  return { plan: build(lowered, new Source(data), s), lowered };
}
