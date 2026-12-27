#!/bin/sh
# Many writers create elements on their own branches; the branches are merged as a tree in real git, then
# `relate-gram check --join` runs on the result (ADR-023; RFC-009 sections 5.2 and 5.5).
#
#   scripts/merge-scenarios/writers.sh [FORM...]      default forms: one-file partitioned
#   WRITERS=8 scripts/merge-scenarios/writers.sh      fewer writers, for a quick look
#
# Every writer starts from one base graph (4,096 nodes minted by earlier writers, and a hub node) and creates its own elements. The edits
# are independent, so any conflict is a false conflict. The identifiers are minted the way ADR-023 describes
# (a root prefix and a counter; a relationship is `source~suffix`), written by this script: the minting
# command does not exist yet. A FORM says how the graph is laid out in the repository:
#   one-file      one sorted file, one element per line
#   partitioned   256 files by a hash of the partition key (a stand-in for the layout ADR), each sorted
#
# Results, per scenario and form:
#   ok       every writer's work merged without a conflict and the result passes the check
#   FC       false conflicts: independent creations that git stopped on (the writers' work is not merged)
#   c        a conflict where one is right (two writers minted the same identifier)
#   caught   merged without a conflict into a graph the check rejects
#   WRONG    merged without a conflict, passed the check, and some element is missing or doubled
#   MISS     a conflict was expected; merged cleanly and passed the check
#   dup*     clean and valid, but writers created the same real-world thing under different identifiers;
#            nothing in ADR-023 detects that
# Environment: RELATE_GRAM, the command (default target/release/relate-gram); WRITERS (default 32);
# IDENTIFY=1 makes each writer write its elements without identifiers and name them with
# `relate-gram identify` under its own RELATE_GRAM_WRITER (ADR-023 section 2.9, spec 017), instead of this
# script minting them. The rows of expected-writers.txt hold in both modes; W6 (sequential identifiers, as
# export writes them) is the same in both.
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
RELATE_GRAM=${RELATE_GRAM:-$root/target/release/relate-gram}
[ -x "$RELATE_GRAM" ] || { echo "writers.sh: $RELATE_GRAM not found; run cargo build --release" >&2; exit 2; }
command -v git >/dev/null || { echo "writers.sh: git is required" >&2; exit 2; }
W=${WRITERS:-32}

work=$(mktemp -d "${TMPDIR:-/tmp}/writers.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=scenario GIT_AUTHOR_EMAIL=scenario@example.invalid
export GIT_COMMITTER_NAME=scenario GIT_COMMITTER_EMAIL=scenario@example.invalid
export GIT_AUTHOR_DATE="2026-01-01T00:00:00Z" GIT_COMMITTER_DATE="2026-01-01T00:00:00Z"
export LC_ALL=C
TAB=$(printf '\t')

# --- identifiers and elements, as records `sortkey TAB partitionkey TAB gram-line` -------------------------

# prefixes START COUNT: the root prefixes of writers START.., each `w` and ten characters of a-z2-7, a fixed
# pseudo-random function of the number.
prefixes() {
  awk -v s0="$1" -v c="$2" 'BEGIN {
    a = "abcdefghijklmnopqrstuvwxyz234567"
    for (i = s0; i < s0 + c; i++) {
      x = (i + 1) * 2654435761 % 4294967296; s = "w"
      for (k = 0; k < 10; k++) { x = (x * 1664525 + 1013904223) % 4294967296; s = s substr(a, int(x / 131072) % 32 + 1, 1) }
      print s } }'
}
prefix() { prefixes "$1" 1; }
# The base graph holds 4,096 nodes minted by 1,024 earlier writers (numbers 1000 and up), as a graph that has
# been written to by many hands does; its identifiers are spread over the whole range of prefixes.
prefixes 1000 1024 | awk '{ for (n = 0; n < 4; n++) print $1 "." n }' > "$work/base.ids"
base_node() { sed -n "$(($1 + 1))p" "$work/base.ids"; }
node() { printf '%s\t%s\t(%s:Memory {text: "%s"})\n' "$1" "$1" "$1" "$2"; }
person() { printf '%s\t%s\t(%s:Person {name: "%s"})\n' "$1" "$1" "$1" "$2"; }
# rel SOURCE SUFFIX TARGET: the relationship `SOURCE~SUFFIX`, filed with its source node.
rel() { printf '%s~%s\t%s\t(%s)-[`%s~%s`:ABOUT]->(%s)\n' "$1" "$2" "$1" "$1" "$1" "$2" "$3"; }

