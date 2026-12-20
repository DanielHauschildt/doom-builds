#!/bin/bash
source $(dirname $0)/window_test.sh -warp 1 -skill 3
sleep 2; shot w01
down d 1.5; down w 1.0; shot w02
xdotool mousemove_relative --sync 150 40; sleep 0.3; shot w03
xdotool mousedown 1; sleep 0.4; xdotool mouseup 1; sleep 0.3; shot w04
k equal; sleep 0.3; shot w05
k minus minus; sleep 0.3; shot w06
k Tab; sleep 0.3; shot w07; k Tab
k Escape; sleep 0.5; shot w08
k Down Return; sleep 0.5; shot w09
k Escape; sleep 0.5
k F2; sleep 0.5; k Return; sleep 0.3; xdotool type --delay 80 "test1"; sleep 0.2; shot w10; k Return; sleep 0.7; shot w11
down a 1.0
k F3; sleep 0.5; shot w12; k Return; sleep 1; shot w13
k Pause; sleep 0.3; shot w14; k Pause
k F10; sleep 0.5; shot w15; k y; sleep 3
kill $GP 2>/dev/null && echo "game still running"; kill $XP
ls $OUT/save
