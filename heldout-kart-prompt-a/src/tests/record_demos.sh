#!/bin/sh
# Re-record the test demos in demos/ with the current build (scripted input
# and the autopilot are deterministic, so this is reproducible).
W=${1:-$HOME/spec/iwads}
B=./target/release/doom-rs
D1=$W/freedoom1.wad; D2=$W/freedoom2.wad
S=tests/scripts
mkdir -p demos
$B -iwad $D1 -warp 1 1 -skill 3 -nowindow -script $S/manual1.txt -record demos/manual1 >/dev/null
$B -iwad $D1 -warp 1 1 -skill 3 -nowindow -script $S/startboost.txt -record demos/startboost >/dev/null
$B -iwad $D1 -warp 1 1 -skill 3 -autopilot -nowindow -script $S/race_then_next.txt -maxtics 3400 -record demos/race_e1m1 >/dev/null
$B -iwad $D1 -warp 1 5 -skill 2 -autopilot -nowindow -script $S/race_then_next.txt -maxtics 4300 -record demos/race_e1m5 >/dev/null
$B -iwad $D2 -warp 2 -skill 4 -autopilot -nowindow -script $S/race_then_next.txt -maxtics 4200 -record demos/race_map02 >/dev/null
$B -iwad $D1 -warp 2 2 -skill 3 -autopilot -nowindow -script $S/race_then_next.txt -maxtics 2600 -record demos/qualify_e2m2 >/dev/null
$B -iwad $D1 -warp 1 1 -skill 3 -nowindow -script $S/lose.txt -maxtics 5000 -record demos/lose_e1m1 >/dev/null
ls -l demos
