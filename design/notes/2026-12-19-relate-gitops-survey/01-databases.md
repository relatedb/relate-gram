# Survey track 1: databases with their own versioning, branching and merging

Researched 2026-12-19. Systems: Dolt (and Doltgres, DoltLite), TerminusDB, Kart, Irmin, and RDF-in-git research
(Quit Store and its successors, plus the OBO ontology practice and a 2026 shape-aware merge paper).

How to read the scores. The brief's scale gives 0 to anything met "only by giving up hand editing". Most systems in
this track meet many criteria well, but only inside their own engine. To keep that information, every justification
says what the system achieves natively, and the score says what survives under plain git and standard tools.

---

## 1. Dolt (and Doltgres, DoltLite)

### What it is
Dolt is a MySQL-compatible SQL database with git-style commit, branch, diff, merge, clone, push and pull built into
the engine. Doltgres is the same engine with a PostgreSQL face; it reached 1.0 on 2026-08-06 with a promise of no
backward-incompatible storage changes in 1.x ([Doltgres 1.0](https://dolthub.com/blog/2026-08-06-doltgres-1-0/)).
DoltLite (alpha, 2026) is a C drop-in replacement for SQLite with the same versioning, stored in a single file
([DoltLite storage](https://www.dolthub.com/blog/2026-07-08-dolt-doltlite-storage-comp/)). Dolt is the benchmark for
"git for data, inside the database".

### Layout
- Data lives in prolly trees (probabilistic B-trees, from the Noms project), chunked to about 4 KB on average, in a
  content-addressed Noms Block Store; chunks are FlatBuffers messages and Snappy-compressed
  ([prolly trees](https://docs.dolthub.com/architecture/storage-engine/prolly-tree),
  [block store](https://docs.dolthub.com/architecture/storage-engine/block-store),
  [why FlatBuffers](https://dolthub.com/blog/2022-08-22-why-we-chose-flatbuffers)).
- Content-defined chunking gives history independence: the same data yields the same tree whatever edit order produced
  it. This is the database-level equivalent of a canonical text form (R8), and it is what makes structural sharing
  between versions cheap.
- The files are binary. Since February 2026 Dolt can use a git repository as a remote, but the data goes under a
  separate ref (`refs/dolt/data` by default) and "isn't visible in the normal checkout"
  ([git remote support](https://www.dolthub.com/blog/2026-02-13-announcing-git-remote-support-in-dolt/)). Git is
  transport only; it never sees rows.

### Identity
- Rows are identified by primary key. Two branches inserting different rows with the same key (for example `id=2`)
  conflict; DoltHub's 2026 survey of real usage lists "autoincrement counters shared between branches" among the
  designs users adopt to avoid this ([conflicts in the wild](https://dolthub.com/blog/2026-05-27-conflicts-in-the-wild/)).
- Keyless tables treat every column as the key, so a changed row is a delete plus an insert, and conflicts arise only
  when one side deletes a row the other adds ([Dolt conflicts](https://docs.dolthub.com/concepts/dolt/git/conflicts)).
- Renaming a key is a delete plus an insert; there is no rename tracking.

### Merge
- Three-way merge at the cell level: two branches that change different columns of one row merge cleanly; a conflict
  is two different values for the same (row, column)
  ([cell-level three-way merge](https://dolthub.com/blog/2020-07-15-three-way-merge)).
- Conflicts are data: `dolt_conflicts` lists tables and counts, and `dolt_conflicts_$table` has `base_`, `our_` and
  `their_` columns per conflicting row. Resolving means writing the chosen values and deleting the conflict rows,
  usually in one SQL transaction; whole-table `--ours`/`--theirs` exists for schema conflicts
  ([merges](https://www.dolthub.com/docs/sql-reference/version-control/merges),
  [programmatic resolution](https://www.dolthub.com/blog/2026-03-23-programmatic-conflict-resolution/)).
- Semantic damage is checked after merging: foreign-key and unique-key violations from a clean-looking merge (for
  example a child row whose parent was deleted on the other branch) land in `dolt_constraint_violations_$table` and
  block the commit ([merges](https://www.dolthub.com/docs/sql-reference/version-control/merges),
  [foreign keys](https://dolthub.com/blog/2021-07-20-merging-branches-with-foreign-keys)).
- Schema conflicts are reported in `dolt_schema_conflicts` ([schema conflicts](https://dolthub.com/blog/2023-05-01-schema-conflicts)).

### Diff
`dolt diff` prints tabular, SQL or JSON results (`-r`); `-r sql` is a replayable patch, also exposed as `DOLT_PATCH()`;
`DOLT_DIFF()` is a queryable row diff, now with `--skinny` to show only changed columns
([diff concepts](https://dolthub.com/docs/concepts/dolt/git/diff),
[DOLT_PATCH](https://dolthub.com/blog/2023-03-24-introducing-dolt-patch),
[skinny diffs](https://dolthub.com/blog/2025-09-15-focused-diffs-with-skinny-and-include-cols)).

### Workflow
Only the engine writes data (SQL, CLI import, or an app). Exports to CSV or SQL dump exist, but editing an export and
re-importing is a replace, not a merge. DoltHub reports that conflicts are rare in practice because users design them
away (partition writers, short branches, one writer per row), that the most common reaction to a conflict is "bail and
retry", and that no one yet uses agents to resolve conflicts; it proposes an agent-drafts, reviewer-approves flow
([conflicts in the wild](https://dolthub.com/blog/2026-05-27-conflicts-in-the-wild/)).

### Composition
Databases, tables and branches; no overlay or layering of separately written datasets. Combining parts is a merge.

### Where it gives up hand editing, and why
At the very bottom: the storage format is chosen for structural sharing, fast diff of large trees and cell-level merge,
none of which a line-oriented text file gives. Dolt's position is that the database is the editor.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Natively excellent (cell-level, additions never conflict unless keys collide), but only inside Dolt. |
| R2 | 0 | Natively strong (constraint violations caught after merge, commits blocked); not available to plain git. |
| R3 | 0 | Natively very legible (base/ours/theirs per cell as a queryable table); not in files. |
| R4 | 0 | Binary chunks; grep sees nothing. |
| R5 | 0 | No file concatenation; combining is merge or import. |
| R6 | 0 | No file splitting. |
| R7 | 0 | Natively a one-cell diff (`--skinny`); git sees binary churn. |
| R8 | 0 | Natively history-independent trees (a model for canonical form), but no text form. |
| R9 | 0 | Natively: key collisions conflict; renames are delete+insert; UUID keys recommended by practice, not enforced. |
| R10 | 0 | Natively merge cost scales with diff size (tree diff skips shared chunks); not via files. |
| R11 | 0 | Natively fast SQL; queries the database, not text files. |
| R12 | 0 | Natively full SQL types; n/a for files. |
| R13 | 0 | Natively compact (structural sharing, GC); as git content only an opaque ref. |

### Copy or avoid
- Copy: cell-level (here, property-level) three-way merge as the ideal granularity; conflicts as queryable data with
  base/ours/theirs; a post-merge validation pass that turns "clean but wrong" merges (dangling references, duplicate
  keys) into reported violations rather than silent damage; history-independent canonical form.
- Copy: the observed fact that users avoid conflicts by design (partitioned writers, one writer per record). For agent
  swarms, gram could make that the default layout.
- Avoid: opaque storage as the source of truth; git as transport only.

---

## 2. TerminusDB

### What it is
TerminusDB is an open-source (Apache-2.0) document and graph database: JSON documents over an RDF triple store, with
git-like branch, clone, push, pull, diff, apply (merge), rebase and squash. Version 12 is current (12.0.9, October 2026
per [Wikipedia](https://en.wikipedia.org/wiki/TerminusDB), unverified against the release page); it is maintained by
DFRNT since 2025 ([TerminusDB 12 release](https://raw.githubusercontent.com/dfrnt-labs/terminusdb-docs-static/main/src/app/blog/2025-12-08-terminusdb-12-release/page.md)).

### Layout
Each commit appends an immutable delta layer of added and removed triples, stored in succinct binary data structures;
delta rollup compacts layers so reads stay near constant time; squash discards fine history
([immutability](https://terminusdb.com/docs/immutability-explanation/)). Not text, not in git.

### Identity
Every class declares a key strategy for document `@id`s: `Lexical` (URI-encoded concatenation of chosen fields),
`Hash` (same, SHA-256 hashed), `ValueHash` (hash of the whole document's downward closure, acyclic only), `Random`,
and `UuidV7` ([schema reference](https://terminusdb.com/docs/schema-reference-guide/)). This is the most explicit menu
of identity strategies in this survey and maps directly to gram's open identity question:
- Lexical/Hash: concurrent creation of "the same" entity on two branches converges on one id (good for natural keys);
  changing a key field changes the id (a rename becomes delete+insert).
- ValueHash: content-addressed; any edit changes identity, so it suits immutable records only.
- Random/UuidV7: no collisions, but two branches creating the same real-world thing produce duplicates.

### Merge
- Merge is "apply": compute the diff between a common ancestor (`before_commit`) and the source (`after_commit`) and
  apply it as a patch to the target branch. Conflicts are detected at field level; a conflict returns HTTP 409 with
  witnesses giving document, field, `@expected` (base) and `@found` (target) values
  ([merge how-to](https://terminusdb.com/docs/merge-howto/)).
- Hazard: the caller supplies the base. The docs warn that passing the target branch tip instead of the true common
  ancestor makes apply silently revert or overwrite the target's changes with a success status
  ([merge how-to](https://terminusdb.com/docs/merge-howto/)). Silent damage depends on getting the base right.
- Clients also offer merge as rebase (replay source commits on the target)
  ([Elixir client](https://terminusdb-client.hexdocs.pm/TerminusDB.Merge.html)).
- Data-modelling advice for conflict avoidance: keep multiple sourced, time-scoped values instead of one overwritten
  field ("paraconsistent" records with provenance) ([mergeable records](https://terminusdb.com/blog/2022-03-04-mergeable-records/)).

### Diff
Structural JSON diff and patch, with operations such as `SwapValue`, `Insert`, `Delete`, and patch application that
checks the read state then substitutes the writes
([JSON diff and patch](https://terminusdb.com/docs/json-diff-and-patch),
[diff vs patch](https://dev.to/terminusdb/whats-the-difference-json-diff-and-patch-5fah)).

### Workflow
Clients write documents through the API. JSON in and out is easy, so data can be exported, edited and reinserted, but
the database is the source of truth.

### Composition
Separate instance and schema graphs per branch; data products and clones. No file-level overlays.

### Where it gives up hand editing, and why
Storage is optimized for immutable history and time travel (every commit readable without replay). Editing is
API-first; the JSON form is an interchange format, not storage.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Natively field-level; not with files. |
| R2 | 0 | Natively schema-checked, but apply with the wrong base silently overwrites; nothing for git. |
| R3 | 0 | Natively precise witnesses (document, field, expected, found), lacking the source value. |
| R4 | 0 | Binary layers. |
| R5 | 0 | No file concatenation. |
| R6 | 0 | No file splitting. |
| R7 | 0 | Natively a one-field `SwapValue`; no text diff. |
| R8 | 0 | Lexical/Hash ids are deterministic; no text serialization guarantee. |
| R9 | 0 | Natively strong menu of key strategies; not usable from files. |
| R10 | 0 | Natively patch-based, cost scales with change; not via files. |
| R11 | 0 | Natively WOQL/GraphQL; not from files. |
| R12 | 0 | Natively rich xsd types and exact decimals; n/a for files. |
| R13 | 0 | Natively delta layers plus rollup; nothing in git. |

### Copy or avoid
- Copy: the key-strategy menu as the frame for gram's identity experiments (lexical natural keys, hashed keys,
  random/UUIDv7). Each has a clear story for concurrent creation and renames.
- Copy: the JSON patch vocabulary (`SwapValue` with before/after) as a model for a semantic gram diff, and conflict
  witnesses naming element and property.
- Avoid: a merge whose correctness depends on the caller choosing the base. Git computes the merge base; a gram merge
  driver gets it from git and should never ask for it.

---

## 3. Kart

### What it is
Kart (Koordinates, GPL) is distributed version control for geospatial and tabular data, built on git (it ships a
patched git and uses libgit2). Datasets are versioned inside a real git repository; users edit a working copy that is a
GeoPackage, PostGIS, SQL Server or MySQL database (or files for point clouds and rasters). Latest release v0.17.1
(2026-06-11), still active ([GitHub releases](https://github.com/koordinates/kart/releases)).

### Layout
This is the closest system to "one record per file in git":
- A table dataset is a folder with `meta/` (title, description, `schema.json`, CRS WKT, legends,
  `path-structure.json`) and `feature/`, which holds one file per row
  ([Table V3](https://docs.kartproject.org/en/latest/pages/development/table_v3.html)).
- Each feature file is a MessagePack array (legend id, then values, no keys); geometry is GeoPackage-binary WKB. The
  primary key is not stored in the file; it is the filename: `urlsafe_b64encode(msgpack(pk))`.
- The path fans out over directory levels: an integer key is laid out in order (`A/A/A/B/kU0=` for 77), any other key
  is hashed (SHA-256 prefix) to spread files; default 4 levels of 64 branches, configurable at import for UUID keys.
- Schema evolution: column ids are stable across renames; each feature names the legend (column order) it was written
  with, so old features need no rewrite when the schema changes.
- Only metadata is text. Features are binary; the docs say legends "need not be viewed by the end user".

### Identity
Primary key is the path. Insert/insert collisions on integer keys conflict, and Kart has a dedicated
`kart resolve --renumber ours|theirs` that keeps both features and assigns one a fresh key from an unassigned range
([resolve.py](https://github.com/koordinates/kart/blob/master/kart/resolve.py)). Rename detection is switched off in
merges (`find_renames: False`) ([merge.py](https://github.com/koordinates/kart/blob/master/kart/merge.py)).

### Merge
- Kart calls git's tree merge (`merge_trees`) on the dataset trees. Because each feature is its own blob, git's
  file-level merge already gives feature-level granularity: different features never conflict, a feature changed on
  both sides conflicts as a whole ([merge.py](https://github.com/koordinates/kart/blob/master/kart/merge.py)). There is
  no attribute-level automatic merge (unverified beyond the source reading; no doc says otherwise).
- Conflicts are listed with `kart conflicts` (text, JSON, GeoJSON) and resolved per feature with
  `kart resolve --with ancestor|ours|theirs|delete|workingcopy`, `--with-file` (a GeoJSON of the resolution), or
  `--renumber` ([resolve.py](https://github.com/koordinates/kart/blob/master/kart/resolve.py)).

### Diff
`kart diff` renders feature-level diffs (text, JSON, GeoJSON, HTML); patches are JSON with commit metadata, a `base`
commit, and per-feature `++`, `--`, and `-`/`+` pairs ([patch format](https://github.com/koordinates/kart/blob/master/docs/pages/development/patch_format.rst)).
Feature-count annotations are cached in a side SQLite database ([annotations](https://github.com/koordinates/kart/blob/master/docs/pages/development/annotations.rst)).

### Workflow
People edit the working-copy database in GIS tools (QGIS etc.); `kart status`/`commit` diff the working copy against
the git tree and write feature blobs. The repo is a git repo but the data in it is not meant to be touched with git
tools directly.

### Composition
Many datasets per repo, each a folder; spatial filtering clones a subset. Datasets compose by directory; features
within a dataset compose by file.

### Where it gives up hand editing, and why
At the feature encoding. The layout is a git-native, one-record-per-file design that already avoids most false
conflicts, but values are MessagePack and WKB for compactness, exact typing and geometry. The human-editable surface is
the working-copy database, not the repo.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Different features never conflict under plain git's tree merge, but the same feature edited in two fields conflicts; additions with colliding int keys conflict. Needs Kart to see values. |
| R2 | 1 | Git tree merge cannot check cross-feature validity; nothing found on post-merge validation. |
| R3 | 2 | Conflicts are per feature with labels; field detail only through `kart conflicts`. |
| R4 | 0 | Feature blobs are binary MessagePack. |
| R5 | 2 | Datasets and features are files, so tree union composes, with Kart. |
| R6 | 2 | Folders split cleanly; spatial filtering; needs Kart. |
| R7 | 0 | Git shows a changed binary blob; one-field diff only with `kart diff`. |
| R8 | 2 | Deterministic encoding and paths; legends avoid rewrites on schema change. |
| R9 | 2 | Key = path; `--renumber` resolves insert/insert; no rename tracking. |
| R10 | 2 | Writers touching different features merge by tree, cost scales with changed paths. |
| R11 | 0 | Queries go to the working-copy database, not the repo files. |
| R12 | 2 | Full types and geometry, via Kart only. |
| R13 | 2 | Git handles millions of small blobs with fan-out directories; repo is a normal git repo (scale numbers not found). |

### Copy or avoid
- Copy: one record per unit of git merge, so that git's own machinery gives record-level granularity. Kart proves this
  layout works at scale in a real git repo. For gram, the textual analogue is one element per line (or per file).
- Copy: identity in the path or line key, fan-out by hashed key for random ids and ordered for sequential ids; stable
  column ids so schema changes do not rewrite every record; `--renumber` as a tool resolution for insert/insert
  collisions.
- Avoid: binary record encoding. Kart shows the layout question and the encoding question are separable; gram can
  take the layout and keep text.

---

## 4. Irmin

### What it is
Irmin is an OCaml library (Tarides, MirageOS) for building "mergeable, branchable distributed data stores" with git's
operations: clone, push, pull, branch, rebase. Its distinctive idea is that every content type carries its own
three-way merge function. Latest release 3.11.0 (2025-06-19); repository active in December 2026
([GitHub](https://github.com/mirage/irmin)).

### Layout
Backends include in-memory, `irmin-fs`, `irmin-pack` (compact binary; used by Tezos) and `irmin-git`, whose on-disk
format "can be inspected and modified using Git" ([README](https://github.com/mirage/irmin)). With `irmin-git`, a key
path is a git tree path and a value is a blob in the content type's serialization (strings and JSON values are text).
So the layout is whatever the application chooses: a tree of small files.

### Identity
Keys are paths chosen by the application. Content addressing underneath (git object ids).

### Merge
- Each content type provides `merge : t option Merge.t`, a three-way function over (base, ours, theirs) that returns
  a value or `` `Conflict msg ``. The library supplies combinators for counters, sets, multisets, maps, options and
  idempotent values ([Irmin.Merge](https://ocaml.org/p/irmin/3.5.2/doc/Irmin/Merge/index.html),
  [Contents](https://ocaml.org/p/irmin/3.11.0/src/irmin/contents_intf.ml.html)). The store merges trees path by path
  and calls the content merge on paths both sides changed.
- This is the research origin of mergeable replicated data types: [Mergeable persistent data structures](https://hal.archives-ouvertes.fr/hal-01099136v2)
  (Farinier, Gazagnaire, Madhavapeddy, 2015).
- The semantic merge runs only in Irmin. If a human merges the same `irmin-git` repo with the git CLI, git's line merge
  applies, not the typed merge. Nothing found that wires Irmin's merge functions into git as a merge driver
  (unverified that none exists).

### Diff
Tree diffs by path, with typed values; plus whatever git shows for text blobs.

### Workflow
Applications write through the library. Hand edits through git are possible with `irmin-git` and text-serialized
contents, and Irmin reads them back on the next access.

### Composition
Paths are a tree, so subtrees compose and split; stores can sync subtrees.

### Where it gives up hand editing, and why
It does not have to: with `irmin-git` and text contents it is the one system here where the database's files are
ordinary git content. What it gives up is the merge: hand-made branches merged by git do not get the typed merge.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 | 2 | One value per path means different keys never conflict in git; typed same-value merges need Irmin. |
| R2 | 1 | Typed merges can enforce invariants, but only within one value; no cross-path validation; git merges bypass it. |
| R3 | 2 | Conflicts are per path with a message; legible if the app writes good messages. |
| R4 | 2 | With `irmin-git` and text contents, files are greppable; depends on the application's encoding. |
| R5 | 2 | Trees union by path. |
| R6 | 2 | Subtrees split. |
| R7 | 2 | One-value-per-file gives local diffs if values are small text. |
| R8 | 1 | Depends on the content type's serializer. |
| R9 | 1 | Application-chosen paths; no help for concurrent creation or renames. |
| R10 | 2 | Merge cost scales with changed paths; designed for automated many-replica sync. |
| R11 | 1 | Key-value lookups, not queries. |
| R12 | 2 | Any OCaml type with a serializer. |
| R13 | 1 | Many tiny blobs in git; Tezos moved to `irmin-pack` for scale (performance numbers not verified). |

### Copy or avoid
- Copy: merge functions attached to value types (a merge per property type: last-writer for scalars, set union for
  arrays, counter for counts) as the model for a gram merge driver.
- Copy: the observation that a store can stay git-native if each value is a separately mergeable path, and that a
  semantic merge only helps if it is the one that runs. A git merge driver is the hook that makes the typed merge run
  when people merge with git.
- Avoid: application-defined serialization with no canonical form.

---

## 5. RDF graphs in git: Quit Store and successors

### What it is
Quit Store ("Quads in Git", AKSW Leipzig) is a SPARQL 1.1 endpoint over RDF data kept in a git repository: each SPARQL
update becomes a git commit, branches are queryable, and branches merge with RDF-specific strategies
([GitHub](https://github.com/AKSW/QuitStore); [Arndt et al., Journal of Web Semantics 2018 / arXiv 1805.03721](https://arxiv.org/abs/1805.03721);
[Arndt and Martin, ICWE 2017 / arXiv 1902.10703](https://arxiv.org/abs/1902.10703)). It is research software
("still under development"); last push June 2024, package 0.25.4, binary builds broken. It is the most direct
precedent for this project: a graph database whose source of truth is sorted, line-per-statement text in plain git.

### Layout
- Current format (since 2018-11-20): one N-Triples file per named graph, `<graph>.nt`, sorted, plus a companion
  `<graph>.nt.graph` file holding the graph IRI (the same convention Virtuoso's bulk loader uses). A deprecated
  `config.ttl` can map files to graphs instead ([README](https://github.com/AKSW/QuitStore)).
- Earlier format (2018-10-29 and older): N-Quads, possibly several graphs per file. They moved to one graph per file;
  the migration is plain `sed` to drop the graph term and `LC_ALL=C sort -u`
  ([README](https://github.com/AKSW/QuitStore)).
- Sorting is the canonical form: the design rule was "same RDF graph = same representation", one statement per line,
  so diffs are minimal and meaningful ([2016 slides](https://www.slideshare.net/slideshow/distributed-collaboration-on-rdf-datasets-using-git-towards-the-quit-store/66453610)).
  Byte-order sort (`LC_ALL=C`) groups statements by subject.
- When a new graph appears, the store names the file from the IRI and suffixes `_N` if the name is taken
  ([core.py](https://github.com/AKSW/QuitStore/blob/master/quit/core.py)).
- Provenance lives in git: commit messages carry the SPARQL `Query:` and `Source:` as key-value lines, and a provenance
  feature exposes commits as a PROV graph and a per-statement `git blame` ([README](https://github.com/AKSW/QuitStore),
  [core.py](https://github.com/AKSW/QuitStore/blob/master/quit/core.py)). Optional `git gc` after every commit keeps
  the repo small.

### Identity
- A statement is its own identity: a line is a triple, and set membership is all that matters. There are no record ids
  to collide, and "changing" a value is removing one triple and adding another.
- Blank nodes have only local scope, so they cannot be matched across versions; Quit follows RDF 1.1 and replaces them
  with IRIs (skolemization) ([2016 slides](https://www.slideshare.net/slideshow/distributed-collaboration-on-rdf-datasets-using-git-towards-the-quit-store/66453610)).
- Consequence for gram: anonymous elements are the blank-node problem. A line format needs every element named, or a
  deterministic skolem rule.

### Merge
History matters here, because it reproduces the gram question exactly.
1. First approach: git's default line-based three-way merge on the sorted files. The authors found it raised false
   (syntactic) conflicts and missed semantic ones, and planned a dedicated "Quit Merge"
   ([2016 slides](https://www.slideshare.net/slideshow/distributed-collaboration-on-rdf-datasets-using-git-towards-the-quit-store/66453610)).
   The false conflicts come from adjacency: in sorted order, two branches that add different triples about the same
   subject insert lines next to each other, and git's merge treats adjacent edits as a conflict.
2. The ICWE 2017 paper formalized strategies over added/removed statement sets (C⁺, C⁻): union, all-ours/all-theirs,
   and three-way ([ICWE slides](https://www.slideshare.net/slideshow/decentralized-evolution-and-consolidation-of-rdf-graphs/76726998)).
3. The shipped code ([merge.py](https://github.com/AKSW/QuitStore/blob/master/quit/merge.py)) has two strategies, run
   per graph file over the git merge base. If one side's blob equals the base, the other side is taken unchanged.
   - **three-way**: treat each file as a set of lines. Result = (A ∩ B) ∪ (A − base) ∪ (B − base), written back sorted.
     So both sides' additions are kept, and a statement deleted on either side is gone. It never reports a conflict.
     In property-graph terms: if branch A changes `name "Ada"` to `"Ada L."` and branch B changes it to
     `"Countess"`, the result has both new values (two triples). For RDF that is valid; for a single-valued property it
     is silent damage.
   - **context**: compute added and removed sets per side, then the conflicting nodes = nodes (subjects or objects)
     touched by A's changes ∩ nodes touched by B's changes. Every changed statement whose subject or object is a
     conflicting node is held back as a conflict; the rest merge as in three-way. The conflict report lists the
     conflicting statements grouped as `addA`, `delA`, `addB`, `delB`, plus the list of conflicting nodes, and the
     merge is refused until resolved. This is node-level (entity-level) conflict detection: coarse, but it catches the
     two-writers-same-entity case that three-way misses.
   - Graph files that are added, deleted or modified are merged; moves and mode changes are not supported ("TODO").
   - Merges run through Quit's `/merge` HTTP endpoint, not as a git merge driver, so a plain `git merge` of a Quit repo
     falls back to git's line merge.
4. A later critique (1902.10703 summary): git's rule "conflict if same or neighbouring lines" does not transfer to RDF,
   which has no statement order, and conflict detection from a graph's local context was left as future work
   ([arXiv 1902.10703](https://arxiv.org/abs/1902.10703); summary via search, not read in full).

### Diff
- `git diff` on sorted N-Triples is already a statement-level diff: `+` and `-` lines are added and removed triples.
- QuitDiff is a git difftool and diff driver for RDF (`.nq`, `.trig`, `.nt`, `.ttl`, `.rdf`) that outputs changesets,
  SPARQL updates or other formats; it is the "optional tooling" layer ([QuitDiff](https://github.com/AKSW/QuitDiff)).

### Workflow
Two writers: the store (SPARQL updates become commits) and humans or tools editing files and committing with git. The
store reads the files from the git objects for any commit or branch, so queries run against any version.

### Composition
One graph per file; a dataset is the set of files; each file is one named graph. Concatenating N-Triples files is
valid N-Triples (the union), and `sort -u` gives canonical form. This is the cleanest R5/R6 story in the survey.

### Where it gives up hand editing, and why
It does not. The cost is that a statement-per-line model has no records: a "record" is spread over lines sharing a
subject, values of one property are not grouped, and the merge has to rebuild entity-level meaning (context merge) to
catch real conflicts.

### Rubric

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Plain git gives false conflicts for adjacent additions under the same subject; Quit's set-based merge removes them (tool). |
| R2 | 1 | Three-way never conflicts and can leave two values for a single-valued property; dangling references not checked. Context merge avoids the first. |
| R3 | 2 | Context merge lists conflicting nodes and statements (tool); git conflicts are hunks of triples. |
| R4 | 3 | One complete statement per line; grep/sed/sort/head/tail are exact. |
| R5 | 3 | `cat` of N-Triples files is the union; `sort -u` normalizes. |
| R6 | 3 | Any line split is valid N-Triples. |
| R7 | 3 | A changed value is a one-line remove plus one-line add. |
| R8 | 3 | `LC_ALL=C sort -u` is the canonical form, reproducible with standard tools (given skolemized blank nodes). |
| R9 | 2 | No record ids to collide; IRIs are minted by the writer; blank nodes must be skolemized by convention. |
| R10 | 2 | Set merge cost is linear in file size, not change size, but independent of writer count; partitioning by graph file helps. |
| R11 | 1 | Store loads files into an in-memory store per commit (reported as practical; no 100k numbers found). |
| R12 | 3 | N-Triples carries typed literals exactly; statements about relationships need reification or RDF-star. |
| R13 | 2 | Small line diffs delta-compress well; optional `git gc` per commit; no published 100k-scale numbers found. |

### Successors and related practice
- **Shape-aware three-way merge (2026).** Brown, "Shape-Aware Three-Way Merge for RDF Knowledge Graphs: The schema
  defines the conflict" (arXiv 2611.34870, 2026-11-25). Set algebra over canonical triples; a conflict exists only
  where a SHACL shape bounds a slot's cardinality and the two sides' changes cannot both fit; unbounded predicates are
  unioned; the same shapes then validate the merged result. Evaluated against a reimplementation of Quit's context
  merge, which it "extends rather than replaces"; it notes that different names for one entity are invisible at triple
  level ([arXiv](https://arxiv.org/abs/2611.34870); a new preprint, not peer reviewed, only the abstract read). Its
  artifact, Quipu, is a SQLite-backed bitemporal store for agents with MCP access and quarantined, signed changesets;
  three-way merge-back is planned for 2027, not shipped ([quipu](https://github.com/intigraph/quipu)). This directly
  fixes Quit's silent-damage case: cardinality from the schema decides whether two new values are a union or a
  conflict.
- **OBO ontologies.** Large ontology projects keep OWL in git and fight merge conflicts with a canonical serialization
  (functional syntax, sorted) and a "reserialize after resolving" step (`normalize` target); ROBOT handles diff and
  merge ([robot tutorial](https://ontodev.github.io/robot-tutorial),
  [Cell Ontology merge conflicts](https://obophenotype.github.io/cell-ontology/resolving_merge_conflicts)). Lesson:
  with hand editing, a canonicalizer people run (or CI enforces) is part of the merge story.

### Copy or avoid
- Copy: sorted, one-statement-per-line text as the canonical form, reproducible with `sort`; one named graph per file;
  graph name in a sidecar or header; provenance in commit messages; a git diff driver as optional upgrade.
- Copy: context merge's idea that the conflict unit is the entity (node), not the line, and the shape-aware refinement
  that schema cardinality decides union versus conflict.
- Avoid: pure set-union three-way merge for property graphs. Gram properties are single-valued maps, so "keep both
  additions" means duplicate keys or a lost write. Avoid relying on git's line merge where sort order makes unrelated
  additions adjacent.
- Avoid: anonymous elements in the versioned form (the blank-node lesson).

---

## Cross-system lessons

1. **Everyone who gave up text did it for the merge and for scale, not for editing.** Dolt and TerminusDB chose
   binary structures for structural sharing, fast diffs and fine-grained merge. Kart kept git but went binary per
   record for typing and compactness. Irmin and Quit show text in git is viable; the hard part they hit is merge
   semantics, not storage.
2. **The merge unit should be the record, and the conflict unit the property.** Dolt (cell) and TerminusDB (field)
   conflict per property; Kart (feature) and Quit context merge (node) conflict per record; git conflicts per hunk.
   For gram: aim for element-level placement in files so git rarely conflicts, and property-level semantic merge as the
   optional upgrade.
3. **Line adjacency is the false-conflict source in plain git.** Quit's first design (git merge on sorted lines) hit
   it. Kart avoids it with one file per record. Gram options: one element per line with enough separation (stable
   order by id, which still risks adjacent inserts), one file per element or per shard, or a `merge=union`-style git
   attribute plus a validation pass. Worth a spike.
4. **Silent damage needs a post-merge check.** Dolt's constraint-violation tables and the shape-aware paper's
   "validate with the same shapes" are the pattern: a clean merge is followed by a checker that reports dangling
   relationships, duplicate ids, and duplicate single-valued properties. For gram this is `relate-gram check` run on
   the merged files (in CI or a git hook), which keeps plain git working.
5. **Identity strategy is the open lever.** TerminusDB's menu (Lexical, Hash, ValueHash, Random, UuidV7), Kart's
   ordered versus hashed paths and `--renumber`, Dolt's advice against shared auto-increment, and Quit's
   skolemization cover the design space for concurrent creation. Sequential export ids (`n0`, `r0`) are the
   shared-auto-increment anti-pattern for branches.
6. **A semantic merge only helps if it is the one that runs.** Irmin's typed merge and Quit's strategies run only in
   their own tools; plain `git merge` bypasses them. A gram git merge driver (registered via `.gitattributes`) is the
   way to make the upgrade run while staying in git.
7. **Merge with an explicit base is a trap.** TerminusDB's apply silently overwrites given the wrong base. A git merge
   driver receives the base from git (`%O`), which avoids this.
8. **Agent-scale practice is still thin.** DoltHub reports no observed agent-driven conflict resolution in the wild
   and conflicts kept rare by partitioning writers; Quipu's agent store defers merge-back to 2027. Partitioned layouts
   (writer or shard per file) are the proven way to keep combining cost proportional to change size.
