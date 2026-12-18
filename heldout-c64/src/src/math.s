; ---------------------------------------------------------------------------
; math.s -- fixed point and integer arithmetic, angles, random numbers
; ---------------------------------------------------------------------------
.segment "ZEROPAGE"
ma:     .res 4
mb:     .res 4
mr:     .res 4
mp:     .res 8           ; 64-bit product / dividend
mrem:   .res 5
msign:  .res 1

.segment "CODE"

; mp = ma * mb unsigned 64 bit, with quarter-square tables in the RAM under
; the I/O area ($D800-$DFFF): a*b = f(a+b) - f(a-b), f(x) = x*x/4.
; Zero bytes of either operand are skipped.
SQR_LO = $D800
SQR_HI = $DA00
NSQ_LO = $DC00
NSQ_HI = $DE00
.segment "ZEROPAGE"
mu_pl: .res 1
mu_ph: .res 1
mu_x:  .res 1
.segment "CODE"
umul32:
        lda #0
        ldx #7
:       sta mp,x
        dex
        bpl :-
        php
        sei
        lda #$34
        sta $01
        ldx #0
@i:     lda ma,x
        bne :+
        jmp @ni
:       jsr mul8_set
        stx mu_x
.repeat 4, J
        ldy mb+J
        beq :+++
        jsr mul8
        clc
        lda mu_pl
        adc mp+J,x
        sta mp+J,x
        lda mu_ph
        adc mp+J+1,x
        sta mp+J+1,x
        bcc :++
:       inc mp+J+2,x
        bne :+
        inx
        bne :-
:       ldx mu_x
:
.endrepeat
@ni:    inx
        cpx #4
        beq :+
        jmp @i
:       lda #$35
        sta $01
        plp
        rts
; 8x8 multiply: mul8_set with A = first factor, then mul8 with Y = second
; factor -> mu_ph:mu_pl  (tables must be visible: $01 = $34)
mul8_set:
        sta mul8_s1+1
        sta mul8_s3+1
        eor #$ff
        sta mul8_s2+1
        sta mul8_s4+1
        rts
mul8:   sec
mul8_s1:lda SQR_LO,y
mul8_s2:sbc NSQ_LO,y
        sta mu_pl
mul8_s3:lda SQR_HI,y
mul8_s4:sbc NSQ_HI,y
        sta mu_ph
        rts

; mp[0..3] = ma[0..1] * mb[0..1] unsigned
umul16:
        php
        sei
        lda #$34
        sta $01
        lda ma
        jsr mul8_set
        ldy mb
        jsr mul8
        lda mu_pl
        sta mp
        lda mu_ph
        sta mp+1
        ldy mb+1
        jsr mul8
        clc
        lda mu_pl
        adc mp+1
        sta mp+1
        lda mu_ph
        adc #0
        sta mp+2
        lda #0
        rol a
        sta mp+3
        lda ma+1
        jsr mul8_set
        ldy mb
        jsr mul8
        clc
        lda mu_pl
        adc mp+1
        sta mp+1
        lda mu_ph
        adc mp+2
        sta mp+2
        bcc :+
        inc mp+3
:       ldy mb+1
        jsr mul8
        clc
        lda mu_pl
        adc mp+2
        sta mp+2
        lda mu_ph
        adc mp+3
        sta mp+3
        lda #$35
        sta $01
        plp
        rts

; build the tables (called once at start)
mul_init:
        php
        sei
        lda #$34
        sta $01
        ; f(x) for x = 0..511: sq accumulates x*x (24 bits in mr)
        lda #0
        sta mr
        sta mr+1
        sta mr+2
        sta ma                  ; x (16 bit)
        sta ma+1
        lda #<SQR_LO
        sta mb
        lda #>SQR_LO
        sta mb+1
