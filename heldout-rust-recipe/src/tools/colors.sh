#!/bin/bash
# usage: tools/colors.sh OLD NEW [TICS] : hashes of the colours handed to SDL (DOOMRS_PRESENT_LOG) in -playdemo,
# dummy driver and Xvfb, compared by game tic.
OLD=$1; NEW=$2; N=${3:-400}
pgrep -f "Xvfb :77" >/dev/null || (Xvfb :77 -screen 0 1280x1024x24 >/dev/null 2>&1 &); sleep 1
for d in dummy xvfb; do
 for demo in "freedoom1.wad demo2" "freedoom2.wad demo4"; do
  set -- $demo
  if [ $d = dummy ]; then e=SDL_VIDEODRIVER=dummy; else e=DISPLAY=:77; fi
  for v in old new; do
   b=$OLD; [ $v = new ] && b=$NEW
   env $e DOOMRS_PRESENT_LOG=/tmp/pl_${d}_$v.txt SDL_AUDIODRIVER=dummy $b -iwad ~/spec/iwads/$1 -playdemo $2 -livestats $N >/dev/null 2>&1
  done
  echo "$d $1 $2: old $(wc -l < /tmp/pl_${d}_old.txt) new $(wc -l < /tmp/pl_${d}_new.txt) $(awk 'NR==FNR {h[$1]=$2; next} ($1 in h) {if (h[$1]==$2) same++; else diff++} END {print "same", same+0, "differ", diff+0}' /tmp/pl_${d}_old.txt /tmp/pl_${d}_new.txt)"
 done
done
