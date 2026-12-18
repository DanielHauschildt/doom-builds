#!/bin/sh
# Real-keyboard test on a virtual X display: starts the REPORT command (plus -warp),
# then runs the xdotool steps given as arguments: "key K" "down K" "up K" "sleep S" "shot FILE"
cd "$(dirname "$0")/.."
xvfb-run -a -s "-screen 0 1024x768x24" sh -c '
x64sc -default -kernal /opt/c64-open-roms/kernal_generic.rom -basic /opt/c64-open-roms/basic_generic.rom \
  -chargen /opt/c64-open-roms/chargen_openroms.rom -reu -reusize 16384 -reuimage build/doom.reu \
  -autostartprgmode 1 -autostart build/doom.prg -warp -sounddev dummy > build/xrun.log 2>&1 &
sleep 6
W=$(xdotool search --name "VICE" | head -1)
xdotool windowactivate --sync $W 2>/dev/null; xdotool windowfocus $W 2>/dev/null
for a in "$@"; do
  set -- $a
  case $1 in
    key) xdotool key --window $W $2;;
    down) xdotool keydown --window $W $2;;
    up) xdotool keyup --window $W $2;;
    sleep) sleep $2;;
    shot) import -window root $2;;
  esac
done
pkill x64sc' sh "$@"
