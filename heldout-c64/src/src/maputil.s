; ---------------------------------------------------------------------------
; maputil.s -- chapter 05 §1, §2, §7: side tests, openings, links, iterators, traces
; ---------------------------------------------------------------------------
.segment "ZEROPAGE"
px:      .res 4          ; point for side tests
py:      .res 4
it_func: .res 2          ; iterator callback
.segment "BSS"
LB:      .res 64         ; current line record
lnid:    .res 2
validcount: .res 2
opentop:    .res 4
openbottom: .res 4
openrange:  .res 4
lowfloor:   .res 4
mu_t:       .res 4
mu_t2:      .res 4
mu_sec:     .res 2
mu_sec2:    .res 2
mu_f:       .res 8
; trace / divline
tr_x:   .res 4
tr_y:   .res 4
tr_dx:  .res 4
tr_dy:  .res 4
dl_x:   .res 4
dl_y:   .res 4
dl_dx:  .res 4
dl_dy:  .res 4
.segment "CODE"

ln_fetch:
        RGET LB, T_LINE, lnid, 0, 64
        rts

; ---- P_PointOnLineSide(px, py, LB) -> A (0 front, 1 back) -------------------
point_on_line_side:
        ISZ32 LB+LN_DX
        bne @nv
        BLE32 px, LB+LN_V1X, @le
        ; x > v1x: return dy < 0
        lda LB+LN_DY+3
        jmi @one
        jmp @zero
@le:    ; return dy > 0
        SCMPI32 LB+LN_DY, 1
        jpl @one
        jmp @zero
@nv:    ISZ32 LB+LN_DY
        bne @diag
        BLE32 py, LB+LN_V1Y, @le2
        ; y > v1y: return dx > 0
        SCMPI32 LB+LN_DX, 1
        jpl @one
        jmp @zero
@le2:   lda LB+LN_DX+3
        jmi @one
        jmp @zero
@diag:  ; left = (dy>>16) (x) (x - v1x) ; right = (y - v1y) (x) (dx>>16)
        FTOI ma, LB+LN_DY
        SUB32 mb, px, LB+LN_V1X
        jsr fixmul
        MOV32 mu_f, mr
        SUB32 ma, py, LB+LN_V1Y
        FTOI mb, LB+LN_DX
        jsr fixmul
        ; right < left -> 0
        BLT32 mr, mu_f, @zero
@one:   lda #1
        rts
@zero:  lda #0
        rts

; ---- P_BoxOnLineSide(tmbox, LB) -> A = 0, 1 or $ff -----------------------------
; box in bx_top, bx_bottom, bx_left, bx_right
.segment "BSS"
bx_top:    .res 4
bx_bottom: .res 4
bx_left:   .res 4
bx_right:  .res 4
bol_p1:    .res 1
.segment "CODE"
box_on_line_side:
        lda LB+LN_SLOPE
        cmp #ST_HORIZONTAL
        bne @nh
        ; p1 = top > v1y ; p2 = bottom > v1y
        ldx #0
        BLE32 bx_top, LB+LN_V1Y, :+
        inx
:       stx bol_p1
        ldx #0
        BLE32 bx_bottom, LB+LN_V1Y, :+
        inx
:       txa
        ldx LB+LN_DX+3
        jpl @cmp
        eor #1
        tax
        lda bol_p1
        eor #1
        sta bol_p1
        txa
        jmp @cmp
@nh:    cmp #ST_VERTICAL
        bne @nvv
        ; p1 = right < v1x ; p2 = left < v1x
        ldx #0
        BGE32 bx_right, LB+LN_V1X, :+
        inx
:       stx bol_p1
        ldx #0
        BGE32 bx_left, LB+LN_V1X, :+
        inx
:       txa
        ldx LB+LN_DY+3
        jpl @cmp
        eor #1
        tax
        lda bol_p1
        eor #1
        sta bol_p1
        txa
        jmp @cmp
@nvv:   cmp #ST_POSITIVE
        bne @neg
        MOV32 px, bx_left
        MOV32 py, bx_top
        jsr point_on_line_side
        sta bol_p1
        MOV32 px, bx_right
        MOV32 py, bx_bottom
        jsr point_on_line_side
        jmp @cmp
