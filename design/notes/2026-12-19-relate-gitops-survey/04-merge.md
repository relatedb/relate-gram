# Survey track 4: the machinery of merging

Scope: how merging works, apart from any particular data format. Systems covered: git's built-in line merge and its
extension points (`union`, custom merge drivers, `rerere`, `textconv`) with real format-specific drivers; Jujutsu (jj);
Pijul; the CRDT libraries Automerge and Loro; the syntax-aware merge drivers Mergiraf and Weave; difftastic; and
semantic three-way merge for data (RDF with QuitStore/QuitMerge, an IETF draft for JSON, Unity's YAML Smart Merge).

For every system there is a section "Applying it to a gram file", which says what it would take and what it asks of
users beyond plain git.

Rubric scores rate **gram files handled with that system**. They do not rate the system on its home turf. The scale
comes from the brief: 3 = plain git and standard tools; 2 = only with optional tooling or a convention people must
follow; 1 = partly; 0 = no, or only by giving up hand editing. Several criteria (R4 line tools, R5/R6 composition and
division, R8 canonical form, R11 query) depend mostly on layout, not merge machinery. For those, a merge tool scores
"n/a" when it neither helps nor hurts.

Unverified claims are marked *(unverified)*.

---

## 0. Baseline: git's built-in three-way line merge

**What it is.** Git's default `text` merge driver does a three-way merge at line level. Hunks changed on only one side
are taken. Overlapping or *adjacent* changes from both sides are a conflict, shown with `<<<<<<<` / `=======` /
`>>>>>>>` markers ([gitattributes](https://git-scm.com/docs/gitattributes)). `merge.conflictStyle=diff3` or `zdiff3`
adds the base to the conflict, and `diff.algorithm=histogram` or `patience` changes how hunks line up
([git-config](https://git-scm.com/docs/git-config)). Both are per-user or per-clone config, not repository content.

**Layers.**
1. Layout: it knows only lines. The layout decides everything. One record per line keeps changes to different
   records in different hunks.
2. Identity: none. A line is identified by its content and its neighbours.
3. Merge: line three-way merge. The main false conflict for data is **two branches appending at the same place**,
   such as the end of a file or after the same anchor line. That is a conflict even though the two additions are
   independent. With agents that append, this is the most common failure.
4. Workflow: anyone can write the files. Git reads them only as text.
5. Composition: none of its own. Concatenating files works only if the format allows it.

**Rubric (gram with plain git line merge and a one-record-per-line layout)**

| # | Score | Justification |
|---|---|---|
| R1 | 1 | Edits to different records merge. Appends at the same point and edits to two fields on one line conflict. |
| R2 | 1 | Clean merges can produce a dangling reference, two definitions of one id, or a relationship to a deleted node. Git cannot know. |
| R3 | 2 | With one record per line, a conflict is one record, but markers name no record or field. zdiff3 (a config setting) adds the base. |
| R4 | 3 | Plain lines. |
| R5 | n/a | Depends on the format. |
| R6 | n/a | Depends on the format. |
| R7 | 1 | A field change is a one-line diff, but the whole record line shows as changed. Word diff (`--word-diff`) helps. |
| R8 | n/a | Git preserves bytes. Canonical form is the writer's job. |
| R9 | 0 | No identity concept. |
| R10 | 1 | Each merge is pairwise. N branches give N merges, and same-point appends conflict on every one. |
| R11 | n/a | |
| R12 | n/a | |
| R13 | 3 | Git delta-compresses text well. Diff speed scales with the size of the change for line-oriented files. |

**Copy / avoid.** Design the layout for git's line merge first: one element per line, sorted by a stable key so that
additions from different branches land in different places. Everything later in this report is a fallback for what
that layout cannot do.

---

## 1. Git extension points

### 1a. `merge=union`

**What it is.** A built-in driver, turned on with one versioned line in `.gitattributes` (`*.gram merge=union`). It
runs the three-way line merge but keeps lines from both sides instead of writing conflict markers. Git's own docs warn
that it "tends to leave the added lines in the resulting file in random order" and that users should verify the result
([gitattributes](https://git-scm.com/docs/gitattributes)).

**Layers.** Layout: works only where every line is a complete record (CHANGELOG entries, sorted N-Triples). Identity:
none. Merge: union of lines. A *modify/modify* conflict on one line keeps **both** versions, so a record can end up
defined twice. Workflow: no install, because the driver is built in and the setting is versioned. Composition: this is
set union of lines, which is what a one-record-per-line format needs for additions.

**A hosting caveat.** Hosted pull-request merges may not honour `.gitattributes` merge settings. A GitHub community
discussion asks GitHub to support `merge=union` in PR conflict checks, and reports that a CHANGELOG marked `union`
still conflicts in PRs ([github community #9288](https://www.github.com/orgs/community/discussions/9288)). GitLab says
custom drivers need admin setup on self-managed instances and are not supported on GitLab.com
([GitLab docs](https://docs.gitlab.com/user/project/repository/files/git_attributes)). Bitbucket Cloud does not
support them ([BCLOUD-20234](https://jira.atlassian.com/browse/BCLOUD-20234)). Whether GitHub's server applies the
built-in `union` today is *unverified*. The discussion suggests it does not.

**Applying it to a gram file.** One line in `.gitattributes`. Safe only if every top-level gram element sits on one
line and a validator runs after the merge, such as `relate-gram check` in CI or a post-merge hook. The validator
catches two definitions of one id (gram already rejects a second definition), dangling references, and stray
duplicates. With union, a field edited on both sides gives two definitions of the same id. That is loud, not silent,
because relate-gram treats a second definition as an error. This is a useful property: **union + strict loader =
conflicts are detected at load time, not at merge time.**

| # | Score | Justification |
|---|---|---|
| R1 | 3 | Additions and edits to different records never conflict. Built in, versioned. |
| R2 | 1 | Two definitions of one id or a stale field are possible. Safe only because gram's loader rejects a second definition (needs a check step). |
| R3 | 1 | A real conflict is not shown as a conflict. It turns up as two definitions in a later check. |
| R4 | 3 | Plain lines. |
| R5 | 3 | Union is concatenation, as long as the format allows concatenation. |
| R6 | n/a | |
| R7 | n/a | |
| R8 | 1 | Order of the result is arbitrary, so the file needs re-sorting (normalize) afterwards. |
| R9 | 0 | No identity. |
| R10 | 3 | Many append-only writers combine cheaply. |
| R11–R13 | n/a | |

### 1b. Custom merge drivers

**What it is.** `.gitattributes` (versioned) names a driver per path, for example `*.gram merge=gram`. The driver's
command is defined in **git config** (`.git/config` or `~/.gitconfig`), which is *not* versioned. Git runs
`driver %O %A %B %L %P`, with the ancestor, ours (where the result is written), theirs, the marker size and the path.
Exit 0 means merged cleanly, non-zero means conflicts remain, and above 128 means the driver failed. `recursive=`
picks the driver used for virtual merge bases ([gitattributes](https://git-scm.com/docs/gitattributes)). If a clone
lacks the config, git falls back to its normal merge. That fallback is what makes a driver an *optional upgrade*.

**Real format-specific drivers.**
- **npm lockfiles.** `npm-merge-driver` uses `package-lock.json merge=npm-merge-driver` with
  `npx npm-merge-driver merge %A %O %B %P`. It regenerates the lockfile rather than merging text
  ([npm-merge-driver](https://npmjs.com/package/npm-merge-driver)). npm itself, since 5.7.0, resolves lockfile
  conflicts when `npm install` runs ([npm docs](https://docs.npmjs.com/cli/v6/configuring-npm/package-locks)). Lesson:
  **when the file can be derived, regenerate it rather than merge it.**
- **JSON.** `git-json-merge` uses xdiff over parsed JSON
  ([bkad/git-json-merge](https://github.com/bkad/git-json-merge),
  [npm](https://npmjs.com/package/git-json-merge)).
- **RDF.** QuitMerge is a merge driver for sorted `*.nt` / `*.nq` (`driver = quit-merge %O %A %B`)
  ([AKSW/QuitMerge](https://github.com/AKSW/QuitMerge)). See section 8.
- **Unity scenes.** UnityYAMLMerge, documented by Unity as a `git mergetool`, not a driver. See section 8.

**Applying it to a gram file.** Write `relate-gram merge %O %A %B %L %P`. It parses all three versions with the
existing gram-frame pipeline, merges by element identity and property key (section 9), writes canonical gram, and
leaves standard conflict markers for real conflicts, each around one element. Users who do not install it still get
git's line merge on a line-friendly layout. Ask of users: install a binary plus two config lines (`git config
merge.gram.driver ...`, or a `relate-gram setup` command, the way Weave and Mergiraf do it). Not applied by hosted PR
merges (see 1a).

| # | Score | Justification |
|---|---|---|
| R1 | 2 | A semantic driver can merge per field and per record, but only on clones that install it. |
| R2 | 2 | The driver can refuse dangling references or duplicate ids, if installed. |
| R3 | 2 | Markers can be scoped to one element or field and labelled. |
| R4 | n/a | |
| R5 | n/a | |
| R6 | n/a | |
| R7 | n/a | |
| R8 | 2 | The driver can emit canonical form. |
| R9 | 2 | It can treat id collisions specially, for example by reporting them, if installed. |
| R10 | 2 | Still pairwise, but each merge is semantic. |
| R11–R13 | n/a | |

### 1c. `rerere`

**What it is.** "Reuse recorded resolution". When enabled (`rerere.enabled=true`), git records the conflicted hunks
and the user's resolution, then replays the resolution when the same conflict comes back, as it does when a
long-lived branch is rebased repeatedly ([git-rerere](https://git-scm.com/docs/git-rerere)). Records live in the
local `.git/rr-cache`, keyed by a hash of the conflict text. They are not shared between clones by default
(from general git knowledge; the man page does not say so, so *unverified* there).

**Applying it to a gram file.** Nothing gram-specific. It helps when an agent's branch is rebased again and again. It
is weaker for swarms, because records are local to each clone, and many agents means many clones.

**Rubric.** It affects only R3 and R10, each by about +0 to 1 with a local convention. Not scored separately.

### 1d. `diff=...textconv`

**What it is.** `textconv` turns a file into text for `git diff` and `git log -p` only. The conversion is one-way, so
its output cannot be applied as a patch, and `format-patch` never uses it. `cachetextconv` caches the output
([gitattributes](https://git-scm.com/docs/gitattributes)).

**Applying it to a gram file.** Gram is already text, so textconv is useful only as a *view*. For example,
`relate-gram normalize --stdout` could show diffs in canonical form. That would hide formatting noise when a file was
hand-edited without being normalized. Ask of users: one config line. It never affects merges.

**Copy / avoid.** Avoid formats that *need* textconv to be readable in diffs. That is the "binary in disguise"
failure the project wants to avoid.

---

## 2. Jujutsu (jj)

**What it is.** A git-compatible version control system that stores its data in a git repository. Two ideas matter
here. **First-class conflicts:** jj records a conflicted state *inside a commit* as a logical structure, not as
markers. A rebase that conflicts still succeeds. Conflicted commits can be rebased, merged or backed out again, and
nested markers never appear. Resolving a conflict amends the commit, and descendants are rebased automatically
([jj conflicts](https://docs.jj-vcs.dev/latest/conflicts/)). **Change ids:** every commit has a *change id* that
"generally remains the same" when the commit is rewritten, as distinct from the commit id, which is the git hash. A
change with more than one visible commit is called "divergent" ([jj glossary](https://docs.jj-vcs.dev/latest/glossary/)).

**Layers.**
1. Layout: none. jj merges lines like git.
2. Identity: change ids identify a *unit of work* across rewrites, not a data element. Their analogue for data is a
   stable element id that survives an edit, and "divergent change" is the analogue of an element edited in two places.
3. Merge: line-based, but a conflict can be committed and settled later. Markers come in three styles: the default
   "diff" style with `%%%%%%%` diff sections and a `+++++++` snapshot, "snapshot", and git/diff3 (two-sided only)
   ([jj conflicts](https://docs.jj-vcs.dev/latest/conflicts/)). Markers get longer if the file content could be
   mistaken for them.
4. Workflow: jj does **not** read `.gitattributes` (jj-cli 0.41 compatibility doc lists `.gitattributes: No`;
   [docs.rs jj-cli 0.41.0 git-compatibility](https://docs.rs/crate/jj-cli/0.41.0/source/docs/git-compatibility.md)).
   Custom tools are configured in `[merge-tools.NAME]` and run by `jj resolve --tool NAME`. jj decides a conflict is
   resolved from the tool's exit code and any remaining markers
   ([jj-cli merge_tools](https://docs.rs/crate/jj-cli/0.41.0/source/src/merge_tools/mod.rs)). jj ships a default
   Mergiraf configuration ([Mergiraf usage](https://mergiraf.org/usage.html)). Weave documents a
   `[merge-tools.weave]` block ([Weave README](https://raw.githubusercontent.com/Ataraxy-Labs/weave/main/README.md)).
5. Composition: none specific.

**Applying it to a gram file.** Nothing is needed for the basic case. jj users get git-like line merges on gram
files. A `relate-gram merge` tool would need a jj `merge-tools` entry as well as the git driver entry. jj runs it on
demand through `jj resolve`, not automatically at merge time. The lesson matters more than the tool. For agent swarms,
**deferring conflicts** is valuable. An agent's work can land, conflicted, and a later agent or human can resolve it,
without blocking the pipeline. A Relate equivalent would be letting a merged graph file carry conflict *records* that
load (or load in a quarantine) instead of failing outright.

| # | Score | Justification |
|---|---|---|
| R1 | 1 | Same line merge as git. |
| R2 | 1 | Same as git. |
| R3 | 2 | Conflicts persist in commits and can be resolved later. Diff-style markers are compact. Needs jj. |
| R4 | 3 | Files in the working copy are plain. |
| R5–R8 | n/a | |
| R9 | 1 | Change ids show the idea of rewrite-stable identity but do not apply to elements. |
| R10 | 2 | Conflicts don't block rebases or merges, which suits many writers, but it needs jj. |
| R11–R12 | n/a | |
| R13 | 3 | Stored in git. |

**Copy / avoid.** Copy: conflicts as *data* that can be committed and resolved later; stable ids distinct from
content hashes; a "divergent" state that is visible rather than an error. Avoid depending on `.gitattributes` alone.
jj ignores it, so a gram merge tool should register in both places.

---

## 3. Pijul

**What it is.** A version control system based on a theory of patches. A repository is modelled as a graph of lines
in which every line (vertex) is identified "by the hash of the change that introduced them, along with a position in
that change". Insertions add vertices, and deletions mark edges dead, so the structure only grows. Independent
changes **commute**: they can be applied in any order with the same result. Conflicts are first-class states of the
graph (alive vertices with no order between them, cycles, "zombie" lines). Pijul describes itself as implementing a
CRDT ([Pijul theory](https://pijul.org/manual/theory.html)). The latest release found is 1.0.0-beta.9 (February 2024).
No stable 1.0 was found ([libraries.io](https://libraries.io/cargo/pijul/0.9.0),
[Pijul discourse](https://discourse.pijul.org/c/announcements)). Current 2026 status is *unverified*.

**Layers.**
1. Layout: still lines. Vertices can be byte ranges ([theory](https://pijul.org/manual/theory.html)).
2. Identity: every *line* has an identity (change hash plus position) that does not depend on content or
   neighbours. This is the strongest line-identity model of any tool surveyed. Two branches inserting at the same
   point give an unordered pair of lines, which is a conflict but loses no information.
3. Merge: patches commute, so cherry-picking and reordering don't create spurious conflicts, and a resolution is
   itself a patch that can be shared.
4. Workflow: requires Pijul instead of git. It is not git-compatible storage.
5. Composition: patch sets compose. The repository is the set of patches applied.

**Applying it to a gram file.** Gram would need nothing, because gram files are text files to Pijul. Users would need
everything: a different version control system, outside the git ecosystem and its hosts. That fails the strong
preference for plain git. The theory is still useful. **Element identity independent of position** is what makes
commutation work, and gram already has this through element ids. A gram-aware merge can treat the file as an
**unordered set of elements keyed by id**. Then adding different elements always commutes, which is the result Pijul
gets for lines, at the right granularity for graphs.

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Better than git for lines, but only by leaving git. Same-point inserts still conflict (as an unordered pair). |
| R2 | 1 | Line-level only. Knows nothing of graph validity. |
| R3 | 1 | Conflicts are first-class but line-level. Needs Pijul. |
| R4 | 3 | Working-copy files are plain. |
| R5–R8 | n/a | |
| R9 | 0 | Strong line identity, but only by leaving git. |
| R10 | 0 | Commutation suits many writers, but needs Pijul. |
| R11–R12 | n/a | |
| R13 | ? | Not measured. |

**Copy / avoid.** Copy the principle: identity that does not depend on position makes independent changes commute. A
graph whose elements carry ids is already a set. Avoid requiring a version control system other than git.

---

## 4. Automerge

**What it is.** A CRDT library for JSON-like documents (maps, lists, text, counters) from Ink & Switch. Every replica
can merge with every other without conflicts. The on-disk format is **binary and columnar**, with checksums, and "a
document always contains a complete history of changes"
([binary format spec](https://automerge.org/automerge-binary-format-spec/)). The storage layer treats documents as
opaque byte blobs ([storage](https://automerge.org/docs/reference/under-the-hood/storage/)). Ink & Switch's Patchwork
project built git-like branches, diffs and history views *on top of* Automerge
([Patchwork notebook](https://www.inkandswitch.com/patchwork/notebook/2024-version-control/)).

**Layers.**
1. Layout: one binary document with full history. No layout a person can see.
2. Identity: every operation has an id (actor plus counter). Elements are identified by the operation that created
   them, so concurrent creations never collide.
3. Merge: CRDT. Always converges, never conflicts. Concurrent writes to one map key keep one winner chosen
   deterministically and keep the others as recorded conflicts.
4. Workflow: only the library writes. Hand editing is impossible.
5. Composition: documents are separate. Linking them is up to the application (automerge-repo).

**Text form.** The documentation reviewed shows **no canonical text form that can be edited and merged back**.
`toJSON`-style exports give current state only, without the operation ids needed to merge. Keeping the binary in git
gives a binary file that git cannot merge (it needs `merge=binary` or a custom driver that calls Automerge).

**Applying it to a gram file.** Two possible shapes. (a) A *sidecar*: keep `.gram` as the truth and store an
Automerge doc only as a merge aid. That duplicates truth, which conflicts with "files are the source of truth". (b)
Inside a merge driver: parse base, ours and theirs into an Automerge-shaped model, replay the two diffs as concurrent
changes, and emit gram. That is a three-way merge using CRDT semantics as its rule set, and needs no Automerge at all.
Neither asks anything of users only if it runs inside the optional driver.

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Never conflicts, but only by giving up text. |
| R2 | 0 | Converges, but last-writer-wins can silently drop one side's value. Binary. |
| R3 | 0 | Conflicts are hidden or recorded internally. |
| R4 | 0 | Binary. |
| R5 | 0 | Binary. |
| R6 | 0 | Binary. |
| R7 | 0 | Binary. |
| R8 | 0 | Binary, with history. |
| R9 | 0 | Perfect concurrent identity, but only by giving up text. |
| R10 | 0 | Ideal for swarms, but binary. |
| R11 | n/a | |
| R12 | 1 | JSON types only. |
| R13 | 1 | Compact, but every document carries its full history. |

**Copy / avoid.** Copy: the CRDT *rules* as a merge policy (add-wins for set membership, per-key resolution for
records, ids that cannot collide). Avoid: binary storage and history kept inside the data file.

---

## 5. Loro

**What it is.** A high-performance CRDT library (Rust, with JS/WASM and Swift bindings) whose tagline is about making
JSON data collaborative and version-controlled. Version 1.0 fixed a stable format. Like git, Loro keeps the full
history as a DAG ([Loro 1.0 blog](https://loro.dev/blog/v1.0)). Exports are binary: *snapshot*, which is state plus
history, *updates* since a version vector, and *shallow snapshots*, which it likens to a git shallow clone
([encoding docs](https://loro.dev/docs/tutorial/encoding), [docs.rs loro](https://docs.rs/loro/=1.16.2/)). There is
also a **JSON form of the change log**. The Rust crate has a `json` module (`JsonSchema`, `JsonChange`, `JsonOp`;
[docs.rs loro::json](https://docs.rs/loro/latest/loro/json/index.html)), and the JS API has `exportJsonUpdates` /
`importJsonUpdates` and `redactJsonUpdates`
([loro-crdt type definitions](https://cdn.jsdelivr.net/npm/loro-crdt@1.5.9/web/loro_wasm.d.ts),
[changelog](https://www.loro.dev/llms-full.txt)).

**Layers.**
1. Layout: binary snapshot or update blobs, or JSON *operation logs*.
2. Identity: ids are peer id plus counter, as in Automerge. Loro also has a movable tree CRDT for hierarchy.
3. Merge: CRDT. Never conflicts.
4. Workflow: only the library writes.
5. Composition: importing updates from several peers is a commutative union of operations.

**Text form.** The JSON updates are *text*, but they are a log of operations with ids, counters and dependencies, not
the data. A person cannot meaningfully edit them, and grep finds operations, not records. So the answer to "is there
a text form that can live in git or be hand edited?" is: it can live in git (append-only JSON logs merge well with
`union`), but it cannot be hand edited.

**Applying it to a gram file.** As with Automerge, Loro is useful only as a policy inside an optional tool, or as an
agent-side scratch store that is exported to gram. One idea worth keeping: **an operation log merges trivially under
`merge=union`**, because operations are unique and commute. A Relate change log written next to the gram files could
make swarm merges cheap, but it would be a second source of truth.

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Conflict-free, but not in a form that can be edited. |
| R2 | 0 | Converges, with possible silent last-writer-wins. |
| R3 | 0 | No visible conflicts. |
| R4 | 1 | The JSON log can be grepped, but finds operations, not records. |
| R5 | 2 | Union of JSON logs is valid, by convention. |
| R6 | 1 | Splitting a log breaks causal dependencies. |
| R7 | 1 | An append-only log has local diffs, but they are operations. |
| R8 | 1 | Binary is deterministic. JSON is not designed as canonical text. |
| R9 | 0 | Perfect, but not in data that can be edited. |
| R10 | 0 | Ideal for swarms, but not editable text. |
| R11 | n/a | |
| R12 | 1 | JSON types only. |
| R13 | 1 | History grows without bound unless shallow snapshots are used. |

**Copy / avoid.** Copy: version vectors and redaction as ideas. An operation log that unions cleanly is a strong idea
for *coordinating* a swarm, separate from the data files. Avoid: making the log the data.

---

## 6. Mergiraf

**What it is.** A syntax-aware git merge driver built on tree-sitter (version 0.20.0 in its `Cargo.toml`; depends on
`tree-sitter = "0.27"`; [Cargo.toml](https://codeberg.org/mergiraf/mergiraf/raw/branch/main/Cargo.toml)). It tries a
line merge first and returns it if there is no conflict. Otherwise it parses all three versions with tree-sitter,
matches nodes with the GumTree algorithm, and merges using "parent-child-successor" triples, following the Spork
structured merge for Java ([architecture](https://mergiraf.org/architecture.html); Spork: Larsén, Falleri, Baudry,
Monperrus, IEEE TSE 2022, [arXiv:2202.05329](https://arxiv.org/abs/2202.05329)). Where the tree merge hits an
inconsistency, it falls back to a *local* line merge, so conflicts stay small. It keeps markers when something looks
suspicious and recommends `mergiraf review` after automatic resolution ([mergiraf.org](https://mergiraf.org/)).

**Languages.** About 30 programming languages, plus these data and declarative formats: JSON, YAML, TOML, XML, HTML,
INI, Java properties, HCL, go.mod/go.sum, requirements.txt and devicetree. CSV is not supported
([languages](https://mergiraf.org/languages.html)). Gram is not supported.

**Commutative merging.** This is the key feature for data. A language profile declares **commutative parents**: node
types whose children are unordered, each with a separator and delimiters. The JSON example is
`CommutativeParent::new("object", "{", ", ", "}")`. Children can be limited to groups that may commute. **Signatures**
give each child a key that should be unique among its siblings, for example
`signature("field_declaration", vec![vec![Field("name")]])`. When both sides insert into a commutative parent,
Mergiraf keeps the left side's order and appends the right side's new children. Children with the same signature are
grouped and flagged as a conflict, which is how a duplicate key is caught
([architecture](https://mergiraf.org/architecture.html), [docs print view](https://mergiraf.org/print.html)).

**How to add a language.** Add the grammar's Rust crate to `Cargo.toml` (compatible with Mergiraf's tree-sitter
version). Add a `LangProfile` in `src/supported_langs.rs` with `name`, `extensions`, `language`, and optionally
`commutative_parents`, `signatures` and `atomic_nodes`. Add tests, update the docs, and **recompile**. Languages are
compiled in, with no plugin mechanism. Upstreaming a language is a pull request
([adding a language](https://mergiraf.org/adding-a-language.html)).

**Setup.** In git config: `[merge "mergiraf"] driver = mergiraf merge --git %O %A %B -s %S -x %X -y %Y -p %P -l %L`.
In attributes: `* merge=mergiraf`, or per extension. Setting `mergiraf=0` in the environment turns it off for one
command. `mergiraf solve <file>` works on a file that already has conflict markers. jj: `jj resolve --tool mergiraf`
([usage](https://mergiraf.org/usage.html)).

**Applying it to a gram file.** This is a realistic option.
- The grammar: `tree-sitter-gram` 0.7.1 is a Rust crate, and its dev-dependency is `tree-sitter 0.27`, the same as
  Mergiraf (local checkout `/Users/abk/Developer/gram-data/tree-sitter-gram/Cargo.toml`).
- A draft profile, read from `grammar.js`:
  - `gram_pattern` is a commutative parent without delimiters, separator `"\n"`, restricted to the top-level pattern
    group. The optional root `record` must stay first.
  - `record` is a commutative parent `("{", ", ", "}")`, with signature `record_property` → `Field("key")`. That gives
    per-property merges and detects duplicate keys.
  - `node_pattern` signature → `Field("identifier")`.
  - `relationship_pattern` signature → `Field("kind")` then `Field("identifier")`, because the relationship's
    identifier lives inside the arrow.
  - `array` stays ordered.
- Snags. `labels` is `repeat1($._label)`, and `_label` is a hidden rule, so labels are not separate named children.
  Merging labels as a set would probably need a visible `label` node in the grammar (an ask of tree-sitter-gram). Two
  definition sites with the same id are an error in gram, so a signature collision correctly becomes a conflict.
  Anonymous elements have no signature. With `vec![vec![]]` (the whole element as key), identical anonymous elements
  added on both sides are reported as duplicates. Whether Mergiraf's matching scales to a 100k-element top-level list
  is *unverified*. Its fast path is a line merge, so most merges never parse.
- Paths: upstream a gram profile to Mergiraf (users then need only Mergiraf), or fork it (a bad idea). Users install
  Mergiraf and add the config lines. Without it, they still get git's merge.

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Commutative top level plus keyed records: additions and per-property edits merge. Needs install, and a gram profile upstream. |
| R2 | 2 | Duplicate signatures become conflicts. No graph-level check, such as references to deleted nodes. |
| R3 | 2 | Conflicts are local to a node and can be compact (`--compact`). |
| R4 | n/a | Output keeps formatting. Whitespace is rebuilt from the originals. |
| R5–R6 | n/a | |
| R7 | n/a | |
| R8 | 1 | Keeps the left side's order and appends new children, so the result may not be canonical. Needs normalize. |
| R9 | 1 | Signatures catch id collisions. No rename handling. |
| R10 | 2 | Fewer false conflicts per pairwise merge. |
| R11–R13 | n/a | |

**Copy / avoid.** Copy: line merge first, structure only on conflict; local fallback that keeps conflicts small;
commutative parents and signatures as the declarative way to describe "a set keyed by id". This is the right
vocabulary for a gram merge spec. Avoid: depending on a compiled-in language list. Upstream or ship a driver.

---

## 7. Weave

**What it is.** An "entity-level" git merge driver (Apache-2.0/MIT, version 0.5.3 per its README). It uses
tree-sitter to break base, ours and theirs into entities such as functions, classes, JSON keys and CSV rows, matches
them by identity (name, type and scope, as `file:type:name:parent`), and merges per entity. It is aimed squarely at
parallel coding agents. It ships MCP tools for agents to claim entities and to find entities edited by more than one
agent, and its claims sit in a CRDT layer that is advisory. Conflict markers name the entity and a confidence level,
and `weave explain` / `weave check` inspect a merge. It supports JSON, YAML, TOML, XML, **CSV**, Markdown, EDN and
others. `weave-set` attributes mark containers whose order doesn't matter, so insertions merge as a union. Files over
1 MB, unknown types, or a 5 s timeout fall back to line merge. Setup is `weave setup`, which writes `merge=weave`
rules to `.gitattributes` (or `--local` / `--global`), the driver `weave-driver %O %A %B %L %P`, and a jj
`merge-tools` block ([Weave README](https://raw.githubusercontent.com/Ataraxy-Labs/weave/main/README.md),
[GitHub](https://github.com/Ataraxy-Labs/weave)). Its benchmark of 31 synthetic scenarios (31/31 clean, against git
15/31 and Mergiraf 26/31) is self-reported and unverified.

**Applying it to a gram file.** Weave would need a gram grammar and entity rules, compiled in. Its **1 MB limit is a
problem**: 100k gram elements is roughly 5–15 MB (an estimate), so a single large file would always fall back to line
merge. Weave fits only if gram is split into files under 1 MB. Asks of users: install and setup.

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Entity-level and set-union merges, if installed and gram is supported (it isn't today). |
| R2 | 2 | Refuses cases it is unsure of. Knows nothing of graph references. |
| R3 | 2 | Markers name the entity, plus `weave explain`. |
| R4–R8 | n/a | |
| R9 | 1 | Matches by name. Claims say who is editing what (advisory). |
| R10 | 2 | Designed for agent swarms: claims, and detection of entities edited by several agents. |
| R11–R12 | n/a | |
| R13 | 1 | The 1 MB cap means a split layout is needed. |

**Copy / avoid.** Copy: conflict markers that *name the element*; set-container attributes; agent claim and
coordination tools kept separate from the data. Avoid: size caps that silently drop to line merge for normal
datasets.

---

## 8. Semantic three-way merge for data formats

### 8a. QuitStore and QuitMerge (RDF in git)

**What it is.** QuitStore ("Quads in Git") keeps RDF graphs in git as **sorted N-Triples or N-Quads, one file per
graph**, sorted with `LC_ALL=C sort -u` ([AKSW/QuitStore](https://www.github.com/AKSW/QuitStore)). It serves SPARQL
over the repository with branch and merge endpoints, using strategies such as union, ours/theirs and a three-way
merge with conflict detection ([arXiv:1805.03721](https://arxiv.org/abs/1805.03721v3)). QuitMerge is the matching
git merge driver for `*.nt` / `*.nq` ([AKSW/QuitMerge](https://github.com/AKSW/QuitMerge)). The project's slides say
git's default merge conflicts on diverged RDF at the syntax level, which is why they wrote a driver
([slides](https://www.slideshare.net/slideshow/distributed-collaboration-on-rdf-datasets-using-git-towards-the-quit-store/66453610)).

**Layers.** Layout: one triple per line, sorted, one file per named graph. This is the closest analogue to a gram
layout in this survey. Identity: a triple *is* its content (subject, predicate, object), so "editing a property" means
delete one line and add another. Blank nodes are the identity weak spot. Merge: set operations over triples. Workflow:
the store writes and git stores. Composition: concatenating files of triples is valid N-Triples, and graphs are files.

**Applying it to a gram file.** The model to borrow for layout: one element per line, sorted by id, one file per
named graph. Gram differs because a node carries many properties on one line. An RDF triple is one property, so RDF
edits never collide at the line level unless they touch the same triple, while gram edits to two properties of one
node do. That is the case where a gram-aware driver (record merge per key) earns its place.

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Sorted lines plus a set-based driver. Plain git conflicts only when insertions land next to each other in sort order. |
| R2 | 1 | No schema validation. Triple sets are always "valid". |
| R3 | 2 | A conflict is a triple. |
| R4 | 3 | One triple per line. |
| R5 | 3 | Concatenate, then `sort -u`. |
| R6 | 3 | Any line split is valid. |
| R7 | 2 | Edit = delete one line + add one line. |
| R8 | 3 | `sort -u` is the canonical form. |
| R9 | 1 | Identity is the IRI. Blank nodes are fragile. |
| R10 | 2 | Union-friendly. |
| R11 | 2 | QuitStore answers SPARQL over the repository (performance *unverified*). |
| R12 | 2 | Typed literals. RDF has no properties on relationships without reification or RDF-star. |
| R13 | ? | Not measured. |

### 8b. JSON three-way merge (IETF draft and drivers)

`draft-jurkovikj-json-three-way-merge-00` (individual draft, Experimental, updated 4 Aug 2026, expires 5 Feb 2027; no
IETF standing). It specifies a deterministic three-way merge of JSON objects member by member. Changes made on one
side win. The result is a merged value, an ordered list of conflicts with RFC 6901 paths, or a typed failure. It
**refuses arrays entirely** (`arrays_not_supported`) rather than risk silent data loss. Conflict kinds are
`concurrent_value_change`, `concurrent_type_change`, `add_add`, `source_delete_target_edit` and
`source_edit_target_delete`
([datatracker](https://datatracker.ietf.org/doc/draft-jurkovikj-json-three-way-merge/)).

**For gram:** these five conflict kinds and path-addressed reports are a ready-made **conflict vocabulary** for a gram
merge, with a path such as `node ada / property name`. The "refuse arrays rather than guess" stance matches the
strictness rule in relate-gram (CLAUDE.md, "Strictness rule"). Gram array properties should be merged as whole values.

### 8c. UnityYAMLMerge (Smart Merge)

Unity's semantic merge for scene and prefab YAML. It matches array elements by key (`set *.GameObject.m_Component
*.fileID`) or by position (`plain`). It knows Unity's type rules: exit code 3 means a conflict that depends on Unity
type rules, such as a required component. It has a premerge mode that hands only the remaining conflicts to a fallback
tool. Unity documents it as a `git mergetool`, not a `.gitattributes` driver
([Unity Smart Merge](https://docs.unity.com/en-us/engine/current/manual/get-started/project-configuration/version-control/smart-merge)).
**For gram:** declarative *array matching rules* (keyed set vs ordered list) are the same idea as Mergiraf's
commutative parents. A "type-rule conflict" class (exit 3) is the analogue of a **graph-validity conflict**: a merge
that is clean as text but breaks a graph rule. Gram needs this category.

---

## 9. difftastic and structural diff

**What it is.** A command-line diff tool that compares files by syntax (tree-sitter) rather than by line
([difftastic](https://difftastic.wilfred.me.uk/)). It plugs into git as an external diff: `diff.external = difft`, or
per command with `git -c diff.external=difft diff`. `show` and `log -p` need `--ext-diff`. It can also run as
`difftool`. Git 2.43.1 and earlier can crash with external diffs when file permissions change
([difftastic git](https://difftastic.wilfred.me.uk/git.html)). It does diffs only, not merges (the docs don't mention
merging). Adding a language means adding a tree-sitter parser to difftastic and recompiling (from general knowledge;
*unverified* in the pages read).

**Applying it to a gram file.** Add tree-sitter-gram to difftastic (a pull request), or ship
`relate-gram diff A B` as a `diff.external` command that prints element- and property-level changes
("ada.name: Ada → Ada L."). Asks of users: optional config. It never changes the files.

| # | Score | Justification |
|---|---|---|
| R3 | 2 | Makes reviewing conflicts and merges clearer. Optional. |
| R7 | 2 | Shows a one-field change as one token, even inside a long line. Optional. |
| others | n/a | Diff only. |

**Copy / avoid.** A semantic diff is the cheapest upgrade with the biggest payoff for review. It lessens the cost of
long single-line records, because the line diff stays local and the token diff shows the field.

---

## 10. Cross-system lessons

1. **Layout does most of the work, and plain git is the baseline that matters.** Every serious data-in-git system
   (QuitStore, CHANGELOG with union, lockfiles) starts from one record per line and a stable order. Gram should too:
   one top-level element per line, sorted by id, a canonical form from `normalize`. Merge drivers are a second layer.
2. **The failure that kills agent workloads is adjacent insertion, not real conflict.** Git conflicts when two
   branches append at the same point. Fixes, from cheapest: (a) sorted placement, so new elements scatter by id;
   (b) `merge=union`, which needs no install and is versioned, plus a strict loader to catch two definitions of one
   id; (c) many small files (append = new file); (d) a semantic driver.
3. **`merge=union` plus a strict loader is a surprisingly strong plain-git design.** Gram already rejects a second
   definition of an id. With one element per line, union turns every real conflict into a loud, located load error
   (two definitions of `ada`) instead of markers. A `relate-gram fix`-style resolver could then offer
   "keep ours/theirs/merge per property". Caveats: needs re-sorting after the merge; hosted PR merges may not apply
   it (*unverified*, see 1a); and deletes on one branch plus edits on the other can come back silently.
4. **Custom drivers are opt-in by construction.** `.gitattributes` is versioned but the driver command is per-user
   config. Without the binary, git falls back to its normal merge. That is exactly the "upgrade, not requirement"
   property the project wants, provided the fallback (lessons 1–3) is already good. Hosted PR merge buttons don't run
   custom drivers, and jj ignores `.gitattributes`, so a gram tool must also register as a jj `merge-tools` entry and
   offer a `solve`-style command for files that already have markers.
5. **Describe merges declaratively: commutative parents plus signatures.** Mergiraf's vocabulary maps onto gram: the
   top level is an unordered set keyed by element id, a `record` is an unordered map keyed by property key, and an
   `array` is ordered and atomic. A gram profile for Mergiraf is feasible with the same tree-sitter 0.27. Making
   `label` a visible node in tree-sitter-gram would let labels merge as a set. Weave's 1 MB cap and Mergiraf's
   unknown scaling argue against relying on generic tools for 100k-element single files.
6. **Graph validity is its own conflict class.** No generic tool knows that a relationship points at a node deleted
   on the other branch. Unity (exit 3) and the JSON draft (`source_delete_target_edit`) show how to name such
   classes. A gram merge (or post-merge `check`) should report at least: property conflict, label conflict,
   add/add id collision, delete/modify, and **dangling endpoint**. Refuse to guess on arrays.
7. **Conflicts as data (jj) beats conflicts as blockers for swarms.** Let a merged result carry its conflicts so work
   can continue and someone resolves them later. For Relate, the analogue is a load mode that quarantines conflicting
   or duplicate definitions instead of aborting.
8. **CRDTs (Automerge, Loro) and patch theory (Pijul) give the right *rules* but the wrong *storage*.** Their
   guarantees come from ids independent of position and from operation logs. Gram element ids already give the first.
   Their binary or operation-log forms fail hand editing. Use their rules (add-wins sets, per-key registers,
   collision-free ids) as the policy inside an optional driver. Optionally use an append-only operation log, which
   merges cleanly under union, for swarm *coordination*, kept out of the data.
9. **Semantic diff is the cheapest upgrade.** A `relate-gram diff` usable as `diff.external` (or a difftastic grammar)
   makes long one-line records reviewable at field level without changing the format.
10. **Regenerate rather than merge, where data is derived.** This is the lockfile lesson. Anything Relate can derive,
    such as indexes, embeddings or digests, should not be in the merged files at all.
