#!/bin/bash
# Makes recordings with the test pilot on generated maps, plays them back and compares the final game state.
# Usage: tests/horde_tests.sh   (from the project folder, after cargo build --release)
BIN=${BIN:-./target/release/doom-rs}
FD1=${FD1:-$HOME/spec/iwads/freedoom1.wad}
FD2=${FD2:-$HOME/spec/iwads/freedoom2.wad}
OUT=tests/out; mkdir -p $OUT tests/wads tests/demos
python3 tools/mkmap.py tests/wads/horde2.wad MAP01=walk,MAP02=switch,MAP03=secret,MAP04=start,MAP05=sector11,MAP30=brain
python3 tools/mkmap.py tests/wads/horde1.wad E1M1=walk,E1M2=secret,E2M8=boss
fail=0
run() { # name iwad wad tics args...
  local name=$1 iwad=$2 wad=$3 tics=$4; shift 4
  (cd tests/demos && HORDE_DEBUG=1 ../../$BIN -iwad $iwad -file ../wads/$wad -bot -record $name -maxtics $tics "$@" -savedir ../out > ../out/$name.rec.log 2>&1)
  (cd tests/demos && HORDE_DEBUG=1 ../../$BIN -iwad $iwad -file ../wads/$wad -timedemo $name -nodraw -savedir ../out > ../out/$name.play.log 2>&1)
  local a=$(grep '^\[state\]' $OUT/$name.rec.log) b=$(grep '^\[state\]' $OUT/$name.play.log)
  if [ "$a" == "$b" ] && [ -n "$a" ]; then r=SAME; else r=DIFFERENT; fail=1; fi
  echo "== $name: playback $r"
  echo "   ${a#\[state\] }"
  grep -E "msg|completed" $OUT/$name.rec.log | sed -E 's/^\[[a-z]+\] /   /' | grep -v "wave [0-9] of 6" | head -${LINES_SHOWN:-12}
}
run d2walk $FD2 horde2.wad 9000 -warp 1 -skill 1
run d2switch $FD2 horde2.wad 9000 -warp 2 -skill 1
run d2secret $FD2 horde2.wad 9000 -warp 3 -skill 1
run d2start $FD2 horde2.wad 9000 -warp 4 -skill 1
run d2sector11 $FD2 horde2.wad 3000 -warp 5 -skill 1
run d2brain $FD2 horde2.wad 1500 -warp 30 -skill 3
run d2hard $FD2 horde2.wad 6000 -warp 1 -skill 4
run d2night $FD2 horde2.wad 6000 -warp 1 -skill 5
run d1walk $FD1 horde1.wad 9000 -warp 1 1 -skill 2
run d1boss $FD1 horde1.wad 2000 -warp 2 8 -skill 1
# saved game in the middle of the horde: save, load, save again -> same bytes
rm -f $OUT/doomsav0.dsg
run d2save $FD2 horde2.wad 1700 -warp 1 -skill 1 -botsave 1500
HORDE_SAVECHECK=$OUT/reload.dsg $BIN -iwad $FD2 -file tests/wads/horde2.wad -loadgame 0 -savedir $OUT -maxtics 1 -nodraw > /dev/null 2>&1
if cmp -s $OUT/doomsav0.dsg $OUT/reload.dsg; then echo "== save/load round trip: SAME ($(stat -c %s $OUT/doomsav0.dsg) bytes)"; else echo "== save/load round trip: DIFFERENT"; fail=1; fi
exit $fail
