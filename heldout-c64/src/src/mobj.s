; ---------------------------------------------------------------------------
; mobj.s -- chapter 04: thinkers, creating/removing objects, states, movement
; ---------------------------------------------------------------------------
.segment "BSS"
th_first:  .res 2
th_last:   .res 2
th_cur:    .res 2
th_kind:   .res 1
next_obj:  .res 2
NEWO:      .res 128
sp_x:      .res 4
sp_y:      .res 4
sp_z:      .res 4
sp_type:   .res 1
spawned:   .res 2
mo_tmp:    .res 4
mo_tmp2:   .res 4
st_rec:    .res 8          ; sprite, frame, tics(2), action, next(2), pad
inf_t:     .res 2          ; type as 16 bit
.segment "CODE"

; ---- mobjinfo access: A = type, X = field, Y = len -> infov (4 bytes, zero ext)
.segment "BSS"
infov: .res 4
.segment "CODE"
info_get:
        sta inf_t
        lda #0
        sta inf_t+1
        sta infov
        sta infov+1
        sta infov+2
        sta infov+3
        stx rx_fld
        sty rx_len
        lda #T_INFO
        sta rx_tbl
        lda #<infov
        sta rx_dst
        lda #>infov
        sta rx_dst+1
        lda inf_t
        ldx #0
        jmp rget_v
; info of the current object's type
.macro CINFO field, len
        lda CUR+MO_TYPE
        ldx #field
        ldy #len
        jsr info_get
.endmacro
.macro TINFO typ, field, len
        lda typ
        ldx #field
        ldy #len
        jsr info_get
.endmacro

; ---- thinker list ----------------------------------------------------------------
; append thinker id (A/X)
.segment "BSS"
at_id: .res 2
at_tmp: .res 4
.segment "CODE"
add_thinker:
        sta at_id
        stx at_id+1
        MOV16 at_tmp+2, th_last
        CLR16 at_tmp
        OPUT at_id, TH_NEXT, 4, at_tmp           ; next = 0, prev = last
        ISZ16 th_last
        beq @first
        OPUT th_last, TH_NEXT, 2, at_id
        jmp @d
@first: MOV16 th_first, at_id
@d:     MOV16 th_last, at_id
        rts

; unlink thinker th_cur from the list (it was marked removed)
.segment "BSS"
ut_np: .res 4
.segment "CODE"
unlink_thinker:
        OGET ut_np, th_cur, TH_NEXT, 4        ; next, prev
        ISZ16 ut_np
        beq :+
        OPUT ut_np, TH_PREV, 2, ut_np+2
        jmp @p
:       MOV16 th_last, ut_np+2
@p:     ISZ16 ut_np+2
        beq :+
        OPUT ut_np+2, TH_NEXT, 2, ut_np
        rts
:       MOV16 th_first, ut_np
        rts

; P_RunThinkers
run_thinkers:
        MOV16 th_cur, th_first
@lp:    ISZ16 th_cur
        bne :+
        rts
:       OGET th_kind, th_cur, TH_KIND, 1
        lda th_kind
        cmp #K_REMOVED
        beq @unl
        cmp #K_DELETED
        beq @unl
        cmp #K_MOBJ
        bne @mv
        lda th_cur
        ldx th_cur+1
        jsr cur_push
        jsr mobj_thinker
        jsr cur_pop
        jmp @nx
@mv:    jsr mover_think
@nx:    OGET th_cur, th_cur, TH_NEXT, 2
        jmp @lp
@unl:   jsr unlink_thinker
        jmp @nx

; ---- P_SpawnMobj(sp_x, sp_y, sp_z, sp_type) -> spawned ------------------------------
spawn_mobj:
        ; allocate
        MOV16 spawned, next_obj
        INC16 next_obj
        lda next_obj+1
        cmp #>(MAXOBJID+1)
        bcc :+
        FATAL $20
:       ldx #127
        lda #0
:       sta NEWO,x
        dex
        bpl :-
        lda #K_MOBJ
        sta NEWO+TH_KIND
        lda sp_type
        sta NEWO+MO_TYPE
        TINFO sp_type, MI_RADIUS, 4
        MOV32 NEWO+MO_RADIUS, infov
        TINFO sp_type, MI_HEIGHT, 4
        MOV32 NEWO+MO_HEIGHT, infov
        TINFO sp_type, MI_FLAGS, 4
        MOV32 NEWO+MO_FLAGS, infov
        TINFO sp_type, MI_SPAWNHEALTH, 4
        MOV32 NEWO+MO_HEALTH, infov
        lda gameskill
        cmp #4
        beq :+
        TINFO sp_type, MI_REACTIONTIME, 1
        MOV32 NEWO+MO_REACT, infov
