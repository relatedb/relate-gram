# CLAUDE.md

## Purpose

`relate-gram` is a standalone, out-of-tree Rust crate that adds a strict subset of the
[gram](https://github.com/gram-data/tree-sitter-gram) notation to [Relate](https://relatedb.ai/) (the embedded Cypher graph
database in `relatedb/relate`, formerly `neo4j-labs/cypherlite`): load a gram file into an in-memory Relate database, and export one back out.
It links the public `relate` crate as a library and integrates minimally with the `relate` CLI (`relate run`,
ADR-0429/0431 upstream). It may be brought in-house later.

## Scope (decided in the kickoff conversation)

- Gram graph notation only: nodes, relationships, paths, and the top-level record. Annotations load only through the opt-in `annotations` extension (ADR-019, RFC-008); pattern notation stays out.
- **Strictness rule:** reject anything that does not map directly to Cypher, with a located error. Property values are
  string, integer, float, boolean and homogeneous arrays of scalars; no nested maps, ranges or
  measurements. A string is quoted or tagged (ADR-025): a bare word or an untagged backticked or fenced
  string is an error. A tagged string with one of nine value tags (`date`, `time`, `localtime`, `datetime`, `localdatetime`,
  `duration`, `point`, `uuid`, `embedding`) loads as a typed value (ADR-011); the text tags `md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`,
  `cypher` and `gram` name a string's language (a database drops them, reported by `load`); any other tag is an error.
  Float vectors are carried by the ninth tag `embedding` (ADR-014); integer vectors cannot be written. Nodes may have several labels; a relationship has exactly one type.
- **Phases** (RFC-003 §5.9): the first phase is one unconstrained graph space with no named graphs, no ontology and no metadata nodes; named graphs and their metadata come second, behind `RELATE_PREVIEW=ontology`; meta nodes are third.
- The top-level record: in the first phase it is checked (`kind`) and its properties are reported as not stored (ADR-003). Later, graph metadata (name, digest, record properties) lives in the ontology document under `extensions.custom.relate-gram`, and the third phase materializes it as `Graph` meta nodes in the reserved graph `@@` (ADR-005, proposed).
- **Assumption:** only gram kind `property-graph` is supported (assumed when absent; other kinds are errors that say so). Files follow `graph-name.kind.gram`; the kind is checked in the first phase, and from the second phase the graph name comes from the record's `name`, else the file name (ADR-003, ADR-005).
- **Identity:** gram IDs resolve references while loading and are kept as the element's `@id`, or identity comes from a property the caller names (ADR-001; ADR-004, accepted, amends Constitution III). No identifier is generated for anonymous elements in the first phase. The first appearance of an ID fixes it
  as a node or a relationship; using it later as the other kind is an error. An element is defined at one site (labels and properties) and may be referenced anywhere else by its identifier alone; a second definition is an error.
- Second phase: one Relate database holds several graphs, distinguished by named graphs, with membership recorded per element (RFC-003). Elements keep their `@id`, which
  round-trips to gram by becoming the element identifier. Also: managed multi-graph load, and merging
  graphs within one named graph.
- Parser: `tree-sitter-gram` 0.9.0 is read directly, not through `gram-codec` (ADR-007, which also ignores all comments in
  data files); tree-sitter-gram's corpus is the conformance reference. `gram-frame` (pinned `=0.1.11`, ADR-016) is the
  semantic layer that reads it: `src/read.rs` handles the input and `src/profile.rs` is the Relate profile that
  builds the load plan (stage 1, spec 007); the fixer reads gram-frame provenance through `src/fix_frame.rs`
  (stage 2, spec 008), so `tree-sitter` and `tree-sitter-gram` are dev-dependencies (the corpus and the grammar
  node-kind guard). The conformance runner reads case files through `gram-frame` too (`tests/conformance/gramread.rs`, stage 3, spec 009); its independent checks are `gram lint --strict` and the corpus run.

- **Export IDs:** modes `auto` (default), `generate`, `property`. `auto` uses `@id` if present, else a configured
  id-property if present and unique, else a sequential ID (`n0…` for nodes, `r0…` for relationships, deterministic
  order). If the id-property is missing on some elements or not unique, export errors and lists the offenders (no silent
  fallback). The property stays in the exported record. Non-symbol identifiers are quoted automatically.

- **Python package** (ADR-017, spec 010 and 011): `python/` is the `relate-gram` package for Python (`check`, `load`, `export`, `fix` over a `relate-db` connection, and `sum`, `merge`, `part` over text), tested by the same `conformance/` collection (`pytest python/tests`, both flag passes). It reads gram through the `gram-frame` wheel and its provenance (`lower_with_provenance`, pinned `==0.1.11`).

