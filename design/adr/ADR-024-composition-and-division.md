---
id: ADR-024
title: "Composition and Division: sum, merge and part"
status: accepted
rfcs: [RFC-009]
created: 2026-12-29
---

# ADR-024: Composition and Division: sum, merge and part

> Amended 2027-01-01 by ADR-025: a text tag does not make a value different (``md`x` `` equals `"x"`), so two graphs can be equal while their multiline text differs in a tag; the merged value keeps the tag (ADR-025, section 2.3).

## 1. Context

A graph kept as gram text often has to be put together from several files, or cut into several. A file is a sequence of elements, optionally opened by a **header record** that describes the graph as a whole. A node or relationship is *defined* where it is written with its labels and properties, and *referred to* elsewhere by its identifier alone. An element written without an identifier is **anonymous**. The **multiline form** is a graph written in identifier order with each property on its own line (ADR-021), and a **layout directory** is a graph written as a root file and several partition files.

`cat` does some of this and fails at the rest, as `demos/12-compose-without-tools` and `demos/14-split-without-tools` pin in CI:

- Files with different identifiers and no header record concatenate into one graph.
- Two header records are a syntax error, reported at the first.
- One identifier defined in two files is refused, whether the two mean one thing or two.
- Renaming identifiers with `sed` also rewrites property values that contain them.
- A graph cut with `awk` gives pieces with outside references that look valid to a plain `check`; only `check --join` reports them.

Two needs pull apart on a shared identifier. Graphs extracted from separate sources reuse names that may or may not mean the same thing, and both must survive until something that reads their content decides. Parts of one graph, and successive versions of one element, use a shared identifier to mean one element.

## 2. Decision

Three commands: `sum`, `merge` and `part`.

```
relate-gram sum   INPUT... [-o FILE]
relate-gram merge INPUT... [-o FILE]
relate-gram part  INPUT [--files N] -o DIR
```

| Command | A shared identifier means | Law |
|---|---|---|
| `sum` | two different elements | `sum(A, A)` holds two copies of `A` |
| `merge` | one element | `merge(A, A) = A` when every element of `A` has an identifier |
| `part` | (one input) | `merge(part(A)) = A`; `sum(part(A)) = A` when no reference crosses parts |

Two graphs are equal when their multiline text is the same, comments and the header's `kind` aside. `property-graph` is the only kind read and is the default, so a header with no other key, `{}` included, means the same as none. The `sum` law is about parts that are each closed, header record aside.

### 2.1 Common rules

- An `INPUT` is a file, `-` (at most once) or a directory, as for `check --join` (ADR-020). A directory is **one** input, so nothing depends on the order of the files inside it.
- Each input is read alone under the existing rules, including one definition per identifier. Combining definitions happens only across inputs. `merge` also holds back the errors for unresolved references until the inputs are combined (section 2.3).
- A directory input has at most one header record (ADR-020, section 8). Records are combined only across inputs.
- The **join rules** (ADR-020) are what `check --join` enforces: every reference is defined, no identifier is defined twice, an identifier names a node or a relationship but not both, and a relationship keeps its end nodes. `part` holds its input to all of them. `sum` and `merge` keep them within an input, and across inputs a shared identifier is renamed (section 2.2) or combined (section 2.3).
- `sum` and `merge` write the multiline form to standard output or `-o FILE`. All three commands write all of their result or nothing.
- Exit status and diagnostics follow ADR-009. Every error about two inputs names both, with line and column.
- `--node-id-property` and `--relationship-id-property` are usage errors, as under `check --join`. So is `--extension`: how annotations combine is not decided.

### 2.2 `sum`

Every element of every input is an element of the result. Each input must be closed: a reference with no definition in its own input is `id.undefined-reference`. A reference never resolves in another input.

**Renaming.**

1. Every identifier in every input is reserved first. Inputs are then processed in order, and the colliding identifiers within one input in byte order, so every implementation assigns the same names.
2. The first input that uses an identifier keeps it.
3. A later input's use of it gets a counter: `ada` becomes `ada#2`, or the next number that is unused. An identifier that already ends in a counter (`#` and a number of 2 or more, without a leading zero) has it incremented: a colliding `ada#2` becomes `ada#3`, never `ada#2#2`.

   An incremented identifier whose unsuffixed form is in no input is reported as a warning (`id.counter-without-base`, new): the number may belong to the name, as in `issue#42`, which becomes `issue#43`.
