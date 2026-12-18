; ---------------------------------------------------------------------------
; sight.s -- chapter 05 §13: P_CheckSight with the BSP walk
; check_sight(cs_t1 viewer, cs_t2 seen) -> carry set = visible
; ---------------------------------------------------------------------------
.pushseg
.segment "BSS"
cs_t1:    .res 2
cs_t2:    .res 2
sg_buf:   .res 16      ; z, height, x, y of an object
sg_zst:   .res 4       ; eye height
sg_top:   .res 4
sg_bot:   .res 4
sg_t2x:   .res 4
sg_t2y:   .res 4
sg_sx:    .res 4       ; strace
sg_sy:    .res 4
sight_epoch: .res 3   ; must follow sg_sy (part of the cache key)
sg_sdx:   .res 4
sg_sdy:   .res 4
; divline for the side test
dv_x:     .res 4
dv_y:     .res 4
dv_dx:    .res 4
dv_dy:    .res 4
sg_node:  .res 2
sg_side:  .res 1
sg_s1:    .res 1
sg_n:     .res 2       ; segs left
sg_seg:   .res 2
sg_sbuf:  .res 8
sg_line:  .res 2
sg_valid: .res 2
sg_tmp:   .res 4
sg_sec:   .res 16
sg_nb:    .res 16
sg_k:     .res 1
sg_j:     .res 1
sg_v1x:   .res 4
sg_v1y:   .res 4
sg_ldx:   .res 4
sg_ldy:   .res 4
SR:       .res 16
sg_sl:    .res 1
sg_sr:    .res 1
sg_lft:   .res 4
dbg_cnt:  .res 8
sg_pi:    .res 8           ; integer parts: sx, sy, t2x, t2y
sg_c1:    .res 2
sg_c2:    .res 2
sg_spec:  .res 1
SG_DONE = icf2                  ; 512 bytes, not in use during a sight check
.segment "ZEROPAGE"
sg_bm:    .res 2
.segment "LOWBSS"
SSB:      .res 240
sc_miss:  .res 2
sc_rec:   .res 32     ; sight cache record: key (31 bytes), result
.popseg

.segment "CODE"
FAST .set 0

.pushseg
.segment "HICODE"
; reu_a/c/n = sight cache record of object cs_t1 (SCACHE + id*32, 32 bytes)
sc_addr:
        lda cs_t1
        sta reu_a
        lda cs_t1+1
        ldx #5
:       asl reu_a
        rol a
        dex
        bne :-
        sta reu_a+1
        lda cs_t1+1
        lsr a
        lsr a
        lsr a
        clc
        adc #<(SCACHE >> 16)
        sta reu_a+2
        lda #<sc_rec
        sta reu_c
        lda #>sc_rec
        sta reu_c+1
        lda #32
        sta reu_n
        lda #0
        sta reu_n+1
        rts
; sector heights changed: forget cached sight results
sight_changed:
        inc sight_epoch
        bne :+
        inc sight_epoch+1
        bne :+
        inc sight_epoch+2
:       rts
SCACHE = $800000
.popseg
.ifdef SIGHTCHECK
; test build: compare with the reference implementation (overlay 5)
.pushseg
.segment "HICODE"
check_sight:
        MOV16 ref_cs_t1, cs_t1
        MOV16 ref_cs_t2, cs_t2
        jsr check_sight_new
        lda #0
        rol a
        sta sc_new
        lda #6
        jsr ovl_load
        jsr ref_check_sight
        lda #0
        rol a
        cmp sc_new
        beq :+
        inc sc_bad
        MOV16 sc_t1, cs_t1
        MOV16 sc_t2, cs_t2
:       inc sc_cnt
        lda sc_new
        lsr a
        rts
.pushseg
.segment "LOWBSS"
sc_new: .res 1
sc_bad: .res 1
sc_cnt: .res 1
sc_t1:  .res 2
sc_t2:  .res 2
.popseg
.popseg
check_sight_new:
.else
check_sight:
.endif
        inc dbg_cnt
        bne :+
        inc dbg_cnt+1
