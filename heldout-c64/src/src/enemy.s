; ---------------------------------------------------------------------------
; enemy.s -- chapter 06: monster behavior.  Actions run with CUR = actor.
; ---------------------------------------------------------------------------
DI_NODIR = 8
.segment "BSS"
TGT:      .res 128      ; copy of the actor's target
en_t:     .res 4
en_t2:    .res 4
en_ang:   .res 4
en_dist:  .res 4
en_i:     .res 1
en_cnt:   .res 1
en_stop:  .res 1
en_d1:    .res 1
en_d2:    .res 1
en_old:   .res 1
en_turn:  .res 1
en_dx:    .res 4
en_dy:    .res 4
en_slope: .res 4
en_mo:    .res 2
en_buf:   .res 16
.segment "CODE"

; load the target of CUR into TGT; carry clear if there is none
tgt_load:
        ISZ16 CUR+MO_TARGET
        bne :+
        clc
        rts
:       RGET TGT, T_OBJ, CUR+MO_TARGET, 0, 128
        sec
        rts

; mr = P_AproxDistance(TGT - CUR)
tgt_dist:
        SUB32 ma, TGT+MO_X, CUR+MO_X
        SUB32 mb, TGT+MO_Y, CUR+MO_Y
        jmp aprox_dist

; carry = CUR sees object A/X
sees_ax:
        sta cs_t2
        stx cs_t2+1
        MOV16 cs_t1, curid
        jmp check_sight
sees_target:
        lda CUR+MO_TARGET
        ldx CUR+MO_TARGET+1
        jmp sees_ax

; set CUR's state to the state number in A/X (low/high)
cur_state_ax:
        sta sms_state
        stx sms_state+1
        MOV16 sms_id, curid
        jmp set_mobj_state
; set CUR's state from an info field (2 bytes)
.macro CUR_INFO_STATE fld
        CINFO fld, 2
        lda infov
        ldx infov+1
        jsr cur_state_ax
.endmacro

; play a sound from the actor
.macro SND s
        lda #s
        jsr sound_cur
.endmacro

; ---------------------------------------------------------------------------
; P_NoiseAlert(target = na_tgt, emitter = na_emit)
; ---------------------------------------------------------------------------
.segment "BSS"
na_tgt:  .res 2
na_sec:  .res 2
na_blk:  .res 1
na_n:    .res 2
na_i:    .res 2
na_ln:   .res 2
na_v:    .res 4
.segment "CODE"
noise_alert:
        MOV16 na_tgt, pl_mo
        jsr inc_validcount
        OGET na_sec, pl_mo, MO_SECTOR, 2
        lda #0
        sta na_blk
; P_RecursiveSound(na_sec, na_blk)
recursive_sound:
        RGET na_v, T_SEC, na_sec, SC_VALID, 2
        EQ16 na_v, validcount
        bne @go
        RGET na_v, T_SEC, na_sec, SC_SOUNDTRAV, 1
        ldx na_blk
        inx
        txa
        cmp na_v                 ; return if soundtraversed <= blk+1
        bcc @go
        rts
@go:    RPUT T_SEC, na_sec, SC_VALID, 2, validcount
        ldx na_blk
        inx
        stx na_v
        RPUT T_SEC, na_sec, SC_SOUNDTRAV, 1, na_v
        RPUT T_SEC, na_sec, SC_SOUNDTGT, 2, na_tgt
        RGET na_n, T_SEC, na_sec, SC_LINECNT, 4       ; count, first index
@lp:    ISZ16 na_n
        bne :+
        rts
:       DEC16 na_n
        RGET lnid, T_LBUF, na_i, 0, 2
        INC16 na_i
        jsr ln_fetch
        lda LB+LN_FLAGS
        and #ML_TWOSIDED
        beq @lp
        jsr line_opening
        SCMPI32 openrange, 1
        bmi @lp
        ; other sector
        EQ16 LB+LN_FRONT, na_sec
        bne :+
        MOV16 na_v, LB+LN_BACK
        jmp :++
:       MOV16 na_v, LB+LN_FRONT
:       lda LB+LN_FLAGS
        and #ML_SOUNDBLOCK
        beq @nb
        lda na_blk
        bne @lp
        lda #1
        bne @rec
@nb:    lda na_blk
@rec:   pha
        PUSHV na_sec, 9         ; na_sec, na_blk, na_i, na_n, na_ln
        pla
        sta na_blk
        MOV16 na_sec, na_v
        jsr recursive_sound
        POPV na_sec, 9
        jmp @lp

; ---------------------------------------------------------------------------
; P_LookForPlayers(A = allaround) -> carry
; ---------------------------------------------------------------------------
look_for_players:
        sta en_i
        lda #0
        sta en_cnt
        lda CUR+MO_LASTLOOK
        sec
        sbc #1
        and #3
        sta en_stop
@lp:    lda CUR+MO_LASTLOOK
        jne @next                 ; only player 0 is in the game
        lda en_cnt
        inc en_cnt
        cmp #2
        jeq @fail
        lda CUR+MO_LASTLOOK
        cmp en_stop
        jeq @fail
        lda pl_health+3
        jmi @next
        ISZ32 pl_health
        beq @next
        lda pl_mo
        ldx pl_mo+1
        jsr sees_ax
        bcc @next
        lda en_i
        bne @ok
        OGET en_buf, pl_mo, MO_X, 8
        SUB32 ang_x, en_buf, CUR+MO_X
        SUB32 ang_y, en_buf+4, CUR+MO_Y
        jsr point_to_angle
        SUB32 en_t, ang_r, CUR+MO_ANGLE
        UCMPI32 en_t, ANG90+1
        bcc @ok
        UCMPI32 en_t, ANG270
        bcs @ok
        SUB32 ma, en_buf, CUR+MO_X
        SUB32 mb, en_buf+4, CUR+MO_Y
        jsr aprox_dist
        SCMPI32 mr, MELEERANGE+1
        bpl @next
@ok:    MOV16 CUR+MO_TARGET, pl_mo
        sec
        rts
@next:  lda CUR+MO_LASTLOOK
        clc
        adc #1
        and #3
        sta CUR+MO_LASTLOOK
        jmp @lp
@fail:  clc
        rts

; see sound with the draws of §2
see_sound:
        CINFO MI_SEESOUND, 1
        lda infov
        bne :+
        rts
:       cmp #sfx_posit1
        bcc @pl
        cmp #sfx_posit3+1
        bcs @imp
        jsr p_random
        jsr mod3
        clc
        adc #sfx_posit1
        jmp @pl
