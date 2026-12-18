; ---------------------------------------------------------------------------
; inter.s -- chapter 07 §4-§7: getting things, items, damage, death
; ---------------------------------------------------------------------------
.segment "BSS"
dm_target:    .res 2
dm_inflictor: .res 2
dm_source:    .res 2
dm_amount:    .res 4
; locals of damage_mobj (saved for nesting)
dl_tg:   .res 2
dl_inf:  .res 2
dl_src:  .res 2
dl_dmg:  .res 4
DL_SIZE = 10
dmb:     .res 16
dm_ang:  .res 4
dm_th:   .res 4
ts_special: .res 2
ts_toucher: .res 2
ts_buf:  .res 16
ts_snd:  .res 1
gv_n:    .res 2
ts_msg:  .res 2
gv_old:  .res 2
.segment "CODE"

; ---------------------------------------------------------------------------
; P_DamageMobj
; ---------------------------------------------------------------------------
damage_mobj:
        PUSHV dl_tg, DL_SIZE
        MOV16 dl_tg, dm_target
        MOV16 dl_inf, dm_inflictor
        MOV16 dl_src, dm_source
        MOV32 dl_dmg, dm_amount
        lda dl_tg
        ldx dl_tg+1
        jsr cur_push
        jsr damage_cur
        jsr cur_pop
        POPV dl_tg, DL_SIZE
        rts

damage_cur:
        lda CUR+MO_FLAGS
        and #MF_SHOOTABLE
        bne :+
        rts
:       lda CUR+MO_HEALTH+3
        bmi :+
        ISZ32 CUR+MO_HEALTH
        bne :++
:       rts
:       lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        beq :+
        CLR32 CUR+MO_MOMX
        CLR32 CUR+MO_MOMY
        CLR32 CUR+MO_MOMZ
:       lda CUR+MO_PLAYER
        beq :+
        lda gameskill
        bne :+
        ASR32 dl_dmg
:       ; ---- push
        ISZ16 dl_inf
        jeq @nopush
        lda CUR+MO_FLAGS+1
        and #>MF_NO_CLIPPING
        jne @nopush
        ISZ16 dl_src
        beq @push
        OGET dmb, dl_src, MO_PLAYER, 1
        lda dmb
        beq @push
        lda pl_readyweapon
        cmp #wp_chainsaw
        jeq @nopush
@push:  OGET dmb, dl_inf, MO_X, 12
        SUB32 ang_x, CUR+MO_X, dmb
        SUB32 ang_y, CUR+MO_Y, dmb+4
        jsr point_to_angle
        MOV32 dm_ang, ang_r
        ; thrust = damage * 819200 / mass
        MOV32 ma, dl_dmg
        LDI32 mb, 819200
        jsr imul32
        MOV32 ma, mr
        CINFO MI_MASS, 4
        MOV32 mb, infov
        jsr idiv32
        MOV32 dm_th, mr
        SCMPI32 dl_dmg, 40
        bpl @thr
        BLE32 dl_dmg, CUR+MO_HEALTH, @thr
        SUB32 dmb+12, CUR+MO_Z, dmb+8
        SCMPI32 dmb+12, 64*FRACUNIT+1
        bmi @thr
        jsr p_random
        and #1
        beq @thr
        lda dm_ang+3
        eor #$80
        sta dm_ang+3
        ASL32 dm_th
        ASL32 dm_th
@thr:   MOV32 ma, dm_ang
        jsr angle_to_fine
        jsr fine_sincos
        FMUL dmb, dm_th, fcos
        ADD32 CUR+MO_MOMX, CUR+MO_MOMX, dmb
        FMUL dmb, dm_th, fsin
        ADD32 CUR+MO_MOMY, CUR+MO_MOMY, dmb
@nopush:
        lda CUR+MO_PLAYER
        jeq @hp
        ; ---- player's part
        RGET dmb, T_SEC, CUR+MO_SECTOR, SC_SPECIAL, 2
        lda dmb
        cmp #11
        bne :+
        lda dmb+1
        bne :+
        BLT32 dl_dmg, CUR+MO_HEALTH, :+
        SUBI32 dl_dmg, CUR+MO_HEALTH, 1
:       SCMPI32 dl_dmg, 1000
        bpl @arm
        lda pl_cheats
        and #CF_GODMODE
        bne :+
        ISZ32 pl_powers+4*pw_invulnerability
        beq @arm
