#!/bin/sh
# Plays the 8 recordings headless and writes their state hashes to $1 (default /tmp/ref): <dir>/h<wad><demo>
D=${1:-/tmp/ref}; mkdir -p $D; B=$(dirname "$0")/../target/release/doom-rs
for w in 1 2; do for d in 1 2 3 4; do (timeout 120 $B -iwad ~/spec/iwads/freedoom$w.wad -playdemo demo$d -nodraw -statehash $D/h$w$d -verbose > $D/o$w$d 2>&1; echo "fd$w demo$d: $(tail -1 $D/o$w$d) lines $(wc -l < $D/h$w$d)") & done; done; wait
