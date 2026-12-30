# Merge scenarios

What happens when two branches change one graph and git merges them. The scenarios are the series A, B and C of
SPIKE-010 (`design/spikes/SPIKE-010-merge-baseline`): a base graph and a change on each of two branches, such as
"set a property on two distant nodes" or "delete a node; add a relationship to it". `run.sh` applies each to a
scratch git repository with real `git merge`, runs `relate-gram check --join` on every merge that git accepted,
and prints one result per scenario.

```bash
cargo build --release
scripts/merge-scenarios/run.sh            # the table for today's export; compare with expected.txt
```

`cargo test --test merge_scenarios` runs it and compares the table with `expected.txt`.

## Reading the table

| Result | Meaning |
|---|---|
| `ok` | merged without a conflict, passed the check, and is the graph a correct merge gives |
| `FC` | a false conflict: the edits are independent and git stopped anyway |
| `c` | a conflict where one is right |
| `caught` | merged without a conflict into a graph the check rejects |
| `WRONG` | merged without a conflict, passed the check, and is not the right graph |
| `MISS` | a conflict was expected; merged cleanly and passed the check |
| `miss*` | as `MISS`, the accepted miss of ADR-020 section 2.4 (a relationship's type changed on one branch, a property set on it on the other: scenario B5) |

The first summary line counts the 16 independent edit pairs of RFC-009 section 2 (series A, and C1, C2, C4, C6)
that merged without a conflict. On today's export it is 3 of 16 (A1, A7, A12), the figure in the RFC.
`WRONG` and `MISS` are silent damage; `caught` is damage the strict check stops. On a layout where B5 merges
cleanly (one property per line), it shows as `miss*`.

## Forms

A form says how a graph is written into the repository. `export` writes one file as `relate-gram normalize`
does, which is today's export. A later layout adds a form to `run.sh` (`form_write`, `form_join`) and is measured on
the same scenarios: `run.sh export NEWFORM` prints a section for each. `multiline` writes the file with
`relate-gram normalize --format multiline` (ADR-021); its table is `expected-multiline.txt`: 9 of the 16 pairs merge cleanly
(A1, A2, A3, A7, A8, A9, A10, A12, C4), the damage cases are still caught, and the false conflicts left are the ones
where both branches add a property or an element at the same place (A4, A5, A6, A11, C1, C2, C6). Before ADR-021's
amendment (a comma after every property) the count was 8 and A2 conflicted.

`layout` writes a layout directory with `relate-gram export --dir` (ADR-022), 4,096 files unless `LAYOUT_FILES` says
otherwise; its table is `expected-layout.txt`. Each scenario's relationships are renamed to `start~identifier` first,
as ADR-023 requires. 11 of the 16 pairs merge cleanly (A1, A2, A3, A4, A7, A8, A10, A12, C1, C2, C4), the same at 16
files, and the damage cases B3 and C3 are still caught by `check` on the directory. SPIKE-019 also measured 11 for partition
files with one property per line at 16 files. Before ADR-021's amendment this form gave 10 (A2 conflicted). A4 and C1 (concurrent creations) merge now, since they fall in different
files, and A9 (both create 100 nodes) and A5, A6 (both add a relationship from one node) still conflict, because the
new elements share a file or sit side by side.

## The scenario files

`scenarios/<id>/` holds `base.gram`, `ours.gram` and `theirs.gram` (the graph before and after each branch's
change), `expected.gram` (what a correct merge gives, absent when a conflict is expected) and `scenario.txt`.
They were rendered from SPIKE-010's `scenarios.py` by `port-from-spike.py`, which is kept for provenance; the
script needs only the committed files.

## Many writers creating data

`writers.sh` is the other direction: not two branches editing one graph, but 32 writers (or `WRITERS=N`) each
creating new elements on their own branch, merged as a tree in real git and then checked with `check --join`. It
is the test for a graph that agents write to at the same time, such as agent memory (ADR-023, RFC-009 5.2).

```bash
scripts/merge-scenarios/writers.sh                 # both forms; compare with expected-writers.txt (about 90 s)
WRITERS=8 scripts/merge-scenarios/writers.sh one-file
```

The base graph is 4,096 nodes minted by 1,024 earlier writers and a hub node. Every writer creates 5 nodes and
5 relationships with minted identifiers (a root prefix and a counter; a relationship is `source~suffix`). The
script writes the identifiers itself, since the minting command does not exist yet. A form is a stand-in layout:
`one-file` is one sorted file and `partitioned` is 256 files by a hash of the partition key, each sorted, one element per line.
The edits are independent, so every conflict is a false conflict, except where two writers mint the same identifier.

| Scenario | 32 writers, both forms | What it shows |
|---|---|---|
| W1 own topic | `ok`, 0 of 31 merges conflict | creations under distinct prefixes merge without a conflict |
| W2 relationships from a hub | `FC`, 31 of 31 | the hub's identifier prefixes every such relationship, so all writers insert into the same gap after the hub |
| W3 relationships to a hub | `ok`, 0 of 31 | the same relationships written from the new node (`new~suffix`) land beside the new node and do not collide |
| W4 the same person | `dup*` | merges and passes the check with 32 people named Ada: identity does not detect duplicates by meaning |
| W5 copied prefix and counter | `c` | two writers minting under one prefix make a real conflict, which git reports |
| W6 sequential identifiers | `FC`, 31 of 31 | today's `n300`, `n301`, ... collide for every pair of writers: the control |

`IDENTIFY=1 scripts/merge-scenarios/writers.sh` has each writer type its new elements without identifiers and name
them with `relate-gram identify` under its own `RELATE_GRAM_WRITER` (counter 1), instead of the script minting
them; the rows are the same as above (W6, today's sequential identifiers, is unchanged). One known limit stays: a
writer who adds the same relationship twice, unnamed, creates two relationships, since `identify` names what it is
given and does not look for equal ones.

Reading it: a conflicted merge is abandoned and the right-hand work is lost, so the `elements` column shows
what survived against what was written. `DEBUG=1` prints each conflict and `ONLY=W2` runs one scenario.

W2 is a rule for writers, not only a measurement: a relationship from a shared entity to a new node costs a
conflict per concurrent writer, while the same relationship written from the new node costs none. Relationships
should start at the element being created.