:       rts
@arm:   lda pl_armortype
        beq @hl
        MOV32 ma, dl_dmg
        LDI32 mb, 3
        lda pl_armortype
        cmp #1
        beq :+
        LDI32 mb, 2
:       jsr idiv32
        BGT32 pl_armorpoints, mr, :+
        MOV32 mr, pl_armorpoints
        lda #0
        sta pl_armortype
:       SUB32 pl_armorpoints, pl_armorpoints, mr
        SUB32 dl_dmg, dl_dmg, mr
@hl:    SUB32 pl_health, pl_health, dl_dmg
        lda pl_health+3
        bpl :+
        CLR32 pl_health
:       MOV16 pl_attacker, dl_src
        ADD32 pl_damagecount, pl_damagecount, dl_dmg
        SCMPI32 pl_damagecount, 101
        bmi @hp
        LDI32 pl_damagecount, 100
@hp:    SUB32 CUR+MO_HEALTH, CUR+MO_HEALTH, dl_dmg
        lda CUR+MO_HEALTH+3
        bmi @kill
        ISZ32 CUR+MO_HEALTH
        bne @pain
@kill:  jmp kill_cur
@pain:  jsr p_random
        sta dmb
        CINFO MI_PAINCHANCE, 2
        lda #0
        sta dmb+1
        sta dmb+2
        sta dmb+3
        BGE32 dmb, infov, @react
        lda CUR+MO_FLAGS+3
        and #>(MF_CHARGING >> 16)
        bne @react
        lda CUR+MO_FLAGS
        ora #MF_JUST_HURT
        sta CUR+MO_FLAGS
        CUR_INFO_STATE MI_PAINSTATE
@react: CLR32 CUR+MO_REACT
        ; revenge
        ISZ32 CUR+MO_THRESH
        beq :+
        lda CUR+MO_TYPE
        cmp #MT_ARCH_VILE
        bne @r
:       ISZ16 dl_src
        beq @r
        EQ16 dl_src, curid
        beq @r
        OGET dmb, dl_src, MO_TYPE, 1
        lda dmb
        cmp #MT_ARCH_VILE
        beq @r
        MOV16 CUR+MO_TARGET, dl_src
        LDI32 CUR+MO_THRESH, 100
        CINFO MI_SPAWNSTATE, 2
        EQ16 CUR+MO_STATE, infov
        bne @r
        CINFO MI_SEESTATE, 2
        ISZ16 infov
        beq @r
        CUR_INFO_STATE MI_SEESTATE
@r:     rts

; ---------------------------------------------------------------------------
; P_KillMobj(source = dl_src, target = CUR)
; ---------------------------------------------------------------------------
kill_cur:
        lda CUR+MO_FLAGS
        and #<~MF_SHOOTABLE
        sta CUR+MO_FLAGS
        lda CUR+MO_FLAGS+1
        and #>~MF_FLOATS
        sta CUR+MO_FLAGS+1
        lda CUR+MO_FLAGS+3
        and #<~(MF_CHARGING >> 24)
        sta CUR+MO_FLAGS+3
        lda CUR+MO_TYPE
        cmp #MT_LOST_SOUL
        beq :+
        lda CUR+MO_FLAGS+1
        and #>~MF_NO_GRAVITY
        sta CUR+MO_FLAGS+1
:       lda CUR+MO_FLAGS+2
        ora #<(MF_CORPSE >> 16)
        sta CUR+MO_FLAGS+2
        lda CUR+MO_FLAGS+1
        ora #>MF_CROSSES_LEDGES
        sta CUR+MO_FLAGS+1
        ASR32 CUR+MO_HEIGHT
        ASR32 CUR+MO_HEIGHT
        ; credit
        lda CUR+MO_FLAGS+2
        and #<(MF_COUNTS_AS_KILL >> 16)
        beq :+
        INC16 pl_killcount          ; single player: player 0 gets it in every case
:       lda CUR+MO_PLAYER
        beq @st
        lda CUR+MO_FLAGS
        and #<~MF_SOLID
        sta CUR+MO_FLAGS
        lda #PST_DEAD
        sta pl_state
        jsr drop_weapon
@st:    ; gib or normal death
        CINFO MI_SPAWNHEALTH, 4
        NEGTO32 dmb, infov
        BGE32 CUR+MO_HEALTH, dmb, @nd
        CINFO MI_XDEATHSTATE, 2
        ISZ16 infov
        beq @nd
        lda infov
        ldx infov+1
        jmp :+