- **TypeScript package** (ADR-018, spec 012): `typescript/` is the `@relate/contrib-gram` package for Node (a contributed package, outside the primary distribution) (`check`, `load`, `export`, synchronous over a `@relate/relate` connection, and `sum`, `merge`, `part` over text; `fix` and a CLI later), tested by the same `conformance/` collection (`npm test` in `typescript/`, both flag passes). It reads gram through `@gram-data/frame` provenance (`lowerWithProvenance`, pinned `0.1.11`).

- **Demos** (`demos/`): three runnable workflows (a graph as source data in Python and Node, edit-and-review in git, a repair and CI gate), each with an `expected.txt`; `demos/run.sh` checks them and CI runs it. A change to output formats or diagnostics may change an `expected.txt`.

## Reference repos (local, read-mostly)

- `/Users/abk/Developer/neo4j-labs/cypherlite`: a local checkout of Relate (the upstream is now `relatedb/relate`). Its `AGENTS.md` and `extensions/` show the extension contract.
- `/Users/abk/Developer/relateby/pattern-rs`: `gram-codec` and related crates (not a dependency; see ADR-007).
- `/Users/abk/Developer/gram-data/tree-sitter-gram`: the grammar and its test corpus.

## Design process: RFC → ADR → implementation (with spikes)

Adapted from `/Users/abk/Developer/akollegger/graph-web/design/`. Skills live in `.agents/skills/` and are symlinked
from `.claude/skills/`.

- **RFC** (`design/rfc/RFC-NNN-*.md`, `/rfc-create`, `/rfc-review`): the WHAT and WHY, with candidate directions. No implementation detail.
- **Spike** (`design/spikes/SPIKE-NNN-*/SPIKE.md`, `/spike-create`): a time-boxed investigation of one empirical question.
- **Problem demo** (`demos/NN-<topic>/`): before an ADR about how a tool behaves, a demo whose first half runs plain shell tools against fixtures and pins in `expected.txt` what works and what fails. The ADR cites it as evidence; the implementation adds the tool's half to the same `run.sh`. The process reads RFC, problem demo, ADR, spec, implementation (design note 2026-12-28, section 6).
- **ADR** (`design/adr/ADR-NNN-*.md`, `/adr-create`, `/adr-review`): one technical decision, always with a parent RFC.
- **Notes** (`design/notes/YYYY-MM-DD-*.md`): freeform, non-binding.
- Don't hand-edit the index tables in the `design/*/README.md` files; the skills maintain them.
- Implementation runs through Spec Kit (`/speckit-specify`, `-plan`, `-tasks`, `-implement`), installed in `.specify/`. Specs
  implement accepted ADRs and name them rather than restating them; the ADR wins on conflict. Commits and PRs cite the ADR.
  The constitution is `.specify/memory/constitution.md`; every plan checks itself against it.
- Write design documents for a newcomer: name project artifacts on first use.

- **Profiles** (ADR-025, spec 020): data (what `check` and `load` accept), input (`normalize` accepts any valid
  gram and rewrites only what the data profile refuses; `src/normalize.rs`, in the Rust crate only), storage,
  and pattern (the queries of `match`, ADR-026). `fix` corrects mistakes and converts nothing else. Writers double-quote every
  plain string. The conformance kind is `normalize`.

- **What the languages share** is defined on in-memory representations, not on files, directories or a CLI.
  `sum`, `merge` and `part` in the packages are to be redesigned (`design/notes/2027-01-01-composition-in-the-packages.md`).

- **Multiline form** (ADR-021, spec 015): `src/canonical.rs` is the one writer (`--format multiline|lines`, `--lines`, on `export` and `normalize`; `check --format multiline` reports `format.drift`, and `normalize --format` clears it). The default of `export` stays the interchange form until `export --dir` ships (increment 3). `scripts/merge-scenarios/run.sh multiline` measures it (9 of 16 pairs).

- **Layout directory** (ADR-022, ADR-023 section 2.7, spec 016): `src/layout.rs` holds the pure rules (SHA-256 partition, file names, root file, identifier shape); `export --dir DIR [--files N]` writes a root file and multiline partition files (storage mode: every element needs an identifier); `check`, `load` and `normalize` read a directory as one graph, and `check` on a directory with a `root.gram` of kind `composite-property-graph` adds `layout.root`, `layout.file-name`, `layout.misplaced` and the identifier-shape codes. `scripts/merge-scenarios/run.sh layout` measures it (11 of 16 pairs); `conformance/layout-vectors.txt` carries the partition vectors.

