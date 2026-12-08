// The package under test: the interface of `src/index.ts`, reached once per process.
//
// The runner calls exactly `init()` and then check, load, export and normalize, and the classes
// LoadFailure and ExportFailure.
import { init, type RelateGram } from "../../src/index.ts";

export { ExportFailure, LoadFailure } from "../../src/index.ts";

let cached: Promise<RelateGram> | undefined;

export function pkg(): Promise<RelateGram> {
  return (cached ??= init());
}
