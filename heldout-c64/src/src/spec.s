; ---------------------------------------------------------------------------
; spec.s -- chapter 08: sectors, movers, line specials, switches, teleports
; ---------------------------------------------------------------------------
; door types
DR_NORMAL = 0
DR_CLOSE30 = 1
DR_CLOSE = 2
DR_OPEN = 3
DR_RAISE5 = 4
DR_BLAZERAISE = 5
DR_BLAZEOPEN = 6
DR_BLAZECLOSE = 7
; floor types
FL_LOWER = 0
FL_LOWER_TO_LOWEST = 1
FL_TURBO_LOWER = 2
FL_RAISE = 3
FL_RAISE_NEAREST = 4
FL_RAISE_TO_TEXTURE = 5
FL_LOWER_AND_CHANGE = 6
FL_RAISE24 = 7
FL_RAISE24_CHANGE = 8
FL_RAISE_CRUSH = 9
FL_RAISE_TURBO = 10
FL_DONUT_RAISE = 11
FL_RAISE512 = 12
; ceiling types
CL_LOWER_TO_FLOOR = 0
CL_RAISE_TO_HIGHEST = 1
CL_LOWER_AND_CRUSH = 2
CL_CRUSH_RAISE = 3
CL_FAST_CRUSH = 4
CL_SILENT_CRUSH = 5
; plat types
PL_PERPETUAL = 0
PL_DWUS = 1
PL_RAISE_CHANGE = 2
PL_RAISE_NEAREST_CHANGE = 3
PL_BLAZE_DWUS = 4
MAXCEILINGS = 30
MAXPLATS = 30
MAXBUTTONS = 16

.segment "ZEROPAGE"
sx_t:     .res 4
.segment "BSS"
ev_tag:   .res 2
ev_line:  .res 2
ev_thing: .res 2
ev_sec:   .res 2        ; current tagged sector (-1 before the first)
ev_rtn:   .res 1
ev_type:  .res 1
ev_amount: .res 1
ev_front: .res 2
SB:       .res 64       ; sector buffer
sb_id:    .res 2
sx_h:     .res 4
sx_n:     .res 2
sx_i:     .res 2
sx_ln:    .res 2
sx_other: .res 2
sx_cnt:   .res 1
; (sx_buf is in LOWBSS: it receives whole sector records)
.pushseg
.segment "LOWBSS"
sx_buf:   .res 64
.popseg
activeceilings: .res 2*MAXCEILINGS
activeplats:    .res 2*MAXPLATS
; buttons: line(2) where(1) texture(2) timer(1)
btn_line: .res 2*MAXBUTTONS
btn_where: .res MAXBUTTONS
btn_tex:  .res 2*MAXBUTTONS
btn_timer: .res MAXBUTTONS
scroll_lines: .res 2*64
numscroll: .res 1
totalsecret: .res 2
.segment "CODE"

; ---------------------------------------------------------------------------
; sector helpers
; ---------------------------------------------------------------------------
sec_load:
        sta sb_id
        stx sb_id+1
        RGET SB, T_SEC, sb_id, 0, 64
        rts
sec_store:
        RPUT T_SEC, sb_id, 0, 64, SB
        jmp sight_changed

; next sector with tag ev_tag after ev_sec -> carry set, ev_sec
next_tagged:
@lp:    INC16 ev_sec
        EQ16 ev_sec, numsectors
        bne :+
        clc
        rts
:       RGET sx_buf, T_SEC, ev_sec, SC_TAG, 2
        EQ16 sx_buf, ev_tag
        bne @lp
        sec
        rts
; carry set if sector ev_sec has an attached mover
ev_busy:
        RGET sx_buf, T_SEC, ev_sec, SC_SPECDATA, 2
        ISZ16 sx_buf
        beq :+
        sec
        rts
:       clc
        rts

; iterate the neighbours of sector SB (sb_id): call nb_func for each neighbour sector
; (sector id in sx_other, its first 16 bytes in sx_buf); LB holds the line
.segment "BSS"
nb_func: .res 2
.segment "CODE"
for_neighbours:
        MOV16 sx_n, SB+SC_LINECNT
        MOV16 sx_i, SB+SC_LINES
@lp:    ISZ16 sx_n
        bne :+
        rts
:       DEC16 sx_n
        RGET lnid, T_LBUF, sx_i, 0, 2
        INC16 sx_i
        jsr ln_fetch
        jsr get_next_sector
        bcc @lp
        RGET sx_buf, T_SEC, sx_other, 0, 16
        jsr @call
        jmp @lp
@call:  jmp (nb_func)

; getNextSector(LB, sb_id) -> carry, sx_other
get_next_sector:
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        bne :+
        clc
        rts
:       EQ16 LB+LN_FRONT, sb_id
        bne :+
        MOV16 sx_other, LB+LN_BACK
        lda LB+LN_SIDE1+1          ; no back side: no neighbour
        bpl @y
        clc
        rts
:       MOV16 sx_other, LB+LN_FRONT
@y:     sec
        rts

; P_FindLowestFloorSurrounding(SB) -> sx_h
find_lowest_floor:
        MOV32 sx_h, SB+SC_FLOOR
        LDI16 nb_func, @f
        jmp for_neighbours
@f:     BGE32 sx_buf+SC_FLOOR, sx_h, :+
        MOV32 sx_h, sx_buf+SC_FLOOR
:       rts
find_highest_floor:
        LDI32 sx_h, -500*FRACUNIT
        LDI16 nb_func, @f
        jmp for_neighbours
@f:     BLE32 sx_buf+SC_FLOOR, sx_h, :+
        MOV32 sx_h, sx_buf+SC_FLOOR
:       rts
find_lowest_ceiling:
        LDI32 sx_h, $7FFFFFFF
        LDI16 nb_func, @f
        jmp for_neighbours
@f:     BGE32 sx_buf+SC_CEIL, sx_h, :+
        MOV32 sx_h, sx_buf+SC_CEIL
:       rts
find_highest_ceiling:
        CLR32 sx_h
        LDI16 nb_func, @f
        jmp for_neighbours
@f:     BLE32 sx_buf+SC_CEIL, sx_h, :+
        MOV32 sx_h, sx_buf+SC_CEIL
:       rts
; P_FindNextHighestFloor(SB, own floor) -> sx_h (with the 22-entry limit quirk)
.segment "BSS"
nh_limit: .res 4
.segment "CODE"
find_next_floor:
        MOV32 nh_limit, SB+SC_FLOOR
        lda #0
        sta sx_cnt
        LDI16 nb_func, @f
        jsr for_neighbours
        lda sx_cnt
        bne :+
        MOV32 sx_h, SB+SC_FLOOR
:       rts
@f:     BLE32 sx_buf+SC_FLOOR, nh_limit, @r
        inc sx_cnt
        lda sx_cnt
        cmp #23
        bcc :+
        FATAL 40
:       cmp #1
        beq @set
        cmp #22
        bne :+
        MOV32 nh_limit, sx_buf+SC_FLOOR
:       BGE32 sx_buf+SC_FLOOR, sx_h, @r
@set:   MOV32 sx_h, sx_buf+SC_FLOOR
@r:     rts
; P_FindMinSurroundingLight(SB) -> sx_h (16 bit)
find_min_light:
        MOV16 sx_h, SB+SC_LIGHT
        LDI16 nb_func, @f
        jmp for_neighbours
@f:     SCMP16 sx_buf+SC_LIGHT, sx_h
        bpl :+
        MOV16 sx_h, sx_buf+SC_LIGHT
:       rts

; ---------------------------------------------------------------------------
; T_MovePlane(mp_sec, mp_speed, mp_dest, mp_crush, mp_fc, mp_dir) -> A: 0 ok, 1 crushed, 2 pastdest
; ---------------------------------------------------------------------------
.segment "BSS"
mp_sec:   .res 2
mp_speed: .res 4
mp_dest:  .res 4
mp_crush: .res 1
mp_fc:    .res 1
mp_dir:   .res 1
mp_fl:    .res 8
mp_last:  .res 4
mp_new:   .res 4
.segment "CODE"
.macro MP_H_TO_SEC
        jsr mp_store
.endmacro
mp_store:
        ldx #0
        lda mp_fc
        beq :+
        ldx #4
:       ldy #0
:       lda mp_new,y
        sta mp_fl,x
        inx
        iny
        cpy #4
        bne :-
        RPUT T_SEC, mp_sec, SC_FLOOR, 8, mp_fl
        jsr sight_changed
        MOV16 chg_sec, mp_sec
        lda mp_crush
        sta crushchange
        jmp change_sector

move_plane:
        RGET mp_fl, T_SEC, mp_sec, SC_FLOOR, 8
        ldx #0
        lda mp_fc
        beq :+
        ldx #4
:       ldy #0
:       lda mp_fl,x
        sta mp_last,y
        inx
        iny
        cpy #4
        bne :-
        lda mp_dir
        bmi @down
        ADD32 mp_new, mp_last, mp_speed
        BGT32 mp_new, mp_dest, @past
        jmp @norm
@down:  SUB32 mp_new, mp_last, mp_speed
        BLT32 mp_new, mp_dest, @past
@norm:  jsr mp_store
        lda nofit
        bne :+
        lda #0
        rts
:       lda mp_fc
        bne @ceil
        lda mp_dir
        bmi @back
        bpl @cr
@ceil:  lda mp_dir
        bpl @ok
@cr:    lda mp_crush
        cmp #1
        bne @back
        lda #1
        rts
@ok:    lda #0
        rts
@back:  MOV32 mp_new, mp_last
        jsr mp_store
        lda #1
        rts
@past:  MOV32 mp_new, mp_dest
        jsr mp_store
        lda nofit
        beq :+
        MOV32 mp_new, mp_last
        jsr mp_store
:       lda #2
        rts

; ---------------------------------------------------------------------------
; movers
; ---------------------------------------------------------------------------
; new mover of kind A for sector ev_sec; becomes CUR (caller pops). Attaches it if X != 0
new_mover:
        pha
        txa
        pha
        lda next_obj
        ldx next_obj+1
        sta sx_t
        stx sx_t+1
        INC16 next_obj
        lda sx_t
        ldx sx_t+1
        jsr cur_push
        ldx #127
        lda #0
