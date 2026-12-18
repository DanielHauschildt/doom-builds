; ---------------------------------------------------------------------------
; sys.s -- startup, screen, text output, keyboard, fatal errors
; ---------------------------------------------------------------------------
SCR_TEXT  = $D400        ; text screen matrix (RAM under the I/O area, VIC bank 3)

.segment "ZEROPAGE"
txtp:    .res 2          ; text cursor pointer
strp:    .res 2

.segment "SCRBSS"
swstack:  .res 1024
SWSTACK_END = swstack+1024
.segment "BSS"
txt_col:  .res 1
numbuf:   .res 12
sys_tmp:  .res 4

.segment "CODE"
sys_init:
        sei
        lda #$7f
        sta $dc0d
        sta $dd0d
        lda $dc0d
        lda $dd0d
        ; VIC bank 3 ($C000-$FFFF): characters $D000, screen $D400
        lda $dd02
        ora #3
        sta $dd02
        lda $dd00
        and #$fc
        sta $dd00
        lda #$1b
        sta $d011
        lda #$08
        sta $d016
        lda #$54         ; screen $D400, characters $D000
        sta $d018
        ; copy the first 64 characters of the character ROM to $D000
        lda #$33
        sta $01
        ldx #0
:       lda $d000,x
        sta $d000,x
        lda $d100,x
        sta $d100,x
        inx
        bne :-
        lda #$35
        sta $01
        lda #0
        sta $d020
        sta $d021
        lda #<swstack
        sta ssp
        lda #>swstack
        sta ssp+1
        lda #<nmi_handler
        sta $fffa
        lda #>nmi_handler
        sta $fffb
        lda #<irq_handler
        sta $fffe
        lda #>irq_handler
        sta $ffff
        jsr cls
        rts

nmi_handler:
        rti
irq_handler:
        pha
        lda $d019
        sta $d019
        pla
        rti

cls:
        php
        sei
        lda #$34
        sta $01
        ldx #0
        lda #32
@l:     sta SCR_TEXT,x
        sta SCR_TEXT+$100,x
        sta SCR_TEXT+$200,x
        sta SCR_TEXT+$2e8,x
        inx
        bne @l
        lda #$35
        sta $01
        plp
        lda #1
@c:     sta $d800,x
        sta $d900,x
        sta $da00,x
        sta $dae8,x
        inx
        bne @c
        lda #<SCR_TEXT
        sta txtp
        lda #>SCR_TEXT
        sta txtp+1
        rts

; set cursor to row X, column Y
gotoxy:
        lda #<SCR_TEXT
        sta txtp
        lda #>SCR_TEXT
        sta txtp+1
        cpx #0
        beq @c
@r:     clc
        lda txtp
        adc #40
        sta txtp
        bcc :+
        inc txtp+1
:       dex
        bne @r
@c:     tya
        clc
        adc txtp
        sta txtp
        bcc :+
        inc txtp+1
:       rts

; print character A (ASCII) at cursor
putc:
        cmp #'a'
        bcc :+
        cmp #'z'+1
        bcs :+
        sec
        sbc #32
:       cmp #64
        bcc @ok
        cmp #96
        bcs @ok2
        sec
        sbc #64          ; '@'..'_' -> 0..31
        jmp @ok
@ok2:   lda #32
@ok:    jsr scr_put
        inc txtp
        bne :+
        inc txtp+1
:       rts

; store A at (txtp) in the screen RAM under the I/O area
scr_put:
        php
        sei
        ldy #$34
        sty $01
        ldy #0
        sta (txtp),y
        ldy #$35
        sty $01
        plp
        rts

; print zero terminated string at A/X (lo/hi)
puts:
        sta strp
        stx strp+1
@l:     ldy #0
        lda (strp),y
        beq @d
        jsr putc
        inc strp
        bne @l
        inc strp+1
        jmp @l
@d:     rts

; print inline string following jsr
print:
        pla
        sta strp
        pla
        sta strp+1
@l:     inc strp
        bne :+
        inc strp+1
:       ldy #0
        lda (strp),y
        beq @d
        jsr putc
        jmp @l
@d:     lda strp+1
        pha
        lda strp
        pha
        rts

; print A as two hex digits
puthex:
        pha
        lsr
        lsr
        lsr
        lsr
        jsr @d
        pla
        and #15
@d:     cmp #10
        bcc :+
        adc #6
:       adc #'0'
        jmp putc

; print 32-bit value at (X = zp address) in hex
puthex32:
        stx sys_tmp
        lda 3,x
        jsr puthex
        ldx sys_tmp
        lda 2,x
        jsr puthex
        ldx sys_tmp
        lda 1,x
        jsr puthex
        ldx sys_tmp
        lda 0,x
        jmp puthex

; print signed 32-bit integer in ma (destroys ma, mb, mr)
putdec:
        lda ma+3
        bpl :+
        NEG32 ma
        lda #'-'
        jsr putc
:       ldx #0
@l:     stx sys_tmp+1
        LDI32 mb, 10
        jsr udiv32
        ldx sys_tmp+1
        lda mrem
        ora #'0'
        sta numbuf,x
        inx
        MOV32 ma, mr
        ISZ32 ma
        bne @l
@p:     dex
        stx sys_tmp+1
        lda numbuf,x
        jsr putc
        ldx sys_tmp+1
        bne @p
        rts

; fatal error, code in A
fatal:
        sta sys_tmp+2
        sei
        lda #2
        sta $d020
        lda #$35
        sta $01
        ldx #24
        ldy #0
        jsr gotoxy
        jsr print
        .byte "FATAL ", 0
        lda sys_tmp+2
        jsr puthex
        lda #' '
        jsr putc
        ; caller address
        tsx
        lda $0102,x
        jsr puthex
        lda $0101,x
        jsr puthex
        lda #$1b
        sta $d011
        lda #$54
        sta $d018
        lda #$08
        sta $d016
@h:     jmp @h

; ---------------------------------------------------------------------------
; keyboard matrix scan: keymat[0..7] = column bytes (bit set = key down)
; ---------------------------------------------------------------------------
.segment "BSS"
keymat: .res 8
.segment "CODE"
scan_keys:
        lda #$ff
        sta $dc02
        lda #0
        sta $dc03
        ldx #7
        lda #$7f
@l:     sta $dc00
        pha
        lda $dc01
        eor #$ff
        sta keymat,x
        pla
        sec
        ror
        dex
        bpl @l
        lda #$ff
        sta $dc00
        rts
; key test: X = row index (0..7 as in keymat), A = bit mask -> Z clear if down
.macro KEYDOWN row, mask
        lda keymat+row
        and #mask
.endmacro

.pushseg
.segment "OVL4"
; blank from the cursor up to row X, column Y (exclusive); cursor ends there
pad_to:
        lda txtp
        pha
        lda txtp+1
        pha
        jsr gotoxy
        lda txtp
        sta sys_tmp
        lda txtp+1
        sta sys_tmp+1
        pla
        sta txtp+1
        pla
        sta txtp
@l:     lda txtp
        cmp sys_tmp
        lda txtp+1
        sbc sys_tmp+1
        bcs @d
        lda #' '
        jsr putc
        jmp @l
@d:     rts
.popseg
