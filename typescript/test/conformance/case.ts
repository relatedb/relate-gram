// A case: `case.gram` and the files beside it (ADR-015 section 2.2; port of case.rs).
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Value } from "@gram-data/value";
import { CaseFileError, parseGramWithHeader, propsDict } from "./gramread.ts";

export type Kind = "reject" | "load" | "export" | "fix" | "identify" | "sum" | "merge" | "part" | "normalize";
export const ALL_KINDS: readonly Kind[] = ["reject", "load", "export", "fix", "identify", "sum", "merge", "part", "normalize"];

export type Setting = string | number | boolean;

/** The files a case of this kind may hold, and which of them it must hold. */
export function kindFiles(kind: Kind): { allowed: string[]; required: string[] } {
  switch (kind) {
    case "reject":
      return { allowed: ["case.gram", "input.txt", "input.bin", "start.cypher"], required: ["case.gram"] };
    case "load":
      return {
        allowed: ["case.gram", "input.txt", "expected.gram", "start.cypher", "exported.txt"],
        required: ["case.gram", "input.txt", "expected.gram"],
      };
    case "export":
      return { allowed: ["case.gram", "start.cypher", "exported.txt"], required: ["case.gram", "start.cypher"] };
    case "fix":
      return {
        allowed: ["case.gram", "input.txt", "fixed.txt"],
        required: ["case.gram", "input.txt", "fixed.txt"],
      };
    case "identify":
      return {
        allowed: ["case.gram", "input.txt", "identified.txt", "mapping.txt"],
        required: ["case.gram", "input.txt"],
      };
    case "normalize":
      return {
        allowed: ["case.gram", "input.txt", "input-1.txt", "input-2.txt", "input-3.txt", "normalized.txt"],
        required: ["case.gram"],
      };
    case "sum":
    case "merge":
    case "part":
      return {
        allowed: ["case.gram", "input-1.txt", "input-2.txt", "input-3.txt", "composed.txt"],
        required: ["case.gram", "input-1.txt"],
      };
  }
}

/** An expected diagnostic: a code, and (line, column, byte offset) when it has a position. */
export interface Diag {
  code: string;
  position: [line: number, column: number, offset: number] | null;
}

export function diagEquals(a: Diag, b: Diag): boolean {
  return (
    a.code === b.code &&
    (a.position === null
      ? b.position === null
      : b.position !== null && a.position.every((x, i) => x === b.position![i]))
  );
}

/** `kind` is Error, Warning, Remaining, Counts or Applied. */
export type Expectation =
  | { kind: "Error" | "Warning" | "Remaining"; diag: Diag }
  | { kind: "Counts"; counts: Record<string, number> }
  | { kind: "Applied"; code: string; count: number };

export interface Case {
  kind: Kind;
  id: string;
  dir: string;
  requires: string[];
  settings: Record<string, Setting>;
  transaction: boolean;
  expectations: Expectation[];
}

export function caseName(c: Case): string {
  return `${c.kind}/${c.id}`;
}

function diags(c: Case, kind: string): Diag[] {
  return c.expectations.flatMap((e) => (e.kind === kind && "diag" in e ? [e.diag] : []));
}
export const errors = (c: Case): Diag[] => diags(c, "Error");
export const warnings = (c: Case): Diag[] => diags(c, "Warning");
export const remaining = (c: Case): Diag[] => diags(c, "Remaining");
export function counts(c: Case): Record<string, number> | null {
  for (const e of c.expectations) if (e.kind === "Counts") return e.counts;
  return null;
}
export function applied(c: Case): [string, number][] {
  return c.expectations.flatMap((e): [string, number][] => (e.kind === "Applied" ? [[e.code, e.count]] : []));
}

export const COUNTS_KEYS = [
  "nodesCreated",
  "nodesUpdated",
  "relationshipsCreated",
  "relationshipsUpdated",
  "elementsWithoutIdentifier",
  "referenceOnlyNodes",
  "tagsDropped",
  "annotationsOnNodes",
  "annotationsOnRelationships",
  "total",
];

export function textOf(v: Value | undefined): string | null {
  return v !== undefined && v.kind === "string" ? v.value : null;
}

export function settingOf(v: Value): Setting | null {
  if (v.kind === "string" || v.kind === "boolean") return v.value;
  if (v.kind === "integer") return Number(v.value);
  return null;
}

function show(v: Value): string {
  return JSON.stringify(v, (_k, x) => (typeof x === "bigint" ? x.toString() : x instanceof Map ? [...x] : x));
}

function intProp(props: Map<string, Value>, key: string): number | null {
  const v = props.get(key);
  if (v === undefined) return null;
  if (v.kind === "integer" && v.value >= 0n) return Number(v.value);
  throw new CaseFileError(`\`${key}\` must be a non-negative integer, found ${show(v)}`);
}