@f:     ; value = sq >> 2
        lda mr+1
        sta mp+1
        lda mr+2
        sta mp+2
        lda mr
        lsr mp+2
        ror mp+1
        ror a
        lsr mp+2
        ror mp+1
        ror a
        ldy #0
        sta (mb),y
        inc mb+1
        inc mb+1                ; +$200 -> SQR_HI
        lda mp+1
        sta (mb),y
        dec mb+1
        dec mb+1
        ; sq += 2x + 1
        lda ma
        asl
        sta mp
        lda ma+1
        rol
        sta mp+1
        sec
        lda mr
        adc mp
        sta mr
        lda mr+1
        adc mp+1
        sta mr+1
        bcc :+
        inc mr+2
:       ; next x
        inc mb
        bne :+
        inc mb+1
:       inc ma
        bne @f
        inc ma+1
        lda ma+1
        cmp #2
        bne @f
        ; g(x) = f(|x - 255|) for x = 0..511
        ldx #0
@g:     txa
        eor #$ff                ; 255 - x  (x < 256)
        tay
        lda SQR_LO,y
        sta NSQ_LO,x
        lda SQR_HI,y
        sta NSQ_HI,x
        ; x + 256 - 255 = x + 1
        txa
        clc
        adc #1
        tay
        bcs :+
        lda SQR_LO,y
        sta NSQ_LO+256,x
        lda SQR_HI,y
        sta NSQ_HI+256,x
        jmp :++
:       lda SQR_LO+256
        sta NSQ_LO+256,x
        lda SQR_HI+256
        sta NSQ_HI+256,x
:       inx
        bne @g
        lda #$35
        sta $01
        plp
        rts

; take absolute values of ma, mb, msign = sign of result (bit 7)
abs_ab:
        lda ma+3
        eor mb+3
        sta msign
        lda ma+3
        bpl :+
        NEG32 ma
:       lda mb+3
        bpl :+
        NEG32 mb
:       rts

neg_mp:
        ldx #0
        ldy #8
        sec
@l:     lda #0
        sbc mp,x
        sta mp,x
        inx
        dey
        bne @l
        rts

; mr = FixedMul(ma, mb)
fixmul:
        jsr abs_ab
        jsr umul32
        lda msign
        bpl :+
        jsr neg_mp
:       lda mp+2
        sta mr
        lda mp+3
        sta mr+1
        lda mp+4
        sta mr+2
        lda mp+5
        sta mr+3
        rts

; mr = ma * mb, 16 bit signed operands (low words), 32 bit signed result
smul16:
        lda ma+1
        eor mb+1
        sta msign
        lda ma+1
        bpl :+
        sec
        lda #0
        sbc ma
        sta ma
        lda #0
        sbc ma+1
        sta ma+1
:       lda mb+1
        bpl :+
        sec
        lda #0
        sbc mb
        sta mb
        lda #0
        sbc mb+1
        sta mb+1
:       jsr umul16
        lda msign
        bpl :+
        sec
        lda #0
        sbc mp
        sta mr
        lda #0
        sbc mp+1
        sta mr+1
        lda #0
        sbc mp+2
        sta mr+2
        lda #0
        sbc mp+3
        sta mr+3
        rts
:       lda mp
        sta mr
        lda mp+1
        sta mr+1
        lda mp+2
        sta mr+2
        lda mp+3
        sta mr+3
        rts

; mr = low 32 bits of ma * mb (int multiply, wraps)
imul32:
        jsr umul32
        MOV32 mr, mp
        rts

; mr = FixedDiv(ma, mb)
fixdiv:
        ; overflow test: (abs(a) >> 14) >= abs(b), signed
        MOV32 mp, ma
        lda mp+3
        bpl :+
        NEG32 mp
:       ldx #14
@s:     ASR32 mp
        dex
        bne @s
        MOV32 mrem, mb
        lda mrem+3
        bpl :+
        NEG32 mrem
:       SCMP32 mp, mrem
        bmi @ok
        ; overflow: same sign -> MAXINT, else MININT
        lda ma+3
        eor mb+3
        bmi @min
        LDI32 mr, $7FFFFFFF
        rts
