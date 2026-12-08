// The value table of ADR-015 section 2.3 (port of value.rs).
//
// Both sides of a graph comparison reduce a property value to a `@gram-data/value` Value and the
// canonical text of that value is what is compared. The expected side reads the values gram-frame
// returns. The database side maps the pair (`valueType()`, `toString()`) of a stored property, with
// lists and points read element by element. Neither side uses the exporter.
import {
  Embedding,
  array,
  boolean,
  decimal,
  floatText,
  integer,
  interpretTag,
  tagged as makeTagged,
  string as makeString,
  unwrap,
  type EmbeddingDtype,
  type Result,
  type Value,
} from "@gram-data/value";

export function stripNotNull(t: string): string {
  return t.endsWith(" NOT NULL") ? t.slice(0, -" NOT NULL".length) : t;
}

function must<T>(r: Result<T>): T {
  if (!r.ok) throw new Error(r.diagnostics.map((d) => d.message).join("; "));
  return r.value;
}

/** The normal content of a tag's text, so `10:30Z` and `10:30:00Z` meet. An unknown tag keeps its text. */
export function normal(tag: string, text: string): string {
  const r = interpretTag(tag, text);
  if (!r.ok) throw new Error(`${tag}\`${text}\`: ${r.diagnostics[0].message}`);
  return r.value === null ? text : r.value.normalContent;
}

export function tagged(tag: string, text: string): Value {
  return must(makeTagged(tag, normal(tag, text)));
}

/** The expected side: a value read from `expected.gram`. */
export function expectedValue(v: Value): Value {
  switch (v.kind) {
    case "integer":
    case "big_integer":
    case "decimal":
    case "big_decimal":
    case "boolean":
    case "string":
      return v;
    case "tagged":
      return tagged(v.tag, v.content);
    case "array":
      return array(v.items.map(expectedValue));
    case "map":
      throw new Error("an expected graph holds no map value");
    case "range":
      throw new Error("an expected graph holds no range value");
    case "measurement":
      throw new Error("an expected graph holds no measurement value");
  }
}

const TAGS: Record<string, string> = {
  DATE: "date",
  "ZONED TIME": "time",
  "LOCAL TIME": "localtime",
  "ZONED DATETIME": "datetime",
  "LOCAL DATETIME": "localdatetime",
  DURATION: "duration",
  UUID: "uuid",
};

/** The database side for a scalar, or a vector, from its `valueType()` and `toString()`. */
export function databaseScalar(valueType: string, text: string): Value {
  const t = stripNotNull(valueType);
  if (t === "INTEGER") return integer(BigInt(text));
  if (t === "FLOAT") return must(decimal(Number(text)));
  if (t === "BOOLEAN") return boolean(text === "true");
  if (t === "STRING") return must(makeString(text));
  if (t in TAGS) return tagged(TAGS[t], text);
  if (t.startsWith("VECTOR<")) return databaseVector(t.slice("VECTOR<".length), text);
  throw new Error(`no value table entry for the type \`${valueType}\``);
}

const DTYPES: Record<string, EmbeddingDtype> = {
  FLOAT32: "f32",
  FLOAT: "f64",
  FLOAT16: "f16",
  BFLOAT16: "bf16",
};

const SCRATCH = new DataView(new ArrayBuffer(8));

function roundHalfEven(v: number): number {
  const fl = Math.floor(v);
  const d = v - fl;
  if (d < 0.5) return fl;
  if (d > 0.5) return fl + 1;
  return fl % 2 === 0 ? fl : fl + 1;
}

/** The bits of an IEEE half-precision float nearest a double (ties to even). */
function half(x: number): number {
  if (Number.isNaN(x)) return 0x7e00;
  const sign = x < 0 || Object.is(x, -0) ? 0x8000 : 0;
  const a = Math.abs(x);
  if (a >= 65520) return sign | 0x7c00; // rounds to infinity
  if (a < 2 ** -14) return sign | roundHalfEven(a / 2 ** -24); // subnormal; 1024 is the least normal
  let e = Math.floor(Math.log2(a));
  if (2 ** e > a) e -= 1;
  else if (2 ** (e + 1) <= a) e += 1;
  let m = roundHalfEven((a / 2 ** e - 1) * 1024);
  if (m === 1024) {
    m = 0;
    e += 1;
  }
  if (e > 15) return sign | 0x7c00;
  return sign | ((e + 15) << 10) | m;
}

/** Little-endian bytes of the floats at the width of `dtype`. */
export function narrow(dtype: EmbeddingDtype, floats: number[]): Uint8Array {
  const width = dtype === "f64" ? 8 : dtype === "f32" ? 4 : 2;
  const out = new Uint8Array(floats.length * width);
  const view = new DataView(out.buffer);
  floats.forEach((f, i) => {
    const at = i * width;
    if (dtype === "f64") view.setFloat64(at, f, true);
    else if (dtype === "f32") view.setFloat32(at, f, true);
    else if (dtype === "f16") view.setUint16(at, half(f), true);
    else {
      // bfloat16: the top half of a float32, rounded to nearest even
      SCRATCH.setFloat32(0, f, true);
      let bits = SCRATCH.getUint32(0, true);
      bits = (bits & 0x7f800000) !== 0x7f800000 ? (bits + 0x7fff + ((bits >>> 16) & 1)) >>> 16 : bits >>> 16;
      view.setUint16(at, bits & 0xffff, true);
    }
  });
  return out;
}

function parseFloatText(e: string): number {
  const t = e.trim().toLowerCase();
  if (t === "nan") return NaN;
  if (t === "inf" || t === "infinity" || t === "+inf") return Infinity;
  if (t === "-inf" || t === "-infinity") return -Infinity;
  const n = Number(e);
  if (t === "" || Number.isNaN(n)) throw new Error(`vector element: could not convert string to float: '${e}'`);
  return n;
}

export function databaseVector(kindAndDim: string, text: string): Value {
  const kind = kindAndDim.split(" ")[0];
  if (!(kind in DTYPES)) throw new Error(`a vector of kind ${kind} has no gram form`);
  const dtype = DTYPES[kind];
  if (!text.startsWith("vector([")) throw new Error(`cannot read the vector \`${text}\``);
  const inner = text.slice("vector([".length).split("], ")[0];
  const floats = inner.split(", ").map(parseFloatText);
  const emb = must(Embedding.create(dtype, floats.length, narrow(dtype, floats)));
  return emb.toValue();
}

/** A point from its parts, read with `.srid`, `.x`, `.y` and `.z`. */
export function databasePoint(srid: number, x: number, y: number, z: number | null): Value {
  let text = `SRID=${srid};${floatText(x)} ${floatText(y)}`;
  if (z !== null) text += ` ${floatText(z)}`;
  return tagged("point", text);
}

/** A list from the element type of its `valueType()` and the `toString()` of each element. */
export function databaseList(valueType: string, items: string[]): Value {
  const t = stripNotNull(valueType);
  if (!(t.startsWith("LIST<") && t.endsWith(">"))) throw new Error(`not a list type: \`${valueType}\``);
  const inner = t.slice("LIST<".length, -1);
  if (inner === "NOTHING") return array([]);
  const element = stripNotNull(inner);
  return array(items.map((i) => databaseScalar(element, i)));
}

export { unwrap };
