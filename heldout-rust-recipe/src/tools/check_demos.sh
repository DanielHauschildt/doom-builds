#!/bin/sh
# Plays every recording inside both IWADs with -timedemo -nodraw and prints
# the end result plus trace lines (level loads, deaths, completions).
BIN=${BIN:-./target/release/doom-rs}
for w in freedoom1 freedoom2; do
  for d in demo1 demo2 demo3 demo4; do
    echo "== $w $d"
    DOOMRS_TRACE=1 $BIN -iwad ~/spec/iwads/$w.wad -timedemo $d -nodraw 2>&1 | grep -v "^ALSA" | tail -6
  done
done
