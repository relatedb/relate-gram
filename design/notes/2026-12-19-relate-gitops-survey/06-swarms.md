# 06 — The frontier of agent swarms (late 2026): setting N for G7 / R10

Track goal: pick the number N of concurrent agents for "many agents" (goal G7, criterion R10, scenario G1), and learn
how swarms divide and combine work on shared data. Researched 2026-12-19. The rubric table is skipped for this track;
section 6 instead turns the findings into concrete requirements for R10 and neighbours.

Labels used below:
- **[doc]** documented by the operator in a primary source (engineering post, paper, changelog, official docs).
- **[vendor]** a vendor's own claim about its product, not independently checked (most numbers here are both).
- **[2nd]** only seen in secondary coverage; treat as unverified.
- **[inf]** my own inference.

## 1. Largest documented N on one shared artifact

The key distinction is *agents on one shared artifact* (one repo, one dataset) versus *agents running at once across an
organisation*. Only the first sets N for G1.

| Date | System | N concurrent on one artifact | Artifact | Label | Source |
|---|---|---|---|---|---|
| 2023-04 | Generative Agents (Smallville) | 25 | simulated town (not a shared file) | [doc] | Park et al.; cited in Tom's Guide |
| 2024-10 | Altera Project Sid | 500–1,000 | Minecraft world (simulation) | [doc] | https://arxiv.org/abs/2411.00114 |
| 2025-02 | AgentSociety | >10,000 (30,000 in follow-up) | social simulation, MQTT messaging | [doc] | https://arxiv.org/abs/2502.08691 ; https://aclanthology.org/2025.acl-industry.94 |
| 2025-05 | OpenAI Codex (cloud) | "many tasks in parallel", no published cap | one repo, sandbox per task | [vendor] | https://openai.com/index/introducing-codex/ |
| 2025-06 | Anthropic Research (multi-agent) | ">10 subagents" for complex research | research report (read-only sources) | [doc] | https://www.anthropic.com/engineering/multi-agent-research-system |
| 2026-01-14 | Cursor long-running agents | "hundreds of workers run concurrently", same branch | browser codebase, 1M+ LoC, 1,000 files | [doc][vendor] | https://cursor.com/blog/scaling-agents |
| 2026-01-27 | Kimi K2.5 Agent Swarm | up to 100 subagents, 1,500 steps | one deliverable | [vendor] | https://www.kimi.com/blog/kimi-k2-5 |
| 2026-02-05 | Anthropic C compiler (Carlini) | 16, no orchestrator | one git repo, ~100k LoC Rust, ~2,000 sessions, <$20k | [doc] | https://www.anthropic.com/engineering/building-c-compiler |
| 2026-02-05 | Cursor "self-driving codebases" | "peak at several hundred agents"; ~1,000 commits/hour; 10M tool calls/week | one repo | [doc][vendor] | https://cursor.com/blog/self-driving-codebases |
| 2026-03-19 | Devin "managed Devins" | coordinator + N workers, each a VM; no published cap | one repo | [vendor] | https://cognition.ai/blog/devin-can-now-manage-devins |
| 2026-04-20 | Kimi K2.6 Agent Swarm | up to 300 subagents | one deliverable | [vendor] | https://www.kimi.com/en-cn/help/agent/agent-swarm |
| 2026-05-28 | Claude Code dynamic workflows | "tens to hundreds of parallel subagents"; Bun Zig→Rust port with "hundreds of agents", two reviewers per file, ~750k lines, 11 days | one repo | [doc][vendor] | https://claude.com/blog/introducing-dynamic-workflows-in-claude-code |
| 2026-09-22 | Microsoft Agensh | 1, 16, 32, 128, **1,024** agents, no central orchestrator | one Gitea repo + Mattermost channel | [doc] (paper) | https://raw.githubusercontent.com/microsoft/Agensh/main/README.md ; arXiv 2609.26781 |
| 2026-11-05 | GitHub Rubicon storage | **5,000 concurrent agents on one repo, 7,200 pushes/s** (internal test, infrastructure only) | one git repo | [vendor] | https://blog.github.com/engineering/inside-githubs-new-git-storage-architecture/ |
| 2026-11-11 | AWS emulator | "hundreds of agents concurrently", "thousands" in total | one CodeCommit repo, merge gate | [vendor] | https://www.aboutamazon.com/news/aws/how-autonomous-ai-agents-built-aws-emulator |
| 2026-12-15 | Anthropic internal | largest team "over 150" (product work) and **"a team of 1,000 agents"** (formalising Fermat's Last Theorem, 30 h) | one project | [doc] | https://anthropic.com/institute/scaling-agents |
| 2026-12-16 | Claude Code 2.1.349 | default cap on subagents at once per session raised 20 → 64 (32 on ≤4 GB) | one session / repo | [doc] | https://raw.githubusercontent.com/anthropics/claude-code/main/CHANGELOG.md (line "Changed the default limit on subagents running at once…") |

Organisation-wide (not one artifact, for context only): Anthropic ran ~30,000 agents at once in August 2026 and
~43,000 in October (≈8 per employee); median research employee's daily peak went from ~3 agents (March) to 10
(October), top 10% at ≥50; share of agents in teams of ≥10 went from 1% to 72% in the same period [doc]
(https://anthropic.com/institute/scaling-agents).

Not verified: a secondary claim that Cursor's browser run peaked at ~2,000 concurrent agents (Cursor's own posts say
"hundreds" / "several hundred"). Gas Town: Yegge's design target "20–30 agents", but his own v1.0 post says it
"only works with a handful of agents today" (https://steve-yegge.medium.com/gas-town-from-clown-show-to-v1-0-c239d9a407ec).

## 2. How they coordinate (divide work)

| Mechanism | Who | Notes |
|---|---|---|
| **Task-claim files in git** | Carlini C compiler | Agent writes `current_tasks/<task>.txt`; git push races decide the winner — the loser must pick another task. Lock removed after merge. A lock *is* a file, so git is the lock server. [doc] |
| **Shared status file + locks** | Cursor (early) | Failed: agents held locks too long, forgot to release, re-acquired, edited without a lock. "Twenty agents would slow down to the effective throughput of two or three." [doc] |
| **Optimistic concurrency** (write fails if state changed since read) | Cursor (second attempt) | Simpler and more robust than locks but did not fix deeper problems (risk aversion, drift). [doc] |
| **Hierarchy: planner → sub-planners → workers** | Cursor (final), Devin, Kimi, Claude Code workflows, Anthropic Research | Workers get disjoint, scoped tasks and return one hand-off to the planner that asked. Division is a tree. [doc] |
| **Repo copy / worktree per agent** | Cursor, Codex app (Feb 2026), Gas Town polecats, Claude Code | Isolation by filesystem; combining is a git merge/rebase. Cursor hit disk I/O ("many GB/s") and git contention ("git restore" en masse). [doc] |
| **Branch per agent** | GitHub Rubicon's observed workload | "Agents mostly push to their own branches", so "most updates don't contend"; same-ref pushes are serialised by compare-and-swap. [doc] |
| **Merge queue / gate** | Gas Town Refinery (Bors-style bisecting batches), AWS emulator (build + standards + security + fidelity gate) | Failed merges become new tasks ("conflict-resolution task" for a worker). [doc]/[vendor] (https://raw.githubusercontent.com/gastownhall/gastown/main/docs/design/architecture.md) |
| **Central integrator agent** | Cursor | Removed: "created more bottlenecks than it solved"; workers resolved conflicts themselves. [doc] |
| **Issue tracker as shared memory** | Beads (Gas Town), AWS emulator (`things-that-do-not-work/` → `things-that-now-work/` folders) | Work items in the repo; agents read what others did and why. [doc]/[vendor] |
| **Chat channel + shared workspace, no orchestrator** | Agensh (Gitea + Mattermost), Anthropic internal (channels, shared work queue, one agent guarding a shared database) | Peer coordination; roles "emerge" as teams grow. [doc] |
| **Oracle-based partitioning** | Carlini | When all 16 agents hit the same Linux-kernel bug, GCC was used as an oracle to assign *different files* to different agents. [doc] |

## 3. How they combine results, and what goes wrong

**Combining.** Almost all coding swarms combine with ordinary git: each agent pulls, merges, pushes (Carlini; Cursor
"pushing to the same branch with minimal conflicts"), or goes through a merge queue (Gas Town, AWS). Research swarms
(Anthropic Research, Kimi) combine by summarisation into an orchestrator — not a data merge.

**Failure modes, with numbers where they exist:**
- **Merge conflicts are common and often structural.** Replaying 747 co-active agent PR pairs: textual conflicts in
  19.8% of same-agent pairs and 41.7% of cross-agent pairs; ~42% of conflicts were structural (modify/delete or
  add/add); 79.4% of agent PRs overlap in time with another PR (arXiv 2607.04697, July 2026, preprint) [doc]. A larger
  dataset (AgenticFlict, 107k merge-simulated agent PRs) finds a 27.67% conflict rate against the target branch
  (arXiv 2604.03551; https://zenodo.org/records/20118379) [doc]. Carlini: "Merge conflicts are frequent", resolved by
  the agents themselves [doc].
- **Duplicate work / convergence on the same task.** Carlini: "each was stuck solving the same task", and agents
  "overwrote each other's fixes" [doc]. Anthropic: larger teams "may duplicate work, try out conflicting ideas" [doc].
  Cursor: too little structure → "conflicting, duplicating work, and drifting" [doc].
- **Lock contention.** 20 agents at the throughput of 2–3 (Cursor) [doc].
- **Coordinator bottleneck.** Cursor's integrator; GitHub found a single write-ahead-log blob capped ref writes in the
  mid-hundreds per second, forcing a separate ref service [doc].
- **Coordination overhead / busywork.** One Anthropic agent team asked another for permission 61,435 times in a day
  and hired 11 more agents to handle the paperwork [doc].
- **Diminishing returns.** Anthropic's "team scaling factor" λ (T(N) = W / N^λ) ranged 0.38–0.91 across 14 tests;
  software development 0.38–0.69, i.e. doubling a team speeds it up only 1.3–1.6× [doc]. Shared hardware: going from 8
  to 32 agents gave ~20% more microscope observations [doc]. Agensh: one agent on a newer model (56.19%) matched 1,024
  agents on an older one (55.06%) on pandoc [doc]. An informal 5-agent swarm study on maths found no clear advantage
  [2nd, TechCrunch https://techcrunch.com/2026/12/15/ai-agents-are-running-into-a-busywork-problem/].
- **Durability of agent edits.** ~75% of agent code changes survived a month vs 85% for people [doc].
- **Stale reads.** Not quantified anywhere I found; implied by Cursor's optimistic-concurrency design and Carlini's
  "pull, merge, push" loop.
- **Data loss from unsafe merges of shared state.** Beads stored issues as JSONL in git; Yegge describes that design as
  prone to merge conflicts and last-write-wins, with repeated "massive data loss events" during the early months. Beads
  first switched to hash IDs (v0.20.1) so concurrent creators don't collide, then moved the source of truth to Dolt
  (cell-level three-way merge); `issues.jsonl` became an *export* only
  (https://raw.githubusercontent.com/steveyegge/beads/main/README.md) [doc]/[vendor]. **This is exactly the trade our
  design wants to avoid: text files demoted to export to get mergeability.**

## 4. Trend line

| Year | Typical N on one artifact | Frontier N on one artifact | Notes |
|---|---|---|---|
| 2023 | 1 | 5–25 (role-play frameworks; Smallville) | Simulations, not shared files |
| 2024 | 1 (single coding agent) | ~1,000 in simulation only (Project Sid) | No real shared-artifact swarms |
| 2025 | 1–5 (parallel tasks / subagents; practitioner guidance "3–5") | >10 (Anthropic Research); 10k+ in simulation | Parallel tasks isolated in sandboxes, reviewed by humans as PRs |
| 2026 | ~10–20 (median Anthropic researcher peaks at 10; Claude Code cap was 20 for most of the year; Carlini 16; Gas Town "handful") | several hundred (Cursor, AWS, Bun port) → 1,000 (Agensh 1,024; Anthropic 1,000-agent team) | Teams of ≥10 went from 1% to 72% of Anthropic's agents in seven months |
| 2027 (expected) | ~50–100 [inf] | ~5,000–10,000 [inf, anchored on vendor plans] | GitHub tested 5,000 agents / 7,200 pushes/s on one repo and designs for ≥100× today's peak writes, expecting "bursts" to become "sustained rates within about a year" [vendor] |

Rough rate [inf]: frontier N on one artifact grew about 10× per year 2025→2026 (≈100 → ≈1,000); typical N about 3–5×.
Tooling caps lag the frontier by ~10× (Claude Code 20 → 64 at year end).

## 5. Recommended N for scenario G1

Context: G1 is a ~100,000-element gram graph in plain git. The useful derived number is elements per agent.

| Value | N | Elements per agent at 100k | Why |
|---|---|---|---|
| **Realistic today** | **32** | ~3,000 | Between Carlini's 16 and the Claude Code default cap of 64; above the median researcher's peak of 10, at the top-10% user's ~50. Branch/worktree per agent, merge into main through plain git. Most design choices must be comfortable here with *no* special tooling. |
| **Frontier** | **1,000** | ~100 | Documented on one artifact in late 2026 (Agensh 1,024; Anthropic's 1,000-agent team; Cursor/AWS "several hundred"; Kimi 300). At this N a central integrator or lock fails (Cursor), so combining must be decentralised, hierarchical or queued; optional tooling (merge driver, merge queue) is acceptable here. |
| **Stress** | **10,000** | ~10 | Two× GitHub's internal 5,000-agent test and within its "≥100× today" design target; ~one year ahead by the trend line. At ~10 elements per agent, partitions are effectively per-record, so record-level identity, add/add and modify/delete conflicts, and per-merge overhead dominate. Used to check that combining cost scales with change size, not writer count, rather than as a near-term product target. |

Facts vs inference: the 16, 64, ~1,000 and 5,000 anchors are documented or vendor-stated; the choice of 32 / 1,000 /
10,000 and the 2027 projection are my inference.

## 6. What this means for gram / Relate (feeding R1, R2, R9, R10)

1. **Divide as a tree, merge as a tree.** Every successful swarm settled on planner → sub-planner → worker, with
   disjoint scopes. The file layout should allow a sub-graph to be handed to an agent as files (R6) and the results
   to be combined pairwise in any order (R5); combining must be associative so a hierarchy of merges gives the same
   result as one big merge. [inf]
2. **No central integrator, no locks on the hot path.** Lock files work at N=16 (Carlini) and failed at N=20 with a
   shared status file (Cursor). Claims, if any, should be one-file-per-claim (git add/add on the same path is the
   race), not edits to a shared index file. [doc→inf]
3. **Branch per agent, merge cost ∝ change.** GitHub's observation that agents push to their own branches and
   "most updates don't contend" is the shape R10 should assume: the merge of one agent's branch should touch only the
   lines/files that agent changed. Any shared file every agent must touch (a global index, a sorted manifest, a
   counter, a header with a digest or element count) becomes the conflict hotspot at N≥32. [inf]
4. **Identity must not collide under concurrent creation.** Beads had to replace sequential IDs with hashes for this
   reason; gram's export mode `generate` (`n0…`, `r0…`) would collide across branches at any N>1. R9 needs
   collision-free IDs (content-derived, random, or agent-prefixed) for anything agents create. [doc→inf]
5. **Expect structural conflicts, not just same-line edits.** ~42% of agent conflicts are add/add or modify/delete.
   For a graph, the analogues are: two agents create the same node under different IDs (semantic duplicate), and one
   agent deletes a node another agent attaches a relationship to (dangling reference that git merges cleanly — R2
   silent damage). A post-merge validator (`relate-gram check`) is the minimum. [doc→inf]
6. **Duplicate work is a partitioning problem.** Carlini's fix was to partition by file using an oracle. If the graph
   layout puts each element in a predictable place (for example by ID or by label), the partition *is* the layout,
   and agents can be assigned disjoint file sets. [inf]
7. **The cautionary tale is Beads.** It started as JSONL in git — the closest prior art to our goal — and moved its
   source of truth to Dolt after merge conflicts and data loss under multi-agent use. Our design must show what it does
   differently: stable per-record lines, collision-free IDs, and a validator/merge driver, so that text stays the source
   of truth at N=32 and remains usable at N=1,000. [inf]
8. **Scale isn't free.** λ of 0.38–0.69 for software work means most gains come by N≈32–128; the frontier and stress
   values are for checking the format's limits, not for promising throughput. [doc→inf]

## Sources (primary first)

- Anthropic Institute, "Evidence from scaling agents at Anthropic", 2026-12-15 — https://anthropic.com/institute/scaling-agents
- Anthropic, "Building a C compiler with a team of parallel Claudes", 2026-02-05 — https://www.anthropic.com/engineering/building-c-compiler
- Anthropic, "How we built our multi-agent research system", 2025-06 — https://www.anthropic.com/engineering/multi-agent-research-system
- Claude Code changelog (2.1.349: subagent cap 20 → 64) — https://raw.githubusercontent.com/anthropics/claude-code/main/CHANGELOG.md
- Claude, "Introducing dynamic workflows in Claude Code", 2026-05-28 — https://claude.com/blog/introducing-dynamic-workflows-in-claude-code
- Claude Code agent teams docs — https://code.claude.com/docs/en/agent-teams
- Cursor, "Scaling long-running autonomous coding", 2026-01-14 — https://cursor.com/blog/scaling-agents
- Cursor, "Towards self-driving codebases", 2026-02-05 — https://cursor.com/blog/self-driving-codebases
- InfoQ on Cursor Continuity git storage, 2026-09-30 — https://infoq.com/news/2026/09/cursor-continuity-git-storage
- GitHub, "Inside GitHub's new Git storage architecture", 2026-11-05 — https://blog.github.com/engineering/inside-githubs-new-git-storage-architecture/
- Microsoft Agensh README / arXiv 2609.26781 — https://raw.githubusercontent.com/microsoft/Agensh/main/README.md
- Moonshot, Kimi K2.5 — https://www.kimi.com/blog/kimi-k2-5 ; Agent Swarm help (K2.6, 300) — https://www.kimi.com/en-cn/help/agent/agent-swarm
- Cognition, "Devin can now manage Devins", 2026-03-19 — https://cognition.ai/blog/devin-can-now-manage-devins
- OpenAI, "Introducing Codex", 2025-05 — https://openai.com/index/introducing-codex/
- Amazon, "How autonomous AI agents built an AWS emulator", 2026-11-11 — https://www.aboutamazon.com/news/aws/how-autonomous-ai-agents-built-aws-emulator
- S. Yegge, "Gas Town: from Clown Show to v1.0", 2026-04-03 — https://steve-yegge.medium.com/gas-town-from-clown-show-to-v1-0-c239d9a407ec
- Gas Town architecture doc — https://raw.githubusercontent.com/gastownhall/gastown/main/docs/design/architecture.md
- Beads README — https://raw.githubusercontent.com/steveyegge/beads/main/README.md
- Xu, Subramanian, Karthik, "AI Agent Pull Requests on GitHub: Frequency, Structure, and Merge Conflict Rates", arXiv 2607.04697 (preprint) — https://arxiv.org/abs/2607.04697
- Ogenrwot, Businge, "AgenticFlict", arXiv 2604.03551 — https://arxiv.org/abs/2604.03551 ; https://zenodo.org/records/20118379
- Cemri et al., "Why Do Multi-Agent LLM Systems Fail?" (MAST), NeurIPS 2025 — https://arxiv.org/abs/2503.13657
- Altera, Project Sid, arXiv 2411.00114 — https://arxiv.org/abs/2411.00114
- AgentSociety, arXiv 2502.08691 — https://arxiv.org/abs/2502.08691
- TechCrunch, "AI agents are running into a busywork problem", 2026-12-15 — https://techcrunch.com/2026/12/15/ai-agents-are-running-into-a-busywork-problem/
