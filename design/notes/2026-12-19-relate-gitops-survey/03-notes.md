# Survey track 3: note-taking and knowledge-base tools whose data is files

Researched 2026-12-19. Systems: Obsidian (with Obsidian Git, Obsidian Sync, Bases), Logseq (the markdown "file
graph", now called Logseq OG, and the newer database version), Org-roam, Dendron, Foam, the Open Knowledge Format (OKF
v0.2), and Relate's own markdown vault (ADR-0406 in the local Relate checkout). Every system here keeps one note per
file, so this track is mostly about what "one file per element" teaches, and about the one system (Logseq) that gave
up files for a database and what it lost.

Scoring follows the shared rubric (0-3; 3 = plain git and standard tools; 2 = optional tooling or a convention; 1 =
partly; 0 = no, or only by giving up hand editing). "?" means not verified. Where a claim rests on forum posts rather
than official documentation, it says so.

---

## 1. Obsidian (with Obsidian Git, Obsidian Sync, Bases)

**What it is.** A closed-source desktop and mobile editor over a folder ("vault") of markdown files. Note metadata
("properties") is YAML frontmatter at the top of each file; links are `[[wikilinks]]` or markdown links. The app keeps
an in-memory index, not a database file the user must ship. Version control comes from the community Obsidian Git
plugin; Obsidian's paid Sync service has its own merge rules. Bases (2025) are saved table/card views over note
properties.

### Layers

