#!/bin/sh
# Check, repair and re-check a gram file, as a CI gate or a pre-commit step would.
# Uses the relate-gram command ($RELATE_GRAM, default: relate-gram on the PATH).
BIN=${RELATE_GRAM:-relate-gram}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) && trap 'rm -rf "$work"' EXIT
cp "$here/broken.gram" "$work/" && cd "$work" || exit 2

echo "== 1. The gate: check fails the build and says where"
"$BIN" check broken.gram 2>&1
echo "exit status: $?"

echo
echo "== 2. fix with no choices only marks what a person must decide"
"$BIN" fix broken.gram -o marked.gram 2>&1
cat marked.gram

echo
echo "== 3. fix with the choices (a type, a direction, how to read 010) repairs the file"
"$BIN" fix broken.gram --rel-type KNOWS --direction right --octal decimal -o fixed.gram 2>&1
cat fixed.gram

echo
echo "== 4. The gate passes"
"$BIN" check fixed.gram 2>&1
echo "exit status: $?"
