#!/bin/bash
# Plays the 8 built-in demos with and without rendering; checks that the hashes agree and that
# N hash lines give N-1 frames and 315 audio frames per video frame.  usage: selfcheck.sh <iwad dir>
X=$(dirname "$0")/../target/release/doom-rs; T=$(mktemp -d); bad=0
for w in 1 2; do for d in 1 2 3 4; do
  a="-iwad $1/freedoom$w.wad -playdemo demo$d"
  $X $a -nodraw -statehash $T/n 2>/dev/null || bad=1
  $X $a -statehash $T/r -videoout $T/v -audioout $T/a 2>/dev/null || bad=1
  n=$(wc -l < $T/n); v=$(stat -c %s $T/v); s=$(stat -c %s $T/a)
  if cmp -s $T/n $T/r && [ $v = $(((n-1)*192000)) ] && [ $s = $(((n-1)*1260+44)) ]; then r=ok; else r=FAIL; bad=1; fi
  echo "freedoom$w DEMO$d: $n tics $r"
done; done; rm -r $T; exit $bad