@neg:   MOV32 px, bx_right
        MOV32 py, bx_top
        jsr point_on_line_side
        sta bol_p1
        MOV32 px, bx_left
        MOV32 py, bx_bottom
        jsr point_on_line_side
@cmp:   cmp bol_p1
        beq @r
        lda #$ff
@r:     rts

; ---- P_PointOnDivlineSide(px, py, dl_*) -> A ----------------------------------
point_on_divline_side:
        ISZ32 dl_dx
        bne @nv
        BLE32 px, dl_x, @le
        lda dl_dy+3
        jmi @one
        jmp @zero
@le:    SCMPI32 dl_dy, 1
        jpl @one
        jmp @zero
@nv:    ISZ32 dl_dy
        bne @diag
        BLE32 py, dl_y, @le2
        SCMPI32 dl_dx, 1
        jpl @one
        jmp @zero
@le2:   lda dl_dx+3
        jmi @one
        jmp @zero
@diag:  SUB32 mu_t, px, dl_x          ; dx
        SUB32 mu_t2, py, dl_y         ; dy
        lda dl_dy+3
        eor dl_dx+3
        eor mu_t+3
        eor mu_t2+3
        bpl @prod
        lda dl_dy+3
        eor mu_t+3
        bmi @one
        jmp @zero
@prod:  ; left = (line dy >> 8) (x) (dx >> 8)
        jsr @sh8a
        jsr fixmul
        MOV32 mu_f, mr
        ; right = (dy >> 8) (x) (line dx >> 8)
        MOV32 ma, mu_t2
        jsr asr8_ma
        MOV32 mb, dl_dx
        jsr asr8_mb
        jsr fixmul
        BLT32 mr, mu_f, @zero
@one:   lda #1
        rts
@zero:  lda #0
        rts
@sh8a:  MOV32 ma, dl_dy
        jsr asr8_ma
        MOV32 mb, mu_t
        jmp asr8_mb

; arithmetic >> 8 of ma / mb
asr8_ma:
        lda ma+1
        sta ma
        lda ma+2
        sta ma+1
        lda ma+3
        sta ma+2
        ldx #0
        cmp #$80
        bcc :+
        dex
:       stx ma+3
        rts
asr8_mb:
        lda mb+1
        sta mb
        lda mb+2
        sta mb+1
        lda mb+3
        sta mb+2
        ldx #0
        cmp #$80
        bcc :+
        dex
:       stx mb+3
        rts

; ---- P_InterceptVector(trace = tr_*, line = dl_*) -> mr (frac) -------------
intercept_vector:
        ; den = (dl_dy>>8) (x) tr_dx - (dl_dx>>8) (x) tr_dy
        MOV32 ma, dl_dy
        jsr asr8_ma
        MOV32 mb, tr_dx
        jsr fixmul
        MOV32 mu_f, mr
        MOV32 ma, dl_dx
        jsr asr8_ma
        MOV32 mb, tr_dy
        jsr fixmul
        SUB32 mu_f, mu_f, mr
        ISZ32 mu_f
        bne :+
        CLR32 mr
        rts
:       ; num = ((dl_x - tr_x)>>8) (x) dl_dy + ((tr_y - dl_y)>>8) (x) dl_dx
        SUB32 ma, dl_x, tr_x
        jsr asr8_ma
        MOV32 mb, dl_dy
        jsr fixmul
        MOV32 mu_f+4, mr
        SUB32 ma, tr_y, dl_y
        jsr asr8_ma
        MOV32 mb, dl_dx
        jsr fixmul
        ADD32 ma, mu_f+4, mr
        MOV32 mb, mu_f
        jmp fixdiv

; ---- P_LineOpening(LB) ---------------------------------------------------------
line_opening:
        lda LB+LN_SIDE1+1
        bpl :+
        CLR32 openrange
        rts
:       RGET mu_f, T_SEC, LB+LN_FRONT, SC_FLOOR, 8     ; floor, ceil
        RGET mu_t, T_SEC, LB+LN_BACK, SC_FLOOR, 8      ; mu_t floor, mu_t2 ceil
        BLT32 mu_f+4, mu_t2, @ft
        MOV32 opentop, mu_t2
        jmp @b
@ft:    MOV32 opentop, mu_f+4
@b:     BGT32 mu_f, mu_t, @fb
        MOV32 openbottom, mu_t
        MOV32 lowfloor, mu_f
        jmp @r
@fb:    MOV32 openbottom, mu_f
        MOV32 lowfloor, mu_t
@r:     SUB32 openrange, opentop, openbottom
        rts

; ---- R_PointInSubsector(px, py) -> pis_ss, pis_sec -------------------------------
.segment "BSS"
pis_node: .res 2
pis_ss:   .res 2
pis_sec:  .res 2
nd_buf:   .res 28
.segment "CODE"
point_in_subsector:
        ISZ16 numnodes
        bne :+
        CLR16 pis_ss
        jmp @found
:       SUB16 pis_node, numnodes, one16
@lp:    lda pis_node+1
        bmi @ss
        RGET nd_buf, T_NODE, pis_node, 0, 8
        RGET nd_buf+ND_CHILD, T_NODE, pis_node, ND_CHILD, 4
        jsr node_side           ; A = side
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta pis_node
        lda nd_buf+ND_CHILD+1,x
        sta pis_node+1
        jmp @lp
@ss:    lda pis_node
        sta pis_ss
        lda pis_node+1
        and #$7f
        sta pis_ss+1
@found: RGET pis_sec, T_SSEC, pis_ss, SS_SECTOR, 2
        rts
one16:  .word 1

; R_PointOnSide(px, py, node in nd_buf (int16 x,y,dx,dy)) -> A
.segment "BSS"
nd_x:  .res 4
nd_y:  .res 4
nd_dx: .res 4
nd_dy: .res 4
.segment "CODE"
node_side:
        ITOF16 nd_x, nd_buf+ND_X
        ITOF16 nd_y, nd_buf+ND_Y
        ISZ16 nd_buf+ND_DX
        bne @nv
        BLE32 px, nd_x, @le
        lda nd_buf+ND_DY+1      ; dy < 0
        jmi @one
        jmp @zero
@le:    SCMP16 zero16, nd_buf+ND_DY     ; 0 < dy
        jmi @one
        jmp @zero
@nv:    ISZ16 nd_buf+ND_DY
        bne @diag
        BLE32 py, nd_y, @le2
        SCMP16 zero16, nd_buf+ND_DX     ; dx > 0
        jmi @one
        jmp @zero
@le2:   lda nd_buf+ND_DX+1
        jmi @one
        jmp @zero
@diag:  SUB32 mu_t, px, nd_x
        SUB32 mu_t2, py, nd_y
        lda nd_buf+ND_DY+1
        eor nd_buf+ND_DX+1
        eor mu_t+3
        eor mu_t2+3
        bpl @prod
        lda nd_buf+ND_DY+1
        eor mu_t+3
        jmi @one
        jmp @zero
@prod:  SEXT16 ma, nd_buf+ND_DY
        MOV32 mb, mu_t
        jsr fixmul
        MOV32 mu_f, mr
        MOV32 ma, mu_t2
        SEXT16 mb, nd_buf+ND_DX
        jsr fixmul
        BLT32 mr, mu_f, @zero
@one:   lda #1
        rts
@zero:  lda #0
        rts
zero16: .word 0

; ---- block coordinates ------------------------------------------------------------
; A/X (lo/hi 16 bit signed) = (v - org) >> 23 ; v in mu_t, org address in ipp-style:
; blk_x: mu_t = x -> bk_x ; blk_y: mu_t = y -> bk_y
.segment "BSS"
bk_x: .res 2
bk_y: .res 2
bk_cell: .res 2
.segment "CODE"
blk_of_x:
        SUB32 mu_t, mu_t, bmaporgx
        jmp blk23
blk_of_y:
        SUB32 mu_t, mu_t, bmaporgy
blk23:  lda mu_t+2
        asl
        lda mu_t+3
        rol
        tay
        lda #0
        bcc :+
        lda #$ff
:       tax
        tya
        rts

; carry set if (bk_x, bk_y) inside the grid; bk_cell = y*w + x
blk_valid:
        lda bk_x+1
        bmi @no
        lda bk_y+1
        bmi @no
        SCMP16 bk_x, bmapwidth
        bpl @no
        SCMP16 bk_y, bmapheight
        bpl @no
        ; cell = y*w + x
        MOV16 ma, bk_y
        CLR16 ma+2
        MOV16 mb, bmapwidth
        CLR16 mb+2
        jsr imul32
        ADD16 bk_cell, mr, bk_x
        jmp blk_cellchk