:       jsr p_random
        and #3
        sta NEWO+MO_LASTLOOK
        TINFO sp_type, MI_SPAWNSTATE, 2
        MOV16 NEWO+MO_STATE, infov
        RGET st_rec, T_STATE, infov, 0, 8
        MOV16 NEWO+MO_TICS, st_rec+2
        lda st_rec
        sta NEWO+MO_SPRITE
        lda st_rec+1
        sta NEWO+MO_FRAME
        MOV32 NEWO+MO_X, sp_x
        MOV32 NEWO+MO_Y, sp_y
        ; store
        lda spawned
        ldx spawned+1
        jsr obj_addr
        lda #<NEWO
        sta reu_c
        lda #>NEWO
        sta reu_c+1
        lda #128
        sta reu_n
        lda #0
        sta reu_n+1
        jsr reu_stash
        MOV16 ul_id, spawned
        jsr set_thing_position
        RGET mo_tmp, T_SEC, pis_sec, SC_FLOOR, 8      ; floor, ceiling (mo_tmp, mo_tmp2)
        OPUT spawned, MO_FLOORZ, 8, mo_tmp
        ; z
        lda sp_z+3
        cmp #$80
        bne @nf
        lda sp_z
        ora sp_z+1
        ora sp_z+2
        bne @nf
        MOV32 sp_z, mo_tmp
        jmp @z
@nf:    EQ32 sp_z, onceil_c
        bne @z
        SUB32 sp_z, mo_tmp2, NEWO+MO_HEIGHT
@z:     OPUT spawned, MO_Z, 4, sp_z
        lda spawned
        ldx spawned+1
        jmp add_thinker
onceil_c: .dword ONCEILINGZ

; ---- P_RemoveMobj(A/X) ---------------------------------------------------------------
.segment "BSS"
rm_id: .res 2
.segment "CODE"
remove_mobj:
        sta rm_id
        stx rm_id+1
        MOV16 ul_id, rm_id
        jsr unset_thing_position
        lda #K_REMOVED
        sta rm_kind
        OPUT rm_id, TH_KIND, 1, rm_kind
        rts
.segment "BSS"
rm_kind: .res 1
.segment "CODE"

; ---- P_SetMobjState(sms_id, sms_state) -> carry set = still there -------------------
.segment "BSS"
sms_id:    .res 2
sms_state: .res 2
sms_next:  .res 2
.segment "CODE"
set_mobj_state:
        PUSHV sms_next, 2
        lda sms_id
        ldx sms_id+1
        jsr cur_push
@lp:    ISZ16 sms_state
        bne @go
        ; state 0: remove
        CLR16 CUR+MO_STATE
        lda curid
        ldx curid+1
        jsr remove_mobj
        jsr cur_pop
        POPV sms_next, 2
        clc
        rts
@go:    RGET st_rec, T_STATE, sms_state, 0, 8
        MOV16 CUR+MO_STATE, sms_state
        MOV16 CUR+MO_TICS, st_rec+2
        lda st_rec
        sta CUR+MO_SPRITE
        lda st_rec+1
        sta CUR+MO_FRAME
        MOV16 sms_next, st_rec+5
        lda st_rec+4
        beq @na
        jsr call_action
@na:    MOV16 sms_state, sms_next
        ISZ16 CUR+MO_TICS
        beq @lp
        jsr cur_pop
        POPV sms_next, 2
        sec
        rts

; call action A for the current object (CUR)
call_action:
        tax
        lda action_hi,x
        pha
        lda action_lo,x
        pha
        rts

; set state of object A/X to state in sms_state (helper)
.macro SETSTATE idvar, stv
        MOV16 sms_id, idvar
        LDI16 sms_state, stv
        jsr set_mobj_state
.endmacro
.macro SETSTATEV idvar, stvar
        MOV16 sms_id, idvar
        MOV16 sms_state, stvar
        jsr set_mobj_state
.endmacro

; ---------------------------------------------------------------------------
; P_MobjThinker (CUR is the object)
; ---------------------------------------------------------------------------
mobj_thinker:
        ISZ32 CUR+MO_MOMX
        bne @xy
        ISZ32 CUR+MO_MOMY
        bne @xy
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        beq @z
@xy:    jsr xy_movement
        lda CUR+TH_KIND
        cmp #K_REMOVED
        bne @z
        rts
@z:     EQ32 CUR+MO_Z, CUR+MO_FLOORZ
        bne @zm
        ISZ32 CUR+MO_MOMZ
        beq @anim
@zm:    jsr z_movement
        lda CUR+TH_KIND
        cmp #K_REMOVED
        bne @anim
        rts
@anim:  lda CUR+MO_TICS
        and CUR+MO_TICS+1
        cmp #$ff
        beq @resp
        DEC16 CUR+MO_TICS
        ISZ16 CUR+MO_TICS
        bne @r
        ; next state of the current state
        RGET st_rec, T_STATE, CUR+MO_STATE, 0, 8
        MOV16 sms_state, st_rec+5
        MOV16 sms_id, curid
        jmp set_mobj_state
