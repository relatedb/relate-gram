/**
 * Binding gram values as Cypher parameters (ports python/src/relate_gram/values.py and the value half of src/load.rs;
 * ADR-006, ADR-011, ADR-013, ADR-014).
 *
 * What probing @relate/relate 1.5.0 showed, each kind sent as a parameter of `conn.query(cypher, params)`
 * (including inside a map, a list of maps and a list, which is how the batches carry them):
 *
 * - `bigint` binds as a 64-bit INTEGER; a value outside the int64 range throws a `TypeError`-like error at the call
 *   (the lowering already rejects it with `value.integer-range`). Integers are always bound as `bigint` here.
 * - A JS `number` binds as INTEGER when it is integral and FLOAT otherwise, so every gram decimal is wrapped in
 *   `float()` (`CypherFloat`): `float(2)` binds the FLOAT 2.0 and survives inside maps and lists (checked with
 *   `toString`, which gives "2.0"). NaN and the infinities would come back as null in JSON output but the lowering
 *   keeps them out of properties.
 * - A string binds as a string, `null` as null, `true`/`false` as a boolean; `[]` as an empty list and
 *   a homogeneous list as a list; a plain object binds as a map, nested to any depth, so a batch
 *   `{rows: [{i: 0, props: {...}}]}` works and `SET n = r.props` / `SET n += r.props` accept the map. Keys are any
 *   string, including `@id`. A row index `i` or an element id from `id()` is bound as a plain `number`
 *   (integral, so INTEGER).
 * - Results: an INTEGER inside the safe range reads back as a `number`, a larger one as a `bigint` (the client's
 *   Int64 policy); a FLOAT with an integral value also reads back as a `number`, so the type of a stored value cannot
 *   be told from the row alone. The identity scan therefore asks the database (`IS :: STRING`, `IS :: INTEGER`)
 *   instead of inspecting the JS value.
 * - Temporal kinds and `uuid`: the parameter is the normal content as a string and the statement builds the value,
 *   `date($x)`, `time($x)`, `localtime($x)`, `datetime($x)`, `localdatetime($x)`, `duration($x)`, `uuid($x)`,
 *   as the Rust loader and the Python package do. Building the client classes (`CypherDate` and the others) was
 *   not chosen: they take components, so the text would be parsed twice and a zone id in `datetime` needs the
 *   constructor path anyway; the functions accept exactly the normal content. `date('-0044-03-15')` and
 *   `date('+10000-03-15')` work (years -44 and 10000), so there is no date-range limit here.
 * - `point`: a map `{x, y, z, srid}` with `z` null for two coordinates (`x`, `y`, `z` as `float()`, the SRID as
 *   `bigint`), built with `point({x: .., y: .., srid: ..})` (`z` in the map only when present).
 * - `embedding`: the floats as a list of `float()`, built with `vector(list, size(list), KIND)` where `KIND` is a
 *   literal in the statement: `FLOAT32`, `FLOAT64`. `FLOAT16` and `BFLOAT16` raise a `RelateError` (a semantic error
 *   naming the preview flag) unless `RELATE_PREVIEW=float16-coordinate-types` is set in the process before the
 *   first connection. Relate reads the flag from the statement text, so a failing batch quotes no content; the
 *   loader probes once with `RETURN vector([0.0], 1, FLOAT16)` first (ADR-014 section 2.2). The loader never sets
 *   the flag.
 * - A failed statement leaves an explicit transaction unusable (`transaction failed; rollback required`), so the
 *   loader rolls back at the first failure and never retries a row.
 * - `begin()` inside a transaction throws a `RelateError` with the message `semantic error: already in a
 *   transaction` and the code `Neo.ClientError.Statement.SemanticError` (research 4); that failure leaves the
 *   caller's transaction untouched.
 */

import { float, type ParamValue } from "@relate/relate";
import { interpretTag, type Value } from "@gram-data/value";
import type { Span } from "./diagnostics.ts";
import type { Lowered } from "./profile.ts";
import { tagFromName, widen, type Tag } from "./typed.ts";

/** A label, type or key contains a NUL, which Cypher text cannot carry. */
export class NulInName extends Error {}