@no:    clc
        rts
.pushseg
.segment "HICODE"
; after a crossing overflow (chapter 05 §14.2) cell numbers can lie beyond the
; map's grid; such cells contain nothing
blk_cellchk:
        lda bk_cell
        cmp numcells
        lda bk_cell+1
        sbc numcells+1
        bcs :+                  ; bk_cell >= numcells: nothing there
        sec
        rts
:       clc
        rts
; crossings from the 131st on (chapter 05 §14.2); A = count, X = index
ic_over:
        ldy ickind,x
        cmp #131
        bne :+
        sty openbottom
        jmp @z3
:       cmp #143
        bne :+
        sty bulletslope
        lda #0
        sta bulletslope+1
        sta bulletslope+2
        sta bulletslope+3
        rts
:       cmp #148
        bne :+
        sty bmapwidth
        lda #0
        sta bmapwidth+1
        rts
:       cmp #149
        bne :+
        sty bmaporgy
        lda #0
        sta bmaporgy+1
        sta bmaporgy+2
        sta bmaporgy+3
        ldx #3
@c:     lda mr,x
        sta bmaporgx,x
        dex
        bpl @c
        rts
:       cmp #150
        bne @r
        lda mr+2                ; rows = fraction, kept below 32768
        ora mr+3
        bne @big
        lda mr+1
        bmi @big
        sta bmapheight+1
        lda mr
        sta bmapheight
        rts
@big:   lda #$ff
        sta bmapheight
        lda #$7f
        sta bmapheight+1
@r:     rts
@z3:    lda #0
        sta openbottom+1
        sta openbottom+2
        sta openbottom+3
        rts
.popseg

; ---- P_UnsetThingPosition / P_SetThingPosition (object id in ul_id) ---------------
.segment "BSS"
ul_id:    .res 2
ul_buf:   .res 16       ; x(4) y(4) ... reading helpers
ul_flags: .res 4
ul_snext: .res 2
ul_sprev: .res 2
ul_bnext: .res 2
ul_bprev: .res 2
ul_head:  .res 2
.segment "CODE"
unset_thing_position:
        OGET ul_flags, ul_id, MO_FLAGS, 4
        lda ul_flags
        and #MF_NOT_IN_SECTOR_LIST
        bne @blk
        OGET ul_snext, ul_id, MO_SNEXT, 4      ; snext, sprev
        ISZ16 ul_snext
        beq :+
        OPUT ul_snext, MO_SPREV, 2, ul_sprev
:       ISZ16 ul_sprev
        beq :+
        OPUT ul_sprev, MO_SNEXT, 2, ul_snext
        jmp @blk
:       OGET mu_sec, ul_id, MO_SECTOR, 2
        RPUT T_SEC, mu_sec, SC_THINGS, 2, ul_snext
@blk:   lda ul_flags
        and #MF_NOT_IN_BLOCKMAP
        bne @done
        OGET ul_bnext, ul_id, MO_BNEXT, 4      ; bnext, bprev
        ISZ16 ul_bnext
        beq :+
        OPUT ul_bnext, MO_BPREV, 2, ul_bprev
:       ISZ16 ul_bprev
        beq :+
        OPUT ul_bprev, MO_BNEXT, 2, ul_bnext
        rts
:       OGET mu_t, ul_id, MO_X, 4
        jsr blk_of_x
        sta bk_x
        stx bk_x+1
        OGET mu_t, ul_id, MO_Y, 4
        jsr blk_of_y
        sta bk_y
        stx bk_y+1
        jsr blk_valid
        bcc @done
        RPUT T_BLINK, bk_cell, 0, 2, ul_bnext
@done:  rts

set_thing_position:
        OGET px, ul_id, MO_X, 8           ; px, py adjacent in zp
        jsr point_in_subsector
        OPUT ul_id, MO_SUBSEC, 2, pis_ss
        OPUT ul_id, MO_SECTOR, 2, pis_sec
        OGET ul_flags, ul_id, MO_FLAGS, 4
        lda ul_flags
        and #MF_NOT_IN_SECTOR_LIST
        bne @blk
        CLR16 ul_sprev
        OPUT ul_id, MO_SPREV, 2, ul_sprev
        RGET ul_head, T_SEC, pis_sec, SC_THINGS, 2
        OPUT ul_id, MO_SNEXT, 2, ul_head
        ISZ16 ul_head
        beq :+
        OPUT ul_head, MO_SPREV, 2, ul_id