:
        ; reject table
        OGET sg_buf, cs_t1, MO_SECTOR, 2
        OGET sg_buf+2, cs_t2, MO_SECTOR, 2
        MOV16 ma, sg_buf
        CLR16 ma+2
        MOV16 mb, numsectors
        CLR16 mb+2
        jsr imul32
        MOV16 ma, sg_buf+2
        CLR16 ma+2
        ADD32 mr, mr, ma
        lda mr
        and #7
        tax
        LSR32 mr
        LSR32 mr
        LSR32 mr
        stx sg_s1
        RGET sg_tmp, T_REJ, mr, 0, 1
        ldx sg_s1
        lda sg_tmp
:       dex
        bmi :+
        lsr
        jmp :-
:       lsr
        bcc :+
        clc                     ; hidden
        rts
:       OGET sg_buf, cs_t1, MO_X, 16          ; x y z momx (we need x,y,z)
        OGET sg_tmp, cs_t1, MO_HEIGHT, 4
        MOV32 sg_sx, sg_buf
        MOV32 sg_sy, sg_buf+4
        ; zstart = z + height - (height>>2)
        ADD32 sg_zst, sg_buf+8, sg_tmp
        ASR32 sg_tmp
        ASR32 sg_tmp
        SUB32 sg_zst, sg_zst, sg_tmp
        OGET sg_buf, cs_t2, MO_X, 16
        OGET sg_tmp, cs_t2, MO_HEIGHT, 4
        MOV32 sg_t2x, sg_buf
        MOV32 sg_t2y, sg_buf+4
        ADD32 sg_top, sg_buf+8, sg_tmp
        SUB32 sg_top, sg_top, sg_zst
        SUB32 sg_bot, sg_buf+8, sg_zst
        ; cache: the result depends only on these 28 bytes and on the
        ; sector heights (sight_epoch changes when any of them changes)
        jsr sc_addr
        jsr reu_fetch
        ldx #30
:       lda sg_zst,x
        cmp sc_rec,x
        bne @miss
        dex
        bpl :-
        lda sc_rec+31
        lsr a                   ; cached result -> carry
        rts
@miss:  inc sc_miss
        bne :+
        inc sc_miss+1
:       ldx #30
:       lda sg_zst,x
        sta sc_rec,x
        dex
        bpl :-
        jsr inc_validcount
        ; lines already tested in this check (bitmap of line numbers < 4096)
        lda #0
        tax
:       sta SG_DONE,x
        sta SG_DONE+256,x
        inx
        bne :-
        jsr sight_trace
        lda #0
        rol a
        sta sc_rec+31
.ifdef SIGHTLOG
        jsr sc_addr
        jsr sight_log
.endif
        jsr sc_addr
        jsr reu_stash
        lda sc_rec+31
        lsr a
        rts
sight_trace:
        SUB32 sg_sdx, sg_t2x, sg_sx
        SUB32 sg_sdy, sg_t2y, sg_sy
        jsr sight_pre
        ISZ16 numnodes
        bne :+
        lda #0
        tax
        jmp cross_subsector
:       SUB16 sg_node, numnodes, one16
        jmp cross_bsp

