#!/bin/sh
# Run every demo and compare its output with the demo's expected.txt, so a demo cannot drift from
# the library. Each demo directory has one or more run*.sh scripts whose output equals expected.txt.
#
#   demos/run.sh              run all demos
#   demos/run.sh 02-review-in-git   run one
#
# Environment: RELATE_GRAM (the relate-gram command, absolute path; default target/release/relate-gram
# in the repository), PYTHON (default: .venv/bin/python if scripts/dev-setup.sh made it, else python3).
root=$(cd "$(dirname "$0")/.." && pwd)
export RELATE_GRAM=${RELATE_GRAM:-$root/target/release/relate-gram}
# The Python demos use the virtual environment that scripts/dev-setup.sh creates, when there is one.
[ -z "$PYTHON" ] && [ -x "$root/.venv/bin/python" ] && export PYTHON=$root/.venv/bin/python
failed=0
for dir in "$root"/demos/${1:-*}; do
  [ -f "$dir/expected.txt" ] || continue
  for script in "$dir"/run*.sh; do
    out=$("$script" 2>/dev/null)
    if [ "$out" = "$(cat "$dir/expected.txt")" ]; then
      echo "ok    ${script#"$root"/}"
    else
      echo "FAIL  ${script#"$root"/}"
      printf '%s\n' "$out" | diff "$dir/expected.txt" - | head -20
      failed=1
    fi
  done
done
exit $failed
