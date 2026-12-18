; main.asm -- the payload: one translation unit with every module.
bits 64
default abs
%include "defs.inc"
org PAYLOAD_BASE
[map symbols build/doom.map]
section .text
section .data align=16
section .bss align=16 nobits
section .text
payload_entry:
        jmp     I_Start               ; platform.asm
section .bss
bss_start:
section .text
%include "tables.inc"
%include "modules.inc"
%include "stubs.inc"
section .bss
alignb 16
bss_end:
