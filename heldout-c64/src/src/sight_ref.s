; reference copy of the first sight implementation (test build only)
; ---------------------------------------------------------------------------
; sight.s -- chapter 05 §13: P_CheckSight with the BSP walk
; ref_check_sight(ref_cs_t1 viewer, ref_cs_t2 seen) -> carry set = visible
; ---------------------------------------------------------------------------
.segment "OVL5"
ref_cs_t1:    .res 2
ref_cs_t2:    .res 2
ref_sg_buf:   .res 16      ; z, height, x, y of an object
ref_sg_zst:   .res 4       ; eye height
ref_sg_top:   .res 4
ref_sg_bot:   .res 4
ref_sg_t2x:   .res 4
ref_sg_t2y:   .res 4
ref_sg_sx:    .res 4       ; strace
ref_sg_sy:    .res 4
ref_sg_sdx:   .res 4
ref_sg_sdy:   .res 4
; divline for the side test
ref_dv_x:     .res 4
ref_dv_y:     .res 4
ref_dv_dx:    .res 4
ref_dv_dy:    .res 4
ref_sg_node:  .res 2
ref_sg_side:  .res 1
ref_sg_s1:    .res 1
ref_sg_n:     .res 2       ; segs left
ref_sg_seg:   .res 2
ref_sg_sbuf:  .res 8
ref_sg_line:  .res 2
ref_sg_valid: .res 2
ref_sg_tmp:   .res 4
ref_sg_sec:   .res 16
ref_sg_nb:    .res 16
.segment "OVL5"

ref_check_sight:
        ; reject table
        OGET ref_sg_buf, ref_cs_t1, MO_SECTOR, 2
        OGET ref_sg_buf+2, ref_cs_t2, MO_SECTOR, 2
        MOV16 ma, ref_sg_buf
        CLR16 ma+2
        MOV16 mb, numsectors
        CLR16 mb+2
        jsr imul32
        MOV16 ma, ref_sg_buf+2
        CLR16 ma+2
        ADD32 mr, mr, ma
        lda mr
        and #7
        tax
        LSR32 mr
        LSR32 mr
        LSR32 mr
        stx ref_sg_s1
        RGET ref_sg_tmp, T_REJ, mr, 0, 1
        ldx ref_sg_s1
        lda ref_sg_tmp
:       dex
        bmi :+
        lsr
        jmp :-
:       lsr
        bcc :+
        clc                     ; hidden
        rts
:       jsr inc_validcount
        OGET ref_sg_buf, ref_cs_t1, MO_X, 16          ; x y z momx (we need x,y,z)
        OGET ref_sg_tmp, ref_cs_t1, MO_HEIGHT, 4
        MOV32 ref_sg_sx, ref_sg_buf
        MOV32 ref_sg_sy, ref_sg_buf+4
        ; zstart = z + height - (height>>2)
        ADD32 ref_sg_zst, ref_sg_buf+8, ref_sg_tmp
        ASR32 ref_sg_tmp
        ASR32 ref_sg_tmp
        SUB32 ref_sg_zst, ref_sg_zst, ref_sg_tmp
        OGET ref_sg_buf, ref_cs_t2, MO_X, 16
        OGET ref_sg_tmp, ref_cs_t2, MO_HEIGHT, 4
        MOV32 ref_sg_t2x, ref_sg_buf
        MOV32 ref_sg_t2y, ref_sg_buf+4
        ADD32 ref_sg_top, ref_sg_buf+8, ref_sg_tmp
        SUB32 ref_sg_top, ref_sg_top, ref_sg_zst
        SUB32 ref_sg_bot, ref_sg_buf+8, ref_sg_zst
        SUB32 ref_sg_sdx, ref_sg_t2x, ref_sg_sx
        SUB32 ref_sg_sdy, ref_sg_t2y, ref_sg_sy
        ISZ16 numnodes
        bne :+
        lda #0
        tax
        jmp ref_cross_subsector
:       SUB16 ref_sg_node, numnodes, one16
        jmp ref_cross_bsp