@imp:   cmp #sfx_bgsit1
        bcc @pl
        cmp #sfx_bgsit2+1
        bcs @pl
        jsr p_random
        and #1
        clc
        adc #sfx_bgsit1
@pl:    ldx CUR+MO_TYPE
        cpx #MT_SPIDER_MASTERMIND
        beq :+
        cpx #MT_CYBERDEMON
        beq :+
        jmp sound_cur
:       jmp sound_full

; A = A mod 3
mod3:
:       cmp #3
        bcc :+
        sbc #3
        bcs :-
:       rts

; ---- A_Look ------------------------------------------------------------------
A_look_for_a_target:
        CLR32 CUR+MO_THRESH
        RGET en_t, T_SEC, CUR+MO_SECTOR, SC_SOUNDTGT, 2
        ISZ16 en_t
        beq @look
        OGET en_t2, en_t, MO_FLAGS, 1
        lda en_t2
        and #MF_SHOOTABLE
        beq @look
        MOV16 CUR+MO_TARGET, en_t
        lda CUR+MO_FLAGS
        and #MF_AMBUSH
        beq @see
        jsr sees_target
        bcs @see
@look:  lda #0
        jsr look_for_players
        bcs @see
        rts
@see:   jsr see_sound
        CUR_INFO_STATE MI_SEESTATE
        rts

; ---- A_Chase -------------------------------------------------------------------
A_chase_with_hoof_step:
        SND sfx_hoof
        jmp A_chase
A_chase_with_metal_step:
        SND sfx_metal
        jmp A_chase
A_chase_with_arachnotron_step:
        SND sfx_bspwlk
A_chase:
        ISZ32 CUR+MO_REACT
        beq :+
        SUBI32 CUR+MO_REACT, CUR+MO_REACT, 1
:       ISZ32 CUR+MO_THRESH
        beq @turn
        jsr tgt_load
        bcc @th0
        lda TGT+MO_HEALTH+3
        bmi @th0
        ISZ32 TGT+MO_HEALTH
        beq @th0
        SUBI32 CUR+MO_THRESH, CUR+MO_THRESH, 1
        jmp @turn
@th0:   CLR32 CUR+MO_THRESH
@turn:  lda CUR+MO_MOVEDIR
        cmp #8
        bcs @tgt
        lda CUR+MO_ANGLE+3
        and #$e0
        sta CUR+MO_ANGLE+3
        lda #0
        sta CUR+MO_ANGLE
        sta CUR+MO_ANGLE+1
        sta CUR+MO_ANGLE+2
        lda CUR+MO_MOVEDIR
        asl
        asl
        asl
        asl
        asl
        sta en_t
        lda CUR+MO_ANGLE+3
        sec
        sbc en_t                   ; delta (top byte; low bytes are 0)
        beq @tgt
        bmi @ccw
        lda CUR+MO_ANGLE+3
        sec
        sbc #$20
        sta CUR+MO_ANGLE+3
        jmp @tgt
@ccw:   lda CUR+MO_ANGLE+3
        clc
        adc #$20
        sta CUR+MO_ANGLE+3
@tgt:   jsr tgt_load
        bcc @lost
        lda TGT+MO_FLAGS
        and #MF_SHOOTABLE
        bne @have
@lost:  lda #1
        jsr look_for_players
        bcc :+
        rts
:       CUR_INFO_STATE MI_SPAWNSTATE
        rts
@have:  lda CUR+MO_FLAGS
        and #MF_JUST_ATTACKED
        beq @melee
        lda CUR+MO_FLAGS
        and #<~MF_JUST_ATTACKED
        sta CUR+MO_FLAGS
        lda gameskill
        cmp #4
        beq :+
        lda fastparm
        bne :+
        jsr new_chase_dir
:       rts
@melee: CINFO MI_MELEESTATE, 2
        ISZ16 infov
        beq @miss
        jsr check_melee_range
        bcc @miss
        CINFO MI_ATTACKSOUND, 1
        lda infov
        beq :+
        jsr sound_cur
:       CUR_INFO_STATE MI_MELEESTATE
        rts
@miss:  CINFO MI_MISSILESTATE, 2
        ISZ16 infov
        beq @walk
        lda gameskill
        cmp #4
        beq :+
        lda fastparm
        bne :+
        ISZ32 CUR+MO_MOVECNT
        bne @walk
:       jsr check_missile_range
        bcc @walk
        CUR_INFO_STATE MI_MISSILESTATE
        lda CUR+MO_FLAGS
        ora #MF_JUST_ATTACKED
        sta CUR+MO_FLAGS
        rts
@walk:  SUBI32 CUR+MO_MOVECNT, CUR+MO_MOVECNT, 1
        lda CUR+MO_MOVECNT+3
        bmi @ncd
        jsr monster_move
        bcs @act
@ncd:   jsr new_chase_dir
@act:   CINFO MI_ACTIVESOUND, 1
        lda infov
        beq :+
        jsr p_random
        cmp #3
        bcs :+
        CINFO MI_ACTIVESOUND, 1
        lda infov
        jsr sound_cur
:       rts

; P_CheckMeleeRange -> carry
check_melee_range:
        jsr tgt_load
        bcs :+
        rts
:       jsr tgt_dist
        TINFO TGT+MO_TYPE, MI_RADIUS, 4
        ADDI32 en_t, infov, MELEERANGE-20*FRACUNIT
        BLT32 mr, en_t, :+
        clc
        rts
:       jmp sees_target

; P_CheckMissileRange -> carry
check_missile_range:
        jsr sees_target
        bcs :+
        rts
:       lda CUR+MO_FLAGS
        and #MF_JUST_HURT
        beq :+
        lda CUR+MO_FLAGS
        and #<~MF_JUST_HURT
        sta CUR+MO_FLAGS
        sec
        rts
:       ISZ32 CUR+MO_REACT
        beq :+
        clc
        rts
:       jsr tgt_load
        jsr tgt_dist
        SUBI32 en_dist, mr, 64*FRACUNIT
        CINFO MI_MELEESTATE, 2
        ISZ16 infov
        bne :+
        SUBI32 en_dist, en_dist, 128*FRACUNIT
:       FTOI en_dist, en_dist
        lda CUR+MO_TYPE
        cmp #MT_ARCH_VILE
        bne :+
        SCMPI32 en_dist, 14*64+1
        bmi @cap
        clc
        rts
:       cmp #MT_REVENANT
        bne :+
        SCMPI32 en_dist, 196
        bpl @half
        clc
        rts