@resp:  lda CUR+MO_FLAGS+2
        and #<(MF_COUNTS_AS_KILL >> 16)
        beq @r
        lda respawnmonsters
        beq @r
        INC32 CUR+MO_MOVECNT
        SCMPI32 CUR+MO_MOVECNT, 12*35
        bmi @r
        lda leveltime
        and #31
        bne @r
        jsr p_random
        cmp #5
        bcs @r
        jmp nightmare_respawn
@r:     rts

; ---------------------------------------------------------------------------
; P_XYMovement (CUR)
; ---------------------------------------------------------------------------
.segment "BSS"
xy_player: .res 1
xy_xmove:  .res 4
xy_ymove:  .res 4
xy_tx:     .res 4
xy_ty:     .res 4
.segment "CODE"
xy_movement:
        ISZ32 CUR+MO_MOMX
        bne @mv
        ISZ32 CUR+MO_MOMY
        bne @mv
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        beq :+
        lda CUR+MO_FLAGS+3
        and #<~(>(MF_CHARGING >> 16))
        sta CUR+MO_FLAGS+3
        CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
        CLR32 CUR+MO_MOMZ
        CINFO MI_SPAWNSTATE, 2
        MOV16 sms_state, infov
        MOV16 sms_id, curid
        jsr set_mobj_state
:       rts
@mv:    lda CUR+MO_PLAYER
        sta xy_player
        ; clamp momentum
        SCMPI32 CUR+MO_MOMX, MAXMOVE+1
        bmi :+
        LDI32 CUR+MO_MOMX, MAXMOVE
:       SCMPI32 CUR+MO_MOMX, -MAXMOVE
        bpl :+
        LDI32 CUR+MO_MOMX, -MAXMOVE
:       SCMPI32 CUR+MO_MOMY, MAXMOVE+1
        bmi :+
        LDI32 CUR+MO_MOMY, MAXMOVE
:       SCMPI32 CUR+MO_MOMY, -MAXMOVE
        bpl :+
        LDI32 CUR+MO_MOMY, -MAXMOVE
:       MOV32 xy_xmove, CUR+MO_MOMX
        MOV32 xy_ymove, CUR+MO_MOMY
@step:  SCMPI32 xy_xmove, MAXMOVE/2+1
        jpl @half
        SCMPI32 xy_ymove, MAXMOVE/2+1
        bpl @half
        ADD32 xy_tx, CUR+MO_X, xy_xmove
        ADD32 xy_ty, CUR+MO_Y, xy_ymove
        CLR32 xy_xmove
        CLR32 xy_ymove
        jmp @try
@half:  ; ptry = pos + move/2 (toward zero); move >>= 1
        MOV32 mo_tmp, xy_xmove
        jsr half_tz
        ADD32 xy_tx, CUR+MO_X, mo_tmp
        MOV32 mo_tmp, xy_ymove
        jsr half_tz
        ADD32 xy_ty, CUR+MO_Y, mo_tmp
        ASR32 xy_xmove
        ASR32 xy_ymove
@try:   MOV16 tm_id, curid
        MOV32 tm_x, xy_tx
        MOV32 tm_y, xy_ty
        PUSHV xy_xmove, 8
        jsr try_move
        php
        POPV xy_xmove, 8
        plp
        jcs @next
        lda CUR+MO_PLAYER
        beq @np
        jsr slide_move
        jmp @next
@np:    lda CUR+MO_FLAGS+2
        and #<(MF_MISSILE >> 16)
        beq @stop
        ; sky wall?
        ISZ16 ceilingline
        beq @expl
        lda ceilingline+1
        bmi @expl
        MOV16 lnid, ceilingline
        RGET mo_tmp, T_LINE, lnid, LN_BACK, 2
        lda mo_tmp+1
        bmi @expl
        RGET mo_tmp, T_SEC, mo_tmp, SC_CEILPIC, 2
        lda mo_tmp
        cmp #<SKYFLATNUM
        bne @expl
        lda mo_tmp+1
        cmp #>SKYFLATNUM
        bne @expl
        lda curid
        ldx curid+1
        jmp remove_mobj
@expl:  jsr explode_missile
        jmp @next
@stop:  CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
@next:  ISZ32 xy_xmove
        jne @step
        ISZ32 xy_ymove
        jne @step
        ; ---- slow down
        lda xy_player
        beq :+
        lda pl_cheats
        and #CF_NOMOMENTUM
        beq :+
        CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
        rts
