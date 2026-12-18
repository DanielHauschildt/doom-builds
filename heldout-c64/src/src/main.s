; ---------------------------------------------------------------------------
; main.s -- turn-based DOOM for the C64 (single assembly unit)
; ---------------------------------------------------------------------------
.setcpu "6502"
.include "macros.inc"
.include "defs.inc"
.include "../build/gen_consts.inc"

.segment "LOADADDR"
        .word $0801
.segment "STARTUP"
        .word @next, 10
        .byte $9e, "2061", 0
@next:  .word 0
        jmp start

.segment "CODE"
start:
        sei
        cld
        ldx #$ff
        txs
        lda #$35
        sta $01
        ; clear BSS ($E000-$FFEF) and the low RAM area
        lda #0
        sta $fb
        lda #$e0
        sta $fc
        ldy #0
        tya
@clr:   sta ($fb),y
        iny
        bne @clr
        inc $fc
        ldx $fc
        cpx #$ff
        bne @clr
:       sta $ff00,y
        iny
        cpy #$f0
        bne :-
        ldy #0
:       sta $0200,y
        sta $0300,y
        sta $0400,y
        sta $0500,y
        sta $0600,y
        sta $0700,y
        iny
        bne :-
        ; resident code in high RAM ($F680-$FFEF) from REU $005000
        lda #0
        sta reu_a
        sta reu_a+2
        lda #$50
        sta reu_a+1
        lda #<$F680
        sta reu_c
        lda #>$F680
        sta reu_c+1
        lda #<$0970
        sta reu_n
        lda #>$0970
        sta reu_n+1
        jsr reu_fetch
        lda #$ff
        sta ovl_cur
        jsr sys_init
        jsr init_tables
        jsr mul_init
.ifdef MATHTEST
        jsr math_test
        jsr math_test2
:       jmp :-
.else
        jmp game_main
.endif

; load overlay A (1..) from the REU into $C000-$CFFF
ovl_load:
        cmp ovl_cur
        beq @r
        sta ovl_cur
        asl
        asl
        asl
        asl
        sta reu_a+1
        lda #0
        sta reu_a
        sta reu_a+2
        sta reu_c
        sta reu_n
        lda #$c0
        sta reu_c+1
        lda #$10
        sta reu_n+1
        jsr reu_fetch
@r:     rts
.segment "BSS"
ovl_cur: .res 1
.segment "CODE"

FAST .set 1
.include "vm.s"
.include "reu.s"
.include "math.s"
.include "sys.s"
FAST .set 0
.ifdef MATHTEST
.include "mathtest.s"
.endif
.ifndef MATHTEST
.include "game.s"
.include "display.s"
.endif
.ifndef MATHTEST
.include "setup.s"
.include "maputil.s"
.include "mobj.s"
.include "map.s"
.segment "HICODE"
FAST .set 1
.include "sight.s"
FAST .set 0
.ifdef SIGHTCHECK
.include "sight_ref.s"
.endif
.segment "CODE"
.include "enemy.s"
.include "inter.s"
.include "user.s"
.include "spec.s"
.segment "OVL2"
.include "render.s"
.segment "CODE"
.include "stubs.s"
.endif
.include "../build/gen_data.inc"
.ifndef MATHTEST
.include "../build/gen_actions.inc"
.endif