:       cmp #MT_CYBERDEMON
        beq @half
        cmp #MT_SPIDER_MASTERMIND
        beq @half
        cmp #MT_LOST_SOUL
        bne @cap
@half:  ASR32 en_dist
@cap:   SCMPI32 en_dist, 201
        bmi :+
        LDI32 en_dist, 200
:       lda CUR+MO_TYPE
        cmp #MT_CYBERDEMON
        bne :+
        SCMPI32 en_dist, 161
        bmi :+
        LDI32 en_dist, 160
:       jsr p_random
        sta en_t
        lda #0
        sta en_t+1
        sta en_t+2
        sta en_t+3
        BLT32 en_t, en_dist, :+
        sec
        rts
:       clc
        rts

; direction step tables (speed * these, plain multiplication)
xspeed_t: .dword FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000
yspeed_t: .dword 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000
opposite_t: .byte 4, 5, 6, 7, 0, 1, 2, 3, 8
diags_t:  .byte 3, 1, 5, 7

; en_dx/en_dy = speed * step of direction CUR+MO_MOVEDIR
dir_step:
        CINFO MI_SPEED, 4
        lda CUR+MO_MOVEDIR
        asl
        asl
        tax
        ldy #0
:       lda xspeed_t,x
        sta mb,y
        inx
        iny
        cpy #4
        bne :-
        MOV32 ma, infov
        jsr imul32
        MOV32 en_dx, mr
        lda CUR+MO_MOVEDIR
        asl
        asl
        tax
        ldy #0
:       lda yspeed_t,x
        sta mb,y
        inx
        iny
        cpy #4
        bne :-
        MOV32 ma, infov
        jsr imul32
        MOV32 en_dy, mr
        rts

; P_Move -> carry
monster_move:
        lda CUR+MO_MOVEDIR
        cmp #8
        bne :+
        clc
        rts
:       bcc :+
        FATAL 20
:       jsr dir_step
        MOV16 tm_id, curid
        ADD32 tm_x, CUR+MO_X, en_dx
        ADD32 tm_y, CUR+MO_Y, en_dy
        jsr try_move
        bcc @blk
        lda CUR+MO_FLAGS+2
        and #<~(MF_ADJUSTING_HEIGHT >> 16)
        sta CUR+MO_FLAGS+2
        lda CUR+MO_FLAGS+1
        and #>MF_FLOATS
        bne :+
        MOV32 CUR+MO_Z, CUR+MO_FLOORZ
:       sec
        rts
@blk:   lda CUR+MO_FLAGS+1
        and #>MF_FLOATS
        beq @sp
        lda floatok
        beq @sp
        BLT32 CUR+MO_Z, tmfloorz, @up
        SUBI32 CUR+MO_Z, CUR+MO_Z, FLOATSPEED
        jmp :+
@up:    ADDI32 CUR+MO_Z, CUR+MO_Z, FLOATSPEED
:       lda CUR+MO_FLAGS+2
        ora #<(MF_ADJUSTING_HEIGHT >> 16)
        sta CUR+MO_FLAGS+2
        sec
        rts
@sp:    lda numspechit+1
        bmi :+                     ; (negative count: treated as none)
        ISZ16 numspechit
        bne :++
:       clc
        rts
:       lda #DI_NODIR
        sta CUR+MO_MOVEDIR
        lda #0
        sta en_i                   ; good
@ul:    ISZ16 numspechit
        php
        DEC16 numspechit
        plp
        beq @ue
        lda numspechit
        cmp #64
        bcs @ul
        asl
        tax
        lda spechit,x
        sta us_line
        lda spechit+1,x
        sta us_line+1
        MOV16 us_thing, curid
        lda #0
        sta us_side
        lda en_i
        pha
        jsr use_special_line
        pla
        bcc :+
        lda #1
:       sta en_i
        jmp @ul
@ue:    lda en_i
        cmp #1
        rts                        ; carry set iff good

; P_TryWalk -> carry
try_walk:
        jsr monster_move
        bcs :+
        rts
:       jsr p_random
        and #15
        sta CUR+MO_MOVECNT
        lda #0
        sta CUR+MO_MOVECNT+1
        sta CUR+MO_MOVECNT+2
        sta CUR+MO_MOVECNT+3
        sec
        rts
; try direction A
try_dir:
        sta CUR+MO_MOVEDIR
        jmp try_walk

; P_NewChaseDir
new_chase_dir:
        jsr tgt_load
        bcs :+
        FATAL 21
:       lda CUR+MO_MOVEDIR
        sta en_old
        tax
        lda opposite_t,x
        sta en_turn
        SUB32 en_dx, TGT+MO_X, CUR+MO_X
        SUB32 en_dy, TGT+MO_Y, CUR+MO_Y
        lda #DI_NODIR
        sta en_d1
        sta en_d2
        SCMPI32 en_dx, 10*FRACUNIT+1
        bmi :+
        lda #0
        sta en_d1
        jmp :++
:       SCMPI32 en_dx, -10*FRACUNIT
        bpl :+
        lda #4
        sta en_d1
:       SCMPI32 en_dy, -10*FRACUNIT
        bpl :+
        lda #6
        sta en_d2
        jmp :++
:       SCMPI32 en_dy, 10*FRACUNIT+1
        bmi :+
        lda #2
        sta en_d2
:       lda en_d1
        cmp #DI_NODIR
        beq @str
        lda en_d2
        cmp #DI_NODIR
        beq @str
        ; diags[((dy<0)<<1) + (dx>0)]
        ldx #0
        lda en_dy+3
        bpl :+
        ldx #2
:       SCMPI32 en_dx, 1
        bmi :+
        inx
:       lda diags_t,x
        sta CUR+MO_MOVEDIR
        cmp en_turn
        beq @str
        jsr try_walk
        bcc @str
        rts
@str:   jsr p_random
        cmp #201
        bcs @swap
        MOV32 en_t, en_dx
        lda en_t+3
        bpl :+
        NEG32 en_t
:       MOV32 en_t2, en_dy
        lda en_t2+3
        bpl :+
        NEG32 en_t2
:       BGT32 en_t2, en_t, @swap
        jmp @ns
@swap:  lda en_d1
        ldx en_d2
        sta en_d2
        stx en_d1
@ns:    lda en_d1
        cmp en_turn
        bne :+
        lda #DI_NODIR
        sta en_d1
:       lda en_d2
        cmp en_turn
        bne :+
        lda #DI_NODIR
        sta en_d2
