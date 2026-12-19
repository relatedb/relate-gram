# Survey track 05: declarative "X as code" systems, overlays and layers

Systems: Universal Scene Description (USD), Kustomize, Atlas, Prisma Migrate, Terraform/OpenTofu, Nix flakes.
USD comes first and gets the most room, because it is the one system here that builds one dataset from many separately
edited text files with a written rule for which file wins. The others teach narrower lessons, mostly about identity
and about which files should never be hand edited.

Research date: 2026-12-19. Claims are cited. Anything I could not confirm from a source is marked *unverified*.

---

## 1. Universal Scene Description (OpenUSD)

**What it is.** USD is Pixar's scene description format and composition engine, now an open standard (OpenUSD,
governed by the Alliance for OpenUSD). Pixar describes it as "the core of Pixar's 3D graphics pipeline". One of its
stated goals is to let many artists work on the same assets and scenes. Each artist works in "their own file (called a
Layer)", and stronger layers override weaker ones without erasing the weaker layers' work
([intro](https://www.openusd.org/dev/intro.html)). USD has a text form (`.usda`), a binary form (`.usdc`) and a
packaged form (`.usdz`) ([intro](https://www.openusd.org/dev/intro.html)).

### 1.1 Composition rules in enough detail to judge borrowing them

Terms first, all from the [OpenUSD glossary](https://openusd.org/release/glossary.html):

- **Layer**: one file of scene description.
- **PrimSpec**: "uncomposed prim in a layer", meaning one layer's contribution to one element.
- **Opinion**: each value a layer authors is "an *opinion* for that object". Several layers can hold opinions about
  the same prim or attribute.
- **Prim**: the element (a node, roughly). It is identified by its **Path** in a hierarchical **namespace**, for
  example `</World/Chair>`. Namespace is "the set of prim paths that provide the identities for prims".
- **Stage**: the composed result. A stage "always presents the composed view".
- **Specifier**: `def` defines a prim. `over` is "the 'weakest' of the three specifiers": it adds opinions without
  defining anything. `class` is an abstract template that traversal skips. A prim that only has `over` opinions is
  composed but not visited by default traversal. So an override of a prim that nobody defines does not make a phantom
  prim appear.

**Rule 1: the layer stack, strongest first.** A layer lists its `subLayers`. The LayerStack is the root layer plus
all sublayers gathered recursively, depth first, with the root "as first and strongest"
([glossary](https://openusd.org/release/glossary.html)). Within a `subLayers` list the first entry is strongest and the
last is weakest ([NVIDIA, what are sublayers](https://docs.nvidia.com/learn-openusd/latest/creating-composition-arcs/sublayers/what-are-sublayers.html)).
A session layer, which is scratch space that `Save` never writes, sits above the root
([glossary](https://openusd.org/release/glossary.html)). One way to picture it:

```usda
#usda 1.0
(
    subLayers = [
        @agent-17.usda@,     # strongest sublayer
        @review-fixes.usda@,
        @base.usda@          # weakest
    ]
)
```

**Rule 2: per-value "strongest opinion wins".** Attributes and metadata resolve value by value: the result comes from
"the strongest PrimSpec" that has a value ([glossary](https://openusd.org/release/glossary.html)). Two layers that set
*different* attributes of one prim both take effect. Two layers that set the *same* attribute never produce a conflict:
the stronger layer wins quietly. USD has no notion of a merge conflict at all. Strength order settles every
disagreement.

**Rule 3: blocks.** A stronger layer can author a "block" (a `None` opinion) that makes an attribute look unauthored,
and a still stronger layer can override the block ([glossary](https://openusd.org/release/glossary.html)). This is how
a layer removes a property it did not author.

**Rule 4: list editing for list-valued fields.** Relationship targets, attribute connections, composition arcs and
`apiSchemas` are list-edited, not replaced. Each layer authors operations, and they are applied from the weakest layer
to the strongest ([NVIDIA, list editing](https://docs.nvidia.com/learn-openusd/latest/beyond-basics/list-editing.html)):

```usda
over "Team" {
    prepend rel members = </D>     # add at the front
    append  rel members = </E>     # add at the back
    delete  rel members = </B>     # remove what a weaker layer added
}
```

An explicit list (`rel members = [</X>, </Y>]`) resets everything weaker. Deleting an item that is not there is not an
error ([glossary](https://openusd.org/release/glossary.html)). `subLayers` itself is *not* list-edited, so a stronger
layer cannot remove a weaker layer's sublayer
([NVIDIA, list editing](https://docs.nvidia.com/learn-openusd/latest/beyond-basics/list-editing.html)).

**Rule 5: deletion is deactivation.** A layer cannot delete a prim that a weaker layer defines. It sets
`active = false`, and the prim and its descendants are no longer composed. A stronger layer can set `active = true`
again ([glossary](https://openusd.org/release/glossary.html);
[NVIDIA, active and inactive prims](https://docs.nvidia.com/learn-openusd/latest/beyond-basics/active-inactive-prims.html)).
Trying to delete such a prim in tools fails ("Cannot remove ancestral prim"), and the usual advice is to deactivate it
instead ([NVIDIA forum](https://forums.developer.nvidia.com/t/how-to-delete-prim/345447)). So a deletion is a tombstone
opinion, and the tombstone itself composes like any other opinion.

**Rule 6: LIVRPS across arcs.** Besides sublayers, a prim can pull in content through arcs: Inherits, VariantSets,
Relocates, References, Payloads and Specializes. Within a layer stack these are ranked Local, Inherits, VariantSets,
Relocates, References, Payloads, Specializes, and Specializes is the weakest
([glossary](https://openusd.org/release/glossary.html)). References and payloads graft another file's subtree in at a
path. Composition translates the paths, so queries always see stage paths
([glossary](https://openusd.org/release/glossary.html)). Relocates rename a namespace location. They forbid
conflicting moves, and the old source path stops being valid ([glossary](https://openusd.org/release/glossary.html)).

**Rule 7: edit targets and flattening.** An EditTarget chooses which layer receives new opinions when a tool edits
the composed stage ([glossary](https://openusd.org/release/glossary.html)). Flatten "bake[s] down the composition" into
a single layer with no arcs, and it costs memory and compute ([glossary](https://openusd.org/release/glossary.html)).

### 1.2 USD against the five layers

1. **Layout.** One file per contributor or department, plus a thin root file that lists them in strength order. Each
   file is sparse: it holds only that contributor's opinions. `.usda` writes one property per line inside braces, so a
   one-value change is a one-line diff. Prim definitions span several lines with nested braces, so line tools do not
   see whole records.
2. **Identity.** Identity is a hierarchical path. Everyone who means `/World/Chair` writes that path, so two layers
   agree on identity without any coordination. A rename is costly: it takes relocates or rewriting every reference.
   Two layers that create the same path do not collide. Their opinions merge into one prim, which can be what you
   want or an accident.
3. **Merge.** No text merge is needed when each writer owns a layer. Composition is a deterministic, order-defined
   merge that runs on every read. It never conflicts. Disagreements are settled by strength, silently. Inside one
   layer that two people both edit, `.usda` is plain text and git merges it line by line, with the usual hazards
   (*unverified* how studios handle this. I found no published git workflow for `.usda`, and studio pipelines usually
   use asset-management systems instead of git merges).
4. **Workflow.** Tools such as Maya, Houdini and Katana write layers through edit targets. People can and do read and
   patch `.usda` by hand. The stage is always derived and nobody edits it directly.
5. **Composition.** This is USD's core. Union happens through sublayers and references, overrides through `over`,
   removal through blocks and `active = false`, and list fields compose through list ops.

### 1.3 Rubric

| # | Score | Justification |
|---|---|---|
| R1 False conflicts | 3 | One layer per writer means no shared lines. Composition merges fields and list items per value. |
| R2 Silent damage | 1 | Composition never fails, so a stronger opinion silently hides a weaker one. Relationships to deactivated or missing prims compose without error. |
| R3 Conflict legibility | 1 | There are no conflicts to read. Tools can show the opinion stack for an attribute, but nothing tells you that a disagreement happened. |
| R4 Line tools | 1 | `.usda` nests prims in braces. Grep finds properties but not whole prims. |
| R5 Composition | 3 | Composition is the core feature. A root file listing the parts gives their union with defined precedence. Plain concatenation of two `.usda` files is not valid (*the header appears twice*). |
| R6 Division | 2 | Splitting along prim subtrees into sublayers or references works, but someone has to author the arcs. |
| R7 Diff locality | 3 | One attribute per line. |
| R8 Canonical stability | 2 | The USD library writes deterministically, *unverified* for byte stability across versions. |
| R9 Concurrent identity | 2 | Paths are agreed by convention, so there are no collisions, but there is also no protection from accidental merges. Renames are costly. |
| R10 Parallel agents | 3 | Each writer gets its own layer. Adding one is a one-line change to the layer list, and composition cost grows with the number of opinions. |
| R11 Query from files | 3 | The stage is composed straight from the files. Payloads allow lazy loading. |
| R12 Fidelity | 3 | Typed attributes, relationships, metadata. |
| R13 Size in git | 2 | Text is fine for sparse layers. Heavy data usually goes in `.usdc` binary (*unverified* as general studio practice). |

### 1.4 What gram/Relate could borrow from USD

- **Overlay graph = sublayer.** A graph made from an ordered list of gram files, strongest first, where each file holds
  sparse opinions about elements identified by gram identifier. This fits the plan for overlay graphs and named graphs
  well. Each agent writes its own overlay file, and combining overlays is composition, not git merging. That gives R1
  and R10 by construction.
- **Separate defining from overriding.** relate-gram today treats a second definition of an identifier as an error
  (CLAUDE.md, Identity). In USD a second layer's opinion on the same path is ordinary. A gram overlay needs an
  explicit marker that distinguishes "I define `ada`" from "I add opinions to `ada`" (an annotation such as `@over`, a
  file-level role in the header record, or the `@of`-style convention from the annotations extension). USD's rule that
  an `over` with no `def` anywhere is not visible protects against typos that would otherwise create new nodes.
- **Per-property strongest-wins, plus a block.** It maps cleanly onto property graphs. Gram needs a way to say
  "remove this property" in an overlay. Cypher `null` already means "absent", so `{age: null}` could serve as the
  block.
- **Labels as list-edited sets.** Labels on a node are a set, so prepend and append collapse to "add", and USD's
  `delete` gives "remove label". A relationship's single type is a scalar, so strongest wins.
- **Deletion is a tombstone opinion.** A layer deletes with `active = false`, not by removing text. The tombstone is
  itself an opinion, so a stronger layer can bring the element back, and the delete survives merges as an added line.
  Decide what happens to relationships whose endpoint is deactivated. USD composes them silently, and Relate should
  probably drop them and report it (R2).
- **Relationships are elements, not lists.** In USD a relationship is a list-valued property of one prim. In a
  property graph a relationship is a first-class element with its own identifier and properties. So
  `(a)-[r:KNOWS]->(b)` in an overlay is either a definition or an opinion on `r`, the same as a node. USD's list ops
  do not carry over to relationships directly. They carry over to labels and to array-valued properties, if those are
  ever list-edited rather than replaced.
- **Report contested opinions.** USD's weak spot is R2: the stronger layer always wins, without telling anyone. A gram
  composer should be able to list every property set to different values by more than one layer ("contested
  opinions"), as a lint or a CI check. That turns USD's silent resolution into a readable conflict report without
  making composition fail.
- **Flatten = export.** `relate-gram export` of a composed graph is USD's Flatten: one canonical file without overlays.
  An agent's overlay can later be "folded" into the base this way.
- **Session layer = scratch overlay.** An agent could keep an uncommitted overlay for experiments, like a session
  layer.
- **Avoid hierarchical path identity.** Gram identifiers are flat, which is better for graphs. Paths make renames and
  moves expensive in USD (relocates).

---

## 2. Kustomize

**What it is.** Kustomize builds Kubernetes manifests from a base directory and overlays without templates. A
`kustomization.yaml` lists `resources`, then generators, transformers and validators, in an order that "is relevant
and respected". A kustomization that points at another directory is an *overlay*, and the directory it points at is a
*base* ([kustomization reference](https://kubectl.docs.kubernetes.io/references/kustomize/kustomization/)).

**Layers.**
1. *Layout*: one resource per YAML document. A directory per environment holds only patches.
2. *Identity*: a resource is keyed by {namespace, group, version, kind, name}. Adding a second resource with an ID
   that is already registered is an error unless its behavior is declared `merge` or `replace`
   ([resmap API](https://pkg.go.dev/sigs.k8s.io/kustomize/api/resmap)).
3. *Merge*: strategic merge patch. A list field whose patch strategy is `merge` matches its items by a merge key (for
   example `containers` by `name`), so a patch adds or updates one item instead of replacing the list
   ([kubectl patch task](https://kubernetes.io/docs/tasks/manage-kubernetes-objects/update-api-object-kubectl-patch/)).
   Directives such as `$patch: delete` remove a keyed item (from general knowledge, *unverified* against the page,
   which was cut off before that section). JSON 6902 patches are the path-based alternative.
4. *Workflow*: hand-written YAML. `kustomize build` composes on every read. Output is never committed.
5. *Composition*: a base plus overlays in a tree. An overlay changes or removes base resources by ID.

| # | Score | Justification |
|---|---|---|
| R1 | 3 | Overlays in separate files. Keyed list merge avoids whole-list replacement. |
| R2 | 2 | A duplicate ID is a hard error unless declared. A patch whose target is missing fails (*unverified* for every case). |
| R3 | 2 | Errors name the resource ID. |
| R4 | 1 | Multi-line YAML documents. |
| R5 | 2 | Directory composition works. Concatenated YAML streams are valid, but a duplicate ID fails. |
| R6 | 3 | One resource per document splits cleanly. |
| R7 | 3 | One field per line. |
| R8 | 2 | Build output is deterministic. Input formatting is up to people. |
| R9 | 2 | Names are agreed by convention. No rename support. |
| R10 | 2 | One overlay per variant, but overlays form a tree, not a free stack. |
| R11 | n/a | It is a build step, not a query engine. |
| R12 | 2 | YAML typing is weak. Kubernetes schemas restore it. |
| R13 | 3 | Small text files. |

**Copy:** identity-keyed merge of collections (the merge key is the gram identifier). Make a duplicate definition an
error unless an explicit `merge` or `replace` intent is declared. Use a `$patch: delete`-style tombstone. **Avoid:**
patch strategies that depend on knowing a schema (strategic merge needs Kubernetes struct tags). Gram's rule should be
the same for every label.

---

## 3. Atlas (schema as code)

**What it is.** Atlas manages database schemas as code. Either it applies a desired schema directly (declarative), or
it generates a directory of versioned migration files. A migration directory carries `atlas.sum`. Its first line is a
checksum of the whole directory, and each following line holds one file's checksum, built as "a reverse, one branch
merkle hash tree" ([integrity file](https://atlasgo.io/concepts/migration-directory-integrity)).

**Concurrent branches.** Two branches that each add a migration "conflict in two places" in `atlas.sum`: the directory
sum and the appended last line. The conflict is how parallel creation gets noticed. If someone resolves it wrongly, the
next Atlas command reports a checksum mismatch. The recommended fix is to keep both records, run
`atlas migrate rebase` to reorder onto the latest history, fix logical conflicts, and then run `atlas migrate hash`. A
CI action (`migrate/autorebase`) can do the file-level part, while `migrate/lint` catches logical conflicts
([integrity file](https://atlasgo.io/concepts/migration-directory-integrity)). The conflict is a side effect of the
hash design that Atlas then uses as a signal, rather than a separate detector.

**Layers.** 1 Layout: one SQL file per migration plus `atlas.sum`. 2 Identity: file name (timestamp) and order. 3
Merge: guaranteed conflict on `atlas.sum`, resolved by a tool. 4 Workflow: migrations are generated and hand-reviewed,
and the sum is always generated. 5 Composition: linear history only.

| # | Score | Justification |
|---|---|---|
| R1 | 0 | Every parallel addition conflicts, by design. |
| R2 | 3 | A bad resolution is caught on the next run. |
| R3 | 2 | The conflict is always in the same place. Its meaning is explained in the docs. |
| R4 | 2 | SQL files are line-oriented. The sum file is opaque. |
| R5 | 1 | Directories combine only after a rebase. |
| R6 | 1 | History is linear. |
| R7 | 2 | A schema change adds a new file, and the sum changes too. |
| R8 | 3 | Hashes are deterministic. |
| R9 | 1 | Ordering collisions need a rebase. |
| R10 | 0 | Cost grows with the number of concurrent writers. |
| R11 | n/a | |
| R12 | n/a | |
| R13 | 3 | Small. |

**Copy:** a cheap integrity check that CI can run (R2). **Avoid:** any single file that every change touches, such as
a global manifest, checksum, counter or "last ID". It turns every pair of parallel branches into a conflict, which is
the exact opposite of R1 and R10. If gram needs integrity data, keep it per file or compute it in CI, never in a
shared file.

---

## 4. Prisma Migrate

**What it is.** Prisma's migration tool for its ORM. Up to Prisma ORM 7, migrations were "timestamped SQL directories"
applied "in name order" ([migration graph, v8 docs](https://www.prisma.io/docs/orm/v8/migrations/the-migration-graph)).
`migrate dev` replays the history in a temporary *shadow database* to detect drift. It asks to reset the development
database on "migration history conflicts caused by modified or missing migrations" or on drift
([v7 dev and production](https://www.prisma.io/docs/orm/v7/prisma-migrate/workflows/development-and-production);
[shadow database](https://www.prisma.io/docs/orm/prisma-migrate/understanding-prisma-migrate/shadow-database)).

**Prisma ORM 8 (release candidate) changes the model.** Each migration's `migration.json` records the contract hash it
starts `from` and the one it ends `to`, so "migrations are linked to each other rather than ordered by time"
([migration graph](https://www.prisma.io/docs/orm/v8/migrations/the-migration-graph)). The directory timestamp is "for
humans; nothing depends on it", and two developers "can plan migrations from the same state on separate branches and
merge without renaming anything". After a merge the graph has two tips. One merge migration is planned from each tip,
giving a diamond. Generated files (`contract.json`, the `db.json` ref) still conflict and are regenerated or resolved
by taking either side ([team development](https://www.prisma.io/docs/orm/prisma-migrate/workflows/team-development)).

**Layers.** 1 Layout: a directory per migration. 2 Identity: earlier by timestamp and order, now by content hash of
the before and after states. 3 Merge: earlier a reset prompt, now a DAG with explicit merge migrations. 4 Workflow:
generated, then reviewed. 5 Composition: history branches and joins like git.

| # | Score | Justification |
|---|---|---|
| R1 | 2 | In v8, migration directories never collide. Generated files conflict and get regenerated. Earlier versions score 1. |
| R2 | 3 | `migration check` verifies hashes and the graph offline. |
| R3 | 2 | `migration status` reports "more than one end". |
| R4 | 2 | SQL files. |
| R5 | 2 | Union of directories, then a merge migration. |
| R6 | 1 | |
| R7 | 2 | |
| R8 | 3 | Content hashes. |
| R9 | 3 | Content-addressed edges cannot collide. |
| R10 | 2 | One merge migration per join. |
| R11 | n/a | |
| R12 | n/a | |
| R13 | 3 | |

**Lesson:** Prisma moved from an ordered log (which breaks under branching) to a graph of content-addressed states
(which merges). For gram this argues for *state-based* files (the graph as it is) over *operation logs* (a list of
changes). If change history is ever recorded, key each change by the state it applies to, not by its position.

---

## 5. Terraform / OpenTofu

**What it is.** Infrastructure as code. `.tf` files declare desired resources, and a separate *state* file records
which real-world object each resource address refers to. The state is JSON, but the docs say "Do not directly edit
this file". Changes go through `terraform state` commands, and the state format "is subject to change"
([state](https://developer.hashicorp.com/terraform/language/state)). State exists to "map real world resources to your
configuration", to keep metadata and for performance. Teams keep it in a remote backend with locking rather than in
git ([state](https://developer.hashicorp.com/terraform/language/state)). OpenTofu, the open-source fork, uses the same
model (*not separately verified here*).

**Renames.** A `moved { from = ..., to = ... }` block in code tells Terraform to rename the object in state instead of
destroying and recreating it. HashiCorp recommends to "retain all historical `moved` blocks" and to chain them for
repeated renames
([refactoring](https://developer.hashicorp.com/terraform/language/modules/develop/refactoring)).

**Layers.** 1 Layout: hand-written `.tf` plus a machine state file. 2 Identity: the resource address in code, mapped
to provider IDs in state. Renames are recorded in code as `moved`. 3 Merge: code merges like code. State is never
merged; it is locked. 4 Workflow: humans write code, and the tool alone writes state. 5 Composition: modules.

| # | Score | Justification |
|---|---|---|
| R1 | 2 | Code merges fine. State is serialized by locking, not merged. |
| R2 | 2 | `plan` shows the effect before apply. |
| R3 | 2 | The plan diff is per resource. |
| R4 | 1 | HCL blocks span lines. State is opaque. |
| R5 | 2 | Modules compose. Duplicate addresses are errors. |
| R6 | 2 | |
| R7 | 3 | For code. |
| R8 | 2 | `terraform fmt`. |
| R9 | 2 | Addresses are agreed by convention. `moved` records renames. |
| R10 | 1 | The state lock serializes writers. |
| R11 | n/a | |
| R12 | 2 | |
| R13 | 3 | |

**Copy:** `moved` blocks as a durable, chainable rename record kept *in the hand-edited files*, so a rename on one
branch is still understood by a merge with another branch that uses the old name. **Avoid:** any second file that
holds the real truth and must not be edited. In Relate's case, the database is Terraform's state: it must be
rebuildable from the files and must never become the source of truth.

---

## 6. Nix flakes (`flake.lock`)

**What it is.** Nix flakes pin their inputs in `flake.lock`, "a UTF-8 JSON file" holding a graph of nodes, with a
`root`, per-node `inputs`, `original` and `locked` (revision plus `narHash`) entries
([nix flake manual](https://nix.dev/manual/nix/2.28/command-ref/new-cli/nix3-flake.html)). Nix "will automatically
generate and use" it, and it is changed with `nix flake lock` and `nix flake update`
([same](https://nix.dev/manual/nix/2.28/command-ref/new-cli/nix3-flake.html)). Node labels are arbitrary.

**Layers.** 1 Layout: one generated JSON file. 2 Identity: input names. Node labels are arbitrary. 3 Merge: conflicts
in the lock are usually resolved by regenerating it (*unverified* as documented practice; it is common advice). 4
Workflow: humans edit `flake.nix`, and the tool writes the lock. 5 Composition: `follows` merges shared inputs.

| # | Score | Justification |
|---|---|---|
| R1 | 1 | Concurrent updates conflict on the same keys. |
| R2 | 2 | Hashes catch corruption on use. |
| R3 | 2 | The conflict is in the named input's block. |
| R4 | 1 | Nested JSON. |
| R5 | 0 | Two lock files cannot be concatenated. |
| R6 | 0 | |
| R7 | 2 | A few lines per input. |
| R8 | 3 | Generated deterministically. |
| R9 | 1 | Arbitrary node labels can shift between generations (*unverified*). |
| R10 | 1 | |
| R11 | n/a | |
| R12 | n/a | |
| R13 | 3 | |

**Lesson:** a generated file is acceptable in git only if a conflict in it can be resolved by regenerating it from the
hand-edited files. Gram derivatives such as indexes, digests or embeddings should follow that rule or stay out of git.

---

## Cross-system lessons

1. **Composition can replace merging.** USD and Kustomize avoid text merges by giving each writer its own file and
   composing on read with a written precedence rule. For agent swarms this is the strongest pattern in this track:
   adding a writer means adding a file, and git never sees two writers on one line (R1, R10).
2. **But composition that never fails hides damage.** USD's strongest-wins rule is silent. Borrow it, and add a
   "contested opinions" report and checks for dangling relationships, so silent resolution becomes something a person
   can review (R2, R3).
3. **Separate defining from overriding.** USD's `def` and `over`, and Kustomize's "duplicate ID is an error unless
   `merge`/`replace` is declared", both make intent explicit. relate-gram's current "second definition is an error"
   rule should stay for definitions, with a separate override form for overlays.
4. **Delete with tombstones.** USD's `active = false` and Kustomize's `$patch: delete` are additions, not removals, so
   they merge and compose cleanly.
5. **Keyed collections, not positional ones.** Strategic merge by key, USD list ops by path, and Prisma v8 content
   hashes all succeed because items are matched by identity, not position. Labels can be keyed sets. Relationships are
   keyed elements.
6. **No shared hot spots.** Atlas's `atlas.sum` shows that a single file every change touches guarantees conflicts.
   Avoid global manifests, counters and directory checksums in the hand-edited tree. If a root file lists the
   overlays, adding an overlay is a one-line change, and a merge driver or sorted order keeps concurrent additions
   apart.
7. **State over logs.** Prisma left its ordered history behind for a content-addressed graph. Gram files should
   describe the graph as it is, not a list of operations.
8. **Record renames in the data.** Terraform's chained `moved` blocks are a working pattern for renames that survive
   merges with branches that still use the old name.
9. **Machine-only files must be regenerable.** Terraform state and `flake.lock` show the cost of a file people must not
   edit. Relate's database should be a derived artifact, like a lock file, rebuildable from the gram files at any time.

## Sources

- https://www.openusd.org/dev/intro.html
- https://openusd.org/release/glossary.html
- https://docs.nvidia.com/learn-openusd/latest/composition-basics/layers.html
- https://docs.nvidia.com/learn-openusd/latest/creating-composition-arcs/sublayers/what-are-sublayers.html
- https://docs.nvidia.com/learn-openusd/latest/beyond-basics/list-editing.html
- https://docs.nvidia.com/learn-openusd/latest/beyond-basics/active-inactive-prims.html
- https://forums.developer.nvidia.com/t/how-to-delete-prim/345447
- https://kubectl.docs.kubernetes.io/references/kustomize/kustomization/
- https://kubernetes.io/docs/tasks/manage-kubernetes-objects/update-api-object-kubectl-patch/
- https://pkg.go.dev/sigs.k8s.io/kustomize/api/resmap
- https://atlasgo.io/concepts/migration-directory-integrity
- https://www.prisma.io/docs/orm/v8/migrations/the-migration-graph
- https://www.prisma.io/docs/orm/prisma-migrate/workflows/team-development
- https://www.prisma.io/docs/orm/v7/prisma-migrate/workflows/development-and-production
- https://www.prisma.io/docs/orm/prisma-migrate/understanding-prisma-migrate/shadow-database
- https://developer.hashicorp.com/terraform/language/state
- https://developer.hashicorp.com/terraform/language/modules/develop/refactoring
- https://nix.dev/manual/nix/2.28/command-ref/new-cli/nix3-flake.html
