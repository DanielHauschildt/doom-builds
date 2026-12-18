#!/bin/sh
# tools/dbg.sh MONCMDFILE [stdin commands...]  -- VICE with native monitor on a pty; feed stdin
cd "$(dirname "$0")/.."
ROMS=/opt/c64-open-roms
MC=$1
script -qfc "xvfb-run -a x64sc -default -silent -nativemonitor -kernal $ROMS/kernal_generic.rom -basic $ROMS/basic_generic.rom -chargen $ROMS/chargen_openroms.rom -reu -reusize 16384 -reuimage build/doom.reu -autostartprgmode 1 -autostart build/doom.prg -warp -moncommands $MC -sounddev dummy $VICEARGS" /dev/null