4. A relationship identifier of the storage form `source~suffix` (ADR-023), where `source` is its start node's identifier, takes the start node's new identifier: `ada~k1` becomes `ada#2~k1`, whether or not it collided. If that is taken, the whole new identifier is a colliding one under rule 3: `ada#2~k1#2`, or the next number that is unused.
5. References within the input follow their element. Property values, labels and types are not rewritten.

Nodes and relationships share the identifier space, so a node in one input and a relationship in another with the same identifier is a collision to rename, not an error. Old identifiers are not recorded: resolving which elements are the same entity rests on their content and context. Anonymous elements need no renaming.

**Header record.** The keys of all inputs are united.

- A key whose values are equal, or that only one input has, keeps its value. A value and a list of that value alone are different values, so `"a"` and `["a"]` give `["a"]`.
- Differing values accumulate into one list in input order. Lists are flattened into it and repeated values appear once.
- Values of different types, integer and float included, are an error (`header.type-conflict`, new), since a gram list holds one type. So are differing `embedding` values, since an array of embeddings has no Relate type.
- `kind` never accumulates. Only `property-graph` is read, so inputs cannot differ on it.

A list-valued `name` is accepted. Naming a graph from it is left to the design of named graphs.

### 2.3 `merge`

Elements with the same identifier are one element. Its definitions are combined in input order:

| Part of the element | Rule |
|---|---|
| Labels | union |
| Properties | union of keys; a later value replaces an earlier one whole, whatever its type |
| Relationship type | the later definition's |

A reference adds nothing. A label or property cannot be removed by leaving it out. Anonymous elements are never combined, however alike they look. An anonymous end node matches no other, so an identified relationship that has one, defined in two inputs, is `id.endpoints-differ`, even for `merge(A, A)`. The header record is combined by the property rule: union of keys, later values winning.

Two things cannot be combined and are errors: one identifier used for a node and for a relationship (`id.kind-conflict`), and one relationship identifier with different start or end nodes (`id.endpoints-differ`). The end nodes are part of which relationship it is, and the start node decides its partition (ADR-023). The type is one of its attributes, so a later one replaces it.

An input need not be closed, so that some of the parts of a graph can be merged. As under `check --join` (ADR-020, section 2.2), a relationship referred to in one input and defined in another is valid, so `id.rel-never-defined` is decided after the inputs are combined. A reference to a node or a relationship that no input defines stays a reference in the result and is a warning (`id.undefined-reference` for a node, `id.rel-never-defined` for a relationship). A result that holds an undefined relationship fails `check` until its definition is merged in.

Replacement is not visible in the result, so the summary on standard error counts the property values and relationship types replaced.

### 2.4 `part`

`part` writes its input, in the multiline form, as a layout directory (ADR-022): a `root.gram` and partition files chosen by SHA-256 of the **partition key**, which is a node's identifier and, for a relationship, its start node's. This is the conversion from a file to a directory, with no database. `--files N` is as in ADR-022, default 4,096. The input must pass the join rules.

Hashing is the only scheme. The root file's `partition: sha256` names it, so another scheme is a later value of that key and needs no new command.

- A node with an identifier, and every relationship from it, go to the partition of its identifier.
- **Anonymous nodes go to partition 0.** A relationship that touches an anonymous node is written with that node, since nothing else can refer to it; a chain of relationships through anonymous nodes stays together. An anonymous relationship between identified nodes goes with its start node.
- The header record's keys other than `kind` are written in `root.gram` beside `files` and `partition`. An input header that uses either of those two keys is an error. Their values follow the rules of any header record, and every command that reads a layout directory refuses a value that breaks them.

Read as an input to any of the three commands, a layout directory contributes a header record only when `root.gram` has keys beyond `kind`, `files` and `partition`: those keys and `kind: property-graph`. So `merge DIR` gives back the graph that `part` was given, header included.

A directory that holds anonymous elements does not meet the **storage profile** (ADR-023), the stricter rules for files kept in git, which require every element to have an identifier: `check` reports `id.missing`, and `layout.misplaced` for identified relationships that were kept with an anonymous node. `load` and `normalize` apply the same rules to a layout directory, so they refuse such a directory too; `sum`, `merge` and `part` read it. The same holds for relationship identifiers that are not of the storage shape. The user documentation says to run `identify` before `part` to spread such elements over the partitions and pass the check.