@nd:    CINFO MI_DEATHSTATE, 2
        lda infov
        ldx infov+1
:       jsr cur_state_ax
        jsr p_random
        and #3
        sta dmb
        sec
        lda CUR+MO_TICS
        sbc dmb
        sta CUR+MO_TICS
        lda CUR+MO_TICS+1
        sbc #0
        sta CUR+MO_TICS+1
        bmi :+
        ora CUR+MO_TICS
        bne :++
:       LDI16 CUR+MO_TICS, 1
:       ; drops
        lda CUR+MO_TYPE
        ldx #MT_CLIP
        cmp #MT_ZOMBIEMAN
        beq @drop
        cmp #MT_SS_SOLDIER
        beq @drop
        ldx #MT_SHOTGUN_PICKUP
        cmp #MT_SHOTGUN_GUY
        beq @drop
        ldx #MT_CHAINGUN_PICKUP
        cmp #MT_CHAINGUNNER
        beq @drop
        rts
@drop:  stx sp_type
        MOV32 sp_x, CUR+MO_X
        MOV32 sp_y, CUR+MO_Y
        LDI32 sp_z, ONFLOORZ
        jsr spawn_mobj
        OGET dmb, spawned, MO_FLAGS, 4
        lda dmb+2
        ora #<(MF_DROPPED >> 16)
        sta dmb+2
        OPUT spawned, MO_FLAGS, 4, dmb
        rts

; ---------------------------------------------------------------------------
; giving things
; ---------------------------------------------------------------------------
clipammo_t: .byte 10, 4, 20, 1

; P_GiveAmmo(A = ammo, X = loads (0 = half)) -> carry
give_ammo:
        cmp #4
        bcc :+
        clc
        rts
:       sta ts_buf
        stx ts_buf+1
        asl
        tay
        lda pl_ammo,y
        cmp pl_maxammo,y
        bne :+
        lda pl_ammo+1,y
        cmp pl_maxammo+1,y
        bne :+
        clc
        rts
:       sty ts_buf+2
        ldx ts_buf
        lda clipammo_t,x
        ldx ts_buf+1
        bne :+
        lsr
        sta gv_n
        jmp @sk
:       sta ts_buf+3
        lda #0
        sta gv_n
:       clc
        adc ts_buf+3
        dex
        bne :-
        sta gv_n
@sk:    lda #0
        sta gv_n+1
        lda gameskill
        beq :+
        cmp #4
        bne :++
:       asl gv_n
        rol gv_n+1
:       ldy ts_buf+2
        lda pl_ammo,y
        sta gv_old
        lda pl_ammo+1,y
        sta gv_old+1
        clc
        lda pl_ammo,y
        adc gv_n
        sta pl_ammo,y
        lda pl_ammo+1,y
        adc gv_n+1
        sta pl_ammo+1,y
        ; clamp to max
        lda pl_maxammo,y
        cmp pl_ammo,y
        lda pl_maxammo+1,y
        sbc pl_ammo+1,y
        bcs :+
        lda pl_maxammo,y
        sta pl_ammo,y
        lda pl_maxammo+1,y
        sta pl_ammo+1,y
:       lda gv_old
        ora gv_old+1
        beq :+
        sec
        rts
:       lda ts_buf
        bne @sh
        lda pl_readyweapon
        bne @ok
        lda #wp_pistol
        ldx pl_weaponowned+wp_chaingun
        beq :+
        lda #wp_chaingun
:       sta pl_pendingweapon
@ok:    sec
        rts
@sh:    ldx #wp_shotgun
        cmp #am_shell
        beq @fp
        ldx #wp_plasma
        cmp #am_cell
        beq @fp
        ; rockets
        lda pl_readyweapon
        bne @ok
        ldx #wp_missile
        bne @own
@fp:    lda pl_readyweapon
        cmp #2
        bcs @ok
@own:   lda pl_weaponowned,x
        beq @ok
        stx pl_pendingweapon
        sec
        rts

; P_GiveWeapon(A = weapon, X = dropped) -> carry
give_weapon:
        sta ts_buf+4
        stx ts_buf+5
        lda #0
        sta ts_buf+6
        ldy ts_buf+4
        lda wp_ammo,y
        cmp #am_noammo
        beq @own
        ldx #2
        ldy ts_buf+5
        beq :+
        ldx #1
:       jsr give_ammo
        rol ts_buf+6
@own:   ldx ts_buf+4
        lda pl_weaponowned,x
        bne :+
        lda #1
        sta pl_weaponowned,x
        stx pl_pendingweapon
        sec
        rts
