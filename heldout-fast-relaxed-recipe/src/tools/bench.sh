#!/bin/bash
# Sum of wall-clock times over the 8 recordings, each run as its own program.
# usage: tools/bench.sh [repeats] [extra args...]   (prints nodraw and draw sums in seconds)
BIN=${BIN:-./target/release/doom-rs}
W=${W:-$HOME/spec/iwads}
REP=${1:-3}; shift
run_set() {
  local best=""
  for r in $(seq $REP); do
    local t0=$(date +%s%N)
    for w in freedoom1 freedoom2; do for d in 1 2 3 4; do
      $BIN -iwad $W/$w.wad -timedemo DEMO$d "$@" >/dev/null 2>&1 || echo "FAIL $w $d" >&2
    done; done
    local t1=$(date +%s%N)
    local ms=$(( (t1 - t0) / 1000000 ))
    if [ -z "$best" ] || [ $ms -lt $best ]; then best=$ms; fi
  done
  echo $best
}
nd=$(run_set -nodraw "$@")
dr=$(run_set "$@")
echo "nodraw_ms=$nd draw_ms=$dr args=$*"
