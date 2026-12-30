// Where the WebAssembly core stops: node wasm-limit.mjs ELEMENTS (the graph of gen.py).
import { load } from "./wasm.mjs";

const elements = Number(process.argv[2]);
const rels = Math.floor(elements / 3);
const lines = [];
for (let i = 0; i < elements - rels; i++) lines.push(`(n${i}:A {name: "x${i}", v: ${i}})\n`);
for (let i = 0; i < rels; i++) lines.push(`(n${i})-[\`n${i}~r\`:T]->(n${i + 1})\n`);
const text = lines.join("");
const core = await load();
const start = performance.now();
const seconds = () => ((performance.now() - start) / 1000).toFixed(1);
try {
  core.merge([text]);
  console.log(elements, "merge ok", seconds(), "s, module memory", (core.memory() / 1e9).toFixed(2), "GB");
} catch (e) {
  console.log(elements, "merge failed after", seconds(), "s:", e.message, ", module memory", (core.memory() / 1e9).toFixed(2), "GB");
}
