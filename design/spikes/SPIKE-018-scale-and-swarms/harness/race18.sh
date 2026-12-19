#!/bin/sh
# SPIKE-018 probe: rapid commits to the partition layout, with git's automatic maintenance on and detached
# (git's default), off, or on in the foreground. Each run makes 300 commits, then checks the repository with git fsck.
# usage: race18.sh WORK RUNS [MODES]   (modes: default off foreground)  (appends to ../results/race18.txt)
HERE=$(cd "$(dirname "$0")" && pwd)
OUT="$HERE/../results/race18.txt"
for m in ${3:-default off}; do
  for i in $(seq "$2"); do
    r=$(python3 "$HERE/history18.py" "$1/race-$m-$i" --layout parts --commits 300 --maintenance $m --stop-after-commits 2>&1 | tail -2 | tr '\n' ' ')
    echo "maintenance=$m run=$i: $r" | tee -a "$OUT"
    rm -rf "$1/race-$m-$i"
  done
done
