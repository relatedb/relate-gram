---
id: ADR-023
title: Identity for Graphs Kept in Files
status: accepted
rfcs: [RFC-009]
created: 2026-12-22
---

# ADR-023: Identity for Graphs Kept in Files

> Amended 2026-12-23 (section 2.7): the shape rules are applied by `check` to a layout directory, with no `--storage` flag. ADR-020, section 7, decides it.

> Amended 2026-12-25 (sections 2.9, 3, 4): the `identify` command gives elements identifiers. By default it names anonymous elements only; `--all` renames every element and `--generate` chooses the generator, of which minting under a writer prefix (2.3) is the default.

## 1. Context

When a graph is kept as gram files that several writers change on separate branches, every element needs an identifier that stays the same for the life of the element, that no concurrent writer can also mint, and that tells a tool which file holds the element. The identifier rules relate-gram has today fall short of that in three ways:

- An identifier written in a file is kept as the element's `@id`, or identity comes from a property the caller names (ADR-001, ADR-004). Neither makes an identifier collision-free across writers.
- Export writes `n0`, `n1`, … and `r0`, `r1`, … for elements without an identifier, counted in export order (ADR-002). Two branches that each create a node both write `n7`, and git merges the two files without a conflict into a graph in which two elements are one.
- A reference to an identifier that its own file does not define is a warning, and an anonymous element is valid (ADR-001). The join check of ADR-020 (`check --join`, `--require-ids`) can find these, but it cannot make identifiers unique.

SPIKE-020 simulated 32 writers on 50,000 nodes and 50,000 relationships (its overlap and insert-conflict counts are model estimates, not git merges) and measured repartitioning in real git. Hashing the identifier spreads any scheme evenly over the files; identifiers ordered by time put every new element at the end of its file; short random suffixes collide at large writer counts; and re-import by row number loses identity. The measurements are cited where each rule uses them.

The parent RFC (RFC-009, sections 5.1 and 5.2) sets the direction: minted identifiers under a writer prefix where tools create, readable identifiers where people write, a relationship written with its source node. Its questions 7.17 and 7.18 ask how identifiers and partitions fit together and whether identity from a property belongs in the storage profile. This decision answers both for identifiers.

## 2. Decision

### 2.1 One storage profile for identifiers

Files kept in git as the source of truth follow a storage profile of the gram that relate-gram reads. The written gram identifier is the identity of the element and never changes. Every element has one (`--require-ids`, ADR-020), an identifier is defined at one site (ADR-001), and the identifier text is immutable: changing it is deleting one element and creating another. Identity from a property (`--node-id-property`, `--relationship-id-property`) is for loading and exporting a file on its own and is not part of the profile (2.6).

The profile is the existing gram with extra rules on identifier text, set out below. Loading stays as ADR-001 defines it for any file; the rules are checked (2.7), not imposed on `load`.

### 2.2 Three sources of identifiers

| Source | Form | Used when |
|---|---|---|
| Minted by a tool | a writer prefix and a counter (2.3) | a tool or agent creates an element |
| Natural key | the key itself, as the identifier (2.5) | the key is immutable and unique across the graph, such as a uuid or an ISBN |
| Derived from external data | a namespace and a hash of the source key (2.5) | a repeated import of rows whose keys are not suitable identifiers |

People may also write identifiers by hand (`ada`, `team-red`). A hand-written identifier is valid under the profile, and `check --join` reports a collision across files as `id.duplicate-definition`. Names belong in properties (RFC-009, section 5.2): an identifier derived from a name treats equal names as one element, and renaming through the identifier breaks references made on another branch.

### 2.3 Minted identifiers

A writer is one tool, agent or clone that creates elements. It mints under a **writer prefix**:

- A **root prefix** is the letter `w` followed by ten characters drawn at random from the alphabet `a-z2-7` (50 bits). Ten characters keep the collision probability near 4 in 10,000 for a million writers (SPIKE-020, E5). A root prefix is drawn once, with no registry, and the writer that draws it records it in its own configuration. This refines the direction of RFC-009 question 7.17 (a writer prefix and a random suffix): the random part sits in the root prefix and the suffix is a counter, which keeps minted identifiers short and ordered and lets a writer delegate to sub-agents without coordination. Collisions depend on the root prefix alone. SPIKE-020 measured suffixes of 24 to 48 bits (E5); the 50-bit figure is the same birthday bound.
- A writer **delegates** a sub-prefix to each sub-agent by appending `_` and a number from its own sequence: `w4k2m7qxa3c_2` is the second sub-agent of `w4k2m7qxa3c`. Delegation needs no coordination because each parent numbers its own children.
- A minted identifier is the writer prefix, a `.`, and a decimal counter kept by that writer: `w4k2m7qxa3c_2.17`. One counter serves the writer's nodes and relationship suffixes.

A writer does not persist its counter anywhere in the files. A writer that cannot show that its counter is current (a restart, a lost clone, a copied configuration) takes a new prefix, root or delegated, instead of resuming: prefixes cost nothing. Counter reuse under one prefix would reissue an identifier already pushed; the join check reports it as `id.duplicate-definition` when both elements are in the checked files, which is the backstop and not the mechanism.

The **minted form** is an identifier `<prefix>.<digits>` whose prefix starts with `w` and contains only `a-z`, `2-7`, digits and `_`. The form is reserved: a natural key, an import namespace or a hand-written identifier does not take it, so a minted identifier cannot collide with one of another source. The storage check (2.7) reports a minted-form identifier whose root prefix is not `w` plus 8 to 10 characters of `a-z2-7`; eight is the least accepted, for a closed team, and ten is the default.

The prefix records who minted the element. It does not select the file or a region of the graph; the layout does that from the identifier text (2.4).

### 2.4 Relationship identifiers embed the source

A relationship identifier has the form `source~suffix`: the identifier of its start node in the stored direction, a `~`, and a suffix minted as in 2.3 (`w4k2m7qxa3c_2.5`) or written by a person. The character `~` is reserved: it appears in a relationship identifier exactly once, and in no node identifier.

- The **partition key** of an identifier is the text before its first `~`, or the whole identifier when there is none. A node is placed by its own identifier, and a relationship by its source node's identifier, so a relationship is always in the same file as its start node (RFC-009, section 5.1) and its file follows from its identifier alone, without a lookup. The layout ADR applies its hashing to the partition key. A key therefore never changes once written, because endpoints of a relationship and the identifier of a node are immutable.
- The text before the `~` MUST equal the identifier of the start node of the relationship. An end node does not take part.
- `~` is not an identifier symbol character in gram, so a relationship identifier is written as a backtick-quoted name, as ADR-002, section 2.6, already requires for any identifier that is not a symbol or an integer: `` `w4k2m7qxa3c_2.17~w4k2m7qxa3c_2.5` ``. No change to the quoting rules is needed. A node identifier containing `~` is valid gram on its own and is an error under the storage profile, since the partition key would then cut it in the wrong place.

A writer creates a relationship **from the element it is creating**: the new element is the start node, and a shared element such as a hub, a user or a project is the end node (`new~suffix` pointing at the hub, not `hub~suffix` pointing at the new element). Every relationship identifier that starts at the hub sorts right after the hub, so concurrent writers all insert into the same gap and git conflicts on each pair. In 32-writer runs with real git (`scripts/merge-scenarios/writers.sh`, scenarios W2 and W3, one file and 256 files by a stand-in hash alike), relationships written from the hub conflicted in 31 of 31 merges, and the same relationships written from the new nodes conflicted in none. The hub in those runs had no relationships in the merge base, so every writer inserted into the same gap; a hub that already has relationships spreads new ones over several gaps and conflicts less often, but the risk remains. A relationship that must start at an existing shared element is added by one writer at a time, or the writers accept the risk of a conflict per concurrent writer. The rule is a writing convention: nothing in a file marks a relationship as hub-sourced, so the storage rules of `check` cannot report it, and a violation shows up as a git conflict at merge time. The rule also relies on elements being kept in identifier order within a file, which the layout ADR fixes (2.8).

Because the source is part of the identifier, a relationship whose start node is renamed or whose direction is reversed is a new relationship. That is the same rule as for any change of identifier.

### 2.5 Natural keys and imports