:       lda en_d1
        cmp #DI_NODIR
        beq :+
        jsr try_dir
        bcc :+
        rts
:       lda en_d2
        cmp #DI_NODIR
        beq :+
        jsr try_dir
        bcc :+
        rts
:       lda en_old
        cmp #DI_NODIR
        beq :+
        jsr try_dir
        bcc :+
        rts
:       jsr p_random
        and #1
        beq @down
        lda #0
        sta en_i
@up:    lda en_i
        cmp en_turn
        beq :+
        jsr try_dir
        bcc :+
        rts
:       inc en_i
        lda en_i
        cmp #8
        bne @up
        jmp @back
@down:  lda #7
        sta en_i
@dl:    lda en_i
        cmp en_turn
        beq :+
        jsr try_dir
        bcc :+
        rts
:       dec en_i
        bpl @dl
@back:  lda en_turn
        cmp #DI_NODIR
        beq :+
        jsr try_dir
        bcc :+
        rts
:       lda #DI_NODIR
        sta CUR+MO_MOVEDIR
        rts

; ---------------------------------------------------------------------------
; attacks
; ---------------------------------------------------------------------------
A_face_target:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr tgt_load
        lda CUR+MO_FLAGS
        and #<~MF_AMBUSH
        sta CUR+MO_FLAGS
        SUB32 ang_x, TGT+MO_X, CUR+MO_X
        SUB32 ang_y, TGT+MO_Y, CUR+MO_Y
        jsr point_to_angle
        MOV32 CUR+MO_ANGLE, ang_r
        lda TGT+MO_FLAGS+2
        and #<(MF_SHADOWED >> 16)
        beq :+
        lda #21
        jsr spread
        ADD32 CUR+MO_ANGLE, CUR+MO_ANGLE, mo_tmp
:       rts

; aim along CUR's angle over gun range -> en_slope
mon_aim:
        MOV16 am_src, curid
        MOV32 am_ang, CUR+MO_ANGLE
        LDI32 am_range, MISSILERANGE
        jsr aim_line_attack
        MOV32 en_slope, am_slope
        rts
; one monster bullet: angle = CUR angle + spread 20, damage roll 5 x 3
mon_bullet:
        lda #20
        jsr spread
        ADD32 am_ang, CUR+MO_ANGLE, mo_tmp
        jsr p_random
        ldx #0
:       cmp #5
        bcc :+
        sbc #5
        bcs :-
:       clc
        adc #1
        sta en_t
        asl
        adc en_t
        sta la_damage
        lda #0
        sta la_damage+1
        sta la_damage+2
        sta la_damage+3
        MOV16 am_src, curid
        LDI32 am_range, MISSILERANGE
        MOV32 am_slope, en_slope
        jmp line_attack

A_zombieman_shot:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr mon_aim
        SND sfx_pistol
        jmp mon_bullet
A_shotgun_guy_shot:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       SND sfx_shotgn
        jsr A_face_target
        jsr mon_aim
        jsr mon_bullet
        jsr mon_bullet
        jmp mon_bullet
A_chaingunner_shot:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       SND sfx_shotgn
        jsr A_face_target
        jsr mon_aim
        jmp mon_bullet

A_chaingunner_keeps_firing:
        lda #40
        bne refire_common
A_mastermind_keeps_firing:
        lda #10
refire_common:
        sta en_i
        jsr A_face_target
        jsr p_random
        cmp en_i
        bcs :+
        rts
:       jsr tgt_load
        bcc @see
        lda TGT+MO_HEALTH+3
        bmi @see
        ISZ32 TGT+MO_HEALTH
        beq @see
        jsr sees_target
        bcc @see
        rts
@see:   CUR_INFO_STATE MI_SEESTATE
        rts

; damage the target by A (amount, < 256) with CUR as cause and attacker
melee_hit:
        sta dm_amount
        lda #0
        sta dm_amount+1
        sta dm_amount+2
        sta dm_amount+3
        MOV16 dm_target, CUR+MO_TARGET
        MOV16 dm_inflictor, curid
        MOV16 dm_source, curid
        jmp damage_mobj
; A = roll n (1..n) from one draw: (P_Random % n) + 1
roll:
        sta en_i
        jsr p_random
:       cmp en_i
        bcc :+
        sbc en_i
        bcs :-
:       clc
        adc #1
        rts
; launch missile type A at the target
mon_missile:
        sta sp_type
        MOV16 sm_src, curid
        MOV16 sm_dst, CUR+MO_TARGET
        jmp spawn_missile

A_imp_attack:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr check_melee_range
        bcc :+
        SND sfx_claw
        lda #8
        jsr roll
        sta en_t
        asl
        adc en_t
        jmp melee_hit
:       lda #MT_IMP_SHOT
        jmp mon_missile
A_demon_bite:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr check_melee_range
        bcs :+
        rts
:       lda #10
        jsr roll
        asl
        asl
        jmp melee_hit
A_cacodemon_attack:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr check_melee_range
        bcc :+
        lda #6
        jsr roll
        jsr times10
        jmp melee_hit
:       lda #MT_CACODEMON_SHOT
        jmp mon_missile
times10:
        sta en_t
        asl
        asl
        adc en_t
        asl
        rts
A_baron_attack:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr check_melee_range
        bcc :+
        SND sfx_claw
        lda #8
        jsr roll
        jsr times10
        jmp melee_hit
:       lda #MT_BARON_SHOT
        jmp mon_missile
A_cyberdemon_rocket:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        lda #MT_ROCKET
        jmp mon_missile
A_arachnotron_shot:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        lda #MT_ARACHNOTRON_SHOT
        jmp mon_missile
A_revenant_swing:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        SND sfx_skeswg
        rts
A_revenant_punch:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr check_melee_range
        bcs :+
        rts
:       lda #10
        jsr roll
        sta en_t
        asl
        adc en_t
        asl
        pha
        SND sfx_skepch
        pla
        jmp melee_hit

A_revenant_launch:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        ADDI32 CUR+MO_Z, CUR+MO_Z, 16*FRACUNIT
        lda #MT_REVENANT_MISSILE
        jsr mon_missile
        SUBI32 CUR+MO_Z, CUR+MO_Z, 16*FRACUNIT
        MOV16 en_mo, spawned
        OGET en_buf, en_mo, MO_X, 8
        OGET en_t, en_mo, MO_MOMX, 8
        ADD32 en_buf, en_buf, en_t
        ADD32 en_buf+4, en_buf+4, en_t2
        OPUT en_mo, MO_X, 8, en_buf
        OPUT en_mo, MO_TRACER, 2, CUR+MO_TARGET
        rts

