; ---------------------------------------------------------------------------
; map.s -- chapter 05: position check, moves, sliding, aiming, shots, use,
;          blasts, moving sectors, teleport placement
; ---------------------------------------------------------------------------
.segment "BSS"
tm_id:      .res 2       ; parameter: object
tm_x:       .res 4       ; parameter: place
tm_y:       .res 4
tmthing:    .res 2       ; checked object (global result)
tmflags:    .res 4
tmx:        .res 4
tmy:        .res 4
tmfloorz:   .res 4
tmceilingz: .res 4
tmdropoffz: .res 4
ceilingline: .res 2
floatok:    .res 1
numspechit: .res 2       ; signed
spechit:    .res 2*64
crushchange: .res 1
nofit:      .res 1
cp_xl: .res 2
cp_xh: .res 2
cp_yl: .res 2
cp_yh: .res 2
cp_bx: .res 2
cp_by: .res 2
cr_kind: .res 1
mp_t:  .res 4
mp_t2: .res 4
mp_o:  .res 16           ; other object's fields
mp_r:  .res 4
.segment "CODE"

; ---- cell ranges ------------------------------------------------------------------
; compute xl,xh,yl,yh from bx_* (with margin MAXRADIUS if A != 0)
cell_range:
        sta mp_t2
        SUB32 mu_t, bx_left, bmaporgx
        lda mp_t2
        beq :+
        SUBI32 mu_t, mu_t, MAXRADIUS
:       jsr blk23
        sta cp_xl
        stx cp_xl+1
        SUB32 mu_t, bx_right, bmaporgx
        lda mp_t2
        beq :+
        ADDI32 mu_t, mu_t, MAXRADIUS
:       jsr blk23
        sta cp_xh
        stx cp_xh+1
        SUB32 mu_t, bx_bottom, bmaporgy
        lda mp_t2
        beq :+
        SUBI32 mu_t, mu_t, MAXRADIUS
:       jsr blk23
        sta cp_yl
        stx cp_yl+1
        SUB32 mu_t, bx_top, bmaporgy
        lda mp_t2
        beq :+
        ADDI32 mu_t, mu_t, MAXRADIUS
:       jsr blk23
        sta cp_yh
        stx cp_yh+1
        rts

; iterate cells columns xl..xh, rows yl..yh with it_func; A = 0 lines, 1 things
; returns carry (clear = stopped).  Loop variables are saved around each call.
cells_iterate:
        sta cr_kind
        MOV16 cp_bx, cp_xl
@xl:    SCMP16 cp_xh, cp_bx
        bmi @done
        MOV16 cp_by, cp_yl
@yl:    SCMP16 cp_yh, cp_by
        bmi @xn
        MOV16 bk_x, cp_bx
        MOV16 bk_y, cp_by
        PUSHV cp_xl, 13          ; xl,xh,yl,yh,bx,by,kind
        lda cr_kind
        bne @th
        jsr block_lines_iterator
        jmp @r
@th:    jsr block_things_iterator
@r:     php
        POPV cp_xl, 13
        plp
        bcc @stop
        INC16 cp_by
        jmp @yl
@xn:    INC16 cp_bx
        jmp @xl
@done:  sec
@stop:  rts

; ---------------------------------------------------------------------------
; P_CheckPosition(tm_id, tm_x, tm_y) -> carry set = free
; ---------------------------------------------------------------------------
check_position:
        MOV16 tmthing, tm_id
        OGET tmflags, tm_id, MO_FLAGS, 4
        MOV32 tmx, tm_x
        MOV32 tmy, tm_y
        OGET mp_r, tm_id, MO_RADIUS, 4
        ADD32 bx_top, tm_y, mp_r
        SUB32 bx_bottom, tm_y, mp_r
        ADD32 bx_right, tm_x, mp_r
        SUB32 bx_left, tm_x, mp_r
        MOV32 px, tm_x
        MOV32 py, tm_y
        jsr point_in_subsector
        CLR16 ceilingline
        lda #$ff
        sta ceilingline+1        ; none = $ff00
        RGET tmfloorz, T_SEC, pis_sec, SC_FLOOR, 8     ; floor, ceiling
        MOV32 tmdropoffz, tmfloorz
        jsr inc_validcount
        CLR16 numspechit
        lda tmflags+1
        and #>MF_NO_CLIPPING
        beq :+
        sec
        rts
:       ; things (with margin)
        lda #1
        jsr cell_range
        LDI16 it_func, pit_check_thing
        lda #1
        jsr cells_iterate
        bcs :+
        rts
:       lda #0
        jsr cell_range
        LDI16 it_func, pit_check_line
        lda #0
        jmp cells_iterate

; PIT_CheckThing(it_obj)
pit_check_thing:
        OGET mp_o, it_obj, MO_FLAGS, 4
        lda mp_o
        and #MF_SOLID|MF_PICKUP|MF_SHOOTABLE
        bne :+
        sec
        rts
:       OGET mp_o+4, it_obj, MO_RADIUS, 4
        OGET mp_t, tmthing, MO_RADIUS, 4
        ADD32 mp_r, mp_o+4, mp_t                 ; blockdist
        OGET mp_o+8, it_obj, MO_X, 8              ; x, y
        SUB32 mp_t, mp_o+8, tmx
        lda mp_t+3
        bpl :+
        NEG32 mp_t
:       BGE32 mp_t, mp_r, @ign
        SUB32 mp_t, mp_o+12, tmy
        lda mp_t+3
        bpl :+
        NEG32 mp_t
:       BGE32 mp_t, mp_r, @ign
        EQ16 it_obj, tmthing
        bne :+
