#!/bin/sh
# headless run: tools/run.sh CYCLES SHOT.png [keybuf] [extra x64sc args]
cd "$(dirname "$0")/.."
CYC=$1; SHOT=$2; shift 2
ROMS=/opt/c64-open-roms
timeout 600 xvfb-run -a x64sc -default -silent -kernal $ROMS/kernal_generic.rom -basic $ROMS/basic_generic.rom \
  -chargen $ROMS/chargen_openroms.rom -reu -reusize 16384 -reuimage build/doom.reu \
  -autostartprgmode 1 -autostart build/doom.prg -warp -limitcycles $CYC -exitscreenshot "$SHOT" \
  -sounddev dummy "$@" > build/vice.log 2>&1
echo "exit $?"
