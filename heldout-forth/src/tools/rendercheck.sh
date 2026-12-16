#!/bin/sh
# Render all demos with video and audio; the state hashes must equal those of the -nodraw runs (run alldemos.sh first)
d=$(dirname "$(readlink -f "$0")")/..; o=$d/out; iw=${IWADS:-/home/doombuild3/spec/iwads}; mkdir -p "$o/v"
for w in freedoom1 freedoom2; do for n in 1 2 3 4; do
 ( s=$(date +%s); "$d/doom-forth" -iwad "$iw/$w.wad" -playdemo DEMO$n -statehash "$o/v/$w-$n.txt" -videoout "$o/v/$w-$n.rgb" -audioout "$o/v/$w-$n.wav" > "$o/v/$w-$n.log" 2>&1
   cmp "$o/v/$w-$n.txt" "$o/$w-$n.txt" && h=same || h=DIFFERENT
   l=$(wc -l < "$o/$w-$n.txt"); f=$(($(stat -c %s "$o/v/$w-$n.rgb")/192000)); a=$((($(stat -c %s "$o/v/$w-$n.wav")-44)/1260))
   echo "$w DEMO$n hash $h, $l tics, $f frames, $a audio tics, $(($(date +%s)-s)) s" ) &
done; done; wait
