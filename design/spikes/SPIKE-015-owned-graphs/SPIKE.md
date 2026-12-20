---
id: SPIKE-015
title: Owned Graphs, Cross-Graph Relationships and Proposals
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-015: Owned Graphs, Cross-Graph Relationships and Proposals

## 1. Question

Several writers can share one dataset in three ways:
- **One shared graph in element files.** Anyone edits anything, and git and the strict check sort it out. This is the best setup from SPIKE-012.
- **One graph with partitioned identifiers.** Each writer mints identifiers under its own prefix and adds to its own files (SPIKE-013).
- **Owned graphs.** Each writer owns named graphs and edits only those. Relationships between elements of different graphs are allowed. A change to an element in a graph the writer does not own is a **proposal**: an entry appended to the writer's own log, its **outbox**, which the owner applies or refuses. This is the design note's third surface (its section 2.8).

The question is what owned graphs buy and what they cost, compared with the other two:
- false conflicts and silent damage;
- how legibly a real conflict reaches the person who must settle it;
- how many steps and commits one change to a neighbour takes;
- what happens when an owner is gone, or an element changes owner;
- whether ownership can be enforced by path.

It also asks how annotations fare as a graph of their own. RFC-009 open question 7.9 (several graphs) and the composition layer are the parents. The rubric rows are R1 (false conflicts), R2 (silent damage), R3 (conflict legibility), R5 (composition) and R10 (swarms).

## 2. Method

**Prior art first.** A short survey (`prior-art.md`, with sources) covered 12 systems:
- Linked Data linksets;
- Neo4j composite databases;
- GQL and SQL/PGQ;
- RDF named graphs and nanopublications;
- Web Annotation;
- ActivityPub;
- per-writer logs in CRDT systems;
- event sourcing;
- the single-writer principle;
- Uberon's identifier ranges;
- CODEOWNERS;
- OpenStreetMap's versions.

**The convention under test** (`harness/run15.py`):
- **One file per graph.** `graphs/<g>.gram` holds one element per line, sorted.
- **Identifiers are qualified by their graph:** `people.ada`, `staffing.w1`, `a.dee`. gram's symbols allow a dot, so these need no quoting. `cat graphs/*.gram` is then the whole dataset, `grep people.ada` finds every reference to Ada in every graph, and the strict check sees every reference across graphs.
- **A bridge.** A graph that holds only relationships between other graphs' elements is a bridge (`staffing`). A writer's own graph may also hold relationships to elements of other graphs.
- **`OWNERS`** names one writer per file, and a `parent` who may act for an absent owner:
  ```
  graphs/people.gram hr
  graphs/staffing.gram pm
  outbox/b.gram b
  parent steward
  ```
- **Writers create in their own graph.** A writer edits only its own files, and creates new elements in its own graph (`a.dee`). Creating never needs a proposal.
- **Proposals and replies.** Everything else outside its own graphs goes to its outbox, `outbox/<w>.gram`, as a gram subject pattern whose member is the target:
  ```
  [b.p1:Proposal {to: hr, op: set, key: role, old: engineer, new: manager} | people.ada]
  [a.p1:Proposal {to: hr, op: create} | (people.dee:Person {id: dee, name: Dee})]
  ```
  An owner answers in its own outbox:
  ```
  [hr.r2:Reply {status: conflict, reason: "role: base engineer, now lead, proposed manager"} | b.p1]
  ```
  Both lint clean with `gram lint`. A writer's entries are numbered in one sequence with no gaps. A proposal with no reply is pending.
- **Deletion.** A writer deleting a node proposes the deletion of every relationship to it that it can see, each to that relationship's owner, as `model.apply`'s cascade does.
- **Renames.** A rename leaves an alias, `(people.ada:Moved {to: people.lovelace})`, as in SPIKE-013.
- **Moving an element to another owner.** The current owner leaves an alias to the new identifier, and proposes `create` to the new owner.

**Owners apply proposals by compare-and-set**, in one of three ways:

| Mode | Applies a proposal when | Like |
| --- | --- | --- |
| `property` | the property's current value is the proposal's old value | a merge by property with the base |
| `element` | the element's current version (a hash of its content) is the version the proposer saw | OpenStreetMap's version numbers, EventStoreDB's expected revision |
| `hybrid` | `property` for nodes, `element` for relationships | |

In every mode:
- A proposal already in effect is acknowledged.
- A proposal for an element that is gone is a conflict, except a deletion.
- A proposal whose target has moved to another graph is forwarded to its new owner.
- An owner deleting a node also deletes the relationships to it in graphs it owns.

**Runs.** For each scenario:
- writers `a` and `b` each commit on a branch;
- `main` merges both with plain git;
- an ownership check compares each commit's author with `OWNERS` for every file it touched;
- owners take turns applying the proposals addressed to them, one commit each, in rounds until nothing is pending;
- the strict check (SPIKE-012) runs on `cat graphs/*.gram` after the merge and after every owner's commit, and also requires every alias to point at a defined node;
- the final graph, with aliases resolved and qualifiers removed, is compared with the scenario's expected graph.

Two ownership assignments:
- **O1:** neither writer owns the shared data. `hr` owns `people`, and `pm` owns `projects` and the bridge `staffing`. Every edit to shared data is a proposal.
- **O2:** writer `a` owns all the shared data, and `b` proposes.

**Scenarios.**
- **Series A to C of the note.** Under owned graphs, B4 (two writers create one identifier with different content) cannot happen: `a.dee` and `b.dee` are two elements, so it is scored as clean with both kept.
- **The scope's P series** (the note's section 4.1). Four map onto series A to C and three are new:

| Scenario | What happens | Run as |
| --- | --- | --- |
| P1 | two writers change one element neither owns | A2, and every other A scenario, under O1 |
| P2 | two proposals set one property to different values | B1 under O1 |
| P3 | a proposal whose old value is out of date | B1 under O2: the owner edits directly, and the proposal is stale |
| P4 | a writer proposes, and the owner is gone | A1 under O1 with `hr` absent, without and with escalation to the parent after one round |
| P5 | an element moves to another owner while others refer to it | new: `a` hands `a.dee` to `people`; `b` relates to `a.dee` and proposes an edit to it |
| P6 | a relationship between elements of two graphs, created by a third writer | A5, A6, A7 and C1 under O1: the writer's own graph holds it |
| P7 | a commit that changes a graph its writer does not own | new: `a` edits `graphs/people.gram` directly |
| D8 | annotations in a graph of their own | new, in two branches: `a` annotates Ada from its own graph; `b` proposes deleting Ada |
| D9 | a bridge endpoint deleted | B3 under O1: one node deleted, another writer's new relationship to it |

To reproduce, from `harness/`:

```
python3 run15.py ../../../../target/release/gramtool ../../../../target/release/relate-gram WORKDIR
python3 report15.py WORKDIR > ../results/report.md
```

## 3. Time-box

One working session: the survey (run alongside), the harness, two rounds of runs, and this write-up.

## 4. Notes

- **2026-12-19, qualified identifiers in the files.** The note's section 2.8 imagined local identifiers made unique by the graph's name. Writing them qualified in the files themselves (`people.ada`) costs a few characters, but keeps G2: `cat` of all graphs loads as one dataset, and line tools work across graphs. With local identifiers, a joiner would have to qualify them, and `grep ada` would match every graph's `ada`.
- **2026-12-19, outboxes outside the data.** Proposals are gram subject patterns, which relate-gram does not load (pattern notation is out of its scope), so outboxes are read by the owners' tool, not by the loader. They lint clean with `gram lint`.
- **2026-12-19, forwarding.** The first run refused P5's proposal ("a.dee is gone"): the old owner had to process it before the new owner had created the element. Forwarding by the alias, without waiting for the target to exist, fixed it.
- **2026-12-19, the hybrid mode was added after the first results.** `property` let B5 through: a relationship's type changed while another writer set a property on it. `element` caught B5, but refused five independent edits. Treating a relationship as one versioned value, and a node as a map of properties, gave the best of both.
- **2026-12-19, the owners are simulated.** In the harness, owners apply every proposal that passes compare-and-set at once, in a fixed order. A person or agent would decide; the counts here are a lower bound on waiting.

