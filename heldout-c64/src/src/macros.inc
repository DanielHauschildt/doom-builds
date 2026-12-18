; ---------------------------------------------------------------------------
; macros.inc  -- 32-bit helpers, REU accessors, software stack
; Little endian everywhere. "d", "pa", "pb" are memory operands (zp or abs).
; ---------------------------------------------------------------------------
.feature force_range
.macpack longbranch

FRACUNIT = 65536
FAST .set 0      ; 1: inline 32-bit macros (hot code), 0: compact calls

; ---- 32-bit moves --------------------------------------------------------
.macro I_LDI32 d, v
        lda #<(v)
        sta d
        lda #>(v)
        sta d+1
        lda #<((v) >> 16)
        sta d+2
        lda #<((v) >> 24)
        sta d+3
.endmacro
.macro I_LDI16 d, v
        lda #<(v)
        sta d
        lda #>(v)
        sta d+1
.endmacro
.macro I_MOV32 d, s
        lda s
        sta d
        lda s+1
        sta d+1
        lda s+2
        sta d+2
        lda s+3
        sta d+3
.endmacro
.macro I_MOV16 d, s
        lda s
        sta d
        lda s+1
        sta d+1
.endmacro
.macro I_CLR32 d
        lda #0
        sta d
        sta d+1
        sta d+2
        sta d+3
.endmacro
.macro I_CLR16 d
        lda #0
        sta d
        sta d+1
.endmacro
; d = pa + pb
.macro I_ADD32 d, pa, pb
        clc
        lda pa
        adc pb
        sta d
        lda pa+1
        adc pb+1
        sta d+1
        lda pa+2
        adc pb+2
        sta d+2
        lda pa+3
        adc pb+3
        sta d+3
.endmacro
; d = pa - pb
.macro I_SUB32 d, pa, pb
        sec
        lda pa
        sbc pb
        sta d
        lda pa+1
        sbc pb+1
        sta d+1
        lda pa+2
        sbc pb+2
        sta d+2
        lda pa+3
        sbc pb+3
        sta d+3
.endmacro
; d = pa + constant
.macro I_ADDI32 d, pa, v
        clc
        lda pa
        adc #<(v)
        sta d
        lda pa+1
        adc #>(v)
        sta d+1
        lda pa+2
        adc #<((v) >> 16)
        sta d+2
        lda pa+3
        adc #<((v) >> 24)
        sta d+3
.endmacro
.macro I_SUBI32 d, pa, v
        sec
        lda pa
        sbc #<(v)
        sta d
        lda pa+1
        sbc #>(v)
        sta d+1
        lda pa+2
        sbc #<((v) >> 16)
        sta d+2
        lda pa+3
        sbc #<((v) >> 24)
        sta d+3
.endmacro
.macro I_ADD16 d, pa, pb
        clc
        lda pa
        adc pb
        sta d
        lda pa+1
        adc pb+1
        sta d+1
.endmacro
.macro I_SUB16 d, pa, pb
        sec
        lda pa
        sbc pb
        sta d
        lda pa+1
        sbc pb+1
        sta d+1
.endmacro
.macro ADDI16 d, pa, v
        clc
        lda pa
        adc #<(v)
        sta d
        lda pa+1
        adc #>(v)
        sta d+1
.endmacro
.macro I_INC32 d
        inc d
        bne *+15
        inc a:d+1
        bne *+10
        inc a:d+2
        bne *+5
        inc a:d+3
.endmacro
.macro INC16 d
        inc d
        bne *+5
        inc a:d+1
.endmacro
.macro DEC16 d
        lda d
        bne *+5
        dec a:d+1
        dec d
.endmacro
; d = -d
.macro I_NEG32 d
        sec
        lda #0
        sbc d
        sta d
        lda #0
        sbc d+1
        sta d+1
        lda #0
        sbc d+2
        sta d+2
        lda #0
        sbc d+3
        sta d+3
.endmacro
; d = -s
.macro I_NEGTO32 d, s
        sec
        lda #0
        sbc s
        sta d
        lda #0
        sbc s+1
        sta d+1
        lda #0
        sbc s+2
        sta d+2
        lda #0
        sbc s+3
        sta d+3
