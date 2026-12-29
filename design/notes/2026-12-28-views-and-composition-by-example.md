# Views of a graph, and joining and splitting graphs, by example

Status: exploration, binds no decision. Written 2026-12-28, before ADR-024 (composition and division) is drafted.

Updated 2026-12-29: the operations are now `sum`, `merge` and `partition` (short `part`), as RFC-009 sections 3.2 and 3.3 state them. Section 4 is rewritten for them. The evidence under "Today" is unchanged. ADR-024 has since settled the open points; where this note differs, the ADR holds.

relate-gram keeps a graph as gram text, and RFC-009 ("Graphs in git") keeps it in files that people and git edit directly. The same graph can be written in several shapes, and tools move it between them. This note separates two kinds of operation that RFC-009 names together. A **conversion** gives the same graph another shape: a single file, a one-element-per-line stream, a directory of partition files. A **composition or division** changes which graph is in hand: `sum` and `merge` make one graph of several, `partition` makes several of one. Each is shown first with `cat`, `sed`, `split`, `sort`, `grep` and `awk` as they behave today, then with what a tool adds. The aim is that ADR-024 decides something we can both point at, and so that the conversions, which need no new decision, are not mixed into it.

The tools are structure aware and meant to sit in a pipeline with ordinary shell tools, not to replace them. Where `cat` is enough, `cat` stays the answer.

Everything under "Today" was run on 2026-12-28 with the release build of `main` (`e397fda`). Everything under "Proposed" is a proposal.

## 1. One graph, several views

| View | Written as | Good for | Poor for |
|---|---|---|---|
| Interchange | one gram file, written for `load` and `export` (ADR-002) | handing a graph to someone else; reading by eye | merging: element order is the creation order |
| Multiline | one gram file, one property per line, sorted (ADR-021) | committing to git: a small change to the graph is a small change to the text, and 9 of 16 independent edits merge cleanly (11 of 16 as a layout directory; ADR-021 section 4) | line tools: a line is a property, not an element |
| Stream | gram, one element per line, identifier order (`normalize --lines`, ADR-021 section 2.6) | `grep`, `sort`, `comm`, `wc -l`, `head`, `split` | merging: one conflict spans a whole element |
| Layout directory | a root file and partition files named by a hash of the identifier (ADR-022) | graphs too large for one file; merges that touch few files | reading as a whole |

Each row is the same graph. Which one a person works in is a choice about the task, and a tool should make changing the choice cheap. That is the answer to a fair reading of the failures in section 3: they are not an argument against committing the multiline format, only against working in it with line tools.

## 2. Conversions

### 2.1 What exists

| From | To | Command | Checked |
|---|---|---|---|
| any gram file | multiline | `normalize --format multiline FILE` | yes |
| any gram file | stream | `normalize --lines FILE` | yes |
| stream or multiline | multiline | `normalize --format multiline -` | yes: `... \| sort -r \| normalize --format multiline -` gives the multiline text again |
| layout directory | one file, multiline or stream | `normalize --format multiline DIR`, `normalize --lines DIR` | yes: the result equals the multiline text of the same graph as a file |
| a database | layout directory | `export --db PATH --dir DIR --files N` | yes |

### 2.2 What is missing

**A file to a layout directory.** There is no command for it. The route today is two steps through a database: `load g.gram --db X`, then `export --db X --dir DIR --files 4`. It works, and the result read back with `normalize --format multiline DIR` equals the original, but it needs a database and a name for it, and every element must have an identifier (the storage rule of ADR-023).

### 2.3 Proposed

- `split INPUT --files N -o DIR` is the missing conversion: file to layout directory, no database.
- `join DIR` is `normalize --format multiline DIR` under a name that matches `split`.

The graph does not change in either direction. The open points are their names, whether `join DIR -o FILE` is worth a name when `normalize` already does it, and which decision owns the first: it is a conversion of the layout (ADR-022) if it has a name of its own, and part of ADR-024 if it is `partition` cut by hash. `split` and `join` are no longer wanted for composition and division (section 4), so they are free for conversions. A layout is also one particular `partition` of a graph, cut by a hash of the identifier (RFC-009 5.1), so `part INPUT --files N` is another candidate for the first.

### 2.4 Ideas for making conversion automatic

Not proposals; each has a cost that should be seen first.

