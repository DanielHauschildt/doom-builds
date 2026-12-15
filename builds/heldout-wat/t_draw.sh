#!/bin/bash
# all demos with rendering and audio: hashes must equal the -nodraw run; video must have N-1 frames; audio 1260 bytes per frame
W=${IWADS:-/home/doombuild/spec/iwads}
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do (
  n=$(./doom-wat -iwad $W/$w.wad -playdemo DEMO$d -statehash out/$w-$d.draw.txt -videoout /dev/stdout -audioout out/$w-$d.wav | wc -c)
  l=$(wc -l < out/$w-$d.txt); a=$(stat -c %s out/$w-$d.wav)
  cmp out/$w-$d.txt out/$w-$d.draw.txt && echo "$w DEMO$d: hash identical, $l tics, frames $((n/192000)) rem $((n%192000)), audio frames $(((a-44)/1260)) rem $(((a-44)%1260))" ) &
done; wait; done