:       RPUT T_SEC, pis_sec, SC_THINGS, 2, ul_id
@blk:   lda ul_flags
        and #MF_NOT_IN_BLOCKMAP
        jne @done
        MOV32 mu_t, px
        jsr blk_of_x
        sta bk_x
        stx bk_x+1
        MOV32 mu_t, py
        jsr blk_of_y
        sta bk_y
        stx bk_y+1
        jsr blk_valid
        bcc @out
        CLR16 ul_bprev
        OPUT ul_id, MO_BPREV, 2, ul_bprev
        RGET ul_head, T_BLINK, bk_cell, 0, 2
        OPUT ul_id, MO_BNEXT, 2, ul_head
        ISZ16 ul_head
        beq :+
        OPUT ul_head, MO_BPREV, 2, ul_id
:       RPUT T_BLINK, bk_cell, 0, 2, ul_id
        rts
@out:   CLR32 ul_bnext
        OPUT ul_id, MO_BNEXT, 4, ul_bnext
@done:  rts

; ---- validcount ----------------------------------------------------------------
; increment; on wrap clear all line and sector marks
inc_validcount:
        INC16 validcount
        ISZ16 validcount
        bne @r
        INC16 validcount
        CLR16 su_i
@l:     EQ16 su_i, numlines
        beq @s
        RPUT T_LINE, su_i, LN_VALID, 2, zero16
        INC16 su_i
        jmp @l
@s:     CLR16 su_i
@l2:    EQ16 su_i, numsectors
        beq @r
        RPUT T_SEC, su_i, SC_VALID, 2, zero16
        INC16 su_i
        jmp @l2
@r:     rts

; ---- block iterators -------------------------------------------------------------
; callbacks: called with the line in lnid/LB (lines) or object in it_obj; return
; carry set = go on, carry clear = stop.  Iterators return carry the same way.
.segment "BSS"
it_list:  .res 2         ; position in the blockmap list (word index)
it_obj:   .res 2
it_lw:    .res 2
.segment "CODE"
it_call:
        jmp (it_func)

; P_BlockLinesIterator(bk_x, bk_y, it_func)
block_lines_iterator:
        jsr blk_valid
        bcs :+
        sec
        rts
:       ; offset = blockmap[4 + cell]
        ADDI16 it_lw, bk_cell, 4
        RGET it_list, T_BMAP, it_lw, 0, 2
@lp:    RGET it_lw, T_BMAP, it_list, 0, 2
        lda it_lw
        and it_lw+1
        cmp #$ff
        beq @end
        MOV16 lnid, it_lw
        RGET mu_t, T_LINE, lnid, LN_VALID, 2
        EQ16 mu_t, validcount
        beq @next
        RPUT T_LINE, lnid, LN_VALID, 2, validcount
        jsr ln_fetch
        PUSHV it_list, 2
        PUSHV it_func, 2
        jsr it_call
        php
        POPV it_func, 2
        POPV it_list, 2
        plp
        bcs @next
        rts
@next:  INC16 it_list
        jmp @lp
@end:   sec
        rts

; P_BlockThingsIterator(bk_x, bk_y, it_func)
block_things_iterator:
        jsr blk_valid
        bcs :+
        sec
        rts
:       RGET it_obj, T_BLINK, bk_cell, 0, 2
@lp:    ISZ16 it_obj
        beq @end
        PUSHV it_obj, 2
        PUSHV it_func, 2
        jsr it_call
        php
        POPV it_func, 2
        POPV it_obj, 2
        plp
        bcc @stop
        OGET it_obj, it_obj, MO_BNEXT, 2
        jmp @lp
@end:   sec
@stop:  rts

