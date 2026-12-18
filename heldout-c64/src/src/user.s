; ---------------------------------------------------------------------------
; user.s -- the player (chapter 04 §9) and the weapon pictures (chapter 07 §1-§3)
; ---------------------------------------------------------------------------
CF_NOCLIP = 1
CF_GODMODE = 2
CF_NOMOMENTUM = 4
WEAPONTOP = 32*FRACUNIT
WEAPONBOTTOM = 128*FRACUNIT

.segment "BSS"
; ---- player 0 --------------------------------------------------------------
pl_mo:          .res 2
pl_state:       .res 1
pl_health:      .res 4
pl_armorpoints: .res 4
pl_armortype:   .res 1
pl_powers:      .res 4*6
pl_cards:       .res 6
pl_backpack:    .res 1
pl_readyweapon: .res 1
pl_pendingweapon: .res 1
pl_weaponowned: .res 9
pl_ammo:        .res 8
pl_maxammo:     .res 8
pl_attackdown:  .res 1
pl_usedown:     .res 1
pl_cheats:      .res 1
pl_refire:      .res 4
pl_attacker:    .res 2
pl_damagecount: .res 4
pl_bonuscount:  .res 4
pl_extralight:  .res 1
pl_fixedcolormap: .res 1
pl_message:     .res 2
pl_didsecret:   .res 1
pl_viewz:       .res 4
pl_viewheight:  .res 4
pl_deltaviewheight: .res 4
pl_bob:         .res 4
ps_state:       .res 4          ; [2] weapon, flash
ps_tics:        .res 4
ps_sx:          .res 8
ps_sy:          .res 8
PL_RESET_END:
; kept across rebirth
pl_killcount:   .res 2
pl_itemcount:   .res 2
pl_secretcount: .res 2
; command of this tic
pl_cmd_fwd:     .res 1
pl_cmd_side:    .res 1
pl_cmd_turn:    .res 2
pl_cmd_buttons: .res 1
onground:       .res 1
ps_pos:         .res 1          ; picture whose action runs (0 weapon, 1 flash)
ps_stnum:       .res 2
ps_t:           .res 16
bfg_i:          .res 1
bfg_j:          .res 1
bulletslope:    .res 4
.segment "CODE"

; ---------------------------------------------------------------------------
; starting values (chapter 04 §7.4)
; ---------------------------------------------------------------------------
player_reborn:
        ldx #PL_RESET_END - pl_mo - 1
        lda #0
:       sta pl_mo,x
        dex
        bpl :-
        LDI32 pl_health, 100
        LDI16 pl_ammo, 50
        LDI16 pl_maxammo, 200
        LDI16 pl_maxammo+2, 50
        LDI16 pl_maxammo+4, 300
        LDI16 pl_maxammo+6, 50
        lda #1
        sta pl_weaponowned+wp_fist
        sta pl_weaponowned+wp_pistol
        sta pl_attackdown
        sta pl_usedown
        lda #wp_pistol
        sta pl_readyweapon
        sta pl_pendingweapon
        lda #PST_LIVE
        sta pl_state
        rts

; ---------------------------------------------------------------------------
; weapon pictures
; ---------------------------------------------------------------------------
; P_SetPsprite(ps_pos = A, state = ps_stnum)
set_psprite:
        sta ps_pos
        lda pl_mo
        ldx pl_mo+1
        jsr cur_push
        PUSHV ps_pos, 3
@lp:    lda ps_pos
        asl
        tax
        lda ps_stnum
        ora ps_stnum+1
        bne :+
        sta ps_state,x
        sta ps_state+1,x
        jmp @done
:       lda ps_stnum
        sta ps_state,x
        lda ps_stnum+1
        sta ps_state+1,x
        RGET st_rec, T_STATE, ps_stnum, 0, 8
        lda ps_pos
        asl
        tax
        lda st_rec+2
        sta ps_tics,x
        lda st_rec+3
        sta ps_tics+1,x
        lda st_rec+4
        beq @na
        jsr call_action
        POPV ps_pos, 3              ; (restore our picture number)
        PUSHV ps_pos, 3
        lda ps_pos
        asl
        tax
        lda ps_state,x
        ora ps_state+1,x
        beq @done
