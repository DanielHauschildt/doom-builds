#!/bin/sh
# Kart rule regression test: records demos (computer-driven and scripted),
# plays every one back to check the simulation is deterministic, checks a
# savegame reproduces the race, and checks every kart rule fired at least once.
# usage: tests/rules.sh [iwad-dir]
set -e
IW=${1:-$HOME/spec/iwads}
BIN=./target/release/doom-rs
OUT=out/rules
mkdir -p $OUT
: > $OUT/stats.txt
fail=0
run() { # name iwad args...
    name=$1; iwad=$2; shift 2
    $BIN -iwad $IW/$iwad "$@" -record $OUT/$name -headless > $OUT/$name.rec.txt 2>&1
    rec=$(grep -o 'checksum [0-9a-f]*' $OUT/$name.rec.txt | tail -1)
    $BIN -iwad $IW/$iwad -timedemo $OUT/$name.lmp -headless > $OUT/$name.play.txt 2>&1
    play=$(grep -o 'checksum [0-9a-f]*' $OUT/$name.play.txt | tail -1)
    if [ "$rec" = "$play" ] && [ -n "$rec" ]; then r=ok; else r=MISMATCH; fail=1; fi
    echo "$name: record $rec / playback $play: $r ($(grep -o 'timed.*' $OUT/$name.play.txt))"
    grep '^stats' $OUT/$name.rec.txt | tr ' ' '\n' | grep '=' >> $OUT/stats.txt || true
    grep '^player' $OUT/$name.rec.txt || true
}
run auto_e1m1 freedoom1.wad -warp 1 1 -autoplay
run auto_e1m3 freedoom1.wad -warp 1 3 -autoplay
run auto_e2m4 freedoom1.wad -warp 2 4 -autoplay
run auto_e4m1 freedoom1.wad -warp 4 1 -autoplay -skill 5
run auto_map01 freedoom2.wad -warp 1 -autoplay
run auto_map07 freedoom2.wad -warp 7 -autoplay -skill 1
run auto_map10 freedoom2.wad -warp 10 -autoplay
run auto_map12 freedoom2.wad -warp 12 -autoplay
run wrongway freedoom1.wad -warp 1 1 -script tests/wrongway.script -maxtics 4000
# tier-2 drift: let the computer drive, then hold a long drift at varying
# moments until one fits a wide enough corner; record that run as a demo
found=
for map in 12 3 1 10; do
    for T in $(seq 250 50 1000); do
        printf "120 auto on\n$T auto off\n$T down up\n$T down shift\n$((T+1)) down left\n$((T+10)) up left\n$((T+56)) up shift\n$((T+60)) auto on\n$((T+60)) up up\n" > $OUT/drift2.script
        if $BIN -iwad $IW/freedoom2.wad -warp $map -headless -script $OUT/drift2.script -maxtics $((T+100)) 2>&1 | grep -q 'player.drift_boost2='; then found="$map"; break 2; fi
    done
done
echo "tier-2 drift found on MAP$found at tic $T"
run drift2 freedoom2.wad -warp ${found:-12} -script $OUT/drift2.script -maxtics 1500
# savegame: save mid-race, load in a fresh run, compare checksums later on
printf "120 auto on\n1000 save 7\n1000 sum\n1400 sum\n1401 quit\n" > $OUT/a.script
printf "5 load 7\n5 auto on\n5 sum\n405 sum\n406 quit\n" > $OUT/b.script
a=$($BIN -iwad $IW/freedoom1.wad -warp 1 3 -headless -script $OUT/a.script | grep '^sum' | awk '{print $6, $8}' | tr '\n' ' ')
b=$($BIN -iwad $IW/freedoom1.wad -headless -script $OUT/b.script | grep '^sum' | awk '{print $6, $8}' | tr '\n' ' ')
if [ "$a" = "$b" ]; then echo "savegame: $a: ok"; else echo "savegame: $a vs $b: MISMATCH"; fail=1; fi
rm -f kartsav7.dsg
# every rule must have fired
for rule in rocket_start stall drift drift_boost1 drift_boost2 pack_pickup fire_rocket fire_rocket_back rocket_hit fire_plasma plasma_hit drop_slick throw_slick slick_hit use_turbo barrel_explode kart_bump wall_hit lift teleport wrong_way off_course rescue lap finish player.stall player.rocket_start player.drift_boost2 player.wrong_way player.rescue player.finish; do
    n=$(grep "^$rule=" $OUT/stats.txt | cut -d= -f2 | paste -sd+ | bc 2>/dev/null || echo 0)
    [ -z "$n" ] && n=0
    if [ "$n" -gt 0 ]; then echo "rule $rule: $n"; else echo "rule $rule: NEVER FIRED"; fail=1; fi
done
[ $fail = 0 ] && echo "ALL OK" || { echo "FAILURES"; exit 1; }