- **A wrapper.** `relate-gram through FILE -- sort -r` converts to the stream, runs the command and converts back. Today the same is `normalize --lines FILE | sort -r | normalize --format multiline -`. Whether the pipeline is already comfortable enough is the question to answer before adding a command.
- **A git clean and smudge filter.** The working tree holds the stream and the repository holds the multiline format, so a person runs `grep` on whole elements and never converts by hand. The cost: it needs `relate-gram` on every machine, while RFC-009's goal G10 asks that an acceptable result need no tool, and what a person sees in the tree is no longer what git stores. It would have to be an option for those who want it.

## 3. What the multiline format gives up with line tools, and what the stream gives back

On the multiline format, with one property per line:

```
$ grep -n Ada gc.gram
3:  name: Ada,                        # a property line, not an element

$ sort gc.gram > sorted.gram ; relate-gram check sorted.gram
error[parse.error]: syntax error     # sort scrambled the lines

$ split -l 8 gc.gram piece-          # a 19-line file
piece-ab: error[parse.missing]: expected )
piece-ac: error[parse.error]: syntax error
```

On the stream, the same tools work on whole elements:

```
$ relate-gram normalize --lines g.gram | grep Ada
(ada:Person {born: 1815, name: Ada})

$ relate-gram normalize --lines g.gram | grep -v '^(grace:' | relate-gram normalize --format multiline -
...                                  # grace is gone; the rest is in the multiline format again

$ relate-gram normalize --lines g.gram | split -l 2 - sp-
sp-aa ... sp-ac                      # every piece is valid gram; each cut falls between elements
```

So a person who wants line tools converts to the stream and back, and nothing is lost: a stream put through `sort -r` and back to multiline gives the multiline text, because the order comes from the tool and not from `sort`. What the stream does not fix is the second problem, in section 4.2: the pieces made by cutting have references that leave them.

`awk` can flatten a multiline file without the tool, one element per paragraph onto one line, and the result round-trips on a small file. It leans on the multiline format's blank lines and was not tried with long values or escapes; the stream is the supported form.

## 4. Composition and division (ADR-024)

| Operation | Rule | Law |
|---|---|---|
| `sum` | Inputs are closed (every reference resolves inside its own input). Every element stays distinct; an identifier changes only on collision, or with the start node it embeds. | `sum(A, A)` holds two copies of `A` |
| `merge` | The same identifier is the same element. Identical definitions collapse; differing ones conflict. No merge base. | `merge(A, A) = A` |
| `partition` (`part`) | Each element is defined in exactly one part; references may cross parts. | `merge(part(A)) = A`; `sum(part(A)) = A` when no reference crosses |

Equality means equal text in the multiline format, comments and the header record aside. These are not git's line merge, and `merge` here is not the merge driver of RFC-009 5.3.

### 4.1 `sum` and `merge`: several graphs into one

**What works with `cat`.** Files with disjoint identifiers and no header record concatenate. `cat ada.gram team.gram > ab.gram` is valid, and `check --join` agrees. A file without a final newline joins too. Demo 05 shows the same for `load`. `sum` and `merge` must both give the same graph as `cat` here.

**What fails with `cat`, and how:**

- **A header record in each file.** The concatenation is refused:

  ```
  error[parse.error]: syntax error
   --> r12.gram:1:1
  1 | {kind: "property-graph", name: "one"}
  ```

  The error points at the first record and does not say a second record is the problem.
- **The same identifier defined in two files.** The failure is reported at the second definition, with a line in the combined file, which is no longer either input:

  ```
  error[id.duplicate-definition]: this node is defined twice; ...
   --> c.gram:4:2
  ```

- **Two clones of one writer.** A writer's state is copied to a second machine, and both run `identify` under one prefix. Each file is valid; the concatenation has `id.duplicate-definition` on `wsamewri2k.1`. ADR-023 treats the join check as the backstop for exactly this. The two operations answer it differently: `sum` keeps both elements and renames one, `merge` treats them as one element and reports a conflict if the definitions differ.
- **Multiline files do not stay in that format.** `cat` of two multiline files fails `check --format multiline` with `format.drift`. `cat a b | relate-gram normalize --format multiline -` is the plain pipeline for what `sum` and `merge` do when nothing clashes.
- **Prefixing with `sed`.** To compose graphs whose identifiers clash, one gets a prefix:

  ```
  $ sed 's/a\([12]\)/x.a\1/g' pre.gram
  (x.a1:Person {name: "x.a1 is my badge"})
  (x.a2:Person)
  (x.a1)-[`x.a1~k1`:KNOWS]->(x.a2)
  ```

  The identifiers and references changed consistently, and `check --join` reports nothing. The `name` property was rewritten too, silently. A pattern that avoids it has to know where an identifier can occur and where a string is, which a parser knows and `sed` does not. This case most clearly asks for a tool.

