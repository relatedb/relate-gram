// Finding the collection and its cases (port of collection.rs).
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Kind } from "./case.ts";

const here = dirname(fileURLToPath(import.meta.url));
/** `typescript/`: test/conformance/collection.ts is two levels below it. */
export const TS_DIR = join(here, "..", "..");
export const TESTS_DIR = join(TS_DIR, "test");
/** The repository root. */
export const REPO = join(TS_DIR, "..");

/** The `conformance/` directory of the repository. */
export function root(): string {
  return join(REPO, "conformance");
}

/** The cases of one kind, by identifier, in order (code point order, as the Python runner sorts). */
export function cases(kind: Kind): [string, string][] {
  const d = join(root(), kind);
  let names: string[];
  try {
    names = readdirSync(d);
  } catch {
    return [];
  }
  return names
    .filter((n) => statSync(join(d, n)).isDirectory())
    .sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))
    .map((n) => [n, join(d, n)]);
}

/** The standard starting database of a `reject` case (ADR-015 section 2.2). */
export function standardStart(): string {
  return readFileSync(join(root(), "start.cypher"), "utf-8");
}