A_homing:
        lda gametic
        and #3
        beq :+
        rts
:       MOV32 sp_x, CUR+MO_X
        MOV32 sp_y, CUR+MO_Y
        MOV32 sp_z, CUR+MO_Z
        jsr spawn_puff
        SUB32 sp_x, CUR+MO_X, CUR+MO_MOMX
        SUB32 sp_y, CUR+MO_Y, CUR+MO_MOMY
        MOV32 sp_z, CUR+MO_Z
        lda #MT_SMOKE
        sta sp_type
        jsr spawn_mobj
        LDI32 en_t, FRACUNIT
        OPUT spawned, MO_MOMZ, 4, en_t
        jsr shorten_tics4
        ISZ16 CUR+MO_TRACER
        bne :+
        rts
:       RGET TGT, T_OBJ, CUR+MO_TRACER, 0, 128
        lda TGT+MO_HEALTH+3
        bmi :+
        ISZ32 TGT+MO_HEALTH
        bne :++
:       rts
:       SUB32 ang_x, TGT+MO_X, CUR+MO_X
        SUB32 ang_y, TGT+MO_Y, CUR+MO_Y
        jsr point_to_angle
        MOV32 en_ang, ang_r
        EQ32 en_ang, CUR+MO_ANGLE
        beq @mom
        SUB32 en_t, en_ang, CUR+MO_ANGLE
        UCMPI32 en_t, $80000001
        bcc @ccw
        SUBI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $0C000000
        SUB32 en_t, en_ang, CUR+MO_ANGLE
        UCMPI32 en_t, $80000000
        bcs @mom
        MOV32 CUR+MO_ANGLE, en_ang
        jmp @mom
@ccw:   ADDI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $0C000000
        SUB32 en_t, en_ang, CUR+MO_ANGLE
        UCMPI32 en_t, $80000001
        bcc @mom
        MOV32 CUR+MO_ANGLE, en_ang
@mom:   CINFO MI_SPEED, 4
        jsr cur_speed_mom
        SUB32 ma, TGT+MO_X, CUR+MO_X
        SUB32 mb, TGT+MO_Y, CUR+MO_Y
        jsr aprox_dist
        MOV32 ma, mr
        CINFO MI_SPEED, 4
        MOV32 mb, infov
        jsr idiv32
        SCMPI32 mr, 1
        bpl :+
        LDI32 mr, 1
:       MOV32 mb, mr
        ADDI32 ma, TGT+MO_Z, 40*FRACUNIT
        SUB32 ma, ma, CUR+MO_Z
        jsr idiv32
        BGE32 mr, CUR+MO_MOMZ, :+
        SUBI32 CUR+MO_MOMZ, CUR+MO_MOMZ, FRACUNIT/8
        rts
:       ADDI32 CUR+MO_MOMZ, CUR+MO_MOMZ, FRACUNIT/8
        rts

; CUR momx/momy = infov (speed) along CUR angle
cur_speed_mom:
        MOV32 ma, CUR+MO_ANGLE
        jsr angle_to_fine
        jsr fine_sincos
        FMUL CUR+MO_MOMX, infov, fcos
        FMUL CUR+MO_MOMY, infov, fsin
        rts

; spawned's tics -= P_Random()&3, at least 1
shorten_tics4:
        OGET en_t, spawned, MO_TICS, 2
        jsr p_random
        and #3
        sta en_t2
        sec
        lda en_t
        sbc en_t2
        sta en_t
        lda en_t+1
        sbc #0
        sta en_t+1
        bmi :+
        ora en_t
        bne :++
:       LDI16 en_t, 1
:       OPUT spawned, MO_TICS, 2, en_t
        rts

; ---- mancubus -----------------------------------------------------------------
A_mancubus_ready:
        jsr A_face_target
        SND sfx_manatk
        rts
; launch a mancubus shot at the target; then add en_ang to its angle (if en_i)
fat_shot:
        lda #MT_MANCUBUS_SHOT
        jsr mon_missile
        lda en_i
        bne :+
        rts
:       MOV16 en_mo, spawned
        OGET en_t, en_mo, MO_ANGLE, 4
        ADD32 en_t, en_t, en_ang
        OPUT en_mo, MO_ANGLE, 4, en_t
        MOV32 ma, en_t
        jsr angle_to_fine
        jsr fine_sincos
        TINFO #MT_MANCUBUS_SHOT, MI_SPEED, 4
        FMUL en_buf, infov, fcos
        FMUL en_buf+4, infov, fsin
        OPUT en_mo, MO_MOMX, 8, en_buf
        rts
A_mancubus_volley_1:
        jsr A_face_target
        ADDI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $08000000
        lda #0
        sta en_i
        jsr fat_shot
        inc en_i
        LDI32 en_ang, $08000000
        jmp fat_shot
A_mancubus_volley_2:
        jsr A_face_target
        SUBI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $08000000
        lda #0
        sta en_i
        jsr fat_shot
        inc en_i
        LDI32 en_ang, -$10000000
        jmp fat_shot
A_mancubus_volley_3:
        jsr A_face_target
        lda #1
        sta en_i
        LDI32 en_ang, -$04000000
        jsr fat_shot
        LDI32 en_ang, $04000000
        jmp fat_shot

; ---- lost soul / pain elemental ----------------------------------------------------
A_lost_soul_charge:
        jsr tgt_load
        bcs :+
        rts
:       lda CUR+MO_FLAGS+3
        ora #>(MF_CHARGING >> 16)
        sta CUR+MO_FLAGS+3
        CINFO MI_ATTACKSOUND, 1
        lda infov
        beq :+
        jsr sound_cur
:       jsr A_face_target
        LDI32 infov, 20*FRACUNIT
        jsr cur_speed_mom
        jsr tgt_dist
        MOV32 ma, mr
        LDI32 mb, 20*FRACUNIT
        jsr idiv32
        SCMPI32 mr, 1
        bpl :+
        LDI32 mr, 1
:       MOV32 mb, mr
        MOV32 ma, TGT+MO_HEIGHT
        ASR32 ma
        ADD32 ma, ma, TGT+MO_Z
        SUB32 ma, ma, CUR+MO_Z
        jsr idiv32
        MOV32 CUR+MO_MOMZ, mr
        rts

A_pain_elemental_attack:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        MOV32 en_ang, CUR+MO_ANGLE
        jmp pain_shoot_skull
