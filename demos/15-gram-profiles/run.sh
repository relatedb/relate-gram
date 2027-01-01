#!/bin/sh
# The problem demo for gram profiles (ADR-025): plain shell tools on a file that spells one string in several ways,
# and on tagged strings, one of which is meant as Markdown and two of which are misspelled type names; then the
# same files with `check`, `normalize` and `fix`. Uses $RELATE_GRAM (default: relate-gram on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
export LC_ALL=C
case $BIN in */*) BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN") ;; esac
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here"/*.gram "$work"/ && cd "$work" || exit 2

echo "== 1. Without the tool: grep for the quoted string finds one of the people in London"
grep -n '"London"' spellings.gram
echo "-- grep for the bare word finds the others, a line that is not a property, and a note"
grep -n London spellings.gram

echo
echo "== 3. Without the tool: sed quotes the bare words, and turns a boolean into a string that still passes"
sed 's/: \([A-Za-z][A-Za-z]*\)/: "\1"/g' flags.gram | tee flags.quoted.gram
"$BIN" check flags.quoted.gram 2>&1
echo "-- the same command inside a quoted string"
sed 's/: \([A-Za-z][A-Za-z]*\)/: "\1"/g' hours.gram | tee hours.quoted.gram
"$BIN" check hours.quoted.gram 2>&1 | head -1

echo
echo "== 4. Without the tool: tr turns backticks into double quotes, in names and inside strings too"
tr '`' '"' < names.gram | tee names.quoted.gram
"$BIN" check names.quoted.gram 2>&1 | tail -1

echo
echo "== 5. Without the tool: grep for tags also takes a backticked label for one"
grep -o '[A-Za-z]* *`[^`]*`' tags.gram

echo
echo "== 6. With the tool: check accepts one form of a string, and names the others"
"$BIN" check spellings.gram 2>&1 | grep -e '^error' -e '^checked'

echo
echo "== 7. normalize rewrites the spellings and nothing else"
"$BIN" normalize spellings.gram -o spellings.settled.gram 2>/dev/null
cat spellings.settled.gram
echo "-- the boolean, the text inside a string and the names are as they were"
"$BIN" normalize flags.gram
"$BIN" normalize hours.gram
"$BIN" normalize names.gram
echo "-- the fenced string keeps its newline, now written as an escape; single quotes are data too, so grep takes both"
grep -c "[\"']London" spellings.settled.gram

echo
echo "== 8. fix makes the same corrections in a file that is meant to be data"
"$BIN" fix spellings.gram -o - 2>&1 | grep 'x value'

echo
echo "== 9. A tag that is not known is an error; a text tag is data"
"$BIN" check tags.gram 2>&1 | grep -e '^error' -e '^warning' -e '^checked'
"$BIN" check tags.gram > /dev/null 2>&1
echo "exit status: $?"
echo "-- neither normalize nor fix guesses what a misspelled name meant"
"$BIN" normalize tags.gram 2>&1 | tail -1
"$BIN" fix --no-annotate tags.gram 2>&1 | tail -1
