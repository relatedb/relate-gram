/**
 * `sum`, `merge` and `part`: graphs combined and divided as text, with no database (ports src/compose.rs;
 * ADR-024).
 *
 * An input is one file or one directory. Each input is first held to the join rules (ADR-020), its files are
 * parsed into the elements of the multiline writer (ADR-021), and the elements of all inputs are then renamed
 * (`sum`), combined by identifier (`merge`), or divided into the partition files of a layout (`part`).
 */

import type { Frame } from "@gram-data/frame";
import { array, compareUtf8, type Value } from "@gram-data/value";
import { entriesOf, fromLowering, NoText, propOf, write, type Document, type End, type Hop, type Node, type Pos, type Prop, type Unit } from "./canonical.ts";
import { absorb } from "./comments.ts";
import { Code, Diagnostic, type Span } from "./diagnostics.ts";
import { checkSet, recordSpan, sortSet, type Input, type SetDiagnostic } from "./join.ts";
import { stringLiteral } from "./export.ts";
import { checkRoot, DEFAULT_FILES, fileName, MAX_FILES, PARTITION_RULE, partitionOf, ROOT_FILE, ROOT_KIND, rootHeader, validFiles } from "./layout.ts";
import { Source as Text } from "./profile.ts";
import { sameValue, withoutTextTag } from "./text-tags.ts";
import { invalidUtf8 } from "./read.ts";
import type { LoadSettings } from "./settings.ts";
import { TEXT_TAGS } from "./typed.ts";

export type { SetDiagnostic } from "./join.ts";

/** A file given as text, with the name messages use for it. */
export interface InputFile {
  name: string;
  data: string | Uint8Array;
}

/** A directory input: the files that hold elements, in the order they are read, and a layout's root file. */
export interface Source {
  files: InputFile[];
  root?: InputFile | null;
}

/** One input: the text of a file, or a directory. */
export type ComposeInput = string | Uint8Array | Source;

/** The files `part` makes: the root file, and the partition files that have elements. */
export interface Layout {
  root: string;
  files: [name: string, text: string][];
}

/** What an operation found and, unless it has errors, what it made. */
export interface ComposeResult {
  /** `input` numbers the files of all inputs in order, each input's root file before its others. */
  diagnostics: SetDiagnostic[];
  hasErrors: boolean;
  /** The text of `sum` and `merge`. */
  text: string | null;
  /** The files of `part`. */
  layout: Layout | null;
  /** Identifiers `sum` renamed. */
  renamed: number;
  /** Property values `merge` replaced with a different one. */
  replacedValues: number;
  /** Relationship types `merge` replaced with a different one. */
  replacedTypes: number;
}

interface Resolved {
  files: Input[];
  root: Input | null;
}

/** Where something was written: a file, and the bytes of it. */
interface Place {
  file: number;
  at: Pos;
}

interface Header {
  place: Place;
  props: [string, Value][];
}

/** One input as read: its units with the file of each, and its header record. */
interface Read {
  units: [number, Unit][];
  header: Header | null;
  comments: Loose;
}

/** The comments of the header record, of its keys, and after the last element. */
class Loose {
  readonly record: string[] = [];
  readonly keys: [string, string[]][] = [];
  readonly tail: string[] = [];

  take(doc: Document): void {
    absorb(this.record, doc.recordNotes ?? []);
    for (const p of doc.record ?? []) this.keys.push([p.key, p.notes]);
    absorb(this.tail, doc.tail ?? []);
  }
}

/**
 * Put the comments of every input's header record on `record`, and return those of the record itself and of
 * the end of the file. A comment of a key the result lacks stays with the record.
 */
function combinedComments(read: Read[], record: Prop[] | null): { recordNotes: string[]; tail: string[] } {
  const recordNotes: string[] = [];
  const tail: string[] = [];
  const byKey = new Map((record ?? []).map((p) => [p.key, p]));
  for (const r of read) {
    absorb(recordNotes, r.comments.record);
    for (const [key, notes] of r.comments.keys) absorb(byKey.get(key)?.notes ?? recordNotes, notes);
    absorb(tail, r.comments.tail);
  }
  return { recordNotes, tail };
}