:       sta CUR,x
        dex
        bpl :-
        pla
        tax
        pla
        sta CUR+TH_KIND
        MOV16 CUR+MV_SECTOR, ev_sec
        txa
        beq :+
        RPUT T_SEC, ev_sec, SC_SPECDATA, 2, curid
:       lda curid
        ldx curid+1
        jmp add_thinker

; remove the current mover (CUR) and detach its sector
mover_end:
        CLR16 sx_t
        RPUT T_SEC, CUR+MV_SECTOR, SC_SPECDATA, 2, sx_t
mover_delete:
        lda #K_DELETED
        sta CUR+TH_KIND
        rts

; sound helpers from a sector (stubbed positions)
.macro SSND s
        lda #s
        jsr sound_sec
.endmacro

mover_think:
        lda th_cur
        ldx th_cur+1
        jsr cur_push
        lda CUR+TH_KIND
        sec
        sbc #K_DOOR
        cmp #K_GLOW-K_DOOR+1
        bcs @r
        tax
        lda mv_hi,x
        pha
        lda mv_lo,x
        pha
        rts
@r:     jmp cur_pop
mv_lo:  .lobytes t_door-1, t_floor-1, t_plat-1, t_ceiling-1, t_flicker-1, t_flash-1, t_strobe-1, t_glow-1
mv_hi:  .hibytes t_door-1, t_floor-1, t_plat-1, t_ceiling-1, t_flicker-1, t_flash-1, t_strobe-1, t_glow-1

; prepare move_plane from CUR: speed, fc, dir, crush (A = fc, X = dest offset)
mp_from_cur:
        sta mp_fc
        ldy #0
:       lda CUR,x
        sta mp_dest,y
        inx
        iny
        cpy #4
        bne :-
        MOV16 mp_sec, CUR+MV_SECTOR
        MOV32 mp_speed, CUR+MV_SPEED
        lda CUR+MV_DIR
        sta mp_dir
        lda CUR+MV_CRUSH
        sta mp_crush
        rts
; dec 4-byte count at CUR+X; Z set if now 0
dec_cur32:
        lda CUR,x
        bne :++
        lda CUR+1,x
        bne :+
        lda CUR+2,x
        bne @b2
        dec CUR+3,x
@b2:    dec CUR+2,x
:       dec CUR+1,x
:       dec CUR,x
        lda CUR,x
        ora CUR+1,x
        ora CUR+2,x
        ora CUR+3,x
        rts

; ---- T_VerticalDoor ---------------------------------------------------------------------
t_door:
        lda CUR+MV_DIR
        jeq @wait
        cmp #2
        jeq @wait5
        cmp #1
        beq @up
        ; closing
        jsr door_floor_dest
        lda #1
        sta mp_fc
        lda #0
        sta mp_crush
        jsr move_plane
        cmp #2
        bne @cblk
        lda CUR+MV_TYPE
        cmp #DR_BLAZERAISE
        beq @endb
        cmp #DR_BLAZECLOSE
        beq @endb
        cmp #DR_NORMAL
        beq @end
        cmp #DR_CLOSE
        beq @end
        cmp #DR_CLOSE30
        jne @x
        lda #0
        sta CUR+MV_DIR
        LDI32 CUR+MV_COUNT, 35*30
        jmp @x
@endb:  jsr mover_end
        SSND sfx_bdcls
        jmp @x
@end:   jsr mover_end
        jmp @x
@cblk:  cmp #1
        jne @x
        lda CUR+MV_TYPE
        cmp #DR_BLAZECLOSE
        jeq @x
        cmp #DR_CLOSE
        jeq @x
        lda #1
        sta CUR+MV_DIR
        SSND sfx_doropn
        jmp @x
@up:    lda #1
        ldx #MV_DEST
        jsr mp_from_cur
        lda #0
        sta mp_crush
        jsr move_plane
        cmp #2
        jne @x
        lda CUR+MV_TYPE
        cmp #DR_BLAZERAISE
        beq :+
        cmp #DR_NORMAL
        bne :++
:       lda #0
        sta CUR+MV_DIR
        MOV32 CUR+MV_COUNT, CUR+MV_WAIT
        jmp @x
:       cmp #DR_CLOSE30
        beq @end
        cmp #DR_BLAZEOPEN
        beq @end
        cmp #DR_OPEN
        beq @end
        jmp @x
@wait:  ldx #MV_COUNT
        jsr dec_cur32
        bne @x
        lda CUR+MV_TYPE
        cmp #DR_BLAZERAISE
        bne :+
        lda #$ff
        sta CUR+MV_DIR
        SSND sfx_bdcls
        jmp @x
:       cmp #DR_NORMAL
        bne :+
        lda #$ff
        sta CUR+MV_DIR
        SSND sfx_dorcls
        jmp @x
:       cmp #DR_CLOSE30
        bne @x
        lda #1
        sta CUR+MV_DIR
        SSND sfx_doropn
        jmp @x
@wait5: ldx #MV_COUNT
        jsr dec_cur32
        bne @x
        lda CUR+MV_TYPE
        cmp #DR_RAISE5
        bne @x
        lda #1
        sta CUR+MV_DIR
        lda #DR_NORMAL
        sta CUR+MV_TYPE
        SSND sfx_doropn
@x:     jmp cur_pop

; closing door: destination = the sector's floor at this tic
door_floor_dest:
        RGET mp_dest, T_SEC, CUR+MV_SECTOR, SC_FLOOR, 4
        MOV16 mp_sec, CUR+MV_SECTOR
        MOV32 mp_speed, CUR+MV_SPEED
        lda CUR+MV_DIR
        sta mp_dir
        rts

; ---- EV_DoDoor(ev_tag, A = type) -> ev_rtn ------------------------------------------
ev_do_door:
        sta ev_type
        LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
@lp:    jsr next_tagged
        bcs :+
        lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda #K_DOOR
        ldx #1
        jsr new_mover
        lda ev_type
        sta CUR+MV_TYPE
        LDI32 CUR+MV_WAIT, 150
        LDI32 CUR+MV_SPEED, 2*FRACUNIT
        jsr find_lowest_ceiling
        SUBI32 CUR+MV_DEST, sx_h, 4*FRACUNIT
        lda ev_type
        cmp #DR_BLAZECLOSE
        bne :+
        lda #$ff
        sta CUR+MV_DIR
        LDI32 CUR+MV_SPEED, 8*FRACUNIT
        SSND sfx_bdcls
        jmp @nx
:       cmp #DR_CLOSE
        bne :+
        lda #$ff
        sta CUR+MV_DIR
        SSND sfx_dorcls
        jmp @nx
:       cmp #DR_CLOSE30
        bne :+
        MOV32 CUR+MV_DEST, SB+SC_CEIL
        lda #$ff
        sta CUR+MV_DIR
        SSND sfx_dorcls
        jmp @nx
:       lda #1
        sta CUR+MV_DIR
        lda ev_type
        cmp #DR_BLAZERAISE
        beq :+
        cmp #DR_BLAZEOPEN
        bne @nrm
:       LDI32 CUR+MV_SPEED, 8*FRACUNIT
        EQ32 CUR+MV_DEST, SB+SC_CEIL
        beq @nx
        SSND sfx_bdopn
        jmp @nx
@nrm:   EQ32 CUR+MV_DEST, SB+SC_CEIL
        beq @nx
        SSND sfx_doropn
@nx:    jsr cur_pop
        jmp @lp

; key check for the user ev_thing: A = color (0 blue, 1 yellow, 2 red), X = 0 switch / 1 door
; carry set = may go on
key_check:
        sta sx_t
        stx sx_t+1
        OGET sx_buf, ev_thing, MO_PLAYER, 1
        lda sx_buf
        bne :+
        clc
        rts
:       ldx sx_t
        lda pl_cards,x
        ora pl_cards+3,x
        beq :+
        sec
        rts
:       lda sx_t
        asl
        ora sx_t+1
        tax
        lda key_msg_lo,x
        sta pl_message
        lda key_msg_hi,x
        sta pl_message+1
        lda #sfx_oof
        jsr sound_full
        clc
        rts
key_msg_lo: .lobytes txt_need_blue_key_for_switch, txt_need_blue_key_for_door, txt_need_yellow_key_for_switch
            .lobytes txt_need_yellow_key_for_door, txt_need_red_key_for_switch, txt_need_red_key_for_door
key_msg_hi: .hibytes txt_need_blue_key_for_switch, txt_need_blue_key_for_door, txt_need_yellow_key_for_switch
            .hibytes txt_need_yellow_key_for_door, txt_need_red_key_for_switch, txt_need_red_key_for_door

; ---- EV_VerticalDoor(LB/ev_line, ev_thing) ---------------------------------------------
ev_vertical_door:
        lda LB+LN_SPECIAL
        ldx #1
        cmp #26
        beq @blue
        cmp #32
        beq @blue
        cmp #27
        beq @yel
        cmp #34
        beq @yel
        cmp #28
        beq @red
        cmp #33
        bne @go
@red:   lda #2
        bne @chk
@yel:   lda #1
        bne @chk
@blue:  lda #0
@chk:   jsr key_check
        bcs @go
        rts
@go:    lda LB+LN_SIDE1+1
        bpl :+
        FATAL 41
:       MOV16 ev_sec, LB+LN_BACK
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        ISZ16 SB+SC_SPECDATA
        jeq @new
        lda LB+LN_SPECIAL
        cmp #1
        beq @re
        cmp #26
        beq @re
        cmp #27
        beq @re
        cmp #28
        beq @re
        cmp #117
        jne @new
@re:    ; change the attached mover's "direction"
        lda SB+SC_SPECDATA
        ldx SB+SC_SPECDATA+1
        jsr cur_push
        OGET sx_buf, ev_thing, MO_PLAYER, 1
        lda CUR+TH_KIND
        cmp #K_DOOR
        bne @odd
        lda CUR+MV_DIR
        cmp #$ff
        bne :+
        lda #1
        sta CUR+MV_DIR
        jmp cur_pop
:       lda sx_buf
        beq :+
        lda #$ff
        sta CUR+MV_DIR
:       jmp cur_pop
@odd:   ; lift: wait; ceiling: speed; floor: new special
        ldx #MV_WAIT
        ldy #4
        cmp #K_PLAT
        beq @fld
        ldx #MV_SPEED
        cmp #K_CEIL
        beq @fld
        ldx #MV_NEWSPEC
        ldy #2
@fld:   stx sx_t
        sty sx_t+1
        ; is it raw -1 ?
        lda #$ff
