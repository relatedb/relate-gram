---
id: ADR-020
title: The Strict Check
status: accepted
rfcs: [RFC-009]
created: 2026-12-20
---

# ADR-020: The Strict Check

> Amended 2026-12-23: plain `check` no longer prints `id.reference-only` (ADR-001, section 2.3); `load` does, and the strict check reports the case as `id.undefined-reference`.
>
> Amended 2026-12-30 by ADR-024: as an input to `sum`, `merge` or `part`, a layout directory's root file also contributes its other record keys as the graph's header record.
>
> Amended 2026-12-30 (section 8): a graph read from several files has one header record. A second one is an error that says how to repair it.

> Amended 2027-01-01 by ADR-025: `check --join` no longer takes `--tags`, and the data rules for strings and tags apply to every input (ADR-025, sections 2.1 to 2.3).

## 1. Context

A gram graph kept in git is merged as text, and a text merge cannot see what the text means. Two branches can merge without a conflict into a graph that is wrong:

- one branch deletes a node and the other adds a relationship that ends at it;
- one branch renames a node's identifier and the other writes a reference to the old one;
- two branches each define the same identifier.

Today `relate-gram check` cannot catch the first two, for two reasons. It reads one file at a time, so a graph divided into several files (the layout RFC-009 recommends) looks full of undefined references in every file. And a node that is only referenced and never defined is, by the load rules (ADR-001, section 2.3), not an error: the loader creates an empty node and lists the identifier in an `id.reference-only` warning, and `check` accepts it without a word. Gram reads a bare `(a)` as declaring the node, and files of toy elements such as `()` and `(a)` are ordinary interchange. That is the right behaviour for an imported file, and the wrong one for a merge result in a stored graph, where an empty node is exactly the silent damage to detect: the strict rules belong to graphs kept in files, not to the interchange of gram. A relationship that is only referenced is already an error (`id.rel-never-defined`), since it has no type.

The merge scenarios measured for RFC-009 (the suite in `design/notes/2026-12-19-relate-gitops.md`, run in SPIKE-010 to SPIKE-015) show that a check with these cross-file findings removes every silent-damage case but one. In that case one branch changes a relationship's type while the other sets a property on the same relationship. The merged text is valid, and nothing in it shows that two edits met.

The check has to run in three places: a person's shell after a merge, a git hook, and a continuous-integration job (hosting services merge without running any local tool, so the job is where a bad merge is stopped). It therefore needs a stable exit status and diagnostics that name the file, line and column, as `check` already does (ADR-009).

The parent RFC (RFC-009, section 5.3) says what the check must find and leaves the rest to this decision: which findings are errors, where it runs, and whether a relationship's type is part of its identity (its question 7.13).

## 2. Decision

### 2.1 The join flag

`relate-gram check --join INPUT...` reads every input as one graph and applies the rules of 2.3 across all of them. Without `--join`, a file input (or `-`) is checked alone, as it is today, and no new diagnostic appears; a directory input is read as one graph, as section 7 says. The flag is the only switch; there is no environment variable or configuration file (ADR-009, section 2.2).

An `INPUT` is a file, `-` for standard input (at most once), or a directory. A directory contributes every `*.gram` file below it, in the byte order of the relative paths, skipping entries whose name starts with a dot (`.git`, `.relate`) and not following symbolic links. A file that is not gram is not read, and a directory with no gram file is a usage error. A directory input read without `--join` is a graph of its own (section 7). The `file.kind` check applies to every file as it does in a load, with one recognised kind (the next paragraph).

A directory that holds a `root.gram` at its top whose record has the kind `composite-property-graph` is a layout directory (ADR-022, section 2.2; ADR-003, section 2.3). That file is read as the description of the layout and not as part of the graph: it has no elements, it is not checked by `file.kind`, and its properties `kind`, `partition` and `files` are not reported as unstored. Any other record property in it is reported as ADR-003 requires. A `root.gram` below the top, or one with another kind, is an ordinary file. The properties of the record are not validated here; the storage rules do that (section 7; ADR-022, section 2.6). A root file named as an `INPUT` on its own is read alone and fails as ADR-003 section 2.3 says.