## 5. Findings

### 5.1 Series A to C

Out of 16 that expect a clean merge, and 6 real conflicts (B1, B2, B3, B5, B6, C5; B4 cannot occur):

| Configuration | Clean and correct | Caught | Silent damage | False conflicts | Proposals | Owner commits | States failing the check on the way |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1, compare by property | 16 | 5 | B5 | – | 33 | 20 | 2 (A10, C5) |
| **O1, hybrid** | **16** | **6** | – | – | 33 | 20 | 2 (A10, C5) |
| O1, compare by element version | 11 | 6 | – | A2, A3, A11, C2, C6 | 33 | 20 | 2 (A10, C5) |
| O2, compare by property | 16 | 5 | B5 | – | 15 | 15 | 0 |
| **O2, hybrid** | **16** | **6** | – | – | 15 | 15 | 0 |
| O2, compare by element version | 11 | 6 | – | A2, A3, A11, C2, C6 | 15 | 15 | 0 |

For comparison, the best earlier setups:
- one shared graph in element files with the strict check (SPIKE-012) had 15 clean, 6 of 7 caught, and B5 silent;
- with SPIKE-014's merge driver it had 16 clean and the same 6 of 7.

`results/report.md` has every run.

- **No git conflict in any run.** Each file has one writer and outboxes only grow, so git never has to combine two writers' edits. The conflicts move to the owners, who see them one proposal at a time.
- **Hybrid compare-and-set is the first configuration in these spikes with no false conflict and no silent damage.** A node is a map whose properties are compared one by one. A relationship is one value, compared by version, so a changed type against a new property (B5) is reported.
- **Conflicts read well.** A conflict reply names the proposal, the property, and the base, current and proposed values. It sits in the owner's outbox, where the proposer can find it by the proposal's identifier: `role: base engineer, now lead, proposed manager`. In `element` mode the reply only says that the element changed since the proposal.
- **The check still does the work across graphs.** B3 (a node deleted while another writer adds a relationship to it) passed every owner. It failed the strict check as a dangling reference, `projects.gram`, in the other writer's graph. Ownership does not replace the check.
- **Deleting across graphs passes through a broken state.** In A10 and C5, the node's owner deleted it before the bridge's owner deleted the relationships to it. Between the two commits, `main` failed the check. Under O2, one owner held both and did both at once.
- **The cost is in steps and commits.** Under O1, 33 proposals and 20 owner commits for 24 scenarios, against no extra commits for a shared graph. One change to a neighbour is three commits: the proposal, the merge, the owner's apply. Under O2, writer `a`'s own edits needed none.

### 5.2 Owners, moves and enforcement

| Scenario | Result |
| --- | --- |
| P3, a stale proposal | Reported by the owner: the owner's own edit had changed the value the proposal expected. |
| P4, owner gone | The proposal stayed pending through every round. With escalation, the parent applied it in round 2; the ownership check allows the parent. |
| P5, element moves owner | Clean and correct: the edit proposed to the old owner was forwarded to the new one, and the reference followed the alias. `main` failed the check twice on the way, until the new owner created the element: the alias pointed at an element that did not exist yet. |
| P7, editing another's graph | Caught by the ownership check: `a changed graphs/people.gram`. |
| D8, an annotation graph | The annotation survived the deletion of what it annotated, and the check reported it as a dangling reference (`people.ada`), an orphan in Hypothesis's terms. |

