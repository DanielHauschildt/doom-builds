#!/bin/bash
# usage: shots.sh wadnum demonum tic...
w=$1; d=$2; shift 2
for t in "$@"; do
  ./target/release/doom-rs -iwad ~/spec/iwads/freedoom$w.wad -playdemo DEMO$d -framedump $t out/s_${w}_${d}_$t.raw -maxtics $((t+2)) -nodeh_dummy &
done
wait
for t in "$@"; do python3 tools/topng.py out/s_${w}_${d}_$t.raw out/s_${w}_${d}_$t.png; done
