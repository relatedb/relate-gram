#!/bin/sh
# A graph kept in git as a layout directory: a root file and multiline partition files. Two branches edit
# different elements and git merges them; `check` on the directory gates the result, and reports an element
# that ended up in the wrong file.
# Uses the relate-gram command ($RELATE_GRAM, default: relate-gram on the PATH) and git.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=demo GIT_AUTHOR_EMAIL=demo@example.invalid
export GIT_COMMITTER_NAME=demo GIT_COMMITTER_EMAIL=demo@example.invalid
cd "$work" || exit 2

echo "== 1. Load the graph and write it as a layout directory of 16 partition files"
"$BIN" load -q "$here/people.gram" --db db >/dev/null
"$BIN" export --db db --dir graph --files 16
ls graph
echo
cat graph/root.gram

echo
echo "== 2. A partition file is multiline gram: a node, and the relationships that start at it"
f=$(grep -l '^(ada:' graph/p*.gram)
cat "$f"

echo
echo "== 3. The directory is one graph"
"$BIN" check graph 2>&1
echo "exit status: $?"

echo
echo "== 4. Two branches edit different people; git merges the files without a conflict"
cd graph && git init -q && git symbolic-ref HEAD refs/heads/main && git add -A && git commit -q -m "the graph"
git checkout -q -b promotion
sed -i.bak 's/role: "engineer"/role: "lead"/' "$(grep -l '^(ada:' p*.gram)" && rm -f p*.gram.bak
git commit -q -am "ada is a lead"
git checkout -q main && git checkout -q -b rename
sed -i.bak 's/name: "Cy"/name: "Cyril"/' "$(grep -l '^(cy:' p*.gram)" && rm -f p*.gram.bak
git commit -q -am "cy is Cyril"
git checkout -q promotion
git merge -q --no-edit rename >/dev/null && echo "merged cleanly"
"$BIN" check . 2>&1; echo "exit status: $?"

echo
echo "== 5. An element moved to the wrong file is reported, with both files"
bobfile=$(grep -l '^(bob:' p*.gram)
other=$(ls p*.gram | grep -v "^$bobfile\$" | head -1)
cat "$bobfile" >> "$other" && rm "$bobfile"
"$BIN" check . >out.txt 2>err.txt; status=$?
grep -E "^error" err.txt; cat out.txt
echo "exit status: $status"
