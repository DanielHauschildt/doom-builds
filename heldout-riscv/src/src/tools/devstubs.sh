#!/bin/sh
# Development helper (not part of the game): links with stubs for every
# symbol that no module defines yet. Each stub prints its name and stops.
cd "$(dirname "$0")/.."
OBJS=$(ls build/*.o | grep -v build/stubs.o)
riscv64-unknown-elf-ld -T link.ld -o build/doom.elf $OBJS 2>&1 | sed -n "s/.*undefined reference to \`\(.*\)'/\1/p" | sort -u > build/undef.txt
{
  echo '.include "defs.inc"'
  echo '.section .text'
  while read s; do
    echo ".globl $s"
    echo "$s:"
    echo "  la a0, 1f"
    echo "  call I_Error"
    echo "  .pushsection .rodata"
    echo "1: .asciz \"stub called: $s\""
    echo "  .popsection"
  done < build/undef.txt
} > build/stubs.s
riscv64-unknown-elf-as -march=rv64gc -mabi=lp64 -I . -I build -o build/stubs.o build/stubs.s
riscv64-unknown-elf-ld -T link.ld -o build/doom.elf $OBJS build/stubs.o && echo "linked with $(wc -l < build/undef.txt) stubs"