.endmacro
; arithmetic shift right by one
.macro I_ASR32 d
        lda d+3
        cmp #$80
        ror d+3
        ror d+2
        ror d+1
        ror d
.endmacro
.macro ASL32 d
        asl d
        rol d+1
        rol d+2
        rol d+3
.endmacro
.macro LSR32 d
        lsr d+3
        ror d+2
        ror d+1
        ror d
.endmacro
; d = s >> 16 (arithmetic), i.e. whole units of pa fixed point number
.macro I_FTOI d, s
        lda s+2
        sta d
        lda s+3
        sta d+1
        ldx #0
        cmp #$80
        bcc *+3
        dex
        stx d+2
        stx d+3
.endmacro
; d = s << 16  (int16 at s -> fixed)
.macro I_ITOF16 d, s
        lda s
        sta d+2
        lda s+1
        sta d+3
        lda #0
        sta d
        sta d+1
.endmacro
; sign extend 16 bit s into 32 bit d
.macro I_SEXT16 d, s
        lda s
        sta d
        lda s+1
        sta d+1
        ldx #0
        cmp #$80
        bcc *+3
        dex
        stx d+2
        stx d+3
.endmacro
; Z flag set if d == 0
.macro I_ISZ32 d
        lda d
        ora d+1
        ora d+2
        ora d+3
.endmacro
.macro ISZ16 d
        lda d
        ora d+1
.endmacro
; compare pa, pb as signed 32 bit; afterwards N set iff pa < pb
.macro I_SCMP32 pa, pb
        lda pa
        cmp pb
        lda pa+1
        sbc pb+1
        lda pa+2
        sbc pb+2
        lda pa+3
        sbc pb+3
        bvc *+4
        eor #$80
.endmacro
.macro I_SCMPI32 pa, v
        lda pa
        cmp #<(v)
        lda pa+1
        sbc #>(v)
        lda pa+2
        sbc #<((v) >> 16)
        lda pa+3
        sbc #<((v) >> 24)
        bvc *+4
        eor #$80
.endmacro
.macro SCMP16 pa, pb
        lda pa
        cmp pb
        lda pa+1
        sbc pb+1
        bvc *+4
        eor #$80
.endmacro
; unsigned compare: carry clear iff pa < pb
.macro I_UCMP32 pa, pb
        lda pa
        cmp pb
        lda pa+1
        sbc pb+1
        lda pa+2
        sbc pb+2
        lda pa+3
        sbc pb+3
.endmacro
.macro I_UCMPI32 pa, v
        lda pa
        cmp #<(v)
        lda pa+1
        sbc #>(v)
        lda pa+2
        sbc #<((v) >> 16)
        lda pa+3
        sbc #<((v) >> 24)
.endmacro
; equality: Z set iff equal
.macro I_EQ32 pa, pb
        lda pa
        cmp pb
        bne *+24
        lda a:pa+1
        cmp a:pb+1
        bne *+16
        lda a:pa+2
        cmp a:pb+2
        bne *+8
        lda a:pa+3
        cmp a:pb+3
.endmacro
.macro EQ16 pa, pb
        lda pa
        cmp pb
        bne *+8
        lda a:pa+1
        cmp a:pb+1
.endmacro
; branch helpers (signed)
.macro BLT32 pa, pb, l
        SCMP32 pa, pb
        bmi l
.endmacro
.macro BGE32 pa, pb, l
        SCMP32 pa, pb
        bpl l
.endmacro
; branch if pa > pb  (signed)  == pb < pa
.macro BGT32 pa, pb, l
        SCMP32 pb, pa
        bmi l
.endmacro
.macro BLE32 pa, pb, l
        SCMP32 pb, pa
        bpl l
.endmacro
.macro JLT32 pa, pb, l
        SCMP32 pa, pb
        bpl *+5
        jmp l
.endmacro
.macro JGE32 pa, pb, l
        SCMP32 pa, pb
        bmi *+5
        jmp l
.endmacro
.macro JGT32 pa, pb, l
        SCMP32 pb, pa
        bpl *+5
        jmp l