:       and CUR,x
        inx
        dey
        bne :-
        cmp #$ff
        bne @nm1
        ; -1 -> 1
        ldx sx_t
        lda #1
        sta CUR,x
        lda #0
        ldy sx_t+1
        dey
:       inx
        sta CUR,x
        dey
        bne :-
        jmp cur_pop
@nm1:   lda sx_buf
        beq :++
        ldx sx_t
        ldy sx_t+1
        lda #$ff
:       sta CUR,x
        inx
        dey
        bne :-
:       jmp cur_pop
@new:   lda LB+LN_SPECIAL
        cmp #117
        beq :+
        cmp #118
        beq :+
        SSND sfx_doropn
        jmp :++
:       SSND sfx_bdopn
:       lda #K_DOOR
        ldx #1
        jsr new_mover
        lda #1
        sta CUR+MV_DIR
        LDI32 CUR+MV_SPEED, 2*FRACUNIT
        LDI32 CUR+MV_WAIT, 150
        lda LB+LN_SPECIAL
        ldx #DR_NORMAL
        cmp #117
        bne :+
        ldx #DR_BLAZERAISE
        LDI32 CUR+MV_SPEED, 8*FRACUNIT
:       cmp #118
        bne :+
        ldx #DR_BLAZEOPEN
        LDI32 CUR+MV_SPEED, 8*FRACUNIT
        jsr clear_special
:       lda LB+LN_SPECIAL
        cmp #31
        bcc :+
        cmp #35
        bcs :+
        ldx #DR_OPEN
        jsr clear_special
:       stx CUR+MV_TYPE
        jsr find_lowest_ceiling
        SUBI32 CUR+MV_DEST, sx_h, 4*FRACUNIT
        jmp cur_pop

; set the special of line ev_line to 0 (preserves X)
clear_special:
        stx sx_cnt
        CLR16 LB+LN_SPECIAL
        RPUT T_LINE, ev_line, LN_SPECIAL, 2, LB+LN_SPECIAL
        ldx sx_cnt
        rts

; ---- level start doors ------------------------------------------------------------------
spawn_door_close30:
        lda #K_DOOR
        ldx #1
        jsr new_mover
        LDI32 CUR+MV_SPEED, 2*FRACUNIT
        LDI32 CUR+MV_COUNT, 30*35
        jmp cur_pop
spawn_door_raise5:
        lda #K_DOOR
        ldx #1
        jsr new_mover
        lda #2
        sta CUR+MV_DIR
        lda #DR_RAISE5
        sta CUR+MV_TYPE
        LDI32 CUR+MV_SPEED, 2*FRACUNIT
        jsr find_lowest_ceiling
        SUBI32 CUR+MV_DEST, sx_h, 4*FRACUNIT
        LDI32 CUR+MV_WAIT, 150
        LDI32 CUR+MV_COUNT, 5*60*35
        jmp cur_pop

; ---------------------------------------------------------------------------
; floors
; ---------------------------------------------------------------------------
t_floor:
        lda #0
        ldx #MV_DEST
        jsr mp_from_cur
        jsr move_plane
        sta sx_cnt
        lda leveltime
        and #7
        bne :+
        SSND sfx_stnmov
:       lda sx_cnt
        cmp #2
        bne @x
        lda CUR+MV_DIR
        bmi @dn
        lda CUR+MV_TYPE
        cmp #FL_DONUT_RAISE
        beq @chg
        bne @end
@dn:    lda CUR+MV_TYPE
        cmp #FL_LOWER_AND_CHANGE
        bne @end
@chg:   RPUT T_SEC, CUR+MV_SECTOR, SC_SPECIAL, 2, CUR+MV_NEWSPEC
        RPUT T_SEC, CUR+MV_SECTOR, SC_FLOORPIC, 2, CUR+MV_TEX
@end:   jsr mover_end
        SSND sfx_pstop
@x:     jmp cur_pop

; EV_DoFloor(ev_tag, A = type) (LB = line for the types that use it) -> ev_rtn
ev_do_floor:
        sta ev_type
        LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
@lp:    jsr next_tagged
        bcs :+
        lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda #K_FLOOR
        ldx #1
        jsr new_mover
        lda ev_type
        sta CUR+MV_TYPE
        LDI32 CUR+MV_SPEED, FRACUNIT
        lda #1
        sta CUR+MV_DIR
        ldx ev_type
        lda fl_lo,x
        sta sx_t
        lda fl_hi,x
        sta sx_t+1
        jsr @call
        jsr cur_pop
        jmp @lp
@call:  jmp (sx_t)
fl_lo:  .lobytes fl_lower, fl_lowest, fl_turbo, fl_raise, fl_nearest, fl_texture, fl_lchange, fl_r24, fl_r24c
        .lobytes fl_crush, fl_rturbo, fl_lower, fl_r512
fl_hi:  .hibytes fl_lower, fl_lowest, fl_turbo, fl_raise, fl_nearest, fl_texture, fl_lchange, fl_r24, fl_r24c
        .hibytes fl_crush, fl_rturbo, fl_lower, fl_r512
fl_lower:
        jsr find_highest_floor
fl_down:
        lda #$ff
        sta CUR+MV_DIR
fl_dest:
        MOV32 CUR+MV_DEST, sx_h
        rts
fl_lowest:
        jsr find_lowest_floor
        jmp fl_down
fl_turbo:
        LDI32 CUR+MV_SPEED, 4*FRACUNIT
        jsr find_highest_floor
        EQ32 sx_h, SB+SC_FLOOR
        beq fl_down
        ADDI32 sx_h, sx_h, 8*FRACUNIT
        jmp fl_down
fl_crush:
        lda #1
        sta CUR+MV_CRUSH
fl_raise:
        jsr find_lowest_ceiling
        BLE32 sx_h, SB+SC_CEIL, :+
        MOV32 sx_h, SB+SC_CEIL
:       lda ev_type
        cmp #FL_RAISE_CRUSH
        bne fl_dest
        SUBI32 sx_h, sx_h, 8*FRACUNIT
        jmp fl_dest
fl_rturbo:
        LDI32 CUR+MV_SPEED, 4*FRACUNIT
fl_nearest:
        jsr find_next_floor
        jmp fl_dest
fl_r24c:
        RGET sx_buf, T_SEC, ev_front, SC_FLOORPIC, 8      ; floorpic, ceilpic, light, special
        MOV16 SB+SC_FLOORPIC, sx_buf
        MOV16 SB+SC_SPECIAL, sx_buf+6
        RPUT T_SEC, ev_sec, SC_FLOORPIC, 2, sx_buf
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf+6
fl_r24:
        ADDI32 sx_h, SB+SC_FLOOR, 24*FRACUNIT
        jmp fl_dest
fl_r512:
        ADDI32 sx_h, SB+SC_FLOOR, 512*FRACUNIT
        jmp fl_dest
fl_texture:
        LDI32 sx_h, $7FFFFFFF
        MOV16 sx_n, SB+SC_LINECNT
        MOV16 sx_i, SB+SC_LINES
@lp:    ISZ16 sx_n
        beq @d
        DEC16 sx_n
        RGET lnid, T_LBUF, sx_i, 0, 2
        INC16 sx_i
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        beq @lp
        MOV16 sx_ln, LB+LN_SIDE0
        jsr @side
        MOV16 sx_ln, LB+LN_SIDE1
        jsr @side
        jmp @lp
@d:     ADD32 sx_h, sx_h, SB+SC_FLOOR
        jmp fl_dest
@side:  RGET sx_buf, T_SIDE, sx_ln, SD_BOTTOM, 2
        RGET sx_buf+2, T_TEXH, sx_buf, 0, 2
        ITOF16 sx_buf+4, sx_buf+2
        BGE32 sx_buf+4, sx_h, :+
        MOV32 sx_h, sx_buf+4
:       rts
fl_lchange:
        jsr find_lowest_floor
        MOV32 CUR+MV_DEST, sx_h
        lda #$ff
        sta CUR+MV_DIR
        MOV16 CUR+MV_TEX, SB+SC_FLOORPIC
        ; walk the line list with the count of the sector looked at last
        MOV16 sx_n, SB+SC_LINECNT
        MOV16 sx_i, SB+SC_LINES
        CLR16 sx_other                    ; i
@lp:    EQ16 sx_other, sx_n
        jeq @d
        ; entry index = lines start + i; stop past the end of the whole list
        ADD16 sx_t, sx_i, sx_other
        EQ16 sx_t, totallines
        beq @d
        RGET lnid, T_LBUF, sx_t, 0, 2
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        beq @nx
        EQ16 LB+LN_FRONT, ev_sec
        bne :+
        MOV16 sx_ln, LB+LN_BACK
        jmp :++
:       MOV16 sx_ln, LB+LN_FRONT
:       RGET sx_buf, T_SEC, sx_ln, 0, 64
        MOV16 sx_n, sx_buf+SC_LINECNT
        EQ32 sx_buf+SC_FLOOR, CUR+MV_DEST
        bne @nx
        MOV16 CUR+MV_TEX, sx_buf+SC_FLOORPIC
        MOV16 CUR+MV_NEWSPEC, sx_buf+SC_SPECIAL
        rts
@nx:    INC16 sx_other
        jmp @lp
@d:     rts

; ---- stairs: EV_BuildStairs(ev_tag, A = 0 slow / 1 fast) -------------------------------
.segment "BSS"
st_size: .res 4
st_speed: .res 4
st_tex:  .res 2
.segment "CODE"
ev_build_stairs:
        sta ev_type
        LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
        LDI32 st_speed, FRACUNIT/4
        LDI32 st_size, 8*FRACUNIT
        lda ev_type
        beq @lp
        LDI32 st_speed, 4*FRACUNIT
        LDI32 st_size, 16*FRACUNIT
@lp:    jsr next_tagged
        bcs :+
        lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        ADD32 sx_h, SB+SC_FLOOR, st_size
        MOV16 st_tex, SB+SC_FLOORPIC
        jsr @step
@more:  ; look for the next step from sector SB (ev_sec)
        MOV16 sx_n, SB+SC_LINECNT
        MOV16 sx_i, SB+SC_LINES
