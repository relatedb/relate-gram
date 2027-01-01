/**
 * Typed values: the nine tags of ADR-011 section 2.2 and ADR-014 (ports python/src/relate_gram/typed.py).
 *
 * Everything here works on text with no database, so `check` can find a bad value without one.
 * `validateTag` checks content against gram-value's interpretation of the tag, then against the
 * Relate profile (a time or datetime needs an offset, a point needs a supported SRID with the matching
 * number of coordinates and a latitude in range, an embedding has at most 4096 finite elements).
 * The result is the normal content of the tagged string.
 */

import { interpretTag, type EmbeddingDtype, type Interpretation } from "@gram-data/value";

/** The largest vector dimension Relate stores (ADR-014 section 1). */
export const MAX_VECTOR_DIMENSION = 4096;

/** The content of a recognized tag is not valid; the message says what is wrong. */
export class TagFault extends Error {
  constructor(message: string) {
    super(message);
    this.name = "TagFault";
  }
}

export const TAGS = ["date", "time", "localtime", "datetime", "localdatetime", "duration", "point", "uuid", "embedding"] as const;
export type Tag = (typeof TAGS)[number];

/** The tag a name spells (lower case, matched exactly), or `null`. */
export function tagFromName(name: string): Tag | null {
  return (TAGS as readonly string[]).includes(name) ? (name as Tag) : null;
}

/** The tags that name the language of a string (ADR-025 section 2.3): the value is a string, not validated. */
export const TEXT_TAGS: readonly string[] = ["md", "html", "css", "svg", "json", "yaml", "sql", "cypher", "gram"];

/** Every tag a data value may carry, for a message. */
export function knownTags(): string {
  return [...TAGS, ...TEXT_TAGS].join(", ");
}

/** Check `text` against the tag's form; return the normal content or throw `TagFault`. */
export function validateTag(tag: Tag, text: string): string {
  const result = interpretTag(tag, text);
  if (!result.ok) {
    const message = result.diagnostics[0]?.message ?? "invalid content";
    const prefix = `${tag}: `;
    throw new TagFault(message.startsWith(prefix) ? message.slice(prefix.length) : message);
  }
  const interpretation = result.value;
  if (interpretation === null) throw new TagFault(`\`${tag}\` is not a known tag`);
  checkProfile(interpretation);
  return interpretation.normalContent;
}

function needs(tag: string, what: string): TagFault {
  return new TagFault(`a \`${tag}\` needs ${what}; the general tag accepts this text, Relate does not`);
}

/** The Relate profile of gram-value's known tags (ADR-012 section 2.3). */
function checkProfile(i: Interpretation): void {
  const typed = i.typed;
  if (typed.type === "time" && i.tag === "time" && typed.time.offsetMinutes === undefined) throw needs("time", "an offset");
  if (typed.type === "datetime" && i.tag === "datetime" && typed.dateTime.time.offsetMinutes === undefined) {
    throw needs("datetime", "an offset");
  }
  if (typed.type === "point") {
    const p = typed.point;
    if (p.srid === undefined) throw needs("point", "an SRID, written `SRID=4326;x y`");
    const srid = Number(p.srid);
    const three = p.z !== undefined;
    const twoD = srid === 4326 || srid === 7203;
    const threeD = srid === 4979 || srid === 9157;
    if ((twoD && !three) || (threeD && three)) {
      // fine
    } else if (twoD || threeD) {
      throw new TagFault(`SRID ${srid} needs ${twoD ? "two" : "three"} coordinates, not ${three ? "three" : "two"}`);
    } else {
      throw new TagFault(`SRID ${p.srid} is not supported; use 4326, 7203, 4979 or 9157`);
    }
    if ((srid === 4326 || srid === 4979) && !(p.y >= -90 && p.y <= 90)) {
      throw new TagFault(`latitude ${p.y} is outside -90 to 90`);
    }
  }
  if (typed.type === "embedding") {
    const e = typed.embedding;
    if (e.dimension > MAX_VECTOR_DIMENSION) {
      throw new TagFault(
        `the dimension ${e.dimension} is above Relate's limit of ${MAX_VECTOR_DIMENSION}; the general tag allows more, Relate does not`,
      );
    }
    widen(e.dtype, e.bytes).forEach((v, index) => {
      if (!Number.isFinite(v)) {
        throw new TagFault(
          `the element at index ${index} is not finite; Relate cannot store a vector with a NaN or an infinity, though the general tag carries one`,
        );
      }
    });
  }
}

