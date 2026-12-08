#!/bin/sh
# Shallow JSON is gram: rename the file, or wrap each object in a node.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.json "$here"/*.jsonl "$work/" && cd "$work" || exit 2

echo "== 1. A JSON object, renamed to .gram, is a gram file with a header record"
cp person.json person.gram
"$BIN" check person.gram 2>&1

echo
echo "== 2. Wrap each line of a JSON Lines file in a node: one object, one node"
sed 's/^/(:Person /; s/$/)/' people.jsonl > people.gram
cat people.gram
"$BIN" load people.gram --db people 2>&1
"$BIN" export --db people 2>&1

echo
echo "== 3. JSON that is not shallow: what check says about each line"
sed 's/^/(:Person /; s/$/)/' messy.jsonl > messy.gram
cat messy.gram
"$BIN" check messy.gram 2>&1
echo "(the syntax error hides the rest; take line 3 out, and the next is shown)"
sed '3d' messy.gram > messy2.gram
"$BIN" check messy2.gram 2>&1 | grep -E '^(error|warning)|^checked'
echo
echo "null is not an error, though: it is a bare word, so it loads as the string \"null\""
printf '(:Person {name: "Grace", active: null})\n' | "$BIN" normalize - 2>&1
