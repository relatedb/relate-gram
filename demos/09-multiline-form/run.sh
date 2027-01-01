#!/bin/sh
# Two branches edit different properties of one node. git conflicts on the one-line-per-element export and
# merges the multiline form without a conflict; `check --format multiline` then gates files that drift from it.
# Uses the relate-gram command ($RELATE_GRAM, default: relate-gram on the PATH) and git.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=demo GIT_AUTHOR_EMAIL=demo@example.invalid
export GIT_COMMITTER_NAME=demo GIT_COMMITTER_EMAIL=demo@example.invalid

# try FORM: write the graph in the form, edit one property on each of two branches, merge.
try() {
  rm -rf "$work/$1" && mkdir "$work/$1" && cd "$work/$1" || exit 2
  case $1 in
    export) "$BIN" load -q "$here/people.gram" --db db >/dev/null && "$BIN" export -q --db db -o graph.gram && rm -rf db ;;
    multiline) "$BIN" normalize -q --format multiline "$here/people.gram" -o graph.gram ;;
  esac
  git init -q && git symbolic-ref HEAD refs/heads/main && git add -A && git commit -q -m "the graph"
  git checkout -q -b birthday && sed -i.bak 's/age: 36/age: 37/' graph.gram && rm graph.gram.bak
  git commit -q -am "ada is 37"
  git checkout -q main && git checkout -q -b promotion && sed -i.bak 's/role: "engineer"/role: "lead"/' graph.gram && rm graph.gram.bak
  git commit -q -am "ada is a lead"
  git checkout -q birthday
  if git merge -q --no-edit promotion >/dev/null 2>&1; then echo "merged cleanly"; else echo "conflict"; git merge --abort; fi
}

echo "== 1. The graph as export writes it: one element per line"
"$BIN" load -q "$here/people.gram" --db "$work/db" >/dev/null && "$BIN" export -q --db "$work/db" | head -2
echo
echo "== 2. The same graph in the multiline form: one property per line"
"$BIN" normalize -q --format multiline "$here/people.gram" | head -8

echo
echo "== 3. One branch changes ada's age, the other her role"
printf 'export form:    '; try export
printf 'multiline form: '; try multiline

echo
echo "== 4. The merged multiline file passes the check"
cd "$work/multiline" && "$BIN" check --format multiline graph.gram 2>&1; echo "exit status: $?"

echo
echo "== 5. A hand edit that puts a node on one line drifts, and the check shows the line"
printf '(ada:Person {name: "Ada", role: "lead"})\n' > hand.gram
"$BIN" check --format multiline hand.gram 2>&1
echo "exit status: $?"

echo
echo "== 6. normalize --format multiline writes the multiline text"
"$BIN" normalize --format multiline hand.gram 2>/dev/null