A **natural key** that is immutable and unique across the whole graph, and contains no `~`, is written as the node identifier. An email address is rarely suitable, since people change theirs; a uuid and an ISBN are. A changed key is a new element, and the old definition is removed.

For **repeated imports** of external data, the identifier is derived from a namespace and the source's own key: the namespace (a lowercase name, for example `crm`), an underscore, and the first 20 hexadecimal digits (80 bits) of the SHA-256 digest of the namespace, a zero byte, and the key. A row that appears again in a later import gets the same identifier, whether or not its other columns changed (SPIKE-020, E7); a hash of the content does not, since a changed record would change its identifier. The key stays visible in a property. The row number and a counter that restarts are not used: row number kept 1.6% of identifiers across a re-import that changed 5% of the rows, and reused 9,841 of 10,000 identifiers for different records.

A relationship in an import takes its start node's identifier and a suffix derived the same way from its own source key, or from the pair of endpoint keys and the relationship type when the source has none. Two relationships of the same type between the same pair of nodes would then share an identifier, so an import with such rows fails and lists them, unless the source gives each its own key.

### 2.6 Identity from a property applies to a single file only

`--node-id-property` and `--relationship-id-property` stay as ADR-001 and ADR-002 define them for loading and exporting a file on its own. Under the storage profile:

- `check --join` continues to refuse them as a usage error (ADR-020, section 2.1). With identity from a property, a gram identifier means something only inside one file, so the rules of the profile have nothing to check across files.
- A natural key reaches the files through export: `export --identity property --node-id-property uuid` writes each node's property value as its identifier (ADR-002, section 2.2), and from then on the written identifier is the identity. The property stays an ordinary property. The identifier and the property may later differ; it is not an error, because the identifier is the identity, and a reload without the setting does not treat the property as one.
- Export gets a storage mode, selected by an option of `export` (the amendment to ADR-002 names it, section 4). In that mode export fails, listing the elements, when a node identifier would contain `~`, a relationship identifier would break the form of 2.4, or an identifier would be empty or duplicated (ADR-002, section 2.7). It never writes the sequential `n0`/`r0` identifiers of ADR-002, section 2.3; elements with no identifier are named by the `identify` command (2.9).

### 2.7 What the checks enforce

- `--require-ids` (ADR-020) makes an element without an identifier an error.
- `--join` (ADR-020) reports undefined references, duplicate definitions, kind conflicts and endpoint disagreements across files.
- The shape rules (2.3 and 2.4) are checked when `check` reads a layout directory, a directory whose root file has the kind `composite-property-graph` (ADR-022, section 2.2; ADR-020, section 7). Such a directory is read as one graph with `--require-ids`, and no flag selects the rules. They add four error codes and leaves the codes and exit statuses of ADR-020 as they are: `id.tilde-in-node` (a node identifier contains `~`), `id.relationship-shape` (a relationship identifier has no `~` or more than one, or an empty source or suffix), `id.source-mismatch` (the text before the `~` is not the identifier of the start node) and `id.prefix-shape` (a minted-form identifier whose root prefix breaks 2.3; for a relationship identifier it applies to the source part and to the suffix separately). The identity-property options are a usage error with a directory input, as ADR-020 says. The rules are checked by `check` and not applied by `identify`. A graph that is not a layout directory is held to the join rules only.
- Immutability of an identifier cannot be checked from files alone; it needs the merge base.

### 2.8 Who owns the hash rule

This ADR owns the partition key (2.4): what part of an identifier decides the file. The layout ADR owns everything after it: the hash function, the number of files (4096 by default, fixed when the graph is created, SPIKE-020, E4), the bit order that lets 4096 refine 256, the order of elements within a file (by identifier), and the file names. A change to the key would move elements between files, which is a repartition with the cost SPIKE-020 measured, so the key is part of the format.

### 2.9 The `identify` command

`relate-gram identify INPUT` gives elements of a gram file or a layout directory their identifiers and writes the graph in the canonical form (ADR-021). It does not judge the shape of identifiers it finds: whether an identifier meets the profile is what `check` reports (2.7). The input must pass the join rules of ADR-020 (undefined references, duplicate definitions, kind conflicts); otherwise the command stops with those errors and changes nothing.