:       lda ts_buf+6
        lsr
        rts

; P_GiveBody(A = amount) -> carry
give_body:
        sta ts_buf
        SCMPI32 pl_health, 100
        bmi :+
        clc
        rts
:       clc
        lda pl_health
        adc ts_buf
        sta pl_health
        bcc :+
        inc pl_health+1
:       SCMPI32 pl_health, 101
        bmi :+
        LDI32 pl_health, 100
:       jsr body_health
        sec
        rts
; the body's health = player's health
body_health:
        OPUT pl_mo, MO_HEALTH, 4, pl_health
        rts

; P_GiveArmor(A = class) -> carry
give_armor:
        sta ts_buf
        ldx #100
        cmp #1
        beq :+
        ldx #200
:       stx ts_buf+1
        lda #0
        sta ts_buf+2
        sta ts_buf+3
        sta ts_buf+4
        lda ts_buf+1
        sta ts_buf+1
        SCMP32 pl_armorpoints, ts_buf+1
        bmi :+
        clc
        rts
:       lda ts_buf
        sta pl_armortype
        MOV32 pl_armorpoints, ts_buf+1
        sec
        rts

; P_GivePower(A = power) -> carry
give_power:
        tax
        asl
        asl
        tay
        cpx #pw_invulnerability
        bne :+
        lda #<1050
        ldx #>1050
        jmp @set
:       cpx #pw_invisibility
        bne :+
        OGET ts_buf, pl_mo, MO_FLAGS, 4
        lda ts_buf+2
        ora #<(MF_SHADOWED >> 16)
        sta ts_buf+2
        OPUT pl_mo, MO_FLAGS, 4, ts_buf
        ldy #4*pw_invisibility
        lda #<2100
        ldx #>2100
        jmp @set
:       cpx #pw_infrared
        bne :+
        lda #<4200
        ldx #>4200
        jmp @set
:       cpx #pw_ironfeet
        bne :+
        lda #<2100
        ldx #>2100
        jmp @set
:       cpx #pw_strength
        bne :+
        lda #100
        jsr give_body
        ldy #4*pw_strength
        lda #1
        ldx #0
        jmp @set
:       lda pl_powers,y
        ora pl_powers+1,y
        ora pl_powers+2,y
        ora pl_powers+3,y
        beq :+
        clc
        rts
:       lda #1
        ldx #0
@set:   sta pl_powers,y
        txa
        sta pl_powers+1,y
        lda #0
        sta pl_powers+2,y
        sta pl_powers+3,y
        sec
        rts

; ---------------------------------------------------------------------------
; P_TouchSpecialThing(ts_special, ts_toucher)
; ---------------------------------------------------------------------------
; item table: sprite, kind, parameter, sound(0 itemup 1 getpow 2 wpnup), text
IK_ARMOR = 0
IK_HBONUS = 1
IK_ABONUS = 2
IK_SOUL = 3
IK_MEGA = 4
IK_KEY = 5
IK_HEALTH = 6
IK_MEDI = 7
IK_POWER = 8
IK_BERSERK = 9
IK_AMMO = 10            ; param = ammo + 16*loads
IK_CLIP = 11
IK_BACKPACK = 12
IK_WEAPON = 13          ; param = weapon
IK_WEAPOND = 14         ; weapon, as placed or dropped
.macro ITEM spr, kind, par, snd, txt
        .byte spr, kind, par, snd
        .word txt