:       lda CUR+MO_FLAGS+2
        and #<(MF_MISSILE >> 16)
        jne @ret
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        jne @ret
        JGT32 CUR+MO_Z, CUR+MO_FLOORZ, @ret
        lda CUR+MO_FLAGS+2
        and #<(MF_CORPSE >> 16)
        jeq @fric
        SCMPI32 CUR+MO_MOMX, FRACUNIT/4+1
        bpl @slide
        SCMPI32 CUR+MO_MOMX, -FRACUNIT/4
        bmi @slide
        SCMPI32 CUR+MO_MOMY, FRACUNIT/4+1
        bpl @slide
        SCMPI32 CUR+MO_MOMY, -FRACUNIT/4
        bmi @slide
        jmp @fric
@slide: RGET mo_tmp, T_SEC, CUR+MO_SECTOR, SC_FLOOR, 4
        EQ32 CUR+MO_FLOORZ, mo_tmp
        jne @ret
@fric:  SCMPI32 CUR+MO_MOMX, -STOPSPEED+1
        jmi @mul
        SCMPI32 CUR+MO_MOMX, STOPSPEED
        jpl @mul
        SCMPI32 CUR+MO_MOMY, -STOPSPEED+1
        jmi @mul
        SCMPI32 CUR+MO_MOMY, STOPSPEED
        bpl @mul
        lda xy_player
        beq @zero
        lda pl_cmd_fwd
        ora pl_cmd_side
        bne @mul
        ; player body in S_PLAY_RUN1..4 -> S_PLAY
        OGET mo_tmp, pl_mo, MO_STATE, 2
        sec
        lda mo_tmp
        sbc #<S_PLAYER_CHASE_1
        sta mo_tmp
        lda mo_tmp+1
        sbc #>S_PLAYER_CHASE_1
        bne @zero
        lda mo_tmp
        cmp #4
        bcs @zero
        MOV16 sms_id, pl_mo
        LDI16 sms_state, S_PLAYER
        jsr set_mobj_state
@zero:  CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
@ret:   rts
@mul:   LDI32 mb, FRICTION
        MOV32 ma, CUR+MO_MOMX
        jsr fixmul
        MOV32 CUR+MO_MOMX, mr
        LDI32 mb, FRICTION
        MOV32 ma, CUR+MO_MOMY
        jsr fixmul
        MOV32 CUR+MO_MOMY, mr
        rts

; mo_tmp = mo_tmp / 2 cut toward zero
half_tz:
        lda mo_tmp+3
        bpl :+
        INC32 mo_tmp
:       ASR32 mo_tmp
        rts

; ---------------------------------------------------------------------------
; P_ZMovement (CUR)
; ---------------------------------------------------------------------------
z_movement:
        lda CUR+MO_PLAYER
        jeq @nop
        JGE32 CUR+MO_Z, CUR+MO_FLOORZ, @nop
        SUB32 mo_tmp, CUR+MO_FLOORZ, CUR+MO_Z
        SUB32 pl_viewheight, pl_viewheight, mo_tmp
        LDI32 mo_tmp, VIEWHEIGHT
        SUB32 mo_tmp, mo_tmp, pl_viewheight
        ASR32 mo_tmp
        ASR32 mo_tmp
        ASR32 mo_tmp
        MOV32 pl_deltaviewheight, mo_tmp
@nop:   ADD32 CUR+MO_Z, CUR+MO_Z, CUR+MO_MOMZ
        ; float toward target
        lda CUR+MO_FLAGS+1
        and #>MF_FLOATS
        jeq @flr
        ISZ16 CUR+MO_TARGET
        jeq @flr
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        jne @flr
        lda CUR+MO_FLAGS+2
        and #<(MF_ADJUSTING_HEIGHT >> 16)
        jne @flr
        OGET mo_tmp, CUR+MO_TARGET, MO_X, 8      ; x, y
        SUB32 ma, CUR+MO_X, mo_tmp
        SUB32 mb, CUR+MO_Y, mo_tmp2
        jsr aprox_dist
        MOV32 zm_dist, mr
        OGET mo_tmp, CUR+MO_TARGET, MO_Z, 4
        MOV32 mo_tmp2, CUR+MO_HEIGHT
        ASR32 mo_tmp2
        ADD32 mo_tmp, mo_tmp, mo_tmp2
        SUB32 mo_tmp, mo_tmp, CUR+MO_Z       ; delta
        ; delta*3
        MOV32 mo_tmp2, mo_tmp
        ASL32 mo_tmp2
        ADD32 mo_tmp2, mo_tmp2, mo_tmp
        lda mo_tmp+3
        bpl @dpos
        NEG32 mo_tmp2                         ; -(delta*3)
        BGE32 zm_dist, mo_tmp2, @flr
        SUBI32 CUR+MO_Z, CUR+MO_Z, FLOATSPEED
        jmp @flr
@dpos:  ISZ32 mo_tmp
        beq @flr
        BGE32 zm_dist, mo_tmp2, @flr
        ADDI32 CUR+MO_Z, CUR+MO_Z, FLOATSPEED
