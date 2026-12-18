#!/bin/sh
# development: run and take screenshots at given seconds: tools/shots.sh "5 10 20" [cmdline] [wad]
tools/run.sh "${3:-$HOME/spec/iwads/freedoom2.wad}" "$2" & sleep 1
prev=0
for t in $1; do sleep $((t-prev)); prev=$t; python3 tools/mon.py "screendump build/s$t.ppm" >/dev/null; python3 tools/ppm2png.py build/s$t.ppm build/s$t.png half; done
python3 tools/mon.py quit >/dev/null
