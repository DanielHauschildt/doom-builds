#!/bin/bash
# Plays with scripted input in an invisible window and takes pictures: play_test.sh <folder> <steps file> [options of the game]
# Steps: "key K", "down K", "up K", "type text", "move dx dy", "press n", "release n", "wait s", "shot name"
o=$1 s=$2; shift 2
D=:$((90 + RANDOM % 400))
Xvfb $D -screen 0 1280x960x24 >/dev/null 2>&1 & X=$!
export DISPLAY=$D SDL_AUDIODRIVER=${SDL_AUDIODRIVER-dummy}; unset WAYLAND_DISPLAY
sleep 1
"$(dirname "$0")/../target/release/doom-rs" "$@" >"$o/out.txt" 2>&1 & G=$!
while read -r c a b; do
  case $c in
    key) xdotool key --delay 60 $a;; down) xdotool keydown $a;; up) xdotool keyup $a;; type) xdotool type --delay 60 "$a${b:+ $b}";;
    move) xdotool mousemove_relative -- $a $b;; press) xdotool mousedown $a;; release) xdotool mouseup $a;;
    wait) sleep $a;; shot) import -window root "$o/$a.png";;
  esac
done <"$s"
sleep 0.5; if kill -0 $G 2>/dev/null; then echo "still running"; kill $G; else wait $G; echo "exit $?"; fi
kill $X; cat "$o/out.txt"
