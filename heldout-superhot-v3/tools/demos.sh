#!/bin/sh
# Plays the 8 IWAD demos headless: demos.sh <binary> <iwad dir> <out dir>
mkdir -p "$3"
for w in 1 2; do for d in 1 2 3 4; do
  "$1" -iwad "$2/freedoom$w.wad" -playdemo demo$d -nodraw -statehash "$3/f$w-$d.txt" -statedump 999999 || echo "f$w demo$d FAILED"
  echo "f$w demo$d: $(wc -l < "$3/f$w-$d.txt") lines, $(cut -d' ' -f2 "$3/f$w-$d.txt" | uniq -c | tr -s ' \n' ' ') | $(tail -1 "$3/f$w-$d.txt")"
done; done
