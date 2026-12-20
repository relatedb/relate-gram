#!/bin/sh
# Two branches edit a graph kept as gram files. git merges them without a conflict, and the merged graph is
# wrong. `check --strict` finds it, the way a CI gate or a pre-merge-commit hook would.
# Uses the relate-gram command ($RELATE_GRAM, default: relate-gram on the PATH) and git.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=demo GIT_AUTHOR_EMAIL=demo@example.invalid
export GIT_COMMITTER_NAME=demo GIT_COMMITTER_EMAIL=demo@example.invalid
cd "$work" && mkdir graph && cp "$here/people.gram" "$here/projects.gram" graph/ || exit 2
git init -q && git symbolic-ref HEAD refs/heads/main && git add -A && git commit -q -m "the graph"

echo "== 1. Two branches: one drops the project 'gram', the other adds a relationship to it"
git checkout -q -b cleanup
grep -v '^(gram:' graph/projects.gram > graph/projects.tmp && mv graph/projects.tmp graph/projects.gram
git commit -q -am "drop the gram project"
git checkout -q main && git checkout -q -b staffing
echo '(bob)-[w2:WORKS_ON]->(gram)' >> graph/people.gram
git commit -q -am "bob works on gram"
git checkout -q cleanup

echo
echo "== 2. git merges them without a conflict"
git merge -q --no-edit staffing >/dev/null && echo "merged cleanly"

echo
echo "== 3. The graph is wrong: a relationship ends at a node nobody defines"
"$BIN" check --strict graph 2>&1
echo "exit status: $?"

echo
echo "== 4. Without --strict each file is checked alone, and the dangling reference is only a warning"
"$BIN" check graph/people.gram 2>&1
echo "exit status: $?"