; ---------------------------------------------------------------------------
; P_PathTraverse (chapter 05 §7)
; ---------------------------------------------------------------------------
MAXINTERCEPTS = 255
.segment "HIBSS"
icf0: .res 256
icf1: .res 256
icf2: .res 256
icf3: .res 256
ickind: .res 256
icidl: .res 256
icidh: .res 256
.segment "BSS"
ic_n:     .res 1
pt_flags: .res 1
pt_trav:  .res 2
pt_x1: .res 4
pt_y1: .res 4
pt_x2: .res 4
pt_y2: .res 4
pt_xt1: .res 2
pt_yt1: .res 2
pt_xt2: .res 2
pt_yt2: .res 2
pt_mapx: .res 2
pt_mapy: .res 2
pt_xstep: .res 4
pt_ystep: .res 4
pt_xint: .res 4
pt_yint: .res 4
pt_mxs:  .res 2
pt_mys:  .res 2
pt_part: .res 4
pt_cnt:  .res 1
.ifdef PTDBG
.pushseg
.segment "LOWBSS"
pt_dbg: .res 4
pt_dbg2: .res 4
.popseg
.endif
.segment "CODE"
PT_ADDLINES = 1
PT_ADDTHINGS = 2

; add intercept: frac in mr, kind in A (1 line, 0 object), id in ic_id
.segment "BSS"
ic_id: .res 2
.segment "CODE"
add_intercept:
        ldx ic_n
        cpx #MAXINTERCEPTS
        bcs @r
        sta ickind,x
        lda mr
        sta icf0,x
        lda mr+1
        sta icf1,x
        lda mr+2
        sta icf2,x
        lda mr+3
        sta icf3,x
        lda ic_id
        sta icidl,x
        lda ic_id+1
        sta icidh,x
        inc ic_n
        lda ic_n
        cmp #131
        bcc @r
        jmp ic_over
@r:     rts

; inputs pt_x1.. pt_y2, pt_flags, pt_trav ; returns carry
path_traverse:
        jsr inc_validcount
        lda #0
        sta ic_n
        ; start on a block border moves by 1 unit
        SUB32 mu_t, pt_x1, bmaporgx
        lda mu_t
        ora mu_t+1
        bne :+
        lda mu_t+2
        and #$7f
        bne :+
        inc pt_x1+2
        bne :+
        inc pt_x1+3
:       SUB32 mu_t, pt_y1, bmaporgy
        lda mu_t
        ora mu_t+1
        bne :+
        lda mu_t+2
        and #$7f
        bne :+
        inc pt_y1+2
        bne :+
        inc pt_y1+3
:       MOV32 tr_x, pt_x1
        MOV32 tr_y, pt_y1
        SUB32 tr_dx, pt_x2, pt_x1
        SUB32 tr_dy, pt_y2, pt_y1
        SUB32 pt_x1, pt_x1, bmaporgx
        SUB32 pt_y1, pt_y1, bmaporgy
        SUB32 pt_x2, pt_x2, bmaporgx
        SUB32 pt_y2, pt_y2, bmaporgy
        MOV32 mu_t, pt_x1
        jsr blk23
        sta pt_xt1
        stx pt_xt1+1
        MOV32 mu_t, pt_y1
        jsr blk23
        sta pt_yt1
        stx pt_yt1+1
        MOV32 mu_t, pt_x2
        jsr blk23
        sta pt_xt2
        stx pt_xt2+1
        MOV32 mu_t, pt_y2
        jsr blk23
        sta pt_yt2
        stx pt_yt2+1
        ; ---- x direction
        SCMP16 pt_xt1, pt_xt2          ; xt2 > xt1 ?
        bpl @xn
        LDI16 pt_mxs, 1
        jsr frac_x1                    ; mu_t = (x1>>7)&ffff
        LDI32 pt_part, FRACUNIT
        SUB32 pt_part, pt_part, mu_t
        jmp @ys
@xn:    EQ16 pt_xt1, pt_xt2
        jeq @xe
        LDI16 pt_mxs, $ffff
        jsr frac_x1
        MOV32 pt_part, mu_t
@ys:    SUB32 ma, pt_y2, pt_y1
        SUB32 mb, pt_x2, pt_x1
        lda mb+3
        bpl :+
        NEG32 mb
:       jsr fixdiv
        MOV32 pt_ystep, mr
        jmp @yi
@xe:    CLR16 pt_mxs
        LDI32 pt_part, FRACUNIT
        LDI32 pt_ystep, 256*FRACUNIT
@yi:    MOV32 mu_t, pt_y1
        jsr shr7
        MOV32 pt_yint, mu_t
        FMUL mu_t, pt_part, pt_ystep
        ADD32 pt_yint, pt_yint, mu_t
        ; ---- y direction
        SCMP16 pt_yt1, pt_yt2
        bpl @yn
        LDI16 pt_mys, 1
        jsr frac_y1
        LDI32 pt_part, FRACUNIT
        SUB32 pt_part, pt_part, mu_t
        jmp @xs