@flr:   ; on or below the floor?
        JGT32 CUR+MO_Z, CUR+MO_FLOORZ, @air
        lda CUR+MO_MOMZ+3
        bpl @nm
        lda CUR+MO_PLAYER
        beq @zm0
        SCMPI32 CUR+MO_MOMZ, -GRAVITY*8
        bpl @zm0
        MOV32 pl_deltaviewheight, CUR+MO_MOMZ
        ASR32 pl_deltaviewheight
        ASR32 pl_deltaviewheight
        ASR32 pl_deltaviewheight
        lda #sfx_oof
        jsr sound_cur
@zm0:   CLR32 CUR+MO_MOMZ
@nm:    MOV32 CUR+MO_Z, CUR+MO_FLOORZ
        ; Doom II v1.9: charging -> momz changes sign after landing
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        beq :+
        NEG32 CUR+MO_MOMZ
:       lda CUR+MO_FLAGS+2
        and #<(MF_MISSILE >> 16)
        beq @ceil
        lda CUR+MO_FLAGS+1
        and #>MF_NO_CLIPPING
        bne @ceil
        jmp explode_missile
@air:   lda CUR+MO_FLAGS+1
        and #>MF_NO_GRAVITY
        bne @ceil
        ISZ32 CUR+MO_MOMZ
        bne :+
        LDI32 CUR+MO_MOMZ, -GRAVITY*2
        jmp @ceil
:       SUBI32 CUR+MO_MOMZ, CUR+MO_MOMZ, GRAVITY
@ceil:  ADD32 mo_tmp, CUR+MO_Z, CUR+MO_HEIGHT
        JLE32 mo_tmp, CUR+MO_CEILZ, @r
        SCMPI32 CUR+MO_MOMZ, 1
        bmi :+
        CLR32 CUR+MO_MOMZ
:       SUB32 CUR+MO_Z, CUR+MO_CEILZ, CUR+MO_HEIGHT
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        beq :+
        NEG32 CUR+MO_MOMZ
:       lda CUR+MO_FLAGS+2
        and #<(MF_MISSILE >> 16)
        beq @r
        lda CUR+MO_FLAGS+1
        and #>MF_NO_CLIPPING
        bne @r
        jmp explode_missile
@r:     rts
.segment "BSS"
zm_dist: .res 4
.segment "CODE"

; ---------------------------------------------------------------------------
; P_NightmareRespawn (CUR)
; ---------------------------------------------------------------------------
nightmare_respawn:
        ITOF16 tm_x, CUR+MO_SPAWN
        ITOF16 tm_y, CUR+MO_SPAWN+2
        MOV16 tm_id, curid
        jsr check_position
        bcs :+
        rts
:       ; fog at old position
        MOV32 sp_x, CUR+MO_X
        MOV32 sp_y, CUR+MO_Y
        RGET sp_z, T_SEC, CUR+MO_SECTOR, SC_FLOOR, 4
        lda #MT_TELEPORT_FOG
        sta sp_type
        jsr spawn_mobj
        lda #sfx_telept
        jsr sound_spawned
        ; fog at the map entry
        ITOF16 sp_x, CUR+MO_SPAWN
        ITOF16 sp_y, CUR+MO_SPAWN+2
        MOV32 px, sp_x
        MOV32 py, sp_y
        jsr point_in_subsector
        RGET sp_z, T_SEC, pis_sec, SC_FLOOR, 4
        lda #MT_TELEPORT_FOG
        sta sp_type
        jsr spawn_mobj
        lda #sfx_telept
        jsr sound_spawned
        ; the monster
        ITOF16 sp_x, CUR+MO_SPAWN
        ITOF16 sp_y, CUR+MO_SPAWN+2
        LDI32 sp_z, ONFLOORZ
        CINFO MI_FLAGS, 2
        lda infov+1
        and #>MF_HANGS_FROM_CEILING
        beq :+
        LDI32 sp_z, ONCEILINGZ
:       lda CUR+MO_TYPE
        sta sp_type
        jsr spawn_mobj
        ; spawnpoint, angle, ambush, reaction 18
        OPUT spawned, MO_SPAWN, 10, CUR+MO_SPAWN
        MOV16 mo_tmp, CUR+MO_SPAWN+4
        jsr angle_from_degrees
        OPUT spawned, MO_ANGLE, 4, mo_tmp
        lda CUR+MO_SPAWN+8
        and #8
        beq :+
        OGET mo_tmp, spawned, MO_FLAGS, 4
        lda mo_tmp
        ora #MF_AMBUSH
        sta mo_tmp
        OPUT spawned, MO_FLAGS, 4, mo_tmp
