// Capabilities decide which cases apply (ADR-015 section 2.6; port of capabilities.rs).
//
// The probes come from `conformance/capabilities.gram` and run at start-up; a declared file may only
// remove one. The package declares check, load, export, sum, merge and part, not fix or normalize.
import { Database } from "@relate/relate";
import { textOf, type Case } from "./case.ts";
import * as db from "./db.ts";
import { CaseFileError, parseGramWithHeader, propsDict } from "./gramread.ts";

function nodes(text: string): Map<string, import("@gram-data/value").Value>[] {
  return parseGramWithHeader(text).patterns.map((p) => propsDict(p.value.properties));
}

/** The names this implementation supports, found by running each probe. */
export function probe(text: string): Set<string> {
  const present = new Set<string>();
  for (const props of nodes(text)) {
    const name = textOf(props.get("name"));
    if (name === null) throw new CaseFileError("a Capability needs a `name`");
    const how = textOf(props.get("how"));
    if (how === null) throw new CaseFileError(`capability \`${name}\` needs \`how\``);
    let ok: boolean;
    if (how === "cypher") {
      const q = textOf(props.get("probe"));
      if (q === null) throw new CaseFileError(`capability \`${name}\` needs a \`probe\``);
      try {
        db.query(db.fresh(""), q);
        ok = true;
      } catch {
        ok = false;
      }
    } else if (how === "transaction") {
      try {
        const conn = Database.open(":memory:").connect();
        db.begin(conn);
        db.end(conn);
        ok = true;
      } catch {
        ok = false;
      }
    } else if (how === "reader" || how === "declared") {
      ok = true; // a property of the runner's gram reader; the operations this runner offers
    } else {
      throw new CaseFileError(`capability \`${name}\`: unknown \`how\` \`${how}\``);
    }
    if (ok) present.add(name);
  }
  return present;
}

/**
 * Apply a declared file: `(:Capability {name, supported: false, reason})` removes a capability.
 * Claiming one the probes did not find, or removing without a reason, is refused.
 */
export function applyDeclared(present: Set<string>, declared: string): Set<string> {
  const out = new Set(present);
  for (const props of nodes(declared)) {
    const name = textOf(props.get("name"));
    if (name === null) throw new CaseFileError("a Capability needs a `name`");
    const sup = props.get("supported");
    const value = sup !== undefined && sup.kind === "boolean" ? sup.value : null;
    if (value === false) {
      if (textOf(props.get("reason")) === null) throw new CaseFileError(`removing \`${name}\` needs a \`reason\``);
      out.delete(name);
    } else if (value === true && !present.has(name)) {
      throw new CaseFileError(`\`${name}\` cannot be added by a declared file: only a probe can find it`);
    } else if (value === true) {
      // already present
    } else {
      throw new CaseFileError(`capability \`${name}\` needs \`supported: true\` or \`false\``);
    }
  }
  return out;
}

/** A case applies when every requirement is met; `!name` requires the name to be absent. */
export function applicable(requires: string[], present: Set<string>): boolean {
  return requires.every((r) => (r.startsWith("!") ? !present.has(r.slice(1)) : present.has(r)));
}

/** The operations a case runs (ADR-015 section 2.6). */
export function operations(c: Pick<Case, "kind" | "dir">, hasExported: boolean): string[] {
  switch (c.kind) {
    case "reject":
      return ["check", "load"];
    case "load":
      return hasExported ? ["load", "export"] : ["load"];
    case "export":
      return ["export"];
    case "fix":
      return ["fix"];
    case "identify":
      return ["identify"];
    case "normalize":
      return ["normalize"];
    case "sum":
    case "merge":
    case "part":
      return [c.kind];
  }
}