@yn:    EQ16 pt_yt1, pt_yt2
        jeq @ye
        LDI16 pt_mys, $ffff
        jsr frac_y1
        MOV32 pt_part, mu_t
@xs:    SUB32 ma, pt_x2, pt_x1
        SUB32 mb, pt_y2, pt_y1
        lda mb+3
        bpl :+
        NEG32 mb
:       jsr fixdiv
        MOV32 pt_xstep, mr
        jmp @xi
@ye:    CLR16 pt_mys
        LDI32 pt_part, FRACUNIT
        LDI32 pt_xstep, 256*FRACUNIT
@xi:    MOV32 mu_t, pt_x1
        jsr shr7
        MOV32 pt_xint, mu_t
        FMUL mu_t, pt_part, pt_xstep
        ADD32 pt_xint, pt_xint, mu_t
        ; ---- walk
        MOV16 pt_mapx, pt_xt1
        MOV16 pt_mapy, pt_yt1
        lda #0
        sta pt_cnt
@walk:  lda pt_flags
        and #PT_ADDLINES
        beq @nol
        MOV16 bk_x, pt_mapx
        MOV16 bk_y, pt_mapy
        LDI16 it_func, pit_add_line_intercepts
        jsr block_lines_iterator
@nol:   lda pt_flags
        and #PT_ADDTHINGS
        beq @not
        MOV16 bk_x, pt_mapx
        MOV16 bk_y, pt_mapy
        LDI16 it_func, pit_add_thing_intercepts
        jsr block_things_iterator
@not:   EQ16 pt_mapx, pt_xt2
        bne @step
        EQ16 pt_mapy, pt_yt2
        jeq @trav
@step:  ; (yintercept >> 16) == mapy ?
        lda pt_yint+2
        cmp pt_mapy
        bne @s2
        lda pt_yint+3
        cmp pt_mapy+1
        bne @s2
        ADD32 pt_yint, pt_yint, pt_ystep
        ADD16 pt_mapx, pt_mapx, pt_mxs
        jmp @nx
@s2:    lda pt_xint+2
        cmp pt_mapx
        bne @nx
        lda pt_xint+3
        cmp pt_mapx+1
        bne @nx
        ADD32 pt_xint, pt_xint, pt_xstep
        ADD16 pt_mapy, pt_mapy, pt_mys
@nx:    inc pt_cnt
        lda pt_cnt
        cmp #64
        jcc @walk
@trav:  jmp traverse_intercepts

; mu_t = (pt_x1 >> 7) & $ffff
frac_x1:
        MOV32 mu_t, pt_x1
        jmp frac7
frac_y1:
        MOV32 mu_t, pt_y1
frac7:  jsr shr7
        lda #0
        sta mu_t+2
        sta mu_t+3
        rts
; mu_t >>= 7 arithmetic
shr7:   ldx #7
:       ASR32 mu_t
        dex
        bne :-
        rts

pit_add_line_intercepts:
        ; long trace?
        jsr trace_is_long
        jcc @short
        MOV32 dl_x, tr_x
        MOV32 dl_y, tr_y
        MOV32 dl_dx, tr_dx
        MOV32 dl_dy, tr_dy
        MOV32 px, LB+LN_V1X
        MOV32 py, LB+LN_V1Y
        jsr point_on_divline_side
        sta bol_p1
        MOV32 px, LB+LN_V2X
        MOV32 py, LB+LN_V2Y
        jsr point_on_divline_side
        jmp @cmp
@short: MOV32 px, tr_x
        MOV32 py, tr_y
        jsr point_on_line_side
        sta bol_p1
        ADD32 px, tr_x, tr_dx
        ADD32 py, tr_y, tr_dy
        jsr point_on_line_side
@cmp:   cmp bol_p1
        beq @ok
        ; divline of the line
        MOV32 dl_x, LB+LN_V1X
        MOV32 dl_y, LB+LN_V1Y
        MOV32 dl_dx, LB+LN_DX
        MOV32 dl_dy, LB+LN_DY
        jsr intercept_vector
        lda mr+3
        bmi @ok
        MOV16 ic_id, lnid
        lda #1
        jsr add_intercept
