#!/bin/sh
# development: run headless with a monitor socket; serial to $LOG (default build/serial.log)
# usage: tools/run.sh [wad] [cmdline]      env: ROM, LOG, SOCK, QEMU_EXTRA
WAD=${1:-$HOME/spec/iwads/freedoom2.wad}
ROM=${ROM:-doom.rom}; LOG=${LOG:-build/serial.log}; SOCK=${SOCK:-build/mon.sock}
rm -f $SOCK
exec qemu-system-x86_64 -bios $ROM -m 512 -display none \
  -fw_cfg name=opt/$(basename $WAD),file=$WAD ${2:+-fw_cfg "name=opt/cmdline,string=$2"} \
  -serial file:$LOG -monitor unix:$SOCK,server,nowait $QEMU_EXTRA