`--join` takes `--require-ids` (2.5) and the existing options `--tags`, `--max-errors`, `--extension` and `-q`. `--require-ids` is an option of `check` with or without `--join`; on any other command it is a usage error.

`--node-id-property` and `--relationship-id-property` together with `--join` are a usage error (exit status 2). With identity from a property, a gram identifier resolves references within its own file only (ADR-001, section 2.10), so a reference in one input to an element defined in another has no meaning, and the cross-file rules of 2.2 would have nothing to check. Files meant to be checked as one graph use `@id` identity. The restriction can be lifted by a later decision, for example by allowing the options and reporting an identifier that differs from the property's value as an error (RFC-009, question 7.18).

### 2.2 One identifier space

Under `--join` the files are the pieces of one graph in one identifier space (ADR-001, section 2.1). Each file is read and planned as `check` does now, and the plans are then combined by identifier:

- An identifier's kind is fixed by its first appearance across the files, taken in input order. A later appearance as the other kind, in the same file or another, is `id.kind-conflict`, reporting both positions with their files.
- A node or relationship has at most one definition across all the files. A second definition in another file is `id.duplicate-definition`, reporting both positions, even when the definitions are identical.
- Every appearance of a relationship identifier names the same start and end node as its definition (`id.endpoints-differ`), wherever the appearance is.

These are the codes the loader already uses. Their messages name the file when more than one is checked.

The per-file error for a relationship that is referenced and defined nowhere (`id.rel-never-defined`) is decided after the plans are combined, so a relationship defined in one input and referenced in another is valid. Endpoints are compared by node identifier across inputs.

### 2.3 What `--join` makes an error

| Finding | Code | Severity under `--join` |
|---|---|---|
| A node identifier that is referenced and defined nowhere in the inputs | `id.undefined-reference` (new) | error |
| An identifier defined twice across the inputs | `id.duplicate-definition` | error (already an error within one file) |
| An identifier used as both a node and a relationship across the inputs | `id.kind-conflict` | error (already an error within one file) |
| A relationship referenced and defined nowhere | `id.rel-never-defined` | error, decided after combining the inputs |
| A relationship whose endpoints differ between appearances | `id.endpoints-differ` | error, compared across inputs |
| An element with no identifier, with `--require-ids` | `id.missing` (new) | error |

`id.undefined-reference` replaces `id.reference-only` for a node that no input defines; a node referenced in one file and defined in another is neither. The message says to define the node or remove the reference, and that `(a {})` defines a node with no content (ADR-001, section 2.3).

All other diagnostics keep the severity they have in a load, so a check that passes under `--join` is one a load of the same files in order would also accept, and the resulting graph has no node that no input defines.

### 2.4 The type of a relationship

A relationship's type belongs to its definition, and the identifier alone is its identity (ADR-001, sections 2.1 and 2.4). Cypher cannot change a relationship's type, so an edit that changes it is a deletion and a creation: a new identifier on the new relationship and the old definition removed.

The check does not find a type changed in place on one branch while the other branch edits the same relationship. Both edits fall in one definition, the merged text is valid, and detecting it needs the common ancestor, which the check does not read. This is the one case the check leaves to a merge driver (a program git calls to merge files of one type, which receives the common ancestor; a later decision) or to review. The merge-scenario script records it as an expected miss, so it stays visible.

### 2.5 Requiring identifiers

`--require-ids` makes every element without an identifier an error (`id.missing`), each reported at its position. It is for files written by several parties or composed from several inputs, where a generated identifier would collide (RFC-009, section 5.2). With `--join` it applies to every input; without `--join` it applies to each file alone, which suits a pre-commit hook on staged files. Without it, anonymous elements remain valid and only produce the warning a load produces (`load.anonymous`).

### 2.6 Exit status and output

> Amended 2027-01-01: ADR-009, section 2.3, now states one exit status rule for all commands. For `check` the statuses below are unchanged.