1. **Layout.** One note per `.md` file, in any folder tree. Properties are YAML key/value pairs, one per line for
   scalars; lists may be block or flow style. Seven property types: Text, List, Number, Checkbox, Date, Date & time,
   Tags ([properties](https://obsidian.md/help/properties)). A JSON properties block is read and re-saved as YAML
   (same page), so Obsidian rewrites some frontmatter; it does not otherwise promise a canonical key order. The type
   assigned to a property name is vault-wide and stored outside the note, in `.obsidian/types.json`, which records only
   types chosen by hand; others are inferred from the YAML value (forum reports:
   [types.json](https://forum.obsidian.md/t/not-all-properties-present-in-types-json/96646),
   [guide](https://www.dsebastien.net/the-complete-guide-to-obsidian-properties/)). So the meaning of a value is split
   across two files. Bases files (`.base`) are YAML holding filters, formulas, views and summaries, never data: values
   come from frontmatter and file metadata ([Bases syntax](https://obsidian.md/help/bases/syntax)).
2. **Identity.** The file path is the identity; a wikilink names a file by its shortest unique path. There is no stable
   id property. Block references (`^blockid`) are an opt-in suffix appended to a paragraph (well known; not
   re-verified here). Concurrent creation of the same filename on two branches yields an add/add conflict on one path,
   which is correct only if both mean the same note.
3. **Merge.** Plain git line merge via Obsidian Git, which commits, pulls and pushes on a schedule and shows conflicts
   in Live Preview with keep-mine/keep-theirs/keep-both buttons, plus the base when `merge.conflictStyle=diff3`
   ([obsidian-git](https://github.com/Vinzent03/obsidian-git)). Its mobile build is described by its own README as
   "highly unstable", with no rebase and limited repo size (same source). Obsidian Sync merges markdown with Google's
   diff-match-patch, accepts that this "can sometimes create duplicate text", uses last-modified-wins for other files
   (including canvases), and merges settings JSON key by key; since 1.9.7 a device can choose "create conflict file"
   instead ([Sync troubleshooting](https://obsidian.md/help/sync/troubleshoot),
   [1.9.7 changelog](https://obsidian.md/changelog/2025-08-05-desktop-v1.9.7/)). No property-level merge for
   frontmatter is documented. The most-reported git conflict is not data at all: `.obsidian/workspace.json`, the UI
   layout, which changes constantly and is usually gitignored or moved out of the vault by a plugin
   ([forum](https://forum.obsidian.md/t/refactor-workspace-file-to-be-git-friendly/31717),
   [workspace-file-redirect](https://community.obsidian.md/plugins/workspace-file-redirect)).
4. **Workflow.** Humans write through the app or any editor; the app re-reads files that change on disk. Plugins
   (Linter, templating) also rewrite frontmatter, which creates whole-block churn when two machines run different
   settings (forum-level evidence only).
5. **Composition.** A vault is a folder; composing vaults means copying folders. No overlay mechanism. Bases are views
   over the one vault.

**Rename.** With "Automatically update internal links" on, renaming a file rewrites every note that links to it. Links
inside properties were not updated before desktop 1.11.0 (Dec 2025), whose release notes say internal links in text
and list properties are now updated on move/rename
([1.11.0](https://obsidian.md/changelog/2025-12-10-desktop-v1.11.0/),
[older bug](https://forum.obsidian.md/t/links-in-properties-are-not-renamed-automatically-after-renaming-a-linked-note/77249)).
A rename therefore touches 1 + fan-in files; on a branch, it collides with any other branch that edited a linking
note, and a link added on the other branch to the old name merges cleanly and dangles.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 2 | Different notes merge cleanly; adjacent frontmatter lines in one note conflict; workspace.json must be ignored. |
| R2 Silent damage | 1 | Rename vs. new link merges clean and dangles; Sync's diff-match-patch can duplicate text. |
| R3 Conflict legibility | 2 | Conflict is inside one note file, so the record is clear; Obsidian Git shows it in place. |
| R4 Line tools | 2 | grep -l gives whole notes; a property line is greppable; multi-line YAML values break line tools. |
| R5 Composition | 2 | Folder union works; same-path collisions and shortest-unique-path links can change meaning. |
| R6 Division | 2 | Any subset of files is a valid vault; links out become unresolved (tolerated). |
| R7 Diff locality | 3 | A scalar property change is one line. |
| R8 Canonical stability | 1 | No canonical form; plugins and the JSON-to-YAML rewrite reformat. |
| R9 Concurrent identity | 1 | Path identity; renames rewrite other files and do not survive merges. |
| R10 Parallel agents | 2 | File-per-note isolates writers well unless they touch the same note or rename. |
| R11 Query from files | 2 | The app indexes in memory; Bases/Dataview query properties; no standalone query engine for 100k notes (unverified at that size). |
| R12 Fidelity | 1 | Seven types, numbers and dates only loosely typed; type lives in a separate file; links in properties have no properties. |
| R13 Size in git | 2 | 100k small files is workable in git but slow in status/checkout (general git experience; not measured here). |

**Copy:** one record per file is the strongest false-conflict defence any system here has; quoted links in properties
(`link: "[[Note]]"`) keep YAML valid. **Avoid:** path-as-identity with rename-rewrites-everyone; type information kept
in a side file (`types.json`); committing UI state.

---

## 2. Logseq: the markdown file graph (Logseq OG)

**What it is.** An open-source outliner: every page is a markdown (or org) file, every bullet is a "block", and page
links `[[Page]]` and block references `((uuid))` make a graph. Until 2026 this was the only Logseq. Since April 2026 it
continues as a separate app, "Logseq OG", beside the database version (secondary source:
[issoh guide](https://www.issoh.co.jp/md/tech/4954); see also
[forum](https://discuss.logseq.com/t/how-to-switch-to-using-the-logseq-og-version-of-the-app/34988)).

### Layers

1. **Layout.** One page per file; the page is an indented outline, one block per bullet line plus continuation lines;
   block properties are `key:: value` lines under the bullet. Structure is carried by indentation.
2. **Identity.** Pages are identified by title (from the filename or a `title::` property), case-insensitively; two
   files can map to one page name, producing "page already exists" errors
   ([forum](https://discuss.logseq.com/t/semi-automatic-resolution-of-page-already-exists-with-another-file/7091)).
   Blocks get a UUID only when referenced: creating a block reference writes an `id:: <uuid>` property line into the
   **target** block's file, hidden in the editor; without it the block id is not stable across re-parses (forum
   reports: [id property](https://discuss.logseq.com/t/confused-by-how-logseq-treats-the-id-property/1558)). So
   referencing something edits the thing referenced, in another file.
3. **Merge.** Git or Syncthing at file level; Logseq Sync (paid) used a "smart merge". Users report duplicated blocks
   and corrupted outlines from concurrent edits of the same block
   ([duplicate blocks](https://discuss.logseq.com/t/duplicate-blocks-being-created-during-sync/21446),
   [overwrites](https://discuss.logseq.com/t/logseq-sync-content-got-overwritten-when-edit-without-fully-synced/15041)).
   A line merge cannot know that indentation is tree structure, so a clean merge can re-parent blocks.
4. **Workflow.** The app writes every file; humans may edit, but the app re-serializes whole pages. The team's own
   account: adding a block means rewriting the whole file, and renaming a page updates every file that references it
   ([why the DB version](https://discuss.logseq.com/t/why-the-database-version-and-how-its-going/26744)).
5. **Composition.** None beyond folder copy; namespaces (`a/b`) are naming only.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 1 | Whole-page rewrites and `id::` injection into target files create conflicts in files nobody meant to edit. |
| R2 Silent damage | 0 | Line merges of an indentation tree can re-parent or duplicate blocks; duplicate pages by case/accents. |
| R3 Conflict legibility | 1 | Conflict markers inside an outline are hard to read; the block is not named. |
| R4 Line tools | 1 | grep finds a block line but not its children or its hidden context. |
| R5 Composition | 1 | Folder union; page-name collisions across files. |
| R6 Division | 2 | Files split fine; block refs out of the subset dangle. |
| R7 Diff locality | 2 | A block text edit is one line unless the app re-serializes the page. |
| R8 Canonical stability | 1 | The app re-serializes; hidden properties appear and disappear. |
| R9 Concurrent identity | 1 | UUIDs exist for referenced blocks only; page identity is the title; rename rewrites all referrers. |
| R10 Parallel agents | 1 | Writers collide through rename fan-out and `id::` injection. |
| R11 Query from files | 1 | The app parses all files into an in-memory DataScript DB at open; the team cites poor performance on large graphs (same source). |
| R12 Fidelity | 1 | Property values are text; numbers do not sort as numbers ([DB docs](https://raw.githubusercontent.com/logseq/docs/master/db-version.md)). |
| R13 Size in git | 2 | Ordinary text; daily journal files keep pages small. |

## 3. Logseq: the database version (Logseq DB)

**What it is.** A rewrite in which each graph is stored in SQLite and the database is canonical; markdown becomes an
import source and an export. It shipped as public betas in 2026 (2.0.x; dates differ between secondary sources, e.g.
[kompozy](https://kompozy.io/news/logseq-2-0-db-version-beta)), with real-time sync ("RTC", paid, self-hostable)
([DB docs](https://raw.githubusercontent.com/logseq/docs/master/db-version.md)).

**Why it moved** (the team's stated reasons,
[forum](https://discuss.logseq.com/t/why-the-database-version-and-how-its-going/26744)): real-time collaboration on
markdown files is "extremely challenging"; one block edit rewrites a whole file and one rename rewrites every
referrer; data loss with multi-client sync was "unacceptable"; poor performance on large graphs; unreliable undo;
markdown lacks persistent IDs and timestamps; typed properties and templates were hard to maintain.

**What it did to git and hand editing.** The markdown export is lossy ("standard markdown, not Logseq markdown"); only
EDN captures everything (same DB docs). Git backup was disabled for DB graphs
([changelog](https://discuss.logseq.com/t/logseq-db-changelog/30013/34)). A "Markdown Mirror" (May 2026) writes a
read-only plain-markdown projection you can grep or commit; each block carries "a stable id embedded in a comment" so
the mirror survives renames; edits to mirror files do not flow back, and two-way mirroring is "in active development
on a feature branch and not yet shipped" ([May 16 2026 update](https://discuss.logseq.com/t/whats-new-with-logseq-db-may-16th-2026/35020)).
Users who depend on git or Syncthing stay on OG
([forum](https://discuss.logseq.com/t/is-there-still-a-bi-directional-approach-of-db-markdown-or-only-export-to-markdown-remains/26051)).

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 0 | Merging is RTC in the database; files are not merged at all. |
| R2 Silent damage | 2 | Not measured here; the design goal is no data loss under sync. |
| R3 Conflict legibility | 0 | No text conflicts to read. |
| R4 Line tools | 1 | Only on the read-only mirror. |
| R5 Composition | 0 | SQLite files do not concatenate. |
| R6 Division | 0 | Same. |
| R7 Diff locality | 1 | Mirror diffs are local, but the mirror is not the source. |
| R8 Canonical stability | ? | Mirror determinism not documented. |
| R9 Concurrent identity | 2 | Persistent block ids; identity no longer depends on titles. |
| R10 Parallel agents | 2 | RTC handles concurrent writers through the server, not through files. |
| R11 Query from files | 0 | Queries run on the database, not files. |
| R12 Fidelity | 2 | Typed properties (numbers stored as numbers). |
| R13 Size in git | 0 | Binary SQLite in git; mirror is a separate copy. |

**Lesson for gram/Relate.** Logseq is the cleanest natural experiment for our question. Every reason it gave for
leaving files is a property of *its* file format, not of files: whole-file rewrites, identity by title, ids written
into the referenced element, rename fan-out, untyped values, structure carried by indentation. A text format that has
persistent ids in the text, typed values, element-local edits and no rename fan-out removes each reason. The mirror's
"stable id in a comment" shows that even the DB team needs ids in the text the moment text exists. The thing Logseq
could not get from files, real-time multi-writer merge, is the thing the user wants to keep in git for agents; Logseq
bought it by making the files a projection, which is exactly the trade our brief rejects.

**Copy:** persistent ids for every element, written once at creation (not lazily on first reference). **Avoid:**
indentation as structure; writing into element B because A referenced it; one-way mirrors presented as git support.

---

## 4. Org-roam

**What it is.** An Emacs package that turns a directory of Org files into a linked note graph. Files stay
authoritative; an SQLite database is a cache rebuilt by crawling the directory
([manual](https://www.orgroam.com/manual.html)).

### Layers

1. **Layout.** One file per note is common but a "node" is any file or headline that has an `:ID:` property, so one
   file can hold many nodes ([manual](https://www.orgroam.com/manual.html)).
2. **Identity.** An `:ID:` property (in practice a UUID from `org-id-get-create`; the manual does not say UUID
   explicitly). Links are `[[id:...]]`, so a title or filename change never touches referrers. This is the only system
   in this track where rename is free.
3. **Merge.** Plain git on Org text. The database must not be versioned or synced: users report duplicated
   `org-roam.db` files and "Duplicate IDs" errors when syncing it, and the standard advice is to gitignore it and run
   `org-roam-db-sync` after each pull ([multiple machines](https://org-roam.discourse.group/t/org-roam-db-across-multiple-machines/332),
   [duplicate IDs](https://org-roam.discourse.group/t/duplicate-ids-in-file-error/627)). A duplicated ID (a copied
   file, or the same note created twice) merges cleanly and is caught only when the cache rebuilds.
4. **Workflow.** Humans in Emacs; the cache updates incrementally from modified files (manual).
5. **Composition.** One directory; no overlays. Org-roam caches links only from AST link positions; links in property
   drawers need configuration (manual), i.e. relationships stored in metadata are second class.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 2 | Different notes/headlines merge; adjacent edits in one file conflict. |
| R2 Silent damage | 1 | Duplicate IDs and links to deleted IDs merge clean; detected only at cache rebuild. |
| R3 Conflict legibility | 2 | Conflicts sit in one Org subtree; the ID is nearby. |
| R4 Line tools | 2 | grep for an `:ID:` finds the node; the subtree is not one line. |
| R5 Composition | 2 | Directory union; IDs are global so no path collisions. |
| R6 Division | 2 | Any subset loads; `id:` links out dangle. |
| R7 Diff locality | 3 | Text edits are local; links do not change on rename. |
| R8 Canonical stability | 2 | Org files are hand-written; no reserializer (Emacs may reformat on save, convention). |
| R9 Concurrent identity | 3 | Random IDs do not collide; renames do not change IDs or links. |
| R10 Parallel agents | 2 | Writers only meet when they edit the same subtree. |
| R11 Query from files | 2 | SQLite cache built from files; incremental by mtime. |
| R12 Fidelity | 1 | Properties are strings; link types are weak (Org link types, no link properties). |
| R13 Size in git | 3 | Plain text; db excluded. |

**Copy:** id in the element, links by id, rename is a local edit; derived index never committed and rebuilt on pull.
**Avoid:** detecting duplicate ids only after the fact; links that carry no type or properties.

---

## 5. Dendron

**What it is.** A VS Code extension for hierarchical markdown notes, in maintenance mode since February 2023
([report](https://randomgeekery.org/note/2023/02/dendron-is-officially-in-maintenance-mode)). Hierarchy comes from
dot-separated filenames (`proj.alpha.tasks.md`); every note has frontmatter with an `id`, `title`, `created`, `updated`.

### Layers

1. **Layout.** Flat folder, one file per note; the filename encodes the hierarchy.
2. **Identity.** Two at once: the frontmatter `id` (a generated, globally unique string; a later switch to NanoID made
   them shorter, [changelog](https://buttondown.com/dendron/archive/dendron-weekly-069-release-website-reorg-and-more),
   [docs](https://wiki.dendron.so/notes/ffec2853-c0e0-4165-a368-339db12c8e4b)) used for stable published URLs, and
   the filename used by wikilinks. Rename/move/refactor-hierarchy commands update all backlinks
   ([cheatsheet](https://wiki.dendron.so/notes/f9540bb6-7a5a-46db-ae7c-e1a606f28c73/)), i.e. links are by path, so
   rename still fans out despite the id.
3. **Merge.** Plain git. The `updated` timestamp in frontmatter changes on every edit, so two branches editing one note
   always conflict on that line (inferred from the field's purpose; not verified in a user report).
4. **Workflow.** Through the extension; multi-vault workspaces.
5. **Composition.** Multi-vault workspaces with cross-vault links (`[[dendron://vault/note]]`) (from memory; not
   re-verified). The closest thing in this track to named-graph composition.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 1 | The `updated` line makes every concurrent edit of a note conflict. |
| R2 Silent damage | 1 | Path links dangle after rename vs. new link. |
| R3 Conflict legibility | 2 | One note file. |
| R4 Line tools | 2 | grep by filename prefix gives a subtree; frontmatter lines greppable. |
| R5 Composition | 2 | Multi-vault workspaces. |
| R6 Division | 2 | Files split by hierarchy prefix. |
| R7 Diff locality | 2 | One line plus the `updated` line. |
| R8 Canonical stability | 2 | Tool-written frontmatter; stable if untouched. |
| R9 Concurrent identity | 2 | Random ids do not collide; but links use paths, so renames fan out. |
| R10 Parallel agents | 2 | File isolation. |
| R11 Query from files | 1 | Engine indexes at startup; project unmaintained. |
| R12 Fidelity | 1 | YAML strings; no typed links. |
| R13 Size in git | 3 | Plain text. |

**Copy:** a generated id in every record even when humans navigate by name. **Avoid:** two identities with links using
the mutable one; derived fields (`updated`) stored in the record, which guarantee conflicts.

---

## 6. Foam

**What it is.** A VS Code extension (open source, active) that adds wikilinks, backlinks, placeholders and a graph view
over a folder of markdown files ([repo](https://github.com/foambubble/foam)).

### Layers

1. **Layout.** One note per file; optional generated "link reference definitions" appended at the bottom of each file
   so plain markdown tools can follow wikilinks ([docs](https://github.com/foambubble/foam/blob/master/docs/user/features/link-reference-definitions.md)).
   That generated block is derived data inside the record and has been reported to churn on save
   ([issue](https://www.github.com/foambubble/foam/issues/1339)).
2. **Identity.** Path. `[[todo]]` resolves to any unique path suffix; if ambiguous, Foam picks alphabetically and warns
   ([wikilinks](https://github.com/foambubble/foam/blob/main/docs/user/features/wikilinks.md)). So adding a second
   `todo.md` on another branch can silently change what existing links point to after a clean merge.
3. **Merge.** Plain git. Links to missing notes become "placeholders" (same page).
4. **Workflow.** Human-edited; rename updates links, including folder renames
   ([changelog](https://raw.githubusercontent.com/foambubble/foam/main/packages/foam-vscode/CHANGELOG.md)).
5. **Composition.** Workspace folder; none.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 2 | File isolation; generated reference blocks add churn. |
| R2 Silent damage | 0 | A new file can silently re-target existing short links after a clean merge. |
| R3 Conflict legibility | 2 | One file. |
| R4 Line tools | 2 | Reference definitions make links greppable as plain markdown. |
| R5 Composition | 1 | Union can create ambiguity that changes link meaning. |
| R6 Division | 2 | Missing targets become placeholders. |
| R7 Diff locality | 2 | Local, except regenerated reference blocks. |
| R8 Canonical stability | 1 | Reference block regenerated by tool. |
| R9 Concurrent identity | 1 | Path identity; rename fan-out. |
| R10 Parallel agents | 2 | File isolation. |
| R11 Query from files | 1 | Graph built in the editor; no query language. |
| R12 Fidelity | 1 | No typed links or link properties. |
| R13 Size in git | 3 | Plain text. |

**Avoid:** short-name resolution whose meaning depends on what other files exist (non-local identity).

---

## 7. Open Knowledge Format (OKF v0.2)

**What it is.** A specification from Google Cloud's knowledge-catalog project for "bundles" of markdown concepts:
a directory tree of UTF-8 `.md` files, YAML frontmatter with `type` the only required key
([SPEC.md](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md)). It is the compatibility
target of Relate's vault.

### Layers

1. **Layout.** One concept per file; organisation left to producers; `index.md` (directory listing) and `log.md`
   (dated change history) reserved at every level; unknown keys must be preserved; ISO 8601 timestamps (SPEC).
2. **Identity.** The concept id is the file path minus `.md`; no UUIDs, no registry. Inside a concept, `sources`
   entries may carry an `id` that "survives reordering" (SPEC), i.e. the spec uses stable ids for list items but not
   for concepts.
3. **Merge.** Git is the "recommended" distribution because it provides "history, attribution, and diffs"; the spec is
   silent on merging and conflicts (SPEC).
4. **Workflow.** Producers write bundles (often generated); consumers must tolerate missing optional fields and broken
   links ("unwritten knowledge").
5. **Composition.** A bundle may be a repo, an archive, or a subdirectory of a larger repo; no formal composition.

Relationships are ordinary markdown links in prose; the kind of relationship comes from surrounding text, not syntax
(SPEC). That is a knowledge format, not a property graph: no relationship types or properties.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 1 | File isolation, but `log.md` and `index.md` are append/regenerate hotspots on every branch. |
| R2 Silent damage | 2 | Broken links are legal by design, so nothing is "invalid"; but meaning silently drifts. |
| R3 Conflict legibility | 2 | One concept per file. |
| R4 Line tools | 2 | As Obsidian. |
| R5 Composition | 2 | Subdirectory bundles compose by path. |
| R6 Division | 3 | Any subtree is a bundle; broken links tolerated. |
| R7 Diff locality | 3 | Frontmatter lines. |
| R8 Canonical stability | ? | Not specified. |
| R9 Concurrent identity | 1 | Path identity. |
| R10 Parallel agents | 1 | Shared `log.md`/`index.md` serialize every writer. |
| R11 Query from files | n/a | A format, not a system. |
| R12 Fidelity | 1 | Untyped links; YAML values. |
| R13 Size in git | 3 | Plain text. |

**Avoid:** shared, regenerated files (`index.md`, `log.md`) inside the versioned tree; they are the textbook false
conflict, because every branch appends at the same place.

---

## 8. Relate's markdown vault (ADR-0406, ADR-0460)

**What it is.** A third snapshot codec in Relate (still on a feature branch when the guide was written) in which the
durable store *is* a folder of markdown files, compatible with Obsidian and OKF v0.2; engine state lives in a hidden
`.cypherlite/` sidecar (local checkout: `docs/adr/0406-markdown-vault-snapshot-codec.md`,
`docs/guides/obsidian-vault.md`, `docs/adr/0460-markdown-body-properties.md` in
`/Users/abk/Developer/neo4j-labs/cypherlite`).

### Layers

1. **Layout.** One node per file at `<vault>/<PrimaryLabel>/<key>.md`; primary label = alphabetically first label,
   others in a `labels:` key. Frontmatter key order is deterministic: `type`, `labels`, other properties sorted, then
   one key per outgoing relationship type, each a sorted list. Long strings become YAML block scalars past a threshold.
   Body = the `body` property (or several configured properties as `##` sections, ADR-0460). `index.md` and `log.md`
   are regenerated at every checkpoint; external edits to them are overwritten. Unchanged nodes are never rewritten
   (compare-before-write), which is what keeps diffs small. Vector-index properties (embeddings) are kept out of
   frontmatter, in the sidecar.
2. **Identity.** Path = primary label + key property value (default `name`, inferred from `name`, `title` or a 1:1
   filename match). Key is non-null and unique (enforced by the key constraint); identity is case-insensitive.
   Relationships have no identity: an edge is `(start, type, end, properties)` with set semantics, and exact
   duplicates collapse. A relationship property change is therefore a different edge. The engine's internal
   `next_node_id`/`next_rel_id` live in the sidecar manifest.
3. **Merge.** Not designed for: the ADR covers external edits while the engine is closed (picked up at open) and
   detects, without merging, edits while it is open; a digest mismatch with a non-empty WAL fails closed. Git merges
   happen outside, line by line. Implications of the layout under git (my analysis, not tested):
   - Edits to different nodes never conflict (file isolation).
   - Two edits to *different* properties of one node conflict when the keys are adjacent in sorted order (git needs
     an unchanged line between hunks).
   - Two branches adding different edges of one type from one node insert into the same sorted list and conflict
     when they land at the same position.
   - Relationships live only on the source node's file; a node with high out-degree is a hotspot.
   - **Rename is a move plus a rewrite of every file that links to it** (full-form `[[Label/key]]` links). Branch A
     renames `Person/Ada`, branch B adds `[[Person/Ada]]` somewhere: the merge is clean and, on load, the dangling
     link **materializes a stub node** `Person/Ada`. The same happens for delete-vs-new-link: the deleted node comes
     back as a stub. The stub rule turns a referential conflict into silent wrong data.
   - `index.md` and `log.md` change on every checkpoint on every branch, so they conflict on every merge unless
     gitignored or given `merge=union`; the guide says the sidecar is "usually ignored or committed alongside", and
     committing it (manifest, digest, id counters) guarantees conflicts.
4. **Workflow.** Bidirectional: humans edit in Obsidian or any editor while the engine is closed; the engine writes at
   checkpoint, atomically, with a copy-on-write journal. On first open it infers a "generated graph type" (keys,
   relationship vocabulary) into the sidecar; drift extends it with a warning. Classification of a frontmatter key as
   a relationship depends on that catalog, so the meaning of a file depends on sidecar state, not on the file alone
   (a sidecar-less open infers it again).
5. **Composition.** One vault is one database; serving several vaults is future work. Root-level files load under a
   reserved `:Vault` label.

| Criterion | Score | Why |
|---|---|---|
| R1 False conflicts | 2 | File-per-node isolates; sorted-adjacent keys and shared edge lists conflict; `index.md`/`log.md`/sidecar must be excluded. |
| R2 Silent damage | 0 | Clean merges of rename/delete vs. new link resurrect nodes as stubs; set-semantics can merge two edges into one. |
| R3 Conflict legibility | 2 | Conflict is in one node file; for edges, in the source node's list. |
| R4 Line tools | 2 | grep -l returns nodes; a scalar property is one line; edge entries with properties span lines. |
| R5 Composition | 2 | Folder union works; same key = same node (case-insensitive) may or may not be intended. |
| R6 Division | 1 | Subsets load, but links out of the subset become stub nodes, i.e. invented data. |
| R7 Diff locality | 3 | Compare-before-write plus deterministic order: one-field change is a one-line diff. |
| R8 Canonical stability | 3 | Deterministic emitter, unchanged nodes untouched. |
| R9 Concurrent identity | 1 | Data-derived key: two branches creating "Ada" merge into one node; renames rewrite all referrers. |
| R10 Parallel agents | 1 | Engine is single-writer; shared regenerated files and the sidecar serialize branches. |
| R11 Query from files | 2 | Cypher over the vault, after a full scan at open; 100k timings planned, not yet measured. |
| R12 Fidelity | 3 | Canonical tagged encoding for all Cypher values; relationship properties as maps beside the link. |
| R13 Size in git | 2 | 100k files: plain text but many inodes; embeddings kept out of the files helps. |

**Copy:** deterministic emitter, compare-before-write, embeddings out of the record, typed values, a clear
"closed = files are authoritative" contract. **Avoid (for gram):** data-derived path identity, stub materialization of
dangling links, relationships without identity, regenerated shared files in the tree, and file meaning that depends on
sidecar state.

---

## Lessons across systems

1. **One record per file is the best false-conflict defence available to plain git**, and every successful tool here
   uses it. Its costs: 100k files, no `cat`-style composition (R5 becomes directory union), and the record is a file,
   not a line. For gram, the same isolation can come from "one element per line (or per stanza), sorted by id" in a
   few files; the question for the spikes is whether line isolation in one file merges as well as file isolation.
2. **Identity decides everything.** Path or title identity (Obsidian, Logseq OG, Foam, OKF, Relate vault) means rename
   rewrites every referrer, conflicts with any branch that touched a referrer, and lets a new reference to the old name
   merge cleanly and dangle. Only Org-roam (random `:ID:` in the element, links by id) makes rename a one-line local
   edit. Dendron had ids but linked by path and lost the benefit. Gram already has element identifiers; the lesson is
   that references must use the stable one, and display names must be ordinary properties.
3. **Data-derived keys merge concurrent creations silently** (two "Ada"s become one); random ids keep them apart and
   duplicates become a later dedup decision. Which is right is the user's open "identity behavior" question; both
   should be spiked.
4. **Dangling references must be an error or a visible state, never invented data.** Foam (placeholders) and OKF
   (tolerated) keep them visible; Relate's stub materialization turns merge conflicts into silent new nodes.
5. **Never store derived or shared state in the versioned tree:** `updated` timestamps (Dendron), regenerated link
   blocks (Foam), `index.md`/`log.md` (OKF, Relate), `workspace.json` (Obsidian), id counters and digests (Relate
   sidecar), caches (Org-roam's SQLite, which users learned to gitignore and rebuild). Each is a guaranteed conflict.
   Derived indexes belong outside git and are rebuilt after pull, as Org-roam does.
6. **Never write into element B because of an operation on element A** (Logseq's `id::` injection, rename fan-out).
   Writes should be local to the elements the user changed.
7. **Structure carried by position (indentation, ordering) is unsafe under line merge** (Logseq outlines). Gram
   relationships written as standalone lines that name both endpoints by id have no positional meaning.
8. **Relationships need identity if they carry properties.** Relate's set semantics make a property edit a delete+add
   and make two parallel edges with equal properties collapse; Obsidian/Foam/OKF links carry no properties at all.
9. **Sync merges in practice are weak:** Obsidian Sync uses diff-match-patch and admits duplicated text; Syncthing never
   merges and keeps `.sync-conflict-<date>-<time>-<device>` copies, the older file being renamed
   ([Syncthing](https://docs.syncthing.net/users/syncing.html)); Logseq Sync duplicated blocks. Git's line merge plus a
   format designed for it is already better than what these users live with.
10. **Logseq's move to a database is the cautionary result:** its reasons (whole-file rewrites, title identity,
    rename fan-out, untyped values, sync data loss) are all format defects a gram layout can avoid; what it bought
    (real-time multi-writer merge) cost git and hand editing, and it immediately needed a markdown mirror with stable
    ids in comments to win back grep and git. No user reports about merging *long-lived branches* of any of these
    vaults were found; the reported pain is short-lived concurrent sync, which suggests long-lived branch merging of
    knowledge vaults is simply not attempted at scale.

## Sources (main)

- Obsidian: https://obsidian.md/help/properties, https://obsidian.md/help/bases/syntax,
  https://obsidian.md/help/sync/troubleshoot, https://obsidian.md/changelog/2025-08-05-desktop-v1.9.7/,
  https://obsidian.md/changelog/2025-12-10-desktop-v1.11.0/, https://github.com/Vinzent03/obsidian-git,
  https://forum.obsidian.md/t/not-all-properties-present-in-types-json/96646,
  https://forum.obsidian.md/t/refactor-workspace-file-to-be-git-friendly/31717
- Logseq: https://discuss.logseq.com/t/why-the-database-version-and-how-its-going/26744,
  https://raw.githubusercontent.com/logseq/docs/master/db-version.md,
  https://discuss.logseq.com/t/whats-new-with-logseq-db-may-16th-2026/35020,
  https://discuss.logseq.com/t/logseq-db-changelog/30013/34,
  https://discuss.logseq.com/t/confused-by-how-logseq-treats-the-id-property/1558,
  https://discuss.logseq.com/t/duplicate-blocks-being-created-during-sync/21446,
  https://www.issoh.co.jp/md/tech/4954, https://kompozy.io/news/logseq-2-0-db-version-beta
- Org-roam: https://www.orgroam.com/manual.html,
  https://org-roam.discourse.group/t/org-roam-db-across-multiple-machines/332,
  https://org-roam.discourse.group/t/duplicate-ids-in-file-error/627
- Dendron: https://randomgeekery.org/note/2023/02/dendron-is-officially-in-maintenance-mode,
  https://wiki.dendron.so/notes/ffec2853-c0e0-4165-a368-339db12c8e4b,
  https://wiki.dendron.so/notes/f9540bb6-7a5a-46db-ae7c-e1a606f28c73/
- Foam: https://github.com/foambubble/foam/blob/main/docs/user/features/wikilinks.md,
  https://github.com/foambubble/foam/blob/master/docs/user/features/link-reference-definitions.md,
  https://www.github.com/foambubble/foam/issues/1339
- OKF: https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md
- Syncthing: https://docs.syncthing.net/users/syncing.html
- Relate vault (local): /Users/abk/Developer/neo4j-labs/cypherlite/docs/adr/0406-markdown-vault-snapshot-codec.md,
  /Users/abk/Developer/neo4j-labs/cypherlite/docs/guides/obsidian-vault.md
