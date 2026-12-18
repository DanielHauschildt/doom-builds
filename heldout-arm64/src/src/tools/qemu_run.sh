#!/bin/bash
# Headless test run: tools/qemu_run.sh <kernel> <outdir> <seconds> [monitor commands file]
# The commands file has lines "SLEEP <s>" or a QEMU monitor command (sendkey x, screendump f.ppm ...).
K=$1; OUT=$2; SECS=$3; CMDS=$4
mkdir -p "$OUT"
SOCK=$OUT/mon.sock; rm -f "$SOCK"
timeout $((SECS+5)) qemu-system-aarch64 -M virt -cpu cortex-a72 -m 256M -kernel "$K" \
  -global virtio-mmio.force-legacy=false -device ramfb -device virtio-keyboard-device \
  -display none -serial file:$OUT/serial.txt -monitor unix:$SOCK,server,nowait $QEMU_EXTRA &
QPID=$!
for i in $(seq 50); do [ -S "$SOCK" ] && break; sleep 0.1; done
send() { python3 -c "
import socket,sys,time
s=socket.socket(socket.AF_UNIX); s.connect('$SOCK'); time.sleep(0.05); s.recv(65536)
s.send((sys.argv[1]+'\n').encode()); time.sleep(0.2); s.close()" "$1"; }
START=$(date +%s.%N)
if [ -n "$CMDS" ]; then
  while read -r line; do
    case "$line" in
      SLEEP*) sleep ${line#SLEEP };;
      "") ;;
      *) send "$line";;
    esac
  done < "$CMDS"
fi
NOW=$(date +%s.%N); REM=$(python3 -c "print(max(0,$SECS-($NOW-$START)))")
sleep $REM
send "quit" 2>/dev/null
wait $QPID 2>/dev/null
cat $OUT/serial.txt | tail -40
