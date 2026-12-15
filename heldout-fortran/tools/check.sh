#!/bin/sh
# Self-check: plays the 8 demos headless and with rendering, compares the two hash files and prints the tic counts.
# usage: tools/check.sh [iwad-dir] [binary]
cd "$(dirname "$0")/.." || exit 1
iw=${1:-/home/doombuild9/spec/iwads}; bin=${2:-./doom-fortran}
mkdir -p out
for w in 1 2; do for d in 1 2 3 4; do (
  $bin -iwad "$iw/freedoom$w.wad" -playdemo DEMO$d -nodraw -statehash out/h$w$d.new || echo FAIL
  $bin -iwad "$iw/freedoom$w.wad" -playdemo DEMO$d -statehash out/r$w$d.new -videoout out/r$w$d.rgb || echo FAIL
  cmp out/h$w$d.new out/r$w$d.new && echo "freedoom$w DEMO$d: $(wc -l < out/h$w$d.new) tics, $(( $(wc -c < out/r$w$d.rgb) / 192000 )) frames, hash $(md5sum < out/h$w$d.new | cut -c1-12), video $(md5sum < out/r$w$d.rgb | cut -c1-12)"
) & done; done; wait
