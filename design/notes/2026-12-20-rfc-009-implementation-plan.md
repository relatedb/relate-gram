# RFC-009 implementation plan: ADRs and increments

Status: proposal, binds no decision. Written 2026-12-20 after RFC-009 (Graphs in Git) was accepted.

RFC-009 sets a direction and leaves ten decisions to ADRs (its section 5.8). This note orders them into increments. Each increment ends with something a person can run against real git, so we can stop, use it and change course before building the next. ADRs are written just before the increment they govern, not all at once, so each one can use what the previous increment taught.

## 1. What exists and what is missing

Exists: `check`, `load`, `export`, `normalize`, `fix` (ADR-009, ADR-010); export writes elements in creation order with sequential `n0`/`r0` identifiers (ADR-002); one file in, one file out; Python and TypeScript packages that must stay behaviour-compatible through the shared `conformance/` collection (ADR-015, 017, 018).

Missing, in the order RFC-009 needs it: a check that works across files and treats a reference with no definition as an error; a canonical form (sorted, one property per line); a layout over many files; identifiers minted without coordination; split and join; a stream file; a merge driver (optional); Relate reading the files in place; owned graphs; a declared embedding index.

Measured starting point from RFC-009 section 2: plain git merges 3 of 16 independent edits on today's export. That number is the yardstick for every increment. The first thing to build is the harness that produces it with real git (increment 1), so each later increment is judged by the same scenarios.

## 2. Increments

Each increment: the ADR it needs, what is built, how we exercise it, and what it deliberately leaves out.

### Increment 1: the scenario harness and the strict check

