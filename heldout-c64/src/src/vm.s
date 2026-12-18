; ---------------------------------------------------------------------------
; vm.s -- compact 32-bit operations: "jsr x_op" followed by inline operand
; addresses.  X and Y are preserved; flags as documented per macro.
; ---------------------------------------------------------------------------
.segment "ZEROPAGE"
vm_ip:  .res 2
vm_p1:  .res 2
vm_p2:  .res 2
vm_p3:  .res 2
vm_x:   .res 1
vm_y:   .res 1
vm_res: .res 1
.segment "CODE"

; prologue: take the inline address, save X/Y
.macro VMIN
        stx vm_x
        sty vm_y
        pla
        sta vm_ip
        pla
        sta vm_ip+1
.endmacro
; epilogue: skip n operand bytes, restore X/Y and continue after the operands
.macro VMOUT n
        lda vm_ip
        clc
        adc #(n)+1
        sta vm_ip
        bcc *+4
        inc vm_ip+1
        ldx vm_x
        ldy vm_y
        jmp (vm_ip)
.endmacro
; with flags from vm_res
.macro VMOUTF n
        lda vm_ip
        clc
        adc #(n)+1
        sta vm_ip
        bcc *+4
        inc vm_ip+1
        ldx vm_x
        ldy vm_y
        lda vm_res
        jmp (vm_ip)
.endmacro

.macro VMOUTC n
        lda vm_ip
        clc
        adc #(n)+1
        sta vm_ip
        bcc *+4
        inc vm_ip+1
        ldx vm_x
        ldy vm_y
        lda vm_res
        lsr
        jmp (vm_ip)
.endmacro

; load operand pointers
vm_get1:
        ldy #1
        lda (vm_ip),y
        sta vm_p1
        iny
        lda (vm_ip),y
        sta vm_p1+1
        rts
vm_get2:
        jsr vm_get1
        iny
        lda (vm_ip),y
        sta vm_p2
        iny
        lda (vm_ip),y
        sta vm_p2+1
        rts
vm_get3:
        jsr vm_get2
        iny
        lda (vm_ip),y
        sta vm_p3
        iny
        lda (vm_ip),y
        sta vm_p3+1
        rts

x_mov32:
        VMIN
        jsr vm_get2
        ldy #3
:       lda (vm_p2),y
        sta (vm_p1),y
        dey
        bpl :-
        VMOUT 4
x_mov16:
        VMIN
        jsr vm_get2
        ldy #1
        lda (vm_p2),y
        sta (vm_p1),y
        dey
        lda (vm_p2),y
        sta (vm_p1),y
        VMOUT 4
x_ldi32:
        VMIN
        jsr vm_get1
        lda vm_ip
        clc
        adc #3
        sta vm_p2
        lda vm_ip+1
        adc #0
        sta vm_p2+1
        ldy #3
:       lda (vm_p2),y
        sta (vm_p1),y
        dey
        bpl :-
        VMOUT 6
x_ldi16:
        VMIN
        jsr vm_get1
        ldy #3
        lda (vm_ip),y
        ldy #0
        sta (vm_p1),y
        ldy #4
        lda (vm_ip),y
        ldy #1
        sta (vm_p1),y
        VMOUT 4
x_clr32:
        VMIN
        jsr vm_get1
        lda #0
        ldy #3
:       sta (vm_p1),y
        dey
        bpl :-
        VMOUT 2
x_clr16:
        VMIN
        jsr vm_get1
        lda #0
        tay
        sta (vm_p1),y
        iny
        sta (vm_p1),y
        VMOUT 2
x_add32:
        VMIN
        jsr vm_get3
        clc
        ldy #0
        ldx #4
:       lda (vm_p2),y
        adc (vm_p3),y
        sta (vm_p1),y
        iny
        dex
        bne :-
        VMOUT 6
x_sub32:
        VMIN
        jsr vm_get3
        sec
        ldy #0
        ldx #4
:       lda (vm_p2),y
        sbc (vm_p3),y
        sta (vm_p1),y
        iny
        dex
        bne :-
        VMOUT 6
x_add16:
        VMIN
        jsr vm_get3
        clc
        ldy #0
        lda (vm_p2),y
        adc (vm_p3),y
        sta (vm_p1),y
        iny
        lda (vm_p2),y
        adc (vm_p3),y
        sta (vm_p1),y
        VMOUT 6
x_sub16:
        VMIN
        jsr vm_get3
        sec
        ldy #0
        lda (vm_p2),y
        sbc (vm_p3),y
        sta (vm_p1),y
        iny
        lda (vm_p2),y
        sbc (vm_p3),y
        sta (vm_p1),y
        VMOUT 6
