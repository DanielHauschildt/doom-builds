#!/bin/bash
# usage: tools/keytest.sh BIN PRESS_MS [REPEATS] : real key presses (xdotool) in an Xvfb window while recording;
# prints for each press in how many tics of the recording the forward key was held.
BIN=$1; P=$2; R=${3:-8}
pgrep -f "Xvfb :77" >/dev/null || (Xvfb :77 -screen 0 1280x1024x24 >/dev/null 2>&1 &); sleep 1
export DISPLAY=:77
for i in $(seq 1 $R); do
  rm -f /tmp/kt.lmp
  SDL_AUDIODRIVER=dummy $BIN -iwad ~/spec/iwads/freedoom2.wad -warp 1 -record /tmp/kt -livestats 175 >/dev/null 2>&1 &
  pid=$!
  sleep 2.5
  W=$(xdotool search --name Ironhell | head -1); xdotool windowfocus --sync $W 2>/dev/null
  xdotool keydown Up sleep $(echo "$P/1000" | bc -l) keyup Up
  wait $pid
  python3 -c "
d=open('/tmp/kt.lmp','rb').read()[13:]
n=sum(1 for i in range(0,len(d)-3,4) if d[i]!=0 and d[i]!=0x80)
print(n, end=' ')"
done; echo