.segment "HICODE"
FAST .set 1
; recursive: sg_node = child value -> carry
cross_bsp:
        lda sg_node+1
        bpl @node
        and #$7f
        tax
        lda sg_node
        jmp cross_subsector       ; (-1 can't happen with nodes present)
@node:  RGET nd_buf, T_NODE, sg_node, 0, 28
        ldx #0                  ; start point
        jsr node_side16
        cmp #2
        bne :+
        lda #0
:       sta sg_side
        ; push node id and side
        PUSHV sg_node, 3
        lda sg_side
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta sg_node
        lda nd_buf+ND_CHILD+1,x
        sta sg_node+1
        jsr cross_bsp
        POPV sg_node, 3
        bcs :+
        rts
:       RGET nd_buf, T_NODE, sg_node, 0, 28
        ldx #4                  ; end point
        jsr node_side16
        cmp sg_side
        bne :+
        sec
        rts
:       lda sg_side
        eor #1
        asl
        tax
        lda nd_buf+ND_CHILD,x
        sta sg_node
        lda nd_buf+ND_CHILD+1,x
        sta sg_node+1
        jmp cross_bsp

; P_DivlineSide(px, py, dv_*) -> A = 0 front, 1 back, 2 on
divline_side:
        ISZ32 dv_dx
        bne @nv
        EQ32 px, dv_x
        bne :+
        lda #2
        rts
:       BGT32 px, dv_x, @gt
        ; x <= node x: return dy > 0
        SCMPI32 dv_dy, 1
        jmi @zero
        jpl @one
@gt:    lda dv_dy+3            ; dy < 0
        jmi @one
        jpl @zero
@nv:    ISZ32 dv_dy
        bne @diag
        EQ32 px, dv_y           ; original mistake: x compared with y
        bne :+
        lda #2
        rts
:       BGT32 py, dv_y, @gt2
        lda dv_dx+3             ; dx < 0
        jmi @one
        jpl @zero
@gt2:   SCMPI32 dv_dx, 1        ; dx > 0
        jmi @zero
        jpl @one
@diag:  ; left = (dv_dy>>16) * ((px-dv_x)>>16) ; right = ((py-dv_y)>>16) * (dv_dx>>16)
        SUB32 mu_t, px, dv_x
        SUB32 mu_t2, py, dv_y
        ; the signs of the products decide most cases without multiplying
        ldx mu_t+2
        lda mu_t+3
        jsr sg_sign
        sta sg_sl
        ldx dv_dy+2
        lda dv_dy+3
        jsr sg_sign
        jsr sg_smul
        sta sg_sl
        ldx mu_t2+2
        lda mu_t2+3
        jsr sg_sign
        sta sg_sr
        ldx dv_dx+2
        lda dv_dx+3
        jsr sg_sign
        jsr sg_smulr            ; A = sign(right)
        cmp sg_sl
        beq @same
        ; different signs: right < left  <=> sign(right) < sign(left)
        clc
        adc #1                  ; -1,0,1 -> 0,1,2
        sta sg_sr
        lda sg_sl
        clc
        adc #1
        cmp sg_sr               ; left' > right' -> 0
        beq @same               ; (not reached)
        jcs @zero2
        lda #1
        rts
@same:  lda sg_sl
        bne @mul
        lda #2                  ; both 0
        rts
@mul:   MOV16 ma, mu_t+2
        MOV16 mb, dv_dy+2
        jsr smul16
        MOV32 sg_lft, mr
        MOV16 ma, mu_t2+2
        MOV16 mb, dv_dx+2
        jsr smul16
        ; right in mr, left in sg_lft
        EQ32 mr, sg_lft
        bne :+
        lda #2
        rts
:       BLT32 mr, sg_lft, @zero
        lda #1
        rts
@zero2: lda #0
        rts
@one:   lda #1
        rts
@zero:  lda #0
        rts

.pushseg
.segment "CODE"
; ---- integer versions of the side tests --------------------------------------
; All of P_DivlineSide's products use (value >> 16) of 32 bit differences, so
; with integer vertex / node coordinates they can be done in 16 bits.
.segment "ZEROPAGE"
s16_l1: .res 2
s16_l2: .res 2
s16_r1: .res 2
s16_r2: .res 2
.segment "CODE"
; precomputed per check: integer parts of the strace ends, (-sx)>>16, (-sy)>>16
sight_pre:
        lda sg_sx+2
        sta sg_pi
        lda sg_sx+3
        sta sg_pi+1
        lda sg_sy+2
        sta sg_pi+2
        lda sg_sy+3
        sta sg_pi+3
        lda sg_t2x+2
        sta sg_pi+4
        lda sg_t2x+3
        sta sg_pi+5
        lda sg_t2y+2
        sta sg_pi+6
        lda sg_t2y+3
        sta sg_pi+7
        ; c = hi word of (0 - s)
        sec
        lda #0
        sbc sg_sx
        lda #0
        sbc sg_sx+1
        lda #0
        sbc sg_sx+2
        sta sg_c1
        lda #0
        sbc sg_sx+3
        sta sg_c1+1
        sec
        lda #0
        sbc sg_sy
        lda #0
        sbc sg_sy+1
        lda #0
        sbc sg_sy+2
        sta sg_c2
        lda #0
        sbc sg_sy+3
        sta sg_c2+1
        ; strace with dx = 0 or dy = 0 takes the general path
        lda sg_sdx
        ora sg_sdx+1
        ora sg_sdx+2
        ora sg_sdx+3
        beq @sp
        lda sg_sdy
        ora sg_sdy+1
        ora sg_sdy+2
        ora sg_sdy+3
        beq @sp
        lda #0
        sta sg_spec
        rts
@sp:    lda #1
        sta sg_spec
        rts

; side of start (X=0) or end point (X=4) against the node in nd_buf -> A
node_side16:
        lda nd_buf+ND_DX
        ora nd_buf+ND_DX+1
        beq @gen
        lda nd_buf+ND_DY
        ora nd_buf+ND_DY+1
        beq @gen
        ; left = ndy * (pxi - nx) ; right = (pyi - ny) * ndx
        sec
        lda sg_pi,x
        sbc nd_buf+ND_X
        sta s16_l2
        lda sg_pi+1,x
        sbc nd_buf+ND_X+1
        sta s16_l2+1
        sec
        lda sg_pi+2,x
        sbc nd_buf+ND_Y
        sta s16_r1
        lda sg_pi+3,x
        sbc nd_buf+ND_Y+1
        sta s16_r1+1
        lda nd_buf+ND_DY
        sta s16_l1
        lda nd_buf+ND_DY+1
        sta s16_l1+1
        lda nd_buf+ND_DX
        sta s16_r2
        lda nd_buf+ND_DX+1
        sta s16_r2+1
        jmp side16
@gen:   ITOF16 dv_x, nd_buf+ND_X
        ITOF16 dv_y, nd_buf+ND_Y
        ITOF16 dv_dx, nd_buf+ND_DX
        ITOF16 dv_dy, nd_buf+ND_DY
        cpx #0
        bne :+
        MOV32 px, sg_sx
        MOV32 py, sg_sy
        jmp divline_side
:       MOV32 px, sg_t2x
        MOV32 py, sg_t2y
        jmp divline_side

; the two tests of P_CrossSubsector for the line in SR; carry set if both
; pairs of points are on different sides
seg_sides:
        lda sg_spec
        beq :+
        jmp @gen1
:       ; line ends against the strace: left = sA * (vx + c1), right = (vy + c2) * sB
        lda sg_sdy+2
        sta s16_l1
        lda sg_sdy+3
        sta s16_l1+1
        lda sg_sdx+2
        sta s16_r2
        lda sg_sdx+3
        sta s16_r2+1
        clc
        lda SR+SR_V1X
        adc sg_c1
        sta s16_l2
        lda SR+SR_V1X+1
        adc sg_c1+1
        sta s16_l2+1
        clc
        lda SR+SR_V1Y
        adc sg_c2
        sta s16_r1
        lda SR+SR_V1Y+1
        adc sg_c2+1
        sta s16_r1+1
        jsr side16
        sta sg_s1
        ; v2 = v1 + d
        clc
        lda s16_l2
        adc SR+SR_DX
        sta s16_l2
        lda s16_l2+1
        adc SR+SR_DX+1
        sta s16_l2+1
        clc
        lda s16_r1
        adc SR+SR_DY
        sta s16_r1
        lda s16_r1+1
        adc SR+SR_DY+1
        sta s16_r1+1
        lda sg_sdy+2
        sta s16_l1
        lda sg_sdy+3
        sta s16_l1+1
        lda sg_sdx+2
        sta s16_r2
        lda sg_sdx+3
        sta s16_r2+1
        jsr side16
        cmp sg_s1
        jne @t2
        clc
        rts
@gen1:  MOV32 dv_x, sg_sx
        MOV32 dv_y, sg_sy
        MOV32 dv_dx, sg_sdx
        MOV32 dv_dy, sg_sdy
        ITOF16 px, SR+SR_V1X
        ITOF16 py, SR+SR_V1Y
        jsr divline_side
        sta sg_s1
        ITOF16 sg_ldx, SR+SR_DX
        ITOF16 sg_ldy, SR+SR_DY
        ADD32 px, px, sg_ldx
        ADD32 py, py, sg_ldy
        jsr divline_side
        cmp sg_s1
        bne @t2
        clc
        rts
@t2:    ; strace ends against the line
        lda SR+SR_DX
        ora SR+SR_DX+1
        beq @gen2
        lda SR+SR_DY
        ora SR+SR_DY+1
        beq @gen2
        ldx #0
        jsr @ln
        sta sg_s1
        ldx #4
        jsr @ln
        cmp sg_s1
        bne @yes
        clc
        rts
@yes:   sec
        rts
@ln:    ; left = ldy * (pxi - lx) ; right = (pyi - ly) * ldx
        sec
        lda sg_pi,x
        sbc SR+SR_V1X
        sta s16_l2
        lda sg_pi+1,x
        sbc SR+SR_V1X+1
        sta s16_l2+1
        sec
        lda sg_pi+2,x
        sbc SR+SR_V1Y
        sta s16_r1
        lda sg_pi+3,x
        sbc SR+SR_V1Y+1
        sta s16_r1+1
        lda SR+SR_DY
        sta s16_l1
        lda SR+SR_DY+1
        sta s16_l1+1
        lda SR+SR_DX
        sta s16_r2
        lda SR+SR_DX+1
        sta s16_r2+1
        jmp side16
@gen2:  ITOF16 dv_x, SR+SR_V1X
        ITOF16 dv_y, SR+SR_V1Y
        ITOF16 dv_dx, SR+SR_DX
        ITOF16 dv_dy, SR+SR_DY
        MOV32 px, sg_sx
        MOV32 py, sg_sy
        jsr divline_side
        sta sg_s1
        MOV32 px, sg_t2x
        MOV32 py, sg_t2y
        jsr divline_side
        cmp sg_s1
        jne @yes
        clc
        rts

.segment "HICODE"
; left = l1 * l2, right = r1 * r2 (16 bit signed) -> A = 0 (right < left),
; 2 (equal), 1 (right > left)
side16:
        ldx s16_l1
        lda s16_l1+1
        jsr sg_sign
        sta sg_sl
        ldx s16_l2
        lda s16_l2+1
        jsr sg_sign
        jsr sg_smul
        sta sg_sl
        ldx s16_r1
        lda s16_r1+1
        jsr sg_sign
        sta sg_sr
        ldx s16_r2
        lda s16_r2+1
        jsr sg_sign
        jsr sg_smulr
        cmp sg_sl
        beq @same
        clc
        adc #1
        sta sg_sr
        lda sg_sl
        clc
        adc #1
        cmp sg_sr
        bcs @zero
        lda #1
        rts
@same:  lda sg_sl
        bne @mul
        lda #2
        rts
@mul:   lda s16_l1
        sta ma
        lda s16_l1+1
        sta ma+1
        lda s16_l2
        sta mb
        lda s16_l2+1
        sta mb+1
        jsr smul16
        ldx #3
:       lda mr,x
        sta sg_lft,x
        dex
        bpl :-
        lda s16_r1
        sta ma
        lda s16_r1+1
        sta ma+1
        lda s16_r2
        sta mb
        lda s16_r2+1
        sta mb+1
        jsr smul16
        ; compare right (mr) with left (sg_lft), signed
        lda mr
        cmp sg_lft
        bne @ne
        lda mr+1
        cmp sg_lft+1
        bne @ne
        lda mr+2
        cmp sg_lft+2
        bne @ne
        lda mr+3
        cmp sg_lft+3
        bne @ne
        lda #2
        rts
@ne:    sec
        lda mr
        sbc sg_lft
        lda mr+1
        sbc sg_lft+1
        lda mr+2
        sbc sg_lft+2
        lda mr+3
        sbc sg_lft+3
        bvc :+
        eor #$80
:       bmi @zero
        lda #1
        rts
@zero:  lda #0
        rts

bit_mask: .byte 1,2,4,8,16,32,64,128
; sign of the 16 bit value A:X (hi:lo) -> A = $ff, 0, 1
sg_sign:
        cmp #0
        bmi @n
        bne @p
        cpx #0
        bne @p
        lda #0
        rts
@p:     lda #1
        rts
@n:     lda #$ff
        rts
; A = A * sg_sl (signs)
sg_smul:
        tax
        beq @z
        lda sg_sl
        beq @z
        cpx sg_sl
        beq @pos
        lda #$ff
        rts
@pos:   lda #1
        rts
@z:     lda #0
        rts
; A = A * sg_sr (signs)
sg_smulr:
        tax
        beq @z
        lda sg_sr
        beq @z
        cpx sg_sr
        beq @pos
        lda #$ff
        rts
@pos:   lda #1
        rts
@z:     lda #0
        rts
.popseg

; P_CrossSubsector(A/X) -> carry
; The segs come from the sight seg table (16 bytes per seg, built at level
; start): v1x, v1y, dx, dy (int16, of the seg's line), passable flag, front,
; back.  A bitmap replaces the validcount marks of the lines.
SR_V1X = 0
SR_V1Y = 2
SR_DX  = 4
SR_DY  = 6
SR_PASS = 8
SR_FRONT = 10
SR_BACK = 12
cross_subsector:
        inc dbg_cnt+2
        bne :+
        inc dbg_cnt+3
:       sta sg_tmp
        stx sg_tmp+1
        RGET sg_sbuf, T_SSEC, sg_tmp, 0, 4    ; num, first
        MOV16 sg_n, sg_sbuf+SS_NUM
        MOV16 sg_seg, sg_sbuf+SS_FIRST
@chunk: ISZ16 sg_n
        bne :+
        sec
        rts
:       ; up to 15 segs at a time
        lda sg_n+1
        bne @c15
        lda sg_n
        cmp #15
        bcc :+
@c15:   lda #15
:       sta sg_k
        asl
        asl
        asl
        asl
        sta rx_len
        lda #T_SSEG
        sta rx_tbl
        lda #0
        sta rx_fld
        lda #<SSB
        sta rx_dst
        lda #>SSB
        sta rx_dst+1
        lda sg_seg
        ldx sg_seg+1
        jsr rget_v
        clc
        lda sg_seg
        adc sg_k
        sta sg_seg
        bcc :+
        inc sg_seg+1
:       sec
        lda sg_n
        sbc sg_k
        sta sg_n
        bcs :+
        dec sg_n+1
:       lda #0
        sta sg_j
@seg:   lda sg_j
        cmp sg_k
        bcc :+
        jmp @chunk
:       asl
        asl
        asl
        asl
        tax
        ldy #0
:       lda SSB,x
        sta SR,y
        inx
        iny
        cpy #16
        bne :-
        inc sg_j
        ; tested before?
        lda SR+15
        cmp #$10
        bcs @new
        lsr
        sta sg_tmp+1
        lda SR+14
        ror
        lsr sg_tmp+1
        ror
        lsr sg_tmp+1
        ror
        clc
        adc #<SG_DONE
        sta sg_bm
        lda sg_tmp+1
        adc #>SG_DONE
        sta sg_bm+1
        lda SR+14
        and #7
        tax
        ldy #0
        lda (sg_bm),y
        and bit_mask,x
        beq :+
        jmp @seg
:       lda (sg_bm),y
        ora bit_mask,x
        sta (sg_bm),y
@new:   inc dbg_cnt+4
        bne :+
        inc dbg_cnt+5
:
.ifdef SIGHTLOG
        jsr seg_sides_w
.else
        jsr seg_sides           ; carry set: the strace crosses the line
.endif
        jcc @seg
        ITOF16 sg_v1x, SR+SR_V1X
        ITOF16 sg_v1y, SR+SR_V1Y
        ITOF16 sg_ldx, SR+SR_DX
        ITOF16 sg_ldy, SR+SR_DY
        lda SR+SR_PASS
        jeq @blk
        RGET sg_sec, T_SEC, SR+SR_FRONT, SC_FLOOR, 8
        RGET sg_nb, T_SEC, SR+SR_BACK, SC_FLOOR, 8
        ldx #7
:       lda sg_sec,x
        cmp sg_nb,x
        bne @diff
        dex
        bpl :-
        jmp @seg
@diff:  ; opentop = min ceil -> sg_sec+8, openbottom = max floor -> sg_sec+12
        MOV32 sg_sec+8, sg_sec+4
        BLT32 sg_sec+4, sg_nb+4, :+
        MOV32 sg_sec+8, sg_nb+4
:       MOV32 sg_sec+12, sg_sec
        BGT32 sg_sec, sg_nb, :+
        MOV32 sg_sec+12, sg_nb
:       BLT32 sg_sec+12, sg_sec+8, :+
@blk:   clc
        rts
:       ; frac = InterceptVector2(strace, divl)
        MOV32 tr_x, sg_sx
        MOV32 tr_y, sg_sy
        MOV32 tr_dx, sg_sdx
        MOV32 tr_dy, sg_sdy
        MOV32 dl_x, sg_v1x
        MOV32 dl_y, sg_v1y
        MOV32 dl_dx, sg_ldx
        MOV32 dl_dy, sg_ldy
        jsr intercept_vector
        MOV32 sg_tmp, mr
        EQ32 sg_sec, sg_nb
        beq @cf
        SUB32 ma, sg_sec+12, sg_zst
        MOV32 mb, sg_tmp
        jsr fixdiv
        BLE32 mr, sg_bot, @cf
        MOV32 sg_bot, mr
@cf:    EQ32 sg_sec+4, sg_nb+4
        beq @cmp
        SUB32 ma, sg_sec+8, sg_zst
        MOV32 mb, sg_tmp
        jsr fixdiv
        BGE32 mr, sg_top, @cmp
        MOV32 sg_top, mr
@cmp:   JLE32 sg_top, sg_bot, @blk
        jmp @seg

.ifdef SIGHTLOG
.pushseg
.segment "HICODE"
seg_sides_w:
        jsr seg_sides
sg_dbg1:
        rts
; test entry: trace the key at sg_zst.. (no reject, no cache) -> sl_res
sight_key_test:
        lda #0
        tax
:       sta SG_DONE,x
        sta SG_DONE+256,x
        inx
        bne :-
        jsr sight_trace
        lda #0
        rol a
        sta sl_res
        rts
; log of the computed sight checks (sc_rec: key and result) in the REU at
; $880000 + 32 * (sl_cnt mod 512)
sight_log:
        lda sl_cnt
        sta reu_a
        lda sl_cnt+1
        and #1
        ldx #5
:       asl reu_a
        rol a
        dex
        bne :-
        sta reu_a+1
        lda #$88
        sta reu_a+2
        jsr reu_stash           ; reu_c, reu_n: sc_rec, 32 (from sc_addr)
        inc sl_cnt
        bne :+
        inc sl_cnt+1
:       rts
.segment "LOWBSS"
sl_cnt: .res 2
sl_res: .res 1
sl_req: .res 1
.popseg
.endif
