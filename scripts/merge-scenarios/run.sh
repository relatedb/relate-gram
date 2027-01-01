#!/bin/sh
# Apply the merge scenarios of SPIKE-010 to real git, then run `relate-gram check --join` on every
# result that merged without a conflict, and print what happened (ADR-020; RFC-009 section 2).
#
#   scripts/merge-scenarios/run.sh [FORM...]      default form: export
#
# A scenario is a base graph and a change on each of two branches (scenarios/<id>/). A FORM says how a
# graph is written into the repository, so later layouts add a form here and are measured on the same
# scenarios. The forms: `export`, one file written as `relate-gram export` writes it; `multiline`, one file written as `relate-gram normalize --format multiline` writes it (ADR-021);
# `layout`, a layout directory written as `relate-gram export --dir` writes it (ADR-022), with
# LAYOUT_FILES partition files (default 4096). The scenarios name relationships `w1`; the layout form
# renames each to `start~w1` (and gives a relationship with no identifier one), as ADR-023 requires.
# Environment: RELATE_GRAM, the command (default target/release/relate-gram).
#
# Results, per scenario:
#   ok       merged without a conflict, passed the check, and is the graph a correct merge gives
#   FC       a false conflict: the edits are independent and git stopped anyway
#   c        a conflict where one is right
#   caught   merged without a conflict into a graph the check rejects
#   WRONG    merged without a conflict, passed the check, and is not the right graph (undetected damage)
#   MISS     a conflict was expected; merged cleanly and passed the check (undetected damage)
#   miss*    as MISS, but the accepted miss of ADR-020 section 2.4
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
RELATE_GRAM=${RELATE_GRAM:-$root/target/release/relate-gram}
[ -x "$RELATE_GRAM" ] || { echo "run.sh: $RELATE_GRAM not found; run cargo build --release" >&2; exit 2; }
command -v git >/dev/null || { echo "run.sh: git is required" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/merge-scenarios.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM

# Keep the run independent of the user's git configuration.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=scenario GIT_AUTHOR_EMAIL=scenario@example.invalid
export GIT_COMMITTER_NAME=scenario GIT_COMMITTER_EMAIL=scenario@example.invalid
export GIT_AUTHOR_DATE="2026-01-01T00:00:00Z" GIT_COMMITTER_DATE="2026-01-01T00:00:00Z"

# layout_source FILE: the graph with relationship identifiers in the form of ADR-023 section 2.4.
layout_source() {
  sed -E \
    -e 's/^\(([^)]+)\)-\[:([A-Za-z0-9_]+)([^]]*)\]->\(([^)]+)\)/(\1)-[`\1~to-\4-\2`:\2\3]->(\4)/' \
    -e 's/^\(([^)]+)\)-\[([A-Za-z0-9_]+)([]:{ ])/(\1)-[`\1~\2`\3/' "$1"
}
# as_export SOURCE OUT: the graph in SOURCE as `export` writes it, through a scratch database.
as_export() {
  rm -rf "$work/export-db" && "$RELATE_GRAM" load -q "$1" --db "$work/export-db" >/dev/null &&
    "$RELATE_GRAM" export -q --db "$work/export-db" -o "$2"
}
# form_write FORM SOURCE DIR: write the graph in SOURCE into DIR as the form lays it out.
form_write() {
  case $1 in
    layout)
      layout_source "$2" > "$work/layout-source.gram"
      rm -rf "$work/layout-db" && "$RELATE_GRAM" load -q "$work/layout-source.gram" --db "$work/layout-db" >/dev/null &&
        "$RELATE_GRAM" export --db "$work/layout-db" --dir "$3" --files "${LAYOUT_FILES:-4096}" >/dev/null ;;
    export) as_export "$2" "$3/graph.gram" ;;
    multiline) "$RELATE_GRAM" normalize -q --format multiline "$2" -o "$3/graph.gram" ;;
    *) echo "run.sh: unknown form $1" >&2; exit 2 ;;
  esac
}
# form_join FORM DIR: print the graph in DIR as one gram text.
form_join() {
  case $1 in
    export|multiline) cat "$2/graph.gram" ;;
    layout) "$RELATE_GRAM" normalize -q --format multiline "$2" ;;
  esac
}
# form_expected FORM FILE: the expected graph, with identifiers as the form writes them.
form_expected() {
  case $1 in
    layout) layout_source "$2" ;;
    *) cat "$2" ;;
  esac
}
# canon TEXTFILE: the graph as sorted export lines, with generated relationship identifiers removed.
canon() {
  as_export "$1" "$work/canon.gram" 2>/dev/null && sed -E 's/\[r[0-9]+:/[:/' "$work/canon.gram" | sort
}

field() { sed -n "s/^$2=//p" "$1/scenario.txt"; }

for form in ${@:-export}; do
  echo "form: $form"
  printf '%-4s %-6s %s\n' id result edit
  pairs=0 clean_pairs=0 caught=0 damage=0 accepted=0
  for dir in "$here"/scenarios/*/; do
    id=$(basename "$dir")
    title=$(field "$dir" title); expect=$(field "$dir" expect)
    pair=$(field "$dir" pair); miss=$(field "$dir" miss)
    repo="$work/$form-$id"
    mkdir -p "$repo"
    (
      cd "$repo" || exit 2
      git init -q && git symbolic-ref HEAD refs/heads/main
      form_write "$form" "$dir/base.gram" "$repo"
      git add -A && git commit -q -m base
      git checkout -q -b theirs
      form_write "$form" "$dir/theirs.gram" "$repo"
      git add -A && git commit -q -m theirs
      git checkout -q main
      form_write "$form" "$dir/ours.gram" "$repo"
      git add -A && git commit -q -m ours
    ) || exit 2
    if (cd "$repo" && git merge -q --no-edit theirs >/dev/null 2>&1); then merged=clean; else merged=conflict; fi
    case $merged in
      conflict)
        case $expect in clean) result=FC ;; *) result=c ;; esac ;;
      clean)
        if ! "$RELATE_GRAM" check -q "$repo" >/dev/null 2>&1; then
          result=caught
        else
          case $expect in
            conflict) if [ "$miss" = yes ]; then result='miss*'; else result=MISS; fi ;;
            *)
              form_join "$form" "$repo" > "$work/merged.gram"
              form_expected "$form" "$dir/expected.gram" > "$work/expected.gram"
              if [ "$(canon "$work/merged.gram")" = "$(canon "$work/expected.gram")" ]; then result=ok; else result=WRONG; fi ;;
          esac
        fi ;;
    esac
    [ "$pair" = yes ] && { pairs=$((pairs + 1)); [ "$merged" = clean ] && clean_pairs=$((clean_pairs + 1)); }
    case $result in caught) caught=$((caught + 1)) ;; WRONG|MISS) damage=$((damage + 1)) ;; 'miss*') accepted=$((accepted + 1)) ;; esac
    printf '%-4s %-6s %s\n' "$id" "$result" "$title"
  done
  echo
  echo "independent edit pairs merged without a conflict: $clean_pairs of $pairs"
  echo "merged cleanly into a graph the check rejects: $caught"
  echo "undetected damage (WRONG or MISS): $damage"
  echo "accepted misses (ADR-020 section 2.4): $accepted"
done