@na:    lda ps_pos
        asl
        tax
        lda ps_tics,x
        ora ps_tics+1,x
        bne @done
        ; next of the state it has now
        lda ps_state,x
        sta ps_t
        lda ps_state+1,x
        sta ps_t+1
        RGET st_rec, T_STATE, ps_t, 0, 8
        MOV16 ps_stnum, st_rec+5
        jmp @lp
@done:  POPV ps_pos, 3
        jmp cur_pop

; set picture A to state in A/X... helpers
.macro SETPSP pos, st
        LDI16 ps_stnum, st
        lda #pos
        jsr set_psprite
.endmacro
; weapon picture to a state from a per-weapon table (lo/hi) of the ready weapon
.macro SETPSP_TAB tlo, thi
        ldx pl_readyweapon
        lda tlo,x
        sta ps_stnum
        lda thi,x
        sta ps_stnum+1
        lda #0
        jsr set_psprite
.endmacro

; P_MovePsprites
move_psprites:
        lda #0
        jsr @one
        lda #1
        jsr @one
        MOV32 ps_sx+4, ps_sx
        MOV32 ps_sy+4, ps_sy
        rts
@one:   sta ps_t+4
        asl
        tax
        lda ps_state,x
        ora ps_state+1,x
        beq @r
        lda ps_tics,x
        and ps_tics+1,x
        cmp #$ff
        beq @r
        lda ps_tics,x
        bne :+
        dec ps_tics+1,x
:       dec ps_tics,x
        lda ps_tics,x
        ora ps_tics+1,x
        bne @r
        lda ps_state,x
        sta ps_t
        lda ps_state+1,x
        sta ps_t+1
        RGET st_rec, T_STATE, ps_t, 0, 8
        MOV16 ps_stnum, st_rec+5
        lda ps_t+4
        jmp set_psprite
@r:     rts

; P_SetupPsprites
setup_psprites:
        lda #0
        sta ps_state
        sta ps_state+1
        sta ps_state+2
        sta ps_state+3
        lda pl_readyweapon
        sta pl_pendingweapon
; P_BringUpWeapon
bring_up_weapon:
        lda pl_pendingweapon
        cmp #wp_nochange
        bne :+
        lda pl_readyweapon
        sta pl_pendingweapon
:       cmp #wp_chainsaw
        bne :+
        lda #sfx_sawup
        jsr sound_pl
:       ldx pl_pendingweapon
        lda wp_upstate_lo,x
        sta ps_stnum
        lda wp_upstate_hi,x
        sta ps_stnum+1
        lda #wp_nochange
        sta pl_pendingweapon
        LDI32 ps_sy, WEAPONBOTTOM
        lda #0
        jmp set_psprite

drop_weapon:
        SETPSP_TAB wp_downstate_lo, wp_downstate_hi
        rts

; P_CheckAmmo -> carry
check_ammo:
        ldx pl_readyweapon
        lda wp_ammo,x
        cmp #am_noammo
        jeq @ok
        asl
        tay
        lda #1
        cpx #wp_bfg
        bne :+
        lda #40
:       cpx #wp_supershotgun
        bne :+
        lda #2
:       sta ps_t
        lda pl_ammo+1,y
        jne @ok
        lda pl_ammo,y
        cmp ps_t
        bcs @ok
        ; choose a new weapon
        ldx #wp_plasma
        lda pl_weaponowned+wp_plasma
        beq :+
        lda pl_ammo+4
        ora pl_ammo+5
        bne @set
:       ldx #wp_supershotgun
        lda pl_weaponowned+wp_supershotgun
        beq :+
        lda pl_ammo+3
        bne @set
        lda pl_ammo+2
        cmp #3
        bcs @set
:       ldx #wp_chaingun
        lda pl_weaponowned+wp_chaingun
        beq :+
        lda pl_ammo
        ora pl_ammo+1
        bne @set
:       ldx #wp_shotgun
        lda pl_weaponowned+wp_shotgun
        beq :+
        lda pl_ammo+2
        ora pl_ammo+3
        bne @set
:       ldx #wp_pistol
        lda pl_ammo
        ora pl_ammo+1
        bne @set
        ldx #wp_chainsaw
        lda pl_weaponowned+wp_chainsaw
        bne @set
        ldx #wp_missile
        lda pl_weaponowned+wp_missile
        beq :+
        lda pl_ammo+6
        ora pl_ammo+7
        bne @set
