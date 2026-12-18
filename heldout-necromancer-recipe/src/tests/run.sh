#!/bin/sh
# Usage: tests/run.sh NAME IWAD [extra args]   (from the repository root)
n=$1; iwad=$2; shift 2
python3 tools/mkwad.py tests/$n.json tests/$n.wad || exit 1
env $TESTENV NECRO_FAST=1 NECRO_HEADLESS=1 NECRO_VTRACE=${VT:-1} NECRO_TRACE=1 NECRO_BOT=tests/$n.bot ./target/release/doom-rs -iwad ~/spec/iwads/$iwad -file tests/$n.wad -record tests/$n "$@" 2>tests/$n.rec.txt >/dev/null
env $TESTENV NECRO_HEADLESS=1 NECRO_VTRACE=${VT:-1} NECRO_TRACE=1 ./target/release/doom-rs -iwad ~/spec/iwads/$iwad -file tests/$n.wad -timedemo tests/$n.lmp 2>tests/$n.play.txt >/dev/null
if diff -q tests/$n.rec.txt tests/$n.play.txt >/dev/null; then echo "$n: playback identical"; else echo "$n: PLAYBACK DIFFERS"; fi