- **Identify** (ADR-023 section 2.9, spec 017): `src/identify.rs` holds the naming rules (gate with the join rules, plan on the multiline model, assign `prefix-counter` or `property:NAME` identifiers, group by partition for a directory); `src/writer.rs` holds the writer prefix and counter state (flags, `RELATE_GRAM_WRITER`, the state file `relate-gram/writer`, the lock); `src/main.rs` `run_identify` reads, reserves the counter, then writes. The conformance kind is `identify` (capability `identify`, declared; Python and TypeScript declare it unsupported until their ports), the demo is `demos/11-identify`, and `IDENTIFY=1 scripts/merge-scenarios/writers.sh` has the writers use it.

- **Composition** (ADR-024, spec 018): `src/compose.rs` holds `sum`, `merge` and `part` over the multiline writer's model (`canonical::Document`), with no database; each input passes the join rules first. `strict.rs` holds the one-header-record rule (`file.duplicate-record`, ADR-020 section 8), and `main.rs` prints the repair commands. The conformance kinds are `sum`, `merge` and `part`, which all three languages pass (spec 019: each package has `canonical`, `layout`, `join` and `compose` modules that port the Rust ones, over text only), the demos `demos/12` and `demos/14`.

- **Match** (ADR-026, spec 021, Rust crate only): `src/matching/` searches the join of its inputs in memory
  (`pattern.rs` reads query patterns, `graph.rs` holds every definition, blanking the identifiers that
  gram-frame drops so that no relationship is lost, `mod.rs` matches and writes); the profile's pattern mode
  is `profile::build_pattern`. Tests are `tests/matching.rs` and `tests/matching_relate.rs` (the same answers
  as Cypher in Relate), and the demo is `demos/16-match-without-tools`.

## Command

`relate-gram check|load|export|normalize|fix|identify|sum|merge|part|match` (ADR-009 and ADR-010; `normalize` takes several inputs and `--strip-comments`, ADR-025; `check --join INPUT...` reads files and directories as one graph, ADR-020, spec 014, `src/strict.rs`; a repeatable `--extension NAME` on `check`, `load`, `export` and `normalize` turns on an extension, ADR-019, spec 013, experimental; `src/main.rs`; tested by `tests/cli.rs`). The fixer is `src/fix.rs`, tested by `tests/fix.rs`: when a rejection rule or error code is added or changed, decide whether it has a fix (ADR-010 section 4). User docs are in
`docs/`: `quickstart.md` and `supported-gram.md`. When a rejection rule or a diagnostic code changes, update the
table in `docs/supported-gram.md`.

## Build and test

- `scripts/dev-setup.sh` builds all three languages locally: the Rust crate, the Python package into `.venv` (with pytest) and the TypeScript package, plus the Node demo's dependencies. After it, `demos/run.sh` uses `.venv` by itself and the Python tests run with `.venv/bin/pytest python/tests`.
- `git submodule update --init external/tree-sitter-gram` fetches the grammar corpus (needed by `tests/corpus.rs`).
- `cargo test` runs the unit, contract, position, round-trip, corpus and conformance tests. A test target in a folder needs
  `main.rs` (`tests/contract/`, `tests/positions/`, `tests/roundtrip/`); add a `mod` line when adding a test file.
- The conformance collection (ADR-015, spec 006) is `conformance/`: `reject`, `load`, `export` and `fix` cases, read by
  `tests/conformance.rs` (the 16-bit flag is gone in Relate 1.7, so the crate runs one pass; the Python and TypeScript packages still run both against older Relate); `tests/conformance_checks.rs` checks the
  collection itself and needs the `gram` tool (`cargo install gram-data --locked --version 0.9.0`) and the `gram-frame`
  tool (`cargo install gram-frame-cli --locked --version 0.1.11`, the library's pin), and `CONFORMANCE_REQUIRE_LINT=1` to
  fail without them. A new rejection, load, export or fix example is a case, not a fixture;
  `conformance/README.md` has the form and the list of tests that stay in Rust.
- `cargo test --release --test perf -- --ignored --nocapture` checks SC-006; `cargo bench --bench load_export` prints timings.
- `scripts/check-public-api.sh` checks that only Relate's public items are used (Constitution V).
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` must pass before merge.
- Work from `specs/001-phase1-load-export/tasks.md`; tick tasks off as they are done, and cite the ADR in commit messages.