@min:   LDI32 mr, $80000000
        rts
@ok:    jsr abs_ab
        ; dividend = ma << 16 : 48 bits in mp[0..5]
        lda #0
        sta mp
        sta mp+1
        lda ma
        sta mp+2
        lda ma+1
        sta mp+3
        lda ma+2
        sta mp+4
        lda ma+3
        sta mp+5
        lda #0
        sta mp+6
        sta mp+7
        ldx #48
        jsr udivmp
        lda msign
        bpl :+
        jsr neg_mp
:       MOV32 mr, mp
        rts

; mp[0..7] (x bits used, low x bits are the dividend) / mb (32 bit unsigned)
; quotient in mp, remainder in mrem.  X = number of bits (32 or 48)
udivmp:
        lda #0
        sta mrem
        sta mrem+1
        sta mrem+2
        sta mrem+3
        sta mrem+4
        cpx #48
        beq @z48
        ; 32 bits: skip leading zero bytes (quotient and remainder bits stay 0)
@z32:   lda mp+3
        bne @lp32
        cpx #8
        bcc @lp32
        lda mp+2
        sta mp+3
        lda mp+1
        sta mp+2
        lda mp
        sta mp+1
        lda #0
        sta mp
        txa
        sbc #8                  ; carry set
        tax
        bne @z32
        rts
@lp32:  asl mp
        rol mp+1
        rol mp+2
        rol mp+3
        rol mrem
        rol mrem+1
        rol mrem+2
        rol mrem+3
        rol mrem+4
        jsr @try
        dex
        bne @lp32
        rts
@z48:   lda mp+5
        bne @lp48
        cpx #8
        bcc @lp48
        lda mp+4
        sta mp+5
        lda mp+3
        sta mp+4
        lda mp+2
        sta mp+3
        lda mp+1
        sta mp+2
        lda mp
        sta mp+1
        lda #0
        sta mp
        txa
        sbc #8
        tax
        bne @z48
        rts
@lp48:  asl mp
        rol mp+1
        rol mp+2
        rol mp+3
        rol mp+4
        rol mp+5
        rol mrem
        rol mrem+1
        rol mrem+2
        rol mrem+3
        rol mrem+4
        jsr @try
        dex
        bne @lp48
        rts
@try:   lda mrem+4
        bne @sub
        lda mrem+3
        cmp mb+3
        bcc @no
        bne @sub
        lda mrem+2
        cmp mb+2
        bcc @no
        bne @sub
        lda mrem+1
        cmp mb+1
        bcc @no
        bne @sub
        lda mrem
        cmp mb
        bcc @no
@sub:   sec
        lda mrem
        sbc mb
        sta mrem
        lda mrem+1
        sbc mb+1
        sta mrem+1
        lda mrem+2
        sbc mb+2
        sta mrem+2
        lda mrem+3
        sbc mb+3
        sta mrem+3
        lda mrem+4
        sbc #0
        sta mrem+4
        inc mp
@no:    rts

.segment "ZEROPAGE"
mt0: .res 1
mt1: .res 1
mt2: .res 1
mt3: .res 1
mtb: .res 1
.segment "CODE"

; mr = ma / mb unsigned, mrem = remainder
udiv32:
        MOV32 mp, ma
        ldx #32
        jsr udivmp
        MOV32 mr, mp
        rts

; mr = ma / mb signed, truncated toward zero; mrem = remainder (sign of ma)
idiv32:
        lda ma+3
        sta mt3          ; sign of dividend
        jsr abs_ab
        jsr udiv32
        lda msign
        bpl :+
        NEG32 mr
:       lda mt3
        bpl :+
        NEG32 mrem
:       rts

; ---------------------------------------------------------------------------
; angles
; ---------------------------------------------------------------------------
.segment "ZEROPAGE"
ang_x:  .res 4
ang_y:  .res 4
ang_r:  .res 4
.segment "CODE"