@ign:   sec
        rts
:       ; charging?
        OGET mp_t, tmthing, MO_FLAGS, 4
        lda mp_t+3
        and #>(MF_CHARGING >> 16)
        jeq @nsk
        ; damage = ((P_Random()%8)+1) * info->damage
        jsr p_random
        and #7
        clc
        adc #1
        sta mp_t2
        OGET mp_t, tmthing, MO_TYPE, 1
        TINFO mp_t, MI_DAMAGE, 4
        jsr mul_infov_small            ; dm_amount = mp_t2 * infov
        MOV16 dm_target, it_obj
        MOV16 dm_inflictor, tmthing
        MOV16 dm_source, tmthing
        jsr damage_mobj
        ; tmthing loses charging, stops, enters spawn state
        OGET mp_t, tmthing, MO_FLAGS, 4
        lda mp_t+3
        and #<~(>(MF_CHARGING >> 16))
        sta mp_t+3
        OPUT tmthing, MO_FLAGS, 4, mp_t
        CLR32 mp_o
        OPUT tmthing, MO_MOMX, 4, mp_o
        OPUT tmthing, MO_MOMY, 4, mp_o
        OPUT tmthing, MO_MOMZ, 4, mp_o
        OGET mp_t, tmthing, MO_TYPE, 1
        TINFO mp_t, MI_SPAWNSTATE, 2
        MOV16 sms_id, tmthing
        MOV16 sms_state, infov
        jsr set_mobj_state
        clc
        rts
@nsk:   lda mp_t+2
        and #<(MF_MISSILE >> 16)
        jeq @nmi
        ; missile: height test
        OGET mp_o+8, it_obj, MO_Z, 4
        OGET mp_o+12, it_obj, MO_HEIGHT, 4
        OGET mp_t, tmthing, MO_Z, 4
        ADD32 mp_t2, mp_o+8, mp_o+12            ; thing top
        JGT32 mp_t, mp_t2, @ign
        OGET mp_t2, tmthing, MO_HEIGHT, 4
        ADD32 mp_t2, mp_t2, mp_t                 ; missile top
        JLT32 mp_t2, mp_o+8, @ign
        ; same species as the shooter
        OGET mp_t, tmthing, MO_TARGET, 2
        ISZ16 mp_t
        beq @dmg
        OGET mp_t2, mp_t, MO_TYPE, 1             ; shooter type
        OGET mp_t2+1, it_obj, MO_TYPE, 1         ; thing type
        lda mp_t2
        cmp mp_t2+1
        beq @same
        cmp #MT_HELL_KNIGHT
        bne :+
        lda mp_t2+1
        cmp #MT_BARON
        beq @same
        bne @dmg
:       cmp #MT_BARON
        bne @dmg
        lda mp_t2+1
        cmp #MT_HELL_KNIGHT
        bne @dmg
@same:  EQ16 it_obj, mp_t
        jeq @ign
        lda mp_t2+1
        cmp #MT_PLAYER
        beq @dmg
        clc
        rts
@dmg:   lda mp_o
        and #MF_SHOOTABLE
        bne :+
        ; not shootable: blocked if solid
        lda mp_o
        and #MF_SOLID
        beq @ign2
        clc
        rts
@ign2:  sec
        rts
:       jsr p_random
        and #7
        clc
        adc #1
        sta mp_t2
        OGET mp_t, tmthing, MO_TYPE, 1
        TINFO mp_t, MI_DAMAGE, 4
        jsr mul_infov_small
        MOV16 dm_target, it_obj
        MOV16 dm_inflictor, tmthing
        OGET dm_source, tmthing, MO_TARGET, 2
        jsr damage_mobj
        clc
        rts
@nmi:   lda mp_o
        and #MF_PICKUP
        beq @sol
        lda mp_o
        and #MF_SOLID
        sta mp_t2                 ; solid before
        lda tmflags+1
        and #>MF_PICKS_UP_ITEMS
        beq :+
        MOV16 ts_special, it_obj
        MOV16 ts_toucher, tmthing
        jsr touch_special_thing
:       lda mp_t2
        jeq @ign2
        clc
        rts
@sol:   lda mp_o
        and #MF_SOLID
        jeq @ign2
        clc
        rts

; dm_amount = mp_t2 (byte) * infov (32 bit, small)
mul_infov_small:
        MOV32 ma, infov
        lda mp_t2
        sta mb
        lda #0
        sta mb+1
        sta mb+2
        sta mb+3
        jsr imul32
        MOV32 dm_amount, mr
        rts

; PIT_CheckLine (LB, lnid)
pit_check_line:
        BLE32 bx_right, LB+LN_LEFT, @ok
        BGE32 bx_left, LB+LN_RIGHT, @ok
        BLE32 bx_top, LB+LN_BOTTOM, @ok
        BGE32 bx_bottom, LB+LN_TOP, @ok
        jsr box_on_line_side
        cmp #$ff
        beq :+
@ok:    sec
        rts
:       lda LB+LN_SIDE1+1
        bpl :+
@blk:   clc
        rts
:       OGET mp_t, tmthing, MO_FLAGS, 4
        lda mp_t+2
        and #<(MF_MISSILE >> 16)
        bne @op
        lda LB+LN_FLAGS
        and #ML_BLOCKING
        bne @blk
        lda LB+LN_FLAGS
        and #ML_BLOCKMONSTERS
        beq @op
        OGET mp_t, tmthing, MO_PLAYER, 1
        lda mp_t
        beq @blk
@op:    jsr line_opening
        BGE32 opentop, tmceilingz, :+
        MOV32 tmceilingz, opentop
        MOV16 ceilingline, lnid
