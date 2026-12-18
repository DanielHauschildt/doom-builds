#!/bin/sh
# Runs the automatic checks. Needs the Freedoom files in ~/spec/iwads.
set -e
cd "$(dirname "$0")/.."
IW=$HOME/spec/iwads
BIN=./target/release/doom-rs
cargo build --release
cargo test --release
mkdir -p /tmp/doomrs-checks
# own recordings: record with scripted input, play back, compare the final state
for opts in "-skill 3" "-skill 5" "-skill 4 -turbo 150"; do
  rec=$($BIN -headless -iwad $IW/freedoom2.wad -warp 1 $opts -record /tmp/doomrs-checks/vp -script tests/scripts/variant_play.txt -nodraw | head -1 | cut -d' ' -f3-)
  play=$($BIN -headless -iwad $IW/freedoom2.wad -playdemo /tmp/doomrs-checks/vp -nodraw | tail -1 | cut -d' ' -f3-)
  if [ "$rec" = "$play" ]; then echo "sync ok ($opts): $play"; else echo "DESYNC ($opts): $rec / $play"; exit 1; fi
done
# the game files' own recordings (version 109) in the hidden base-rules test mode
for w in freedoom1 freedoom2; do for n in 1 2 3 4; do
  echo "$w DEMO$n: $($BIN -headless -classic -iwad $IW/$w.wad -playdemo DEMO$n -nodraw | tail -1)"
done; done
# version 109 with -playdemo is a fatal error
if $BIN -headless -iwad $IW/freedoom2.wad -playdemo DEMO1 -nodraw 2>&1 | grep -q "should be 110"; then echo "version check ok"; else echo "version check FAILED"; exit 1; fi
