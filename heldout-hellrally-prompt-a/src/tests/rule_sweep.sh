#!/bin/sh
# Autopilot race on every level with the rule monitor; prints failures only.
W=${1:-$HOME/spec/iwads}
B=./target/release/doom-rs
for e in 1 2 3 4; do for m in 1 2 3 4 5 6 7 8 9; do
  echo "== freedoom1 E${e}M${m}"
  $B -iwad $W/freedoom1.wad -warp $e $m -autopilot -nowindow -rulecheck -script tests/scripts/race_then_next.txt -maxtics 6000 2>&1 | grep -A4 " FAIL "
done; done
for m in $(seq 1 32); do
  echo "== freedoom2 MAP$m"
  $B -iwad $W/freedoom2.wad -warp $m -autopilot -nowindow -rulecheck -script tests/scripts/race_then_next.txt -maxtics 6000 2>&1 | grep -A4 " FAIL "
done
