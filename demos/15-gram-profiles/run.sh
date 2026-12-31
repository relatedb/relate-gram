#!/bin/sh
# The problem demo for gram profiles (ADR-025): plain shell tools on a file that spells one string in several ways,
# and on tagged strings, one of which is meant as Markdown and two of which are misspelled type names. The tool's
# half is added when it ships. Uses $RELATE_GRAM (default: relate-gram on the PATH).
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
echo "== 2. All of them are valid today, and the fenced one is a different string"
"$BIN" check spellings.gram 2>&1
"$BIN" normalize --lines spellings.gram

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
echo "== 5. Misspelled type names get the same warning as Markdown, and the check succeeds"
"$BIN" check tags.gram 2>&1 | grep -e '^warning' -e '^checked'
"$BIN" check tags.gram > /dev/null 2>&1
echo "exit status: $?"

echo
echo "== 6. Without the tool: grep for tags also takes a backticked label for one"
grep -o '[A-Za-z]* *`[^`]*`' tags.gram

echo
echo "== 7. Today no command settles it"
echo "-- fix has nothing to say about the spellings"
"$BIN" fix spellings.gram 2>&1
echo "-- the two forms of normalize disagree about tags"
"$BIN" normalize tags.gram 2>/dev/null
"$BIN" normalize --lines tags.gram 2>/dev/null