@ll:    ISZ16 sx_n
        beq @lp
        DEC16 sx_n
        RGET lnid, T_LBUF, sx_i, 0, 2
        INC16 sx_i
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        beq @ll
        EQ16 LB+LN_FRONT, ev_sec
        bne @ll
        lda LB+LN_SIDE1+1
        bmi @ll
        RGET sx_buf, T_SEC, LB+LN_BACK, 0, 64
        EQ16 sx_buf+SC_FLOORPIC, st_tex
        bne @ll
        ADD32 sx_h, sx_h, st_size
        ISZ16 sx_buf+SC_SPECDATA
        bne @ll
        MOV16 ev_sec, LB+LN_BACK
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        jsr @step
        jmp @more
@step:  lda #K_FLOOR
        ldx #1
        jsr new_mover
        lda #1
        sta CUR+MV_DIR
        lda #10
        sta CUR+MV_CRUSH
        MOV32 CUR+MV_SPEED, st_speed
        MOV32 CUR+MV_DEST, sx_h
        jmp cur_pop

; ---- donut ---------------------------------------------------------------------------
ev_do_donut:
        LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
@lp:    jsr next_tagged
        bcs :+
@ret:   lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        RGET lnid, T_LBUF, SB+SC_LINES, 0, 2
        jsr ln_fetch
        jsr get_next_sector
        bcc @ret
        MOV16 sx_ln, sx_other                 ; ring
        RGET sx_buf, T_SEC, sx_ln, 0, 64
        MOV16 sx_n, sx_buf+SC_LINECNT
        MOV16 sx_i, sx_buf+SC_LINES
@rl:    ISZ16 sx_n
        beq @lp
        DEC16 sx_n
        RGET lnid, T_LBUF, sx_i, 0, 2
        INC16 sx_i
        jsr ln_fetch
        lda LB+LN_SIDE1+1
        bmi @nob
        EQ16 LB+LN_BACK, ev_sec
        beq @rl
        RGET sx_buf, T_SEC, LB+LN_BACK, SC_FLOOR, 12     ; floor, ceil, floorpic, ceilpic
        MOV32 sx_h, sx_buf
        MOV16 sx_t, sx_buf+8
        jmp @mk
@nob:   CLR32 sx_h
        LDI16 sx_t, 22
@mk:    ; ring rises
        MOV16 sx_other, ev_sec
        MOV16 ev_sec, sx_ln
        lda #K_FLOOR
        ldx #1
        jsr new_mover
        lda #FL_DONUT_RAISE
        sta CUR+MV_TYPE
        lda #1
        sta CUR+MV_DIR
        LDI32 CUR+MV_SPEED, FRACUNIT/2
        MOV16 CUR+MV_TEX, sx_t
        MOV32 CUR+MV_DEST, sx_h
        jsr cur_pop
        ; hole lowers
        MOV16 ev_sec, sx_other
        lda #K_FLOOR
        ldx #1
        jsr new_mover
        lda #$ff
        sta CUR+MV_DIR
        LDI32 CUR+MV_SPEED, FRACUNIT/2
        MOV32 CUR+MV_DEST, sx_h
        jsr cur_pop
        jmp @lp

; ---------------------------------------------------------------------------
; ceilings
; ---------------------------------------------------------------------------
t_ceiling:
        lda CUR+MV_DIR
        bne :+
        jmp cur_pop
:       bmi @down
        lda #1
        ldx #MV_HIGH
        jsr mp_from_cur
        lda #0
        sta mp_crush
        jsr move_plane
        sta sx_cnt
        jsr ceil_snd
        lda sx_cnt
        cmp #2
        jne @x
        lda CUR+MV_TYPE
        cmp #CL_RAISE_TO_HIGHEST
        bne :+
        jsr remove_active_ceiling
        jmp @x
:       cmp #CL_SILENT_CRUSH
        bne :+
        SSND sfx_pstop
        jmp @gd
:       cmp #CL_FAST_CRUSH
        beq @gd
        cmp #CL_CRUSH_RAISE
        bne @x
@gd:    lda #$ff
        sta CUR+MV_DIR
        jmp @x
@down:  lda #1
        ldx #MV_LOW
        jsr mp_from_cur
        jsr move_plane
        sta sx_cnt
        jsr ceil_snd
        lda sx_cnt
        cmp #2
        bne @blk
        lda CUR+MV_TYPE
        cmp #CL_SILENT_CRUSH
        bne :+
        SSND sfx_pstop
        jmp @s1
:       cmp #CL_CRUSH_RAISE
        bne :+
@s1:    LDI32 CUR+MV_SPEED, FRACUNIT
        jmp @up
:       cmp #CL_FAST_CRUSH
        bne :+
@up:    lda #1
        sta CUR+MV_DIR
        jmp @x
:       cmp #CL_LOWER_AND_CRUSH
        beq :+
        cmp #CL_LOWER_TO_FLOOR
        bne @x
:       jsr remove_active_ceiling
        jmp @x
@blk:   cmp #1
        bne @x
        lda CUR+MV_TYPE
        cmp #CL_SILENT_CRUSH
        beq :+
        cmp #CL_CRUSH_RAISE
        beq :+
        cmp #CL_LOWER_AND_CRUSH
        bne @x
:       LDI32 CUR+MV_SPEED, FRACUNIT/8
@x:     jmp cur_pop
ceil_snd:
        lda leveltime
        and #7
        bne :+
        lda CUR+MV_TYPE
        cmp #CL_SILENT_CRUSH
        beq :+
        SSND sfx_stnmov
:       rts

; find CUR's id in list at (sx_t) of 30 entries -> X = offset or carry clear
.macro FIND_IN_LIST list
        .local lp, nx, found
        ldx #0
lp:     lda list,x
        cmp curid
        bne nx
        lda list+1,x
        cmp curid+1
        beq found
nx:     inx
        inx
        cpx #60
        bne lp
        clc
        .byte $24              ; bit zp: skip sec
found:  sec
.endmacro
remove_active_ceiling:
        FIND_IN_LIST activeceilings
        bcc :+
        lda #0
        sta activeceilings,x
        sta activeceilings+1,x
        jmp mover_end
:       rts
add_active_ceiling:
        ldx #0
:       lda activeceilings,x
        ora activeceilings+1,x
        beq :+
        inx
        inx
        cpx #2*MAXCEILINGS
        bne :-
        rts
:       lda curid
        sta activeceilings,x
        lda curid+1
        sta activeceilings+1,x
        rts

; for each listed mover (list at sx_t, 30 entries) with tag ev_tag: load as CUR and call nb_func
.segment "BSS"
fl_idx: .res 1
.segment "CODE"
for_listed:
        lda #0
        sta fl_idx
@lp:    ldy fl_idx
        lda (sx_t),y
        sta sx_ln
        iny
        lda (sx_t),y
        sta sx_ln+1
        ora sx_ln
        beq @nx
        lda sx_ln
        ldx sx_ln+1
        jsr cur_push
        EQ16 CUR+MV_TAG, ev_tag
        bne :+
        jsr @call
:       jsr cur_pop
@nx:    inc fl_idx
        inc fl_idx
        lda fl_idx
        cmp #60
        bne @lp
        rts
@call:  jmp (nb_func)

; P_ActivateInStasisCeiling
activate_ceilings:
        LDI16 sx_t, activeceilings
        LDI16 nb_func, @f
        jmp for_listed
@f:     lda CUR+MV_DIR
        bne :+
        lda CUR+MV_OLDDIR
        sta CUR+MV_DIR
:       rts
; EV_CeilingCrushStop
ceiling_crush_stop:
        LDI16 sx_t, activeceilings
        LDI16 nb_func, @f
        jmp for_listed
@f:     lda CUR+MV_DIR
        beq :+
        sta CUR+MV_OLDDIR
        lda #0
        sta CUR+MV_DIR
:       rts

; EV_DoCeiling(ev_tag, A = type) -> ev_rtn
ev_do_ceiling:
        sta ev_type
        cmp #CL_CRUSH_RAISE
        bcc :+
        jsr activate_ceilings
:       LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
@lp:    jsr next_tagged
        bcs :+
        lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda #K_CEIL
        ldx #1
        jsr new_mover
        LDI32 CUR+MV_SPEED, FRACUNIT
        lda #$ff
        sta CUR+MV_DIR
        MOV32 CUR+MV_LOW, SB+SC_FLOOR
        lda ev_type
        cmp #CL_RAISE_TO_HIGHEST
        bne :+
        jsr find_highest_ceiling
        MOV32 CUR+MV_HIGH, sx_h
        lda #1
        sta CUR+MV_DIR
        jmp @nx
:       cmp #CL_LOWER_TO_FLOOR
        beq @nx
        ADDI32 CUR+MV_LOW, CUR+MV_LOW, 8*FRACUNIT
        lda ev_type
        cmp #CL_LOWER_AND_CRUSH
        beq @nx
        lda #1
        sta CUR+MV_CRUSH
        MOV32 CUR+MV_HIGH, SB+SC_CEIL
        lda ev_type
        cmp #CL_FAST_CRUSH
        bne @nx
        LDI32 CUR+MV_SPEED, 2*FRACUNIT
@nx:    MOV16 CUR+MV_TAG, SB+SC_TAG
        lda ev_type
        sta CUR+MV_TYPE
        jsr add_active_ceiling
        jsr cur_pop
        jmp @lp

; ---------------------------------------------------------------------------
; lifts
; ---------------------------------------------------------------------------
t_plat:
        lda CUR+MV_STATUS
        beq @up
        cmp #1
        jeq @down
        cmp #2
        jne @x
        ; waiting
        ldx #MV_COUNT
        jsr dec_cur32
        jne @x
        RGET sx_t, T_SEC, CUR+MV_SECTOR, SC_FLOOR, 4
        ldx #1
        EQ32 sx_t, CUR+MV_LOW
        bne :+
        ldx #0
:       stx CUR+MV_STATUS
        SSND sfx_pstart
        jmp @x
@up:    lda #0
        ldx #MV_HIGH
        jsr mp_from_cur
        lda #1
        sta mp_dir
        jsr move_plane
        sta sx_cnt
        lda CUR+MV_TYPE
        cmp #PL_RAISE_CHANGE
        beq :+
        cmp #PL_RAISE_NEAREST_CHANGE
        bne :++
:       lda leveltime
        and #7
        bne :+
        SSND sfx_stnmov
