#!/bin/bash
# usage: tools/bench.sh [extra args] -> total seconds (best of R runs per demo) for -nodraw and -videoout /dev/null over 8 demos
B=${B:-./target/release/doom-rs}
I=${I:-$HOME/spec/iwads}
R=${R:-3}
tot() { local s=0; for w in 1 2; do for d in 1 2 3 4; do
  best=999; for r in $(seq $R); do
    t0=$(date +%s%N); $B -iwad $I/freedoom$w.wad -playdemo DEMO$d "$@" >/dev/null 2>&1 || echo "FAIL f$w d$d" >&2
    t1=$(date +%s%N); t=$(( (t1 - t0) / 1000 )); [ $t -lt $best ] || [ $best == 999 ] && best=$t; done
  s=$((s + best)); done; done; echo "scale=3; $s/1000000" | bc; }
[ -z "$ONLYV" ] && echo "nodraw   $(tot -nodraw "$@")"
echo "videoout $(tot -videoout /dev/null "$@")"
