#!/bin/sh
# Runs the headless checks of the time-loop rules. Usage: tests/run_checks.sh [freedoom1.wad]
set -e
cd "$(dirname "$0")/.."
WAD=${1:-$HOME/spec/iwads/freedoom1.wad}
BIN=./target/release/doom-rs
S=tests/scripts
mkdir -p out
fail=0
check() { if echo "$2" | grep -q -- "$3"; then echo "PASS $1"; else echo "FAIL $1 (expected: $3)"; fail=1; fi; }

o=$($BIN -iwad $WAD -nodraw -warp 1 1 -script $S/variant_rules.txt)
check "new loop at L, ghost 1 in game"  "$o" "tic 2101 lt 1 Level E1M1 loop 2 total 2100 L 2100 ingame \[true, true, false, false\]"
check "no damage between players"       "$(echo "$o" | grep -A1 '^tic 2111')" "p0 Live hp 100 .*" 
check "ghost not hurt"                  "$(echo "$o" | grep -A1 '^tic 2111' | tail -1)" "ghost 1 Live hp 100"
check "ghost exit does nothing"         "$(echo "$o" | grep '^tic 2113')" "Level E1M1 loop 2"
check "ghost secret stays"              "$o" "sector 52 special 9$"
check "ghost secret not counted"        "$(echo "$o" | grep -A1 '^tic 2125')" "s 0/4"
check "ghost kill credits player 0"     "$o" "player 0 kills 0 -> 1, player 1 kills 0"
check "death drops loop"                "$o" "tic 2162 lt 1 Level E1M1 loop 3 total 2161 L 2100 ingame \[true, true, false, false\]"
check "intermission total time"         "$o" "stime 2200 .* in \[true, false, false, false\]"

o=$($BIN -iwad $WAD -nodraw -warp 1 1 -script $S/ghost_items.txt)
check "ghost takes item effect, item stays with mark" "$o" "item mobj 187 type 45 at (-160,352) marks 1"
check "ghost gets item only once"       "$(echo "$o" | grep -A1 '^tic 2111' | tail -1)" "hp 101"
check "player 0 still gets the item"    "$o" "tic 2113 .*hp 101 .* i 1/49"

printf "0 sounds 1\n2101 quit\n" > out/s.txt
o=$($BIN -iwad $WAD -nodraw -warp 1 1 -script out/s.txt | grep DSSWTCHN | awk '{print $5}' | tr '\n' ' ')
check "warning beeps" "$o" "1925 1960 1995 2030 2065"

rm -f out/tlrec.lmp
$BIN -iwad $WAD -nodraw -warp 1 1 -record out/tlrec -script $S/rec.txt > out/rec.out
$BIN -iwad $WAD -nodraw -playdemo out/tlrec -script $S/rec_play.txt > out/play.out
if cmp -s out/rec.out out/play.out; then echo "PASS recording plays back identically over 3 loops"; else echo "FAIL recording playback"; fail=1; fi
check "recording header has only player 0" "$(head -c 13 out/tlrec.lmp | od -An -tu1 | tr -s ' ')" "1 0 0 0$"

rm -f out/doomsav5.dsg out/doomsav6.dsg
o=$($BIN -iwad $WAD -nodraw -warp 1 1 -savedir out -script $S/saveload.txt)
check "save in loop 2 has a ghost" "$o" "loop 2 .*ingame \[true, true, false, false\]"
# the descriptions differ (24 bytes at the start); the rest must be identical
if cmp -s -i 24 out/doomsav5.dsg out/doomsav6.dsg; then echo "PASS save -> load -> save gives the same file ($(stat -c %s out/doomsav5.dsg) bytes)"; else echo "FAIL save/load round trip"; fail=1; fi
a=$($BIN -iwad $WAD -nodraw -warp 1 1 -savedir out -script $S/saveload_cont.txt)
b=$($BIN -iwad $WAD -nodraw -warp 1 1 -savedir out -script $S/saveload_ref.txt)
if [ "$a" = "$b" ]; then echo "PASS game after loading in loop 2 continues exactly as without loading (into loop 3)"; else echo "FAIL load continuation"; echo "$a"; echo "$b"; fail=1; fi
printf "0 info\n1 quit\n" > out/i.txt
o=$($BIN -iwad $WAD -nodraw -warp 1 1 -script out/i.txt)
check "DEHACKED: super shotgun flash 4 tics" "$o" "state 47 .*tics: 4"
check "DEHACKED: zombieman fire bright" "$o" "state 185 .*frame: 32773"
check "DEHACKED: idclip" "$o" "cheat idclip \"idclip\""
exit $fail
