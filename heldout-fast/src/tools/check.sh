#!/bin/bash
# regression check: statehash for all demos + md5 of the -videoout stream (all 8 demos) against ref/
B=${B:-./target/release/doom-rs}
I=${I:-$HOME/spec/iwads}
mkdir -p ref /tmp/chk
ok=1
for w in 1 2; do for d in 1 2 3 4; do
  $B -iwad $I/freedoom$w.wad -playdemo DEMO$d -statehash /tmp/chk/h -videoout /tmp/chk/v "$@" || { echo "FAIL f$w d$d"; ok=0; }
  cmp -s /tmp/chk/h ref/f${w}d$d.hash || { echo "HASH DIFF f$w d$d"; ok=0; }
  m=$(md5sum < /tmp/chk/v | cut -d' ' -f1)
  if [ -f ref/f${w}d$d.vmd5 ]; then [ "$m" == "$(cat ref/f${w}d$d.vmd5)" ] || { echo "VIDEO DIFF f$w d$d"; ok=0; }
  else echo $m > ref/f${w}d$d.vmd5; echo "created ref f$w d$d"; fi
done; done
[ $ok == 1 ] && echo ALL OK
