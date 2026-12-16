#!/bin/bash
# Plays all built-in recordings headless and writes their state lines to $1.
out=${1:-/tmp/doom-out}; shift; mkdir -p "$out"
bin=$(dirname "$0")/../target/release/doom-rs
for w in 1 2; do for d in 1 2 3 4; do
  ( timeout 600 $bin -iwad /home/doombuild14/spec/iwads/freedoom$w.wad -playdemo DEMO$d -statehash $out/fd$w-d$d.txt "$@" > $out/fd$w-d$d.log 2>&1; echo "fd$w DEMO$d exit $? lines $(wc -l < $out/fd$w-d$d.txt) maps: $(awk '{print $2}' $out/fd$w-d$d.txt | uniq -c | tr '\n' ' ') $(tail -2 $out/fd$w-d$d.log | tr '\n' ' ')" ) &
done; done; wait
