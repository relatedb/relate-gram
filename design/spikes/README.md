# Spikes — Time-Boxed Investigations

Spikes answer a specific empirical question an [RFC](../rfc/README.md) left open — typically a
"worth a time-boxed spike" note in its Appendix, or an Open Question — by actually building or
testing something small enough to stay disposable in scope. Their job is to turn an "unmeasured"
or "unknown" cell in an RFC's comparison into a real finding, so an eventual
[ADR](../adr/README.md) commits to a decision informed by evidence rather than a guess.

A spike is lighter-weight than an RFC or ADR: no alternatives-considered section, no formal
decision to record, It's expected to happen in its own
git worktree/branch off the motivating RFC's branch, so multiple spikes can run independently and
in parallel.

## When to write a spike

- An RFC's Appendix flags a candidate approach's Coverage, Level-of-effort, or other criterion as
  "unmeasured" and recommends a time-boxed spike before an ADR commits.
- An RFC's Open Questions section contains an empirical question ("does X actually work well
  enough?") rather than a design question.

## Format

Created/updated via `/spike-create`. Always a directory:
`design/spikes/SPIKE-NNN-short-name/SPIKE.md`, `NNN` zero-padded — even when the spike produces
no code (e.g. a manual audit). Any code/fixtures a spike produces live alongside `SPIKE.md` in
the same directory, committed normally; spikes are kept for future reference, not deleted once
concluded.

**Front-matter** (YAML):

| Field | Description |
|---|---|
| `id` | `SPIKE-NNN` |
| `title` | Short descriptive title |
| `status` | `planned` \| `in-progress` \| `done` \| `abandoned` |
| `rfcs` | Parent RFC id(s), a list — **required, at least one**, only ever grows |
| `created` | ISO date (`YYYY-MM-DD`) |

**Sections** (numbered `##`):

1. Question — the specific empirical question, citing the parent RFC's Open Question number or
   Appendix criterion/section it resolves. One question per spike.
2. Method — what was built or tested, concrete enough to be reproducible.
3. Time-box — the explicit duration/deadline. A spike that can't be time-boxed is feature work,
   not a spike.
4. Findings — filled in once concluded: the actual results.
5. Conclusion — what the findings mean for the parent RFC's decision, and any text worth citing
   back into the RFC.

**Citing findings back into the parent RFC is a manual step** — this skill never edits the RFC itself, since a spike's findings are usually paraphrased
into the RFC rather than copied verbatim.

## Index

| Spike | Title | Status | RFCs |
|---|---|---|---|
| [SPIKE-001](SPIKE-001-relate-phase1-behaviors/SPIKE.md) | Relate Behaviors Assumed by Phase 1 | done | RFC-003, RFC-001 |
| [SPIKE-002](SPIKE-002-relate-property-values/SPIKE.md) | Relate Property Value Types | done | RFC-002 |
| [SPIKE-003](SPIKE-003-parser-behaviors/SPIKE.md) | Parser Behaviors of gram-codec and tree-sitter-gram | done | RFC-002, RFC-001 |
| [SPIKE-004](SPIKE-004-wasm-build/SPIKE.md) | Building the Gram Parser for WebAssembly | done | RFC-005, RFC-006 |
| [SPIKE-005](SPIKE-005-typed-value-forms/SPIKE.md) | Relate's Typed Property Values and Their String Forms | done | RFC-002 |
| [SPIKE-006](SPIKE-006-pattern-rs-readers/SPIKE.md) | Reading Gram with the pattern-rs Libraries | done | RFC-005 |
| [SPIKE-007](SPIKE-007-typed-syntax-prototype/SPIKE.md) | A Typed Syntax Layer over tree-sitter-gram with gram-value Values | done | RFC-005 |
| [SPIKE-008](SPIKE-008-fixer-over-provenance/SPIKE.md) | The Fixer over gram-frame Provenance | done | RFC-007 |
| [SPIKE-009](SPIKE-009-ports-on-gram-frame-bindings/SPIKE.md) | Python and Node Ports on the gram-frame Bindings | done | RFC-005 |
| [SPIKE-010](SPIKE-010-merge-baseline/SPIKE.md) | Merge Baseline for Today's Text Forms | done | RFC-009 |
| [SPIKE-011](SPIKE-011-gram-layouts/SPIKE.md) | gram Layouts under Plain git | done | RFC-009 |
| [SPIKE-012](SPIKE-012-union-merge/SPIKE.md) | Union Merging, a Strict Check and Tombstones | done | RFC-009 |
| [SPIKE-013](SPIKE-013-identity-schemes/SPIKE.md) | Identity Schemes under Concurrent Creation and Renaming | done | RFC-009 |
| [SPIKE-014](SPIKE-014-merge-driver/SPIKE.md) | A gram Merge Driver with the Merge Base | done | RFC-009 |
| [SPIKE-015](SPIKE-015-owned-graphs/SPIKE.md) | Owned Graphs, Cross-Graph Relationships and Proposals | done | RFC-009 |
| [SPIKE-016](SPIKE-016-opaque-values/SPIKE.md) | Opaque Values - Inline Vectors against Vectors Beside the Files | done | RFC-009 |
| [SPIKE-017](SPIKE-017-query-from-files/SPIKE.md) | Querying the Files - gram as a Relate Folder Codec | done | RFC-009 |
| [SPIKE-018](SPIKE-018-scale-and-swarms/SPIKE.md) | Scale and Swarms - Many Agents Merging into One Graph | done | RFC-009 |
| [SPIKE-019](SPIKE-019-prefix-partitions/SPIKE.md) | Prefix Partitions - One Layout at Several Granularities | done | RFC-009 |
| [SPIKE-020](SPIKE-020-identifiers-and-partitions/SPIKE.md) | Identifiers and Partitions - How an Identifier Becomes a File | done | RFC-009 |
| [SPIKE-021](SPIKE-021-scaling-the-layout/SPIKE.md) | Scaling the Layout - 1 Million and 10 Million Elements | done | RFC-009 |
| [SPIKE-022](SPIKE-022-shared-core/SPIKE.md) | A Shared Rust Core for the Language Packages | done | RFC-005 |