/** The root file of a layout directory as a document, for its comments. */
function rootComments(frame: Frame, data: Uint8Array): Document | null {
  if (invalidUtf8(data) !== null) return null;
  try {
    return fromLowering(data, frame.lowerWithProvenance(new TextDecoder("utf-8", { ignoreBOM: true }).decode(data)));
  } catch (e) {
    if (e instanceof NoText) return null;
    throw e;
  }
}

/** The files of all inputs, for messages and positions. */
class Files {
  readonly names: string[] = [];
  readonly #texts: Text[] = [];

  get length(): number {
    return this.names.length;
  }

  push(file: Input): void {
    this.names.push(file.name);
    this.#texts.push(new Text(file.data));
  }

  span(p: Place): Span {
    return this.#texts[p.file].span(p.at[0], p.at[1]);
  }

  at(p: Place): string {
    const s = this.span(p);
    return `${this.names[p.file]}:${s.line}:${s.column}`;
  }

  error(p: Place, code: string, message: string): SetDiagnostic {
    return { input: p.file, diagnostic: Diagnostic.error(code, this.span(p), message) };
  }

  warning(p: Place, code: string, message: string): SetDiagnostic {
    return { input: p.file, diagnostic: Diagnostic.warning(code, this.span(p), message) };
  }
}

const hasErrors = (out: SetDiagnostic[]) => out.some((d) => d.diagnostic.isError());

const ENCODER = new TextEncoder();

function resolve(inputs: readonly ComposeInput[]): Resolved[] {
  const file = (f: InputFile): Input => ({ name: f.name, data: typeof f.data === "string" ? ENCODER.encode(f.data) : f.data });
  return inputs.map((input, i) => {
    if (typeof input === "string" || input instanceof Uint8Array) {
      return { files: [file({ name: `input-${i + 1}.gram`, data: input })], root: null };
    }
    return { files: input.files.map(file), root: input.root ? file(input.root) : null };
  });
}

/**
 * Read and gate every input. `open` holds back the errors for references that no file of the input defines,
 * which `merge` decides once the inputs are combined.
 */
function readInputs(frame: Frame, sources: Resolved[], settings: LoadSettings, open: boolean): { files: Files; read: Read[]; out: SetDiagnostic[] } {
  if (settings.nodeIdProperty != null || settings.relationshipIdProperty != null) {
    throw new Error("composition does not take an identity property: a gram identifier resolves references within its own file when identity comes from a property");
  }
  const files = new Files();
  const out: SetDiagnostic[] = [];
  const read: Read[] = [];
  for (const source of sources) {
    let header: Header | null = null;
    let held: string | null = null;
    const loose = new Loose();
    if (source.root !== null) {
      const doc = rootComments(frame, source.root.data);
      if (doc !== null) loose.take(doc);
      const index = files.length;
      files.push(source.root);
      for (const d of checkRoot(frame, source.root.data)) if (d.isError()) out.push({ input: index, diagnostic: d });
      held = source.root.name;
      const props = rootHeader(frame, source.root.data);
      if (props.length > 0) {
        props.push(["kind", { kind: "string", value: "property-graph" } as Value]);
        header = { place: { file: index, at: [0, 0] }, props };
      }
    }
    const first = files.length;
    for (const f of source.files) files.push(f);
    const units: [number, Unit][] = [];
    const failures: SetDiagnostic[] = [];
    const diagnostics = checkSet(frame, source.files, settings, held, (i, low) => {
      const data = source.files[i].data;
      try {
        const doc = fromLowering(data, low);
        loose.take(doc);
        for (const u of doc.units) units.push([first + i, u]);
      } catch (e) {
        if (!(e instanceof NoText)) throw e;
        failures.push({ input: first + i, diagnostic: Diagnostic.error(Code.CONSTRUCT_UNSUPPORTED, null, e.message) });
      }
      if (header === null && recordSpan(data, low) !== null) {
        header = { place: { file: first + i, at: low.provenance.rows[0].recordSpan ?? [0, 0] }, props: entriesOf(low.rows[0].props) };
      }
    });
    let errors = false;
    for (const d of diagnostics) {
      const c = d.diagnostic.code;
      if (c === Code.FILE_RECORD_NOT_STORED || c === Code.ID_REFERENCE_ONLY) continue;
      if (open && (c === Code.ID_UNDEFINED_REFERENCE || c === Code.ID_REL_NEVER_DEFINED)) continue;
      errors ||= d.diagnostic.isError();
      out.push({ input: d.input + first, diagnostic: d.diagnostic });
    }
    // A file the check rejects has a reason of its own for having no text.
    if (!errors) for (const f of failures) out.push(f);
    read.push({ units, header, comments: loose });
  }
  return { files, read, out };
}