function diagOf(label: string, props: Map<string, Value>): Diag {
  const code = textOf(props.get("code"));
  if (code === null) throw new CaseFileError(`${label} needs a \`code\``);
  const [line, column, offset] = ["line", "column", "offset"].map((k) => intProp(props, k));
  let position: Diag["position"];
  if (line !== null && column !== null && offset !== null) position = [line, column, offset];
  else if (line === null && column === null && offset === null) position = null;
  else throw new CaseFileError(`${label} \`${code}\` needs all of \`line\`, \`column\` and \`offset\`, or none`);
  for (const k of props.keys()) {
    if (!["code", "line", "column", "offset"].includes(k)) throw new CaseFileError(`${label} has an unknown key \`${k}\``);
  }
  return { code, position };
}

/** Read the text of a `case.gram`. The error names the case. */
export function parseCase(kind: Kind, id: string, text: string): Case {
  try {
    return parseCaseInner(kind, id, text);
  } catch (e) {
    if (e instanceof CaseFileError) throw new CaseFileError(`case ${kind}/${id}: ${e.message}`);
    throw e;
  }
}

function parseCaseInner(kind: Kind, id: string, text: string): Case {
  let parsed;
  try {
    parsed = parseGramWithHeader(text);
  } catch (e) {
    if (e instanceof CaseFileError) throw new CaseFileError(`case.gram does not parse: ${e.message}`);
    throw e;
  }
  const { header, patterns } = parsed;
  if (header === null) throw new CaseFileError("case.gram has no header record with `requires`");
  let requires: string[] | null = null;
  const settings: Record<string, Setting> = {};
  let transaction = false;
  for (const [k, v] of header.entries) {
    if (k === "requires" && v.kind === "array") {
      requires = v.items.map((i) => {
        const t = textOf(i);
        if (t === null) throw new CaseFileError("`requires` holds only names");
        return t;
      });
    } else if (k === "settings" && v.kind === "map") {
      for (const [sk, sv] of v.entries) {
        const s = settingOf(sv);
        if (s === null) throw new CaseFileError(`setting \`${sk}\` must be a string, integer or boolean`);
        settings[sk] = s;
      }
    } else if (k === "transaction" && v.kind === "boolean") {
      transaction = v.value;
    } else {
      throw new CaseFileError(`unknown or ill-typed header key \`${k}\``);
    }
  }
  if (requires === null) throw new CaseFileError("case.gram has no `requires`");
  const expectations: Expectation[] = [];
  for (const p of patterns) {
    const s = p.value;
    const labels = [...s.labels].sort();
    if (labels.length !== 1) throw new CaseFileError(`an expectation node has exactly one label, found [${labels.join(", ")}]`);
    const label = labels[0];
    const props = propsDict(s.properties);
    if (label === "Error" || label === "Warning" || label === "Remaining") {
      expectations.push({ kind: label, diag: diagOf(label, props) });
    } else if (label === "Counts") {
      const m: Record<string, number> = {};
      for (const [k, v] of props) {
        if (!COUNTS_KEYS.includes(k)) throw new CaseFileError(`Counts has an unknown key \`${k}\``);
        if (v.kind !== "integer") throw new CaseFileError(`Counts \`${k}\` must be an integer, found ${show(v)}`);
        m[k] = Number(v.value);
      }
      expectations.push({ kind: "Counts", counts: m });
    } else if (label === "Applied") {
      const code = textOf(props.get("code"));
      if (code === null) throw new CaseFileError("Applied needs a `code`");
      const c = props.get("count");
      if (c === undefined || c.kind !== "integer") throw new CaseFileError("Applied needs an integer `count`");
      expectations.push({ kind: "Applied", code, count: Number(c.value) });
    } else {
      throw new CaseFileError(`unknown label \`${label}\``);
    }
  }
  return { kind, id, dir: "", requires, settings, transaction, expectations };
}

/** Read a case directory: check its files against its kind, then read `case.gram`. */
export function readCase(dir: string, kind: Kind, id: string): Case {
  const { allowed, required } = kindFiles(kind);
  const present = readdirSync(dir);
  for (const f of present) {
    if (!allowed.includes(f)) throw new CaseFileError(`case ${kind}/${id}: the file \`${f}\` is not used by a \`${kind}\` case`);
  }
  for (const r of required) {
    if (r === "input.txt" && kind === "reject") continue;
    if (!present.includes(r)) throw new CaseFileError(`case ${kind}/${id}: the file \`${r}\` is missing`);
  }
  if (kind === "reject" && !present.includes("input.txt") && !present.includes("input.bin")) {
    throw new CaseFileError(`case reject/${id}: the text under test (\`input.txt\` or \`input.bin\`) is missing`);
  }
  const c = parseCase(kind, id, readFileSync(join(dir, "case.gram"), "utf-8"));
  c.dir = dir;
  return c;
}

export function fileExists(c: Case, name: string): boolean {
  return existsSync(join(c.dir, name));
}
