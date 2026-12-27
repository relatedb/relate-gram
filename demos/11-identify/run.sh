#!/bin/sh
# Two writers add elements to one graph kept as a layout directory, each writing them without identifiers.
# `identify` names them under the writer's own prefix, so git merges the two branches without a conflict and
# `check` passes. Uses the relate-gram command ($RELATE_GRAM, default: relate-gram on the PATH) and git.
BIN=${RELATE_GRAM:-relate-gram}
# A path to the command is taken from here, whatever directory the demo changes to; a bare name stays on the PATH.
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=demo GIT_AUTHOR_EMAIL=demo@example.invalid
export GIT_COMMITTER_NAME=demo GIT_COMMITTER_EMAIL=demo@example.invalid
# The writer's prefix is recorded in a configuration directory of its own; the demo keeps it out of the real one.
export XDG_CONFIG_HOME=$work/config HOME=$work/config
cd "$work" || exit 2

echo "== 1. A graph as a layout directory in git"
"$BIN" load -q "$here/people.gram" --db db >/dev/null
"$BIN" export --db db --dir graph --files 256 >/dev/null
cd graph && git init -q && git symbolic-ref HEAD refs/heads/main && git add -A && git commit -q -m "the graph"
"$BIN" check . 2>&1; echo "exit status: $?"
first=$(ls p*.gram | head -1)

echo
echo "== 2. A writer types new elements with no identifiers"
git checkout -q -b writer-a
cat >> "$first" <<'GRAM'

(:Memory {text: "Ada prefers short answers"})
GRAM
cat "$first" | tail -3
echo
echo "== 3. identify names them under the writer prefix and puts every element in its own file"
"$BIN" identify . --prefix wmemorya2c4 2>&1
git add -A && git commit -q -m "writer a"
git checkout -q main && git checkout -q -b writer-b
cat >> "$first" <<'GRAM'

(:Memory {text: "Cy reviews on Fridays"})
GRAM
"$BIN" identify . --prefix wmemoryb7d3 2>&1 | head -2
git add -A && git commit -q -m "writer b"

echo
echo "== 4. Git merges the two branches without a conflict, and the directory is one valid graph"
git checkout -q writer-a
git merge -q --no-edit writer-b >/dev/null && echo "merged cleanly"
"$BIN" check . 2>&1; echo "exit status: $?"
grep -h '^(w' p*.gram | sort

echo
echo "== 5. A second run changes nothing"
"$BIN" identify . --prefix wmemorya2c4 2>&1 | tail -1