// ---- walking the elements ---------------------------------------------------------------------

const endId = (e: End): string | null => (e.kind === "id" ? e.id : null);

/** The hops of a chain as `[start identifier, end identifier]`, following the arrows. */
function ends(start: End, hops: readonly Hop[]): [string | null, string | null][] {
  let left = start;
  return hops.map((h) => {
    const [a, b] = h.backward ? [h.to, left] : [left, h.to];
    left = h.to;
    return [endId(a), endId(b)];
  });
}

/** Call `f` for every identifier of a unit: where it was written, and whether it names a relationship. */
function identifiers(file: number, u: Unit, f: (id: string, at: Place, rel: boolean) => void): void {
  if (u.kind === "node") {
    if (u.node.id !== null) f(u.node.id, { file, at: u.node.pos }, false);
    return;
  }
  if (u.start.kind === "id") f(u.start.id, { file, at: u.hops[0]?.pos ?? [0, 0] }, false);
  for (const h of u.hops) {
    if (h.to.kind === "id") f(h.to.id, { file, at: h.pos }, false);
    if (h.id !== null) f(h.id, { file, at: h.pos }, true);
  }
}

// ---- sum: renaming ----------------------------------------------------------------------------

/**
 * `name#7` gives `["name", "7"]`; anything else is the whole identifier and no counter. The digits are kept as
 * text, so a counter has no largest value.
 */
function counter(id: string): [string, string | null] {
  const i = id.lastIndexOf("#");
  if (i >= 0) {
    const digits = id.slice(i + 1);
    if (/^[1-9][0-9]*$/.test(digits) && digits !== "1") return [id.slice(0, i), digits];
  }
  return [id, null];
}

/** The number after `digits`, in decimal. */
function nextNumber(digits: string): string {
  let end = digits.length;
  while (end > 0 && digits[end - 1] === "9") end -= 1;
  const head = end === 0 ? "1" : digits.slice(0, end - 1) + String(Number(digits[end - 1]) + 1);
  return head + "0".repeat(digits.length - end);
}

/**
 * Free counters. For each base, a number known to be taken points at a later one to try, so that a run of
 * taken numbers is walked once and not once for every collision.
 */
class Counters {
  readonly #skip = new Map<string, Map<string, string>>();

  /** The first `base#n` after the number `after` that is not taken. */
  free(base: string, after: string, taken: Set<string>): string {
    let skip = this.#skip.get(base);
    if (skip === undefined) this.#skip.set(base, (skip = new Map()));
    let n = nextNumber(after);
    const walked: string[] = [];
    let found: string;
    for (;;) {
      const later = skip.get(n);
      if (later !== undefined) {
        walked.push(n);
        n = later;
        continue;
      }
      const candidate = `${base}#${n}`;
      if (!taken.has(candidate)) {
        found = candidate;
        break;
      }
      walked.push(n);
      n = nextNumber(n);
    }
    for (const w of walked) skip.set(w, n);
    return found;
  }
}

