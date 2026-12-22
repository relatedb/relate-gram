#!/bin/bash
# S3, second pass: minted base identifiers (interleave with new minted ids), then 10M.
cd "$(dirname "$0")"
export S21=/private/tmp/claude-501/s/615077584779/scratchpad/s21
R=../results/s3.jsonl
for N in 100000 1000000; do for m in topic scattered; do for s in 1 2 3 4; do
  IDS=minted SEED=$s python3 s3_swarm.py $N 4096 32 $m --git >> $R; done; done; done
for ids in sequential minted; do for s in 1 2 3; do
  IDS=$ids SEED=$s python3 s3_swarm.py 10000000 4096 32 topic >> $R; done; done
for ids in sequential minted; do
  IDS=$ids SEED=1 python3 s3_swarm.py 10000000 4096 32 topic --git >> $R; done
echo done > ../results/s3_chain.done