; d = a + constant (constant at operand bytes 4..7)
x_addi32:
        VMIN
        jsr vm_get2
        ; vm_p3 = vm_ip + 5 (address of constant)
        lda vm_ip
        clc
        adc #5
        sta vm_p3
        lda vm_ip+1
        adc #0
        sta vm_p3+1
        clc
        ldy #0
        ldx #4
:       lda (vm_p2),y
        adc (vm_p3),y
        sta (vm_p1),y
        iny
        dex
        bne :-
        VMOUT 8
x_negto32:
        VMIN
        jsr vm_get2
        sec
        ldy #0
        ldx #4
:       lda #0
        sbc (vm_p2),y
        sta (vm_p1),y
        iny
        dex
        bne :-
        VMOUT 4
x_asr32:
        VMIN
        jsr vm_get1
        ldy #3
        lda (vm_p1),y
        cmp #$80
:       lda (vm_p1),y
        ror
        sta (vm_p1),y
        dey
        bpl :-
        VMOUT 2
x_inc32:
        VMIN
        jsr vm_get1
        ldy #0
:       lda (vm_p1),y
        clc
        adc #1
        sta (vm_p1),y
        bne :+
        iny
        cpy #4
        bne :-
:       VMOUT 2
; d = s >> 16 arithmetic
x_ftoi:
        VMIN
        jsr vm_get2
        ldy #2
        lda (vm_p2),y
        ldy #0
        sta (vm_p1),y
        ldy #3
        lda (vm_p2),y
        ldy #1
        sta (vm_p1),y
        ldx #0
        cmp #$80
        bcc :+
        dex
:       txa
        iny
        sta (vm_p1),y
        iny
        sta (vm_p1),y
        VMOUT 4
; d = int16 s << 16
x_itof16:
        VMIN
        jsr vm_get2
        ldy #0
        lda (vm_p2),y
        ldy #2
        sta (vm_p1),y
        ldy #1
        lda (vm_p2),y
        ldy #3
        sta (vm_p1),y
        lda #0
        ldy #0
        sta (vm_p1),y
        iny
        sta (vm_p1),y
        VMOUT 4
x_sext16:
        VMIN
        jsr vm_get2
        ldy #0
        lda (vm_p2),y
        sta (vm_p1),y
        iny
        lda (vm_p2),y
        sta (vm_p1),y
        ldx #0
        cmp #$80
        bcc :+
        dex
:       txa
        iny
        sta (vm_p1),y
        iny
        sta (vm_p1),y
        VMOUT 4
; Z set iff d == 0
x_isz32:
        VMIN
        jsr vm_get1
        ldy #0
        lda (vm_p1),y
        iny
        ora (vm_p1),y
        iny
        ora (vm_p1),y
        iny
        ora (vm_p1),y
        sta vm_res
        VMOUTF 2
; N set iff a < b (signed)
x_scmp32:
        VMIN
        jsr vm_get2
        jsr vm_scmp
        VMOUTF 4
vm_scmp:
        ldy #0
        lda (vm_p1),y
        cmp (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        bvc :+
        eor #$80
:       sta vm_res
        rts

x_scmpi32:
        VMIN
        jsr vm_get1
        lda vm_ip
        clc
        adc #3
        sta vm_p2
        lda vm_ip+1
        adc #0
        sta vm_p2+1
        jsr vm_scmp
        VMOUTF 6
x_ucmp32:
        VMIN
        jsr vm_get2
        jsr vm_ucmp
        VMOUTC 4
x_ucmpi32:
        VMIN
        jsr vm_get1
        lda vm_ip
        clc
        adc #3
        sta vm_p2
        lda vm_ip+1
        adc #0
        sta vm_p2+1
        jsr vm_ucmp
        VMOUTC 6
vm_ucmp:
        ldy #0
        lda (vm_p1),y
        cmp (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        iny
        lda (vm_p1),y
        sbc (vm_p2),y
        lda #0
        rol
        sta vm_res
        rts
; Z set iff equal
x_eq32:
        VMIN
        jsr vm_get2
        ldy #3
        lda #0
        sta vm_res
:       lda (vm_p1),y
        eor (vm_p2),y
        ora vm_res
        sta vm_res
        dey
        bpl :-
        VMOUTF 4
x_fmul:
        VMIN
        jsr vm_get3
        jsr vm_ld_mamb
        jsr fixmul
        jmp vm_st_mr
x_fdiv:
        VMIN
        jsr vm_get3
        jsr vm_ld_mamb
        jsr fixdiv
vm_st_mr:
        ldy #3
:       lda mr,y
        sta (vm_p1),y
        dey
        bpl :-
        VMOUT 6
vm_ld_mamb:
        ldy #3
:       lda (vm_p2),y
        sta ma,y
        lda (vm_p3),y
        sta mb,y
        dey
        bpl :-
        rts