:       BLE32 openbottom, tmfloorz, :+
        MOV32 tmfloorz, openbottom
:       BGE32 lowfloor, tmdropoffz, :+
        MOV32 tmdropoffz, lowfloor
:       ISZ16 LB+LN_SPECIAL
        jeq @ok
        jmp add_spechit

; add lnid to the touched lines, with the overflow effects of §14.1
add_spechit:
        lda numspechit
        cmp #64
        bcs @ovf
        asl
        tax
        lda lnid
        sta spechit,x
        lda lnid+1
        sta spechit+1,x
@ovf:   INC16 numspechit
        lda numspechit
        cmp #9
        jcc @r
        cmp #15
        jcs @r
        ; value = 0x01C09C98 + 62 * line
        MOV16 ma, lnid
        CLR16 ma+2
        LDI32 mb, 62
        jsr imul32
        ADDI32 mp_t, mr, $01C09C98
        lda numspechit
        cmp #9
        bne :+
        MOV32 bx_top, mp_t
        jmp @r
:       cmp #10
        bne :+
        MOV32 bx_bottom, mp_t
        jmp @r
:       cmp #11
        bne :+
        MOV32 bx_left, mp_t
        jmp @r
:       cmp #12
        bne :+
        MOV32 bx_right, mp_t
        jmp @r
:       cmp #13
        bne :+
        lda in_change_sector
        beq @r
        lda #1
        sta crushchange
        jmp @r
:       lda in_change_sector
        beq @r
        lda #0
        sta nofit
@r:     sec
        rts

; ---------------------------------------------------------------------------
; P_TryMove(tm_id, tm_x, tm_y) -> carry
; ---------------------------------------------------------------------------
.segment "BSS"
tmv_id:   .res 2
tmv_oldx: .res 4
tmv_oldy: .res 4
tmv_t:    .res 4
tmv_side: .res 1
.segment "CODE"
try_move:
        PUSHV tmv_id, 10
        MOV16 tmv_id, tm_id
        lda tmv_id
        ldx tmv_id+1
        jsr cur_push
        lda #0
        sta floatok
        jsr check_position
        bcs :+
        jmp @fail
:       lda CUR+MO_FLAGS+1
        and #>MF_NO_CLIPPING
        jne @move
        SUB32 tmv_t, tmceilingz, tmfloorz
        JLT32 tmv_t, CUR+MO_HEIGHT, @fail
        lda #1
        sta floatok
        lda CUR+MO_FLAGS+1
        and #>MF_TELEPORTING
        jne @nt
        SUB32 tmv_t, tmceilingz, CUR+MO_Z
        JLT32 tmv_t, CUR+MO_HEIGHT, @fail
        SUB32 tmv_t, tmfloorz, CUR+MO_Z
        SCMPI32 tmv_t, 24*FRACUNIT+1
        jpl @fail
@nt:    lda CUR+MO_FLAGS+1
        and #>(MF_CROSSES_LEDGES|MF_FLOATS)
        bne @move
        SUB32 tmv_t, tmfloorz, tmdropoffz
        SCMPI32 tmv_t, 24*FRACUNIT+1
        jpl @fail
@move:  MOV16 ul_id, tmv_id
        jsr unset_thing_position
        MOV32 tmv_oldx, CUR+MO_X
        MOV32 tmv_oldy, CUR+MO_Y
        MOV32 CUR+MO_FLOORZ, tmfloorz
        MOV32 CUR+MO_CEILZ, tmceilingz
        MOV32 CUR+MO_X, tm_x
        MOV32 CUR+MO_Y, tm_y
        MOV16 ul_id, tmv_id
        jsr set_thing_position
        lda CUR+MO_FLAGS+1
        and #>(MF_TELEPORTING|MF_NO_CLIPPING)
        jne @ok
@cross: ; while (numspechit--)
        ISZ16 numspechit
        php
        DEC16 numspechit
        plp
        jeq @ok
        lda numspechit+1
        jmi @ok
        lda numspechit
        cmp #64
        bcs @cross
        asl
        tax
        lda spechit,x
        sta lnid
        lda spechit+1,x
        sta lnid+1
        jsr ln_fetch
        MOV32 px, CUR+MO_X
        MOV32 py, CUR+MO_Y
        jsr point_on_line_side
        sta tmv_side
        MOV32 px, tmv_oldx
        MOV32 py, tmv_oldy
        jsr point_on_line_side
        cmp tmv_side
        jeq @cross
        sta cs_side
        ISZ16 LB+LN_SPECIAL
        jeq @cross
        MOV16 cs_line, lnid
        MOV16 cs_thing, tmv_id
        jsr cross_special_line
        jmp @cross
@ok:    jsr cur_pop
        POPV tmv_id, 10
        sec
        rts
@fail:  jsr cur_pop
        POPV tmv_id, 10
        clc
        rts