:       ldx #wp_bfg
        lda pl_weaponowned+wp_bfg
        beq :+
        lda pl_ammo+5
        bne @set
        lda pl_ammo+4
        cmp #41
        bcs @set
:       ldx #wp_fist
@set:   stx pl_pendingweapon
        jsr drop_weapon
        clc
        rts
@ok:    sec
        rts

; P_FireWeapon
fire_weapon:
        jsr check_ammo
        bcs :+
        rts
:       MOV16 sms_id, pl_mo
        LDI16 sms_state, S_PLAYER_ATTACK_1
        jsr set_mobj_state
        SETPSP_TAB wp_atkstate_lo, wp_atkstate_hi
        jmp noise_alert

; ---- weapon actions (CUR = player's body) ------------------------------------
A_weapon_ready:
        lda CUR+MO_STATE+1
        bne :+
        lda CUR+MO_STATE
        cmp #S_PLAYER_ATTACK_1
        beq @pl
        cmp #S_PLAYER_ATTACK_2
        bne :+
@pl:    MOV16 sms_id, pl_mo
        LDI16 sms_state, S_PLAYER
        jsr set_mobj_state
:       lda pl_readyweapon
        cmp #wp_chainsaw
        bne :+
        lda ps_state+1
        bne :+
        lda ps_state
        cmp #S_CHAINSAW_READY
        bne :+
        lda #sfx_sawidl
        jsr sound_pl
:       lda pl_pendingweapon
        cmp #wp_nochange
        bne @low
        ISZ32 pl_health
        bne :+
@low:   jmp drop_weapon
:       lda pl_cmd_buttons
        and #BT_ATTACK
        beq @nofire
        lda pl_attackdown
        beq @fire
        lda pl_readyweapon
        cmp #wp_missile
        beq @bob
        cmp #wp_bfg
        beq @bob
@fire:  lda #1
        sta pl_attackdown
        jmp fire_weapon
@nofire:
        lda #0
        sta pl_attackdown
@bob:   ; angle = (128*leveltime) & 8191
        lda leveltime
        sta fa_idx+1
        lda #0
        lsr fa_idx+1
        ror
        sta fa_idx
        lda fa_idx+1
        and #$1f
        sta fa_idx+1
        jsr fine_cos
        FMUL ps_sx, pl_bob, fcos
        ADDI32 ps_sx, ps_sx, FRACUNIT
        lda fa_idx+1
        and #$0f
        sta fa_idx+1
        jsr fine_sin
        FMUL ps_sy, pl_bob, fsin
        ADDI32 ps_sy, ps_sy, WEAPONTOP
        rts

A_refire:
        lda pl_cmd_buttons
        and #BT_ATTACK
        beq @no
        lda pl_pendingweapon
        cmp #wp_nochange
        bne @no
        ISZ32 pl_health
        beq @no
        INC32 pl_refire
        jmp fire_weapon
@no:    CLR32 pl_refire
        jmp check_ammo

A_check_reload:
        jmp check_ammo

A_lower_weapon:
        lda ps_pos
        asl
        asl
        tax
        clc
        lda ps_sy+2,x
        adc #6
        sta ps_sy+2,x
        bcc :+
        inc ps_sy+3,x
:       SCMPI32 ps_sy, WEAPONBOTTOM
        bpl :+
        rts
:       lda pl_state
        cmp #PST_DEAD
        bne :+
        LDI32 ps_sy, WEAPONBOTTOM
        rts
:       ISZ32 pl_health
        bne :+
        SETPSP 0, 0
        rts
:       lda pl_pendingweapon
        sta pl_readyweapon
        jmp bring_up_weapon

A_raise_weapon:
        SUBI32 ps_sy, ps_sy, 6*FRACUNIT
        SCMPI32 ps_sy, WEAPONTOP+1
        bmi :+
        rts
:       LDI32 ps_sy, WEAPONTOP
        SETPSP_TAB wp_readystate_lo, wp_readystate_hi
        rts

A_gun_flash:
        MOV16 sms_id, pl_mo
        LDI16 sms_state, S_PLAYER_ATTACK_2
        jsr set_mobj_state
flash_state:
        ldx pl_readyweapon
        lda wp_flashstate_lo,x
        sta ps_stnum
        lda wp_flashstate_hi,x
        sta ps_stnum+1
        lda #1
        jmp set_psprite

A_light_off:
        lda #0
        beq :+
A_light_1:
        lda #1
        bne :+
A_light_2:
        lda #2
:       sta pl_extralight
        rts

; ammo of the ready weapon -= A
use_ammo:
        sta ps_t
        ldx pl_readyweapon
        lda wp_ammo,x
        asl
        tax
        sec
        lda pl_ammo,x
        sbc ps_t
        sta pl_ammo,x
        bcs :+
        dec pl_ammo+1,x
:       rts

; P_BulletSlope
bullet_slope:
        MOV16 am_src, pl_mo
        MOV32 am_ang, CUR+MO_ANGLE
        LDI32 am_range, 16*64*FRACUNIT
        jsr aim_line_attack
        ISZ16 linetarget
        bne @r
        ADDI32 am_ang, am_ang, $04000000
        jsr aim_line_attack
        ISZ16 linetarget
        bne @r
        SUBI32 am_ang, am_ang, $08000000
        jsr aim_line_attack
@r:     MOV32 bulletslope, am_slope
        rts

; P_GunShot(A = accurate)
gun_shot:
        pha
        jsr p_random
        jsr mod3
        clc
        adc #1
        sta la_damage
        asl
        asl
        adc la_damage
        sta la_damage
        lda #0
        sta la_damage+1
        sta la_damage+2
        sta la_damage+3
        MOV32 am_ang, CUR+MO_ANGLE
        pla
        bne :+
        lda #18
        jsr spread
        ADD32 am_ang, am_ang, mo_tmp
:       MOV16 am_src, pl_mo
        LDI32 am_range, MISSILERANGE
        MOV32 am_slope, bulletslope
        jmp line_attack

; refire == 0 -> accurate
acc_flag:
        ISZ32 pl_refire
        beq :+
        lda #0
        rts
:       lda #1
        rts

.macro PL_ATK2
        MOV16 sms_id, pl_mo
        LDI16 sms_state, S_PLAYER_ATTACK_2
        jsr set_mobj_state
.endmacro

A_fire_pistol:
        lda #sfx_pistol
        jsr sound_pl
        PL_ATK2
        lda #1
        jsr use_ammo
        jsr flash_state
        jsr bullet_slope
        jsr acc_flag
        jmp gun_shot

A_fire_shotgun:
        lda #sfx_shotgn
        jsr sound_pl
        PL_ATK2
        lda #1
        jsr use_ammo
        jsr flash_state
        jsr bullet_slope
        lda #7
        sta bfg_j
:       lda #0
        jsr gun_shot
        dec bfg_j
        bne :-
        rts

A_fire_super_shotgun:
        lda #sfx_dshtgn
        jsr sound_pl
        PL_ATK2
        lda #2
        jsr use_ammo
        jsr flash_state
        jsr bullet_slope
        lda #20
        sta bfg_j
@lp:    jsr p_random
        jsr mod3
        clc
        adc #1
        sta la_damage
        asl
        asl
        adc la_damage
        sta la_damage
        lda #0
        sta la_damage+1
        sta la_damage+2
        sta la_damage+3
        lda #19
        jsr spread
        ADD32 am_ang, CUR+MO_ANGLE, mo_tmp
        lda #5
        jsr spread
        ADD32 am_slope, bulletslope, mo_tmp
        MOV16 am_src, pl_mo
        LDI32 am_range, MISSILERANGE
        jsr line_attack
        dec bfg_j
        bne @lp
        rts

A_fire_chaingun:
        lda #sfx_pistol
        jsr sound_pl
        ldx pl_readyweapon
        lda wp_ammo,x
        asl
        tax
        lda pl_ammo,x
        ora pl_ammo+1,x
        bne :+
        rts
:       PL_ATK2
        lda #1
        jsr use_ammo
        ; flash state + (psp state - S_CHAINGUN_FIRE_1)
        lda ps_pos
        asl
        tax
        lda ps_state,x
        sec
        sbc #<S_CHAINGUN_FIRE_1
        clc
        ldx pl_readyweapon
        adc wp_flashstate_lo,x
        sta ps_stnum
        lda wp_flashstate_hi,x
        adc #0
        sta ps_stnum+1
        lda #1
        jsr set_psprite
        jsr bullet_slope
        jsr acc_flag
        jmp gun_shot

A_open_super_shotgun:
        lda #sfx_dbopn
        jmp sound_pl
A_load_super_shotgun:
        lda #sfx_dbload
        jmp sound_pl
A_close_super_shotgun:
        lda #sfx_dbcls
        jsr sound_pl
        jmp A_refire
A_BFG_charge_sound:
        lda #sfx_bfg
        jmp sound_pl

A_fire_rocket:
        lda #1
        jsr use_ammo
        lda #MT_ROCKET
pl_missile:
        sta sp_type
        MOV16 sm_src, pl_mo
        jmp spawn_player_missile
A_fire_BFG:
        lda #40
        jsr use_ammo
        lda #MT_BFG_SHOT
        bne pl_missile
A_fire_plasma:
        lda #1
        jsr use_ammo
        jsr p_random
        and #1
        clc
        ldx pl_readyweapon
        adc wp_flashstate_lo,x
        sta ps_stnum
        lda wp_flashstate_hi,x
        adc #0
        sta ps_stnum+1
        lda #1
        jsr set_psprite
        lda #MT_PLASMA_SHOT
        bne pl_missile

; damage (P_Random%10+1)*2 into la_damage
melee_damage:
        jsr p_random
:       cmp #10
        bcc :+
        sbc #10
        bcs :-
:       clc
        adc #1
        asl
        sta la_damage
        lda #0
        sta la_damage+1
        sta la_damage+2
        sta la_damage+3
        rts

A_punch:
        jsr melee_damage
        ISZ32 pl_powers+4*pw_strength
        beq :+
        MOV32 ma, la_damage
        LDI32 mb, 10
        jsr imul32
        MOV32 la_damage, mr
:       lda #18
        jsr spread
        ADD32 am_ang, CUR+MO_ANGLE, mo_tmp
        LDI32 am_range, MELEERANGE
        MOV16 am_src, pl_mo
        jsr aim_line_attack
        jsr line_attack
        ISZ16 linetarget
        bne :+
        rts
:       lda #sfx_punch
        jsr sound_pl
        jsr angle_to_lt
        MOV32 CUR+MO_ANGLE, ang_r
        rts
; ang_r = angle from the player's body to linetarget
angle_to_lt:
        OGET ps_t, linetarget, MO_X, 8
        SUB32 ang_x, ps_t, CUR+MO_X
        SUB32 ang_y, ps_t+4, CUR+MO_Y
        jmp point_to_angle

A_saw:
        jsr melee_damage
        lda #18
        jsr spread
        ADD32 am_ang, CUR+MO_ANGLE, mo_tmp
        LDI32 am_range, MELEERANGE+1
        MOV16 am_src, pl_mo
        jsr aim_line_attack
        jsr line_attack
        ISZ16 linetarget
        bne :+
        lda #sfx_sawful
        jmp sound_pl
:       lda #sfx_sawhit
        jsr sound_pl
        jsr angle_to_lt
        SUB32 ps_t, ang_r, CUR+MO_ANGLE
        UCMPI32 ps_t, ANG180+1
        bcc @le
        UCMPI32 ps_t, $FCCCCCCD
        bcs :+
        ADDI32 CUR+MO_ANGLE, ang_r, $030C30C3
        jmp @fl
:       SUBI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $03333333
        jmp @fl
@le:    UCMPI32 ps_t, $03333334
        bcc :+
        SUBI32 CUR+MO_ANGLE, ang_r, $030C30C3
        jmp @fl
:       ADDI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $03333333
@fl:    lda CUR+MO_FLAGS
        ora #MF_JUST_ATTACKED
        sta CUR+MO_FLAGS
        rts

; BFG rays (object action, CUR = the BFG shot)
A_BFG_rays:
        lda #0
        sta bfg_i
@lp:    ; an = angle - ANG45 + 0x01999999 * i
        MOV16 am_src, CUR+MO_TARGET
        SUBI32 am_ang, CUR+MO_ANGLE, ANG45
        ldx bfg_i
        beq :++
:       ADDI32 am_ang, am_ang, $01999999
        dex
        bne :-
:       LDI32 am_range, 16*64*FRACUNIT
        jsr aim_line_attack
        ISZ16 linetarget
        jeq @next
        OGET ps_t, linetarget, MO_X, 12
        OGET ps_t+12, linetarget, MO_HEIGHT, 4
        MOV32 sp_x, ps_t
        MOV32 sp_y, ps_t+4
        MOV32 sp_z, ps_t+8
        MOV32 mo_tmp2, ps_t+12
        ASR32 mo_tmp2
        ASR32 mo_tmp2
        ADD32 sp_z, sp_z, mo_tmp2
        lda #MT_BFG_HIT
        sta sp_type
        jsr spawn_mobj
        lda #0
        sta dm_amount
        lda #15
        sta bfg_j
:       jsr p_random
        and #7
        sec
        adc dm_amount
        sta dm_amount
        dec bfg_j
        bne :-
        lda #0
        sta dm_amount+1
        sta dm_amount+2
        sta dm_amount+3
        MOV16 dm_target, linetarget
        MOV16 dm_inflictor, CUR+MO_TARGET
        MOV16 dm_source, CUR+MO_TARGET
        lda bfg_i
        pha
        jsr damage_mobj
        pla
        sta bfg_i
@next:  inc bfg_i
        lda bfg_i
        cmp #40
        jne @lp
        rts

; ---------------------------------------------------------------------------
; P_PlayerThink (chapter 04 §9.2)
; ---------------------------------------------------------------------------
player_think:
        lda pl_mo
        ldx pl_mo+1
        jsr cur_push
        jsr @think
        jmp cur_pop
@think: lda CUR+MO_FLAGS+1
        and #>~MF_NO_CLIPPING
        sta CUR+MO_FLAGS+1
        lda pl_cheats
        and #CF_NOCLIP
        beq :+
        lda CUR+MO_FLAGS+1
        ora #>MF_NO_CLIPPING
        sta CUR+MO_FLAGS+1
:       lda CUR+MO_FLAGS
        and #MF_JUST_ATTACKED
        beq :+
        lda #0
        sta pl_cmd_turn
        sta pl_cmd_turn+1
        sta pl_cmd_side
        lda #100
        sta pl_cmd_fwd
        lda CUR+MO_FLAGS
        and #<~MF_JUST_ATTACKED
        sta CUR+MO_FLAGS
:       lda pl_state
        cmp #PST_DEAD
        bne :+
        jmp death_think
:       ISZ32 CUR+MO_REACT
        beq :+
        SUBI32 CUR+MO_REACT, CUR+MO_REACT, 1
        jmp :++
:       jsr move_player
:       jsr calc_height
        RGET ps_t, T_SEC, CUR+MO_SECTOR, SC_SPECIAL, 2
        ISZ16 ps_t
        beq :+
        jsr player_in_special_sector
:       lda pl_cmd_buttons
        bpl :+
        lda #0
        sta pl_cmd_buttons
:       lda pl_cmd_buttons
        and #BT_CHANGE
        beq @use
        lda pl_cmd_buttons
        lsr
        lsr
        lsr
        and #7
        tax
        cpx #wp_fist
        bne :+
        lda pl_weaponowned+wp_chainsaw
        beq :+
        lda pl_readyweapon
        cmp #wp_chainsaw
        bne @saw
        ISZ32 pl_powers+4*pw_strength
        bne :+
@saw:   ldx #wp_chainsaw
:       cpx #wp_shotgun
        bne :+
        lda pl_weaponowned+wp_supershotgun
        beq :+
        lda pl_readyweapon
        cmp #wp_supershotgun
        beq :+
        ldx #wp_supershotgun
:       lda pl_weaponowned,x
        beq @use
        cpx pl_readyweapon
        beq @use
        stx pl_pendingweapon
@use:   lda pl_cmd_buttons
        and #BT_USE
        beq @nouse
        lda pl_usedown
        bne @psp
        jsr use_lines
        lda #1
        sta pl_usedown
        bne @psp
@nouse: lda #0
        sta pl_usedown
@psp:   jsr move_psprites
        ; powers
        ISZ32 pl_powers+4*pw_strength
        beq :+
        INC32 pl_powers+4*pw_strength
:       ldx #4*pw_invulnerability
        jsr dec_power
        ldx #4*pw_invisibility
        jsr dec_power
        bne :+
        bcc :+
        lda CUR+MO_FLAGS+2
        and #<~(MF_SHADOWED >> 16)
        sta CUR+MO_FLAGS+2
:       ldx #4*pw_infrared
        jsr dec_power
        ldx #4*pw_ironfeet
        jsr dec_power
        ldx #pl_damagecount-pl_powers
        jsr dec_power
        ldx #pl_bonuscount-pl_powers
        jsr dec_power
        ; fixed light table
        lda #0
        sta pl_fixedcolormap
        ISZ32 pl_powers+4*pw_invulnerability
        beq @ir
        ldx #4*pw_invulnerability
        jsr power_showing
        bcc :+
        lda #32
        sta pl_fixedcolormap
:       rts
@ir:    ISZ32 pl_powers+4*pw_infrared
        beq :+
        ldx #4*pw_infrared
        jsr power_showing
        bcc :+
        lda #1
        sta pl_fixedcolormap
:       rts

; decrement 32-bit counter pl_powers+X if not 0; carry set if it was decremented, Z set if now 0
dec_power:
        lda pl_powers,x
        ora pl_powers+1,x
        ora pl_powers+2,x
        ora pl_powers+3,x
        bne :+
        clc
        lda #1
        rts
:       lda pl_powers,x
        bne :+
        lda pl_powers+1,x
        bne :++
        dec pl_powers+2,x
:       dec pl_powers+1,x
:       dec pl_powers,x
        lda pl_powers,x
        ora pl_powers+1,x
        ora pl_powers+2,x
        ora pl_powers+3,x
        sec
        rts
; carry set if the power at X shows: > 128 tics left or (left & 8)
power_showing:
        lda pl_powers+1,x
        ora pl_powers+2,x
        ora pl_powers+3,x
        bne @y
        lda pl_powers,x
        cmp #129
        bcs @y
        and #8
        bne @y
        clc
        rts
@y:     sec
        rts

; P_MovePlayer
move_player:
        lda #0
        sta ps_t
        sta ps_t+1
        lda pl_cmd_turn
        sta ps_t+2
        lda pl_cmd_turn+1
        sta ps_t+3
        ADD32 CUR+MO_ANGLE, CUR+MO_ANGLE, ps_t
        jsr set_onground
        lda onground
        beq @st
        lda pl_cmd_fwd
        beq :+
        MOV32 ps_t, CUR+MO_ANGLE
        lda pl_cmd_fwd
        jsr thrust
:       lda pl_cmd_side
        beq @st
        SUBI32 ps_t, CUR+MO_ANGLE, ANG90
        lda pl_cmd_side
        jsr thrust
@st:    lda pl_cmd_fwd
        ora pl_cmd_side
        beq :+
        lda CUR+MO_STATE+1
        bne :+
        lda CUR+MO_STATE
        cmp #S_PLAYER
        bne :+
        MOV16 sms_id, curid
        LDI16 sms_state, S_PLAYER_CHASE_1
        jsr set_mobj_state
:       rts

; thrust along angle ps_t by A * 2048
thrust:
        sta ps_t+4
        ; move = A (signed) * 2048
        lda #0
        sta mo_tmp
        lda ps_t+4
        asl
        asl
        asl
        sta mo_tmp+1
        lda ps_t+4
        ldx #0
        cmp #$80
        bcc :+
        dex
:       stx mo_tmp+3
        lsr
        lsr
        lsr
        lsr
        lsr
        cpx #0
        beq :+
        ora #$f8
:       sta mo_tmp+2
        MOV32 ma, ps_t
        jsr angle_to_fine
        jsr fine_sincos
        FMUL mo_tmp2, mo_tmp, fcos
        ADD32 CUR+MO_MOMX, CUR+MO_MOMX, mo_tmp2
        FMUL mo_tmp2, mo_tmp, fsin
        ADD32 CUR+MO_MOMY, CUR+MO_MOMY, mo_tmp2
        rts

set_onground:
        ldx #1
        BLE32 CUR+MO_Z, CUR+MO_FLOORZ, :+
        dex
:       stx onground
        rts

; P_CalcHeight
calc_height:
        FMUL pl_bob, CUR+MO_MOMX, CUR+MO_MOMX
        FMUL mo_tmp, CUR+MO_MOMY, CUR+MO_MOMY
        ADD32 pl_bob, pl_bob, mo_tmp
        ASR32 pl_bob
        ASR32 pl_bob
        SCMPI32 pl_bob, MAXBOB+1
        bmi :+
        LDI32 pl_bob, MAXBOB
:       lda pl_cheats
        and #CF_NOMOMENTUM
        bne @air
        lda onground
        bne @gnd
@air:   ADD32 pl_viewz, CUR+MO_Z, pl_viewheight
        rts
@gnd:   lda pl_state
        cmp #PST_LIVE
        bne @bob
        ADD32 pl_viewheight, pl_viewheight, pl_deltaviewheight
        SCMPI32 pl_viewheight, VIEWHEIGHT+1
        bmi :+
        LDI32 pl_viewheight, VIEWHEIGHT
        CLR32 pl_deltaviewheight
:       SCMPI32 pl_viewheight, VIEWHEIGHT/2
        bpl :+
        LDI32 pl_viewheight, VIEWHEIGHT/2
        SCMPI32 pl_deltaviewheight, 1
        bpl :+
        LDI32 pl_deltaviewheight, 1
:       ISZ32 pl_deltaviewheight
        beq @bob
        ADDI32 pl_deltaviewheight, pl_deltaviewheight, FRACUNIT/4
        ISZ32 pl_deltaviewheight
        bne @bob
        LDI32 pl_deltaviewheight, 1
@bob:   ; bob = (pl_bob / 2) (x) finesine[(409 * leveltime) & 8191]
        LDI32 ma, 409
        MOV32 mb, leveltime
        jsr imul32
        lda mr
        sta fa_idx
        lda mr+1
        and #$1f
        sta fa_idx+1
        jsr fine_sin
        MOV32 mo_tmp, pl_bob
        lda mo_tmp+3
        bpl :+
        INC32 mo_tmp
:       ASR32 mo_tmp
        FMUL mo_tmp, mo_tmp, fsin
        ADD32 pl_viewz, CUR+MO_Z, pl_viewheight
        ADD32 pl_viewz, pl_viewz, mo_tmp
        SUBI32 mo_tmp, CUR+MO_CEILZ, 4*FRACUNIT
        BLE32 pl_viewz, mo_tmp, :+
        MOV32 pl_viewz, mo_tmp
:       rts

; P_DeathThink
death_think:
        jsr move_psprites
        SCMPI32 pl_viewheight, 6*FRACUNIT+1
        bmi :+
        SUBI32 pl_viewheight, pl_viewheight, FRACUNIT
:       SCMPI32 pl_viewheight, 6*FRACUNIT
        bpl :+
        LDI32 pl_viewheight, 6*FRACUNIT
:       CLR32 pl_deltaviewheight
        jsr set_onground
        jsr calc_height
        ISZ16 pl_attacker
        jeq @nod
        EQ16 pl_attacker, pl_mo
        beq @nod
        OGET ps_t, pl_attacker, MO_X, 8
        SUB32 ang_x, ps_t, CUR+MO_X
        SUB32 ang_y, ps_t+4, CUR+MO_Y
        jsr point_to_angle
        SUB32 ps_t, ang_r, CUR+MO_ANGLE
        UCMPI32 ps_t, $038E38E3
        bcc @face
        UCMPI32 ps_t, -$038E38E3+1
        bcs @face
        UCMPI32 ps_t, ANG180
        bcs :+
        ADDI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $038E38E3
        jmp @use
:       SUBI32 CUR+MO_ANGLE, CUR+MO_ANGLE, $038E38E3
        jmp @use
@face:  MOV32 CUR+MO_ANGLE, ang_r
@nod:   ldx #pl_damagecount-pl_powers
        jsr dec_power
@use:   lda pl_cmd_buttons
        and #BT_USE
        beq :+
        lda #PST_REBORN
        sta pl_state
:       rts