; SlopeDiv(num=ma, den=mb) -> sd_res = min((num << 3) / (den >> 8), 2048)
; (den < 512 -> 2048).  Only 12 quotient bits are computed.
slopediv:
        lda mb+3
        ora mb+2
        bne @big
        lda mb+1
        cmp #2
        bcs @big
@max:   lda #<2048
        sta sd_res
        lda #>2048
        sta sd_res+1
        rts
@big:   ; D = (den >> 8) << 12 = (den & ~255) << 4 : 36 bits in mt0..mtb (5 bytes, mt0 = 0)
        lda #0
        sta mt0
        sta mtb
        lda mb+1
        sta mt1
        lda mb+2
        sta mt2
        lda mb+3
        sta mt3
        ldx #4
:       asl mt1
        rol mt2
        rol mt3
        rol mtb
        dex
        bne :-
        ; R = (num << 3) mod 2^32
        ASL32 ma
        ASL32 ma
        ASL32 ma
        ; R >= D (quotient >= 4096) -> 2048
        lda mtb
        bne @lt4096
        lda ma+3
        cmp mt3
        bcc @lt4096
        bne @max
        lda ma+2
        cmp mt2
        bcc @lt4096
        bne @max
        lda ma+1
        cmp mt1
        bcc @lt4096
        bne @max
        lda ma
        cmp mt0
        bcs @max
@lt4096:lda #0
        sta sd_res
        sta sd_res+1
        ldx #12
@dl:    ; D >>= 1
        lsr mtb
        ror mt3
        ror mt2
        ror mt1
        ror mt0
        asl sd_res
        rol sd_res+1
        ; R >= D ?  (R has 32 bits)
        lda mtb
        bne @nx
        lda ma+3
        cmp mt3
        bcc @nx
        bne @s
        lda ma+2
        cmp mt2
        bcc @nx
        bne @s
        lda ma+1
        cmp mt1
        bcc @nx
        bne @s
        lda ma
        cmp mt0
        bcc @nx
@s:     sec
        lda ma
        sbc mt0
        sta ma
        lda ma+1
        sbc mt1
        sta ma+1
        lda ma+2
        sbc mt2
        sta ma+2
        lda ma+3
        sbc mt3
        sta ma+3
        inc sd_res
@nx:    dex
        bne @dl
        ; min(q, 2048)
        lda sd_res+1
        cmp #>2048
        bcc :+
        lda sd_res
        cmp #1
        lda sd_res+1
        sbc #>2048
        bcc :+
        jmp @max
:       rts
.segment "BSS"
sd_res: .res 2
.segment "CODE"

; ang_r = tantoangle[sd_res]
tanto:
        RGET ang_r, T_ATAN, sd_res, 0, 4
        rts

; ang_r = R_PointToAngle(ang_x, ang_y)    (vector from origin)
point_to_angle:
        ISZ32 ang_x
        bne @go
        ISZ32 ang_y
        bne @go
        CLR32 ang_r
        rts
@go:    lda ang_x+3
        jmi @xneg
        lda ang_y+3
        bmi @q4
        ; x>=0, y>=0
        SCMP32 ang_y, ang_x      ; y < x  <=> x > y
        bpl @o1
        jsr sd_yx
        rts                       ; partial angle
@o1:    jsr sd_xy
        jsr ang_sub_from
        .dword ANG90-1
        rts
@q4:    NEG32 ang_y
        SCMP32 ang_y, ang_x
        bpl @o7
        jsr sd_yx
        NEG32 ang_r
        rts
@o7:    jsr sd_xy
        jsr ang_add_to
        .dword ANG270
        rts
@xneg:  NEG32 ang_x
        lda ang_y+3
        bmi @q3
        SCMP32 ang_y, ang_x
        bpl @o2
        jsr sd_yx
        jsr ang_sub_from
        .dword ANG180-1
        rts
@o2:    jsr sd_xy
        jsr ang_add_to
        .dword ANG90
        rts
