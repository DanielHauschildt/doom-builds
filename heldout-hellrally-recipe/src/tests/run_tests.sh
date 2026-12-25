#!/bin/bash
# Records races with the test driver, plays each recording back and compares the game state tic by tic.
# Usage: tests/run_tests.sh [outdir]
BIN=${BIN:-target/release/doom-rs}
OUT=${1:-/tmp/racetests}
rm -rf $OUT
W1=~/spec/iwads/freedoom1.wad
W2=~/spec/iwads/freedoom2.wad
mkdir -p $OUT
pass=0; fail=0
run() { # name wad tics args...
  local name=$1 wad=$2 tics=$3; shift 3
  $BIN -iwad $wad -nodraw -record $OUT/$name -statehash $OUT/$name.rec -tics $tics -stats -summary "$@" > $OUT/$name.log 2>&1
  $BIN -iwad $wad -nodraw -playdemo $OUT/$name -statehash $OUT/$name.play > $OUT/$name.playlog 2>&1
  local n=$(wc -l < $OUT/$name.rec)
  if head -$n $OUT/$name.play | cmp -s - $OUT/$name.rec; then pass=$((pass+1)); r=ok; else fail=$((fail+1)); r=MISMATCH; fi
  echo "$r $name ($n tics) $(grep -h 'done at' $OUT/$name.log | head -2 | cut -c1-90 | tr '\n' ';')"
}
run race-e1m5 $W1 12000 -warp 1 5 -skill 1 -autodrive
run race-e1m2 $W1 12000 -warp 1 2 -skill 1 -autodrive
run race-e1m3 $W1 14000 -warp 1 3 -skill 3 -autodrive -autostart 10
run race-e1m8 $W1 14000 -warp 1 8 -skill 1 -autodrive -autostart 50
run race-map06 $W2 12000 -warp 6 -skill 2 -autodrive
run map06fast $W2 6000 -warp 6 -skill 4 -fast -autodrive
run map01solo $W2 8000 -warp 1 -rivals 0 -autodrive -autostart 12
run map03r3 $W2 8000 -warp 3 -rivals 3 -autodrive
run wrongway-e1m2 $W1 2600 -warp 1 2 -autodrive -script tests/wrongway.txt
run drift-map16 $W2 8000 -warp 16 -autodrive -script tests/drift.txt
run spinfloor-e3m4 $W1 8000 -warp 3 4 -skill 4 -autodrive -script tests/drift.txt
run teleport-map08 $W2 8000 -warp 8 -autodrive -script tests/drift.txt
run shield-e1m6 $W1 8000 -warp 1 6 -autodrive -script tests/drift.txt
run respawn-map26 $W2 6000 -warp 26 -skill 4 -respawn -autodrive
run dm-map01 $W2 3000 -warp 1 -deathmatch -autodrive
run race-map10 $W2 8000 -warp 10 -autodrive
run ultimate-e4m3 $W1 8000 -warp 4 3 -autodrive -script tests/drift.txt
run nomon $W2 3000 -warp 2 -nomonsters -autodrive
echo "passed $pass, failed $fail"
cat $OUT/*.log | grep '^stat' | awk '{n=$NF; $1=""; $NF=""; s[$0]+=n} END {for (k in s) printf "%-40s %d\n", k, s[k]}' | sort > $OUT/coverage.txt
echo "rules reached: $(wc -l < $OUT/coverage.txt)"