**What the operations add to `cat`:**

- Renaming on collision (`sum`), rewriting identifiers and the references to them and leaving property values, labels and types alone.
- Collapsing identical definitions (`merge`).
- Errors that name both inputs and their lines. Nothing is written unless all of it can be.
- Reading layout directories as inputs, as `check --join` does (open point 4).

Output is in the multiline format, so comments in the inputs do not survive (ADR-007). With the `annotations` extension off, annotations are refused (`construct.annotation`); with it on they are carried. Memory follows the 100,000-element band of RFC-009, with the gap recorded for `identify` (spec 017, T042).

**Open for ADR-024:**

1. How `sum` renames. The first strategy is a counter after `#` (`ada#2`), with others as the need arises. Still open: which input keeps the original; whether the original is recorded for later entity resolution (RFC-009 7.21). A rename breaks references made from outside the inputs, such as on another branch. A relationship identifier embeds its source, so renaming a node renames its relationships.
2. Anonymous elements under `merge` (RFC-009 7.19): `merge(A, A)` would hold each twice. One candidate is to require identifiers and point to `identify`; `merge(part(A)) = A` would then hold only for graphs with no anonymous elements.
3. What becomes of header records (section 5.3).
4. Whether an input may be a layout directory.

### 4.2 `partition`: one graph into several

**What works with shell tools.** Cutting the stream with `split -l` falls between elements, as section 3 shows, and `awk` with `RS=""` cuts a multiline file between elements too.

**What fails: a piece with references to elements it does not hold.** Cut a five-element graph in two; the first piece holds a relationship that refers to an element in the second:

```
$ relate-gram check --join odd.gram
error[id.undefined-reference]: `grace` is referenced but no input defines it; ...
$ relate-gram check --join odd.gram even.gram
checked 2 file(s): 0 error(s), 0 warning(s)
```

Each piece is incomplete alone and the pair is whole. This is intended: RFC-009 goal G3 asks for pieces that "can be read, edited and checked on their own", and a piece with outside references can be read and edited, and is checked on its own only with a statement of what it expects from outside. Shell tools cut without saying so.

**The operation.** Every element is defined in exactly one part, so `merge` of the parts gives the graph back, anonymous elements included. A part with references to elements elsewhere is a partial graph, which is what the name says. gram writes a reference inline as a bare `(grace)`, so a part is syntactically complete and the incompleteness shows only in checking. Replicating the cut element into each part, as vertex-cut partitioners such as PowerGraph do, would write its definition twice.

**Open for ADR-024:**

1. What it cuts by: a hash (the layout), an identifier prefix, a label or property, a query and its neighbourhood (RFC-009 7.20). `cat`, `split -l` and `awk` already cut without regard to meaning.
2. How references that leave a part are reported, and whether a closed partition (one `sum` can rejoin) can be asked for.
3. Where part names come from data, which names are safe. A safe name is a nonempty run of letters, digits, `.`, `_` and `-` that does not begin with `.`; a path separator, a `..` component, a NUL byte or a drive prefix never passes. Nothing is written outside the output directory, and no symbolic link is followed.

### 4.3 Names

`sum`, `merge` and `partition` (`part`) were chosen. `sum` is the type-theory word for a union that keeps both sides. `join` and `split` were set aside for these operations. `merge` shares a word with git merge and the merge driver, and `partition` with the layout's partition files, which are one instance of it.

## 5. The header record

A gram file may open with one record, `{kind: "property-graph", name: "team"}`, before any element. The gram grammar and ADR-003 call it the top-level record; this note and the commands call it the **header record**, which is what most people will call it, by analogy with the header row of a CSV file. The analogy is close: it comes first, there is at most one, it describes the file and not any one row, and a tool that reads the rows has to decide what to do with it.

### 5.1 What the header record is

In gram-frame (0.1.10) a file is a frame: a table of elements in which row 0 is "the frame itself", the outermost pattern, and every other element is implicitly a member of it. The header record is that row's record, which is why a file has one and why it comes first. Nothing in this repository says so; ADR-003 (the first phase: the `kind` is checked and the other properties are reported as not stored), ADR-005 (where they are stored later), ADR-021 (where the multiline format writes it) and ADR-022 (the root file of a layout) each cover a part. The file-level element is the idea that joins them, and the idea is not written down.