@q3:    NEG32 ang_y
        SCMP32 ang_y, ang_x
        bpl @o5
        jsr sd_yx
        jsr ang_add_to
        .dword ANG180
        rts
@o5:    jsr sd_xy
        jsr ang_sub_from
        .dword ANG270-1
        rts

sd_yx:  MOV32 ma, ang_y
        MOV32 mb, ang_x
        jsr slopediv
        jmp tanto
sd_xy:  MOV32 ma, ang_x
        MOV32 mb, ang_y
        jsr slopediv
        jmp tanto

; ang_r = inline constant - ang_r
ang_sub_from:
        pla
        sta ipp
        pla
        sta ipp+1
        ldy #1
        sec
        lda (ipp),y
        sbc ang_r
        sta ang_r
        iny
        lda (ipp),y
        sbc ang_r+1
        sta ang_r+1
        iny
        lda (ipp),y
        sbc ang_r+2
        sta ang_r+2
        iny
        lda (ipp),y
        sbc ang_r+3
        sta ang_r+3
        jmp ang_ret
ang_add_to:
        pla
        sta ipp
        pla
        sta ipp+1
        ldy #1
        clc
        lda (ipp),y
        adc ang_r
        sta ang_r
        iny
        lda (ipp),y
        adc ang_r+1
        sta ang_r+1
        iny
        lda (ipp),y
        adc ang_r+2
        sta ang_r+2
        iny
        lda (ipp),y
        adc ang_r+3
        sta ang_r+3
ang_ret:
        clc
        lda ipp
        adc #4
        tax
        lda ipp+1
        adc #0
        pha
        txa
        pha
        rts

; ang_r = R_PointToAngle2(p1 = (ang_x,ang_y) from r0.. ) helper:
; point_to_angle2: ang_x = x2 - x1, ang_y = y2 - y1 must be set by the caller.

; ---------------------------------------------------------------------------
; approximate distance: mr = P_AproxDistance(ma, mb)
; ---------------------------------------------------------------------------
aprox_dist:
        lda ma+3
        bpl :+
        NEG32 ma
:       lda mb+3
        bpl :+
        NEG32 mb
:       SCMP32 ma, mb
        bpl @ge
        ; dx < dy : dx + dy - dx/2
        ADD32 mr, ma, mb
        ASR32 ma
        SUB32 mr, mr, ma
        rts
@ge:    ADD32 mr, ma, mb
        ASR32 mb
        SUB32 mr, mr, mb
        rts

; ---------------------------------------------------------------------------
; sine / cosine of a fine angle index: A/X = index (0..8191)
; ---------------------------------------------------------------------------
.segment "BSS"
fa_idx: .res 2
fsin:   .res 4
fcos:   .res 4
.segment "CODE"
; fine index of the angle in ma: (ma >> 19) -> fa_idx
angle_to_fine:
        lda ma+3
        sta fa_idx+1
        lda ma+2
        ldx #3
@l:     lsr fa_idx+1
        ror a
        dex
        bne @l
        sta fa_idx
        rts
; fsin = finesine[fa_idx], fcos = finecosine[fa_idx]
fine_sincos:
        RGET fsin, T_SINE, fa_idx, 0, 4
        clc
        lda fa_idx+1
        adc #8           ; + 2048
        tax
        lda fa_idx
        RGETAX fcos, T_SINE, 0, 4
        rts
fine_sin:
        RGET fsin, T_SINE, fa_idx, 0, 4
        rts
fine_cos:
        clc
        lda fa_idx+1
        adc #8
        tax
        lda fa_idx
        RGETAX fcos, T_SINE, 0, 4
        rts

; ---------------------------------------------------------------------------
; random numbers
; ---------------------------------------------------------------------------
.segment "BSS"
prndindex: .res 1
rndindex:  .res 1
.segment "CODE"
; A = P_Random()
p_random:
        inc prndindex
        ldx prndindex
        lda rndtable,x
        rts
m_random:
        inc rndindex
        ldx rndindex
        lda rndtable,x
        rts