function renameUnit(u: Unit, names: Map<string, string>): void {
  const apply = (id: string) => names.get(id) ?? id;
  const applyEnd = (e: End) => {
    if (e.kind === "id") e.id = apply(e.id);
  };
  if (u.kind === "node") {
    if (u.node.id !== null) u.node.id = apply(u.node.id);
    return;
  }
  applyEnd(u.start);
  for (const h of u.hops) {
    if (h.id !== null) h.id = apply(h.id);
    applyEnd(h.to);
  }
}

/** Give every identifier that an earlier input already uses a new one (ADR-024 section 2.2). */
function rename(files: Files, read: Read[], out: SetDiagnostic[]): number {
  // Every identifier of every input is reserved before any new one is chosen.
  const taken = new Set<string>();
  for (const input of read) for (const [file, u] of input.units) identifiers(file, u, (id) => taken.add(id));
  const originals = new Set(taken);
  const earlier = new Set<string>();
  let renamed = 0;
  const counters = new Counters();
  for (const input of read) {
    const ids = new Map<string, Place>();
    const starts = new Map<string, string>();
    for (const [file, u] of input.units) {
      identifiers(file, u, (id, at) => {
        if (!ids.has(id)) ids.set(id, at);
      });
      if (u.kind === "chain") {
        const e = ends(u.start, u.hops);
        u.hops.forEach((h, k) => {
          const from = e[k][0];
          if (h.id !== null && from !== null) starts.set(h.id, from);
        });
      }
    }
    const names = new Map<string, string>();
    // In byte order, so that a node is named before the relationships that start at it.
    for (const id of [...ids.keys()].sort(compareUtf8)) {
      const at = ids.get(id)!;
      let wanted: string | null = null;
      const from = starts.get(id);
      if (from !== undefined && id.startsWith(`${from}~`)) {
        const renamedFrom = names.get(from);
        if (renamedFrom !== undefined) wanted = `${renamedFrom}~${id.slice(from.length + 1)}`;
      }
      if (wanted === null) {
        if (!earlier.has(id)) continue;
        wanted = id;
      }
      let fresh = wanted;
      if (taken.has(wanted)) {
        const [base, n] = counter(wanted);
        fresh = counters.free(base, n ?? "1", taken);
        if (n !== null && !originals.has(base)) {
          out.push(files.warning(at, Code.ID_COUNTER_WITHOUT_BASE, `\`${wanted}\` is in use, so it became \`${fresh}\`; no input has \`${base}\`, so the number may be part of the name`));
        }
      }
      taken.add(fresh);
      names.set(id, fresh);
    }
    for (const id of ids.keys()) earlier.add(id);
    renamed += names.size;
    for (const [, u] of input.units) renameUnit(u, names);
  }
  return renamed;
}

// ---- combining elements -----------------------------------------------------------------------

function endpointsDiffer(files: Files, at: Place, id: string, first: Place): SetDiagnostic {
  return files.error(at, Code.ID_ENDPOINTS_DIFFER, `this relationship connects different nodes than \`${id}\` at ${files.at(first)}`);
}

/** The relationship of one identifier, across the files and inputs that mention it. */
interface Rel {
  at: Place;
  input: number;
  defined: boolean;
  hop: Hop;
  start: End;
}

class Graph {
  readonly #frame: Frame;
  constructor(frame: Frame) {
    this.#frame = frame;
  }

  readonly nodes = new Map<string, Node & { labelSet: Set<string>; propAt: Map<string, number> }>();
  readonly rels = new Map<string, Rel>();
  /** Identified relationships of chains through anonymous nodes: their input, place and whether defined. */
  readonly chained = new Map<string, { input: number; at: Place; defined: boolean }>();
  /** The first place each node identifier appears. */
  readonly mentions = new Map<string, Place>();
  /** Identifiers of nodes written as statements of their own. */
  readonly standalone = new Set<string>();
  /** Anonymous elements and chains through anonymous nodes, as written. */
  readonly rest: Unit[] = [];
  replacedValues = 0;
  replacedTypes = 0;

