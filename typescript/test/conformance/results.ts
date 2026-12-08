// Statuses, known failures and the results file (ADR-015 section 2.6; port of results.rs).
import { textOf } from "./case.ts";
import { CaseFileError, parseGramWithHeader, propsDict } from "./gramread.ts";

export type Status = "passed" | "failed" | "skipped" | "not-applicable";
/** `skipped` is a known failure that failed, as it must. */
export const STATUSES: readonly Status[] = ["passed", "failed", "skipped", "not-applicable"];

/** `(:KnownFailure {case, reason, issue})` nodes, by case (`kind/id`): [reason, issue]. */
export function knownFailures(text: string): Map<string, [string, string]> {
  const out = new Map<string, [string, string]>();
  for (const p of parseGramWithHeader(text).patterns) {
    const props = propsDict(p.value.properties);
    const get = (k: string): string => {
      const v = textOf(props.get(k));
      if (v === null) throw new CaseFileError(`a KnownFailure needs a \`${k}\``);
      return v;
    };
    out.set(get("case"), [get("reason"), get("issue")]);
  }
  return out;
}

/**
 * The status of one case, and why it failed if it did. `outcome` is the failure message of the run, or
 * `null` when it succeeded; `ran` is false when the case was not run.
 */
export function decide(
  applicable: boolean,
  outcome: string | null,
  ran: boolean,
  known: [string, string] | null,
): { status: Status; why: string | null } {
  if (!applicable) return { status: "not-applicable", why: null };
  const err = ran ? outcome : null;
  if (err === null && known === null) return { status: "passed", why: null };
  if (err !== null && known === null) return { status: "failed", why: err };
  if (err !== null) return { status: "skipped", why: null };
  return {
    status: "failed",
    why: `this known failure passed (reason given: ${known![0]}); remove it from known-failures.gram`,
  };
}

/** One status for a case run in several passes: failed, then skipped, then passed. */
export function merge(statuses: Status[]): Status {
  for (const s of ["failed", "skipped", "passed"] as const) if (statuses.includes(s)) return s;
  return "not-applicable";
}

/** The text of a results file: one `Result` per case, in the shape of gram-value's results. */
export function resultsText(rows: [string, Status][], version: string): string {
  let out = '{kind: "conformance-results"}\n';
  for (const [c, status] of rows) out += `(:Result {case: "${c}", status: "${status}", version: "${version}"})\n`;
  return out;
}