The frame row has an identifier and labels in the data model, but the grammar's root is a bare record (`seq(optional(record), repeat(pattern))`), so they are always empty. A file has properties and no labels, and `kind` is used where a label would be. Giving the file-level element labels needs a change to tree-sitter-gram and gram-frame; it is not ours to make here (section 5.4).

### 5.2 Today

```
$ relate-gram normalize --lines rec.gram
{kind: property-graph, name: team, owner: ada}
(a1:Person {name: Ada})
(a2:Person {name: Grace})
(a1)-[:KNOWS]->(a2)

$ relate-gram normalize --lines rec.gram | tail -n +2 | relate-gram check -
checked 1 file(s): 0 error(s), 0 warning(s)
```

In the stream the header record is one line, and skipping it with `tail -n +2` gives a valid headerless graph, as skipping a CSV header does. Three things are missing:

- **No way to know a header is there.** A stream with no header record starts with an element, so a blind `tail -n +2` drops it. A script has to test that line 1 begins with `{`.
- **The multiline format spans several lines.** The header runs from `{` to `}` with a blank line after it, so a line count does not skip it.
- **It cannot sit anywhere but first.** `cat team.gram rec.gram` is a syntax error at line 1 (section 4.1).

### 5.3 Proposed

Flags on the commands that write gram (`normalize`, `export`, and `sum`, `merge` and `part` once they exist):

| Flag | Gives | CSV analogue |
|---|---|---|
| `--no-header` | the graph without its header record | `tail -n +2` |
| `--header-only` | the header record alone, as a gram file of one record | `head -1` |

Together they make the two halves addressable: `normalize --lines g.gram --no-header | sort | ...` for the rows, `normalize g.gram --header-only` for the header. Both read the same parse the other commands do, so neither depends on where the header ends.

Terminology follows: help text, messages and docs say "header record"; the parser and the ADRs may keep "top-level record" and say once that they mean the same. Diagnostic codes keep their names (`file.record-not-stored` is a code people may match on); a message may say "header record".

For ADR-024:

1. **`sum`, `merge` and header records.** One candidate: inputs with no header record, or with equal ones, give a result with that header record. Inputs whose header records differ are an error that names both files and the keys that differ, not today's unlocated syntax error. `--header FILE` sets the result's header record (and replaces any), and `--no-header` writes none. This is the CSV problem: concatenating files with header rows is wrong unless each header after the first is dropped, and the tool is the place that does it.
2. **`partition` and header records.** Partition files carry none (`identify` already refuses one in a partition file). The graph's header record goes in the layout's root file.
3. **Where the graph's own keys live in a layout.** ADR-022 puts the layout keys (`kind`, `files`, `partition`) in `root.gram` and says other keys are handled as ADR-003 and ADR-005 say, but does not say that graph keys such as `name` may sit beside them, or how partitioning into a layout and reading it back carry them. This should be settled, or ADR-022 amended, before anything writes a root file.

### 5.4 Labels for the file-level element: options for the grammar

Not decided, and not ours to build here: the grammar belongs to tree-sitter-gram and its reader to gram-frame. The frame row already has an identifier and labels in its data model (section 5.1); only the syntax is missing. The header record would get special syntax that is sugar for a pattern, in the way gram has other reminders of special cases, while the semantics stay "everything is a pattern".

What is true today (tested with the grammar in `main`): `[[:SocialGraph {k: 42}]]` and `@@:SocialGraph {k: 42}` are both syntax errors, so the grammar can claim either without invalidating a file. `@name(value) pattern` is an annotation on the pattern that follows. `[:SocialGraph {k: 42}]` already parses as a pattern with a head and no members. A closing `]]` already occurs legitimately, as in `[g:G | [h:H | (a)]]`.

**Option A: a double-bracket header.**

```
[[:SocialGraph:Personal { k: 42 }]]
(a:Person {name: "Ada"})
```

- Sugar for the existing head, `[id:Labels {record}]`, with doubled brackets as the marker for the file.
- Room for an identifier, `[[social:SocialGraph {...}]]`, which could carry the graph's name.
- Opens with `[[`, which no pattern can start with; the close stays two `]` tokens.
- Brackets delimit it, so a multi-line header in the multiline format has a clear end.
- Questions: how a header reads in the stream (one line, as now); whether members may follow the head inside the brackets.
- Neighbours: TOML writes headers as `[table]` and `[[array]]`; there double brackets mean an array element. Markdown vaults (the survey in RFC-009) put file-level data in a YAML front matter block between `---` lines at the top, which is a header with a closing delimiter; it is read by tools that find the first two `---` lines, not by one-line tools.

