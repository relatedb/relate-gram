// The `sum`, `merge` and `part` kinds (ADR-024; port of tests/conformance/compose.rs).
//
// The inputs are `input-1.txt`, `input-2.txt` and so on, read as files named `input-N.gram`; `part` takes one
// input, so several files make one directory. A success is compared byte for byte with `composed.txt`, which for
// `part` is each file of the layout under a `== name` line; a refusal lists its diagnostics as `Error` nodes, and
// no `composed.txt` exists.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_FILES, type InputFile } from "../../src/index.ts";
import { errors as caseErrors, warnings as caseWarnings, type Case } from "./case.ts";
import * as expect from "./expect.ts";
import { firstDifference } from "./export.ts";
import { CaseFileError } from "./gramread.ts";
import { pkg } from "./pkg.ts";

function filesSetting(c: Case): number {
  for (const k of Object.keys(c.settings)) {
    if (!(c.kind === "part" && k === "files")) throw new CaseFileError(`\`${k}\` is not a setting of a sum, merge or part case`);
  }
  const v = c.settings.files;
  if (v === undefined) return DEFAULT_FILES;
  if (typeof v === "number" && v > 0 && Number.isInteger(Math.log2(v)) && v <= 65536) return v;
  throw new CaseFileError(`setting \`files\` must be a power of two, found ${JSON.stringify(v)}`);
}

export async function runCompose(c: Case): Promise<string | null> {
  const files = filesSetting(c);
  const read: InputFile[] = [];
  for (let n = 1; existsSync(join(c.dir, `input-${n}.txt`)); n++) {
    read.push({ name: `input-${n}.gram`, data: readFileSync(join(c.dir, `input-${n}.txt`)) });
  }
  const api = await pkg();
  const oneEach = read.map((f) => ({ files: [f] }));
  const done = c.kind === "sum" ? api.sum(oneEach) : c.kind === "merge" ? api.merge(oneEach) : api.part({ files: read }, files);
  let got = done.text;
  if (got === null && done.layout !== null) {
    got = `== root.gram\n${done.layout.root}` + done.layout.files.map(([name, text]) => `== ${name}\n${text}`).join("");
  }
  const { errors, warnings } = expect.split(done.diagnostics.map((d) => d.diagnostic));
  const problems: string[] = [];
  for (const p of [expect.compareDiagnostics("Error", caseErrors(c), errors), expect.compareDiagnostics("Warning", caseWarnings(c), warnings)]) {
    if (p) problems.push(p);
  }
  const path = join(c.dir, "composed.txt");
  const want = existsSync(path) ? readFileSync(path) : null;
  if (want !== null && got !== null) {
    const bytes = Buffer.from(got);
    if (!want.equals(bytes)) problems.push(firstDifference(want, bytes));
  } else if (want !== null) problems.push("nothing was made, and the case expects a result");
  else if (got !== null) problems.push("the case expects a refusal");
  return problems.length > 0 ? problems.join("; ") : null;
}