gen_base() {
  awk '{ printf "%s\t%s\t(%s:Memory {text: \"base %d\"})\n", $1, $1, $1, NR - 1 }' "$work/base.ids"
  node hub "the hub"
}
# add_* WRITER PREFIX: what one writer creates.
add_own() {
  n=0
  while [ $n -lt 5 ]; do
    node "$2.$n" "w$1 note $n"
    rel "$2.$n" "$2.$((5 + n))" "$(base_node $(($1 * 8 + n)))"
    n=$((n + 1))
  done
}
add_hub_in() { add_own "$1" "$2"; n=0; while [ $n -lt 5 ]; do rel hub "$2.$((10 + n))" "$2.$n"; n=$((n + 1)); done; }
add_hub_out() { add_own "$1" "$2"; n=0; while [ $n -lt 5 ]; do rel "$2.$n" "$2.$((10 + n))" hub; n=$((n + 1)); done; }
add_person() { person "$2.0" Ada; }
# Today's export numbers elements in export order, so every writer takes the next free numbers.
add_seq() {
  n=0
  while [ $n -lt 5 ]; do
    printf 'n%d\tn%d\t(n%d:Memory {text: "w%d note %d"})\n' $((300 + n)) $((300 + n)) $((300 + n)) "$1" $n
    printf 'r%d\tn%d\t(n%d)-[r%d:ABOUT]->(%s)\n' $((300 + n)) $((300 + n)) $((300 + n)) $((300 + n)) "$(base_node $(($1 * 8 + n)))"
    n=$((n + 1))
  done
}

# --- the writers' own command: IDENTIFY=1 ------------------------------------------------------------------

# anon_* WRITER: what a writer types, with no identifiers on the new elements.
anon_own() {
  n=0
  while [ $n -lt 5 ]; do
    printf '(:Memory {text: "w%s note %s"})-[:ABOUT]->(%s)\n' "$1" $n "$(base_node $(($1 * 8 + n)))"
    n=$((n + 1))
  done
}
anon_hub_in() {
  n=0
  while [ $n -lt 5 ]; do
    printf '(hub)-[:ABOUT]->(:Memory {text: "w%s note %s"})-[:ABOUT]->(%s)\n' "$1" $n "$(base_node $(($1 * 8 + n)))"
    n=$((n + 1))
  done
}
anon_hub_out() {
  n=0
  while [ $n -lt 5 ]; do
    printf '(hub)<-[:ABOUT]-(:Memory {text: "w%s note %s"})-[:ABOUT]->(%s)\n' "$1" $n "$(base_node $(($1 * 8 + n)))"
    n=$((n + 1))
  done
}
anon_person() { printf '(:Person {name: "Ada"})\n'; }

