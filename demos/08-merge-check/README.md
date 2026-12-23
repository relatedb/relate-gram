# A merge git accepts and a check rejects

A graph kept as gram files in git. One branch drops the project `gram`; another adds a relationship from Bob to it.
The edits are in different files, so git merges them without a conflict, and the merged graph has a relationship that
ends at a node nobody defines. `run.sh` walks through it:

1. Two branches change `projects.gram` and `people.gram`.
2. `git merge` succeeds.
3. `relate-gram check --join graph` reads the directory as one graph and exits 1, with the line and a marker under
   the reference.
4. Without `--join`, `check` reads each file alone, where gram reads the bare `(gram)` as declaring the node, so nothing is
   reported and a load would create an empty node, which is the silent damage the strict check is for.

As a CI job on the merged result of a pull request, which is the only place a hosted merge is covered:

```yaml
- run: relate-gram check --join graph/
```

As a git hook, after a clean local merge and before the merge commit is made:

```sh
#!/bin/sh
# .git/hooks/pre-merge-commit
relate-gram check --join graph/ || { echo "the merged graph is not valid" >&2; exit 1; }
```

`--require-ids` also reports every element that has no identifier, for files that several writers add to. The rules are
in ADR-020; [the scenario script](../../scripts/merge-scenarios/) measures them on the merge scenarios of RFC-009.
