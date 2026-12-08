// Unit tests for the case and gram readers of the conformance runner (ports of case.rs, gramread.rs tests).
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { ALL_KINDS, applied, counts, errors, parseCase, readCase, remaining, warnings, type Kind } from "./conformance/case.ts";
import * as collection from "./conformance/collection.ts";
import { CaseFileError, parseGramWithHeader, propsDict } from "./conformance/gramread.ts";

const c = (text: string, kind: Kind = "reject") => parseCase(kind, "t", text);

test("header and top-level patterns in order", () => {
  const { header, patterns } = parseGramWithHeader('{requires: []}\n(:A {k: 1})\n(:B)\n');
  assert.deepEqual([...header!.entries.keys()], ["requires"]);
  assert.deepEqual(patterns.map((p) => [...p.value.labels]), [["A"], ["B"]]);
  assert.deepEqual(propsDict(patterns[0].value.properties).get("k"), { kind: "integer", value: 1n });
});

test("no header is null; an empty header record is a header", () => {
  const none = parseGramWithHeader("(a)\n");
  assert.equal(none.header, null);
  assert.deepEqual(none.patterns.map((p) => p.value.identity), ["a"]);
  assert.notEqual(parseGramWithHeader("{}\n(a)\n").header, null);
});

test("relationship ends defined earlier are references, not patterns", () => {
  const { patterns } = parseGramWithHeader("(a:X)\n(b:Y)\n(a)-[:T]->(b)\n");
  assert.deepEqual(patterns.map((p) => p.elements.length), [0, 0, 2]);
  const end = patterns[2].elements[0];
  assert.equal(end.value.identity, "a");
  assert.equal(end.value.labels.size, 0); // a reference
});

test("an inline end keeps its definition", () => {
  const { patterns } = parseGramWithHeader("(a:X)-[:T]->(b)\n");
  assert.equal(patterns.length, 1);
  assert.deepEqual([...patterns[0].elements[0].value.labels], ["X"]);
});

test("a syntax error is reported", () => {
  assert.throws(() => parseGramWithHeader("(a"), CaseFileError);
});

test("a duplicate definition, with or without content, is an error or a pattern of its own", () => {
  assert.throws(() => parseGramWithHeader("(a:X)\n(a:Y)\n"), /defined more than once/);
  // A bare repeated mention is a pattern of its own, so "defined once" can be checked.
  assert.deepEqual(parseGramWithHeader("(a:X)\n(a)\n").patterns.map((p) => p.value.identity), ["a", "a"]);
});

test("a case reads every expectation", () => {
  const k = c(
    '{requires: ["load"], settings: {tags: "error", maxDiagnostics: 3, flag: true}, transaction: true}\n' +
      '(:Error {code: "a.b", line: 1, column: 2, offset: 3})\n(:Error {code: "c.d"})\n' +
      '(:Warning {code: "w.x"})\n(:Remaining {code: "r.y"})\n' +
      '(:Counts {nodesCreated: 1, total: 2})\n(:Applied {code: "k.l", count: 4})\n',
  );
  assert.deepEqual(k.requires, ["load"]);
  assert.equal(k.transaction, true);
  assert.deepEqual(k.settings, { tags: "error", maxDiagnostics: 3, flag: true });
  assert.deepEqual(errors(k), [
    { code: "a.b", position: [1, 2, 3] },
    { code: "c.d", position: null },
  ]);
  assert.deepEqual(warnings(k), [{ code: "w.x", position: null }]);
  assert.deepEqual(remaining(k), [{ code: "r.y", position: null }]);
  assert.deepEqual(counts(k), { nodesCreated: 1, total: 2 });
  assert.deepEqual(applied(k), [["k.l", 4]]);
});

const BREACHES: [string, RegExp][] = [
  ["(:Error {code: 'a'})\n", /no header record/],
  ["{settings: {}}\n(:Error {code: 'a'})\n", /no `requires`/],
  ["{requires: [], other: 1}\n", /unknown or ill-typed header key `other`/],
  ["{requires: [1]}\n", /holds only names/],
  ["{requires: [], settings: {a: [1]}}\n", /must be a string, integer or boolean/],
  ['{requires: []}\n(:Mystery {code: "a"})\n', /unknown label `Mystery`/],
  ['{requires: []}\n(:Error:Warning {code: "a"})\n', /exactly one label/],
  ["{requires: []}\n(:Error {line: 1})\n", /needs a `code`/],
  ['{requires: []}\n(:Error {code: "a", line: 1})\n', /all of `line`, `column` and `offset`/],
  ['{requires: []}\n(:Error {code: "a", line: -1, column: 1, offset: 1})\n', /non-negative integer/],
  ['{requires: []}\n(:Error {code: "a", extra: 1})\n', /unknown key `extra`/],
  ["{requires: []}\n(:Counts {bogus: 1})\n", /unknown key `bogus`/],
  ['{requires: []}\n(:Counts {nodesCreated: "1"})\n', /must be an integer/],
  ['{requires: []}\n(:Applied {code: "a"})\n', /needs an integer `count`/],
  ["{requires: []}\n(:Applied {count: 1})\n", /needs a `code`/],
];
for (const [text, message] of BREACHES) {
  test(`case breach: ${message}`, () => {
    assert.throws(() => c(text), (e) => e instanceof CaseFileError && message.test(e.message));
  });
}

test("the error names the case", () => {
  assert.throws(() => c("(a"), /case reject\/t:/);
});

test("readCase checks files", () => {
  const dir = mkdtempSync(join(tmpdir(), "case-"));
  try {
    writeFileSync(join(dir, "case.gram"), "{requires: []}\n");
    assert.throws(() => readCase(dir, "reject", "t"), /text under test/);
    writeFileSync(join(dir, "input.txt"), "(a)");
    assert.equal(readCase(dir, "reject", "t").dir, dir);
    writeFileSync(join(dir, "stray.txt"), "");
    assert.throws(() => readCase(dir, "reject", "t"), /`stray.txt` is not used/);
    unlinkSync(join(dir, "stray.txt"));
    assert.throws(() => readCase(dir, "load", "t"), /`expected.gram` is missing|`input.txt` is missing/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

test("every collection case reads", () => {
  let n = 0;
  for (const kind of ALL_KINDS) {
    for (const [id, dir] of collection.cases(kind)) {
      readCase(dir, kind, id);
      n += 1;
    }
  }
  assert.equal(n, 215);
});
