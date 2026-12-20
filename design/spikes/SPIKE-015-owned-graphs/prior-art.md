# SPIKE-015 prior art: bridges, proposals, ownership

Brief survey for the owned-graph design: each writer owns a named graph (a folder), cross-graph relationships live in a
*bridge* graph, and changes to someone else's graph go through a *proposal* appended to the writer's own outbox.
Each item ends with lessons (a) naming a foreign element, (b) target deleted or renamed, (c) old value or version in a
proposal, (d) how ownership is enforced, (e) owner unresponsive or gone. "Not found" means I could not confirm it from a
primary source.

## Bridges and cross-dataset links

### 1. Linked Data link sets (VoID, owl:sameAs, DSNotify)
- VoID defines `void:Linkset`, a `void:Dataset` holding "RDF links between two datasets". It names exactly two targets
  (`void:subjectsTarget`, `void:objectsTarget`) and should have one `void:linkPredicate` (for example `owl:sameAs`). Use one
  linkset for each predicate. Whether the linkset belongs to a dataset is a separate statement (`void:subset`).
  https://www.w3.org/TR/void/
- VoID says nothing about keeping links current or about broken links.
- DSNotify (Popitsch and Haslhofer, WWW 2010; J. Web Semantics 2011) detects change events in remote datasets: it monitors
  them and matches moved resources by feature similarity, so actors can repair links. It separates *structurally* broken links
  (the target can no longer be fetched) from *semantically* broken ones (the meaning changed).
  https://eprints.cs.univie.ac.at/2863 , https://archives.iw3c2.org/www2010/proceedings/www/p761.pdf
- Lessons: (a) global IRIs, with linksets declared as datasets that name both ends and the predicate. (b) Nothing breaks
  at write time, and finding broken links is a separate after-the-fact process (DSNotify). Detection needs a feed of
  change events or a periodic scan. (c, d, e) Not applicable. The publisher of a linkset owns it, not the owners of the
  targets.
- Takeaway for us: a bridge looks like a linkset. Declare which two graphs it joins (it could join more) and check its
  endpoints in CI rather than at write time.

### 2. Neo4j composite databases (Fabric)
- The docs state that "relationships cannot span across graphs". Cross-graph data is joined with a *proxy node* that
  "only contains the" ID property of the real node in the other constituent.
  https://neo4j.com/docs/operations-manual/current/scalability/composite-databases/concepts/
- Queries choose a constituent with `USE` (or `graph.byName(...)`). A transaction may read several graphs but write only
  one.
- Neo4j's own blog suggests a separate writable "shadow" database for cross-graph links. Each `:Shadow` node carries
  `sourceGraph` and `sourceId` and points back to the original, and the source graphs are never changed.
  https://neo4j.com/blog/graph-database/build-a-knowledge-layer-connect-your-data-sources-with-a-composite-database/
- Lessons: (a) a pair (graph name, id), held on a proxy or shadow node. (b) Not handled. The blog does not say what
  happens to a shadow node whose source is deleted, and the docs describe no sync. (d) Each constituent is a separate
  database, and a transaction can write only one.
- Takeaway: this is close to our bridge. The "shadow node with sourceGraph and sourceId" is the explicit form of a bridge
  endpoint.

