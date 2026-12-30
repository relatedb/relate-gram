#!/bin/sh
# The problem demo for the conversions between views of a graph (design note 2026-12-28, sections 1 to 3): line
# tools on the multiline form, which has one property per line, and on the stream, which has one element per line.
# The tool's half (the file to layout directory conversion) is added when it ships.
# Uses $RELATE_GRAM (default: relate-gram on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
export LC_ALL=C
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.gram "$work"/ && cd "$work" || exit 2
"$BIN" normalize --format multiline team.gram > team.multiline.gram
"$BIN" normalize --lines team.gram > team.stream.gram

echo "== 1. Without the tool: grep on the multiline form finds property lines, not elements"
grep -n London team.multiline.gram

echo
echo "== 2. Without the tool: sort scrambles the multiline form"
sort team.multiline.gram > sorted.gram
"$BIN" check sorted.gram 2>&1 | head -1

echo
echo "== 3. Without the tool: split -l cuts the multiline form through elements"
split -l 8 team.multiline.gram piece-
for p in piece-*; do echo "$p: $("$BIN" check "$p" 2>&1 | head -1)"; done

echo
echo "== 4. With line tools on the stream: one element per line"
wc -l < team.stream.gram | tr -d " "
grep London team.stream.gram

echo
echo "== 5. With line tools on the stream: a selection is a graph again"
grep -v Paris team.stream.gram | "$BIN" normalize --format multiline - | "$BIN" check --format multiline - 2>&1

echo
echo "== 6. With line tools on the stream: sort -r, then back to multiline, gives the multiline text"
sort -r team.stream.gram | "$BIN" normalize --format multiline - | cmp - team.multiline.gram && echo "same as the multiline form"

echo
echo "== 7. With line tools on the stream: split -l gives pieces that are each valid, and valid together"
split -l 3 team.stream.gram part-
for p in part-*; do echo "$p: $("$BIN" check "$p" 2>&1 | head -1)"; done
echo "-- joined as one graph"
"$BIN" check --join part-* 2>&1
echo "-- one piece alone refers to elements in another (plain check does not resolve references; only check --join reports them)"
"$BIN" check --join part-aa 2>&1 | head -1

echo
echo "== 8. The header record is one line in the stream, so it can be skipped, and it must stay first"
printf '{kind: "property-graph", name: "team"}\n' > withheader.gram; cat team.gram >> withheader.gram
"$BIN" normalize --lines withheader.gram > withheader.stream.gram
head -1 withheader.stream.gram
echo "-- skipped with tail, the rest is a graph"
tail -n +2 withheader.stream.gram | "$BIN" check - 2>&1
echo "-- sorted, the header record is no longer first"
sort withheader.stream.gram | "$BIN" check - 2>&1 | head -1
