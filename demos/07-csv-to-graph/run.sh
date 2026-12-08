#!/bin/sh
# CSV to nodes and relationships with awk: the easy case, and where it stops being easy.
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.csv "$work/" && cd "$work" || exit 2

echo "== 1. Rows become nodes (a column is a property); a join table becomes relationships"
# id column -> gram identifier (p1, j10); the date column is written with the date tag.
awk -F, 'NR>1 { printf "(p%s:Person {name: \"%s\", born: %s})\n", $1, $2, $3 }' people.csv > graph.gram
awk -F, 'NR>1 { printf "(j%s:Project {name: \"%s\"})\n", $1, $2 }' projects.csv >> graph.gram
awk -F, 'NR>1 { printf "(p%s)-[:WORKS_ON {since: date`%s`}]->(j%s)\n", $1, $3, $2 }' assignments.csv >> graph.gram
cat graph.gram
"$BIN" check graph.gram 2>&1
"$BIN" load graph.gram --db db 2>&1 | tail -1
"$BIN" export --db db 2>&1 | head -4

echo
echo "== 2. Real CSV: a comma and a quote inside a field break the naive conversion, and check says where"
awk -F, 'NR>1 { printf "(p%s:Person {name: \"%s\", born: %s})\n", $1, $2, $3 }' tricky.csv > tricky.gram
cat tricky.gram
"$BIN" check tricky.gram 2>&1