:       lda sx_cnt
        cmp #1
        bne :+
        lda CUR+MV_CRUSH
        bne :+
        MOV32 CUR+MV_COUNT, CUR+MV_WAIT
        lda #1
        sta CUR+MV_STATUS
        SSND sfx_pstart
        jmp @x
:       lda sx_cnt
        cmp #2
        bne @x
        MOV32 CUR+MV_COUNT, CUR+MV_WAIT
        lda #2
        sta CUR+MV_STATUS
        SSND sfx_pstop
        lda CUR+MV_TYPE
        cmp #PL_PERPETUAL
        beq @x
        jsr remove_active_plat
        jmp @x
@down:  lda #0
        ldx #MV_LOW
        jsr mp_from_cur
        lda #$ff
        sta mp_dir
        lda #0
        sta mp_crush
        jsr move_plane
        cmp #2
        bne @x
        MOV32 CUR+MV_COUNT, CUR+MV_WAIT
        lda #2
        sta CUR+MV_STATUS
        SSND sfx_pstop
@x:     jmp cur_pop

remove_active_plat:
        FIND_IN_LIST activeplats
        bcs :+
        FATAL 42
:       lda #0
        sta activeplats,x
        sta activeplats+1,x
        jmp mover_end
add_active_plat:
        ldx #0
:       lda activeplats,x
        ora activeplats+1,x
        beq :+
        inx
        inx
        cpx #2*MAXPLATS
        bne :-
        FATAL 43
:       lda curid
        sta activeplats,x
        lda curid+1
        sta activeplats+1,x
        rts
activate_plats:
        LDI16 sx_t, activeplats
        LDI16 nb_func, @f
        jmp for_listed
@f:     lda CUR+MV_STATUS
        cmp #3
        bne :+
        lda CUR+MV_OLDDIR
        sta CUR+MV_STATUS
:       rts
ev_stop_plat:
        LDI16 sx_t, activeplats
        LDI16 nb_func, @f
        jmp for_listed
@f:     lda CUR+MV_STATUS
        cmp #3
        beq :+
        sta CUR+MV_OLDDIR
        lda #3
        sta CUR+MV_STATUS
:       rts

; EV_DoPlat(ev_tag, A = type, ev_amount) -> ev_rtn
ev_do_plat:
        sta ev_type
        cmp #PL_PERPETUAL
        bne :+
        jsr activate_plats
:       LDI16 ev_sec, $ffff
        lda #0
        sta ev_rtn
@lp:    jsr next_tagged
        bcs :+
        lda ev_rtn
        rts
:       jsr ev_busy
        bcs @lp
        lda #1
        sta ev_rtn
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda #K_PLAT
        ldx #1
        jsr new_mover
        lda ev_type
        sta CUR+MV_TYPE
        MOV16 CUR+MV_TAG, ev_tag
        cmp #PL_RAISE_CHANGE
        beq @rc
        cmp #PL_RAISE_NEAREST_CHANGE
        bne @dw
@rc:    LDI32 CUR+MV_SPEED, FRACUNIT/2
        RGET sx_buf, T_SEC, ev_front, SC_FLOORPIC, 2
        MOV16 SB+SC_FLOORPIC, sx_buf
        RPUT T_SEC, ev_sec, SC_FLOORPIC, 2, sx_buf
        lda ev_type
        cmp #PL_RAISE_CHANGE
        beq :+
        jsr find_next_floor
        MOV32 CUR+MV_HIGH, sx_h
        CLR16 sx_buf
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf
        jmp :++
:       lda ev_amount
        sta sx_h+2
        lda #0
        sta sx_h
        sta sx_h+1
        sta sx_h+3
        ADD32 CUR+MV_HIGH, SB+SC_FLOOR, sx_h
:       SSND sfx_stnmov
        jmp @add
@dw:    jsr find_lowest_floor
        BLE32 sx_h, SB+SC_FLOOR, :+
        MOV32 sx_h, SB+SC_FLOOR
:       MOV32 CUR+MV_LOW, sx_h
        LDI32 CUR+MV_WAIT, 105
        lda ev_type
        cmp #PL_PERPETUAL
        beq @pp
        MOV32 CUR+MV_HIGH, SB+SC_FLOOR
        lda #1
        sta CUR+MV_STATUS
        LDI32 CUR+MV_SPEED, 4*FRACUNIT
        lda ev_type
        cmp #PL_BLAZE_DWUS
        bne :+
        LDI32 CUR+MV_SPEED, 8*FRACUNIT
:       SSND sfx_pstart
        jmp @add
@pp:    LDI32 CUR+MV_SPEED, FRACUNIT
        jsr find_highest_floor
        BGE32 sx_h, SB+SC_FLOOR, :+
        MOV32 sx_h, SB+SC_FLOOR
:       MOV32 CUR+MV_HIGH, sx_h
        jsr p_random
        and #1
        sta CUR+MV_STATUS
        SSND sfx_pstart
@add:   jsr add_active_plat
        jsr cur_pop
        jmp @lp

; ---------------------------------------------------------------------------
; lights
; ---------------------------------------------------------------------------
; light value of CUR's sector
lt_get:
        RGET sx_t, T_SEC, CUR+LT_SECTOR, SC_LIGHT, 2
        rts
lt_put:
        RPUT T_SEC, CUR+LT_SECTOR, SC_LIGHT, 2, sx_t
        rts
t_flicker:
        ldx #LT_COUNT
        jsr dec_cur32
        bne @x
        jsr lt_get
        jsr p_random
        and #3
        asl
        asl
        asl
        asl
        sta sx_h
        ; light - amount < min ?
        sec
        lda sx_t
        sbc sx_h
        sta sx_buf
        lda sx_t+1
        sbc #0
        sta sx_buf+1
        SCMP16 sx_buf, CUR+LT_MIN
        bpl :+
        MOV16 sx_t, CUR+LT_MIN
        jmp :++
:       sec
        lda CUR+LT_MAX
        sbc sx_h
        sta sx_t
        lda CUR+LT_MAX+1
        sbc #0
        sta sx_t+1
:       jsr lt_put
        LDI32 CUR+LT_COUNT, 4
@x:     jmp cur_pop
t_flash:
        ldx #LT_COUNT
        jsr dec_cur32
        bne @x
        jsr lt_get
        EQ16 sx_t, CUR+LT_MAX
        bne @br
        MOV16 sx_t, CUR+LT_MIN
        jsr lt_put
        jsr p_random
        and CUR+LT_MINT
        jmp @c
@br:    MOV16 sx_t, CUR+LT_MAX
        jsr lt_put
        jsr p_random
        and CUR+LT_MAXT
@c:     clc
        adc #1
        sta CUR+LT_COUNT
        lda #0
        sta CUR+LT_COUNT+1
        sta CUR+LT_COUNT+2
        sta CUR+LT_COUNT+3
@x:     jmp cur_pop
t_strobe:
        ldx #LT_COUNT
        jsr dec_cur32
        bne @x
        jsr lt_get
        EQ16 sx_t, CUR+LT_MIN
        bne @dk
        MOV16 sx_t, CUR+LT_MAX
        jsr lt_put
        MOV32 CUR+LT_COUNT, CUR+LT_MINT        ; bright time
        jmp @x
@dk:    MOV16 sx_t, CUR+LT_MIN
        jsr lt_put
        MOV32 CUR+LT_COUNT, CUR+LT_MAXT        ; dark time
@x:     jmp cur_pop
t_glow:
        jsr lt_get
        lda CUR+LT_DIR
        bpl @up
        SUB16 sx_t, sx_t, c16_8
        SCMP16 CUR+LT_MIN, sx_t
        bmi @p
        ADD16 sx_t, sx_t, c16_8
        lda #1
        sta CUR+LT_DIR
        jmp @p
@up:    ADD16 sx_t, sx_t, c16_8
        SCMP16 sx_t, CUR+LT_MAX
        bmi @p
        SUB16 sx_t, sx_t, c16_8
        lda #$ff
        sta CUR+LT_DIR
@p:     jsr lt_put
        jmp cur_pop
c16_8:  .word 8

; light movers for sector ev_sec (SB loaded); they are not attached
new_light:
        ldx #0
        jsr new_mover
        jsr find_min_light
        MOV16 CUR+LT_MAX, SB+SC_LIGHT
        MOV16 CUR+LT_MIN, sx_h
        CLR16 sx_buf
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf
        rts
spawn_light_flash:
        lda #K_BROKEN
        jsr new_light
        LDI32 CUR+LT_MAXT, 64
        LDI32 CUR+LT_MINT, 7
        jsr p_random
        and #64
        clc
        adc #1
        sta CUR+LT_COUNT
        jmp cur_pop
; A = dark time, X = in step
spawn_strobe:
        sta sx_cnt
        stx sx_buf+8
        lda #K_STROBE
        jsr new_light
        lda sx_cnt
        sta CUR+LT_MAXT
        lda #5
        sta CUR+LT_MINT
        EQ16 CUR+LT_MIN, CUR+LT_MAX
        bne :+
        CLR16 CUR+LT_MIN
:       lda #1
        ldx sx_buf+8
        bne :+
        jsr p_random
        and #7
        clc
        adc #1
:       sta CUR+LT_COUNT
        jmp cur_pop
spawn_fire_flicker:
        lda #K_FLICKER
        jsr new_light
        ADD16 CUR+LT_MIN, CUR+LT_MIN, c16_16
        lda #4
        sta CUR+LT_COUNT
        jmp cur_pop
c16_16: .word 16
spawn_glow:
        lda #K_GLOW
        jsr new_light
        lda #$ff
        sta CUR+LT_DIR
        jmp cur_pop

; EV_StartLightStrobing
ev_start_strobing:
        LDI16 ev_sec, $ffff
@lp:    jsr next_tagged
        bcs :+
        rts
:       jsr ev_busy
        bcs @lp
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda #35
        ldx #0
        jsr spawn_strobe
        jmp @lp
; EV_TurnTagLightsOff (104)
ev_lights_off:
        LDI16 ev_sec, $ffff
@lp:    jsr next_tagged
        bcs :+
        rts
:       lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        jsr find_min_light
        RPUT T_SEC, ev_sec, SC_LIGHT, 2, sx_h
        jmp @lp
; EV_LightTurnOn(A = 0: brightest neighbour, else that level) (255 is passed as 255)
.segment "BSS"
lo_bright: .res 2
.segment "CODE"
ev_light_on:
        sta lo_bright
        lda #0
        sta lo_bright+1
        LDI16 ev_sec, $ffff
