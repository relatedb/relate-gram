#!/bin/sh
# The problem demo for `partition` (design note 2026-12-28, section 4.2): cutting one graph into several with the
# shell, the pieces that refer to elements they do not hold, and a split by identifier prefix that names files
# after data. The last case uses `part` (ADR-024). Uses $RELATE_GRAM (default: on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
export LC_ALL=C
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.gram "$work"/ && mkdir "$work/run" && cd "$work/run" && mv ../*.gram . || exit 2
"$BIN" normalize --lines team.gram > team.stream.gram

echo "== 1. Without the tool: an awk split of the stream by the identifier prefix (the text before the last dot)"
awk '{ id=$1; gsub(/[(`]/, "", id); sub(/[:)].*/, "", id); sub(/\.[^.]*$/, "", id); print > (id ".gram") }' team.stream.gram
for p in p?.gram; do echo "$p: $(wc -l < "$p" | tr -d ' ') line(s), $("$BIN" check "$p" 2>&1 | head -1)"; done
echo "-- the relationships start with a parenthesis too, so they are cut by their start node's prefix"

echo
echo "== 2. Without the tool: each piece alone refers to elements it does not hold"
echo "(plain check does not resolve references, so step 1 is clean; only check --join reports them)"
for p in p?.gram; do echo "$p: $("$BIN" check --join "$p" 2>&1 | head -1 | cut -c1-70)"; done
echo "-- both pieces together"
"$BIN" check --join p?.gram 2>&1

echo
echo "== 3. Without the tool: the pieces joined by cat give the graph again"
"$BIN" normalize --format multiline team.gram > whole.multiline.gram
cat p?.gram | "$BIN" normalize --format multiline - | cmp - whole.multiline.gram && echo "same graph as the input"

echo "== 4. Without the tool: a file name taken from an identifier can leave the output directory"
mkdir out && cd out
awk '{ id=$1; gsub(/[(`]/, "", id); sub(/[:)].*/, "", id); sub(/\.[^.]*$/, "", id); print > (id ".gram") }' ../odd.gram
cd ..
echo "inside out/: $(ls out | tr '\n' ' ')"
echo "outside:     $(ls escaped.gram 2>&1)"
echo "-- the identifier \`../escaped.n1\` named a file outside the output directory; a tool has to refuse such a prefix first"

echo
echo "== 5. With the tool: part writes a layout directory, partitioned by hash, with no name taken from the data"
"$BIN" part odd.gram --files 4 -o parts 2>&1
ls parts
"$BIN" part team.gram --files 4 -o team.dir 2>&1
ls team.dir
"$BIN" merge team.dir 2>&1 | cmp - whole.multiline.gram && echo "merge gives the graph of the input again"