A_pain_elemental_death:
        jsr A_become_passable
        ADDI32 en_ang, CUR+MO_ANGLE, ANG90
        jsr pain_shoot_skull
        ADDI32 en_ang, CUR+MO_ANGLE, ANG180
        jsr pain_shoot_skull
        ADDI32 en_ang, CUR+MO_ANGLE, ANG270
; spit a lost soul along en_ang
pain_shoot_skull:
        ; count lost souls
        lda #0
        sta en_cnt
        MOV16 en_mo, th_first
@cl:    ISZ16 en_mo
        beq @cd
        OGET en_buf, en_mo, 0, 3          ; kind, next
        lda en_buf
        cmp #K_MOBJ
        bne :+
        OGET en_buf+4, en_mo, MO_TYPE, 1
        lda en_buf+4
        cmp #MT_LOST_SOUL
        bne :+
        inc en_cnt
        bne :+
        dec en_cnt
:       MOV16 en_mo, en_buf+1
        jmp @cl
@cd:    lda en_cnt
        cmp #21
        bcc :+
        rts
:       ; prestep = 4 + 3*(r1 + r2)/2 (raw)
        CINFO MI_RADIUS, 4
        MOV32 en_t, infov
        TINFO #MT_LOST_SOUL, MI_RADIUS, 4
        ADD32 en_t, en_t, infov
        MOV32 en_t2, en_t
        ADD32 en_t, en_t, en_t
        ADD32 en_t, en_t, en_t2
        lda en_t+3
        bpl :+
        INC32 en_t
:       ASR32 en_t
        ADDI32 en_t, en_t, 4*FRACUNIT
        MOV32 ma, en_ang
        jsr angle_to_fine
        jsr fine_sincos
        FMUL sp_x, en_t, fcos
        ADD32 sp_x, sp_x, CUR+MO_X
        FMUL sp_y, en_t, fsin
        ADD32 sp_y, sp_y, CUR+MO_Y
        ADDI32 sp_z, CUR+MO_Z, 8*FRACUNIT
        lda #MT_LOST_SOUL
        sta sp_type
        jsr spawn_mobj
        MOV16 en_mo, spawned
        MOV16 tm_id, en_mo
        OGET tm_x, en_mo, MO_X, 8
        PUSHV en_ang, 4
        PUSHV en_mo, 2
        jsr try_move
        POPV en_mo, 2
        POPV en_ang, 4
        bcs :+
        MOV16 dm_target, en_mo
        MOV16 dm_inflictor, curid
        MOV16 dm_source, curid
        LDI32 dm_amount, 10000
        jmp damage_mobj
:       OPUT en_mo, MO_TARGET, 2, CUR+MO_TARGET
        lda en_mo
        ldx en_mo+1
        jsr cur_push
        jsr A_lost_soul_charge
        jmp cur_pop

; ---- death and pain ----------------------------------------------------------------
A_pain_sound:
        CINFO MI_PAINSOUND, 1
        lda infov
        beq :+
        jmp sound_cur
:       rts
A_become_passable:
        lda CUR+MO_FLAGS
        and #<~MF_SOLID
        sta CUR+MO_FLAGS
        rts
A_death_cry:
        CINFO MI_DEATHSOUND, 1
        lda infov
        bne :+
        rts
:       cmp #sfx_podth1
        bcc @pl
        cmp #sfx_podth3+1
        bcs @imp
        jsr p_random
        jsr mod3
        clc
        adc #sfx_podth1
        jmp @pl
@imp:   cmp #sfx_bgdth1
        bcc @pl
        cmp #sfx_bgdth2+1
        bcs @pl
        jsr p_random
        and #1
        clc
        adc #sfx_bgdth1
@pl:    ldx CUR+MO_TYPE
        cpx #MT_SPIDER_MASTERMIND
        beq :+
        cpx #MT_CYBERDEMON
        beq :+
        jmp sound_cur
:       jmp sound_full
A_gib_sound:
        SND sfx_slop
        rts
A_player_death_cry:
        SCMPI32 CUR+MO_HEALTH, -50
        bmi :+
        lda #sfx_pldeth
        jmp sound_cur
:       lda #sfx_pdiehi
        jmp sound_cur
A_explode:
        MOV16 bombspot, curid
        MOV16 bombsource, CUR+MO_TARGET
        LDI32 bombdamage, 128
        jmp radius_attack

; is there another object of CUR's type with health > 0?  carry set = yes
other_alive:
        MOV16 en_mo, th_first
@cl:    ISZ16 en_mo
        bne :+
        clc
        rts
:       OGET en_buf, en_mo, 0, 3
        lda en_buf
        cmp #K_MOBJ
        bne @n
        EQ16 en_mo, curid
        beq @n
        OGET en_buf+4, en_mo, MO_TYPE, 1
        lda en_buf+4
        cmp CUR+MO_TYPE
        bne @n
        OGET en_t, en_mo, MO_HEALTH, 4
        lda en_t+3
        bmi @n
        ISZ32 en_t
        beq @n
        sec
        rts
@n:     MOV16 en_mo, en_buf+1
        jmp @cl

A_last_boss:
        lda gamemap
        cmp #7
        bne @r
        lda CUR+MO_TYPE
        cmp #MT_MANCUBUS
        beq :+
        cmp #MT_ARACHNOTRON
        bne @r
:       lda pl_health+3
        bmi @r
        ISZ32 pl_health
        beq @r
        jsr other_alive
        bcs @r
        lda CUR+MO_TYPE
        cmp #MT_MANCUBUS
        bne :+
        LDI16 ev_tag, 666
        lda #FL_LOWER_TO_LOWEST
        jmp ev_do_floor
:       LDI16 ev_tag, 667
        lda #FL_RAISE_TO_TEXTURE
        jmp ev_do_floor
@r:     rts

A_last_Keen:
        jsr A_become_passable
        jsr other_alive
        bcc :+
        rts
:       LDI16 ev_tag, 666
        lda #DR_OPEN
        jmp ev_do_door

; ---- arch-vile ------------------------------------------------------------------
.segment "BSS"
vile_tx:  .res 4
vile_ty:  .res 4
corpsehit: .res 2
vile_buf: .res 16
.segment "CODE"
A_arch_vile_chase:
        lda CUR+MO_MOVEDIR
        cmp #DI_NODIR
        bne :+
        jmp A_chase
