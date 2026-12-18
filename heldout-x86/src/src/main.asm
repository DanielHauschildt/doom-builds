%ifdef mapfile
[map all mapfile]
%endif
; ===========================================================================
; main.asm - the whole kernel is one NASM translation unit (flat binary
; loaded at 1 MB by the boot loader, entered in 32-bit protected mode).
; ===========================================================================
bits 32
%include "inc/macros.inc"
%include "gen/info_consts.inc"
%include "inc/consts.inc"
%include "inc/structs.inc"

section .text vstart=0x100000
section .data follows=.text vfollows=.text align=16 valign=16
section .bss follows=.data nobits

section .text
    jmp kernel_entry

%include "core/platform.asm"
%include "core/lib.asm"
%include "core/zone.asm"
%include "core/wad.asm"
%include "core/video.asm"

%include "game/module.inc"
%include "play/module.inc"
%include "combat/module.inc"
%include "specials/module.inc"
%include "render/module.inc"
%include "ui/module.inc"
%include "status/module.inc"

section .data
%include "gen/info.inc"

section .text
; stubs for everything not implemented yet (must come last)
%include "stubs/game.inc"
%include "stubs/play.inc"
%include "stubs/combat.inc"
%include "stubs/specials.inc"
%include "stubs/render.inc"
%include "stubs/ui.inc"
%include "stubs/status.inc"
%include "stubs/core.inc"
%include "gen/action_stubs.inc"

section .bss
alignb 16
__bss_end: resd 1
