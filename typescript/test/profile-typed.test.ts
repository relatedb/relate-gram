// The nine tags (ports python/tests/test_profile_typed.py, the unit tests of src/typed/).
import assert from "node:assert/strict";
import { test } from "node:test";
import { Embedding, type EmbeddingDtype, unwrap } from "@gram-data/value";
import { MAX_VECTOR_DIMENSION, narrow, TAGS, TagFault, tagFromName, validateTag, widen } from "../src/typed.ts";

const ok = (tag: string, text: string) => validateTag(tagFromName(tag)!, text);
function bad(tag: string, text: string): string {
  try {
    validateTag(tagFromName(tag)!, text);
  } catch (e) {
    assert.ok(e instanceof TagFault);
    return e.message;
  }
  assert.fail(`${tag}\`${text}\` was accepted`);
}

test("nine tags", () => {
  assert.equal(TAGS.length, 9);
  assert.equal(tagFromName("embedding"), "embedding");
  assert.equal(tagFromName("Date"), null);
  assert.equal(tagFromName("week"), null);
});

test("normal content", () => {
  assert.equal(ok("time", "17:35Z"), "17:35:00Z");
  assert.equal(ok("time", "10:30:00+00:00"), "10:30:00Z");
  assert.equal(ok("localtime", "10:30:00.50"), "10:30:00.5");
  assert.equal(ok("uuid", "123E4567-E89B-12D3-A456-426614174000"), "123e4567-e89b-12d3-a456-426614174000");
  assert.ok(ok("datetime", "2024-01-15T10:30+01:00[Europe/Paris]").includes("[Europe/Paris]"));
  assert.equal(ok("point", "SRID=4326;30.0 10"), "SRID=4326;30 10");
});

test("profile", () => {
  assert.ok(bad("time", "17:35").includes("an offset"));
  assert.ok(bad("datetime", "2024-01-15T10:30").includes("an offset"));
  assert.ok(bad("point", "30 10").includes("an SRID"));
  assert.ok(bad("point", "SRID=3857;1 2").includes("not supported"));
  assert.ok(bad("point", "SRID=4326;1 2 3").includes("two coordinates"));
  assert.ok(bad("point", "SRID=4979;1 2").includes("three coordinates"));
  assert.ok(bad("point", "SRID=4326;1 91").includes("latitude"));
  assert.ok(ok("point", "SRID=7203;1 500"));
});

test("faults do not repeat the tag", () => {
  for (const [tag, text] of [["date", "2024-13-45"], ["duration", "P1W"], ["uuid", "xyz"]]) {
    assert.ok(!bad(tag, text).startsWith(tag + ": "));
  }
});

function embedding(dtype: EmbeddingDtype, values: number[]): string {
  return unwrap(Embedding.create(dtype, values.length, narrow(dtype, values))).toNormalContent();
}

test("embedding limits", () => {
  const n = embedding("f32", [1, -2]);
  assert.equal(ok("embedding", n), n);
  assert.ok(ok("embedding", embedding("f32", Array(MAX_VECTOR_DIMENSION).fill(0.5))));
  assert.ok(bad("embedding", embedding("f32", Array(MAX_VECTOR_DIMENSION + 1).fill(0.5))).includes("4096"));
  const e = bad("embedding", embedding("f32", [1, 2, NaN, Infinity]));
  assert.ok(e.includes("index 2") && e.includes("finite"));
  assert.ok(bad("embedding", "QQ=="));
  assert.ok(bad("embedding", ""));
});

test("widen and narrow round trip", () => {
  const v = [1, -2, 0.5, -0];
  for (const d of ["f16", "bf16", "f32", "f64"] as const) {
    const w = widen(d, narrow(d, v));
    assert.deepEqual(w.map((x) => Object.is(x, -0)), v.map((x) => Object.is(x, -0)));
    assert.deepEqual(w, v);
  }
  assert.deepEqual(narrow("f16", [1e6]), narrow("f16", [Infinity]));
  assert.ok(Number.isNaN(widen("bf16", narrow("bf16", [NaN]))[0]));
});

test("narrowing rounds to nearest, ties to even", () => {
  // 1 + 2**-11 is the tie between 1 and 1 + 2**-10 in binary16; ties to even gives 1
  assert.deepEqual(widen("f16", narrow("f16", [1 + 2 ** -11])), [1]);
  assert.deepEqual(widen("f16", narrow("f16", [1 + 3 * 2 ** -11])), [1 + 2 ** -9]);
  assert.deepEqual(widen("f16", narrow("f16", [2 ** -24])), [2 ** -24]); // the smallest subnormal
  assert.deepEqual(widen("f16", narrow("f16", [65504])), [65504]);
  assert.deepEqual(widen("f16", narrow("f16", [65519])), [65504]);
  assert.deepEqual(widen("f16", narrow("f16", [65520])), [Infinity]);
  assert.deepEqual(widen("bf16", narrow("bf16", [1 + 2 ** -8])), [1]); // a tie, to even
  assert.deepEqual(widen("bf16", narrow("bf16", [1 + 3 * 2 ** -8])), [1 + 2 ** -6]);
});
