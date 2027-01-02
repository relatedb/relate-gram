#!/bin/sh
# The demo for `match` (RFC-010, Finding Elements in Gram): line tools looking for nodes and relationships
# in one graph, in the forms relate-gram writes. Line tools find lines; the questions are about elements.
# In sections 1 to 7 relate-gram only writes the forms and checks what grep cut out; 8 to 12 ask `match`. Uses $RELATE_GRAM (default: on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
export LC_ALL=C
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/team.gram "$work"/ && cd "$work" || exit 2
# The same graph in three more forms: one element per line, one property per line, and a layout directory.
"$BIN" normalize --lines team.gram > stream.gram
"$BIN" normalize --format multiline team.gram > multiline.gram
"$BIN" part team.gram --files 4 -o team.dir > /dev/null 2>&1

echo "== 1. What works: one element per line, and grep returns whole elements that are a graph on their own"
grep London stream.gram | tee london.gram
"$BIN" check --join london.gram 2>&1

echo
echo "== 2. The element \`ada\`: grep also finds adam, a note about ada, and ada's relationships"
grep -n ada stream.gram
echo "-- anchoring on the label separator finds the one node, if you know how it is written"
grep -n '^(ada:' stream.gram
echo "-- with one property per line, the same expression finds only the first line of the element"
grep -n '^(ada:' multiline.gram

echo
echo "== 3. People: a label is also the start of a longer label"
grep -n ':Person' stream.gram
echo "-- -w does not help: it also wants no letter before the colon, so nothing matches"
echo "with -w: $(grep -cw ':Person' stream.gram) line(s)"
echo "-- naming what may not follow the label repairs it"
grep -nE ':Person([^A-Za-z0-9_]|$)' stream.gram

echo
echo "== 4. Who is in London, with one property per line: property lines, and no element"
grep -n London multiline.gram
echo "-- in a layout directory: a file and a line for each property, and no element"
grep -rn London team.dir | sort

echo
echo "== 5. Who works on something: the relationships come without their end nodes"
grep WORKS_ON stream.gram | tee works.gram
echo "-- a check of that file alone passes"
"$BIN" check works.gram 2>&1
echo "-- a check that every reference is defined does not"
"$BIN" check --join works.gram 2>&1 | grep -e '^error' -e '^checked' | cut -d';' -f1

echo
echo "== 6. People in London who work on a project: the condition spans a node, a relationship and a second node"
echo "lines with both London and WORKS_ON: $(grep London stream.gram | grep -c WORKS_ON)"

echo
echo "== 7. A line copied from the hand-written file: grep finds it there, and in no other form"
line=$(grep '^(ada:' team.gram)
printf '%s\n' "$line"
for f in team.gram stream.gram multiline.gram; do echo "$f: $(grep -cF -- "$line" "$f") match(es)"; done
echo "-- the other forms hold the same element, with its properties in another order"
grep '^(ada:' stream.gram

echo
echo "== 8. With match: the element \`ada\`, by identifier, in any form"
"$BIN" match --id ada team.gram
"$BIN" match --id ada multiline.gram

echo
echo "== 9. With match: people, and not the longer label"
"$BIN" match '(:Person)' team.gram

echo
echo "== 10. With match: who is in London, from a layout directory, as elements and as places"
"$BIN" match '({city: "London"})' team.dir
"$BIN" match -n '({city: "London"})' team.dir

echo
echo "== 11. With match: people in London who work on a project, with their end nodes"
"$BIN" match '(:Person {city: "London"})-[:WORKS_ON]->(:Project)' team.gram | tee found.gram
echo "-- the result is a graph on its own"
"$BIN" check --join found.gram 2>&1

echo
echo "== 12. With match: the same, with end nodes left empty, ready to edit and merge back"
"$BIN" match --empty-ends '()-[:WORKS_ON]->()' team.gram