/** A label, relationship type or property key as a backtick-quoted Cypher name (ports names::cypher_name). */
export function cypherName(text: string): string {
  if (text.includes("\0")) throw new NulInName(text);
  return "`" + text.replaceAll("`", "``") + "`";
}

/** A value kind the lowering should have excluded. */
export class NotStorable extends Error {}

/** The parameter for a lowered value that is not typed (ADR-013 section 2.4). */
export function toValue(v: Value): ParamValue {
  switch (v.kind) {
    case "integer":
      return v.value;
    case "decimal":
      return float(v.value);
    case "boolean":
      return v.value;
    case "string":
      return v.value;
    case "array":
      return v.items.map(toValue);
    default:
      throw new NotStorable(`a ${v.kind} value cannot be stored as a property`);
  }
}

/** The tag of a typed value, or of the first element of an array of them. */
export function typedTag(v: Lowered): Tag | null {
  const value = v.value;
  if (value.kind === "tagged") return tagFromName(value.tag);
  if (value.kind === "array" && value.items.length > 0 && value.items[0].kind === "tagged") return tagFromName(value.items[0].tag);
  return null;
}

/** The parameter for one typed value: its normal content; for a point its numbers; for an embedding its elements as floats. */
export function typedParam(v: Value): ParamValue {
  if (v.kind !== "tagged") return null;
  if (v.tag === "point" || v.tag === "embedding") {
    const r = interpretTag(v.tag, v.content);
    const i = r.ok ? r.value : null;
    if (i !== null && i.typed.type === "point") {
      const p = i.typed.point;
      return { x: float(p.x), y: float(p.y), z: p.z === undefined ? null : float(p.z), srid: p.srid ?? 0n };
    }
    if (i !== null && i.typed.type === "embedding") {
      return widen(i.typed.embedding.dtype, i.typed.embedding.bytes).map(float);
    }
  }
  return v.content;
}

const KINDS = { f16: "FLOAT16", bf16: "BFLOAT16", f32: "FLOAT32", f64: "FLOAT64" } as const;

/** The Cypher vector kind an embedding's dtype is stored as; empty if `v` is not a (scalar) embedding. */
export function embeddingKind(v: Lowered): string {
  const value = v.value;
  if (value.kind !== "tagged" || value.tag !== "embedding") return "";
  const r = interpretTag("embedding", value.content);
  const i = r.ok ? r.value : null;
  return i !== null && i.typed.type === "embedding" ? KINDS[i.typed.embedding.dtype] : "";
}

/** The Cypher expression that builds a typed value from `v` (a row's `r.v`, or a list element). */
export function typedExpr(tag: Tag, kind: string, v: string): string {
  if (tag === "embedding") return `vector(${v}, size(${v}), ${kind})`;
  if (tag === "point") {
    return (
      `CASE WHEN ${v}.z IS NULL THEN point({x: ${v}.x, y: ${v}.y, srid: ${v}.srid}) ` +
      `ELSE point({x: ${v}.x, y: ${v}.y, z: ${v}.z, srid: ${v}.srid}) END`
    );
  }
  return `${tag}(${v})`;
}

/** One typed value: the tag, where it was written, and the content it was written as. */
export interface TypedItem {
  tag: Tag;
  span: Span | null;
  content: string;
}

/** Every typed value in a group, for reporting. */
export function groupItems(values: Lowered[]): TypedItem[] {
  const out: TypedItem[] = [];
  for (const v of values) {
    if (v.value.kind === "tagged") {
      const tag = tagFromName(v.value.tag);
      if (tag !== null) out.push({ tag, span: v.span, content: v.value.content });
    } else if (v.value.kind === "array") {
      v.value.items.forEach((item, n) => {
        if (item.kind !== "tagged") return;
        const tag = tagFromName(item.tag);
        if (tag !== null) out.push({ tag, span: n < v.items.length ? v.items[n] : v.span, content: item.content });
      });
    }
  }
  return out;
}

/** The zone name inside the brackets of a datetime text, if any. */
export function zoneOf(text: string): string | null {
  const open = text.indexOf("[");
  if (open < 0 || !text.endsWith("]")) return null;
  return text.slice(open + 1, -1);
}