@lp:    jsr next_tagged
        bcs :+
        rts
:       ISZ16 lo_bright
        bne @set
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        LDI16 nb_func, @f
        jsr for_neighbours
@set:   RPUT T_SEC, ev_sec, SC_LIGHT, 2, lo_bright
        jmp @lp
@f:     SCMP16 lo_bright, sx_buf+SC_LIGHT
        bpl :+
        MOV16 lo_bright, sx_buf+SC_LIGHT
:       rts

; ---------------------------------------------------------------------------
; switches
; ---------------------------------------------------------------------------
; P_ChangeSwitchTexture(LB/ev_line, A = use again)
.segment "BSS"
sw_again: .res 1
sw_side:  .res 6        ; top, bottom, mid textures of the front side
sw_side_id: .res 2
.segment "CODE"
change_switch_texture:
        sta sw_again
        bne :+
        jsr clear_special
:       MOV16 sw_side_id, LB+LN_SIDE0
        RGET sw_side, T_SIDE, sw_side_id, SD_TOP, 6
        ldx #0
@lp:    ; texture switch_tex[x]
        ldy #0
@part:  lda sw_ord,y
        sty sx_cnt
        tay
        lda switch_tex,x
        cmp sw_side,y
        bne @no
        lda switch_tex+1,x
        cmp sw_side+1,y
        beq @hit
@no:    ldy sx_cnt
        iny
        cpy #3
        bne @part
        inx
        inx
        cpx #NUMSWITCHPAIRS*4
        bne @lp
        rts
@hit:   sty sx_cnt                ; offset of the part (0 top, 2 bottom, 4 mid)
        stx sx_t
        lda #sfx_swtchn
        jsr sound_full
        ; other texture of the pair: index x ^ 2
        lda sx_t
        eor #2
        tax
        ldy sx_cnt
        lda switch_tex,x
        sta sw_side,y
        lda switch_tex+1,x
        sta sw_side+1,y
        RPUT T_SIDE, sw_side_id, SD_TOP, 6, sw_side
        lda sw_again
        beq @r
        ; start the button (unless this line has one)
        ldx #0
:       lda btn_timer,x
        beq :+
        txa
        asl
        tay
        lda btn_line,y
        cmp ev_line
        bne :+
        lda btn_line+1,y
        cmp ev_line+1
        beq @r
:       inx
        cpx #MAXBUTTONS
        bne :--
        ldx #0
:       lda btn_timer,x
        beq :+
        inx
        cpx #MAXBUTTONS
        bne :-
        FATAL 44
:       lda #35
        sta btn_timer,x
        lda sx_cnt
        sta btn_where,x
        txa
        asl
        tay
        lda ev_line
        sta btn_line,y
        lda ev_line+1
        sta btn_line+1,y
        ldx sx_t
        lda switch_tex,x
        sta btn_tex,y
        lda switch_tex+1,x
        sta btn_tex+1,y
@r:     rts
sw_ord: .byte 0, 4, 2           ; upper, middle, lower (offsets in sw_side: top 0, bottom 2, mid 4)

; returning switches, each tic
update_buttons:
        ldx #0
@lp:    lda btn_timer,x
        beq @nx
        dec btn_timer,x
        bne @nx
        stx sx_cnt
        txa
        asl
        tay
        lda btn_line,y
        sta lnid
        lda btn_line+1,y
        sta lnid+1
        lda btn_tex,y
        sta sx_buf
        lda btn_tex+1,y
        sta sx_buf+1
        jsr ln_fetch
        MOV16 sw_side_id, LB+LN_SIDE0
        ldx sx_cnt
        lda btn_where,x
        clc
        adc #SD_TOP
        sta rx_fld
        lda #T_SIDE
        sta rx_tbl
        lda #2
        sta rx_len
        LDI16 rx_dst, sx_buf
        lda sw_side_id
        ldx sw_side_id+1
        jsr rput_v
        lda #sfx_swtchn
        jsr sound_full
        ldx sx_cnt
@nx:    inx
        cpx #MAXBUTTONS
        bne @lp
        rts

; scrolling walls (special 48), each tic
update_scroll:
        ldx #0
@lp:    cpx numscroll
        bne :+
        rts
:       stx sx_cnt
        txa
        asl
        tay
        lda scroll_lines,y
        sta lnid
        lda scroll_lines+1,y
        sta lnid+1
        jsr ln_fetch
        lda LB+LN_SPECIAL
        cmp #48
        bne @nx
        lda LB+LN_SPECIAL+1
        bne @nx
        RGET sx_buf, T_SIDE, LB+LN_SIDE0, SD_XOFF, 4
        ADDI32 sx_buf, sx_buf, FRACUNIT
        RPUT T_SIDE, LB+LN_SIDE0, SD_XOFF, 4, sx_buf
@nx:    ldx sx_cnt
        inx
        jmp @lp

; P_UpdateSpecials (end of a running tic)
update_specials:
        jsr update_scroll
        jmp update_buttons

; ---------------------------------------------------------------------------
; teleport: EV_Teleport(LB, side = A, thing = ev_thing) -> carry
; ---------------------------------------------------------------------------
.segment "BSS"
tp_mo:   .res 2
tp_old:  .res 12
tp_dst:  .res 16
.segment "CODE"
ev_teleport:
        sta sx_cnt
        OGET sx_buf, ev_thing, MO_FLAGS, 4
        lda sx_buf+2
        and #<(MF_MISSILE >> 16)
        beq :+
@no:    clc
        rts
:       lda sx_cnt
        bne @no
        MOV16 ev_tag, LB+LN_TAG
        LDI16 ev_sec, $ffff
@sl:    jsr next_tagged
        bcc @no
        MOV16 tp_mo, th_first
@tl:    ISZ16 tp_mo
        beq @sl
        OGET sx_buf, tp_mo, 0, 3
        lda sx_buf
        cmp #K_MOBJ
        bne @tn
        OGET sx_buf+4, tp_mo, MO_TYPE, 1
        lda sx_buf+4
        cmp #MT_TELEPORT_DESTINATION
        bne @tn
        OGET sx_buf+4, tp_mo, MO_SECTOR, 2
        EQ16 sx_buf+4, ev_sec
        beq @found
@tn:    MOV16 tp_mo, sx_buf+1
        jmp @tl
@found: OGET tp_dst, tp_mo, MO_X, 8
        OGET tp_dst+8, tp_mo, MO_ANGLE, 4
        OGET tp_old, ev_thing, MO_X, 12
        MOV16 tm_id, ev_thing
        MOV32 tm_x, tp_dst
        MOV32 tm_y, tp_dst+4
        jsr teleport_move
        jcc @no
        lda ev_thing
        ldx ev_thing+1
        jsr cur_push
        MOV32 CUR+MO_Z, CUR+MO_FLOORZ
        lda CUR+MO_PLAYER
        beq :+
        ADD32 pl_viewz, CUR+MO_Z, pl_viewheight
:       MOV32 sp_x, tp_old
        MOV32 sp_y, tp_old+4
        MOV32 sp_z, tp_old+8
        lda #MT_TELEPORT_FOG
        sta sp_type
        jsr spawn_mobj
        MOV16 snd_org, spawned
        lda #sfx_telept
        jsr start_sound
        MOV32 ma, tp_dst+8
        jsr angle_to_fine
        jsr fine_sincos
        LDI32 ma, 20
        MOV32 mb, fcos
        jsr imul32
        ADD32 sp_x, tp_dst, mr
        LDI32 ma, 20
        MOV32 mb, fsin
        jsr imul32
        ADD32 sp_y, tp_dst+4, mr
        MOV32 sp_z, CUR+MO_Z
        lda #MT_TELEPORT_FOG
        sta sp_type
        jsr spawn_mobj
        MOV16 snd_org, spawned
        lda #sfx_telept
        jsr start_sound
        lda CUR+MO_PLAYER
        beq :+
        LDI32 CUR+MO_REACT, 18
:       MOV32 CUR+MO_ANGLE, tp_dst+8
        CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
        CLR32 CUR+MO_MOMZ
        jsr cur_pop
        sec
        rts

; ---------------------------------------------------------------------------
; line specials: crossing, using, shooting
; ---------------------------------------------------------------------------
; operations
OP_DOOR = 0
OP_FLOOR = 1
OP_CEIL = 2
OP_PLAT = 3
OP_STAIRS = 4
OP_LIGHT = 5
OP_STROBE = 6
OP_LOFF = 7
OP_TELE = 8
OP_EXIT = 9
OP_SEXIT = 10
OP_STOPPLAT = 11
OP_CSTOP = 12
OP_TELE_MON = 13
OP_CEIL40 = 14
OP_DONUT = 15
OP_VDOOR = 16
OP_LDOOR = 17
OP_NONE = 18
ONCE = $80
; cross table: special, op, param, flags (ONCE)
.macro XS sp, op, par, fl
        .byte sp, op, par, fl
