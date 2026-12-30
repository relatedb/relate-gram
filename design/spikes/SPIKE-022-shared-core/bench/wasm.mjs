// The host side of the WASI module: what a package would ship in JavaScript.
import { readFileSync } from "node:fs";
import { WASI } from "node:wasi";

export async function load() {
  const wasi = new WASI({ version: "preview1" });
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL("./gramcore.wasm", import.meta.url)), wasi.getImportObject());
  wasi.initialize(instance);
  const x = instance.exports;
  const read = (p, n) => new TextDecoder().decode(new Uint8Array(x.memory.buffer, p >>> 0, n >>> 0));
  return {
    memory: () => x.memory.buffer.byteLength,
    merge(inputs) {
      for (const text of inputs) {
        const n = Buffer.byteLength(text);
        const p = x.gc_alloc(n) >>> 0;
        if (p === 0) throw new Error(`the module could not allocate ${n} bytes for an input`);
        new TextEncoder().encodeInto(text, new Uint8Array(x.memory.buffer, p, n));
        x.gc_input(p, n);
      }
      const error = x.gc_merge() !== 0;
      const diagnostics = JSON.parse(read(x.gc_diagnostics(), x.gc_diagnostics_len()));
      const text = read(x.gc_text(), x.gc_text_len());
      x.gc_done();
      return { error, diagnostics, text };
    },
  };
}
