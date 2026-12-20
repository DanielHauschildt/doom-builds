#!/bin/bash
# Drives the SDL window under Xvfb with xdotool and grabs pictures with ImageMagick's import.
D=:77
OUT=${OUT:-/tmp/q}
B=$(cd $(dirname $0)/../.. && pwd)/target/release/doom-rs
Xvfb $D -screen 0 1400x900x24 >/dev/null 2>&1 &
XP=$!
sleep 1
export DISPLAY=$D SDL_AUDIODRIVER=dummy
mkdir -p $OUT/save
$B -iwad ~/spec/iwads/${IWAD:-freedoom2.wad} -savedir $OUT/save "$@" &
GP=$!
sleep 2
WID=$(xdotool search --name "Top-down Freedoom" | head -1)
xdotool windowactivate $WID 2>/dev/null; xdotool windowfocus $WID
k() { xdotool key --window $WID --delay 60 "$@"; }
down() { xdotool keydown --window $WID "$1"; sleep ${2:-0.5}; xdotool keyup --window $WID "$1"; }
shot() { import -window root $OUT/$1.png; }