.endmacro
cross_tab:
        XS 2, OP_DOOR, DR_OPEN, ONCE
        XS 3, OP_DOOR, DR_CLOSE, ONCE
        XS 4, OP_DOOR, DR_NORMAL, ONCE
        XS 5, OP_FLOOR, FL_RAISE, ONCE
        XS 6, OP_CEIL, CL_FAST_CRUSH, ONCE
        XS 8, OP_STAIRS, 0, ONCE
        XS 10, OP_PLAT, PL_DWUS, ONCE
        XS 12, OP_LIGHT, 0, ONCE
        XS 13, OP_LIGHT, 255, ONCE
        XS 16, OP_DOOR, DR_CLOSE30, ONCE
        XS 17, OP_STROBE, 0, ONCE
        XS 19, OP_FLOOR, FL_LOWER, ONCE
        XS 22, OP_PLAT, PL_RAISE_NEAREST_CHANGE, ONCE
        XS 25, OP_CEIL, CL_CRUSH_RAISE, ONCE
        XS 30, OP_FLOOR, FL_RAISE_TO_TEXTURE, ONCE
        XS 35, OP_LIGHT, 35, ONCE
        XS 36, OP_FLOOR, FL_TURBO_LOWER, ONCE
        XS 37, OP_FLOOR, FL_LOWER_AND_CHANGE, ONCE
        XS 38, OP_FLOOR, FL_LOWER_TO_LOWEST, ONCE
        XS 39, OP_TELE, 0, ONCE
        XS 40, OP_CEIL40, 0, ONCE
        XS 44, OP_CEIL, CL_LOWER_AND_CRUSH, ONCE
        XS 52, OP_EXIT, 0, 0
        XS 53, OP_PLAT, PL_PERPETUAL, ONCE
        XS 54, OP_STOPPLAT, 0, ONCE
        XS 56, OP_FLOOR, FL_RAISE_CRUSH, ONCE
        XS 57, OP_CSTOP, 0, ONCE
        XS 58, OP_FLOOR, FL_RAISE24, ONCE
        XS 59, OP_FLOOR, FL_RAISE24_CHANGE, ONCE
        XS 104, OP_LOFF, 0, ONCE
        XS 108, OP_DOOR, DR_BLAZERAISE, ONCE
        XS 109, OP_DOOR, DR_BLAZEOPEN, ONCE
        XS 100, OP_STAIRS, 1, ONCE
        XS 110, OP_DOOR, DR_BLAZECLOSE, ONCE
        XS 119, OP_FLOOR, FL_RAISE_NEAREST, ONCE
        XS 121, OP_PLAT, PL_BLAZE_DWUS, ONCE
        XS 124, OP_SEXIT, 0, 0
        XS 125, OP_TELE_MON, 0, ONCE
        XS 130, OP_FLOOR, FL_RAISE_TURBO, ONCE
        XS 141, OP_CEIL, CL_SILENT_CRUSH, ONCE
        XS 72, OP_CEIL, CL_LOWER_AND_CRUSH, 0
        XS 73, OP_CEIL, CL_CRUSH_RAISE, 0
        XS 74, OP_CSTOP, 0, 0
        XS 75, OP_DOOR, DR_CLOSE, 0
        XS 76, OP_DOOR, DR_CLOSE30, 0
        XS 77, OP_CEIL, CL_FAST_CRUSH, 0
        XS 79, OP_LIGHT, 35, 0
        XS 80, OP_LIGHT, 0, 0
        XS 81, OP_LIGHT, 255, 0
        XS 82, OP_FLOOR, FL_LOWER_TO_LOWEST, 0
        XS 83, OP_FLOOR, FL_LOWER, 0
        XS 84, OP_FLOOR, FL_LOWER_AND_CHANGE, 0
        XS 86, OP_DOOR, DR_OPEN, 0
        XS 87, OP_PLAT, PL_PERPETUAL, 0
        XS 88, OP_PLAT, PL_DWUS, 0
        XS 89, OP_STOPPLAT, 0, 0
        XS 90, OP_DOOR, DR_NORMAL, 0
        XS 91, OP_FLOOR, FL_RAISE, 0
        XS 92, OP_FLOOR, FL_RAISE24, 0
        XS 93, OP_FLOOR, FL_RAISE24_CHANGE, 0
        XS 94, OP_FLOOR, FL_RAISE_CRUSH, 0
        XS 95, OP_PLAT, PL_RAISE_NEAREST_CHANGE, 0
        XS 96, OP_FLOOR, FL_RAISE_TO_TEXTURE, 0
        XS 97, OP_TELE, 0, 0
        XS 98, OP_FLOOR, FL_TURBO_LOWER, 0
        XS 105, OP_DOOR, DR_BLAZERAISE, 0
        XS 106, OP_DOOR, DR_BLAZEOPEN, 0
        XS 107, OP_DOOR, DR_BLAZECLOSE, 0
        XS 120, OP_PLAT, PL_BLAZE_DWUS, 0
        XS 126, OP_TELE_MON, 0, 0
        XS 128, OP_FLOOR, FL_RAISE_NEAREST, 0
        XS 129, OP_FLOOR, FL_RAISE_TURBO, 0
        .byte 0
; use table: special, op, param, flags (ONCE: switch once; $40: use again switch; $20: always change texture; 0: no switch)
SW1 = $80
SWR = $40
SWA = $20
use_tab:
        XS 1, OP_VDOOR, 0, 0
        XS 26, OP_VDOOR, 0, 0
        XS 27, OP_VDOOR, 0, 0
        XS 28, OP_VDOOR, 0, 0
        XS 31, OP_VDOOR, 0, 0
        XS 32, OP_VDOOR, 0, 0
        XS 33, OP_VDOOR, 0, 0
        XS 34, OP_VDOOR, 0, 0
        XS 117, OP_VDOOR, 0, 0
        XS 118, OP_VDOOR, 0, 0
        XS 7, OP_STAIRS, 0, SW1
        XS 9, OP_DONUT, 0, SW1
        XS 11, OP_EXIT, 0, SW1|SWA
        XS 14, OP_PLAT, PL_RAISE_CHANGE+$80, SW1        ; amount 32
        XS 15, OP_PLAT, PL_RAISE_CHANGE, SW1            ; amount 24
        XS 18, OP_FLOOR, FL_RAISE_NEAREST, SW1
        XS 20, OP_PLAT, PL_RAISE_NEAREST_CHANGE, SW1
        XS 21, OP_PLAT, PL_DWUS, SW1
        XS 23, OP_FLOOR, FL_LOWER_TO_LOWEST, SW1
        XS 29, OP_DOOR, DR_NORMAL, SW1
        XS 41, OP_CEIL, CL_LOWER_TO_FLOOR, SW1
        XS 71, OP_FLOOR, FL_TURBO_LOWER, SW1
        XS 49, OP_CEIL, CL_CRUSH_RAISE, SW1
        XS 50, OP_DOOR, DR_CLOSE, SW1
        XS 51, OP_SEXIT, 0, SW1|SWA
        XS 55, OP_FLOOR, FL_RAISE_CRUSH, SW1
        XS 101, OP_FLOOR, FL_RAISE, SW1
        XS 102, OP_FLOOR, FL_LOWER, SW1
        XS 103, OP_DOOR, DR_OPEN, SW1
        XS 111, OP_DOOR, DR_BLAZERAISE, SW1
        XS 112, OP_DOOR, DR_BLAZEOPEN, SW1
        XS 113, OP_DOOR, DR_BLAZECLOSE, SW1
        XS 122, OP_PLAT, PL_BLAZE_DWUS, SW1
        XS 127, OP_STAIRS, 1, SW1
        XS 131, OP_FLOOR, FL_RAISE_TURBO, SW1
        XS 133, OP_LDOOR, 0, SW1
        XS 135, OP_LDOOR, 2, SW1
        XS 137, OP_LDOOR, 1, SW1
        XS 140, OP_FLOOR, FL_RAISE512, SW1
        XS 42, OP_DOOR, DR_CLOSE, SWR
        XS 43, OP_CEIL, CL_LOWER_TO_FLOOR, SWR
        XS 45, OP_FLOOR, FL_LOWER, SWR
        XS 60, OP_FLOOR, FL_LOWER_TO_LOWEST, SWR
        XS 61, OP_DOOR, DR_OPEN, SWR
        XS 62, OP_PLAT, PL_DWUS, SWR
        XS 63, OP_DOOR, DR_NORMAL, SWR
        XS 64, OP_FLOOR, FL_RAISE, SWR
        XS 66, OP_PLAT, PL_RAISE_CHANGE, SWR
        XS 67, OP_PLAT, PL_RAISE_CHANGE+$80, SWR
        XS 65, OP_FLOOR, FL_RAISE_CRUSH, SWR
        XS 68, OP_PLAT, PL_RAISE_NEAREST_CHANGE, SWR
        XS 69, OP_FLOOR, FL_RAISE_NEAREST, SWR
        XS 70, OP_FLOOR, FL_TURBO_LOWER, SWR
        XS 114, OP_DOOR, DR_BLAZERAISE, SWR
        XS 115, OP_DOOR, DR_BLAZEOPEN, SWR
        XS 116, OP_DOOR, DR_BLAZECLOSE, SWR
        XS 123, OP_PLAT, PL_BLAZE_DWUS, SWR
        XS 132, OP_FLOOR, FL_RAISE_TURBO, SWR
        XS 99, OP_LDOOR, 0, SWR
        XS 134, OP_LDOOR, 2, SWR
        XS 136, OP_LDOOR, 1, SWR
        XS 138, OP_LIGHT, 255, SWR|SWA
        XS 139, OP_LIGHT, 35, SWR|SWA
        .byte 0

; find special LB+LN_SPECIAL in table (sx_t) -> carry, Y = offset of the entry
.segment "BSS"
sp_op:  .res 1
sp_par: .res 1
sp_fl:  .res 1
.segment "CODE"
find_special:
        lda LB+LN_SPECIAL+1
        bne @no
        ldy #0
@lp:    lda (sx_t),y
        beq @no
        cmp LB+LN_SPECIAL
        beq @f
        iny
        iny
        iny
        iny
        bne @lp
        inc sx_t+1
        bne @lp
@f:     iny
        lda (sx_t),y
        sta sp_op
        iny
        lda (sx_t),y
        sta sp_par
        iny
        lda (sx_t),y
        sta sp_fl
        sec
        rts
@no:    clc
        rts

; run operation sp_op with sp_par -> ev_rtn (A)
run_op:
        MOV16 ev_tag, LB+LN_TAG
        MOV16 ev_front, LB+LN_FRONT
        ldx sp_op
        lda op_hi,x
        pha
        lda op_lo,x
        pha
        lda sp_par
        rts
op_lo:  .lobytes ev_do_door-1, ev_do_floor-1, ev_do_ceiling-1, op_plat-1, ev_build_stairs-1, op_light-1
        .lobytes op_strobe-1, op_loff-1, op_tele-1, op_exit-1, op_sexit-1, op_stopplat-1, op_cstop-1
        .lobytes op_tele_mon-1, op_ceil40-1, ev_do_donut-1, op_vdoor-1, op_ldoor-1, op_none-1
op_hi:  .hibytes ev_do_door-1, ev_do_floor-1, ev_do_ceiling-1, op_plat-1, ev_build_stairs-1, op_light-1
        .hibytes op_strobe-1, op_loff-1, op_tele-1, op_exit-1, op_sexit-1, op_stopplat-1, op_cstop-1
        .hibytes op_tele_mon-1, op_ceil40-1, ev_do_donut-1, op_vdoor-1, op_ldoor-1, op_none-1
op_plat:
        ldx #24
        cmp #$80
        bcc :+
        ldx #32
        and #$7f
:       stx ev_amount
        jmp ev_do_plat