@ok:    sec
        rts

; carry set if |tr_dx| > 16 units or |tr_dy| > 16 units
trace_is_long:
        SCMPI32 tr_dx, 16*FRACUNIT+1
        bpl @y
        SCMPI32 tr_dy, 16*FRACUNIT+1
        bpl @y
        SCMPI32 tr_dx, -16*FRACUNIT
        bmi @y
        SCMPI32 tr_dy, -16*FRACUNIT
        bmi @y
        clc
        rts
@y:     sec
        rts

.segment "BSS"
at_x: .res 4
at_y: .res 4
at_r: .res 4
.segment "CODE"
pit_add_thing_intercepts:
        OGET at_x, it_obj, MO_X, 8
        OGET at_r, it_obj, MO_RADIUS, 4
        MOV32 dl_x, tr_x
        MOV32 dl_y, tr_y
        MOV32 dl_dx, tr_dx
        MOV32 dl_dy, tr_dy
        ; tracepositive = (dx ^ dy) > 0
        lda tr_dx+3
        eor tr_dy+3
        bmi @neg
        lda tr_dx
        eor tr_dy
        jne @pos
        lda tr_dx+1
        eor tr_dy+1
        jne @pos
        lda tr_dx+2
        eor tr_dy+2
        jne @pos
@neg:   ; x1 = x - r, y1 = y - r, x2 = x + r, y2 = y + r
        SUB32 mu_f, at_x, at_r
        SUB32 mu_f+4, at_y, at_r
        ADD32 at_x, at_x, at_r
        ADD32 at_y, at_y, at_r
        jmp @s
@pos:   ; x1 = x - r, y1 = y + r, x2 = x + r, y2 = y - r
        SUB32 mu_f, at_x, at_r
        ADD32 mu_f+4, at_y, at_r
        ADD32 at_x, at_x, at_r
        SUB32 at_y, at_y, at_r
@s:     MOV32 px, mu_f
        MOV32 py, mu_f+4
        jsr point_on_divline_side
        sta bol_p1
        MOV32 px, at_x
        MOV32 py, at_y
        jsr point_on_divline_side
        cmp bol_p1
        jeq @ok
        MOV32 dl_x, mu_f
        MOV32 dl_y, mu_f+4
        SUB32 dl_dx, at_x, mu_f
        SUB32 dl_dy, at_y, mu_f+4
        jsr intercept_vector
        lda mr+3
        bmi @ok
        MOV16 ic_id, it_obj
        lda #0
        jsr add_intercept
@ok:    sec
        rts

; P_TraverseIntercepts(pt_trav, maxfrac = FRACUNIT)
; callback gets ic_frac (4), ic_kind, ic_id
.segment "BSS"
ic_frac: .res 4
ic_kind: .res 1
ic_left: .res 1
ic_best: .res 1
.segment "CODE"
traverse_intercepts:
        lda ic_n
        sta ic_left
@outer: lda ic_left
        bne :+
        sec
        rts
:       dec ic_left
        LDI32 ic_frac, $7FFFFFFF
        lda #0
        sta ic_best
        ldx #0
@scan:  cpx ic_n
        beq @found
        ; if icf[x] < ic_frac (signed)
        lda icf0,x
        cmp ic_frac
        lda icf1,x
        sbc ic_frac+1
        lda icf2,x
        sbc ic_frac+2
        lda icf3,x
        sbc ic_frac+3
        bvc :+
        eor #$80
:       bpl @nx
        lda icf0,x
        sta ic_frac
        lda icf1,x
        sta ic_frac+1
        lda icf2,x
        sta ic_frac+2
        lda icf3,x
        sta ic_frac+3
        stx ic_best
@nx:    inx
        jmp @scan
@found: ; dist > FRACUNIT -> done (true)
        SCMPI32 ic_frac, FRACUNIT+1
        bmi :+
        sec
        rts
:       ldx ic_best
        lda ickind,x
        sta ic_kind
        lda icidl,x
        sta ic_id
        lda icidh,x
        sta ic_id+1
        lda #$ff
        sta icf0,x
        sta icf1,x
        sta icf2,x
        lda #$7f
        sta icf3,x
        MOV16 it_func, pt_trav
        jsr it_call
        jcs @outer
        rts