  /** Unite properties: a later value replaces an earlier one whole. `at` indexes `into` by key. */
  unite(into: Prop[], at: Map<string, number>, from: Prop[]): void {
    for (const p of from) {
      const i = at.get(p.key);
      if (i === undefined) {
        at.set(p.key, into.length);
        into.push(p);
      } else {
        const notes = into[i].notes;
        absorb(notes, p.notes);
        // Values that differ only in a text tag are one value (ADR-025 section 2.3).
        const one = sameValue(this.#frame, into[i].text, p.text);
        if (one !== null) into[i] = { ...into[i], text: one };
        else if (into[i].text !== p.text || into[i].embedding !== p.embedding) {
          this.replacedValues += 1;
          into[i] = p;
        }
        into[i].notes = notes;
      }
    }
  }

  node(n: Node): void {
    const id = n.id!;
    this.standalone.add(id);
    const have = this.nodes.get(id);
    if (have === undefined) {
      this.nodes.set(id, { ...n, labels: [...n.labels], props: [...n.props], notes: [...n.notes], labelSet: new Set(n.labels), propAt: new Map(n.props.map((p, i) => [p.key, i])) });
      return;
    }
    for (const l of n.labels) {
      if (!have.labelSet.has(l)) {
        have.labelSet.add(l);
        have.labels.push(l);
      }
    }
    this.unite(have.props, have.propAt, n.props);
    have.defined ||= n.defined;
    absorb(have.notes, n.notes);
  }

  rel(files: Files, input: number, at: Place, start: End, hop: Hop, out: SetDiagnostic[]): void {
    const id = hop.id!;
    const defined = hop.type !== null;
    const chained = this.chained.get(id);
    if (chained !== undefined && chained.input !== input) {
      out.push(endpointsDiffer(files, at, id, chained.at));
      return;
    }
    const have = this.rels.get(id);
    if (have === undefined) {
      this.rels.set(id, { at, input, defined, hop, start });
      return;
    }
    const same = (a: End, b: End) => endId(a) !== null && endId(a) === endId(b);
    // Within one input the join rules have already compared the two.
    if (have.input !== input && !(same(have.start, start) && same(have.hop.to, hop.to))) {
      out.push(endpointsDiffer(files, at, id, have.at));
      return;
    }
    have.input = input;
    if (!defined) {
      absorb(have.hop.notes, hop.notes);
      this.unite(have.hop.props, new Map(have.hop.props.map((p, i) => [p.key, i])), hop.props);
      return;
    }
    if (!have.defined) {
      const notes = have.hop.notes;
      absorb(notes, hop.notes);
      hop.notes = notes;
      have.at = at;
      have.start = start;
      have.hop = hop;
      have.defined = true;
      return;
    }
    absorb(have.hop.notes, hop.notes);
    if (have.hop.type !== hop.type) {
      this.replacedTypes += 1;
      have.hop.type = hop.type;
    }
    this.unite(have.hop.props, new Map(have.hop.props.map((p, i) => [p.key, i])), hop.props);
  }

  /**
   * The identified relationships of a chain that stays as written: one that another input also mentions cannot
   * be the same relationship, since an anonymous node matches no other.
   */
  chain(files: Files, input: number, file: number, hops: Hop[], out: SetDiagnostic[]): void {
    for (const h of hops) {
      if (h.id === null) continue;
      const at = { file, at: h.pos };
      const other = this.chained.get(h.id) ?? this.rels.get(h.id);
      if (other !== undefined && other.input !== input) {
        out.push(endpointsDiffer(files, at, h.id, other.at));
        continue;
      }
      let have = this.chained.get(h.id);
      if (have === undefined) this.chained.set(h.id, (have = { input, at, defined: false }));
      have.defined ||= h.type !== null;
    }
  }

  /** Combine the elements of every input, in input order. */
  static combine(frame: Frame, files: Files, read: Read[], out: SetDiagnostic[]): Graph {
    const g = new Graph(frame);
    // A node in one place and a relationship in another cannot be combined.
    const kinds = new Map<string, { rel: boolean; at: Place; input: number }>();
    const reported = new Set<string>();
    read.forEach((r, input) => {
      for (const [file, u] of r.units) {
        identifiers(file, u, (id, at, rel) => {
          const was = kinds.get(id);
          if (was === undefined) kinds.set(id, { rel, at, input });
          else if (was.rel !== rel && was.input !== input && !reported.has(id)) {
            reported.add(id);
            const [a, b] = rel ? ["node", "relationship"] : ["relationship", "node"];
            out.push(files.error(at, Code.ID_KIND_CONFLICT, `\`${id}\` was first used as a ${a}, at ${files.at(was.at)}, and cannot be used as a ${b}`));
          }
        });
      }
    });
    read.forEach((r, input) => {
      for (const [file, u] of r.units) {
        identifiers(file, u, (id, at, rel) => {
          if (!rel && !g.mentions.has(id)) g.mentions.set(id, at);
        });
        if (u.kind === "node") {
          if (u.node.id !== null) g.node(u.node);
          else g.rest.push(u);
        } else if (u.hops.length === 1 && u.hops[0].id !== null) {
          g.rel(files, input, { file, at: u.hops[0].pos }, u.start, u.hops[0], out);
        } else {
          // A chain through anonymous nodes is written once; its identified relationships still take part in
          // the comparison of endpoints.
          g.chain(files, input, file, u.hops, out);
          g.rest.push(u);
        }
      }
    });
    return g;
  }

  /** Warnings for what no input defines. */
  unresolved(files: Files, out: SetDiagnostic[]): void {
    for (const id of [...this.mentions.keys()].sort(compareUtf8)) {
      if (!this.nodes.get(id)?.defined) {
        out.push(files.warning(this.mentions.get(id)!, Code.ID_UNDEFINED_REFERENCE, `\`${id}\` is referenced but no input defines it`));
      }
    }
    const never = (id: string, at: Place) => out.push(files.warning(at, Code.ID_REL_NEVER_DEFINED, `the relationship \`${id}\` is referenced but no input defines it`));
    for (const id of [...this.rels.keys()].sort(compareUtf8)) {
      const r = this.rels.get(id)!;
      if (!r.defined) never(id, r.at);
    }
    for (const id of [...this.chained.keys()].sort(compareUtf8)) {
      const c = this.chained.get(id)!;
      if (!this.rels.has(id) && !c.defined) never(id, c.at);
    }
  }

  units(): Unit[] {
    const units = [...this.rest];
    const ends = new Set<string>();
    for (const r of this.rels.values()) {
      for (const e of [r.start, r.hop.to]) if (e.kind === "id") ends.add(e.id);
    }
    // The first relationship naming each node, in identifier order, built when first needed.
    let first: Map<string, Rel> | null = null;
    for (const id of [...this.nodes.keys()].sort(compareUtf8)) {
      const n = this.nodes.get(id)!;
      // A reference to an undefined node is a statement only where nothing else names it.
      if (n.defined || (this.standalone.has(id) && !ends.has(id))) units.push({ kind: "node", node: n });
      else if (n.notes.length > 0) {
        // The reference is not written, so its comments go to a relationship that names it.
        if (first === null) {
          first = new Map();
          for (const k of [...this.rels.keys()].sort(compareUtf8)) {
            const r = this.rels.get(k)!;
            for (const e of [r.start, r.hop.to]) if (e.kind === "id" && !first.has(e.id)) first.set(e.id, r);
          }
        }
        const named = first.get(id);
        if (named !== undefined) absorb(named.hop.notes, n.notes);
      }
    }
    for (const id of [...this.rels.keys()].sort(compareUtf8)) {
      const r = this.rels.get(id)!;
      units.push({ kind: "chain", start: r.start, hops: [{ ...r.hop, backward: false }] });
    }
    return units;
  }
}

// ---- header records ---------------------------------------------------------------------------

/** The type of a header value: a gram list holds one. */
function typeOf(v: Value): string {
  switch (v.kind) {
    case "integer":
    case "big_integer":
      return "integer";
    case "decimal":
    case "big_decimal":
      return "float";
    case "tagged":
      return TEXT_TAGS.includes(v.tag) ? "string" : `\`${v.tag}\` value`;
    case "array":
      return "list";
    default:
      return v.kind;
  }
}

class Conflict extends Error {
  readonly diagnostic: SetDiagnostic;
  constructor(diagnostic: SetDiagnostic) {
    super(diagnostic.diagnostic.message);
    this.diagnostic = diagnostic;
  }
}

function written(files: Files, key: string, at: Place, v: Value): Prop {
  try {
    return propOf(key, v);
  } catch (e) {
    if (!(e instanceof NoText)) throw e;
    throw new Conflict(files.error(at, Code.CONSTRUCT_UNSUPPORTED, e.message));
  }
}

/** The values one key has in the headers, combined as `sum` does (ADR-024 section 2.2). */
function accumulate(frame: Frame, files: Files, key: string, values: [Place, Value][]): Prop {
  const [firstAt, firstValue] = values[0];
  const first = written(files, key, firstAt, firstValue);
  let one: Prop | null = first;
  for (const [at, v] of values.slice(1)) {
    const next = written(files, key, at, v);
    if (one === null) continue;
    const text: string | null = sameValue(frame, one.text, next.text);
    one = text === null ? null : { ...one, text };
  }
  if (one !== null) return one;
  const conflict = (at: Place, what: string) =>
    new Conflict(files.error(at, Code.HEADER_TYPE_CONFLICT, `the header key \`${key}\` ${what}, unlike its value at ${files.at(firstAt)}; one list holds one type`));
  const items: Value[] = [];
  // The place of each value in `items`, by its text without a text tag.
  const seen = new Map<string, number>();
  let kind: string | null = null;
  for (const [at, v] of values) {
    for (const item of v.kind === "array" ? v.items : [v]) {
      const is = typeOf(item);
      if (item.kind === "tagged" && item.tag === "embedding") throw conflict(at, "is an `embedding` that differs");
      if (item.kind === "array") throw conflict(at, "is a list of lists");
      if (kind !== null && kind !== is) throw conflict(at, `has type ${is} here and type ${kind} before it`);
      kind = is;
      const plain = written(files, key, at, withoutTextTag(item)).text;
      const i = seen.get(plain);
      if (i === undefined) {
        seen.set(plain, items.length);
        items.push(item);
      } else if (item.kind === "tagged") items[i] = item;
    }
  }
  return written(files, key, firstAt, array(items));
}

/**
 * The value one key has in the headers where a later value wins. Values that differ only in a text tag are
 * one value, which keeps its tag (ADR-025 section 2.3).
 */
function latest(frame: Frame, files: Files, key: string, values: [Place, Value][]): Prop {
  let one = written(files, key, ...values[0]);
  for (const [at, v] of values.slice(1)) {
    const next = written(files, key, at, v);
    const text = sameValue(frame, one.text, next.text);
    one = text === null ? next : { ...next, text };
  }
  return one;
}

/**
 * The header of the result: the keys of all inputs united. `sum` accumulates differing values; otherwise a
 * later value wins. A header with no key but `kind` is the same as none.
 */
function headerOf(frame: Frame, files: Files, read: Read[], sum: boolean, out: SetDiagnostic[]): Prop[] | null {
  const keys = new Map<string, [Place, Value][]>();
  for (const r of read) {
    if (r.header === null) continue;
    for (const [k, v] of r.header.props) {
      let list = keys.get(k);
      if (list === undefined) keys.set(k, (list = []));
      list.push([r.header.place, v]);
    }
  }
  if ([...keys.keys()].every((k) => k === "kind")) return null;
  const props: Prop[] = [];
  for (const key of [...keys.keys()].sort(compareUtf8)) {
    const values = keys.get(key)!;
    try {
      props.push(sum && key !== "kind" ? accumulate(frame, files, key, values) : latest(frame, files, key, values));
    } catch (e) {
      if (!(e instanceof Conflict)) throw e;
      out.push(e.diagnostic);
    }
  }
  return props;
}

// ---- the operations ---------------------------------------------------------------------------

function result(diagnostics: SetDiagnostic[], made: Partial<ComposeResult> = {}): ComposeResult {
  sortSet(diagnostics);
  return { text: null, layout: null, renamed: 0, replacedValues: 0, replacedTypes: 0, ...made, diagnostics, hasErrors: hasErrors(diagnostics) };
}

function compose(frame: Frame, inputs: readonly ComposeInput[], settings: LoadSettings, sum: boolean): ComposeResult {
  const { files, read, out } = readInputs(frame, resolve(inputs), settings, !sum);
  if (hasErrors(out)) return result(out);
  const record = headerOf(frame, files, read, sum, out);
  const comments = combinedComments(read, record);
  const renamed = sum ? rename(files, read, out) : 0;
  const graph = Graph.combine(frame, files, read, out);
  if (!sum) graph.unresolved(files, out);
  const made: Partial<ComposeResult> = { renamed, replacedValues: graph.replacedValues, replacedTypes: graph.replacedTypes };
  if (!hasErrors(out)) made.text = write({ record, units: graph.units(), ...comments });
  return result(out, made);
}

/** Every element of every input; an identifier that an earlier input uses is renamed. */
export function sum(frame: Frame, inputs: readonly ComposeInput[], settings: LoadSettings = {}): ComposeResult {
  return compose(frame, inputs, settings, true);
}

/** Every input as one graph; elements with the same identifier are one element. */
export function merge(frame: Frame, inputs: readonly ComposeInput[], settings: LoadSettings = {}): ComposeResult {
  return compose(frame, inputs, settings, false);
}

/** The partition of a unit (ADR-024 section 2.4). */
function partition(u: Unit, files: number): number {
  // The key is the node's identifier, whole: `~` separates a key from a suffix only in the identifier of a
  // relationship.
  const of = (id: string | null) => (id === null ? 0 : partitionOf(id, files));
  if (u.kind === "node") return of(u.node.id);
  const anonymous = u.start.kind === "anon" || u.hops.some((h) => h.to.kind === "anon");
  return anonymous ? 0 : of(ends(u.start, u.hops)[0]?.[0] ?? null);
}

/** One input as a layout of `files` partition files. */
export function part(frame: Frame, input: ComposeInput, files: number = DEFAULT_FILES, settings: LoadSettings = {}): ComposeResult {
  if (typeof files !== "number" || !validFiles(files)) throw new RangeError(`the number of files must be a power of two from 1 to ${MAX_FILES}`);
  const { files: all, read, out } = readInputs(frame, resolve([input]), settings, false);
  if (hasErrors(out)) return result(out);
  const record = headerOf(frame, all, read, false, out);
  const { recordNotes, tail } = combinedComments(read, record);
  const at: Place = read[0].header?.place ?? { file: 0, at: [0, 0] };
  const root: Prop[] = [
    ["kind", stringLiteral(ROOT_KIND)],
    ["files", String(files)],
    ["partition", stringLiteral(PARTITION_RULE)],
  ].map(([key, text]) => ({ key, text, embedding: false, notes: [] }));
  for (const p of record ?? []) {
    if (p.key === "kind") {
      absorb(recordNotes, p.notes);
      continue;
    }
    if (p.key === "files" || p.key === "partition") {
      out.push(all.error(at, Code.HEADER_RESERVED_KEY, `the header key \`${p.key}\` describes the layout in a root file; rename it`));
    } else root.push(p);
  }
  const graph = Graph.combine(frame, all, read, out);
  if (hasErrors(out)) return result(out);
  const docs = new Map<number, Unit[]>();
  for (const u of graph.units()) {
    const n = partition(u, files);
    let units = docs.get(n);
    if (units === undefined) docs.set(n, (units = []));
    units.push(u);
  }
  return result(out, {
    layout: {
      root: write({ record: root, units: [], recordNotes, tail }),
      files: [...docs.keys()].sort((a, b) => a - b).map((n) => [fileName(n, files), write({ record: null, units: docs.get(n)! })]),
    },
  });
}

export { DEFAULT_FILES, ROOT_FILE };