Exit status follows ADR-009, section 2.3: 0 when there are no errors, 1 when any input has an error, 2 for a usage mistake or a problem reading an input. Under `--join` the summary line on standard output reports the number of files, errors and warnings. Diagnostics go to standard error, each rendered with its own file, line, column and source line, ordered by path and then position, so the same inputs always produce the same output.

`--max-errors` counts across all inputs, and the report says when it stopped early.

### 2.7 Where it runs

The check is a command and has no hook of its own. Three recipes are documented, and the first is the one to rely on:

- **A continuous-integration job** runs `relate-gram check DIR` on the merge result of a pull request. It is the only place hosted merges are covered.
- **A `pre-merge-commit` git hook** runs it after a clean local merge and before the merge commit is made, so a bad merge is not committed. Git does not run it for merges the user stops with `--no-commit`, and does not run it for fast-forwards.
- **By hand**, after `git merge --no-commit` or after any pull.

### 2.8 The library and the other packages

The library gains a function that checks a list of named inputs together and returns a report of its own (`SetReport`), whose diagnostics each carry the input they belong to. `check` is unchanged, and `render` is given the matching name and source.

The Rust crate gets the feature first. The Python and TypeScript packages follow after the first use of the layout (RFC-009's implementation plan, increment 5), and the conformance cases that depend on `--join` are marked as Rust-only until then.

## 3. Alternatives Considered

3.1. **Make the cross-file findings the default whenever several inputs are given.** Rejected: `check FILE...` already accepts several files and treats each alone, so scripts that pass several unrelated files would start failing. A flag leaves that behaviour as it is.

3.2. **A separate command (`verify` or `lint`).** Rejected: the work is the same read-and-plan pass as `check`, with the same options and diagnostics, and a second command would have to track every change to the first.

3.3. **Make `id.reference-only` an error in the loader.** Rejected: gram reads a bare `(a)` as declaring the node, so interchange accepts it, and a divided graph needs the other files to tell a reference from a declaration.

3.4. **A general option that turns every warning into an error.** Rejected: it would also fail on warnings that are not damage (a dropped tagged-string tag, a decimal that loses precision), and it could not tell a reference that is defined in another file from one that is defined nowhere.

3.5. **Load the files into a scratch database and inspect it.** Rejected: the loader creates an empty node for a reference with no definition, so the evidence is gone by then, and a load at 100,000 elements takes over two seconds where the check only reads and plans.

3.6. **Treat a relationship's type as part of its identity** (identity is the pair of identifier and type). Rejected: in the case the check misses, one branch changes the type and the other sets a property, and the merged relationship has the new type and the added property. An identity that includes the type would not make that visible, and it would change the identifier space that ADR-001 fixes.

3.7. **Check the merge against its common ancestor (`--base REV`).** Rejected for now: it would find the type-change case and every other two-sided edit, but it makes the check depend on git. That is the job of a merge driver, which holds the ancestor for every file it merges.

3.8. **A warning, not an error, for a reference with no definition.** Rejected: a merge that brings back a deleted node as an empty one is silent damage, and a continuous-integration job that only warns does not stop it.

3.9. **Ship the hook as a file the tool installs.** Rejected: a team chooses its hooks, and hosted merges do not run them (RFC-009, 7.4). The documented recipe is enough.

## 4. Consequences

- A graph exported today fails `--join` if it holds a node with no label and no property, because export writes it as `(n0)`, which is a reference and not a definition. The canonical form (the next decision) writes such a node as `(n0 {})`, and the merge-scenario script shows the failure on today's export until then.
- One miss is accepted and recorded: a relationship type changed on one branch while the other sets a property on the same relationship (2.4).
- A graph divided into files that is checked one file at a time still reports references to other files as warnings, as it does now. Checking a divided graph one piece at a time with those references allowed is a separate decision (RFC-009, goal G3).
- The names of files read under a directory follow the rule in section 7.11 of the RFC: a partition file called `w1.rel.gram` is read as having the kind `rel`, which `check` rejects (`file.kind`). ADR-022 settles it: partition files are named `p000.gram` and so on, with no second dot-separated part, and are read as the default kind.
- Each invocation reads every file, so its cost grows with the size of the graph. A budget for 100,000 elements is set when the check is built, using the performance test that already exists (`tests/perf.rs`) as a model.
- New diagnostic codes (`id.undefined-reference`, `id.missing`) are added to `docs/supported-gram.md`. Neither has a fix in the fixer (ADR-010, section 4): the right repair is a decision about which node was meant, not a mechanical edit.
- The Python and TypeScript packages lack `--join` until the follow-up in 2.8, so their conformance runs skip the cases that need it.
- Follow-up work this implies: the merge-scenario script and a demo (increment 1 of the implementation plan), the canonical form that writes empty nodes as definitions, the reading of the root file (section 6), and the package ports after the layout is in use.

## 5. Amendment: the flag is `--join` (2026-12-22)

The flag was first called `--strict`. `relate-gram check` is already strict about syntax and what maps to Cypher, so the name suggested a severity setting. What the flag changes is the scope of the check: the inputs are read as one graph in one identifier space. The new error for a reference with no definition, and the refusal of the identity-property options, both follow from that scope, since a single file cannot know where an identifier is defined. The flag is renamed `--join` throughout. Behaviour, codes and exit statuses are unchanged, and `--require-ids` remains a separate option (see the next paragraph). "The strict check" stays the name of the check in documents, and the module and test files keep their names. A later `--storage` option may imply `--join`, `--require-ids` and a canonical-form check (RFC-009, storage and interchange).

A second amendment, the same day: `--require-ids` no longer needs `--join`. The test looks at one element at a time and needs no other file, so the restriction only made the option appear to depend on the join. The library exposes the per-file test as `missing_ids`.

## 6. Amendment: the root file of a layout directory (2026-12-22)

ADR-022 keeps a graph as a directory with a root file of kind `composite-property-graph` (ADR-003, section 2.3). Section 2.1 now says how a directory read treats it: the file is consumed as the description of the layout, skipped by `file.kind` and its layout properties are not reported as unstored. Without this, every directory read of a layout would either fail on the root file or warn about properties that the layout uses. The diagnostic codes, exit statuses and the rules of 2.2 and 2.3 are unchanged, and the root file adds no element to the one identifier space.

## 7. Amendment: a directory is a graph; the storage rules (2026-12-23)

`--join` widens a check from one file to a whole graph, and the storage check that ADR-023 first called `check --storage` widened it again. A user who has to learn which of two overlapping flags to pass, and what each adds, is asked to learn more than the idea behind them: a file is checked alone, a directory is a graph. The decision is:

- **A directory input is read as one graph**, exactly as `--join` reads it: one identifier space, the rules of 2.2 and 2.3, the summary line of 2.6. `check DIR` and `check --join DIR` give the same result. A file input or `-` is still checked alone. Several directories are several graphs unless `--join` is given, and a mix of files and directories is one check for each file and one for each directory.
- **`--join` remains** for the one case that needs it: reading several inputs (directories, files, standard input) as one graph. It is not needed for a single directory, and the documentation shows `check DIR` first.
- **A layout directory also gets the storage rules.** A directory input whose root file has the kind `composite-property-graph` (ADR-022, section 2.2) is checked with `--require-ids`, the four identifier-shape codes of ADR-023, section 2.7, and the three layout codes of ADR-022, section 2.6. The root file already says that the directory is a graph in the storage profile, so no flag does. Any other directory gets the join rules only.
- `--node-id-property` and `--relationship-id-property` with a directory input are a usage error, for the reason in 2.1. Exit statuses, diagnostic codes and severities are unchanged.

Rejected alternatives:

- **Keep a separate `--storage` flag.** A third scope switch for rules that the root file already declares, and one that can be forgotten on exactly the merge that needs it.
- **Read several file inputs as one graph.** A `pre-merge-commit` or pre-commit hook passes the files that changed, and joining a subset reports references to files that were not passed.
- **A flag to check a layout directory without the storage rules.** No case needs it: a directory in the middle of a change of file count is the one that needs the rules most.

Consequences: a graph in the storage profile that is not a layout directory (a single file, say) is held to the join rules only; keeping it as a layout directory with `--files 1` brings the identifier-shape rules. The library function (`check_set`) is unchanged: the command chooses the inputs and the rules. The command gains directory inputs when the layout is built; today a directory without `--join` is an error.

## 8. Amendment: one header record (2026-12-30)

A gram file may open with a **header record**, a `{...}` before its first element that describes the graph as a whole. This decision was made without saying what several of them mean when files are read as one graph. `check --join` accepts them, while `load` and `normalize` of a directory, which join the files into one text, fail with a bare syntax error as soon as a file after the first has one.

**A graph read from several files has at most one header record.** A second one is the error `file.duplicate-record` (new), at the second record, naming the position of the first.

- **No exceptions.** Records that are identical, and records that hold only `kind`, count like any other. This is the rule for a node or a relationship defined twice (section 2.2) applied to the graph's own definition.
- **Where it applies.** Wherever files are read as one graph: a directory input of any command, and the inputs of `check --join`. Files checked one at a time are unaffected.
- **Which file.** The one record may be in any file of a directory, and every command reads it from there. In a layout directory it is the record of `root.gram` (section 6), so a record in any other file is a second one.
- **Other diagnostics.** The record that is read keeps the diagnostics it has now (`file.kind`, `file.record-not-stored`).

**The message says how to repair the graph, with commands where they exist.** It names both files and states that one of the records has to go. It then writes out, with the user's own file paths, the commands that do the repair:

- `relate-gram merge FILE... -o graph.gram` combines the files into one, records included, with the later file winning (ADR-024, section 2.3). The files are listed one by one, in the order they were read, since a directory given as one input is held to this rule. The message says that the order decides which value wins, and that comments are lost.
- `relate-gram part graph.gram -o NEWDIR` turns the result back into a directory, with the record in `root.gram`. It is offered when the input was a directory.
- `relate-gram identify graph.gram -o graph.gram` comes between the two when some element has no identifier, which a layout directory needs (ADR-023).

The message names only commands the running binary has. No present command removes or combines records (`fix` takes one file), so until ADR-024's commands ship the message says to delete the extra record by hand.

The diagnostic has no automatic fix (ADR-010, section 4): which values to keep is the author's decision.

Rejected alternatives:

- **Records that are equal once `kind` is left out count as one.** It adds a comparison to `load` and `check` to accept what the author can remove.
- **The later file wins, or values accumulate into lists.** `load` and `check` would be choosing a header. Choosing is what `merge` and `sum` are for, where the user asks for it.
- **The record must be in the first file.** Renaming a file would change whether a graph loads.

Consequences:

- Every directory that loads today still does, since only a record in the first file loads now. `check` and `check --join` begin to refuse directories and inputs they accept today.
- Files that each open with `{kind: "property-graph"}`, valid alone, cannot be read as one graph until all but one record is removed.
- A second record inside one file stays a syntax error, as when two such files are joined with `cat`.
- `file.duplicate-record` needs a row in `docs/supported-gram.md` and conformance coverage as far as a multi-input case allows (ADR-015). The Python and TypeScript packages get it with their directory and join support.

## 9. Related

- RFCs: RFC-009. Resolves its question 7.13 (a relationship's type is part of its definition, not its identity) and the strict-check item of its section 5.8. Leaves open the case in 2.4 and the divided-piece case in goal G3.
- Builds on: ADR-001 (identity and definition rules), ADR-009 (the command and its exit status), ADR-010 (fixes).
- Followed by: the canonical form, which writes empty nodes as definitions.
- Amended by ADR-022 (section 6) and by section 7, with ADR-023, section 2.7.
- Amended by ADR-022 (section 6).
