; math self test: prints results of a table of operations
.segment "RODATA"
mt_tab: ; op, a, b   (op 0 fixmul, 1 fixdiv, 2 pointtoangle, 3 idiv, 4 aprox)
        .byte 0
        .dword $00018000, $00028000
        .byte 0
        .dword $FFFFFFFF, $00000001
        .byte 0
        .dword $12345678, $9ABCDEF0
        .byte 1
        .dword $00030000, $00020000
        .byte 1
        .dword $80000000, $00010000
        .byte 1
        .dword $FFF00000, $00000003
        .byte 1
        .dword $00010000, 0
        .byte 1
        .dword $80000000, $00000005
        .byte 2
        .dword $00010000, $00010000
        .byte 2
        .dword $FF000000, $00123456
        .byte 2
        .dword $00000000, $01000000
        .byte 2
        .dword $FEDCBA98, $F0000000
        .byte 3
        .dword $FFFFFFF9, $00000002
        .byte 4
        .dword $FFF00000, $00300000
        .byte $ff
.segment "BSS"
mt_i: .res 2
mt_a: .res 4
mt_b: .res 8
.segment "CODE"
math_test:
        lda #<mt_tab
        sta mt_i
        lda #>mt_tab
        sta mt_i+1
        ldx #0
        ldy #0
        jsr gotoxy
@lp:    ldy #0
        lda mt_i
        sta strp
        lda mt_i+1
        sta strp+1
        lda (strp),y
        cmp #$ff
        bne :+
        rts
:       pha
        ldy #1
        ldx #0
@c:     lda (strp),y
        sta mt_a,x
        iny
        inx
        cpx #8
        bne @c
        clc
        lda mt_i
        adc #9
        sta mt_i
        bcc :+
        inc mt_i+1
:       MOV32 ma, mt_a
        MOV32 mb, mt_b
        pla
        cmp #0
        bne :+
        jsr fixmul
        jmp @pr
:       cmp #1
        bne :+
        jsr fixdiv
        jmp @pr
:       cmp #2
        bne :+
        MOV32 ang_x, mt_a
        MOV32 ang_y, mt_b
        jsr point_to_angle
        MOV32 mr, ang_r
        jmp @pr
:       cmp #3
        bne :+
        jsr idiv32
        jmp @pr
:       jsr aprox_dist
@pr:    ldx #mr
        jsr puthex32
        lda #' '
        jsr putc
        jmp @lp

; ---- random vectors (tools/gen_mtest.py): count failures --------------------
.segment "RODATA"
.include "../build/mtest.inc"
.segment "BSS"
mv_p: .res 2
mv_n: .res 2
mv_f: .res 2
mv_e: .res 4
mv_op: .res 1
.segment "CODE"
math_test2:
        ldx #12
        ldy #0
        jsr gotoxy
        lda #<mt_vec
        sta mv_p
        lda #>mt_vec
        sta mv_p+1
        lda #0
        sta mv_n
        sta mv_n+1
        sta mv_f
        sta mv_f+1
@lp:    lda mv_p
        sta strp
        lda mv_p+1
        sta strp+1
        ldy #0
        lda (strp),y
        cmp #$ff
        bne :+
        jmp @end
:       sta mv_op
        ldx #0
        iny
:       lda (strp),y
        sta mt_a,x
        iny
        inx
        cpx #12
        bne :-
        clc
        lda mv_p
        adc #13
        sta mv_p
        bcc :+
        inc mv_p+1
:       MOV32 ma, mt_a
        MOV32 mb, mt_b
        lda mv_op
        bne :+
        jsr fixmul
        jmp @cmp
:       cmp #1
        bne :+
        jsr fixdiv
        jmp @cmp
:       cmp #2
        bne :+
        MOV32 ang_x, mt_a
        MOV32 ang_y, mt_b
        jsr point_to_angle
        MOV32 mr, ang_r
        jmp @cmp
:       cmp #3
        bne :+
        jsr idiv32
        jmp @cmp
:       cmp #5
        bne :+
        jsr udiv32
        jmp @cmp
:       cmp #7
        bne :+
        jsr smul16
        jmp @cmp
:       jsr imul32
@cmp:   ldx #3
:       lda mr,x
        cmp mt_a+8,x
        bne @bad
        dex
        bpl :-
        jmp @ok
@bad:   lda mv_f
        cmp #6
        bcs @cnt
        ; print index, op, result
        lda mv_n+1
        jsr puthex
        lda mv_n
        jsr puthex
        lda #' '
        jsr putc
        lda mv_op
        jsr puthex
        lda #' '
        jsr putc
        ldx #mr
        jsr puthex32
        lda #' '
        jsr putc
@cnt:   INC16 mv_f
@ok:    INC16 mv_n
        jmp @lp
@end:   ldx #22
        ldy #0
        jsr gotoxy
        jsr print
        .byte "VECTORS ", 0
        lda mv_n+1
        jsr puthex
        lda mv_n
        jsr puthex
        jsr print
        .byte " FAILED ", 0
        lda mv_f+1
        jsr puthex
        lda mv_f
        jsr puthex
        rts
