// One measurement: node one.mjs pure|core|wasm REPO FILE...
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const [engine, repo, ...paths] = process.argv.slice(2);
const texts = paths.map((p) => readFileSync(p, "utf8"));
let run;
if (engine === "pure") {
  const gram = await (await import(`${repo}/typescript/dist/index.js`)).init();
  run = () => { const r = gram.merge(texts); return [r.hasErrors, r.text]; };
} else if (engine === "wasm") {
  const core = await (await import("./wasm.mjs")).load();
  run = () => { const r = core.merge(texts); return [r.error, r.text]; };
} else {
  const core = createRequire(import.meta.url)("./gramcore_node.node");
  run = () => { const r = core.merge(texts); return [r.diagnostics.some((d) => d.error), r.text]; };
}
const times = [];
let errors, text;
for (let i = 0; i < 2; i++) {
  const a = performance.now();
  [errors, text] = run();
  times.push((performance.now() - a) / 1000);
}
if (errors) throw new Error("errors");
console.log(JSON.stringify({ first: times[0], second: times[1], hash: createHash("sha256").update(text).digest("hex") }));
