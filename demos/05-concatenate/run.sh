#!/bin/sh
# Gram files without a header record concatenate with `cat`.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.gram "$work/" && cd "$work" || exit 2

echo "== 1. Three files, one graph: cat them and check the result"
cat people.gram projects.gram assignments.gram > all.gram
"$BIN" check all.gram 2>&1
"$BIN" load all.gram --db one 2>&1

echo
echo "== 2. The same graph, loaded as three files in order"
"$BIN" load people.gram projects.gram assignments.gram --db three 2>&1
"$BIN" export --db one > one.gram; "$BIN" export --db three > three.gram
cmp one.gram three.gram && echo "the two databases export identically"

echo
echo "== 3. A reference to an element defined later makes a placeholder, which the definition then fills"
"$BIN" load assignments.gram people.gram projects.gram --db reversed 2>&1

echo
echo "== 4. A file with a header record cannot be concatenated: only one record per file"
cat with-record.gram with-record.gram > two-records.gram
"$BIN" check two-records.gram 2>&1
