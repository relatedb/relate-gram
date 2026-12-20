# Survey reports for the git-ops note

These are the six research reports behind section 3 of [2026-12-19-relate-gitops.md](../2026-12-19-relate-gitops.md), kept as evidence. Each was written by a research agent from public documentation, source code, papers and posts, using the brief in `00-brief.md`, which holds the rubric and the five layers. No system was installed or tested. Claims the authors could not confirm are marked unverified in the reports.

| Report | Covers |
| --- | --- |
| `01-databases.md` | Dolt, TerminusDB, Kart, Irmin, Quit Store and RDF in git |
| `02-text-data.md` | Beads and its offshoots, sqlite-diffable, JSON Lines, canonical RDF, OBO ontologies, CSV |
| `03-notes.md` | Obsidian, Logseq (files and database), Org-roam, Dendron, Foam, OKF, Relate's markdown vault |
| `04-merge.md` | git's merge and its extension points, Jujutsu, Pijul, Automerge, Loro, Mergiraf, Weave, difftastic, semantic data merges |
| `05-as-code-overlays.md` | Universal Scene Description, Kustomize, Atlas, Prisma Migrate, Terraform and OpenTofu, Nix flakes |
| `06-swarms.md` | the frontier of agent swarms, and the values of N for scenario G1 |

The reports are as written, not edited afterwards. Section 3.8 of the note lists a second pass that reopened the sources of the main claims, with these corrections:

- **Beads:** before its move to Dolt, SQLite was the local store and the JSON Lines file was synchronized from it into git.
- **Quit Store:** current versions keep each graph as sorted N-Triples, with a small file holding the graph's name. Earlier versions used N-Quads.
- **Microsoft's 1,024-agent system:** its agents share a Gitea workspace; the paper does not say "one repository".
- **Hosted merges:** they should be assumed to ignore `merge=union` and custom merge drivers. There is no official GitHub statement.

Scores in different reports were given independently and are not exactly comparable.
