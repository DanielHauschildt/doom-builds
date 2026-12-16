#!/bin/bash
# Run the 8 built-in demos headless; hash files go to $1 (default out/). Extra engine options follow.
cd "$(dirname "$0")/.."; o=${1:-out}; shift; mkdir -p "$o"
for w in 1 2; do for d in 1 2 3 4; do
 ( f=$o/f$w-d$d; timeout 600 ${BIN:-./target/release/doom-rs} -iwad /home/doombuild12/spec/iwads/freedoom$w.wad -playdemo DEMO$d -statehash $f.txt ${@:--nodraw} > $f.log 2>&1
   echo "f$w d$d rc=$? lines=$(wc -l < $f.txt) $(tail -1 $f.txt) $(cat $f.log)" ) & done; done | sort; wait
