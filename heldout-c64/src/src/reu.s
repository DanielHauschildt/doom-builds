; ---------------------------------------------------------------------------
; reu.s -- REU DMA, record accessors, current-object cache, software stack
; ---------------------------------------------------------------------------
REU_CMD  = $DF01
REU_C64L = $DF02
REU_C64H = $DF03
REU_RL   = $DF04
REU_RM   = $DF05
REU_RB   = $DF06
REU_LENL = $DF07
REU_LENH = $DF08
REU_CTRL = $DF0A
CMD_STASH = $90          ; C64 -> REU
CMD_FETCH = $91          ; REU -> C64

.segment "ZEROPAGE"
ipp:     .res 2          ; inline parameter pointer
rx_dst:  .res 2
rx_ix:   .res 3
rx_fld:  .res 1
rx_len:  .res 1
rx_tbl:  .res 1
reu_a:   .res 3          ; bulk: REU address
reu_c:   .res 2          ; bulk: C64 address
reu_n:   .res 2          ; bulk: length
ssp:     .res 2          ; software stack pointer
curid:   .res 2          ; object cached in CUR (0 none)

.segment "BSS"
CUR:     .res 128        ; cached object record
tb_lo:   .res 32
tb_mid:  .res 32
tb_bank: .res 32
tb_shift:.res 32

.segment "CODE"

; ---- bulk transfers: reu_a, reu_c, reu_n -------------------------------------
reu_fetch:
        lda #CMD_FETCH
        bne reu_bulk
reu_stash:
        lda #CMD_STASH
reu_bulk:
        pha
        lda reu_c
        sta REU_C64L
        lda reu_c+1
        sta REU_C64H
        lda reu_a
        sta REU_RL
        lda reu_a+1
        sta REU_RM
        lda reu_a+2
        sta REU_RB
        lda reu_n
        sta REU_LENL
        lda reu_n+1
        sta REU_LENH
        lda #0
        sta REU_CTRL
        pla
        sta REU_CMD
        rts

; fill REU range reu_a.. with zero, length reu_n (16 bit, >0); reu_a ends
; after the range (one DMA reading a fixed C64 address)
reu_zero:
        lda #0
        sta reu_zb
        lda #<reu_zb
        sta REU_C64L
        lda #>reu_zb
        sta REU_C64H
        lda reu_a
        sta REU_RL
        lda reu_a+1
        sta REU_RM
        lda reu_a+2
        sta REU_RB
        lda reu_n
        sta REU_LENL
        lda reu_n+1
        sta REU_LENH
        lda #$80
        sta REU_CTRL
        lda #CMD_STASH
        sta REU_CMD
        lda #0
        sta REU_CTRL
        lda REU_RL
        sta reu_a
        lda REU_RM
        sta reu_a+1
        lda REU_RB
        sta reu_a+2
        rts
.segment "BSS"
reu_zb: .res 1
.segment "CODE"

; ---- inline parameter fetch for rget/rput ---------------------------------
; on entry A/X = index; stack top = return address-1 of caller's jsr
; inline: table, field, len, dst(lo,hi)
rx_params:
        sta rx_ix
        stx rx_ix+1
        ; our own return address is on top; the caller's is below
        tsx
        lda $0103,x
        sta ipp
        clc
        adc #5
        sta $0103,x
        lda $0104,x
        sta ipp+1
        adc #0
        sta $0104,x
        ldy #1
        lda (ipp),y
        sta rx_tbl
        iny
        lda (ipp),y
        sta rx_fld
        iny
        lda (ipp),y
        sta rx_len
        iny
        lda (ipp),y
        sta rx_dst
        iny
        lda (ipp),y
        sta rx_dst+1
        rts

; compute REU address of record rx_ix, table rx_tbl, field rx_fld into REU regs
rx_addr:
        ldx rx_tbl
        lda #0
        sta rx_ix+2
        ldy tb_shift,x
        beq @ns
        cpy #4
        bcs @big
@sh:    asl rx_ix
        rol rx_ix+1
        rol rx_ix+2
        dey
        bne @sh
        beq @ns
@big:   ; shift left 8, then right 8-shift
        lda rx_ix+1
        sta rx_ix+2
        lda rx_ix
        sta rx_ix+1
        lda #0
        cpy #7
        beq @r1
        cpy #6
        beq @r2
        cpy #5
        beq @r3
        lsr rx_ix+2
        ror rx_ix+1
        ror a
@r3:    lsr rx_ix+2
        ror rx_ix+1
        ror a
@r2:    lsr rx_ix+2
        ror rx_ix+1
        ror a
@r1:    lsr rx_ix+2
        ror rx_ix+1
        ror a
        sta rx_ix
@ns:    clc
        lda rx_ix
        adc rx_fld
        sta rx_ix
        bcc :+
        inc rx_ix+1
        bne :+
        inc rx_ix+2
:       clc
        lda rx_ix
        adc tb_lo,x
        sta REU_RL
        lda rx_ix+1
        adc tb_mid,x
        sta REU_RM
        lda rx_ix+2
        adc tb_bank,x
        sta REU_RB
        lda rx_dst
        sta REU_C64L
        lda rx_dst+1
        sta REU_C64H
        lda rx_len
        sta REU_LENL
        lda #0
        sta REU_LENH
        sta REU_CTRL
        rts

; true (Z clear -> branch to redirect) if table 0 and index == curid
.macro RX_ISCUR lbl
        lda rx_tbl
        bne :+
        lda rx_ix
        cmp curid
        bne :+
        lda rx_ix+1
        cmp curid+1
        bne :+
        lda curid
        ora curid+1
        bne lbl
:
.endmacro

; variable-parameter entries: rx_tbl, rx_fld, rx_len, rx_dst set by the caller, A/X = index
rget_v:
        sta rx_ix
        stx rx_ix+1
        jmp rget_go
rput_v:
        sta rx_ix
        stx rx_ix+1
        jmp rput_go
rget:
        jsr rx_params
rget_go:
        RX_ISCUR @cur
        jsr rx_addr
        lda #CMD_FETCH
        sta REU_CMD
        rts
@cur:   ldx rx_fld
        ldy #0
@cp:    lda CUR,x
        sta (rx_dst),y
        inx
        iny
        cpy rx_len
        bne @cp
        rts

rput:
        jsr rx_params
rput_go:
        RX_ISCUR @cur
        jsr rx_addr
        lda #CMD_STASH
        sta REU_CMD
        rts
@cur:   ldx rx_fld
        ldy #0
@cp:    lda (rx_dst),y
        sta CUR,x
        inx
        iny
        cpy rx_len
        bne @cp
        rts

; ---- object REU address: reu_a = REU_OBJ + (A/X)*128 ------------------------
obj_addr:
        sta reu_a+1     ; temp
        stx reu_a+2
        lda #0
        lsr reu_a+2
        ror reu_a+1
        ror a
        sta reu_a
        lda reu_a+2
        clc
        adc #<(REU_OBJ >> 16)
        sta reu_a+2
        rts

; load object A/X into CUR (does not flush the old one)
cur_load:
        sta curid
        stx curid+1
        ora curid+1
        beq @none
        lda curid
        jsr obj_addr
        lda #<CUR
        sta reu_c
        lda #>CUR
        sta reu_c+1
        lda #128
        sta reu_n
        lda #0
        sta reu_n+1
        jmp reu_fetch
@none:  rts

; write CUR back to the REU
cur_flush:
        lda curid
        ora curid+1
        beq @none
        lda curid
        ldx curid+1
        jsr obj_addr
        lda #<CUR
        sta reu_c
        lda #>CUR
        sta reu_c+1
        lda #128
        sta reu_n
        lda #0
        sta reu_n+1
        jmp reu_stash
@none:  rts

; make object A/X the current one, remember the previous on the sw stack
cur_push:
        pha
        txa
        pha
        PUSHV curid, 2
        pla
        tax
        pla
        cmp curid
        bne @sw
        cpx curid+1
        bne @sw
        rts
@sw:    pha
        txa
        pha
        jsr cur_flush
        pla
        tax
        pla
        jmp cur_load

cur_pop:
        MOV16 cp_tmp, curid
        POPV curid, 2
        lda curid
        cmp cp_tmp
        bne @sw
        lda curid+1
        cmp cp_tmp+1
        bne @sw
        rts
@sw:    MOV16 cp_new, curid
        MOV16 curid, cp_tmp
        jsr cur_flush
        lda cp_new
        ldx cp_new+1
        jmp cur_load

.segment "BSS"
cp_tmp: .res 2
cp_new: .res 2
.segment "CODE"

; ---- software stack ------------------------------------------------------------
; X/Y = address, A = count
sw_push:                        ; (keeps the carry of the caller)
        php
        stx ipp
        sty ipp+1
        sta sw_n
        tay
        dey
@lp:    lda (ipp),y
        sta (ssp),y
        dey
        bpl @lp
        clc
        lda ssp
        adc sw_n
        sta ssp
        bcc :+
        inc ssp+1
:       lda ssp+1
        cmp #>SWSTACK_END
        bcc :+
        lda #1
        jmp fatal
:       plp
        rts

sw_pop:                         ; (keeps the carry of the caller)
        php
        stx ipp
        sty ipp+1
        sta sw_n
        sec
        lda ssp
        sbc sw_n
        sta ssp
        bcs :+
        dec ssp+1
:       ldy sw_n
        dey
@lp:    lda (ssp),y
        sta (ipp),y
        dey
        bpl @lp
        plp
        rts

.segment "BSS"
sw_n:   .res 1
.segment "CODE"

; ---- table setup for static tables ----------------------------------------------
; X = table, A/Y/reu_a+2 not used: call with values in tb_* directly
.macro SETTAB t, base, shift
        lda #<(base)
        sta tb_lo+t
        lda #>(base)
        sta tb_mid+t
        lda #<((base) >> 16)
        sta tb_bank+t
        lda #shift
        sta tb_shift+t
.endmacro

init_tables:
        SETTAB T_OBJ, REU_OBJ, 7
        SETTAB T_INFO, REU_INFO, 6
        SETTAB T_STATE, REU_STATES, 3
        SETTAB T_SINE, REU_SINE, 2
        SETTAB T_ATAN, REU_ATAN, 2
        SETTAB T_TEXH, REU_TEXH, 1
        SETTAB T_TANG, REU_TANG, 2
        SETTAB T_DOOMED, REU_DOOMED, 0
        SETTAB T_TEXCOL, REU_TEXCOL, 0
        SETTAB T_FLATCOL, REU_FLATCOL, 0
        SETTAB T_SPRCOL, REU_SPRCOL, 0
        SETTAB T_VA2X, REU_VA2X, 0
        SETTAB T_VANG, $9D0000, 3
        rts