; ---------------------------------------------------------------------------
; P_SlideMove (CUR = the player's body)
; ---------------------------------------------------------------------------
.segment "BSS"
sl_hit:   .res 1
sl_leadx: .res 4
sl_leady: .res 4
sl_trailx: .res 4
sl_traily: .res 4
sl_best:  .res 4
sl_line:  .res 2
sl_newx:  .res 4
sl_newy:  .res 4
tmxmove:  .res 4
tmymove:  .res 4
.segment "CODE"
slide_move:
        lda #0
        sta sl_hit
@retry: inc sl_hit
        lda sl_hit
        cmp #3
        jeq @stair
        lda CUR+MO_MOMX+3
        bmi @xl
        ISZ32 CUR+MO_MOMX
        beq @xl
        ADD32 sl_leadx, CUR+MO_X, CUR+MO_RADIUS
        SUB32 sl_trailx, CUR+MO_X, CUR+MO_RADIUS
        jmp @y
@xl:    SUB32 sl_leadx, CUR+MO_X, CUR+MO_RADIUS
        ADD32 sl_trailx, CUR+MO_X, CUR+MO_RADIUS
@y:     lda CUR+MO_MOMY+3
        bmi @yl
        ISZ32 CUR+MO_MOMY
        beq @yl
        ADD32 sl_leady, CUR+MO_Y, CUR+MO_RADIUS
        SUB32 sl_traily, CUR+MO_Y, CUR+MO_RADIUS
        jmp @tr
@yl:    SUB32 sl_leady, CUR+MO_Y, CUR+MO_RADIUS
        ADD32 sl_traily, CUR+MO_Y, CUR+MO_RADIUS
@tr:    LDI32 sl_best, FRACUNIT+1
        MOV32 pt_x1, sl_leadx
        MOV32 pt_y1, sl_leady
        jsr sl_trace
        MOV32 pt_x1, sl_trailx
        MOV32 pt_y1, sl_leady
        jsr sl_trace
        MOV32 pt_x1, sl_leadx
        MOV32 pt_y1, sl_traily
        jsr sl_trace
        EQ32 sl_best, fu1_c
        jeq @stair
        SUBI32 sl_best, sl_best, $800
        SCMPI32 sl_best, 1
        jmi @rem
        FMUL sl_newx, CUR+MO_MOMX, sl_best
        FMUL sl_newy, CUR+MO_MOMY, sl_best
        MOV16 tm_id, curid
        ADD32 tm_x, CUR+MO_X, sl_newx
        ADD32 tm_y, CUR+MO_Y, sl_newy
        jsr try_move
        jcc @stair
@rem:   ; best = FRACUNIT - (best + 0x800)
        ADDI32 sl_best, sl_best, $800
        LDI32 mp_t, FRACUNIT
        SUB32 sl_best, mp_t, sl_best
        SCMPI32 sl_best, FRACUNIT+1
        bmi :+
        LDI32 sl_best, FRACUNIT
:       SCMPI32 sl_best, 1
        bpl :+
        rts
:       FMUL tmxmove, CUR+MO_MOMX, sl_best
        FMUL tmymove, CUR+MO_MOMY, sl_best
        jsr hit_slide_line
        MOV32 CUR+MO_MOMX, tmxmove
        MOV32 CUR+MO_MOMY, tmymove
        MOV16 tm_id, curid
        ADD32 tm_x, CUR+MO_X, tmxmove
        ADD32 tm_y, CUR+MO_Y, tmymove
        jsr try_move
        jcc @retry
        rts
@stair: MOV16 tm_id, curid
        MOV32 tm_x, CUR+MO_X
        ADD32 tm_y, CUR+MO_Y, CUR+MO_MOMY
        jsr try_move
        bcs :+
        MOV16 tm_id, curid
        ADD32 tm_x, CUR+MO_X, CUR+MO_MOMX
        MOV32 tm_y, CUR+MO_Y
        jsr try_move
:       rts
fu1_c:  .dword FRACUNIT+1

sl_trace:
        ADD32 pt_x2, pt_x1, CUR+MO_MOMX
        ADD32 pt_y2, pt_y1, CUR+MO_MOMY
        lda #PT_ADDLINES
        sta pt_flags
        LDI16 pt_trav, ptr_slide_traverse
        jmp path_traverse

ptr_slide_traverse:
        MOV16 lnid, ic_id
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        bne @two
        MOV32 px, CUR+MO_X
        MOV32 py, CUR+MO_Y
        jsr point_on_line_side
        cmp #0
        jeq @blk
        sec
        rts
@two:   jsr line_opening
        JLT32 openrange, CUR+MO_HEIGHT, @blk
        SUB32 mp_t, opentop, CUR+MO_Z
        BLT32 mp_t, CUR+MO_HEIGHT, @blk
        SUB32 mp_t, openbottom, CUR+MO_Z
        SCMPI32 mp_t, 24*FRACUNIT+1
        bpl @blk
        sec
        rts
@blk:   BGE32 ic_frac, sl_best, :+
        MOV32 sl_best, ic_frac
        MOV16 sl_line, lnid
:       clc
        rts

; P_HitSlideLine(sl_line) on tmxmove/tmymove
hit_slide_line:
        MOV16 lnid, sl_line
        jsr ln_fetch
        lda LB+LN_SLOPE
        cmp #ST_HORIZONTAL
        bne :+
        CLR32 tmymove
        rts
:       cmp #ST_VERTICAL
        bne :+
        CLR32 tmxmove
        rts
:       MOV32 px, CUR+MO_X
        MOV32 py, CUR+MO_Y
        jsr point_on_line_side
        sta tmv_side
        MOV32 ang_x, LB+LN_DX
        MOV32 ang_y, LB+LN_DY
        jsr point_to_angle
        MOV32 hs_line, ang_r
        lda tmv_side
        beq :+
        lda hs_line+3
        eor #$80
        sta hs_line+3
:       MOV32 ang_x, tmxmove
        MOV32 ang_y, tmymove
        jsr point_to_angle
        SUB32 hs_delta, ang_r, hs_line
        UCMPI32 hs_delta, ANG180+1
        bcc :+
        lda hs_delta+3
        eor #$80
        sta hs_delta+3
:       MOV32 ma, tmxmove
        MOV32 mb, tmymove
        jsr aprox_dist
        MOV32 hs_len, mr
        MOV32 ma, hs_delta
        jsr angle_to_fine
        jsr fine_cos
        FMUL hs_len, hs_len, fcos
        MOV32 ma, hs_line
        jsr angle_to_fine
        jsr fine_sincos
        FMUL tmxmove, hs_len, fcos
        FMUL tmymove, hs_len, fsin
        rts
.segment "BSS"
hs_line:  .res 4
hs_delta: .res 4
hs_len:   .res 4
.segment "CODE"

; ---------------------------------------------------------------------------
; aiming and shooting
; ---------------------------------------------------------------------------
.segment "BSS"
am_src:    .res 2       ; shooter
am_ang:    .res 4
am_range:  .res 4
am_slope:  .res 4       ; result / shot slope
attackrange: .res 4
linetarget: .res 2
shootthing: .res 2
shootz:    .res 4
aimslope:  .res 4
topslope:  .res 4
bottomslope: .res 4
la_damage: .res 4
at_dist:   .res 4
at_buf:    .res 16
.segment "CODE"

; set trace end points: pt_x1,y1 = shooter pos, pt_x2,y2 = + (range>>16)*cos/sin
aim_setup:
        OGET at_buf, am_src, MO_X, 8
        MOV32 pt_x1, at_buf
        MOV32 pt_y1, at_buf+4
        MOV32 ma, am_ang
        jsr angle_to_fine
        jsr fine_sincos
        FTOI ma, am_range
        MOV32 mb, fcos
        jsr imul32
        ADD32 pt_x2, pt_x1, mr
        FTOI ma, am_range
        MOV32 mb, fsin
        jsr imul32
        ADD32 pt_y2, pt_y1, mr
        MOV16 shootthing, am_src
        ; shootz = z + height/2 + 8
        OGET at_buf, am_src, MO_Z, 4
        OGET at_buf+4, am_src, MO_HEIGHT, 4
        ASR32 at_buf+4
        ADD32 shootz, at_buf, at_buf+4
        ADDI32 shootz, shootz, 8*FRACUNIT
        MOV32 attackrange, am_range
        lda #PT_ADDLINES|PT_ADDTHINGS
        sta pt_flags
        rts

; P_AimLineAttack(am_src, am_ang, am_range) -> am_slope, linetarget
aim_line_attack:
        jsr aim_setup
        LDI32 topslope, 40960
        LDI32 bottomslope, -40960
        CLR16 linetarget
        LDI16 pt_trav, ptr_aim_traverse
        jsr path_traverse
        ISZ16 linetarget
        bne :+
        CLR32 am_slope
        rts
:       MOV32 am_slope, aimslope
        rts

; FixedMul(attackrange, ic_frac) -> at_dist
at_distance:
        FMUL at_dist, attackrange, ic_frac
        rts

; line sectors: mu_f = front floor, mu_f+4 front ceil, mu_t back floor, mu_t2 back ceil
; (back values only valid if LB has side1)
at_line_sectors:
        RGET mu_f, T_SEC, LB+LN_FRONT, SC_FLOOR, 8
        lda LB+LN_SIDE1+1
        bmi :+
        RGET mu_t, T_SEC, LB+LN_BACK, SC_FLOOR, 8
:       rts
; Z set if floors equal (for lines without back side: never equal)
.macro FLOORS_EQ
        lda LB+LN_SIDE1+1
        eor #$80                 ; no back -> A positive non zero ... handled below
.endmacro

ptr_aim_traverse:
        lda ic_kind
        jeq @thing
        MOV16 lnid, ic_id
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        bne :+
        clc
        rts
:       jsr line_opening
        BLT32 openbottom, opentop, :+
        clc
        rts
:       jsr at_distance
        jsr at_line_sectors
        lda LB+LN_SIDE1+1
        bmi @fd
        EQ32 mu_f, mu_t
        beq @ceil
@fd:    SUB32 ma, openbottom, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BLE32 mr, bottomslope, @ceil
        MOV32 bottomslope, mr
@ceil:  lda LB+LN_SIDE1+1
        bmi @cd
        EQ32 mu_f+4, mu_t2
        beq @chk
@cd:    SUB32 ma, opentop, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BGE32 mr, topslope, @chk
        MOV32 topslope, mr
@chk:   BLE32 topslope, bottomslope, :+
        sec
        rts
:       clc
        rts
@thing: EQ16 ic_id, shootthing
        bne :+
        sec
        rts
:       OGET at_buf, ic_id, MO_FLAGS, 4
        lda at_buf
        and #MF_SHOOTABLE
        bne :+
        sec
        rts
:       jsr at_distance
        OGET at_buf, ic_id, MO_Z, 4
        OGET at_buf+4, ic_id, MO_HEIGHT, 4
        ADD32 ma, at_buf, at_buf+4
        SUB32 ma, ma, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        MOV32 at_buf+8, mr                 ; thingtopslope
        BGE32 mr, bottomslope, :+
        sec
        rts
:       SUB32 ma, at_buf, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        MOV32 at_buf+12, mr                ; thingbottomslope
        BLE32 mr, topslope, :+
        sec
        rts
:       BLE32 at_buf+8, topslope, :+
        MOV32 at_buf+8, topslope
:       BGE32 at_buf+12, bottomslope, :+
        MOV32 at_buf+12, bottomslope
:       ADD32 aimslope, at_buf+8, at_buf+12
        lda aimslope+3
        bpl :+
        INC32 aimslope
:       ASR32 aimslope
        MOV16 linetarget, ic_id
        clc
        rts

; P_LineAttack(am_src, am_ang, am_range, am_slope, la_damage)
line_attack:
        jsr aim_setup
        MOV32 aimslope, am_slope
        LDI16 pt_trav, ptr_shoot_traverse
        jmp path_traverse

; hit point: frac = ic_frac - FixedDiv(A units, attackrange) -> sp_x, sp_y, sp_z
hit_point:
        sta at_buf+3
        lda #0
        sta at_buf
        sta at_buf+1
        sta at_buf+2
        lda at_buf+3
        sta at_buf+2
        lda #0
        sta at_buf+3
        FDIV at_buf, at_buf, attackrange
        SUB32 at_buf, ic_frac, at_buf
        FMUL sp_x, tr_dx, at_buf
        ADD32 sp_x, sp_x, tr_x
        FMUL sp_y, tr_dy, at_buf
        ADD32 sp_y, sp_y, tr_y
        FMUL at_buf+4, at_buf, attackrange
        FMUL sp_z, aimslope, at_buf+4
        ADD32 sp_z, sp_z, shootz
        rts

ptr_shoot_traverse:
        lda ic_kind
        jeq @thing
        MOV16 lnid, ic_id
        jsr ln_fetch
        ISZ16 LB+LN_SPECIAL
        beq :+
        MOV16 ss_line, lnid
        MOV16 ss_thing, shootthing
        jsr shoot_special_line
        MOV16 lnid, ic_id
        jsr ln_fetch
:       lda LB+LN_FLAGS
        and #ML_TWOSIDED
        jeq @hitl
        jsr line_opening
        jsr at_distance
        jsr at_line_sectors
        lda LB+LN_SIDE1+1
        bmi @fd
        EQ32 mu_f, mu_t
        beq @ceil
@fd:    SUB32 ma, openbottom, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BGT32 mr, aimslope, @hitl
@ceil:  lda LB+LN_SIDE1+1
        bmi @cd
        EQ32 mu_f+4, mu_t2
        beq @fly
@cd:    SUB32 ma, opentop, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BLT32 mr, aimslope, @hitl
@fly:   sec
        rts
@hitl:
.ifdef PTDBG
        MOV16 pt_dbg, lnid
        MOV32 pt_dbg2, ic_frac
.endif
        lda #4
        jsr hit_point
        RGET sk_buf, T_SEC, LB+LN_FRONT, SC_FLOOR, 12        ; floor, ceil, floorpic, ceilpic
        lda sk_buf+10
        cmp #<SKYFLATNUM
        bne @puff
        lda sk_buf+11
        cmp #>SKYFLATNUM
        bne @puff
        BGT32 sp_z, sk_buf+4, @nop
        lda LB+LN_SIDE1+1
        bmi @puff
        RGET mu_t, T_SEC, LB+LN_BACK, SC_CEILPIC, 2
        lda mu_t
        cmp #<SKYFLATNUM
        bne @puff
        lda mu_t+1
        cmp #>SKYFLATNUM
        beq @nop
@puff:  jsr spawn_puff
@nop:   clc
        rts
@thing: EQ16 ic_id, shootthing
        bne :+
        sec
        rts
:
        OGET at_buf, ic_id, MO_FLAGS, 4
        lda at_buf
        and #MF_SHOOTABLE
        bne :+
        sec
        rts
:       lda at_buf+2
        sta at_nb                       ; no blood flag byte
        jsr at_distance
        OGET at_buf, ic_id, MO_Z, 4
        OGET at_buf+4, ic_id, MO_HEIGHT, 4
        ADD32 ma, at_buf, at_buf+4
        SUB32 ma, ma, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BGE32 mr, aimslope, :+
        sec
        rts
:       SUB32 ma, at_buf, shootz
        MOV32 mb, at_dist
        jsr fixdiv
        BLE32 mr, aimslope, :+
        sec
        rts
:       lda #10
        jsr hit_point
        lda at_nb
        and #<(MF_NO_BLOOD >> 16)
        beq :+
        jsr spawn_puff
        jmp @dm
:       MOV32 pb_dmg, la_damage
        jsr spawn_blood
@dm:    ISZ32 la_damage
        beq :+
        MOV16 dm_target, ic_id
        MOV16 dm_inflictor, shootthing
        MOV16 dm_source, shootthing
        MOV32 dm_amount, la_damage
        jsr damage_mobj
:       clc
        rts
.segment "BSS"
at_nb: .res 1
sk_buf: .res 12
.segment "CODE"

; ---------------------------------------------------------------------------
; P_UseLines (player 0)
; ---------------------------------------------------------------------------
use_lines:
        MOV16 am_src, pl_mo
        OGET am_ang, pl_mo, MO_ANGLE, 4
        OGET at_buf, pl_mo, MO_X, 8
        MOV32 pt_x1, at_buf
        MOV32 pt_y1, at_buf+4
        MOV32 ma, am_ang
        jsr angle_to_fine
        jsr fine_sincos
        LDI32 ma, 64
        MOV32 mb, fcos
        jsr imul32
        ADD32 pt_x2, pt_x1, mr
        LDI32 ma, 64
        MOV32 mb, fsin
        jsr imul32
        ADD32 pt_y2, pt_y1, mr
        lda #PT_ADDLINES
        sta pt_flags
        LDI16 pt_trav, ptr_use_traverse
        jmp path_traverse

ptr_use_traverse:
        MOV16 lnid, ic_id
        jsr ln_fetch
        ISZ16 LB+LN_SPECIAL
        bne @sp
        jsr line_opening
        SCMPI32 openrange, 1
        bpl :+
        MOV16 snd_org, pl_mo
        lda #sfx_noway
        jsr start_sound
        clc
        rts
:       sec
        rts
@sp:    OGET at_buf, pl_mo, MO_X, 8
        MOV32 px, at_buf
        MOV32 py, at_buf+4
        jsr point_on_line_side
        sta us_side
        MOV16 us_line, lnid
        MOV16 us_thing, pl_mo
        jsr use_special_line
        clc
        rts

; ---------------------------------------------------------------------------
; P_RadiusAttack(bombspot, bombsource, bombdamage)
; ---------------------------------------------------------------------------
.segment "BSS"
bombspot:   .res 2
bombsource: .res 2
bombdamage: .res 4
ra_buf:     .res 16
.segment "CODE"
radius_attack:
        OGET ra_buf, bombspot, MO_X, 8
        ; dist = damage << 16
        lda bombdamage
        sta ra_buf+10
        lda bombdamage+1
        sta ra_buf+11
        lda #0
        sta ra_buf+8
        sta ra_buf+9
        ADD32 bx_top, ra_buf+4, ra_buf+8
        SUB32 bx_bottom, ra_buf+4, ra_buf+8
        ADD32 bx_right, ra_buf, ra_buf+8
        SUB32 bx_left, ra_buf, ra_buf+8
        lda #0
        jsr cell_range
        LDI16 it_func, pit_radius_attack
        ; rows outer, columns inner
        MOV16 cp_by, cp_yl
@yl:    SCMP16 cp_yh, cp_by
        bmi @done
        MOV16 cp_bx, cp_xl
@xl:    SCMP16 cp_xh, cp_bx
        bmi @yn
        MOV16 bk_x, cp_bx
        MOV16 bk_y, cp_by
        PUSHV cp_xl, 12
        jsr block_things_iterator
        POPV cp_xl, 12
        LDI16 it_func, pit_radius_attack
        INC16 cp_bx
        jmp @xl
@yn:    INC16 cp_by
        jmp @yl
@done:  rts

pit_radius_attack:
        OGET ra_buf, it_obj, MO_FLAGS, 4
        lda ra_buf
        and #MF_SHOOTABLE
        jeq @ok
        OGET ra_buf, it_obj, MO_TYPE, 1
        lda ra_buf
        cmp #MT_CYBERDEMON
        jeq @ok
        cmp #MT_SPIDER_MASTERMIND
        jeq @ok
        OGET ra_buf, it_obj, MO_X, 8
        OGET ra_buf+8, bombspot, MO_X, 8
        SUB32 mp_t, ra_buf, ra_buf+8
        lda mp_t+3
        bpl :+
        NEG32 mp_t
:       SUB32 mp_t2, ra_buf+4, ra_buf+12
        lda mp_t2+3
        bpl :+
        NEG32 mp_t2
:       BGT32 mp_t, mp_t2, :+
        MOV32 mp_t, mp_t2
:       OGET ra_buf, it_obj, MO_RADIUS, 4
        SUB32 mp_t, mp_t, ra_buf
        FTOI mp_t2, mp_t
        lda mp_t2+3
        bpl :+
        CLR32 mp_t2
:       BGE32 mp_t2, bombdamage, @ok
        MOV16 cs_t1, it_obj
        MOV16 cs_t2, bombspot
        PUSHV mp_t2, 4
        jsr check_sight
        php
        POPV mp_t2, 4
        plp
        bcc @ok
        MOV16 dm_target, it_obj
        MOV16 dm_inflictor, bombspot
        MOV16 dm_source, bombsource
        SUB32 dm_amount, bombdamage, mp_t2
        jsr damage_mobj
@ok:    sec
        rts

; ---------------------------------------------------------------------------
; P_ChangeSector(chg_sec, crushchange) -> nofit
; ---------------------------------------------------------------------------
.segment "BSS"
chg_sec: .res 2
in_change_sector: .res 1
chg_box: .res 8
.segment "CODE"
change_sector:
        lda #0
        sta nofit
        lda #1
        sta in_change_sector
        RGET chg_box, T_SEC, chg_sec, SC_BBOX, 8     ; top, bottom, left, right
        MOV16 cp_xl, chg_box+4
        MOV16 cp_xh, chg_box+6
        MOV16 cp_yl, chg_box+2
        MOV16 cp_yh, chg_box
        LDI16 it_func, pit_change_sector
        lda #1
        jsr cells_iterate_keepfunc
        lda #0
        sta in_change_sector
        rts

; like cells_iterate with things, but it_func is restored for each cell
cells_iterate_keepfunc:
        MOV16 cp_bx, cp_xl
@xl:    SCMP16 cp_xh, cp_bx
        bmi @done
        MOV16 cp_by, cp_yl
@yl:    SCMP16 cp_yh, cp_by
        bmi @xn
        MOV16 bk_x, cp_bx
        MOV16 bk_y, cp_by
        PUSHV cp_xl, 12
        jsr block_things_iterator
        POPV cp_xl, 12
        LDI16 it_func, pit_change_sector
        INC16 cp_by
        jmp @yl
@xn:    INC16 cp_bx
        jmp @xl
@done:  rts

.segment "BSS"
pcs_id: .res 2
pcs_buf: .res 16
.segment "CODE"
pit_change_sector:
        MOV16 pcs_id, it_obj
        lda pcs_id
        ldx pcs_id+1
        jsr cur_push
        jsr thing_height_clip
        bcc :+
        jmp @ok
:       lda CUR+MO_HEALTH+3
        bmi @gib
        ISZ32 CUR+MO_HEALTH
        bne @alive
@gib:   SETSTATE pcs_id, S_CRUSHED_REMAINS
        lda CUR+MO_FLAGS
        and #<~MF_SOLID
        sta CUR+MO_FLAGS
        CLR32 CUR+MO_HEIGHT
        CLR32 CUR+MO_RADIUS
        jmp @ok
@alive: lda CUR+MO_FLAGS+2
        and #<(MF_DROPPED >> 16)
        beq :+
        lda pcs_id
        ldx pcs_id+1
        jsr remove_mobj
        jmp @ok
:       lda CUR+MO_FLAGS
        and #MF_SHOOTABLE
        jeq @ok
        lda #1
        sta nofit
        lda crushchange
        jeq @ok
        lda leveltime
        and #3
        jne @ok
        MOV16 dm_target, pcs_id
        CLR16 dm_inflictor
        CLR16 dm_source
        LDI32 dm_amount, 10
        PUSHV pcs_id, 2
        jsr damage_mobj
        POPV pcs_id, 2
        MOV32 sp_x, CUR+MO_X
        MOV32 sp_y, CUR+MO_Y
        MOV32 sp_z, CUR+MO_HEIGHT
        lda sp_z+3
        bpl :+
        INC32 sp_z
:       ASR32 sp_z
        ADD32 sp_z, sp_z, CUR+MO_Z
        lda #MT_BLOOD
        sta sp_type
        jsr spawn_mobj
        lda #12
        jsr spread
        OPUT spawned, MO_MOMX, 4, mo_tmp
        lda #12
        jsr spread
        OPUT spawned, MO_MOMY, 4, mo_tmp
@ok:    jsr cur_pop
        sec
        rts

; P_ThingHeightClip (CUR) -> carry set = fits
thing_height_clip:
        ldx #0
        EQ32 CUR+MO_Z, CUR+MO_FLOORZ
        bne :+
        inx
:       stx pcs_buf
        PUSHV pcs_buf, 1
        MOV16 tm_id, curid
        MOV32 tm_x, CUR+MO_X
        MOV32 tm_y, CUR+MO_Y
        jsr check_position
        POPV pcs_buf, 1
        MOV32 CUR+MO_FLOORZ, tmfloorz
        MOV32 CUR+MO_CEILZ, tmceilingz
        lda pcs_buf
        beq :+
        MOV32 CUR+MO_Z, CUR+MO_FLOORZ
        jmp @fit
:       ADD32 pcs_buf+4, CUR+MO_Z, CUR+MO_HEIGHT
        BLE32 pcs_buf+4, CUR+MO_CEILZ, @fit
        SUB32 CUR+MO_Z, CUR+MO_CEILZ, CUR+MO_HEIGHT
@fit:   SUB32 pcs_buf+4, CUR+MO_CEILZ, CUR+MO_FLOORZ
        BLT32 pcs_buf+4, CUR+MO_HEIGHT, :+
        sec
        rts
:       clc
        rts

; ---------------------------------------------------------------------------
; P_TeleportMove(tm_id, tm_x, tm_y) -> carry
; ---------------------------------------------------------------------------
teleport_move:
        MOV16 tmthing, tm_id
        OGET tmflags, tm_id, MO_FLAGS, 4
        MOV32 tmx, tm_x
        MOV32 tmy, tm_y
        OGET mp_r, tm_id, MO_RADIUS, 4
        ADD32 bx_top, tm_y, mp_r
        SUB32 bx_bottom, tm_y, mp_r
        ADD32 bx_right, tm_x, mp_r
        SUB32 bx_left, tm_x, mp_r
        MOV32 px, tm_x
        MOV32 py, tm_y
        jsr point_in_subsector
        LDI16 ceilingline, $ff00
        RGET tmfloorz, T_SEC, pis_sec, SC_FLOOR, 8
        MOV32 tmdropoffz, tmfloorz
        jsr inc_validcount
        CLR16 numspechit
        lda #1
        jsr cell_range
        PUSHV tm_id, 10
        LDI16 it_func, pit_stomp_thing
        lda #1
        jsr cells_iterate
        php
        POPV tm_id, 10
        plp
        bcs :+
        rts
:       MOV16 ul_id, tm_id
        jsr unset_thing_position
        OPUT tm_id, MO_FLOORZ, 8, tmfloorz
        OPUT tm_id, MO_X, 4, tm_x
        OPUT tm_id, MO_Y, 4, tm_y
        MOV16 ul_id, tm_id
        jsr set_thing_position
        sec
        rts

pit_stomp_thing:
        OGET mp_o, it_obj, MO_FLAGS, 4
        lda mp_o
        and #MF_SHOOTABLE
        bne :+
@ok:    sec
        rts
:       OGET mp_o+4, it_obj, MO_RADIUS, 4
        OGET mp_t, tmthing, MO_RADIUS, 4
        ADD32 mp_r, mp_o+4, mp_t
        OGET mp_o+8, it_obj, MO_X, 8
        SUB32 mp_t, mp_o+8, tmx
        lda mp_t+3
        bpl :+
        NEG32 mp_t
:       JGE32 mp_t, mp_r, @ok
        SUB32 mp_t, mp_o+12, tmy
        lda mp_t+3
        bpl :+
        NEG32 mp_t
:       JGE32 mp_t, mp_r, @ok
        EQ16 it_obj, tmthing
        jeq @ok
        OGET mp_t, tmthing, MO_PLAYER, 1
        lda mp_t
        bne :+
        lda gamemap
        cmp #30
        beq :+
        clc
        rts
:       MOV16 dm_target, it_obj
        MOV16 dm_inflictor, tmthing
        MOV16 dm_source, tmthing
        LDI32 dm_amount, 10000
        jsr damage_mobj
        sec
        rts
