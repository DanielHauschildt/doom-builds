#!/bin/sh
# run headless; monitor on /tmp/qmon.sock; serial to /tmp/serial.txt
cd ~/work/riscv/src
rm -f /tmp/qmon.sock
timeout ${T:-20} qemu-system-riscv64 -M virt -m 512M -bios none -kernel build/doom.elf \
 -global virtio-mmio.force-legacy=false -device ramfb -device virtio-keyboard-device \
 -display none -serial file:/tmp/serial.txt -monitor unix:/tmp/qmon.sock,server,nowait "$@" &
sleep 0.5
