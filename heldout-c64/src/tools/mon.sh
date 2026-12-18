#!/bin/sh
# start VICE with the remote monitor; then feed monitor commands from stdin (one per line, 'sleep N' allowed)
cd "$(dirname "$0")/.."
ROMS=/opt/c64-open-roms
PORT=${PORT:-6510}
xvfb-run -a x64sc -default -silent -kernal $ROMS/kernal_generic.rom -basic $ROMS/basic_generic.rom \
  -chargen $ROMS/chargen_openroms.rom -reu -reusize 16384 -reuimage build/doom.reu \
  -autostartprgmode 1 -autostart build/doom.prg -warp -sounddev dummy \
  -remotemonitor -remotemonitoraddress ip4://127.0.0.1:$PORT $VICEARGS > build/vice.log 2>&1 &
VP=$!
sleep 2
{ while read -r l; do case "$l" in sleep*) $l;; *) echo "$l";; esac; done; sleep 1; } | nc -q 2 127.0.0.1 $PORT
kill $VP 2>/dev/null; sleep 0.5; pkill -P $VP 2>/dev/null; pkill -f "remotemonitoraddress ip4://127.0.0.1:$PORT" 2>/dev/null
