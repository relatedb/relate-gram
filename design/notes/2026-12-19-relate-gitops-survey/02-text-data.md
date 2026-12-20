# Survey track 2: data kept as plain text in git, especially for agents

Researched 2026-12-19. Every non-obvious claim has a URL. "Unverified" means I could not confirm it from a primary
source. Rubric scores follow the brief: 3 = plain git and standard tools; 2 = needs optional tooling or a convention;
1 = partly; 0 = no, or only by giving up hand editing.

Systems covered:

1. Beads (`bd`): classic JSONL-in-git, then Dolt. Two descendants are included because they are direct reactions to
   Beads' JSONL problems: `tbd` (a Markdown file per issue) and `beads_rust` (frozen on classic JSONL).
2. Simon Willison's `sqlite-diffable`, git scraping and `git-history`.
3. JSON Lines / NDJSON in git generally, with git's merge-driver mechanics.
4. Canonical RDF in git: sorted N-Triples, RDFC-1.0, canonical Turtle, and Quit Store.
5. OBO ontologies maintained with ROBOT and the Ontology Development Kit (ODK).
6. CSV in git: Frictionless Data Package / Table Schema, and `daff`.

---

## 1. Beads (`bd`) and its descendants

### What it is

Beads is Steve Yegge's issue tracker for coding agents, announced in late 2025 and used as the substrate of his
multi-agent orchestrator Gas Town (January 2026) ([DoltHub, 2026-04-02](https://www.dolthub.com/blog/2026-04-02-restoring-beads-classic/)).
It began as a local SQLite cache with `.beads/issues.jsonl` committed to git as the source of truth
([README v0.24.3](https://pkg.go.dev/github.com/steveyegge/beads@v0.24.3)). In early February 2026 it moved to Dolt
only, because the SQLite-to-JSONL-in-git sync proved "too fragile to be workable" once many agents shared one store
([DoltHub, 2026-03-13](https://www.dolthub.com/blog/2026-03-13-multi-agent-persistence/)). Today Dolt is the database
(embedded by default, or `--server` for concurrent writers). `issues.jsonl` is only an export, and the README says it
is "not the source of truth or a backup" ([README, main](https://raw.githubusercontent.com/steveyegge/beads/main/README.md)).
Beads is the clearest data point in this survey: an agent-first system that started with "text in git is the truth"
and gave up on it for merges.

### Layout

- **Classic:** one file, `.beads/issues.jsonl`, with one issue per line. The line-per-issue part is confirmed by the
  `beads_rust` FAQ ([beads_rust](https://docs.rs/crate/beads_rust/0.5.12)). I could not find a documented sort order
  (unverified). SQLite was the working copy: writes were flushed to JSONL after a 5-second debounce, and a newer JSONL
  (for example after `git pull`) was imported on the next command
  ([v0.24.3](https://pkg.go.dev/github.com/steveyegge/beads@v0.24.3)).
- **Current:** Dolt data lives in `.beads/embeddeddolt/` or `.beads/dolt/` and syncs through `refs/dolt/data` on the
  git remote. The JSONL is an export for viewers and interchange
  ([README](https://raw.githubusercontent.com/steveyegge/beads/main/README.md)).

### Identity

- Beads moved from sequential numbers to hash IDs (`bd-a1b2`) so that concurrent creation needs no coordination. The
  hash is of random data (the README says "hash of random UUID"), and the length adapts to database size: 4 characters
  up to 500 issues, 5 up to 1,500, 6 up to 10,000. A collision extends the hash to 7 or 8 characters rather than
  renumbering ([v0.24.3](https://pkg.go.dev/github.com/steveyegge/beads@v0.24.3)).
- Children get hierarchical IDs (`bd-a3f8.1.1`).
- A project prefix is part of the ID. `beads_rust` lets the prefix vary per issue, rewrites it on import with
  `--rename-prefix` (keeping the old ID in `external_ref`), and maps prefixes to other workspaces in `routes.jsonl`
  ([beads_rust](https://docs.rs/crate/beads_rust/0.5.12)).

### Merge

- **Classic:** `bd init` installed a custom git merge driver (`bd merge %A %O %A %B`, `merge=beads` in
  `.gitattributes`) ([v0.24.3](https://pkg.go.dev/github.com/steveyegge/beads@v0.24.3)). Secondary sources say it
  merged non-conflicting changes and used the latest timestamp for edits to the same issue. That is last-writer-wins by
  record, not a field-level three-way merge (unverified against source). Some users instead set `merge=union` on the
  JSONL and relied on `bd import` upserting by ID
  ([example .gitattributes](https://docs.rs/crate/dirge-agent/0.6.0/source/.gitattributes)).
- **Why it failed:** the `tbd` design spec lists Beads' pain points. One is a "4-location data sync" (SQLite, local
  JSONL, sync branch, main branch). Another is "Single file creates conflicts on parallel issue creation"
  ([tbd design spec](https://cdn.jsdelivr.net/npm/tbd-git@0.1.7/dist/docs/tbd-design.md)). DoltHub adds that SQLite
  gave "last write wins" under concurrent processes
  ([DoltHub](https://www.dolthub.com/blog/2026-03-13-multi-agent-persistence/)).
- **Current:** Dolt does a cell-level three-way merge. Edits to the same field conflict, and you resolve them with
  `bd dolt conflicts resolve --ours/--theirs` (secondary source, unverified against the docs).

### Workflow

- Agents call the `bd` CLI and never edit the files.
- The JSONL file was written by the tool and read back by import, so hand edits were possible but went through a
  round trip.
- After the Dolt move, a lighter mode had to be restored for solo users ("Beads Classic", now embedded Dolt). The
  Dolt-only switch "added friction for solo Beads users"
  ([DoltHub](https://www.dolthub.com/blog/2026-04-02-restoring-beads-classic/)).
- Upgrade notes warn that an issue export cannot restore the database
  ([README](https://raw.githubusercontent.com/steveyegge/beads/main/README.md)). The text file is no longer
  authoritative.

### Composition

- `--contributor` mode routes planning issues to a separate repository.
- `--stealth` keeps Beads out of the main repository
  ([README](https://raw.githubusercontent.com/steveyegge/beads/main/README.md)).
- Prefix routes (`beads_rust`) let several workspaces be addressed together.
- None of these is a file-level union of datasets.

### Two descendants, both reactions to JSONL merge pain

- **`tbd` (Joshua Levy, January 2026):**
  - It keeps one Markdown+YAML file per issue on a dedicated `tbd-sync` branch, in a hidden worktree, "with no
    required daemon or database" ([tbd](https://github.com/jlevy/tbd)).
  - Internal IDs are type-prefixed ULIDs (`is-01hx…`). Users see short IDs (`proj-a7k2`, 4 random base36 characters),
    and an immutable mapping lives in `ids.yml` ([tbd design spec](https://cdn.jsdelivr.net/npm/tbd-git@0.1.7/dist/docs/tbd-design.md)).
    A later PR stores each short-ID mapping in its own file, so concurrent allocations touch different files
    ([tbd PR #2](https://github.com/jlevy/tbd/pull/2)).
  - Push rejection detects conflicts. The merge is field-level: scalars are last-writer-wins, labels are unioned,
    dependencies merge by target ID, and the oldest `created_at` wins. Losing values go to an "attic" so nothing is
    silently lost ([tbd design spec](https://cdn.jsdelivr.net/npm/tbd-git@0.1.7/dist/docs/tbd-design.md)).
- **`beads_rust` (`br`):**
  - It freezes the classic design: SQLite plus JSONL, and it never runs git itself.
  - Text conflicts are resolved by hand, then `br sync --import-only`.
  - If git merges cleanly but both the database and the JSONL changed, `br sync --merge` does a three-way merge
    against a saved base, `.beads/beads.base.jsonl`. When the same issue changed on both sides it stops and asks for a
    policy (`--force-db`, `--force-jsonl`, `--force` for the newer timestamp)
    ([beads_rust](https://docs.rs/crate/beads_rust/0.5.12)).

### Rubric

Scores are for classic JSONL Beads. Current Dolt Beads scores 0 on R4–R8, because its files are private storage.

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 1 | Parallel creation appended to the same file region and conflicted; the custom driver helped only where installed. |
| R2 Silent damage | 1 | Timestamp last-writer-wins and union merges can drop edits or leave dangling dependencies without warning. |
| R3 Conflict legibility | 2 | One issue per line makes a conflict name the issue, but the whole issue line conflicts, not the field. |
| R4 Line tools | 3 | One JSON object per line: `grep` and `jq` give whole records. |
| R5 Composition | 2 | `cat` of two files is valid JSONL; duplicate IDs are resolved only by import's upsert. |
| R6 Division | 3 | Any line split gives valid JSONL. |
| R7 Diff locality | 1 | A one-field change rewrites the whole issue line, which can be long. |
| R8 Canonical stability | ? | Export order and key order are not documented. |
| R9 Concurrent identity | 3 | Random hash IDs with adaptive length; no coordination needed. |
| R10 Parallel agents | 0 | The 4-location sync broke under many agents, which forced the move to Dolt. |
| R11 Query from files | 2 | Queries go through the SQLite cache that is rebuilt from the JSONL. |
| R12 Fidelity | 2 | JSON types only; dates are strings. |
| R13 Size in git | 2 | Fine at issue-tracker scale (thousands of issues); untested at 100k. |

### Copy or avoid

- **Copy:** random hash IDs with adaptive length and extend-on-collision. Also a saved merge base so the tool can do
  a real three-way merge (the `beads_rust` `base.jsonl`).
- **Copy (from tbd):** field-level merge rules by property kind, and an attic for losing values, so nothing is
  silently dropped.
- **Avoid:** two sources of truth kept in sync by debounce and hooks, which was the root cause of fragility. Avoid one
  append-only file shared by every writer. Avoid timestamp last-writer-wins without keeping the losing value.
- **The strategic lesson:** when merges were not good enough, Beads gave up hand-editable files rather than improve
  the text merge. Relate wants the opposite outcome, so it has to solve the merge problem Beads walked away from.

---

## 2. sqlite-diffable, git scraping and git-history (Simon Willison)

### What it is

- **`sqlite-diffable`** dumps a SQLite database into a directory meant for version control, and loads it back
  ([repo](https://github.com/simonw/sqlite-diffable)). Willison has used it to keep a git backup of his blog's database
  ([HN comment](https://news.ycombinator.com/item?id=38110286)).
- **Git scraping** is a related technique: a scheduled job fetches data, pretty-prints it, and commits only when it
  changed, so git history records how the data evolves
  ([post, 2020](https://simonwillison.net/2020/Oct/9/git-scraping/)).
- **`git-history`** turns such a history into SQLite tables of item versions
  ([repo](https://github.com/simonw/git-history)).

### Layout

- `sqlite-diffable` writes two files per table: `table.metadata.json` (name, columns, `CREATE TABLE` SQL) and
  `table.ndjson`, with one row per line stored as a JSON array in column order
  ([repo](https://github.com/simonw/sqlite-diffable)).
- **The dump is not sorted.** The source iterates `conn[table].rows` with no `ORDER BY`, and the table list comes from
  a Python `set` ([cli.py](https://raw.githubusercontent.com/simonw/sqlite-diffable/main/sqlite_diffable/cli.py)). In
  practice rows come out in rowid order. That is stable for append-mostly data but not canonical.
- Git scraping pretty-prints JSON with `jq .` "for diff readability"
  ([post](https://simonwillison.net/2020/Oct/9/git-scraping/)).

### Identity

- `sqlite-diffable` has none beyond the table's own keys.
- `git-history` needs `--id` columns and stores a hash of their values as `_item_id`. That is how it follows one
  record across commits ([git-history](https://github.com/simonw/git-history)).

### Merge

- None. These tools are for one writer: a backup or a scraper. The SQLite `.dump` textconv trick is related; it gives
  readable diffs of a binary database but cannot merge, since textconv is one-way
  ([post, 2023](https://www.simonwillison.net/2023/Nov/1/tracking-sqlite-database-changes-in-git),
  [gitattributes](https://git-scm.com/docs/gitattributes)).

### Workflow

- A tool writes the files and a tool reads them.
- Git is a history log, not a collaboration medium.
- `git-history` is the instructive part. It reconstructs per-record, per-column change history from line-oriented
  snapshots and records which columns changed in an `item_changed` table.

### Composition

- One file per table gives coarse composition.
- `load` refuses existing tables unless `--replace` is given, so there is no union of datasets
  ([repo](https://github.com/simonw/sqlite-diffable)).

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 1 | Rowid order puts all inserts at the end, so parallel inserts conflict. |
| R2 Silent damage | 1 | No validation on load beyond SQLite constraints. |
| R3 Conflict legibility | 2 | A conflict is one row-line, but the row is a positional array with no column names. |
| R4 Line tools | 2 | Whole rows per line, but positional arrays need the metadata file to read. |
| R5 Composition | 1 | `cat` of two `.ndjson` files is valid, but the tool cannot load a union. |
| R6 Division | 3 | Any line split gives valid rows. |
| R7 Diff locality | 2 | One row-line per change. Rows are short, so this is better than wide JSON objects. |
| R8 Canonical stability | 1 | Row order depends on storage order; key and table order are not canonical. |
| R9 Concurrent identity | 0 | Not addressed; integer rowids collide across branches. |
| R10 Parallel agents | 0 | Single-writer design. |
| R11 Query from files | 2 | `load` into SQLite, which is fast at 100k rows. |
| R12 Fidelity | 1 | Only JSON types; blobs fall back to `repr()` and do not round-trip ([cli.py](https://raw.githubusercontent.com/simonw/sqlite-diffable/main/sqlite_diffable/cli.py)). |
| R13 Size in git | 3 | Compact line rows delta-compress well. |

### Copy or avoid

- **Copy:** a schema/metadata file beside the data. History tooling (`git-history`) that rebuilds per-record change
  logs from line files; Relate could offer the same for gram.
- **Avoid:** relying on storage order instead of a declared canonical order. Positional arrays, which are compact but
  defeat grep-and-read. Lossy fallbacks such as `repr()`.

---

## 3. JSON Lines / NDJSON datasets in git generally, and git's merge machinery

### What it is

JSON Lines is one JSON value per line. It is the most common "line-per-record" text format for datasets and agent
logs. This section collects the git mechanics that decide how such files merge, because they apply to gram too.

### Layout

- Line-per-record makes `grep`, `head`, `tail`, `split` and `cat` whole-record safe by construction.
- The diff-locality cost is that a record with many fields is one long line, so any field change shows as a
  whole-record change.
- Pretty-printing (git scraping style) gets field-level diffs back, but at the cost of line tools.

### Identity

- No convention. Datasets use whatever key the data has.
- `daff` and `git-history` both need the key to be given explicitly (`--id`).

### Merge

- **Line merge:** git merges text by line hunks. Two branches that touch the same or adjacent lines conflict.
  Appending at the end of one shared file is the textbook case: two appends always collide. The OBO and Beads/tbd
  reports below confirm it in practice.
- **`merge=union`:** the built-in driver "take[s] lines from both versions, instead of leaving conflict markers. This
  tends to leave the added lines in the resulting file in random order and the user should verify the result"
  ([gitattributes](https://git-scm.com/docs/gitattributes)). For a set of records keyed by ID it is a cheap way to make
  additions merge. It is unsafe for edits: both versions of an edited line survive, which leaves a duplicate ID.
- **Custom drivers:** `.gitattributes` names the driver, but the command is defined in `.git/config` or `~/.gitconfig`
  (`merge.<name>.driver = cmd %O %A %B %L %P`). It exits 0 for a clean merge and non-zero for a conflict
  ([gitattributes](https://git-scm.com/docs/gitattributes)). **A repository cannot turn its own merge driver on for
  every clone.** Each clone must opt in, so a driver is by nature an "optional upgrade". Without it, plain git line
  merge is the baseline every user gets.
- **`textconv`:** gives readable diffs only. It is one-way and is not used for merging
  ([gitattributes](https://git-scm.com/docs/gitattributes)).

### Workflow

- Usually machine-written. Hand edits are feasible for short records.

### Composition

- `cat a.jsonl b.jsonl` is valid JSONL, so composition is the format's strongest property.
- Uniqueness of IDs is not checked by the format.

### Rubric

For the generic pattern: one JSON object per line, sorted by a random ID, with an optional union or custom driver.

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 2 | Sorted random IDs scatter inserts; edits to different fields of one record still conflict. `merge=union` fixes additions only. |
| R2 Silent damage | 1 | Union or line merge can leave duplicate IDs or dangling references with no warning. |
| R3 Conflict legibility | 2 | A conflict is the record's line, but the reader must find the changed field in a long line. |
| R4 Line tools | 3 | Whole records per line. |
| R5 Composition | 3 | `cat` works; duplicates need a checker. |
| R6 Division | 3 | `split -l` works. |
| R7 Diff locality | 1 | A field change shows as a whole-record line change. |
| R8 Canonical stability | 2 | Only if the writer sorts keys and records; the format does not require it. |
| R9 Concurrent identity | 2 | Only with a random-ID convention. |
| R10 Parallel agents | 2 | Per-agent files plus `cat` scale well; a single shared file does not. |
| R11 Query from files | 2 | Needs a loader such as DuckDB or `jq`; no native index. |
| R12 Fidelity | 1 | JSON has no date, time or typed-number distinctions. |
| R13 Size in git | 3 | Text delta-compresses well. |

### Copy or avoid

- **Copy:** whole record per line as the unit, so line tools stay correct. Random-ID sort order to scatter
  insertions.
- **Know the limit:** a driver must be per-clone opt-in. Design the format so that plain line merge is already good,
  and make the driver add only semantic checks.
- **Avoid:** relying on `merge=union` for anything but pure additions.

---

## 4. Canonical RDF in git: sorted N-Triples, RDFC-1.0, canonical Turtle, Quit Store

### What it is

RDF is a graph of triples, which makes it the closest analogue to Relate in this track. Three things come up when
RDF is kept in git:

- **Line formats:** N-Triples and N-Quads are one-statement-per-line. Teams sort them with `LC_ALL=C sort -u`.
- **Canonicalization:** RDF Dataset Canonicalization (RDFC-1.0) is a W3C Recommendation of 21 May 2024
  ([RDFC-1.0](https://www.w3.org/TR/rdf-canon/)).
- **Canonical Turtle formatters:** for human-edited files.

Quit Store ("Quads in Git", AKSW Leipzig) is a research system built on this foundation, with RDF-specific merge
strategies ([QuitStore](https://github.com/AKSW/QuitStore),
[Arndt et al. 2018](https://arxiv.org/abs/1805.03721v3)).

### Layout

- **Sorted N-Triples:** one triple per line with fully written IRIs, sorted by code point. This is perfectly
  line-tool friendly, but a node is spread over many lines, one per property.
- **Quit Store:** one sorted, deduplicated `<graph>.nt` file per named graph, plus a `<graph>.nt.graph` file that holds
  the graph IRI ([QuitStore](https://github.com/AKSW/QuitStore)). Earlier versions used canonicalized N-Quads.
- **RDFC-1.0** outputs canonical N-Quads sorted by code point, with blank nodes relabeled `_:c14n0…`. Two datasets
  give the same output if and only if they are isomorphic
  ([RDFC-1.0](https://www.w3.org/TR/rdf-canon/)).
- **Canonical Turtle:** for files people edit, deterministic pretty-printers exist:
  - `turtle-formatter` (Java, Jena) ([repo](https://github.com/atextor/turtle-formatter))
  - `otsrdflib` (an ordered Turtle serializer for rdflib) ([PyPI](https://pypi.org/project/otsrdflib/0.3.1))
  - `flatttl` (flattened, sorted Turtle) ([repo](https://github.com/rybesh/flatttl))
  - `prttl`, "optimized for diff minimization" ([docs.rs](https://docs.rs/crate/prttl/latest))
  - EDM Council's `rdf-toolkit`, the reference serializer for the FIBO ontologies, which a pre-commit hook re-runs on
    changed files ([repo](https://www.github.com/edmcouncil/rdf-toolkit))

### Identity

- IRIs are global, so two branches that mean the same node write the same IRI. Concurrent creation is safe only if
  IRI minting is coordinated or random.
- **Blank nodes** (anonymous nodes) are the weak spot:
  - Their labels are local to one file.
  - Re-serializing renames them.
  - Canonical labeling is graph isomorphism, which is believed hard in the worst case. RDFC-1.0 requires
    implementations to set work limits against "poison" datasets ([RDFC-1.0](https://www.w3.org/TR/rdf-canon/)).
  - A small edit near a blank node can relabel many `c14n` IDs and cause a large diff (my inference from how the
    algorithm works).
- This lines up with gram's anonymous elements: an element without an ID has no stable name.

### Merge

- **Sorted N-Triples with plain git:** the file is a set of statements, so insertions in different places merge
  cleanly. Editing a property value is a delete-line plus add-line, and two edits to the same property conflict as
  adjacent lines. Union merge is semantically correct for pure additions, because RDF is set-based.
- **Quit Store:** merges are "guarded by specific merge strategies for RDF data"
  ([Arndt et al.](https://arxiv.org/abs/1805.03721v3)). A 2026 paper describes Quit Store's "Context Merge" as
  flagging conflicts by node overlap and handing them to a human
  ([Brown, arXiv:2611.34870](https://arxiv.org/abs/2611.34870)). Earlier secondary sources list Union, All Ours, All
  Theirs and a three-way merge on "atomic graphs" (the parts that blank nodes tie together) (unverified against the
  primary paper).
- **Shape-aware three-way merge (November 2026):** this is the most directly relevant recent result
  ([arXiv:2611.34870](https://arxiv.org/abs/2611.34870)).
  - The schema decides what is a conflict. Canonical triples are combined by set operations.
  - A "slot" (subject and predicate) conflicts only when a SHACL shape bounds its cardinality and the two sides'
    changes do not both fit. Unbounded predicates are unioned, and the result is validated against the same shapes.
  - In the author's evaluation in a multi-agent store, it found the same 33 real conflicts as a Context-Merge baseline
    but asked far fewer questions (the baseline asked 845, counted per slot), with no lost triples.
  - Its stated limitation: different names for the same entity are not detected.
  - This is one author's single-deployment result and should be treated as such.

### Workflow

- RDF tools write canonical forms. People hand-edit Turtle, then a formatter or pre-commit hook re-canonicalizes it.
- Quit Store exposes SPARQL over the git working tree and commits each update.

### Composition

- RDF's strongest point: merging two graphs is set union, and N-Triples `cat` plus `sort -u` is a valid union.
  Quit Store's one-file-per-named-graph makes named graphs the unit of composition, which is the direction Relate's
  roadmap takes.
- Blank nodes must be kept apart when merging (standard RDF semantics).

### Rubric

For sorted N-Triples/N-Quads in plain git, plus a Quit-Store-style merge where noted.

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 2 | Triple-per-line scatters edits; adjacent sorted lines of one subject can still collide. |
| R2 Silent damage | 1 | Set union never creates invalid RDF, but it silently produces two values for a single-valued property (the problem shape-aware merge fixes). |
| R3 Conflict legibility | 3 | A conflicting line names subject, predicate and object. |
| R4 Line tools | 2 | Each line is a whole triple, but a whole node needs `grep '^<iri>'` across lines. |
| R5 Composition | 3 | `cat \| sort -u` is a valid union. |
| R6 Division | 3 | Any split is valid N-Triples (only blank nodes span lines). |
| R7 Diff locality | 3 | A one-property change is a one-line diff. |
| R8 Canonical stability | 3 | Code-point sort, or RDFC-1.0 with blank nodes. |
| R9 Concurrent identity | 2 | IRIs work by convention; blank nodes do not survive. |
| R10 Parallel agents | 2 | Per-graph files compose; semantic merge needs tooling. |
| R11 Query from files | 2 | Needs a load into a store (Quit Store does this). |
| R12 Fidelity | 3 | Typed literals (`xsd:date` and others) round-trip exactly. |
| R13 Size in git | 2 | Full IRIs on every line make files several times larger than the data; they compress well. |

### Copy or avoid

- **Copy:**
  - Canonical, code-point-sorted output so unchanged data re-serializes byte-identically.
  - One file per named graph.
  - Treating the dataset as a *set* of statements, so union is the default merge and is correct for additions.
  - The finding that **schema (cardinality) should decide what counts as a conflict**. Relate's roadmap puts
    constraints in named graphs, which could feed a merge driver.
- **Avoid:** anonymous elements in versioned data. Blank nodes are RDF's long-standing pain for diff, canonical form
  and merge. Gram's anonymous nodes and relationships would cause the same trouble; IDs should be required, or
  generated deterministically, for versioned files.
- **Trade-off:** triple-per-line is ideal for diffs and merges but poor for reading a node as a whole.
  Node-per-stanza (Turtle) reads well but merges worse. Gram faces the same choice.

---

## 5. OBO ontologies with ROBOT and the Ontology Development Kit (ODK)

### What it is

The OBO Foundry ontologies (Gene Ontology, Uberon, Cell Ontology, the Human Phenotype Ontology, Mondo) are some of the
longest-running cases of a large graph that many hands edit in git. They use pull requests, CI and parallel branches,
and now AI agents too.

- **ROBOT** is the OWL API-based command-line tool for ontology workflows
  ([ROBOT paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC6664714)).
- **The ODK** packages ROBOT, Makefiles and conventions in Docker
  ([ODK project schema](https://incatools.github.io/ontology-development-kit/project-schema)).

### Layout

- **One edit file:** editors change a single source file, `src/ontology/<ont>-edit.owl` or `.obo`. Releases are
  generated from it. The only hand-edited files are the edit file and ROBOT template TSVs
  ([ODK editors workflow](https://berkeleybop.org/artificial-intelligence-ontology/odk-workflows/EditorsWorkflow/)).
- **Edit format:** ODK's `edit_format` is `owl` or `obo`, default `owl`; imports default to `ofn` (OWL Functional
  Syntax) ([project schema](https://incatools.github.io/ontology-development-kit/project-schema)). That `owl` edit files
  are in practice Functional Syntax is my understanding (unverified).
- **Sorting:** the OWL API's Functional Syntax output is sorted throughout, which "makes a large difference" for
  version control ([public-owl-dev, 2015](https://lists.w3.org/Archives/Public/public-owl-dev/2015JanMar/0066.html)). A
  ROBOT issue shows that OWL/XML output was not fully canonical until round-tripped through Functional Syntax
  ([robot #1090](https://www.github.com/ontodev/robot/issues/1090)).
- **OBO format:** a stanza per term, with `id:` first. Tag order is only informative, and a 2023 proposal would make it
  normative ([oboformat](https://owlcollab.github.io/oboformat/doc/GO.format.obo-1_4.html)). Terms are ordered by ID
  in the file ([Cell Ontology guide](https://obophenotype.github.io/cell-ontology/resolving_merge_conflicts)).
- **Normalization:** `make normalize_src` (or `normalize_obo_src`) re-serializes the edit file to canonical form
  ([Cell Ontology guide](https://obophenotype.github.io/cell-ontology/resolving_merge_conflicts)). This is needed
  because Protégé, the GUI editor, writes the whole file, and the diff problem has been raised since at least 2014
  ([W3C OWLED](https://www.w3.org/community/owled/2014/04/02/diffing-owl-files-with-version-control-systems/)).

### Identity

The **ID-range allocation** scheme is the most directly reusable idea in this track.

- IDs are sequential numbers (`CL:0000001`, `UBERON:0001234`).
- An ODK-generated `<ont>-idranges.owl` gives each editor a range of numbers, and Protégé 5.6 picks the user's range
  automatically ([OBO Academy](https://oboacademy.github.io/obook/howto/idrange),
  [ODK setup](https://ontology-development-kit.readthedocs.io/en/latest/InitialSetup.html)).
- Uberon has a **temporary range** (`UBERON:99NNNNN`) for "AI agents and occasional external contributors". Those IDs
  are rewritten to definitive IDs from an "Automation" range by `make allocate-definitive-ids`, or by a CI workflow,
  as late as possible before or at merge ([Uberon ID management](https://obophenotype.github.io/uberon/id-management)).
  This is a two-phase identity: provisional names on branches, then final names at integration.
- Terms are never renamed. Obsolete terms stay, marked obsolete, with replacement pointers (standard OBO practice;
  not re-verified here).

### Merge

- Plain git line merge, followed by re-normalization.
- The Cell Ontology guide says conflicts are usually "due to addition of new terms to the same point in the file":
  because terms are sorted by ID, two branches that add terms with no ID between them collide. The fix is usually
  "Accept Both Changes", then re-normalize. Real conflicts are rare (two PRs on the same term) and go to an editor
  ([Cell Ontology guide](https://obophenotype.github.io/cell-ontology/resolving_merge_conflicts)).
- Note the interaction: per-editor ID ranges plus sort-by-ID put each editor's additions in their *own* part of the
  file. This reduces collisions between editors but makes one editor's parallel branches collide.

### Workflow

- People edit in Protégé (a tool), or by hand or with ROBOT templates (TSV).
- CI runs ROBOT reports and reasoner checks on every PR.
- `robot diff` gives a semantic diff.

### Composition

- An imports system: modules extracted from other ontologies (`imports/*.owl`, Functional Syntax by default) and
  components. A release is assembled with `robot merge`.
- Composition is a build step, not file concatenation.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 1 | Adjacent-ID additions conflict routinely; per-editor ranges help between editors only. |
| R2 Silent damage | 2 | CI reasoning and ROBOT report catch most bad merges, but only with the tooling. |
| R3 Conflict legibility | 2 | A conflict is within a term's axioms or stanza; easy for trivial cases. |
| R4 Line tools | 1 | OBO stanzas span lines; Functional Syntax spreads a term over many axiom lines. `grep` works for IDs, not records. |
| R5 Composition | 1 | Needs `robot merge`; concatenating OWL files is not valid OWL. |
| R6 Division | 1 | Splitting needs `robot extract`. |
| R7 Diff locality | 2 | After normalization, one axiom change is one line. |
| R8 Canonical stability | 2 | Only after `normalize_src`; Protégé output alone is not canonical. |
| R9 Concurrent identity | 2 | ID ranges plus a temporary-then-definitive scheme work by convention and CI. |
| R10 Parallel agents | 1 | Branch-per-PR with a merge queue; agents get only the temporary range. |
| R11 Query from files | 1 | Load into the OWL API or ROBOT; files are not queried directly. |
| R12 Fidelity | 3 | Typed annotations round-trip within OWL. |
| R13 Size in git | 2 | Large edit files (Uberon, GO) are workable but slow in GUI tools. |

### Copy or avoid

- **Copy:**
  - A `normalize` command, and a re-normalize step after any hand resolution.
  - A CI check that the file is in canonical form.
  - **Provisional IDs that are rewritten to final IDs at merge**, which now names AI agents explicitly.
  - Per-writer ID ranges as an alternative to random IDs.
- **Avoid:**
  - Sorting by a sequential ID, which makes concurrent additions land at the same point. Sorting by a random or
    hashed ID scatters them.
  - A GUI editor that rewrites the whole file.
  - A single edit file for a large graph.

---

## 6. CSV in git: Frictionless Data Package / Table Schema, and daff

### What it is

CSV is the classic "spreadsheet-sized" text format, which is the scale this design targets.

- **Frictionless Data Package (v2 current)** puts a `datapackage.json` descriptor next to the CSV files. Its Table
  Schema declares field types, constraints, `primaryKey`, `uniqueKeys` and `foreignKeys`
  ([Table Schema](https://datapackage.org/standard/table-schema/)).
- **`daff`** (Paul Fitzpatrick) diffs, patches and three-way merges tables, and can install itself as git's diff and
  merge handler for CSV (`daff git csv`) ([daff](https://github.com/paulfitz/daff)).

### Layout

- One file per table, one row per line (unless a field contains a newline), and a header line.
- Row order is not defined by the format. `daff` treats CSV as ordered by default and JSON as unordered
  ([daff](https://github.com/paulfitz/daff)).
- The usual convention is to sort by the primary key (a convention, not a standard).

### Identity

- Table Schema `primaryKey`. Foreign keys give relationships between tables, so a property graph maps naturally to a
  node table and an edge table with foreign keys.
- `daff --id` names the key, which can span several columns ([daff](https://github.com/paulfitz/daff)).

### Merge

- **Plain git:** line merge works for rows. Any **column** change (adding a column, reordering) rewrites every line
  and conflicts with everything. That is CSV's characteristic false-conflict mode.
- **`daff`:** a three-way merge by row and column. Edits to different cells of one row merge cleanly. The "highlighter"
  diff format shows `+++`, `---` and `->` per cell ([daff](https://github.com/paulfitz/daff)).
- No integrity check across tables (foreign keys) at merge time in either tool, as far as I could find (unverified).

### Workflow

- Spreadsheets, scripts and hand edits all write CSV. It is the most "ordinary tools" format there is.
- The Frictionless validator checks the schema in CI.

### Composition

- Concatenating CSVs with the same header is valid after dropping the second header.
- A data package composes resources by listing them.

### Rubric

For CSV with a primary key, sorted, with `daff` as the optional driver.

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 2 | Different rows merge in plain git; different cells of one row only with `daff`; column changes conflict everywhere. |
| R2 Silent damage | 1 | Clean merges can break foreign keys or duplicate keys; a validator is needed. |
| R3 Conflict legibility | 2 | Plain git shows a row; `daff` shows the cell. |
| R4 Line tools | 2 | Whole rows per line unless fields contain newlines; `cut` needs column positions. |
| R5 Composition | 2 | `cat` needs header handling; the descriptor lists resources. |
| R6 Division | 2 | `split` loses the header. |
| R7 Diff locality | 2 | One row-line per change; plain diffs do not say which column. |
| R8 Canonical stability | 2 | Only with a sort-and-quote convention. |
| R9 Concurrent identity | 1 | Keys are whatever the data uses; often sequential. |
| R10 Parallel agents | 2 | A file per table; `daff` merges per cell. |
| R11 Query from files | 3 | DuckDB and SQLite read CSV directly and fast at 100k rows. |
| R12 Fidelity | 2 | Types come only from Table Schema; nulls and lists are awkward. |
| R13 Size in git | 3 | The most compact text form here. |

### Copy or avoid

- **Copy:**
  - A schema descriptor beside the data with declared keys and foreign keys, checked in CI.
  - Per-cell three-way merge as the model for a gram merge driver: per-property merge keyed by element ID.
  - `daff`'s highlighter diff as a model for a gram semantic diff.
- **Avoid:** wide-schema-in-every-line formats where adding a field rewrites everything. Gram's per-element property
  maps avoid this already: adding a property touches only the elements that have it.

---

## Cross-system lessons

1. **Plain line merge is the baseline everyone gets. A merge driver cannot be turned on from the repository.**
   `.gitattributes` can name a driver, but the command is in each clone's git config
   ([gitattributes](https://git-scm.com/docs/gitattributes)). The format must merge well with plain git; drivers
   should only add semantic checks and per-property merging.
2. **Sort order decides where concurrent additions collide.**
   - OBO sorts by sequential ID, so additions collide at the same point
     ([Cell Ontology](https://obophenotype.github.io/cell-ontology/resolving_merge_conflicts)).
   - Beads' single JSONL had the same problem ([tbd spec](https://cdn.jsdelivr.net/npm/tbd-git@0.1.7/dist/docs/tbd-design.md)).
   - Sorting by a random or hashed ID scatters insertions so that independent additions rarely touch adjacent lines.
3. **Identity must be minted without coordination, or provisionally.** Three working models:
   - random hash IDs with adaptive length and extend-on-collision (Beads)
   - ULID internal IDs plus short display IDs (tbd)
   - per-writer ranges plus temporary IDs rewritten at merge, explicitly for AI agents (Uberon)

   Anonymous elements (RDF blank nodes) are the persistent pain for canonical form, diff and merge. Gram's anonymous
   elements will be too.
4. **One record per line versus one property per line is the central layout trade-off.**
   - Record-per-line (JSONL, CSV, Beads) keeps `grep`, `split` and `cat` whole-record correct but makes every field
     edit a whole-record conflict.
   - Statement-per-line (sorted N-Triples) gives one-line diffs and property-level merges with plain git, but a node is
     spread over many lines.
   - Gram could look for a middle ground, such as a record header line with long properties wrapped onto their own
     lines. Phase 4 should measure it.
5. **Union is the right default for set-shaped data; the schema should define real conflicts.**
   - RDF's set semantics make `cat | sort -u` a valid merge.
   - The November 2026 shape-aware merge result is that a conflict exists only where a cardinality constraint is
     violated, which cut human questions sharply in one multi-agent deployment
     ([arXiv:2611.34870](https://arxiv.org/abs/2611.34870)).
   - `merge=union` is safe only for pure additions; edits leave duplicate IDs.
6. **Silent damage is the dominant risk and needs a validator.** Every system here can merge cleanly into invalid data
   (duplicate keys, dangling references, two values for one property). The working answer is a check in CI or after
   merge: OBO runs ROBOT and a reasoner, Frictionless runs its validator. A `relate-gram check` after merge, run by a
   hook or CI, fits this pattern.
7. **Canonical form needs a normalize command and a gate.** OBO's `normalize_src` after every conflict resolution,
   EDM Council's pre-commit reserializer, and RDFC-1.0 for the blank-node case. Hand edits are allowed; the tool
   restores canonical form.
8. **Never keep two sources of truth in sync.** Beads' SQLite-to-JSONL sync broke under many agents
   ([DoltHub](https://www.dolthub.com/blog/2026-03-13-multi-agent-persistence/)), and the project then gave up text as
   the truth. The two Beads successors split:
   - `tbd`: file-per-issue, text only, field-level merge with an attic for losing values.
   - `beads_rust`: frozen on JSONL with a saved merge base.

   Neither moved to a database. For Relate this argues for treating the in-memory database as a disposable cache that
   is always rebuilt from the files, which is the stance already decided.
9. **Never discard a losing value silently.** tbd's attic and `beads_rust`'s stop-and-ask on same-record edits are
   cheap and keep last-writer-wins honest.
10. **One file per named graph, or per writer, is the composition unit.** Quit Store keeps a file per graph, and per-agent files
    plus `cat` scale with change size, not writer count. This matches Relate's planned named graphs.