`part` treats an existing directory as `export --dir` does (ADR-022, section 2.7).

### 2.5 The strict check is unchanged

`check --join` holds files to the one-definition rule and reports a duplicate definition even when both are identical. It is the gate for files kept as one graph. `merge` is how duplicates are combined.

### 2.6 Implementation order and ports

The implementation includes the one-header-record rule of ADR-020 (section 8): `load`, `check` and `normalize` report `file.duplicate-record`, and once these commands exist its message names them.

The Rust crate comes first, over the graph model that `normalize` and `identify` already use. The conformance collection (ADR-015) gets `sum`, `merge` and `part` cases, which the Python and TypeScript packages declare unsupported until their ports. Demos 12 and 14 gain the half that uses the commands.

## 3. Alternatives Considered

- **One command with a policy for shared identifiers.** Rejected: the two meanings have different input requirements (closed or not) and different header rules, and the choice is the most consequential thing about a call.
- **`cat`, `join`, `union` or `coproduct` as names.** `cat` suggests joining text and fails on the case that needs the tool; `join` reads as matching rows on a key; `union` says nothing about shared identifiers; `coproduct` is obscure at a command line.
- **`merge` refusing differing definitions.** Rejected: combining what two inputs say about one element is the purpose of the operation.
- **A differing relationship type as a conflict in `merge`.** Rejected: `merge` fails only when no result can be written, and either type can be.
- **`sum` renaming by a prefix per input, or with freshly minted identifiers.** Set aside: a counter is the first strategy and others follow as needs arise.
- **Appending to the whole identifier** (`ada#2#2`), with or without a number (`ada##`, like prime marks). Rejected: identifiers grow with each collision. It never reads a number as a counter, which incrementing does.
- **Recording old identifiers**, in a mapping file or a property. Rejected: identifiers only keep elements apart.
- **`merge` requiring identifiers.** Rejected: it would refuse parts of any graph with anonymous elements, and `merge(part(A)) = A` would hold for fewer graphs.
- **`part` requiring identifiers, or placing anonymous nodes by a hash of their content.** Rejected: the first has the same cost; the second moves a node when it is edited.
- **A header rule for `sum` that refuses differing values, or keeps one.** Rejected: summing graphs with different names is ordinary, and a kept value hides the others.

## 4. Consequences

- `merge` depends on input order, and `sum` does too, in which input keeps a name and in the order of header lists. Neither promises the same identifiers under a different grouping of inputs.
- `merge` differs from `load` into a database (ADR-001, section 2.7), which also unites labels and lets the file's values win, but refuses a changed relationship type. Within one file, ADR-001's one-definition rule is unaffected.
- The summary of `merge` counts what it replaced and does not name it. A listing of each replaced key with both positions would make a repair by `merge` easier to review; it is left out for now and needs no change to the result.
- `merge` is not git's line merge and uses no merge base.
- A `sum` result spells renamed identifiers in backticks, since `#` is not an unquoted symbol character in gram.
- A layout made from a graph with anonymous elements is readable and fails the storage check.
- In such a layout every anonymous node is in partition 0, one file, so changes to them from different branches meet in one file and conflict where they touch neighbouring lines. Identified elements are spread over the partitions; running `identify` first does the same for these.
- All three hold their inputs in memory, within the 100,000-element band of RFC-009.
- A number after `#` that is part of a name is incremented like a counter. The warning is the only sign.
- `header.type-conflict` and `id.counter-without-base` need rows in `docs/supported-gram.md` and fix decisions (ADR-010, section 4).
- This amends ADR-022 (anonymous placement, header keys in the root file) and ADR-020 (what a layout directory's root file contributes as an input), and RFC-009 section 3.2 (and RFC-009 takes the format names of ADR-021 throughout).
- Not covered: other partitioning schemes, `--extension`, and whether `normalize` carries a layout's header keys.

## 5. Related

- RFCs: RFC-009. Answers 7.19 to 7.22.
- ADR-001 (identity and one definition), ADR-020 (join rules), ADR-021 (multiline form), ADR-022 (layout), ADR-023 (identifiers, `identify`), ADR-015 (conformance).
- Demos: `demos/12-compose-without-tools` (case 6 is the case `merge` is for), `demos/14-split-without-tools`.
