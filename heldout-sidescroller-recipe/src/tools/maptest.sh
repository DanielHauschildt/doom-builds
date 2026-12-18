#!/bin/sh
# Runs the test bot with god mode on each map: tools/maptest.sh iwad maxtics map...
# map is "e m" for Doom 1 or "m" for Doom II. Prints COMPLETED lines or the last progress lines.
iwad=$1; max=$2; shift 2
for m in "$@"; do
  ( out=$(./target/release/doom-rs -iwad "$iwad" -headless -warp $m -autoplay -testgod -testexit -verbose $EXTRA -maxtics "$max" -config /tmp/none.cfg 2>&1)
    if echo "$out" | grep -q COMPLETED; then echo "$out" | grep COMPLETED; else echo "$out" | sed -n '/DIAG/,$p' | head -14; fi ) &
done
wait