- **Which elements.** By default the elements that have no identifier. Elements that have one keep the same identifier, valid or not, and every reference to it is untouched, so a second run finds nothing to do. The canonical writer (ADR-021) spells an identifier in its own way, so a backtick-quoted identifier that is a plain symbol is written without the backticks; the identifier is the same. `--all` selects every element: each receives a new identifier, every reference to the old one is rewritten, and the report on standard error says that the old identifiers are not recorded. `--mapping FILE` (which needs `--all`) writes the old and new identifier of each renamed element, one line `old<TAB>new` each, with backslash, tab, newline and carriage return in an identifier written as `\\`, `\t`, `\n` and `\r`, so that references outside the files can be corrected; the file may not be one the command reads or writes. Renaming an element creates a new element (2.1), so `--all` is for a graph that no other branch has changed, or a deliberate conversion. A later `--some CONDITION` selects elements by a condition; it is not part of the first version.
- **How.** `--generate GENERATOR` chooses the generator, `prefix-counter` by default:
  - `prefix-counter` gives the identifier of 2.3 under the writer prefix. The prefix and counter belong to the writer and stay outside the files (2.3): `--prefix PREFIX` and `--start N` give them, otherwise the writer's own state is used and, if there is none, a root prefix is drawn and recorded. `--delegate` prints the next sub-prefix (2.3), records it in the writer's state so that each call gives a different one, and exits. A prefix given with `--prefix` must be a root or delegated prefix of 2.3; any other is a usage error.
  - The writer's own state is the prefix and next counter that `identify` last wrote, in a file private to one user on one machine. A run that finds it continues from it: the file is the writer's proof that the counter is current (2.3). A copy of the file, a restore, or a state older than the last run is a copied configuration (2.3); the writer then takes a new prefix with `--prefix` or by removing the file, and the refusal below is the backstop.
  - `property:NAME` gives a node the value of its property `NAME` as its identifier (2.5, 2.6). It fails without writing, listing the elements, when a selected node has no such property, when a value is not a string or an integer, contains `~` or takes the minted form (2.3), or when a value would be the identifier of another node, whether that node is selected or already has the identifier.
  More generators, such as one derived from a namespace and a source key (2.5), can be added without changing the options above.
- **Relationships.** A selected relationship receives `source~suffix` (2.4), where the source is the identifier its start node has after the run and the suffix comes from the generator. Under `prefix-counter` the suffix is minted under the writer prefix; `property:NAME` applies to nodes, and a relationship takes a minted suffix. Two branches that each add the same relationship between the same two elements therefore add two relationships; a suffix derived from the type and the end node would make that a conflict and is left to a later generator.
- **Layout directories.** The result is written to the partition files its identifiers select (ADR-022), and a file that does not change is not rewritten. The command writes all files or none.
- **Refusals.** A prefix and counter that would produce an identifier already defined in the input is refused before anything is written, with the first such identifier named; this is the backstop for a restored or copied writer state (2.3).

## 3. Alternatives Considered