**Option B: an `@@` header line.**

```
@@:SocialGraph { k: 42 }
(a:Person {name: "Ada"})
```

- A one-line marker with no closing delimiter, so `head -1`, `grep '^@@'` and `awk` find it as they find a CSV header.
- A new sigil with one use. `@` already starts an annotation, which describes the pattern after it; the rule would be that `@@` is the exception, and the only record that may carry labels.
- In this project `@@` is already the name of the reserved graph for `Graph` meta nodes (ADR-005, proposed). The header and that graph could be the same thing, or a source of confusion; that is our decision, not the grammar's.
- Questions: whether an identifier is allowed (`@@social:SocialGraph`); how it reads next to an annotation extension (ADR-019) that also uses `@`.

**Other candidates noted, not worked through:**

- **Status quo.** The header stays a bare record and `kind` stands in for a label. Costs nothing; labels stay inexpressible.
- **Labels before a bare record.** `:SocialGraph {k: 42}`, no brackets or sigil. A leading `:` cannot start a pattern, so it is unambiguous and `{k: 42}` stays valid. It has no marker that says "this is the file".
- **A first pattern marked by position.** `[:SocialGraph {k: 42}]` already parses; the rule would be that the first such pattern with no members is the header. No new syntax, and an ordinary pattern can no longer be written there.

**What every option has to satisfy, for us:**

1. A bare `{...}` header stays valid as the case with no labels, since existing files and the multiline format (ADR-021) depend on it.
2. One standard spelling for the writer, and a one-line stream form.
3. At most one per file, and first.
4. A meaning for the labels on our side. One candidate is labels on the `Graph` meta node of a later phase; until then they would be reported as not stored, as the header's properties are today.

**Open for the design, whichever option:** whether the header takes an identifier (and so whether the graph name moves from a `name` property to the identifier); whether `kind` becomes a label or stays a property; whether members may be written inside the header.

## 6. Showing the problem before the decision

The next ADR is about to decide how these operations behave, and so far the only description of the problems is prose. A demo that shows them is stronger.

**Proposal: a problem demo precedes the ADR, and the same demo gains the tool's half when the tool ships.**

1. A demo directory `demos/NN-<topic>/` with `run.sh` and `expected.txt`, as the existing demos are. Its first half ("without the tool") runs plain `cat`, `sed`, `split` and `grep` against fixture files and records, in `expected.txt`, what works and what fails. `demos/run.sh` and CI already run every demo, so the problem is pinned: if a later change to the multiline format or the check changes what `cat` does, CI says so.
2. The ADR cites the demo in its Context, as the evidence. The ADR does not have to argue that a problem exists; it points at the output.
3. The implementation adds the second half ("with `join`") to the same `run.sh` and updates `expected.txt`. The first half stays, unchanged, as the record of why the tool exists. The cases the first half shows failing succeed in the second.
4. Cases that matter beyond a demo become conformance cases when the tool ships (ADR-015), as `identify` did.

How this differs from the existing steps. A spike answers an open empirical question with a measurement and is limited in scope. A problem demo shows a behaviour to a reader, stays in the tree, runs in CI and grows. It is closer to a failing test written first. The RFC says what and why; the demo says "look"; the ADR says what to do.

Adopting it changes the process for all later work, so the adoption is a separate change with its own review and is not part of this note's PR. The three small changes it needs: a line in `CLAUDE.md` (the process now reads RFC, problem demo, ADR, spec, implementation), an "Evidence" pointer in the ADR template's Context (`/adr-create`), and a first entry.

## 7. Order of work

1. Settle the open points that block ADR-024: sections 4.1, 4.2 and 5.3. Section 5.4 does not block it: a grammar change that adds labels would arrive later as an upstream request.
2. Demos 12 to 14 hold the "without the tool" half and run in CI. Their fixtures still show the failures these operations address; a case for `merge(A, A)` and `sum(A, A)` is not yet among them by name.
3. Draft ADR-024 on `sum`, `merge` and `partition`, citing the demos.
4. Implement the conversions of section 2.3 with the layout (ADR-022) and the operations of ADR-024 after it, each adding its half to its demo.