// --- the elements of an embedding payload (ports src/typed/elements.rs) -------------------------

function view(data: Uint8Array): DataView {
  return new DataView(data.buffer, data.byteOffset, data.byteLength);
}

function halfToNumber(h: number): number {
  const sign = h & 0x8000 ? -1 : 1;
  const exp = (h >> 10) & 0x1f;
  const frac = h & 0x3ff;
  if (exp === 0) return sign * frac * 2 ** -24;
  if (exp === 0x1f) return frac === 0 ? sign * Infinity : NaN;
  return sign * (1 + frac / 1024) * 2 ** (exp - 15);
}

/** The elements of a little-endian payload as numbers (exact for every dtype). */
export function widen(dtype: EmbeddingDtype, data: Uint8Array): number[] {
  const v = view(data);
  const out: number[] = [];
  switch (dtype) {
    case "f64":
      for (let i = 0; i + 8 <= data.length; i += 8) out.push(v.getFloat64(i, true));
      return out;
    case "f32":
      for (let i = 0; i + 4 <= data.length; i += 4) out.push(v.getFloat32(i, true));
      return out;
    case "f16":
      for (let i = 0; i + 2 <= data.length; i += 2) out.push(halfToNumber(v.getUint16(i, true)));
      return out;
    case "bf16": {
      const scratch = new DataView(new ArrayBuffer(4));
      for (let i = 0; i + 2 <= data.length; i += 2) {
        scratch.setUint32(0, v.getUint16(i, true) << 16, true);
        out.push(scratch.getFloat32(0, true));
      }
      return out;
    }
  }
}

function roundHalfEven(x: number): number {
  const f = Math.floor(x);
  const d = x - f;
  if (d < 0.5) return f;
  if (d > 0.5) return f + 1;
  return f % 2 === 0 ? f : f + 1;
}

/** The binary16 bits of a number, rounded to nearest, ties to even (overflow is an infinity). */
function halfBits(v: number): number {
  if (Number.isNaN(v)) return 0x7e00;
  const sign = v < 0 || Object.is(v, -0) ? 0x8000 : 0;
  const a = Math.abs(v);
  if (a >= 65520) return sign | 0x7c00; // 65520 is the tie between the largest half and 2**16
  if (a < 2 ** -14) return sign | roundHalfEven(a / 2 ** -24); // subnormal; may round up to the smallest normal
  let e = Math.floor(Math.log2(a));
  if (2 ** e > a) e -= 1;
  else if (2 ** (e + 1) <= a) e += 1;
  let frac = roundHalfEven((a / 2 ** e - 1) * 1024);
  if (frac === 1024) {
    e += 1;
    frac = 0;
  }
  return sign | ((e + 15) << 10) | frac;
}

function bf16Bits(v: number): number {
  const s = new DataView(new ArrayBuffer(4));
  s.setFloat32(0, v, true);
  const bits = s.getUint32(0, true);
  if ((bits & 0x7fff_ffff) > 0x7f80_0000) return ((bits >>> 16) | 0x0040) & 0xffff;
  const rounded = (bits + 0x7fff + ((bits >>> 16) & 1)) >>> 0;
  return rounded >>> 16;
}

/** The little-endian payload of `values` in `dtype`, each rounded to nearest, ties to even. */
export function narrow(dtype: EmbeddingDtype, values: readonly number[]): Uint8Array {
  const width = dtype === "f64" ? 8 : dtype === "f32" ? 4 : 2;
  const out = new Uint8Array(values.length * width);
  const v = view(out);
  values.forEach((x, i) => {
    const at = i * width;
    if (dtype === "f64") v.setFloat64(at, x, true);
    else if (dtype === "f32") v.setFloat32(at, x, true);
    else if (dtype === "f16") v.setUint16(at, halfBits(x), true);
    else v.setUint16(at, bf16Bits(x), true);
  });
  return out;
}