.endmacro
item_tab:
        ITEM SPR_ARM1, IK_ARMOR, 1, 0, txt_pickup_green_armor
        ITEM SPR_ARM2, IK_ARMOR, 2, 0, txt_pickup_blue_armor
        ITEM SPR_BON1, IK_HBONUS, 0, 0, txt_pickup_health_bonus
        ITEM SPR_BON2, IK_ABONUS, 0, 0, txt_pickup_armor_bonus
        ITEM SPR_SOUL, IK_SOUL, 0, 1, txt_pickup_soulsphere
        ITEM SPR_MEGA, IK_MEGA, 0, 1, txt_pickup_megasphere
        ITEM SPR_BKEY, IK_KEY, 0, 0, txt_pickup_blue_keycard
        ITEM SPR_YKEY, IK_KEY, 1, 0, txt_pickup_yellow_keycard
        ITEM SPR_RKEY, IK_KEY, 2, 0, txt_pickup_red_keycard
        ITEM SPR_BSKU, IK_KEY, 3, 0, txt_pickup_blue_skull_key
        ITEM SPR_YSKU, IK_KEY, 4, 0, txt_pickup_yellow_skull_key
        ITEM SPR_RSKU, IK_KEY, 5, 0, txt_pickup_red_skull_key
        ITEM SPR_STIM, IK_HEALTH, 10, 0, txt_pickup_stimpack
        ITEM SPR_MEDI, IK_MEDI, 25, 0, txt_pickup_medikit
        ITEM SPR_PINV, IK_POWER, pw_invulnerability, 1, txt_pickup_invulnerability
        ITEM SPR_PSTR, IK_BERSERK, pw_strength, 1, txt_pickup_berserk_pack
        ITEM SPR_PINS, IK_POWER, pw_invisibility, 1, txt_pickup_partial_invisibility
        ITEM SPR_SUIT, IK_POWER, pw_ironfeet, 1, txt_pickup_radiation_suit
        ITEM SPR_PMAP, IK_POWER, pw_allmap, 1, txt_pickup_computer_map
        ITEM SPR_PVIS, IK_POWER, pw_infrared, 1, txt_pickup_light_visor
        ITEM SPR_CLIP, IK_CLIP, am_clip, 0, txt_pickup_clip
        ITEM SPR_AMMO, IK_AMMO, am_clip+16*5, 0, txt_pickup_box_of_bullets
        ITEM SPR_ROCK, IK_AMMO, am_misl+16*1, 0, txt_pickup_rocket
        ITEM SPR_BROK, IK_AMMO, am_misl+16*5, 0, txt_pickup_box_of_rockets
        ITEM SPR_CELL, IK_AMMO, am_cell+16*1, 0, txt_pickup_energy_cell
        ITEM SPR_CELP, IK_AMMO, am_cell+16*5, 0, txt_pickup_cell_pack
        ITEM SPR_SHEL, IK_AMMO, am_shell+16*1, 0, txt_pickup_shells
        ITEM SPR_SBOX, IK_AMMO, am_shell+16*5, 0, txt_pickup_box_of_shells
        ITEM SPR_BPAK, IK_BACKPACK, 0, 0, txt_pickup_backpack
        ITEM SPR_BFUG, IK_WEAPON, wp_bfg, 2, txt_pickup_BFG
        ITEM SPR_MGUN, IK_WEAPOND, wp_chaingun, 2, txt_pickup_chaingun
        ITEM SPR_CSAW, IK_WEAPON, wp_chainsaw, 2, txt_pickup_chainsaw
        ITEM SPR_LAUN, IK_WEAPON, wp_missile, 2, txt_pickup_rocket_launcher
        ITEM SPR_PLAS, IK_WEAPON, wp_plasma, 2, txt_pickup_plasma_rifle
        ITEM SPR_SHOT, IK_WEAPOND, wp_shotgun, 2, txt_pickup_shotgun
        ITEM SPR_SGN2, IK_WEAPOND, wp_supershotgun, 2, txt_pickup_super_shotgun
NUMITEMS = (* - item_tab) / 6
item_snd: .byte sfx_itemup, sfx_getpow, sfx_wpnup
ik_lo: .lobytes ik_armor-1, ik_hbonus-1, ik_abonus-1, ik_soul-1, ik_mega-1, ik_key-1, ik_health-1
       .lobytes ik_medi-1, ik_power-1, ik_berserk-1, ik_ammo-1, ik_clip-1, ik_backpack-1, ik_weapon-1, ik_weapond-1
ik_hi: .hibytes ik_armor-1, ik_hbonus-1, ik_abonus-1, ik_soul-1, ik_mega-1, ik_key-1, ik_health-1
       .hibytes ik_medi-1, ik_power-1, ik_berserk-1, ik_ammo-1, ik_clip-1, ik_backpack-1, ik_weapon-1, ik_weapond-1
.segment "BSS"
it_par:  .res 1
it_flags: .res 4
.segment "CODE"

touch_special_thing:
        OGET ts_buf, ts_special, MO_Z, 4
        OGET ts_buf+4, ts_toucher, MO_Z, 4
        OGET ts_buf+8, ts_toucher, MO_HEIGHT, 4
        SUB32 ts_buf, ts_buf, ts_buf+4               ; delta
        BGT32 ts_buf, ts_buf+8, @r
        SCMPI32 ts_buf, -8*FRACUNIT
        bmi @r
        OGET ts_buf, ts_toucher, MO_HEALTH, 4
        lda ts_buf+3
        bmi @r
        ISZ32 ts_buf
        beq @r
        OGET it_flags, ts_special, MO_FLAGS, 4
        OGET ts_buf, ts_special, MO_SPRITE, 1
        ldx #0