.endmacro
.macro JLE32 pa, pb, l
        SCMP32 pb, pa
        bmi *+5
        jmp l
.endmacro

; ---- fixed point math wrappers ---------------------------------------------
; d = pa (x) pb   (FixedMul)
.macro I_FMUL d, pa, pb
        I_MOV32 ma, pa
        I_MOV32 mb, pb
        jsr fixmul
        I_MOV32 d, mr
.endmacro
; d = pa (/) pb   (FixedDiv)
.macro I_FDIV d, pa, pb
        I_MOV32 ma, pa
        I_MOV32 mb, pb
        jsr fixdiv
        I_MOV32 d, mr
.endmacro

; ---- REU record access -----------------------------------------------------
; Table ids for rget/rput
T_OBJ   = 0      ; 128-byte thinker records (objects and movers)
T_LINE  = 1      ; 64
T_SIDE  = 2      ; 16
T_VERT  = 3      ; 8
T_SEG   = 4      ; 16
T_SSEC  = 5      ; 8
T_NODE  = 6      ; 32
T_SEC   = 7      ; 64
T_LBUF  = 8      ; 2   (sector line lists)
T_BLINK = 9      ; 2   (block object lists)
T_INFO  = 10     ; 64  (mobjinfo)
T_STATE = 11     ; 8
T_BMAP  = 12     ; 2   (blockmap words)
T_SINE  = 13     ; 4
T_ATAN  = 14     ; 4
T_TEXH  = 15     ; 2
T_THING = 16     ; 10  (map things)  -- multiply, not shift
T_REJ   = 17     ; 1
T_TANG  = 18     ; 4
T_DOOMED = 19    ; 1
T_TEXCOL = 20    ; 1
T_FLATCOL = 21   ; 1
T_SPRCOL = 22    ; 1
T_SCR = 23       ; 2 (setup scratch)
T_THINGS = 24    ; unused
T_VA2X = 25      ; 1 (renderer: view angle -> column)
T_VANG = 26      ; 8 (renderer: vertex angle cache)
T_SSEG = 27      ; 16 (sight: seg -> line ends, passable, sectors)

; read  len bytes of field f of record [idx] of table t into memory dst
;  idx is pa 16-bit variable
.macro RGET dst, t, idx, f, len
        lda idx
        ldx idx+1
        jsr rget
        .byte t, f, len
        .word dst
.endmacro
.macro RPUT t, idx, f, len, src
        lda idx
        ldx idx+1
        jsr rput
        .byte t, f, len
        .word src
.endmacro
; index in A/X already
.macro RGETAX dst, t, f, len
        jsr rget
        .byte t, f, len
        .word dst
.endmacro
.macro RPUTAX t, f, len, src
        jsr rput
        .byte t, f, len
        .word src
.endmacro
; constant index
.macro RGETI dst, t, idxv, f, len
        lda #<(idxv)
        ldx #>(idxv)
        jsr rget
        .byte t, f, len
        .word dst
.endmacro

; object field shortcuts
.macro OGET dst, idx, f, len
        RGET dst, T_OBJ, idx, f, len
.endmacro
.macro OPUT idx, f, len, src
        RPUT T_OBJ, idx, f, len, src
.endmacro

; ---- software stack (locals of re-entrant routines) -----------------------
; PUSHV var, n : push n bytes of var
.macro PUSHV v, n
        ldx #<(v)
        ldy #>(v)
        lda #n
        jsr sw_push
.endmacro
.macro POPV v, n
        ldx #<(v)
        ldy #>(v)
        lda #n
        jsr sw_pop
.endmacro

; ---- misc -------------------------------------------------------------------
.macro FATAL code
        lda #code
        jmp fatal
.endmacro

; ---- compact forms (see vm.s) ----
.macro MOV32 d, s
.if FAST
        I_MOV32 d, s
.else
        jsr x_mov32
        .word d, s
.endif
.endmacro
.macro MOV16 d, s
.if FAST
        I_MOV16 d, s
.else
        jsr x_mov16
        .word d, s
