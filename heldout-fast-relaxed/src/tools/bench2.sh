#!/bin/bash
# usage: bench2.sh mode [extra args] -> sum over demos of the best of 5 runs (mode: nodraw|video)
B=./target/release/doom-rs; tot=0
for w in 1 2; do for d in 1 2 3 4; do best=999
  for r in 1 2 3 4 5; do
    t0=$(date +%s%N)
    if [ "$1" == nodraw ]; then $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -nodraw "${@:2}"; else $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -videoout /dev/null "${@:2}"; fi
    t=$(( ($(date +%s%N) - t0) / 1000 )); [ $t -lt $best ] || [ $best == 999 ] && best=$t
    [ $t -lt $best ] && best=$t
  done; tot=$((tot + best)); done; done
echo "$1 best-of-5 sum: $((tot / 1000)) ms"