**Annotations.** As a graph of their own, annotations need no proposal and cannot conflict with the annotated graph. Under ownership, annotations inline in the annotated graph (ADR-019's form) would each be a proposal to that graph's owner. That would make every annotation wait on the owner, so annotation graphs suit owned graphs better.

### 5.3 What the prior art adds

(Sources in `prior-art.md`.)
- **Relationships across graphs are usually not allowed.** In Neo4j composite databases, relationships "cannot span across graphs", and SQL/PGQ requires an edge's ends to be in the edge's own graph. Both join graphs through proxy nodes or a separate linking graph. A bridge as a graph of its own is the common answer. None of these systems says what happens when the far end is deleted.
- **Endpoints are found broken after the fact, not prevented.** VoID says nothing about broken links; DSNotify finds them later. Hypothesis keeps orphaned annotations and lists them. OpenStreetMap is the exception: it refuses to delete an element that something still references (`412 Precondition Failed`). That would be a stricter owner policy than this spike's.
- **Compare-and-set on a version is common** (OpenStreetMap's `409 Conflict`, EventStoreDB's expected revision), and so is "change X to Y" (Wikipedia's edit requests). ActivityPub carries neither, so the last write wins.
- **Ownership is enforced outside the data.** CODEOWNERS fails open: an owner who does not exist is skipped. ActivityPub accepts a Delete only from the object's own server.
- **For an owner who is gone, the precedents are an explicit transfer** (Kafka's opt-in "unclean" leader election, which can lose writes), **or a timeout** (Wikipedia counts some requests as declined after six months).
- **Uberon rewrites temporary identifiers, and every reference to them, in one commit** before a merge. That is a way to move an element without leaving an alias.

## 6. Conclusion

**For RFC-009 7.9 and the composition layer.** Owned graphs are viable in plain git. They remove git conflicts entirely, because every file has one writer. With hybrid compare-and-set, they merged every independent change and caught every real conflict in series A to C, the first setup in these spikes to do both. That holds without a merge driver, under hosted merges and with jj, because nothing depends on how git combines text.

**What they cost:**
- a proposal, a wait and an owner's commit for every change to a neighbour;
- an owner who must be present, or a parent to escalate to;
- passing states that fail the check while a change spans owners;
- an alias whenever an element changes owner.

That suits the note's workflow families unevenly:
- **W4 (generated plus curated) and W5 (partitioned)** fit well: most changes stay inside one's own graph.
- **W1 (people and agents editing one shared graph)** pays for every edit. There, one shared graph with the strict check, or with the driver of SPIKE-014, remains the better fit.

**Where it would live (the note's 2.8).** Every mechanism here was a convention over files plus a tool:
- `OWNERS` and a path check;
- outboxes of gram patterns;
- compare-and-set when applying.

Nothing needed the database. That favours a framework above the files and Relate (relate-gram, or an agent harness, applying proposals), with Relate needing only to read the qualified identifiers. Folding it into Relate would add a Cypher write outside one's graph becoming a proposal. That is later work, behind named graphs.

**Requests and follow-ups this adds** (recorded in the note's section 4.12):
- relate-gram:
  - **Qualified identifiers for named graphs.** `graph.local` as the element identifier, so that `cat` joins graphs and the strict check covers references across them; and a check that every alias points at a defined element. *Measured: SPIKE-015.*
  - **A proposal applier.** Read outboxes, apply by compare-and-set (by property for nodes, by version for relationships), append replies, forward through aliases. Plus a path-based ownership check from an `OWNERS` file. *Measured: SPIKE-015.*
  - **A report that names the owner of each dangling reference**, so that a deletion across graphs reaches the bridge's owner. *Measured: SPIKE-015, B3, D8.*
- gram notation:
  - **Subject patterns for proposals and replies.** They lint clean today, so no change to gram is needed. A convention for the record keys (`to`, `op`, `key`, `old`, `new`, `version`, `via`, `status`, `reason`) should be written down. *Measured: SPIKE-015.*
- Relate:
  - **Reading qualified identifiers as graph plus local identifier**, when named graphs arrive (`RELATE_PREVIEW=ontology`). *Pending relate-gram's second phase.*

Text for RFC-009 when it is next revised:

> Measured on 24 merge scenarios and 4 ownership scenarios (SPIKE-015): with one writer per graph file, identifiers qualified by their graph, and changes to another writer's graph proposed in an append-only outbox and applied by the owner with compare-and-set (by property for nodes, by version for relationships), plain git never conflicted, every independent change merged, and every real conflict was reported to the owner or caught by the strict check. The costs are a proposal and an owner's commit per change to a neighbour, a parent to act for absent owners, aliases when ownership moves, and passing states that fail the check while a deletion spans owners. Owned graphs fit generated and partitioned data; one shared graph with the strict check remains the better fit where many writers edit the same elements.