.endif
.endmacro
.macro LDI32 d, v
.if FAST
        I_LDI32 d, v
.else
        jsr x_ldi32
        .word d
        .dword v
.endif
.endmacro
.macro LDI16 d, v
.if FAST
        I_LDI16 d, v
.else
        jsr x_ldi16
        .word d, v
.endif
.endmacro
.macro CLR32 d
.if FAST
        I_CLR32 d
.else
        jsr x_clr32
        .word d
.endif
.endmacro
.macro CLR16 d
.if FAST
        I_CLR16 d
.else
        jsr x_clr16
        .word d
.endif
.endmacro
.macro ADD32 d, pa, pb
.if FAST
        I_ADD32 d, pa, pb
.else
        jsr x_add32
        .word d, pa, pb
.endif
.endmacro
.macro SUB32 d, pa, pb
.if FAST
        I_SUB32 d, pa, pb
.else
        jsr x_sub32
        .word d, pa, pb
.endif
.endmacro
.macro ADDI32 d, pa, v
.if FAST
        I_ADDI32 d, pa, v
.else
        jsr x_addi32
        .word d, pa
        .dword v
.endif
.endmacro
.macro SUBI32 d, pa, v
.if FAST
        I_SUBI32 d, pa, v
.else
        jsr x_addi32
        .word d, pa
        .dword -(v)
.endif
.endmacro
.macro ADD16 d, pa, pb
.if FAST
        I_ADD16 d, pa, pb
.else
        jsr x_add16
        .word d, pa, pb
.endif
.endmacro
.macro SUB16 d, pa, pb
.if FAST
        I_SUB16 d, pa, pb
.else
        jsr x_sub16
        .word d, pa, pb
.endif
.endmacro
.macro NEG32 d
.if FAST
        I_NEG32 d
.else
        jsr x_negto32
        .word d, d
.endif
.endmacro
.macro NEGTO32 d, s
.if FAST
        I_NEGTO32 d, s
.else
        jsr x_negto32
        .word d, s
.endif
.endmacro
.macro ASR32 d
.if FAST
        I_ASR32 d
.else
        jsr x_asr32
        .word d
.endif
.endmacro
.macro FTOI d, s
.if FAST
        I_FTOI d, s
.else
        jsr x_ftoi
        .word d, s
.endif
.endmacro
.macro ITOF16 d, s
.if FAST
        I_ITOF16 d, s
.else
        jsr x_itof16
        .word d, s
.endif
.endmacro
.macro SEXT16 d, s
.if FAST
        I_SEXT16 d, s
.else
        jsr x_sext16
        .word d, s
.endif
.endmacro
.macro ISZ32 d
.if FAST
        I_ISZ32 d
.else
        jsr x_isz32
        .word d
.endif
.endmacro
.macro SCMP32 pa, pb
.if FAST
        I_SCMP32 pa, pb
.else
        jsr x_scmp32
        .word pa, pb
.endif
.endmacro
.macro SCMPI32 pa, v
.if FAST
        I_SCMPI32 pa, v
.else
        jsr x_scmpi32
        .word pa
        .dword v
.endif
.endmacro
.macro UCMP32 pa, pb
.if FAST
        I_UCMP32 pa, pb
.else
        jsr x_ucmp32
        .word pa, pb
.endif
.endmacro
.macro UCMPI32 pa, v
.if FAST
        I_UCMPI32 pa, v
.else
        jsr x_ucmpi32
        .word pa
        .dword v
.endif
.endmacro
.macro EQ32 pa, pb
.if FAST
        I_EQ32 pa, pb
.else
        jsr x_eq32
        .word pa, pb
.endif
.endmacro
.macro FMUL d, pa, pb
.if FAST
        I_FMUL d, pa, pb
.else
        jsr x_fmul
        .word d, pa, pb
.endif
.endmacro
.macro FDIV d, pa, pb
.if FAST
        I_FDIV d, pa, pb
.else
        jsr x_fdiv
        .word d, pa, pb
.endif
.endmacro
.macro INC32 d
.if FAST
        I_INC32 d
.else
        jsr x_inc32
        .word d
.endif
.endmacro
