#!/bin/bash
# Makes the possession test recordings with the built-in test player (-bot) and stores the
# event log written while recording, and the options needed for playback (.opts).
# Run from the project folder after `cargo build --release`.
set -e
B=$(pwd)/target/release/doom-rs
I=$HOME/spec/iwads
D=$(pwd)/tests/demos
mkdir -p "$D"; cd "$D"
rec() { name=$1; iwad=$2; popts=$3; shift 3; echo "$iwad $popts" > "$name.opts"
  "$B" -iwad "$I/$iwad" -record "$name" -eventlog -nodraw $popts "$@" 2> "$name.events" >/dev/null
  echo "$name: $(grep -c EV "$name.events") events"; }
rec expire   freedoom2.wad "" -warp 1  -skill 2 -bot hunt,wait -maxtics 1800
rec fight    freedoom2.wad "" -warp 11 -skill 3 -bot hunt,fight,again -maxtics 3000
rec cancel   freedoom2.wad "" -warp 4  -skill 3 -bot hunt,cancel@40,again -maxtics 2500
rec walk     freedoom2.wad "" -warp 9  -skill 3 -bot hunt,walk,use,again -maxtics 3000
rec ud_e1m1     freedoom1.wad "" -warp 1 1 -skill 3 -bot hunt,fight,again -maxtics 3000
rec ud_e1m3     freedoom1.wad "" -warp 1 3 -skill 4 -bot hunt,fight,again -maxtics 3000
rec timer    freedoom2.wad "-solo-net -timer 1" -warp 2 -skill 2 -deathmatch -bot hunt,wait,again -maxtics 2400
# one possessable type per map of the test file (tools/testmap.py)
for m in 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15; do
  rec pos$m freedoom2.wad "-file ../possession.wad" -warp $m -skill 1 -bot hunt,fight,again -maxtics 3500
done
