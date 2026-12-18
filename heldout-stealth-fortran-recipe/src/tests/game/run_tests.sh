#!/usr/bin/env bash
# Game flow tests: built-in demos, own recordings (record -> playback must give the same state hash),
# saved games (save -> load -> save again must give the same file and the same hash).
# Usage: tests/game/run_tests.sh   (needs the binary; uses a temporary folder)
set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
T="$(mktemp -d)"
B="$ROOT/doom-fortran -config $T/test.cfg -savedir $T -nowindow"
IW="$HOME/spec/iwads"
S="$ROOT/tests/game"
fail=0
cd "$T"
echo "== built-in demos (Stealth rules: out of sync is expected; must not crash)"
for w in 1 2; do for d in 1 2 3 4; do
  out=$($B -iwad $IW/freedoom$w.wad -timedemo demo$d 2>&1 | grep timed)
  [ -n "$out" ] && echo "freedoom$w demo$d: $out" || { echo "freedoom$w demo$d: FAILED"; fail=1; }
done; done
echo "== recordings"
for w in 1 2; do for sc in walk1 walk2; do for sk in 2 4 5; do
  a=$($B -iwad $IW/freedoom$w.wad -warp 1 1 -skill $sk -record $T/r -script $S/$sc.txt -gametics 1500 -statehash 2>&1 | grep statehash)
  b=$($B -iwad $IW/freedoom$w.wad -timedemo $T/r -statehash 2>&1 | grep statehash)
  c=$($B -iwad $IW/freedoom$w.wad -playdemo $T/r -statehash 2>&1 | grep statehash)
  if [ "$a" == "$b" ] && [ "$a" == "$c" ] && [ -n "$a" ]; then echo "freedoom$w $sc skill $sk: ok ($a)"; else echo "freedoom$w $sc skill $sk: MISMATCH: $a / $b / $c"; fail=1; fi
done; done; done
echo "== saved games"
for w in 1 2; do for t in 300 900; do
  rm -f doomsav*.dsg
  a=$($B -iwad $IW/freedoom$w.wad -warp 1 1 -skill 3 -script $S/walk1.txt -savetic $t:0 -savehash -gametics $((t+2)) | grep saved | awk '{print $NF}')
  b=$($B -iwad $IW/freedoom$w.wad -loadgame 0 -resave 1 -savehash -gametics 2 | grep loaded | awk '{print $NF}')
  if [ "$a" == "$b" ] && cmp -s doomsav0.dsg doomsav1.dsg; then echo "freedoom$w save at $t: ok ($a)"; else echo "freedoom$w save at $t: MISMATCH $a $b"; fail=1; fi
  h1=$($B -iwad $IW/freedoom$w.wad -loadgame 0 -gametics 500 -statehash | grep statehash)
  h2=$($B -iwad $IW/freedoom$w.wad -loadgame 0 -gametics 500 -statehash | grep statehash)
  [ "$h1" == "$h2" ] || { echo "load not deterministic"; fail=1; }
done; done
rm -rf "$T"
[ $fail == 0 ] && echo "ALL OK" || echo "SOME TESTS FAILED"
exit $fail