# ident_ANON WRITER PREFIX: the records of the elements `identify` names for what the writer typed. The input is
# the base graph and the new lines, so the references resolve.
ident_run() {
  { cut -f3 "$work/rec/base"; "$1" "$2"; } > "$work/rec/typed.gram"
  if ! RELATE_GRAM_WRITER=$3 RELATE_GRAM_COUNTER=1 "$RELATE_GRAM" identify "$work/rec/typed.gram" -o - \
      > "$work/rec/named.gram" 2> "$work/rec/identify.err"; then
    echo "writers.sh: identify failed for writer prefix $3:" >&2; cat "$work/rec/identify.err" >&2; exit 2
  fi
  if ! "$RELATE_GRAM" normalize --lines "$work/rec/named.gram" > "$work/rec/named.lines" 2> "$work/rec/normalize.err"; then
    echo "writers.sh: normalize failed for writer prefix $3:" >&2; cat "$work/rec/normalize.err" >&2; exit 2
  fi
  awk -F "$TAB" -v ids="$work/base.ids" 'BEGIN { while ((getline l < ids) > 0) base[l] = 1; base["hub"] = 1 }
      /^\([^)]*\)-\[`/ { src = $0; sub(/^\(/, "", src); sub(/\).*/, "", src)
                           rid = $0; sub(/^[^`]*`/, "", rid); sub(/`.*/, "", rid)
                           print rid "\t" src "\t" $0; next }
      { id = $0; sub(/^\(/, "", id); sub(/[: {)].*/, "", id); if (!(id in base)) print id "\t" id "\t" $0 }' "$work/rec/named.lines" |
    awk -F "$TAB" -v ids="$work/base.ids" 'BEGIN { while ((getline l < ids) > 0) base[l] = 1; base["hub"] = 1 } !($1 in base)'
}
ident_add_own() { ident_run anon_own "$1" "$2"; }
ident_add_hub_in() { ident_run anon_hub_in "$1" "$2"; }
ident_add_hub_out() { ident_run anon_hub_out "$1" "$2"; }
ident_add_person() { ident_run anon_person "$1" "$2"; }

# --- forms ---------------------------------------------------------------------------------------------------

# write_form FORM RECORDS DIR
write_form() {
  rm -rf "$3/graph.gram" "$3/p"
  case $1 in
    one-file) sort -t "$TAB" -s -k1,1 "$2" | cut -f3 > "$3/graph.gram" ;;
    partitioned)
      mkdir -p "$3/p"
      awk -F "$TAB" 'BEGIN { CH = "abcdefghijklmnopqrstuvwxyz0123456789._~-" }
        function h(s,   i, v) { v = 5381; for (i = 1; i <= length(s); i++) v = (v * 33 + index(CH, substr(s, i, 1))) % 4294967296; return v }
        { printf "p%02x\t%s\t%s\n", int(h($2) / 16) % 256, $1, $3 }' "$2" |
        sort -t "$TAB" -s -k1,1 -k2,2 |
        awk -F "$TAB" -v dir="$3" '$1 != cur { if (cur != "") close(f); cur = $1; f = dir "/p/" cur ".gram" } { print $3 > f }' ;;
    *) echo "writers.sh: unknown form $1" >&2; exit 2 ;;
  esac
}

# --- one scenario on one form --------------------------------------------------------------------------------