### 3. GQL (ISO/IEC 39075:2024) and SQL/PGQ (ISO/IEC 9075-16)
- GQL queries name a graph from the catalog with `USE` (or a session's current graph). The standard text is paywalled, and
  I did **not** find a primary statement on whether an edge may join nodes of two graphs. The Wikipedia summary says only
  that the model prevents nesting graphs. https://en.wikipedia.org/wiki/Graph_Query_Language
- SQL/PGQ (Oracle 23ai's `CREATE PROPERTY GRAPH`): an edge table's `SOURCE` and `DESTINATION` must reference a vertex table
  "defined by a preceding vertex_tables_definition clause" of the **same** property graph, using `KEY(fk) REFERENCES
  VT(pk)`. https://docs.oracle.com/en/database/oracle/oracle-database/23/sqlrf/create-property-graph.html
- Lessons: (a) In PGQ an endpoint is a key-column value that references a vertex table, an ordinary foreign key. (b)
  Dangling edges follow the underlying FK constraints. If there are no constraints, the edge simply has no matching vertex.
  (I did not confirm the exact matching behavior.) (d) Not applicable.
- Takeaway: the standards keep edges inside one graph. A cross-graph edge needs a graph that contains (projections of) both
  ends, which is what a bridge is.

### 4. RDF named graphs, TriG, nanopublications
- TriG: a graph statement is "a pair of an IRI or blank node label and a group of triple statements". A graph label "may
  also reoccur as part of any triple statement". Because IRIs are global, a triple in one graph names a node "in" another
  graph just by using its IRI. Blank-node labels are shared across graphs within one document. https://www.w3.org/TR/trig/
- Nanopublications: a head graph links an assertion graph, a provenance graph and a publication-info graph. Trusty URIs
  (content hashes) make them immutable. A nanopub cannot be edited or deleted. Instead a new one is published with
  `npx:retracts` (valid only if "signed with the same public key") or `npx:supersedes`.
  https://nanopub.net/guidelines/working_draft/ , https://nanopub.readthedocs.io/en/latest/publishing/retraction.html
- Lessons: (a) global IRIs, so there is no graph qualifier on references. Membership in a graph is a fact about the
  statement, not about the node. (b) Not handled, apart from retraction notices. (c) Supersession links to the old
  nanopub by its hash, an exact version reference. (d) Ownership is by signing key. Only the same key may retract. (e) A
  nanopub from an absent author stays valid forever, and others can only publish competing assertions.
- Takeaway: small, separately owned graphs with an "assertion plus provenance" split fit nanopubs well. A content hash in a
  supersede or retract link is a ready-made compare-and-set token.

### 5. W3C Web Annotation Data Model; Hypothesis orphans
- An annotation is a separate resource with `body` and `target`. "The Target resource is always an External Web Resource."
  A `SpecificResource` adds `source`, `selector` (how to find the segment) and `state`. A `TimeState` with `cached` points
  to an archived copy, because "Web resources change over time". Text-position selectors are called "very brittle".
  https://www.w3.org/TR/annotation-model/
- The model does not define what happens when the target is gone.
- Hypothesis stores the anchor text (a TextQuoteSelector). If the text is not found on a later visit, the annotation
  becomes an **orphan**. It is kept, listed under "Orphans", with its anchor struck through.
  https://web.hypothes.is/help/what-are-orphans-and-where-are-they/
- Lessons: (a) target IRI plus several redundant selectors. (b) The annotation survives and is flagged as an orphan
  rather than deleted. (c) A `State` or `TimeState` records which version was annotated. (d) The annotator owns the
  annotation and the target owner has no say. (e) Not applicable.
- Takeaway: keep annotations in an annotation graph bridged to the target. Report an unmatched endpoint as an orphan and
  never delete it automatically. Keep a little redundant identifying data, such as the target's label or name, so an orphan
  can be re-anchored.

## Proposals and ownership

### 6. ActivityPub (outbox and inbox; Update and Delete)
- An actor POSTs activities to its own outbox. The server delivers them by POSTing to each recipient's `inbox`, which it
  finds by fetching the actor document.
- Server-to-server `Update`: the receiver must check that the update is authorized, at least that "the Update and its object
  are of same origin". Update replaces the whole object. `Delete`: the receiver removes the object only if it is "owned by the
  sending actor / server". The object may be replaced by a `Tombstone`, served with 410 Gone. Remote deletion "cannot be
  enforced". https://www.w3.org/TR/activitypub/ (§6.4, §7.3, §7.4, B.1/B.2)
- There is no standard "propose a change to someone else's object" activity. You send an activity, such as a reply or an
  `Offer`, to the owner's inbox, and the owner decides.
- Lessons: (a) global IRIs, with the origin implying the owner. (b) Tombstones keep references resolvable. (c) Neither old
  values nor versions are sent, so last write wins. (d) Ownership is enforced by origin and same-origin checks, and the
  spec mandates no auth mechanism. (e) If an actor's server disappears, its objects cannot be changed by anyone, and
  copies elsewhere go stale.
- Takeaway: outbox addressed to an owner is exactly the ActivityPub shape. Borrow the tombstone, and add what AP lacks: a
  version or old value.

### 7. Per-writer append-only logs (Automerge, Hypercore, SSB)
- Automerge: each change records an actor ID, a per-actor sequence number (starting at 1 and incremented by exactly 1) and
  its dependencies by SHA-256 hash. Implementations "MUST abort if there are missing changes for a given actor ID".
  https://automerge.org/automerge-binary-format-spec/ . That merge is the union of change sets is an inference from the
  history rule, not a quoted rule.
- Hypercore: an append-only log signed with Ed25519. Appending to a core that is not writable fails. Multi-writer setups
  (Autobase) combine several cores. https://docs.pears.com/building-blocks/hypercore
- SSB: one feed per identity. Each message carries `previous` (the hash of the prior message) and `sequence`. Once posted, a
  message "cannot be modified". https://ssbc.github.io/scuttlebutt-protocol-guide/
- Lessons: (a) (actor, seq) or a content hash. (b) Not applicable, since logs are never rewritten. (c) Each change names
  the hashes it depends on, a causal "this is what I saw" context. (d) Only the key holder can sign or append to a log.
  (e) A dead writer's log is simply frozen, and everyone else still merges it.
- Takeaway: one outbox file per writer, append-only, with per-writer sequence numbers. Merging outboxes in git is then
  conflict-free (union), and a gap in sequence numbers can be detected.

### 8. Event sourcing: expected revision (EventStoreDB / KurrentDB)
- An append passes an expected stream state: any, no stream, stream exists, or an exact revision. On mismatch, the client
  raises `WrongExpectedVersion` (.NET) or `WrongCurrentVersionError` (Python). A retry with the same event IDs is
  idempotent. https://docs.kurrent.io/clients/python/v1.3/appending-events ,
  https://docs.kurrent.io/clients/tcp/dotnet/21.2/appending.html
- The pattern separates *commands* (a request that may be rejected) from *events* (accepted facts, appended by the owner of
  the stream).
- Lessons: (c) the request carries the expected revision, and the owner rejects it if the revision is stale. (d) The
  aggregate or stream is the single writer. Commands come from anyone, and events come only from the handler.
- Takeaway: a proposal is a command and an applied change is an event. Give the proposal an expected version (or the old
  value) and an idempotency ID.

### 9. Single-writer principle; Kafka partition leadership
- Thompson's principle: a resource "should be owned by a single execution context for all mutations". Everyone else sends it
  messages. https://mechanical-sympathy.blogspot.com/2011/09/single-writer-principle.html
- Kafka: each partition has one leader that takes all writes, and followers in the in-sync replica set (ISR) are the only
  ones that can be elected leader. If no ISR member is alive, the partition becomes **unavailable** unless
  `unclean.leader.election.enable=true` (default false; older vendor docs differ), which trades lost writes for
  availability. https://docs.confluent.io/kafka/design/replication.html
- Lessons: (d) one owner per partition, recorded in shared metadata (the controller). (e) Leadership is handed over
  automatically to a caught-up replica. Handing it to a stale one is an explicit, opt-in, lossy override.
- Takeaway: keep the owner of each graph in one manifest file. Reassigning ownership is an explicit edit to that file, and
  "unclean" takeover by someone who has not caught up on the pending proposals should be a visible, deliberate act.

### 10. Uberon and OBO ontologies (ID ranges, temporary IDs)
- Confirmed: human editors each have their own ID range, defined in `uberon-idranges.owl`. Agents and occasional editors
  share a **Temporary IDs** range (normally `UBERON:99NNNNN`). The make target `allocate-definitive-ids` replaces temporary
  IDs with definitive ones from the **Automation** range and rewrites the axioms that refer to them. Run it as late as
  possible, just before merging, or after merging on master (which leaves ID-rewrite commits). Protégé does not read the
  file, so editors enter their range by hand. https://obophenotype.github.io/uberon/id-management ,
  https://ontology-development-kit.readthedocs.io/en/latest/InitialSetup.html
- Lessons: (a) a global CURIE with no graph qualifier. (b) An ID never changes once definitive. Renaming happens only from
  temporary to definitive at merge time, and every reference is rewritten in the same commit. (d) Ranges are a convention,
  checked by review and tooling.
- Takeaway: a per-owner ID prefix (or range) makes collisions impossible by construction. Temporary IDs rewritten at merge
  is a proven pattern for writers without a range, such as agents.

### 11. Git pull requests, CODEOWNERS, Gerrit Change-Id
- CODEOWNERS uses gitignore-style patterns, and "the last matching pattern takes the most precedence". It is enforced only
  when branch protection or a ruleset turns on "Require review from Code Owners". Then approval from any **one** listed
  owner is enough. An owner without write access, or one that does not exist, is silently not assigned, so nobody is
  requested for that path.
  https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners
- Gerrit's `Change-Id` footer identifies a change across amended or rebased commits, so each upload becomes a new patch set
  of the same review. https://gerrit-review.googlesource.com/Documentation/user-changeid.html
- Lessons: (c) a PR carries the whole diff, so its base commit is the old value. (d) Enforcement is by path and lives
  outside the data, in hosting policy. (e) A gone owner silently drops the requirement, a known hazard. Repository admins
  can bypass it.
- Takeaway: owner equals folder maps directly onto CODEOWNERS. Pair it with a CI check that each owner entry resolves, since
  GitHub fails open. A stable proposal ID, like Change-Id, lets a proposal be revised without becoming a new one.

### 12. Wikipedia edit requests; OpenStreetMap versions and changesets
- Wikipedia: on a protected page, propose the change on the talk page with `{{edit protected}}` (or semi or extended).
  Requests "must be accompanied by a detailed and specific description" in the form "Change X to Y", "Insert X after Y" or
  "Remove X". Fully protected pages need an administrator. Response "can take anywhere from a day to several months". COI
  requests are treated as declined after six months. https://en.wikipedia.org/wiki/Wikipedia:Edit_requests
- Wikidata-specific edit-request rules: not found.
- OSM API 0.6: element versions "are used for optimistic locking". Update or delete must send the version that "must match
  the version of the element you downloaded", and a mismatch returns **409 Conflict**. A delete of an element still
  referenced returns **412 Precondition Failed** ("Node #id is still used by way #id"), and diff uploads accept `if-unused`.
  An already deleted element returns 410 Gone. Every edit belongs to an open changeset, which is closed automatically
  after 1 hour idle, 24 hours or 10,000 edits. https://wiki.openstreetmap.org/wiki/API_v0.6
- Lessons: (b) OSM *refuses* a delete that would leave references dangling (412), and gives a deleted element a 410
  tombstone. (c) Wikipedia: the old value (X) and the new value (Y). OSM: the version number. (d) Wikipedia by protection
  level, OSM not by ownership at all. (e) Wikipedia: a backlog, any qualified editor may answer, and a timeout means the
  request is treated as declined.
- Takeaway: OSM's "delete refused while referenced" is the strict option for bridges, and Wikipedia's "Change X to Y" is
  the human-readable proposal form.

## Synthesis

- **Recurring mechanisms:** global identifiers qualified by owner or origin (IRIs, CURIE prefixes, (sourceGraph,
  sourceId)), single-writer logs merged by union, expected-version compare-and-set, tombstones instead of disappearance,
  and enforcement by path or origin that lives outside the data.
- **No system makes a cross-graph edge first-class** inside a graph. Neo4j, SQL/PGQ and (apparently) GQL keep edges within
  one graph. Cross-graph links always live in a third place: a linkset, a shadow database or a proxy node. A bridge graph
  fits this.
- **Naming a foreign element from a bridge:** use a qualified reference `graph-name` plus `@id` (the Neo4j shadow-node
  pair). For example, the bridge's endpoint node carries `{graph: "people", id: "ada"}`, or a reserved syntax such as an
  identifier prefix. Declare, VoID-style, which graphs a bridge joins so a check knows where to look.
- Prefer stable IDs that are never reused and never renamed, as in OBO. If renames must happen, do them like
  `allocate-definitive-ids`: one commit rewrites the element and every bridge reference to it.
- **Detecting dangling endpoints:** a CI check resolves every bridge endpoint against the owner graph (DSNotify's
  "structurally broken"). Report an unresolved endpoint as an **orphan** (Hypothesis) and never delete it automatically.
  Optionally make it strict like OSM 412: refuse a deletion in an owned graph while a bridge still references the element.
- Keep a deleted element as a tombstone (ActivityPub `Tombstone`, OSM 410) for a while, so "deleted" and "never existed"
  can be told apart. Keeping a label or name on bridge endpoints helps re-anchor orphans.
- **Proposal record shape:** `{id (stable, like Change-Id), seq (per-writer), author, target: {graph, id},
  op: set|unset|add-label|remove-label|delete, property, old (expected value), new, base (version or commit hash of the
  target, optional), reason, created}`. The owner applies it only if the current value equals `old` (OSM, EventStoreDB), and
  otherwise marks it *stale* for reconciliation.
- Record the decision as a separate append-only entry by the owner (`{proposal: id, status:
  applied|rejected|superseded, by, at, note}`), not by editing the proposal. Commands and events stay separate, and the
  outboxes stay union-mergeable (SSB, Automerge).
- One outbox file (or folder) per writer, append-only, with gap-free sequence numbers, as in Automerge and SSB. A gap or an
  edited earlier entry is a CI error.
- **Escalation when an owner is gone:** keep ownership in one manifest, like Kafka's controller metadata, and move it by an
  explicit commit that is reviewed by an admin group. Set a timeout like Wikipedia's (an unanswered proposal after N days
  becomes eligible for escalation). Before taking over, the new owner must process or explicitly carry over the pending
  proposals, so it catches up like an ISR member. Taking over without doing that is the "unclean" path and should be
  flagged.
- **Enforcing ownership by path:** generate CODEOWNERS from the manifest (`/graphs/people/ @owner`, `/outbox/<writer>/
  @writer`, `/bridges/x/ @owner-of-x`), turn on "Require review from Code Owners", and add a CI check that every owner
  resolves, because GitHub fails open on unknown owners. Plain git (no host) needs a pre-receive hook or CI that maps
  changed paths to commit authors, or signed commits (the Hypercore and nanopub key model).
- **Open items not confirmed:** the GQL standard's exact rule on edges between graphs (paywalled), Wikidata's own edit-request
  process, and Automerge's merge stated as a rule (it was inferred).
