#!/bin/sh
# The problem demo for `sum` and `merge` (design note 2026-12-28, section 4.1): what plain `cat` and `sed` do when graphs
# are put together, with relate-gram only checking the result. Where `cat` works, it works; where it fails, the
# demo records how. The last two cases use `sum` and `merge` (ADR-024). Uses $RELATE_GRAM (default: relate-gram on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
export LC_ALL=C
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.gram "$work"/ && cd "$work" || exit 2

echo "== 1. Without the tool: cat of graphs with disjoint identifiers works"
cat ada.gram team.gram > both.gram
"$BIN" check both.gram 2>&1

echo
echo "== 2. Without the tool: cat of two files that each open with a header record fails"
cat one.gram two.gram > headers.gram
"$BIN" check headers.gram 2>&1 | head -6
echo "(the error is at the first record; it does not say that a second record is the problem)"

echo
echo "== 3. Without the tool: cat of files that define one identifier fails in the combined file"
cat left.gram right.gram > clash.gram
"$BIN" check clash.gram 2>&1 | head -3
echo "(the line is in clash.gram, which is neither input)"

echo
echo "== 4. Without the tool: cat of multiline files is no longer in that format"
"$BIN" normalize --format multiline ada.gram > ada.multiline.gram
"$BIN" normalize --format multiline team.gram > team.multiline.gram
cat ada.multiline.gram team.multiline.gram > both.multiline.gram
"$BIN" check --format multiline both.multiline.gram 2>&1 | head -2
echo "-- the plain pipeline for the same graph"
cat ada.gram team.gram | "$BIN" normalize --format multiline - > joined.multiline.gram
"$BIN" check --format multiline joined.multiline.gram 2>&1

echo
echo "== 5. Without the tool: sed prefixing rewrites a property value too, and check passes"
sed 's/a\([12]\)/x.a\1/g' badge.gram | tee prefixed.gram
"$BIN" check prefixed.gram 2>&1
echo "(the name property \"a1 is my badge\" became \"x.a1 is my badge\")"

echo
echo "== 6. Without the tool: two accounts of one node, each with its own properties, cannot be combined"
cat older.gram newer.gram > accounts.gram
"$BIN" check accounts.gram 2>&1 | head -1
echo "(each file is valid; nothing short of editing by hand gives one node with both sets of properties)"

echo
echo "== 7. With the tool: sum keeps every element of both, renaming the identifiers that collide"
"$BIN" sum left.gram right.gram -o summed.gram 2>&1
cat summed.gram
"$BIN" check --join summed.gram 2>&1 | tail -1

echo
echo "== 8. With the tool: merge combines the two accounts of one node, and two header records"
"$BIN" merge older.gram newer.gram 2>&1
"$BIN" merge one.gram two.gram 2>&1
