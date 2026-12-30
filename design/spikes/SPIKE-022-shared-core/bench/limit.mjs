// The largest graph the pure TypeScript package reads: node limit.mjs ELEMENTS (the graph of gen.py).
const here = new URL(".", import.meta.url);
const gram = await (await import(new URL("../../../../typescript/dist/index.js", here))).init();
const elements = Number(process.argv[2]);
const rels = Math.floor(elements / 3);
const lines = [];
for (let i = 0; i < elements - rels; i++) lines.push(`(n${i}:A {name: "x${i}", v: ${i}})\n`);
for (let i = 0; i < rels; i++) lines.push(`(n${i})-[\`n${i}~r\`:T]->(n${i + 1})\n`);
const text = lines.join("");
for (const [name, call] of [["check", () => gram.check(text)], ["merge", () => gram.merge([text])]]) {
  const start = performance.now();
  const seconds = () => ((performance.now() - start) / 1000).toFixed(1);
  try {
    call();
    console.log(name, "ok", seconds(), "s");
  } catch (e) {
    console.log(name, "failed after", seconds(), "s:", e.message);
    break;
  }
}
