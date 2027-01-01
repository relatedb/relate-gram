/**
 * Equality of values that differ only in a text tag (ADR-025 section 2.3; ports `same_value` in src/names.rs).
 */

import type { Frame } from "@gram-data/frame";
import { array, type Value } from "@gram-data/value";
import { valueToText } from "./export.ts";
import { TEXT_TAGS } from "./typed.ts";

/** `value` with its text tags left off, in an array too: what it means. */
export function withoutTextTag(value: Value): Value {
  if (value.kind === "tagged" && TEXT_TAGS.includes(value.tag)) return { kind: "string", value: value.content } as Value;
  if (value.kind === "array") return array(value.items.map(withoutTextTag));
  return value;
}

/** The value a text written by `valueToText` stands for. */
function readValue(frame: Frame, text: string): Value | null {
  for (const row of frame.lowerWithProvenance(`(x {v: ${text}})`).rows) {
    if (row.props.kind !== "map") continue;
    const v = row.props.entries.get("v");
    if (v !== undefined) return v;
  }
  return null;
}

/**
 * The text of the one value that the texts `earlier` and `later` stand for, or `null` when they differ in more
 * than text tags. A tag is kept, and of two the later one.
 */
export function sameValue(frame: Frame, earlier: string, later: string): string | null {
  if (earlier === later) return later;
  // Only a tag can make two texts of one value differ, and a tag is written with a backtick.
  if (!earlier.includes("`") && !later.includes("`")) return null;
  const a = readValue(frame, earlier);
  const b = readValue(frame, later);
  if (a === null || b === null) return null;
  const meaning = (v: Value) => valueToText(withoutTextTag(v));
  const [x, y] = [meaning(a), meaning(b)];
  if (!x.ok || !y.ok || x.value !== y.value) return null;
  const pick = (a: Value, b: Value) => (a.kind === "tagged" && b.kind === "string" ? a : b);
  const united = a.kind === "array" && b.kind === "array" ? array(a.items.map((v, i) => pick(v, b.items[i]))) : pick(a, b);
  const r = valueToText(united);
  return r.ok ? r.value : null;
}