:       jsr dir_step
        ADD32 vile_tx, CUR+MO_X, en_dx
        ADD32 vile_ty, CUR+MO_Y, en_dy
        SUBI32 bx_left, vile_tx, 64*FRACUNIT
        ADDI32 bx_right, vile_tx, 64*FRACUNIT
        SUBI32 bx_bottom, vile_ty, 64*FRACUNIT
        ADDI32 bx_top, vile_ty, 64*FRACUNIT
        lda #0
        jsr cell_range
        LDI16 it_func, pit_vile_check
        lda #1
        jsr cells_iterate
        bcc :+
        jmp A_chase
:       ; raise corpsehit
        MOV16 en_mo, CUR+MO_TARGET
        MOV16 CUR+MO_TARGET, corpsehit
        jsr A_face_target
        MOV16 CUR+MO_TARGET, en_mo
        LDI16 sms_state, S_ARCH_VILE_HEAL_1
        MOV16 sms_id, curid
        jsr set_mobj_state
        MOV16 snd_org, corpsehit
        lda #sfx_slop
        jsr start_sound
        lda corpsehit
        ldx corpsehit+1
        jsr cur_push
        CINFO MI_RAISESTATE, 2
        lda infov
        ldx infov+1
        jsr cur_state_ax
        ASL32 CUR+MO_HEIGHT
        ASL32 CUR+MO_HEIGHT
        CINFO MI_FLAGS, 4
        MOV32 CUR+MO_FLAGS, infov
        CINFO MI_SPAWNHEALTH, 4
        MOV32 CUR+MO_HEALTH, infov
        CLR16 CUR+MO_TARGET
        jmp cur_pop

pit_vile_check:
        RGET vile_buf, T_OBJ, it_obj, MO_FLAGS, 4
        lda vile_buf+2
        and #<(MF_CORPSE >> 16)
        jeq @go
        OGET vile_buf, it_obj, MO_TICS, 2
        lda vile_buf
        and vile_buf+1
        cmp #$ff
        jne @go
        OGET vile_buf, it_obj, MO_TYPE, 1
        TINFO vile_buf, MI_RAISESTATE, 2
        ISZ16 infov
        jeq @go
        TINFO vile_buf, MI_RADIUS, 4
        ADDI32 vile_buf+4, infov, 20*FRACUNIT
        OGET vile_buf+8, it_obj, MO_X, 8
        SUB32 en_t, vile_buf+8, vile_tx
        lda en_t+3
        bpl :+
        NEG32 en_t
:       JGT32 en_t, vile_buf+4, @go
        SUB32 en_t, vile_buf+12, vile_ty
        lda en_t+3
        bpl :+
        NEG32 en_t
:       JGT32 en_t, vile_buf+4, @go
        MOV16 corpsehit, it_obj
        CLR32 en_t
        CLR32 en_t2
        OPUT corpsehit, MO_MOMX, 8, en_t
        OGET en_t, corpsehit, MO_HEIGHT, 4
        MOV32 en_t2, en_t
        ASL32 en_t
        ASL32 en_t
        OPUT corpsehit, MO_HEIGHT, 4, en_t
        MOV16 tm_id, corpsehit
        OGET tm_x, corpsehit, MO_X, 8
        PUSHV en_t2, 4
        PUSHV corpsehit, 2
        jsr check_position
        POPV corpsehit, 2
        POPV en_t2, 4
        php
        OPUT corpsehit, MO_HEIGHT, 4, en_t2
        plp
        bcc @go
        clc                       ; found: stop
        rts
@go:    sec
        rts

A_arch_vile_start:
        SND sfx_vilatk
        rts
A_fire_starts:
        SND sfx_flamst
        jmp A_fire_follows
A_fire_follows_with_crackle:
        SND sfx_flame
A_fire_follows:
        ISZ16 CUR+MO_TRACER
        bne :+
        rts
:       MOV16 cs_t1, CUR+MO_TARGET
        MOV16 cs_t2, CUR+MO_TRACER
        jsr check_sight
        bcs :+
        rts
:       RGET TGT, T_OBJ, CUR+MO_TRACER, 0, 128
        MOV16 ul_id, curid
        jsr unset_thing_position
        MOV32 ma, TGT+MO_ANGLE
        jsr angle_to_fine
        jsr fine_sincos
        LDI32 en_t, 24*FRACUNIT
        FMUL CUR+MO_X, en_t, fcos
        ADD32 CUR+MO_X, CUR+MO_X, TGT+MO_X
        FMUL CUR+MO_Y, en_t, fsin
        ADD32 CUR+MO_Y, CUR+MO_Y, TGT+MO_Y
        MOV32 CUR+MO_Z, TGT+MO_Z
        MOV16 ul_id, curid
        jmp set_thing_position

A_arch_vile_mark:
        jsr tgt_load
        bcs :+
        rts
:       jsr A_face_target
        jsr tgt_load
        MOV32 sp_x, TGT+MO_X
        MOV32 sp_y, TGT+MO_X              ; original mistake: y = target x
        MOV32 sp_z, TGT+MO_Z
        lda #MT_ARCH_VILE_FIRE
        sta sp_type
        jsr spawn_mobj
        MOV16 CUR+MO_TRACER, spawned
        MOV16 en_mo, CUR+MO_TARGET
        MOV16 en_buf, curid
        lda spawned
        ldx spawned+1
        jsr cur_push
        MOV16 CUR+MO_TARGET, en_buf
        MOV16 CUR+MO_TRACER, en_mo
        jsr A_fire_follows
        jmp cur_pop

A_arch_vile_blast:
        ISZ16 CUR+MO_TARGET
        bne :+
        rts
:       jsr A_face_target
        jsr sees_target
        bcs :+
        rts
:       SND sfx_barexp
        lda #20
        jsr melee_hit
        jsr tgt_load
        TINFO TGT+MO_TYPE, MI_MASS, 4
        LDI32 ma, 1000*FRACUNIT
        MOV32 mb, infov
        jsr idiv32
        OPUT CUR+MO_TARGET, MO_MOMZ, 4, mr
        ISZ16 CUR+MO_TRACER
        bne :+
        rts
:       jsr tgt_load
        MOV32 ma, CUR+MO_ANGLE
        jsr angle_to_fine
        jsr fine_sincos
        LDI32 en_t, 24*FRACUNIT
        FMUL en_buf, en_t, fcos
        SUB32 en_buf, TGT+MO_X, en_buf
        FMUL en_buf+4, en_t, fsin
        SUB32 en_buf+4, TGT+MO_Y, en_buf+4
        OPUT CUR+MO_TRACER, MO_X, 8, en_buf
        MOV16 bombspot, CUR+MO_TRACER
        MOV16 bombsource, curid
        LDI32 bombdamage, 70
        jmp radius_attack