Status: built (spec 014). `check --join`, `scripts/merge-scenarios/run.sh` (3 of 16 independent pairs merge cleanly on today's export; the damage cases B3 and C3 are caught) and `demos/08-merge-check`.

- **ADR-020, the strict check** (RFC-009 5.3, 5.8). Which findings are errors after a merge: a reference with no definition; an identifier defined twice across the inputs; optionally an element with no identifier (`--require-ids`); a relationship whose type differs from its definition (7.13, decide here: type is part of identity or not). Where it runs: a CI gate, a git hook, by hand.
- **Build.** `relate-gram check FILE... | DIR` treats several inputs as one identifier space and reports the cross-file findings with file, line and column. Nothing about the data format changes. The existing single-file `check` stays as it is without the new flag (for example `--join`).
- **Harness.** `scripts/merge-scenarios`: the 16 independent-edit pairs and the delete-versus-add cases from SPIKE-010, ported to run real `git merge` in a scratch repository and then the check. It is a shell script plus case files, not Python in the spike folders.
- **Exercise.** Run it on today's export: expect 3 of 16 clean merges and the deleted-node-comes-back class caught by `--join`. Demo `demos/merge-check/` with an `expected.txt`.
- **Leaves out.** Any layout change, any new writer.
- **Cost of parity.** The check is read-only, so the Python and TypeScript packages can follow later; record the decision in the ADR.

### Increment 2: the canonical form

- **ADR-021, the canonical form** (5.1, 5.4, 5.8, 7.3, 7.4). Element order within a file is fixed by ADR-022 (byte order of the identifier); this ADR fixes the text of one element: one property per line, key order, line breaks, where long text and vectors go (7.3, 5.6 last-in-element rule), and the drift check.
- **Build.** The exporter and `normalize` write the canonical form; `check --canonical` reports files that differ from their canonical text, with the first differing line.
- **Exercise.** Rerun the harness on the canonical single file: expect a clear gain over 3 of 16 (SPIKE-011 and 012 give the target) and a one-line diff for a one-property change. `relate-gram normalize` twice gives identical bytes.
- **Breaking.** This changes every exported file and the `expected.txt` of the demos. Round-trip tests, conformance `export` cases and the docs table change with it. Python and TypeScript exporters must produce the same bytes (the conformance collection enforces it), so this increment either lands in all three or the ADR states the order and the conformance cases are flagged for the others.
- **Decision to take before starting:** whether the canonical form becomes the default for `export` or sits behind `--canonical` until the layout increment lands. Recommended: behind a flag first, default flips with increment 3.

### Spike before increment 3: identifiers and partition assignment

RFC-009 question 7.17 lists what the exploration left open: how identifiers become partitions, and how the scheme affects false conflicts and merge-driver cost. A short spike (SPIKE-020, done) answers it: hash partitions, 4096 files fixed at creation, writer prefix plus a random suffix of 40 or more bits, relationship identifiers that embed their source, natural keys as identifiers; see RFC-009 7.17. It measured scattered, topic-shaped workloads, not contiguous slices. The layout and identity ADRs (022 and 023) are then written together, with identity first, because partition assignment depends on the identifier scheme. Increment 4 (minting) is built with increment 3 as one step if the spike supports it.

### Increment 3: prefix partition files

- **ADR-022, the layout** (5.1, 7.2, 7.11). The default number of files, the rule from identifier to file name (safe on case-insensitive file systems, avoiding Relate's `nodes` folder and the second-dot-part kind rule, for example `w1.rel.gram`), where a relationship is written (with its source, as measured).
- **Build.** `export --dir DIR [--files N]` writes the layout; `load`, `check` and `normalize` accept a directory and read every `*.gram` file in it as one graph. A `.gitignore` for Relate's `.relate/`, `.relate.lock` and `.relate.writer` is written once.
- **Exercise.** The harness on the layout: expect the SPIKE-019 numbers. Real use: export a graph of your own, branch twice, edit and merge. Time `check` at 100,000 elements, using the existing perf test as a model.
- **Stop point.** This is the first form someone could keep a project in. Use it before continuing.

### Increment 4: the `identify` command and minted identifiers

- **ADR-023, identity minting and aliases** (5.2, 7.1, 7.13). Format of a minted identifier under a writer prefix, delegation to sub-agents (`p1_2` under `p1`), how a writer prefix is configured, and the form of an alias (a reserved label per the spikes). It supersedes ADR-002's sequential identifiers for the new layout; ADR-002 stays for the single-file export. This amends Constitution III in the same way ADR-004 did, so check it.
- **Build.** `relate-gram identify` (ADR-023, section 2.9, amended 2026-12-25) names the anonymous elements of a file or layout directory, by default under the writer prefix; `--all` renames every element (`--mapping FILE` records old and new identifiers); `--generate` chooses the generator (`prefix-counter`, `property:NAME`). The writer prefix is only provenance and does not select files (RFC-009, 5.2); the layout places new elements by their identifier. The strict check already reports anonymous elements in a layout directory.
- **Exercise.** The concurrent-creation scenarios from SPIKE-013: two writers create elements, merge, expect no collision and no doubled relationship.
- **Status (2026-12-25).** Implemented in Rust on the increment 4 branch (spec 017). The writers scenarios give the same rows with `IDENTIFY=1`. Measured at 100,000 elements (50,000 nodes and 50,000 relationships, release, `cargo test --release --test perf identify_stays_within_the_budgets_of_the_canonical_form -- --ignored --nocapture`), `identify` first took 2.04 times the time and 1.50 times the memory of `normalize --canonical`, since the join-rule gate read the input once more. It now reads the input once (the gate hands its parse to the canonical model): 1.19 times the time and about 1.40 times the memory. SC-004 asked for 1.25 for each; the memory budget is eased to 1.50 for now. Later optimization: a lean plan for the gate (the gate alone peaks above the budget) and no second copy of the document while naming.

### Increment 5: sum, merge and partition

- **ADR-024, composition and division** (RFC-009 3.2, 3.3, 5.8). The three operations: `sum` (every element stays distinct), `merge` (same identifier, same element) and `partition` (each element in one part). Open: RFC-009 7.19 to 7.22, and how a part with outside references is treated alone.
- **Build.** The three operations, and the file-to-layout conversion (ADR-022). The stream form already exists as `normalize --lines`.
- **Exercise.** `merge(part(A))` gives `A`; `sum(A, A)` gives two copies; `merge(A, A)` gives `A`.
- **Leaves out.** Entity resolution, and named graphs.

### Gate: use it for a while

After increment 5 there is a complete plain-git workflow with no merge driver and no Relate change. Run a real project through it (this repository's own demo graph is a candidate) and read the conflicts people actually get before choosing between the options below.

### Optional increments after the gate

Ordered by value to the target use; each needs its own decision to go ahead.

6. **Merge driver** (ADR-025, 7.15). Decide whether to build it from measurements: 1.25 s for a 100,000-element file but up to 23 s per merge when partition files are scattered. A Rust driver would remove most of the interpreter cost. Build `relate-gram merge-driver` only if the plain-git gate shows conflicts worth removing.
7. **Query in place** (ADR-026, 7.16, G8). A gram folder codec for Relate 1.7, prototype in SPIKE-017 (about 300 lines). It is a separate crate or feature so the main crate keeps linking only Relate's public library items (Constitution V; `scripts/check-public-api.sh`). Reload on change depends on RFC-003 (7.16); the first version opens on every invocation (1.2 s).
8. **Swarm and repository upkeep** (ADR-027): a documented recipe and a script, since it is mostly conventions (balanced merge tree, foreground maintenance, packing).
9. **Owned graphs and proposals** (ADR-028, 5.5). Wait for named graphs (RFC-003), since bridges depend on them. This item may move up: see "Owned graphs for concurrent writers" below.
10. **Declared embedding index** (ADR-029, 5.6). Needs a Relate request first; only the file side (vectors last, with model and source hash) can start earlier, as part of increment 2.

## 3. Cross-cutting rules for every increment

- ADR first, accepted before code. Use `/adr-create` then `/adr-review`; link to RFC-009. Specs implement ADRs through Spec Kit (`/speckit-specify` onward), one spec per increment, numbered 014 onward.
- Every rejection rule or diagnostic code added updates `docs/supported-gram.md`, and gets a fix decision per ADR-010 section 4.
- New behaviour is a conformance case where it can be (`conformance/` `reject`, `load`, `export`), not a Rust-only fixture, so the Python and TypeScript packages inherit it.
- A new demo in `demos/` per increment, with `expected.txt`, run by `demos/run.sh` in CI.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` stay green.
- Python and TypeScript: each ADR states whether the package follows in the same increment or later, so the shared conformance collection never fails silently.

### Owned graphs for concurrent writers (deferred, 2026-12-22)

The 32-writer scenarios (`scripts/merge-scenarios/writers.sh`, ADR-023) show that minted identifiers make concurrent creation in one shared graph conflict-free, and that what remains is structural: contention on a shared element (a hub), duplicates by meaning, and shared namespaces. An owned graph per writer removes those by construction, so for many concurrent agents, such as agent memory, the likely recommended pattern has two tiers: each agent or session writes a graph it owns, a curated shared graph has one integrator (or a merge queue) that promotes from the agent graphs and resolves duplicates, and reads go over the union. The shared-graph rules (ADR-020, ADR-023) apply to the curated graph and to any team that shares one graph.

This is a prediction, not a result: every scenario so far is a shared-graph scenario. Exploration is deferred until owned graphs are picked up. When it is, measure the costs the shared-graph runs cannot show:
- an `owned` form in `writers.sh`: each writer in its own directory plus bridges, the consolidator step merging 32 graphs, and W1 to W5 re-run (conflicts should be zero);
- reading the union: a query over 32 graphs in place (SPIKE-017's folder codec);
- bridges: who owns a relationship between elements of two graphs (RFC-009 7.8), and a delete in one graph that another graph references (the B3 case across graphs);
- identifier qualification by graph, decided together with RFC-003 7.1 (graph then partition in the path). One option to test: the writer prefix is the graph's own identifier, which makes ownership checkable from the path.

If the costs are small, owned graphs become the default for concurrent writers and increment 9 moves ahead of the optional increments 6 to 8. If they are large, the shared graph with ADR-023's rules (including relationships written from the element being created) stays the default.

## 4. Decisions taken before the start (2026-12-20)

1. **Python and TypeScript parity:** Rust first, packages after the gate. Conformance cases that depend on new behaviour are marked Rust-only until the packages catch up, so the shared collection does not fail silently.
2. **Strict check:** a flag (`check --join`). Single-file `check` and the packages are unchanged.
3. **Harness:** lives in `scripts/`, with one demo built from it for `demos/run.sh` and CI.
4. **Canonical form:** behind `--canonical` until the layout increment (3) lands; the default for `export` flips then.

## 5. What not to do yet

Relaxing the one-definition rule (RFC-009 5.3), deriving identifiers from data (6.8), and property-level merging without the merge base all stay out.