op_light:
        jsr ev_light_on
        lda #1
        rts
op_strobe:
        jsr ev_start_strobing
        lda #1
        rts
op_loff:
        jsr ev_lights_off
        lda #1
        rts
op_tele:
        lda cs_side
        jmp ev_teleport
op_tele_mon:
        OGET sx_buf, ev_thing, MO_PLAYER, 1
        lda sx_buf
        bne op_none
        lda cs_side
        jsr ev_teleport
        lda #1
        rts
op_exit:
        jsr exit_level
        lda #1
        rts
op_sexit:
        jsr secret_exit_level
        lda #1
        rts
op_stopplat:
        MOV16 ev_tag, LB+LN_TAG
        jsr ev_stop_plat
        lda #1
        rts
op_cstop:
        jsr ceiling_crush_stop
        lda #1
        rts
op_ceil40:
        lda #CL_RAISE_TO_HIGHEST
        jsr ev_do_ceiling
        lda #FL_LOWER_TO_LOWEST
        jmp ev_do_floor
op_vdoor:
        jsr ev_vertical_door
        lda #1
        rts
op_ldoor:
        ldx #0
        jsr key_check
        bcs :+
        lda #0
        rts
:       lda #DR_BLAZEOPEN
        jmp ev_do_door
op_none:
        lda #0
        rts

; P_CrossSpecialLine(cs_line, cs_side, cs_thing)
.segment "BSS"
cs_line:  .res 2
cs_side:  .res 1
cs_thing: .res 2
.segment "CODE"
cross_special_line:
        MOV16 ev_line, cs_line
        MOV16 ev_thing, cs_thing
        MOV16 lnid, cs_line
        jsr ln_fetch
        OGET sx_buf, ev_thing, MO_PLAYER, 1
        OGET sx_buf+1, ev_thing, MO_TYPE, 1
        lda sx_buf
        bne @pl
        lda sx_buf+1
        cmp #MT_ROCKET
        beq @r
        cmp #MT_PLASMA_SHOT
        beq @r
        cmp #MT_BFG_SHOT
        beq @r
        cmp #MT_IMP_SHOT
        beq @r
        cmp #MT_CACODEMON_SHOT
        beq @r
        cmp #MT_BARON_SHOT
        beq @r
        lda LB+LN_SPECIAL+1
        bne @r
        lda LB+LN_SPECIAL
        ldx #6
:       cmp mon_cross,x
        beq @pl
        dex
        bpl :-
@r:     rts
@pl:    LDI16 sx_t, cross_tab
        jsr find_special
        bcc @r
        jsr run_op
        lda sp_fl
        bpl @r
        ; special 125 crossed by a player stays
        lda sx_buf
        beq :+
        lda sp_op
        cmp #OP_TELE_MON
        beq @r
:       MOV16 lnid, ev_line
        jsr ln_fetch
        jmp clear_special
mon_cross: .byte 39, 97, 125, 126, 4, 10, 88

; P_UseSpecialLine(us_thing, us_line, us_side) -> carry
.segment "BSS"
us_line:  .res 2
us_side:  .res 1
us_thing: .res 2
.segment "CODE"
use_special_line:
        MOV16 ev_line, us_line
        MOV16 ev_thing, us_thing
        MOV16 lnid, us_line
        jsr ln_fetch
        lda us_side
        beq :+
        lda LB+LN_SPECIAL
        cmp #124
        bne @fail
        lda LB+LN_SPECIAL+1
        bne @fail
        sec
        rts
:       OGET sx_buf, ev_thing, MO_PLAYER, 1
        lda sx_buf
        bne @go
        lda LB+LN_FLAGS
        and #ML_SECRET
        bne @fail
        lda LB+LN_SPECIAL+1
        bne @fail
        lda LB+LN_SPECIAL
        cmp #1
        beq @go
        cmp #32
        bcc @fail
        cmp #35
        bcs @fail
@go:    LDI16 sx_t, use_tab
        jsr find_special
        bcc @ok
        lda sp_fl
        and #SWA
        beq :+
        ; exits and fixed lights: switch first (exits) or after (lights)
        lda sp_op
        cmp #OP_LIGHT
        beq @lt
        lda sp_fl
        and #SWR
        jsr sw_change
        jsr run_op
        jmp @ok
@lt:    jsr run_op
        lda #1
        jsr change_switch_texture
        jmp @ok
:       jsr run_op
        beq @ok
        lda sp_fl
        and #SW1|SWR
        beq @ok
        and #SWR
        jsr sw_change
@ok:    sec
        rts
@fail:  clc
        rts
sw_change:
        pha
        MOV16 lnid, ev_line
        jsr ln_fetch
        pla
        jmp change_switch_texture

; P_ShootSpecialLine(ss_thing, ss_line)
.segment "BSS"
ss_line:  .res 2
ss_thing: .res 2
.segment "CODE"
shoot_special_line:
        MOV16 ev_line, ss_line
        MOV16 ev_thing, ss_thing
        MOV16 lnid, ss_line
        jsr ln_fetch
        lda LB+LN_SPECIAL+1
        bne @r
        OGET sx_buf, ev_thing, MO_PLAYER, 1
        lda LB+LN_SPECIAL
        cmp #46
        beq @46
        ldx sx_buf
        beq @r
        cmp #24
        beq @24
        cmp #47
        beq @47
@r:     rts
@24:    MOV16 ev_front, LB+LN_FRONT
        MOV16 ev_tag, LB+LN_TAG
        lda #FL_RAISE
        jsr ev_do_floor
        lda #0
        jmp sw_change
@46:    MOV16 ev_tag, LB+LN_TAG
        lda #DR_OPEN
        jsr ev_do_door
        lda #1
        jmp sw_change
@47:    MOV16 ev_front, LB+LN_FRONT
        MOV16 ev_tag, LB+LN_TAG
        lda #PL_RAISE_NEAREST_CHANGE
        jsr ev_do_plat
        lda #0
        jmp sw_change

; ---------------------------------------------------------------------------
; P_PlayerInSpecialSector (CUR = player's body)
; ---------------------------------------------------------------------------
player_in_special_sector:
        RGET sx_buf, T_SEC, CUR+MO_SECTOR, SC_FLOOR, 16
        EQ32 CUR+MO_Z, sx_buf+SC_FLOOR
        beq :+
        rts
:       lda sx_buf+SC_SPECIAL+1
        bne @err
        lda sx_buf+SC_SPECIAL
        cmp #5
        bne :+
        ISZ32 pl_powers+4*pw_ironfeet
        bne @r
        lda #10
        jmp @dmg
:       cmp #7
        bne :+
        ISZ32 pl_powers+4*pw_ironfeet
        bne @r
        lda #5
        jmp @dmg
:       cmp #4
        beq :+
        cmp #16
        bne @n9
:       ISZ32 pl_powers+4*pw_ironfeet
        beq :+
        jsr p_random
        cmp #5
        bcs @r
:       lda #20
        jmp @dmg
@n9:    cmp #9
        bne @n11
        INC16 pl_secretcount
        CLR16 sx_buf
        RPUT T_SEC, CUR+MO_SECTOR, SC_SPECIAL, 2, sx_buf
@r:     rts
@n11:   cmp #11
        bne @err
        lda pl_cheats
        and #<~CF_GODMODE
        sta pl_cheats
        lda #20
        jsr @dmg
        SCMPI32 pl_health, 11
        bpl @r
        jmp exit_level
@err:   FATAL 45
@dmg:   tax
        lda leveltime
        and #31
        bne @r
        stx dm_amount
        lda #0
        sta dm_amount+1
        sta dm_amount+2
        sta dm_amount+3
        MOV16 dm_target, curid
        CLR16 dm_inflictor
        CLR16 dm_source
        jmp damage_mobj

; ---------------------------------------------------------------------------
; P_SpawnSpecials (level start)
; ---------------------------------------------------------------------------
spawn_specials:
        lda #0
        ldx #2*MAXCEILINGS-1
:       sta activeceilings,x
        sta activeplats,x
        dex
        bpl :-
        ldx #MAXBUTTONS-1
:       sta btn_timer,x
        dex
        bpl :-
        sta numscroll
        CLR16 totalsecret
        LDI16 ev_sec, $ffff
@sl:    INC16 ev_sec
        EQ16 ev_sec, numsectors
        jeq @lines
        lda ev_sec
        ldx ev_sec+1
        jsr sec_load
        lda SB+SC_SPECIAL+1
        bne @sl
        lda SB+SC_SPECIAL
        beq @sl
        cmp #1
        bne :+
        jsr spawn_light_flash
        jmp @sl
:       cmp #2
        bne :+
        lda #15
        ldx #0
        jsr spawn_strobe
        jmp @sl
:       cmp #3
        bne :+
        lda #35
        ldx #0
        jsr spawn_strobe
        jmp @sl
:       cmp #4
        bne :+
        lda #15
        ldx #0
        jsr spawn_strobe
        LDI16 sx_buf, 4
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf
        jmp @sl
:       cmp #8
        bne :+
        jsr spawn_glow
        jmp @sl
:       cmp #9
        bne :+
        INC16 totalsecret
        jmp @sl
:       cmp #10
        bne :+
        CLR16 sx_buf
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf
        jsr spawn_door_close30
        jmp @sl
:       cmp #12
        bne :+
        lda #35
        ldx #1
        jsr spawn_strobe
        jmp @sl
:       cmp #13
        bne :+
        lda #15
        ldx #1
        jsr spawn_strobe
        jmp @sl
:       cmp #14
        bne :+
        CLR16 sx_buf
        RPUT T_SEC, ev_sec, SC_SPECIAL, 2, sx_buf
        jsr spawn_door_raise5
        jmp @sl
:       cmp #17
        jne @sl
        jsr spawn_fire_flicker
        jmp @sl
@lines: CLR16 lnid
@ll:    EQ16 lnid, numlines
        beq @d
        RGET sx_buf, T_LINE, lnid, LN_SPECIAL, 2
        lda sx_buf
        cmp #48
        bne @ln
        lda sx_buf+1
        bne @ln
        lda numscroll
        cmp #64
        bcc :+
        FATAL 46
:       asl
        tax
        lda lnid
        sta scroll_lines,x
        lda lnid+1
        sta scroll_lines+1,x
        inc numscroll
@ln:    INC16 lnid
        jmp @ll
@d:     rts
