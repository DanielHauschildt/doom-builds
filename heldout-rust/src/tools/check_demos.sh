#!/bin/bash
# Run all 8 demos headless and with rendering; check line counts and that hashes match.
B=${B:-./target/release/doom-rs}
OUT=${OUT:-/tmp/demochk}
mkdir -p $OUT
declare -A EXP=([freedoom1_DEMO1]=7117 [freedoom1_DEMO2]=7089 [freedoom1_DEMO3]=6042 [freedoom1_DEMO4]=3136 [freedoom2_DEMO1]=2664 [freedoom2_DEMO2]=5444 [freedoom2_DEMO3]=2743 [freedoom2_DEMO4]=4662)
for w in freedoom1 freedoom2; do for d in DEMO1 DEMO2 DEMO3 DEMO4; do
  k=${w}_$d
  $B -iwad /home/doombuild/spec/iwads/$w.wad -playdemo $d -nodraw -statehash $OUT/$k.nodraw.txt
  n=$(wc -l < $OUT/$k.nodraw.txt)
  st="lines=$n exp=${EXP[$k]}"
  if [ "$1" = "draw" ]; then
    $B -iwad /home/doombuild/spec/iwads/$w.wad -playdemo $d -statehash $OUT/$k.draw.txt -videoout $OUT/$k.rgb -audioout $OUT/$k.wav
    if cmp -s $OUT/$k.nodraw.txt $OUT/$k.draw.txt; then st="$st draw=SAME"; else st="$st draw=DIFF"; fi
    st="$st frames=$(( $(stat -c %s $OUT/$k.rgb) / 192000 )) wavbytes=$(stat -c %s $OUT/$k.wav)"
  fi
  echo "$k $st md5=$(md5sum < $OUT/$k.nodraw.txt | cut -c1-8)"
done; done