# run_scenario ID FORM TITLE EXPECT ADD LINES: EXPECT is indep, same-id or dup.
run_scenario() {
  id=$1 form=$2 title=$3 expect=$4 add=$5 per_writer=$6
  [ -n "${ONLY:-}" ] && [ "$ONLY" != "$id" ] && return
  repo="$work/$form-$id"; mkdir -p "$repo" "$work/rec"
  gen_base > "$work/rec/base"
  base_lines=$(wc -l < "$work/rec/base" | tr -d ' ')
  cd "$repo" || exit 2
  git init -q && git symbolic-ref HEAD refs/heads/main
  write_form "$form" "$work/rec/base" "$repo"
  git add -A && git commit -q -m base
  w=0
  while [ $w -lt "$W" ]; do
    p=$(prefix "$w")
    # a copied configuration: writer 5 mints under writer 4's prefix and counter
    [ "$expect" = same-id ] && [ "$w" = 5 ] && p=$(prefix 4)
    cp "$work/rec/base" "$work/rec/w"
    if [ -n "${IDENTIFY:-}" ] && [ "$add" != add_seq ]; then
      "ident_$add" "$w" "$p" > "$work/rec/new"; cat "$work/rec/new" >> "$work/rec/w"
      # the two writers of the copied configuration: keep what each created, to check it together
      if [ "$expect" = same-id ] && { [ "$w" = 4 ] || [ "$w" = 5 ]; }; then cut -f3 "$work/rec/new" > "$work/rec/same-$w.gram"; fi
    else "$add" "$w" "$p" >> "$work/rec/w"; fi
    git checkout -q -b "w$w" main
    write_form "$form" "$work/rec/w" "$repo"
    git add -A && git commit -q -m "writer $w"
    w=$((w + 1))
  done
  git checkout -q main
  # Merge as a tree: neighbours first. A conflicted merge is abandoned, and the right-hand work is lost.
  level=""; w=0; while [ $w -lt "$W" ]; do level="$level w$w"; w=$((w + 1)); done
  conflicts=0
  while [ "$(echo $level | wc -w | tr -d ' ')" -gt 1 ]; do
    next=""; set -- $level
    while [ $# -ge 2 ]; do
      a=$1 b=$2; shift 2
      git checkout -q "$a"
      if ! git merge -q --no-edit "$b" >"$work/merge.log" 2>&1; then
        [ -n "${DEBUG:-}" ] && { echo "--- $id $form $a <- $b"; cat "$work/merge.log"; git diff | head -30; }
        conflicts=$((conflicts + 1)); git merge --abort >/dev/null 2>&1
      fi
      next="$next $a"
    done
    [ $# -eq 1 ] && next="$next $1"
    level=$next
  done
  git checkout -q $level
  lines=$(find . -name '*.gram' -not -path './.git/*' -exec cat {} + | wc -l | tr -d ' ')
  want=$((base_lines + W * per_writer))
  if "$RELATE_GRAM" check --join -q . >/dev/null 2>&1; then valid=yes; else valid=no; fi
  # With identify, the two writers of one prefix also define the same identifiers: the join rules must say so,
  # whatever git reports.
  duplicates=ok
  if [ -n "${IDENTIFY:-}" ] && [ "$expect" = same-id ] && [ "$W" -gt 5 ]; then
    cut -f3 "$work/rec/base" > "$work/rec/same-base.gram"
    "$RELATE_GRAM" check --join "$work/rec/same-base.gram" "$work/rec/same-4.gram" "$work/rec/same-5.gram" 2>&1 |
      grep -q 'id.duplicate-definition' || duplicates=NODUP
  fi
  names=$(find . -name '*.gram' -not -path './.git/*' -exec cat {} + | grep -cE 'name: "?Ada"?[,}]')
  cd "$root" || exit 2
  if [ "$conflicts" -gt 0 ]; then
    case $expect in same-id) result=c; [ "$duplicates" = ok ] || result=$duplicates ;; *) result=FC ;; esac
  elif [ "$valid" = no ]; then result=caught
  elif [ "$expect" = same-id ]; then result=MISS
  elif [ "$lines" != "$want" ]; then result=WRONG
  elif [ "$expect" = dup ] && [ "$names" -gt 1 ]; then result='dup*'
  else result=ok
  fi
  printf '%-4s %-11s %-6s %9s %7s %s\n' "$id" "$form" "$result" "$conflicts of $((W - 1))" "$lines/$want" "$title"
}

for form in ${@:-one-file partitioned}; do
  printf '%-4s %-11s %-6s %9s %7s %s\n' id form result conflicts elements scenario
  run_scenario W1 "$form" "each writer creates 5 nodes and 5 relationships among its own topic" indep add_own 10
  run_scenario W2 "$form" "...and 5 relationships from a shared hub node to the new nodes" indep add_hub_in 15
  run_scenario W3 "$form" "...and 5 relationships from the new nodes to the shared hub node" indep add_hub_out 15
  run_scenario W4 "$form" "each writer creates a person named Ada under its own identifier" dup add_person 1
  run_scenario W5 "$form" "two writers mint under one prefix and counter (a copied configuration)" same-id add_own 10
  run_scenario W6 "$form" "each writer takes the next sequential identifiers, as export writes them today" indep add_seq 10
  echo
done