- **Sequential identifiers, as export writes today.** Rejected: every concurrent creation collided in the identity-scheme scenarios of SPIKE-013, and the merged text was valid.
- **A counter per writer with no random part, allocated by a registry.** Rejected: an offline clone or a new agent cannot reach a registry, and a lost counter reissues pushed identifiers. Random root prefixes need no registry and cost 11 characters.
- **uuid or ULID for every element.** Rejected: 26 to 36 opaque characters with no provenance and no delegation; a ULID or uuid version 7 orders by time, which concentrates new elements at the end of a file (SPIKE-020, E2, simulated). A uuid remains valid as a natural key (2.5).
- **Hash of the element's content.** Rejected: equal data would become one element, and any edit would change the identifier and break every reference to it from another branch.
- **A separator that needs no quoting (`.`, `_`, `-`) in relationship identifiers.** Rejected: each already occurs in minted identifiers and natural keys, so the partition key could not be split off reliably. `~` occurs in none of the three sources, and its quoting cost is covered by the ADR-002 rules.
- **Readable identifiers only.** Rejected for concurrent creation: two writers choose `ada`. It is kept for hand-written files, where the join check reports the collision, and for imports that carry names as properties.
- **Relationship identifiers independent of their source (placed by their own hash).** Rejected: a relationship would sit in a different file from its start node, so that creating a node with three relationships touches four files, and finding the file of a relationship written as `[r]` elsewhere needs a lookup. SPIKE-020 found the cost difference small (27 against 30 files touched per writer), so the choice rests on the lookup.
- **Allow identity from a property under the storage profile and report an identifier that differs from the property.** Rejected: with identity from a property a gram identifier is file-local, so a reference in one file to a node defined in another cannot resolve, and the cross-file check would have to match property values instead of identifier text (SPIKE-020, E6). Repeating a property value on a second definition is a duplicate definition, which ADR-001 already reports.
- **A policy file that maps labels and relationship types to identifier rules.** Rejected for now: what a team treats as normal is not known yet, and flags on a command show it before a format is fixed. A policy file would hold the same options as the command, saved.
- **The command regenerates every identifier by default.** Rejected: running it twice would rename the whole graph, and an element's identifier is its identity (2.1); renaming is the explicit `--all`.
- **Naming elements as a repair of `fix`.** Rejected: `fix` repairs from the file alone and gives the same output for the same input (ADR-010). Naming draws a random prefix and advances writer state outside the files, so its output depends on state the input does not hold.
- **Relate's element identifier as the written identifier.** Rejected by ADR-002, section 3.1: it is internal to one database and differs between two databases that load the same graph, so concurrent writers would produce the same values.

## 4. Consequences

- Minted identifiers are 12 to 20 characters that nobody reads or types from memory, and a relationship identifier is a quoted name about twice that long. Readability returns through properties and through hand-written identifiers where people write. A diff of a relationship line carries both its source and its suffix.
- Files with anonymous elements or identifiers that break the shape rules do not meet the profile. An identifier that passes the rules stays, including a sequential one such as `n7` from an earlier export, because the identifier is the identity and changing it creates a new element. Those elements remain collision-prone if two branches both write the same sequential identifier by hand. Only new elements are minted. Converting an existing graph is `identify --all` (2.9): it gives every element a new identifier and rewrites references; `--mapping FILE` records the old and new identifier of each element.
- `identify` leaves an identifier that breaks the shape rules as it found it, and builds a relationship identifier on whatever its start node holds. A run is followed by `check` to see whether the graph meets the profile.
- `--all` replaces identity, so it is safe only for a graph that no other branch has changed, and the old identifiers survive only in a `--mapping` file or in the git history.
- Two branches that each name the same new relationship between the same two elements produce two relationships; a derived suffix is left to a later generator (2.9).
- Writers share nothing with each other and keep their counter outside the files, at the price of a new prefix after any doubt about it. Every restart of a short-lived agent can consume a prefix, so prefixes accumulate in the history.
- A relationship identifier embeds its source, so a relationship cannot be moved to another start node. Cypher cannot do that either.
- The direction of a relationship decides where its identifier sorts. Where a relationship's natural direction runs from a shared element to a new one (for example `(project)-[:HAS]->(note)`), the writer either accepts the risk of a conflict with concurrent writers or stores the relationship from the new element with a different type (`(note)-[:IN]->(project)`). The graph then holds the stored type and direction, and queries use them; nothing maps back to the natural form. An inverse-type mapping would be a feature of its own and is not provided.
- Follow-up work: the storage rules of `check` on a layout directory, with their four codes (2.7), with a row for each in `docs/supported-gram.md`, the `identify` command (2.9), the amendments to ADR-002 for the storage export (2.6), and the layout ADR (ADR-022), which takes the partition key from 2.4 and fixes the order of elements within a file, on which the hub rule in 2.4 relies. RFC-009 question 7.18 is answered here; question 7.17 is answered for identifiers, and its layout half waits for ADR-022.

## 5. Related

- RFCs: RFC-009. Resolves its questions 7.17 (identifier half) and 7.18.
- ADR-001, ADR-002, ADR-004 (preserved identity), ADR-020 (the checks).
- SPIKE-020: the measurements behind 2.3 to 2.5. SPIKE-013: the identity-scheme scenarios.
