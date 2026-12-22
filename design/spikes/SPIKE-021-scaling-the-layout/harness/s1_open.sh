#!/bin/bash
# S1: open time and peak memory of a layout directory through the SPIKE-017 codec.
# usage: s1_open.sh DIR   -> one line per run: dir, open_ms, wall_s, maxrss_MB, decode json
T=$(cd "$(dirname "$0")/../../SPIKE-017-query-from-files/tool/target/release" && pwd)/gramcodec
d=$1
for rep in 1 2 3; do
  /usr/bin/time -l "$T" open "$d" "MATCH (n) RETURN count(n)" > /tmp/s21.out 2> /tmp/s21.err
  rss=$(awk '/maximum resident/{print int($1/1048576)}' /tmp/s21.err)
  wall=$(awk '/ real /{print $1}' /tmp/s21.err)
  echo "open $d rep$rep wall_s=$wall rss_MB=$rss $(cat /tmp/s21.out)"
done
/usr/bin/time -l "$T" decode "$d" > /tmp/s21.out 2> /tmp/s21.err
echo "decode $d rss_MB=$(awk '/maximum resident/{print int($1/1048576)}' /tmp/s21.err) $(cat /tmp/s21.out)"