:       LDI32 mo_tmp, 18
        OPUT spawned, MO_REACT, 4, mo_tmp
        lda curid
        ldx curid+1
        jmp remove_mobj

; mo_tmp (int16 degrees) -> mo_tmp angle = (deg / 45) * ANG45 (deg/45 truncated)
angle_from_degrees:
        SEXT16 ma, mo_tmp
        LDI32 mb, 45
        jsr idiv32
        ; times ANG45 = << 29
        lda mr
        ror
        ror
        ror
        ror
        and #$e0
        sta mo_tmp+3
        lda #0
        sta mo_tmp
        sta mo_tmp+1
        sta mo_tmp+2
        rts

; ---------------------------------------------------------------------------
; puffs, blood, missiles
; ---------------------------------------------------------------------------
; spread: A = shift (n) -> mo_tmp = (P_Random() - P_Random()) << n  (32 bit)
spread:
        sta spr_n
        jsr p_random
        sta spr_a
        jsr p_random
        sta spr_b
        sec
        lda spr_a
        sbc spr_b
        sta mo_tmp
        lda #0
        sbc #0
        sta mo_tmp+1
        sta mo_tmp+2
        sta mo_tmp+3
        ldx spr_n
        beq @d
:       ASL32 mo_tmp
        dex
        bne :-
@d:     rts
.segment "BSS"
spr_n: .res 1
spr_a: .res 1
spr_b: .res 1
pb_dmg: .res 4
.segment "CODE"

; P_SpawnPuff(sp_x, sp_y, sp_z)
spawn_puff:
        lda #10
        jsr spread
        ADD32 sp_z, sp_z, mo_tmp
        lda #MT_BULLET_PUFF
        sta sp_type
        jsr spawn_mobj
        LDI32 mo_tmp, FRACUNIT
        OPUT spawned, MO_MOMZ, 4, mo_tmp
        jsr shorten_tics
        EQ32 attackrange, meleerange_c
        bne :+
        SETSTATE spawned, S_BULLET_PUFF_3
:       rts
meleerange_c: .dword MELEERANGE

; spawned->tics -= P_Random()&3, at least 1
shorten_tics:
        OGET mo_tmp, spawned, MO_TICS, 2
        jsr p_random
        and #3
        sta mo_tmp+2
        sec
        lda mo_tmp
        sbc mo_tmp+2
        sta mo_tmp
        lda mo_tmp+1
        sbc #0
        sta mo_tmp+1
        bmi @one
        ora mo_tmp
        bne @w
@one:   LDI16 mo_tmp, 1
@w:     OPUT spawned, MO_TICS, 2, mo_tmp
        rts

; P_SpawnBlood(sp_x, sp_y, sp_z, pb_dmg)
spawn_blood:
        lda #10
        jsr spread
        ADD32 sp_z, sp_z, mo_tmp
        lda #MT_BLOOD
        sta sp_type
        jsr spawn_mobj
        LDI32 mo_tmp, 2*FRACUNIT
        OPUT spawned, MO_MOMZ, 4, mo_tmp
        jsr shorten_tics
        SCMPI32 pb_dmg, 13
        bpl @r
        SCMPI32 pb_dmg, 9
        bmi @b3
        SETSTATE spawned, S_BLOOD_2
        rts
@b3:    SETSTATE spawned, S_BLOOD_3
@r:     rts

; P_CheckMissileSpawn(spawned)
check_missile_spawn:
        jsr shorten_tics
        lda spawned
        ldx spawned+1
        jsr cur_push
        MOV32 mo_tmp, CUR+MO_MOMX
        ASR32 mo_tmp
        ADD32 CUR+MO_X, CUR+MO_X, mo_tmp
        MOV32 mo_tmp, CUR+MO_MOMY
        ASR32 mo_tmp
        ADD32 CUR+MO_Y, CUR+MO_Y, mo_tmp
        MOV32 mo_tmp, CUR+MO_MOMZ
        ASR32 mo_tmp
        ADD32 CUR+MO_Z, CUR+MO_Z, mo_tmp
        MOV16 tm_id, curid
        MOV32 tm_x, CUR+MO_X
        MOV32 tm_y, CUR+MO_Y
        jsr try_move
        bcs :+
        jsr explode_missile
:       jmp cur_pop

; P_ExplodeMissile (CUR)
explode_missile:
        CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
        CLR32 CUR+MO_MOMZ
        CINFO MI_DEATHSTATE, 2
        MOV16 sms_state, infov
        MOV16 sms_id, curid
        jsr set_mobj_state
        MOV16 spawned, curid
        jsr shorten_tics
        lda CUR+MO_FLAGS+2
        and #<~(MF_MISSILE >> 16)
        sta CUR+MO_FLAGS+2
        CINFO MI_DEATHSOUND, 1
        lda infov
        beq :+
        jsr sound_cur
:       rts

