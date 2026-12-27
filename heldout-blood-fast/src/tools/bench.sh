#!/bin/sh
# Sums wall time over the 8 demos, each a separate process.
# Each demo is run R times (default 1) and the fastest run counts (the machine is shared).
# Usage: [R=3] [BIN=./ichor-fast] tools/bench.sh [extra args, e.g. -threads 1]
R=${R:-1}
BIN=${BIN:-./ichor-fast}
for mode in nodraw draw; do
  total=0
  for w in freedoom1 freedoom2; do for d in 1 2 3 4; do
    best=
    i=0
    while [ $i -lt $R ]; do
      t0=$(date +%s%N)
      if [ $mode = nodraw ]; then
        $BIN -iwad ~/spec/iwads/$w.wad -timedemo DEMO$d -nodraw "$@" > /dev/null
      else
        $BIN -iwad ~/spec/iwads/$w.wad -timedemo DEMO$d "$@" > /dev/null
      fi
      t1=$(date +%s%N)
      t=$((t1 - t0))
      if [ -z "$best" ] || [ $t -lt $best ]; then best=$t; fi
      i=$((i + 1))
    done
    total=$((total + best))
  done; done
  echo "$mode: $(echo "scale=3; $total / 1000000000" | bc) s"
done