; ---- Icon of Sin -------------------------------------------------------------------
.segment "BSS"
braintargets: .res 64
numbraintargets: .res 1
braintargeton: .res 1
brain_easy: .res 1
.segment "CODE"
A_Icon_wakes:
        lda #0
        sta numbraintargets
        sta braintargeton
        MOV16 en_mo, th_first
@cl:    ISZ16 en_mo
        beq @d
        OGET en_buf, en_mo, 0, 3
        lda en_buf
        cmp #K_MOBJ
        bne @n
        OGET en_buf+4, en_mo, MO_TYPE, 1
        lda en_buf+4
        cmp #MT_CUBE_TARGET
        bne @n
        lda numbraintargets
        cmp #32
        bcs @n
        asl
        tax
        lda en_mo
        sta braintargets,x
        lda en_mo+1
        sta braintargets+1,x
        inc numbraintargets
@n:     MOV16 en_mo, en_buf+1
        jmp @cl
@d:     lda #sfx_bossit
        jmp sound_full
A_Icon_pain:
        lda #sfx_bospn
        jmp sound_full
A_Icon_ends_level:
        jmp exit_level

; one explosion rocket at sp_x, sp_y (draws: height, momz, duration)
brain_rocket:
        jsr p_random
        sta sp_z+2
        lda #0
        sta sp_z+3
        asl sp_z+2
        rol sp_z+3
        lda #128
        sta sp_z
        lda #0
        sta sp_z+1
        lda #MT_ROCKET
        sta sp_type
        jsr spawn_mobj
        jsr p_random
        sta en_t+1
        lda #0
        sta en_t
        sta en_t+2
        sta en_t+3
        asl en_t+1
        rol en_t+2
        OPUT spawned, MO_MOMZ, 4, en_t
        MOV16 sms_id, spawned
        LDI16 sms_state, S_ICON_EXPLOSION_1
        jsr set_mobj_state
        OGET en_t, spawned, MO_TICS, 2
        jsr p_random
        and #7
        sta en_t2
        sec
        lda en_t
        sbc en_t2
        sta en_t
        lda en_t+1
        sbc #0
        sta en_t+1
        bmi :+
        ora en_t
        bne :++
:       LDI16 en_t, 1
:       OPUT spawned, MO_TICS, 2, en_t
        rts

A_Icon_death_explosions:
        SUBI32 en_dx, CUR+MO_X, 196*FRACUNIT
        ADDI32 en_dy, CUR+MO_X, 320*FRACUNIT
@lp:    BGE32 en_dx, en_dy, @d
        MOV32 sp_x, en_dx
        SUBI32 sp_y, CUR+MO_Y, 320*FRACUNIT
        jsr brain_rocket
        ADDI32 en_dx, en_dx, 8*FRACUNIT
        jmp @lp
@d:     lda #sfx_bosdth
        jmp sound_full

A_Icon_explosion_again:
        jsr p_random
        sta en_t
        jsr p_random
        sta en_t+1
        ; (first - second) * 2048
        lda en_t
        sec
        sbc en_t+1
        sta en_buf
        lda #0
        sbc #0
        sta en_buf+1
        sta en_buf+2
        sta en_buf+3
        ldx #11
:       ASL32 en_buf
        dex
        bne :-
        ADD32 sp_x, CUR+MO_X, en_buf
        MOV32 sp_y, CUR+MO_Y
        jmp brain_rocket

A_spit_cube:
        lda brain_easy
        eor #1
        sta brain_easy
        lda gameskill
        cmp #2
        bcs :+
        lda brain_easy
        bne :+
        rts
:       lda numbraintargets
        bne :+
        rts
:       lda braintargeton
        asl
        tax
        lda braintargets,x
        sta sm_dst
        lda braintargets+1,x
        sta sm_dst+1
        inc braintargeton
        lda braintargeton
        cmp numbraintargets
        bcc :+
        lda #0
        sta braintargeton
:       MOV16 sm_src, curid
        lda #MT_SPAWN_CUBE
        sta sp_type
        jsr spawn_missile
        MOV16 en_mo, spawned
        OPUT en_mo, MO_TARGET, 2, sm_dst
        ; reaction = ((targ y - y) / momy) / state tics
        OGET en_t, sm_dst, MO_Y, 4
        SUB32 ma, en_t, CUR+MO_Y
        OGET mb, en_mo, MO_MOMY, 4
        jsr idiv32
        MOV32 ma, mr
        OGET en_t, en_mo, MO_STATE, 2
        RGET st_rec, T_STATE, en_t, 0, 8
        SEXT16 mb, st_rec+2
        jsr idiv32
        OPUT en_mo, MO_REACT, 4, mr
        lda #sfx_bospit
        jmp sound_full

A_cube_flies_with_sound:
        SND sfx_boscub
A_cube_flies:
        SUBI32 CUR+MO_REACT, CUR+MO_REACT, 1
        ISZ32 CUR+MO_REACT
        beq :+
        rts
:       OGET sp_x, CUR+MO_TARGET, MO_X, 12
        MOV32 en_buf, sp_x
        MOV32 en_buf+4, sp_y
        MOV32 en_buf+8, sp_z
        lda #MT_SPAWN_FIRE
        sta sp_type
        jsr spawn_mobj
        MOV16 snd_org, spawned
        lda #sfx_telept
        jsr start_sound
        jsr p_random
        ldx #0
:       cmp cube_r,x
        bcc :+
        inx
        cpx #10
        bne :-
:       lda cube_t,x
        sta sp_type
        MOV32 sp_x, en_buf
        MOV32 sp_y, en_buf+4
        MOV32 sp_z, en_buf+8
        jsr spawn_mobj
        MOV16 en_mo, spawned
        lda en_mo
        ldx en_mo+1
        jsr cur_push
        lda #1
        jsr look_for_players
        bcc :+
        CUR_INFO_STATE MI_SEESTATE
:       MOV16 tm_id, curid
        MOV32 tm_x, CUR+MO_X
        MOV32 tm_y, CUR+MO_Y
        jsr cur_pop
        jsr teleport_move
        lda curid
        ldx curid+1
        jmp remove_mobj
cube_r: .byte 50, 90, 120, 130, 160, 162, 172, 192, 222, 246
cube_t: .byte MT_IMP, MT_DEMON, MT_SPECTRE, MT_PAIN_ELEMENTAL, MT_CACODEMON, MT_ARCH_VILE
        .byte MT_REVENANT, MT_ARACHNOTRON, MT_MANCUBUS, MT_HELL_KNIGHT, MT_BARON
