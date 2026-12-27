#!/bin/bash
# usage: tools/bench.sh ROUNDS TICS OUT BIN... ; scenes x drivers, binaries taking turns
R=$1; N=$2; OUT=$3; shift 3
BINS=("$@")
pgrep -f "Xvfb :77" >/dev/null || (Xvfb :77 -screen 0 1280x1024x24 >/dev/null 2>&1 &); sleep 1
SCENES=("freedoom2.wad|-warp 1" "freedoom1.wad|-playdemo demo2" "freedoom2.wad|-playdemo demo4")
for r in $(seq 1 $R); do
 for drv in ${DRIVERS:-dummy xvfb}; do
  for scene in "${SCENES[@]}"; do
   wad=${scene%%|*}; args=${scene#*|}
   for b in "${BINS[@]}"; do
    if [ $drv = dummy ]; then e="SDL_VIDEODRIVER=dummy"; else e="DISPLAY=:77"; fi
    res=$(env $e SDL_AUDIODRIVER=dummy $b -iwad ~/spec/iwads/$wad $args -livestats $N 2>/dev/null | tr '\n' '|')
    echo "$r|$drv|$wad $args|$(basename $b)|$res" >> $OUT
   done
  done
 done
done
