// `expected.gram` (ADR-015 section 2.3; port of expected.rs).
//
// An ordinary gram file under rules that make it read the same in every gram library. The runner
// enforces them and fails the case on a breach:
//
// - every node is defined once, at top level, with its labels and properties;
// - a relationship is written singly, its end nodes named by identifier alone and defined earlier;
// - no paths, forward references, annotations, header record or map values;
// - an identifier is the element's `@id`, unless the case names an identity property for that kind,
//   in which case it is only a handle and the property is written in the record.
import { string as makeString, unwrap, type Value } from "@gram-data/value";
import { CaseFileError, parseGramWithHeader, propsDict, type Pat, type Subject } from "./gramread.ts";
import { makeGraph, nodeLine, relationshipLine, type Graph } from "./graph.ts";
import { expectedValue } from "./value.ts";

/** Which kinds of element take their identity from a named property (the case's settings). */
export interface Identity {
  nodeProperty?: string | null;
  relationshipProperty?: string | null;
}

function propsOf(s: Subject, idProperty: string | null | undefined, asId: boolean): Map<string, Value> {
  const out = new Map<string, Value>();
  for (const [k, v] of propsDict(s.properties)) {
    try {
      out.set(k, expectedValue(v));
    } catch (e) {
      throw new CaseFileError(`property \`${k}\`: ${e instanceof Error ? e.message : String(e)}`);
    }
  }
  if (asId && (idProperty === null || idProperty === undefined) && s.identity) out.set("@id", unwrap(makeString(s.identity)));
  return out;
}

function isReference(p: Pat): boolean {
  return p.elements.length === 0 && !!p.value.identity && p.value.labels.size === 0 && p.value.properties.entries.size === 0;
}

export function readExpected(text: string, identity: Identity = {}): Graph {
  let parsed;
  try {
    parsed = parseGramWithHeader(text);
  } catch (e) {
    if (e instanceof CaseFileError) throw new CaseFileError(`expected.gram does not parse: ${e.message}`);
    throw e;
  }
  if (parsed.header !== null) {
    throw new CaseFileError("expected.gram has a header record; it holds only nodes and relationships");
  }
  const nodes: string[] = [];
  const defined = new Map<string, string>();
  const relationships: string[] = [];
  for (const p of parsed.patterns) {
    const n = p.elements.length;
    if (n === 0) {
      const s = p.value;
      const line = nodeLine([...s.labels].sort(), propsOf(s, identity.nodeProperty, true));
      if (s.identity && defined.has(s.identity)) throw new CaseFileError(`\`${s.identity}\` is defined more than once`);
      if (s.identity) defined.set(s.identity, line);
      nodes.push(line);
    } else if (n === 1) {
      throw new CaseFileError("an annotation is not allowed in expected.gram (it reads as a one-element pattern)");
    } else if (n === 2) {
      const [a, b] = p.elements;
      for (const end of [a, b]) {
        if (end.elements.length > 0) {
          throw new CaseFileError("a path is not allowed in expected.gram: write each relationship on its own");
        }
        if (!isReference(end)) {
          throw new CaseFileError("a relationship names its end nodes by identifier alone; define the node at top level");
        }
      }
      if (!defined.has(a.value.identity) || !defined.has(b.value.identity)) {
        const missing = !defined.has(a.value.identity) ? a.value.identity : b.value.identity;
        throw new CaseFileError(
          `the end \`${missing}\` is not defined before the relationship (a forward reference, or not defined at top level)`,
        );
      }
      const labels = [...p.value.labels].sort();
      if (labels.length !== 1) throw new CaseFileError(`a relationship has exactly one type, found [${labels.join(", ")}]`);
      relationships.push(
        relationshipLine(
          labels[0],
          propsOf(p.value, identity.relationshipProperty, true),
          defined.get(a.value.identity)!,
          defined.get(b.value.identity)!,
        ),
      );
    } else {
      throw new CaseFileError(`a pattern in expected.gram has at most two elements, found ${n}`);
    }
  }
  return makeGraph(nodes, relationships);
}