; P_SpawnMissile(source = sm_src, dest = sm_dst, type = sp_type) -> spawned
.segment "BSS"
sm_src: .res 2
sm_dst: .res 2
sm_ang: .res 4
sm_buf: .res 16
sm_speed: .res 4
.segment "CODE"
spawn_missile:
        OGET sp_x, sm_src, MO_X, 12           ; x y z
        ADDI32 sp_z, sp_z, 32*FRACUNIT
        jsr spawn_mobj
        TINFO sp_type, MI_SEESOUND, 1
        lda infov
        beq :+
        jsr sound_spawned
:       OPUT spawned, MO_TARGET, 2, sm_src
        OGET sm_buf, sm_dst, MO_X, 12        ; dest x y z
        SUB32 ang_x, sm_buf, sp_x
        SUB32 ang_y, sm_buf+4, sp_y
        jsr point_to_angle
        MOV32 sm_ang, ang_r
        OGET mo_tmp, sm_dst, MO_FLAGS, 4
        lda mo_tmp+2
        and #<(MF_SHADOWED >> 16)
        beq :+
        lda #20
        jsr spread
        ADD32 sm_ang, sm_ang, mo_tmp
:       OPUT spawned, MO_ANGLE, 4, sm_ang
        TINFO sp_type, MI_SPEED, 4
        MOV32 sm_speed, infov
        MOV32 ma, sm_ang
        jsr angle_to_fine
        jsr fine_sincos
        FMUL mo_tmp, sm_speed, fcos
        OPUT spawned, MO_MOMX, 4, mo_tmp
        FMUL mo_tmp, sm_speed, fsin
        OPUT spawned, MO_MOMY, 4, mo_tmp
        ; dist / speed
        OGET sm_buf+12, sm_src, MO_X, 4
        SUB32 ma, sm_buf, sm_buf+12
        OGET sm_buf+12, sm_src, MO_Y, 4
        SUB32 mb, sm_buf+4, sm_buf+12
        jsr aprox_dist
        MOV32 ma, mr
        MOV32 mb, sm_speed
        jsr idiv32
        SCMPI32 mr, 1
        bpl :+
        LDI32 mr, 1
:       MOV32 mb, mr
        OGET sm_buf+12, sm_src, MO_Z, 4
        SUB32 ma, sm_buf+8, sm_buf+12
        jsr idiv32
        OPUT spawned, MO_MOMZ, 4, mr
        jsr check_missile_spawn
        rts

; P_SpawnPlayerMissile(source = sm_src, type = sp_type)
spawn_player_missile:
        OGET sm_ang, sm_src, MO_ANGLE, 4
        MOV16 am_src, sm_src
        MOV32 am_ang, sm_ang
        LDI32 am_range, 16*64*FRACUNIT
        jsr aim_line_attack
        ISZ16 linetarget
        jne @got
        ADDI32 sm_ang, sm_ang, $04000000
        MOV32 am_ang, sm_ang
        jsr aim_line_attack
        ISZ16 linetarget
        bne @got
        SUBI32 sm_ang, sm_ang, $08000000
        MOV32 am_ang, sm_ang
        jsr aim_line_attack
        ISZ16 linetarget
        bne @got
        OGET sm_ang, sm_src, MO_ANGLE, 4
        CLR32 am_slope
@got:   OGET sp_x, sm_src, MO_X, 12
        ADDI32 sp_z, sp_z, 32*FRACUNIT
        jsr spawn_mobj
        TINFO sp_type, MI_SEESOUND, 1
        lda infov
        beq :+
        jsr sound_spawned
:       OPUT spawned, MO_TARGET, 2, sm_src
        OPUT spawned, MO_ANGLE, 4, sm_ang
        TINFO sp_type, MI_SPEED, 4
        MOV32 sm_speed, infov
        MOV32 ma, sm_ang
        jsr angle_to_fine
        jsr fine_sincos
        FMUL mo_tmp, sm_speed, fcos
        OPUT spawned, MO_MOMX, 4, mo_tmp
        FMUL mo_tmp, sm_speed, fsin
        OPUT spawned, MO_MOMY, 4, mo_tmp
        FMUL mo_tmp, sm_speed, am_slope
        OPUT spawned, MO_MOMZ, 4, mo_tmp
        jmp check_missile_spawn

; ---------------------------------------------------------------------------
; P_SpawnMapThing / P_SpawnPlayer (chapter 04 §5, §7)
; ---------------------------------------------------------------------------
.segment "BSS"
mt_rec:   .res 10       ; x, y, angle, type, options
mt_type:  .res 1
playerstart: .res 10
.segment "CODE"
spawn_map_thing:
        ; deathmatch start (11): not remembered in single player games (no deathmatch)
        lda mt_rec+6
        ldx mt_rec+7
        cpx #0
        bne @n
        cmp #11
        bne :+
        rts