@find:  lda item_tab,x
        cmp ts_buf
        beq @got
        txa
        clc
        adc #6
        tax
        cpx #NUMITEMS*6
        bne @find
        FATAL 30
@r:     rts
@got:   lda item_tab+2,x
        sta it_par
        lda item_tab+3,x
        tay
        lda item_snd,y
        sta ts_snd
        lda item_tab+4,x
        sta ts_msg
        lda item_tab+5,x
        sta ts_msg+1
        lda item_tab+1,x
        tay
        lda ik_hi,y
        pha
        lda ik_lo,y
        pha
        rts                       ; -> handler; handlers end with jmp ts_done or rts (refused)

ik_armor:
        lda it_par
        jsr give_armor
        jcs ts_done
        jmp ts_refuse
ik_hbonus:
        INC32 pl_health
        SCMPI32 pl_health, 201
        bmi :+
        LDI32 pl_health, 200
:       jsr body_health
        jmp ts_done
ik_abonus:
        INC32 pl_armorpoints
        SCMPI32 pl_armorpoints, 201
        bmi :+
        LDI32 pl_armorpoints, 200
:       lda pl_armortype
        bne :+
        lda #1
        sta pl_armortype
:       jmp ts_done
ik_soul:
        ADDI32 pl_health, pl_health, 100
        SCMPI32 pl_health, 201
        bmi :+
        LDI32 pl_health, 200
:       jsr body_health
        jmp ts_done
ik_mega:
        LDI32 pl_health, 200
        jsr body_health
        lda #2
        jsr give_armor
        jmp ts_done
ik_key:
        ldx it_par
        lda pl_cards,x
        beq :+
        CLR16 ts_msg
:       lda pl_cards,x
        bne :+
        LDI32 pl_bonuscount, 6
        lda #1
        sta pl_cards,x
:       jmp ts_done
ik_health:
        lda it_par
        jsr give_body
        jcs ts_done
        jmp ts_refuse
ik_medi:
        lda #25
        jsr give_body
        bcs :+
        jmp ts_refuse
:       SCMPI32 pl_health, 25
        jpl ts_done
        LDI16 ts_msg, txt_pickup_medikit_when_badly_hurt
        jmp ts_done
ik_power:
        lda it_par
        jsr give_power
        jcs ts_done
        jmp ts_refuse
ik_berserk:
        lda #pw_strength
        jsr give_power
        lda pl_readyweapon
        beq ts_done
        lda #wp_fist
        sta pl_pendingweapon
        jmp ts_done
ik_ammo:
        lda it_par
        lsr
        lsr
        lsr
        lsr
        tax
        lda it_par
        and #15
        jsr give_ammo
        bcs ts_done
        jmp ts_refuse
ik_clip:
        ldx #1
        lda it_flags+2
        and #<(MF_DROPPED >> 16)
        beq :+
        ldx #0
:       lda #am_clip
        jsr give_ammo
        bcs ts_done
        jmp ts_refuse
ik_backpack:
        lda pl_backpack
        bne :+
        ldx #0
@d:     asl pl_maxammo,x
        rol pl_maxammo+1,x
        inx
        inx
        cpx #8
        bne @d
        lda #1
        sta pl_backpack
:       lda #0
@lp:    pha
        ldx #1
        jsr give_ammo
        pla
        clc
        adc #1
        cmp #4
        bne @lp
        jmp ts_done
ik_weapon:
        lda it_par
        ldx #0
        jsr give_weapon
        bcs ts_done
        jmp ts_refuse
ik_weapond:
        ldx #0
        lda it_flags+2
        and #<(MF_DROPPED >> 16)
        beq :+
        ldx #1
:       lda it_par
        jsr give_weapon
        bcs ts_done
ts_refuse:
        rts
ts_done:
        ISZ16 ts_msg
        beq :+
        MOV16 pl_message, ts_msg
:       lda it_flags+2
        and #<(MF_COUNTS_AS_ITEM >> 16)
        beq :+
        INC16 pl_itemcount
:       lda ts_special
        ldx ts_special+1
        jsr remove_mobj
        ADDI32 pl_bonuscount, pl_bonuscount, 6
        lda ts_snd
        jmp sound_full