; recursive: ref_sg_node = child value -> carry
ref_cross_bsp:
        lda ref_sg_node+1
        bpl @node
        and #$7f
        tax
        lda ref_sg_node
        jmp ref_cross_subsector       ; (-1 can't happen with nodes present)
@node:  RGET nd_buf, T_NODE, ref_sg_node, 0, 28
        ; divline from node
        ITOF16 ref_dv_x, nd_buf+ND_X
        ITOF16 ref_dv_y, nd_buf+ND_Y
        ITOF16 ref_dv_dx, nd_buf+ND_DX
        ITOF16 ref_dv_dy, nd_buf+ND_DY
        MOV32 px, ref_sg_sx
        MOV32 py, ref_sg_sy
        jsr ref_divline_side
        cmp #2
        bne :+
        lda #0
:       sta ref_sg_side
        ; push node id and side
        PUSHV ref_sg_node, 3
        lda ref_sg_side
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta ref_sg_node
        lda nd_buf+ND_CHILD+1,x
        sta ref_sg_node+1
        jsr ref_cross_bsp
        POPV ref_sg_node, 3
        bcs :+
        rts
:       RGET nd_buf, T_NODE, ref_sg_node, 0, 28
        ITOF16 ref_dv_x, nd_buf+ND_X
        ITOF16 ref_dv_y, nd_buf+ND_Y
        ITOF16 ref_dv_dx, nd_buf+ND_DX
        ITOF16 ref_dv_dy, nd_buf+ND_DY
        MOV32 px, ref_sg_t2x
        MOV32 py, ref_sg_t2y
        jsr ref_divline_side
        cmp ref_sg_side
        bne :+
        sec
        rts
:       lda ref_sg_side
        eor #1
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta ref_sg_node
        lda nd_buf+ND_CHILD+1,x
        sta ref_sg_node+1
        jmp ref_cross_bsp

; P_DivlineSide(px, py, dv_*) -> A = 0 front, 1 back, 2 on
ref_divline_side:
        ISZ32 ref_dv_dx
        bne @nv
        EQ32 px, ref_dv_x
        bne :+
        lda #2
        rts
:       BGT32 px, ref_dv_x, @gt
        ; x <= node x: return dy > 0
        SCMPI32 ref_dv_dy, 1
        jmi @zero
        jpl @one
@gt:    lda ref_dv_dy+3            ; dy < 0
        jmi @one
        jpl @zero
@nv:    ISZ32 ref_dv_dy
        bne @diag
        EQ32 px, ref_dv_y           ; original mistake: x compared with y
        bne :+
        lda #2
        rts
:       BGT32 py, ref_dv_y, @gt2
        lda ref_dv_dx+3             ; dx < 0
        jmi @one
        jpl @zero
@gt2:   SCMPI32 ref_dv_dx, 1        ; dx > 0
        jmi @zero
        jpl @one
@diag:  ; left = (ref_dv_dy>>16) * ((px-ref_dv_x)>>16) ; right = ((py-ref_dv_y)>>16) * (ref_dv_dx>>16)
        SUB32 mu_t, px, ref_dv_x
        FTOI ma, mu_t
        FTOI mb, ref_dv_dy
        jsr imul32
        MOV32 mu_t2, mr
        SUB32 mu_t, py, ref_dv_y
        FTOI ma, mu_t
        FTOI mb, ref_dv_dx
        jsr imul32
        ; right in mr, left in mu_t2
        EQ32 mr, mu_t2
        bne :+
        lda #2
        rts
:       BLT32 mr, mu_t2, @zero
@one:   lda #1
        rts
@zero:  lda #0
        rts

; P_CrossSubsector(A/X) -> carry
ref_cross_subsector:
        sta ref_sg_tmp
        stx ref_sg_tmp+1
        RGET ref_sg_sbuf, T_SSEC, ref_sg_tmp, 0, 4    ; num, first
        MOV16 ref_sg_n, ref_sg_sbuf+SS_NUM
        MOV16 ref_sg_seg, ref_sg_sbuf+SS_FIRST
@loop:  ISZ16 ref_sg_n
        bne :+
        sec
        rts
:       RGET ref_sg_line, T_SEG, ref_sg_seg, SG_LINE, 2
        INC16 ref_sg_seg
        DEC16 ref_sg_n
        RGET ref_sg_valid, T_LINE, ref_sg_line, LN_VALID, 2
        EQ16 ref_sg_valid, validcount
        beq @loop
        RPUT T_LINE, ref_sg_line, LN_VALID, 2, validcount
        MOV16 lnid, ref_sg_line
        jsr ln_fetch
        ; strace as divline
        MOV32 ref_dv_x, ref_sg_sx
        MOV32 ref_dv_y, ref_sg_sy
        MOV32 ref_dv_dx, ref_sg_sdx
        MOV32 ref_dv_dy, ref_sg_sdy
        MOV32 px, LB+LN_V1X
        MOV32 py, LB+LN_V1Y
        jsr ref_divline_side
        sta ref_sg_s1
        MOV32 px, LB+LN_V2X
        MOV32 py, LB+LN_V2Y
        jsr ref_divline_side
        cmp ref_sg_s1
        jeq @loop
        MOV32 ref_dv_x, LB+LN_V1X
        MOV32 ref_dv_y, LB+LN_V1Y
        MOV32 ref_dv_dx, LB+LN_DX
        MOV32 ref_dv_dy, LB+LN_DY
        MOV32 px, ref_sg_sx
        MOV32 py, ref_sg_sy
        jsr ref_divline_side
        sta ref_sg_s1
        MOV32 px, ref_sg_t2x
        MOV32 py, ref_sg_t2y
        jsr ref_divline_side
        cmp ref_sg_s1
        jeq @loop
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        jeq @blk
        lda LB+LN_SIDE1+1
        jmi @blk
        RGET ref_sg_sec, T_SEC, LB+LN_FRONT, SC_FLOOR, 8
        RGET ref_sg_nb, T_SEC, LB+LN_BACK, SC_FLOOR, 8
        ldx #7
:       lda ref_sg_sec,x
        cmp ref_sg_nb,x
        bne @diff
        dex
        bpl :-
        jmp @loop
@diff:  ; opentop = min ceil -> ref_sg_sec+8, openbottom = max floor -> ref_sg_sec+12
        MOV32 ref_sg_sec+8, ref_sg_sec+4
        BLT32 ref_sg_sec+4, ref_sg_nb+4, :+
        MOV32 ref_sg_sec+8, ref_sg_nb+4
:       MOV32 ref_sg_sec+12, ref_sg_sec
        BGT32 ref_sg_sec, ref_sg_nb, :+
        MOV32 ref_sg_sec+12, ref_sg_nb
:       BLT32 ref_sg_sec+12, ref_sg_sec+8, :+
@blk:   clc
        rts
:       ; frac = InterceptVector2(strace, divl)
        MOV32 tr_x, ref_sg_sx
        MOV32 tr_y, ref_sg_sy
        MOV32 tr_dx, ref_sg_sdx
        MOV32 tr_dy, ref_sg_sdy
        MOV32 dl_x, LB+LN_V1X
        MOV32 dl_y, LB+LN_V1Y
        MOV32 dl_dx, LB+LN_DX
        MOV32 dl_dy, LB+LN_DY
        jsr intercept_vector
        MOV32 ref_sg_tmp, mr
        EQ32 ref_sg_sec, ref_sg_nb
        beq @cf
        SUB32 ma, ref_sg_sec+12, ref_sg_zst
        MOV32 mb, ref_sg_tmp
        jsr fixdiv
        BLE32 mr, ref_sg_bot, @cf
        MOV32 ref_sg_bot, mr
@cf:    EQ32 ref_sg_sec+4, ref_sg_nb+4
        beq @cmp
        SUB32 ma, ref_sg_sec+8, ref_sg_zst
        MOV32 mb, ref_sg_tmp
        jsr fixdiv
        BGE32 mr, ref_sg_top, @cmp
        MOV32 ref_sg_top, mr
@cmp:   JLE32 ref_sg_top, ref_sg_bot, @blk
        jmp @loop