:       cmp #0
        bne :+
        rts
:       cmp #5
        bcs @n
        ; player start 1..4: only player 0 is in the game
        cmp #1
        beq :+
        rts
:       ldx #9
:       lda mt_rec,x
        sta playerstart,x
        dex
        bpl :-
        jmp spawn_player
@n:     lda mt_rec+7
        bmi @neg                 ; negative numbers: nothing
        ; multiplayer only
        lda mt_rec+8
        and #16
        beq :+
@neg:   rts
:       ; skill
        lda gameskill
        cmp #$ff
        bne :+
        ; skill -1: bit 30 of the sign extended options = sign of options
        lda mt_rec+9
        bmi @skok
        rts
:       ldx #1
        cmp #2
        bcc @sk
        ldx #2
        cmp #2
        beq @sk
        ldx #4
@sk:    txa
        and mt_rec+8
        bne @skok
        rts
@skok:  ; find type
        lda mt_rec+6
        sta su_t
        lda mt_rec+7
        sta su_t+1
        lda su_t+1
        cmp #$10
        bcc :+
        FATAL $21
:       RGET mt_type, T_DOOMED, su_t, 0, 1
        lda mt_type
        bne :+
        FATAL $21
:       dec mt_type
        ; nomonsters
        lda nomonsters
        beq @place
        lda mt_type
        cmp #MT_LOST_SOUL
        bne :+
        rts
:       TINFO mt_type, MI_FLAGS, 4
        lda infov+2
        and #<(MF_COUNTS_AS_KILL >> 16)
        beq @place
        rts
@place: ITOF16 sp_x, mt_rec
        ITOF16 sp_y, mt_rec+2
        TINFO mt_type, MI_FLAGS, 4
        LDI32 sp_z, ONFLOORZ
        lda infov+1
        and #>MF_HANGS_FROM_CEILING
        beq :+
        LDI32 sp_z, ONCEILINGZ
:       lda mt_type
        sta sp_type
        jsr spawn_mobj
        OPUT spawned, MO_SPAWN, 10, mt_rec
        ; tics > 0 -> 1 + P_Random() % tics
        OGET mo_tmp, spawned, MO_TICS, 2
        lda mo_tmp+1
        bmi @nt
        ora mo_tmp
        beq @nt
        jsr p_random
        sta ma
        lda #0
        sta ma+1
        sta ma+2
        sta ma+3
        SEXT16 mb, mo_tmp
        jsr idiv32
        MOV16 mo_tmp, mrem
        INC16 mo_tmp
        OPUT spawned, MO_TICS, 2, mo_tmp
@nt:    OGET mo_tmp, spawned, MO_FLAGS, 4
        lda mo_tmp+2
        and #<(MF_COUNTS_AS_KILL >> 16)
        beq :+
        INC16 totalkills
:       lda mo_tmp+2
        and #<(MF_COUNTS_AS_ITEM >> 16)
        beq :+
        INC16 totalitems
:       MOV16 mo_tmp2, mt_rec+4
        MOV16 mo_tmp, mo_tmp2
        jsr angle_from_degrees
        OPUT spawned, MO_ANGLE, 4, mo_tmp
        lda mt_rec+8
        and #8
        beq :+
        OGET mo_tmp, spawned, MO_FLAGS, 4
        lda mo_tmp
        ora #MF_AMBUSH
        sta mo_tmp
        OPUT spawned, MO_FLAGS, 4, mo_tmp
:       rts

; P_SpawnPlayer(mt_rec) for player 0
spawn_player:
        lda pl_state
        cmp #PST_REBORN
        bne :+
        jsr player_reborn
:       ITOF16 sp_x, mt_rec
        ITOF16 sp_y, mt_rec+2
        LDI32 sp_z, ONFLOORZ
        lda #MT_PLAYER
        sta sp_type
        jsr spawn_mobj
        ; color 0: nothing to add
        MOV16 mo_tmp, mt_rec+4
        jsr angle_from_degrees
        OPUT spawned, MO_ANGLE, 4, mo_tmp
        lda #1
        sta mo_tmp
        OPUT spawned, MO_PLAYER, 1, mo_tmp
        MOV32 mo_tmp, pl_health
        OPUT spawned, MO_HEALTH, 4, mo_tmp
        MOV16 pl_mo, spawned
        lda #PST_LIVE
        sta pl_state
        CLR32 pl_refire
        CLR32 pl_damagecount
        CLR32 pl_bonuscount
        lda #0
        sta pl_extralight
        sta pl_fixedcolormap
        CLR16 pl_message
        LDI32 pl_viewheight, VIEWHEIGHT
        jsr setup_psprites
        jsr status_init
        ; the anchor of the turn based variant
        OGET tb_anchor, pl_mo, MO_ANGLE, 4
        rts
