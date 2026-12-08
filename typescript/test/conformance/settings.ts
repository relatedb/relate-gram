// `settings` of a case to the package's settings (ADR-015 section 2.2; port of settings.rs).
//
// lowerCamelCase keys; an absent key means the package's default; an unknown or ill-typed key fails.
import type { ExportSettings, LoadSettings } from "../../src/index.ts";
import { CaseFileError } from "./gramread.ts";

export type CaseSettings = Record<string, string | number | boolean>;

function str(s: CaseSettings, key: string): string | undefined {
  if (!(key in s)) return undefined;
  const v = s[key];
  if (typeof v === "string") return v;
  throw new CaseFileError(`setting \`${key}\` must be a string, found ${JSON.stringify(v)}`);
}

function checkKeys(s: CaseSettings, allowed: string[], operation: string): void {
  for (const k of Object.keys(s)) {
    if (!allowed.includes(k)) throw new CaseFileError(`\`${k}\` is not a setting of ${operation}`);
  }
}

function put<T extends object, K extends keyof T>(o: T, k: K, v: T[K] | undefined): void {
  if (v !== undefined) o[k] = v;
}

export function loadSettings(s: CaseSettings): LoadSettings {
  checkKeys(s, ["nodeIdProperty", "relationshipIdProperty", "tags", "maxDiagnostics", "fileName"], "a load");
  const out: LoadSettings = {};
  put(out, "nodeIdProperty", str(s, "nodeIdProperty"));
  put(out, "relationshipIdProperty", str(s, "relationshipIdProperty"));
  put(out, "fileName", str(s, "fileName"));
  const t = str(s, "tags");
  if (t !== undefined) {
    if (t !== "warn" && t !== "error") throw new CaseFileError(`setting \`tags\` is \`warn\` or \`error\`, found \`${t}\``);
    out.tags = t;
  }
  if ("maxDiagnostics" in s) {
    const v = s.maxDiagnostics;
    if (typeof v !== "number" || !Number.isInteger(v) || v < 0) {
      throw new CaseFileError(`setting \`maxDiagnostics\` must be a non-negative integer, found ${JSON.stringify(v)}`);
    }
    out.maxDiagnostics = v;
  }
  return out;
}

export function exportSettings(s: CaseSettings): ExportSettings {
  checkKeys(s, ["identity", "nodeIdProperty", "relationshipIdProperty"], "an export");
  const out: ExportSettings = {};
  put(out, "nodeIdProperty", str(s, "nodeIdProperty"));
  put(out, "relationshipIdProperty", str(s, "relationshipIdProperty"));
  const i = str(s, "identity");
  if (i !== undefined) {
    if (i !== "auto" && i !== "generate" && i !== "property") {
      throw new CaseFileError(`setting \`identity\` is \`auto\`, \`generate\` or \`property\`, found \`${i}\``);
    }
    out.identity = i;
  }
  return out;
}
