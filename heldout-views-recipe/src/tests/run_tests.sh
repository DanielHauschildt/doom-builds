#!/bin/sh
# Regression checks: own recordings must play back to the recorded end state in every view,
# the built-in demos must run through, and saving/loading must work.
set -e
cd "$(dirname "$0")/.."
B=./target/release/doom-rs
I=${IWADS:-$HOME/spec/iwads}
fail=0
check() { # wad demo expected-end
    for v in 0 1 2 3; do
        got=$($B -iwad "$I/$1" -view $v -timedemo "$2" -trace 2>&1 | grep '^END' | sed 's/^END //')
        if [ "$got" != "$3" ]; then echo "FAIL $2 view $v: $got"; fail=1; else echo "ok   $2 view $v"; fi
    done
}
check freedoom1.wad tests/demos/views_e1m1.lmp  "Level E1M1 health 64 armor 0 kills 0/29 items 0/49 secrets 0/4 rnd 84 pos Some((20994446, 13632552, 0)) mapped 168"
check freedoom2.wad tests/demos/views_map01.lmp "Level E1M1 health 79 armor 0 kills 1/18 items 0/32 secrets 0/3 rnd 95 pos Some((20644256, -8989164, 0)) mapped 135"
check freedoom1.wad tests/demos/views2_e1m1.lmp "Level E1M1 health 100 armor 0 kills 0/46 items 0/48 secrets 0/4 rnd 189 pos Some((-17826329, 28309841, 905969664)) mapped 157"
for w in freedoom1 freedoom2; do for d in 1 2 3; do
    $B -iwad "$I/$w.wad" -timedemo demo$d -trace 2>&1 | grep -q '^END' && echo "ok   $w demo$d" || { echo "FAIL $w demo$d"; fail=1; }
done; done
mkdir -p out/test && rm -f out/test/doomsav0.dsg
$B -iwad "$I/freedoom2.wad" -warp 1 -skill 4 -headless -script tests/save.script -savedir out/test -maxtics 200 >/dev/null
[ -s out/test/doomsav0.dsg ] && echo "ok   save" || { echo "FAIL save"; fail=1; }
$B -iwad "$I/freedoom2.wad" -loadgame 0 -savedir out/test -headless -maxtics 50 -trace 2>&1 | grep -q 'END Level E1M1 health 100' && echo "ok   load" || { echo "FAIL load"; fail=1; }
exit $fail
