// Running the whole collection in one pass (ADR-015 section 2.6; port of suite.rs).
//
// Probe the capabilities, run each applicable case, decide its status against the known failures.
// A pass is one state of Relate's 16-bit preview flag, which the process sets before its first
// connection, because the flag is process-wide: `node suite.ts --pass flag-set --out F` runs one pass in
// this process and writes JSON; `runPasses` in the caller starts one child process per pass.
import { spawn } from "node:child_process";
import { existsSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import * as capabilities from "./capabilities.ts";
import { ALL_KINDS, readCase, type Case } from "./case.ts";
import * as collection from "./collection.ts";
import { runCompose } from "./compose.ts";
import { runExport } from "./export.ts";
import { CaseFileError } from "./gramread.ts";
import { runLoad } from "./load.ts";
import { runReject } from "./reject.ts";
import { Database } from "@relate/relate";
import { decide, knownFailures, merge, resultsText, STATUSES, type Status } from "./results.ts";

export const PASSES: Record<string, string | null> = { "flag-unset": null, "flag-set": "float16-coordinate-types" };

/** Package-own files, beside the runner's tests. */
export const OWN_KNOWN_FAILURES = join(collection.TESTS_DIR, "known-failures.gram");
export const OWN_DECLARED = join(collection.TESTS_DIR, "declared-capabilities.gram");
export const RESULTS = join(collection.TS_DIR, "conformance-results.gram");

export interface PassResult {
  rows: [string, Status][];
  failures: Record<string, string>;
  capabilities: string[];
}

/** `null` on success, else the failure message. Any exception from the package is a failure. */
export async function runCase(c: Case): Promise<string | null> {
  try {
    if (c.kind === "reject") return await runReject(c);
    if (c.kind === "load") return await runLoad(c);
    if (c.kind === "export") return await runExport(c);
    if (c.kind === "normalize") return "normalize is not offered by this package";
    if (c.kind === "identify") return "identify is not offered by this package";
    if (c.kind === "sum" || c.kind === "merge" || c.kind === "part") return await runCompose(c);
    return "fix is not offered by this package";
  } catch (e) {
    if (e instanceof Error) {
      const at = e.stack?.split("\n").find((l) => l.includes("/typescript/") && !l.includes("node_modules"));
      const where = at ? ` (${at.trim().replace(/^at /, "")})` : "";
      return `${e.name}: ${e.message}${where}`;
    }
    return `error: ${String(e)}`;
  }
}

function readIf(path: string): string | null {
  return existsSync(path) ? readFileSync(path, "utf-8") : null;
}

/** Run every case once in this process. The result is JSON-able: statuses and failure messages. */
export async function runPass(): Promise<PassResult> {
  const root = collection.root();
  let present = capabilities.probe(readFileSync(join(root, "capabilities.gram"), "utf-8"));
  for (const declared of [join(root, "declared-capabilities.gram"), OWN_DECLARED]) {
    const text = readIf(declared);
    if (text !== null) present = capabilities.applyDeclared(present, text);
  }
  const known = knownFailures(readFileSync(join(root, "known-failures.gram"), "utf-8"));
  const own = readIf(OWN_KNOWN_FAILURES);
  if (own !== null) for (const [k, v] of knownFailures(own)) known.set(k, v);
  const rows: [string, Status][] = [];
  const failures: Record<string, string> = {};
  for (const kind of ALL_KINDS) {
    for (const [id, dir] of collection.cases(kind)) {
      const name = `${kind}/${id}`;
      let c: Case;
      try {
        c = readCase(dir, kind, id);
      } catch (e) {
        if (!(e instanceof CaseFileError)) throw e;
        rows.push([name, "failed"]);
        failures[name] = e.message;
        continue;
      }
      const applies =
        capabilities.applicable(c.requires, present) &&
        capabilities.operations(c, existsSync(join(dir, "exported.txt"))).every((o) => present.has(o));
      const outcome = applies ? await runCase(c) : null;
      const { status, why } = decide(applies, outcome, applies, known.get(name) ?? null);
      if (why) failures[name] = why;
      rows.push([name, status]);
    }
  }
  return { rows, failures, capabilities: [...present].sort() };
}

/** Start one child process per pass (both at once) and read what each wrote. */
export async function runPasses(): Promise<Record<string, PassResult>> {
  const self = fileURLToPath(import.meta.url);
  const procs = Object.entries(PASSES).map(([name, flag]) => {
    const env: NodeJS.ProcessEnv = { ...process.env };
    delete env.RELATE_PREVIEW;
    if (flag) env.RELATE_PREVIEW = flag;
    const out = join(collection.TS_DIR, `.conformance-${name}.json`);
    const child = spawn(process.execPath, ["--disable-warning=ExperimentalWarning", self, "--pass", name, "--out", out], {
      env,
      cwd: collection.TS_DIR,
      stdio: ["ignore", "pipe", "pipe"],
    });
    let log = "";
    child.stdout.on("data", (d) => (log += d));
    child.stderr.on("data", (d) => (log += d));
    return new Promise<[string, PassResult]>((resolve, reject) => {
      child.on("error", reject);
      child.on("close", (code) => {
        if (code !== 0 || !existsSync(out)) return reject(new Error(`the ${name} pass did not run (exit ${code}):\n${log}`));
        const result = JSON.parse(readFileSync(out, "utf-8")) as PassResult;
        unlinkSync(out);
        resolve([name, result]);
      });
    });
  });
  return Object.fromEntries(await Promise.all(procs));
}

/** One status per case over the passes, and the failure messages (suffixed with the pass). */
export function combine(results: Record<string, PassResult>): { rows: [string, Status][]; failures: Record<string, string> } {
  const byCase = new Map<string, Status[]>();
  const failures: Record<string, string> = {};
  for (const [name, r] of Object.entries(results)) {
    for (const [c, status] of r.rows) {
      const list = byCase.get(c) ?? [];
      list.push(status);
      byCase.set(c, list);
    }
    for (const [c, why] of Object.entries(r.failures)) failures[c] ??= `${why} [${name}]`;
  }
  return { rows: [...byCase].map(([c, s]) => [c, merge(s)] as [string, Status]), failures };
}

export function writeResults(rows: [string, Status][], results: Record<string, PassResult>): void {
  const version = readFileSync(join(collection.root(), "VERSION"), "utf-8").trim();
  writeFileSync(RESULTS, resultsText(rows, version));
  for (const [name, r] of Object.entries(results)) {
    writeFileSync(join(collection.TS_DIR, `conformance-results-${name}.gram`), resultsText(r.rows, version));
  }
}

export function countStatuses(rows: [string, Status][]): Record<Status, number> {
  const counts = Object.fromEntries(STATUSES.map((s) => [s, 0])) as Record<Status, number>;
  for (const [, s] of rows) counts[s] += 1;
  return counts;
}

export function summary(rows: [string, Status][]): string {
  const counts = countStatuses(rows);
  return `conformance: ${rows.length} cases` + STATUSES.map((s) => `, ${counts[s]} ${s}`).join("");
}

/** Whether the installed Relate accepts the value set in `RELATE_PREVIEW` (it is read at the first connection). */
function engineKnowsFlag(): boolean {
  try {
    Database.open(":memory:").connect();
    return true;
  } catch (e) {
    if (String(e).includes("unknown preview feature")) return false;
    throw e;
  }
}

function main(): void {
  const args = process.argv.slice(2);
  const get = (flag: string) => args[args.indexOf(flag) + 1];
  const name = get("--pass");
  const out = get("--out");
  if (!(name in PASSES) || !out) {
    console.error("usage: suite.ts --pass flag-unset|flag-set --out FILE");
    process.exit(2);
  }
  // The flag is process-wide and read at the first connection: set it before any is made.
  delete process.env.RELATE_PREVIEW;
  const flag = PASSES[name];
  if (flag) {
    process.env.RELATE_PREVIEW = flag;
    if (!engineKnowsFlag()) {
      // A Relate release without the preview (1.6 dropped 16-bit vectors) refuses to connect with it set. This pass
      // then runs without it: the `vector-16-bit` probe finds the capability absent, and the cases that need it are
      // not applicable.
      delete process.env.RELATE_PREVIEW;
    }
  }
  runPass().then(
    (r) => writeFileSync(out, JSON.stringify(r)),
    (e) => {
      console.error(e);
      process.exit(1);
    },
  );
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main();
