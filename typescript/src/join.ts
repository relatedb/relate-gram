/**
 * The join rules: several files read as one graph in one identifier space (ports the part of src/strict.rs
 * that composition uses; ADR-020). Each file is read as `check` reads it and the plans are joined by
 * identifier. Text only.
 */

import type { Frame, LoweredWithProvenance } from "@gram-data/frame";
import { entriesOf } from "./canonical.ts";
import { Code, Diagnostic, type Span } from "./diagnostics.ts";
import { Source, type LoadPlan, type PlannedRel } from "./profile.ts";
import { Malformed, readLowered } from "./read.ts";
import type { LoadSettings } from "./settings.ts";

/** One file: its name (for messages and the file-kind check) and its bytes. */
export interface Input {
  name: string;
  data: Uint8Array;
}

/** A diagnostic and the file it belongs to. */
export interface SetDiagnostic {
  input: number;
  diagnostic: Diagnostic;
}

/** Sort by file and then position, those without a position last. */
export function sortSet(out: SetDiagnostic[]): void {
  out.sort((a, b) => a.input - b.input || (a.diagnostic.span?.start ?? Number.MAX_SAFE_INTEGER) - (b.diagnostic.span?.start ?? Number.MAX_SAFE_INTEGER));
}

/** The position of the header record of a file, when it has one. */
export function recordSpan(data: Uint8Array, low: LoweredWithProvenance): Span | null {
  const prov = low.provenance.rows[0];
  if (prov === undefined || (prov.recordSpan === null && entriesOf(low.rows[0].props).length === 0)) return null;
  const at = prov.recordSpan ?? [0, 0];
  return new Source(data).span(at[0], at[1]);
}

/** `file.duplicate-record`: the graph already has a header record at `first` (ADR-020 section 8). */
export function duplicateRecord(span: Span, first: string): Diagnostic {
  return Diagnostic.error(
    Code.FILE_DUPLICATE_RECORD,
    span,
    `a second header record: the graph already has one, at ${first}; a graph read from several files has one header record`,
  );
}

interface Place {
  input: number;
  span: Span | null;
}

interface RelDef {
  place: Place;
  start: string | null;
  end: string | null;
}

/** The identifier in an `id.rel-never-defined` message ("the relationship `r` is referenced ..."). */
function neverDefinedKey(message: string): string | null {
  const prefix = "the relationship `";
  const end = message.lastIndexOf("` is referenced");
  return message.startsWith(prefix) && end >= prefix.length ? message.slice(prefix.length, end) : null;
}

function endpointKeys(plan: LoadPlan, r: PlannedRel): [string | null, string | null] {
  return [plan.nodes[r.start]?.key ?? null, plan.nodes[r.end]?.key ?? null];
}

/**
 * Check `inputs` as one graph. `headerAt` names where the graph already has a header record (a layout's root
 * file). `seen` is called with the index and the lowering of each file that was read.
 */
export function checkSet(
  frame: Frame,
  inputs: readonly Input[],
  settings: LoadSettings,
  headerAt: string | null,
  seen: (i: number, low: LoweredWithProvenance) => void,
): SetDiagnostic[] {
  const out: SetDiagnostic[] = [];
  const push = (input: number, diagnostic: Diagnostic) => out.push({ input, diagnostic });
  const at = (p: Place) => `${inputs[p.input].name}:${p.span?.line}:${p.span?.column}`;

  let header = headerAt;
  const plans: (LoadPlan | null)[] = [];
  inputs.forEach((input, i) => {
    try {
      const { plan, lowered } = readLowered(frame, input.data, { ...settings, fileName: input.name });
      const span = recordSpan(input.data, lowered);
      if (span !== null) {
        if (header !== null) push(i, duplicateRecord(span, header));
        else header = `${input.name}:${span.line}:${span.column}`;
      }
      seen(i, lowered);
      plans.push(plan);
    } catch (e) {
      if (!(e instanceof Malformed)) throw e;
      for (const d of e.diagnostics) push(i, d);
      plans.push(null);
    }
  });

  // Pass 1: kinds by first appearance, and definitions.
  const first = new Map<string, { rel: boolean; place: Place }>();
  const nodeDefs = new Map<string, Place>();
  const relDefs = new Map<string, RelDef>();
  plans.forEach((plan, i) => {
    if (plan === null) return;
    for (const n of plan.nodes) {
      const key = n.key;
      if (key === null) continue;
      const place = { input: i, span: n.span };
      const have = first.get(key);
      if (have === undefined) first.set(key, { rel: false, place });
      else if (have.rel && have.place.input !== i) {
        push(i, Diagnostic.error(Code.ID_KIND_CONFLICT, n.span, `\`${key}\` was first used as a relationship, at ${at(have.place)}, and cannot be used as a node`));
        continue;
      }
      if (!n.defined) continue;
      const d = nodeDefs.get(key);
      if (d === undefined) nodeDefs.set(key, place);
      else if (d.input !== i) {
        push(i, Diagnostic.error(Code.ID_DUPLICATE_DEFINITION, n.span, `the node \`${key}\` is already defined at ${at(d)}; define it once and refer to it elsewhere as \`(${key})\``));
      }
    }
    for (const r of plan.rels) {
      const key = r.key;
      if (key === null) continue;
      const place = { input: i, span: r.span };
      const have = first.get(key);
      if (have === undefined) first.set(key, { rel: true, place });
      else if (!have.rel && have.place.input !== i) {
        push(i, Diagnostic.error(Code.ID_KIND_CONFLICT, r.span, `\`${key}\` was first used as a node, at ${at(have.place)}, and cannot be used as a relationship`));
        continue;
      }
      if (!r.defined) continue;
      const d = relDefs.get(key);
      if (d === undefined) {
        const [start, end] = endpointKeys(plan, r);
        relDefs.set(key, { place, start, end });
      } else if (d.place.input !== i) {
        push(i, Diagnostic.error(Code.ID_DUPLICATE_DEFINITION, r.span, `the relationship \`${key}\` is already defined at ${at(d.place)}; define it once and refer to it elsewhere as \`[${key}]\``));
      }
    }
  });

  // Pass 2: references, and what each file reported on its own.
  plans.forEach((plan, i) => {
    if (plan === null) return;
    for (const d of plan.diagnostics) {
      // Only a load cannot keep a text tag (ADR-025 section 2.3).
      if (d.code === Code.VALUE_TAG_DROPPED) continue;
      if (d.code === Code.ID_REL_NEVER_DEFINED) {
        const key = neverDefinedKey(d.message);
        if (key !== null && relDefs.has(key)) continue; // defined in another file
      }
      push(i, d);
    }
    for (const n of plan.nodes) {
      const key = n.key;
      if (key === null || n.defined || nodeDefs.has(key) || relDefs.has(key)) continue;
      push(i, Diagnostic.error(Code.ID_UNDEFINED_REFERENCE, n.span, `\`${key}\` is referenced but no input defines it; define the node, or remove the reference (\`(${key} {})\` defines a node with no content)`));
    }
    for (const r of plan.rels) {
      if (r.key === null || r.defined) continue;
      const def = relDefs.get(r.key);
      if (def === undefined) continue;
      const [s, e] = endpointKeys(plan, r);
      if (s === null || e === null || s !== def.start || e !== def.end) {
        push(i, Diagnostic.error(Code.ID_ENDPOINTS_DIFFER, r.span, `this relationship connects different nodes than its definition at ${at(def.place)}`));
      }
    }
  });
  sortSet(out);
  return out;
}
