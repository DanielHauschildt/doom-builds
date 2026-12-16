#!/bin/sh
# tests/check.sh <folder with freedoom1.wad and freedoom2.wad>
# Plays every recording without and with pictures, checks the number of lines and pictures, and records and replays a game.
game=$(dirname "$(readlink -f "$0")")/../doom-fortran
iwads=$(readlink -f "$1"); t=$(mktemp -d); cd "$t" || exit 1; bad=0
for r in 1:1:7117 1:2:7089 1:3:6042 1:4:3136 2:1:2664 2:2:5444 2:3:2743 2:4:4662; do
  w=${r%%:*}; n=${r##*:}; d=${r#*:}; d=${d%:*}
  $game -iwad "$iwads/freedoom$w.wad" -playdemo demo$d -nodraw -statehash a
  $game -iwad "$iwads/freedoom$w.wad" -playdemo demo$d -statehash b -videoout v
  pics=$(($(wc -c < v) / 192000))
  if cmp -s a b && [ "$(wc -l < a)" = "$n" ] && [ $pics = $((n - 1)) ]; then echo "freedoom$w demo$d ok"
  else echo "freedoom$w demo$d FAILED"; bad=1; fi
done
$game -iwad "$iwads/freedoom2.wad" -warp 3 -skill 4 -record rec -script "$(dirname "$game")/tests/play.txt" -maxtics 1200 -statehash a
$game -iwad "$iwads/freedoom2.wad" -playdemo rec.lmp -statehash b
if cmp -s a b; then echo "record and replay ok"; else echo "record and replay FAILED"; bad=1; fi
rm -r "$t"; exit $bad
