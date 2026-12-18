// p_inter.S - getting things, items, damage and death (spec chapter 07 §4-§7)
.include "doom.inc"

.equ BONUSADD, 6
.equ MAXHEALTH, 100
.equ BASETHRESHOLD, 100

// ---------------------------------------------------------------- §0.2 ammo tables
    .data
    .balign 4
    .global maxammo
maxammo:  .word 200, 50, 300, 50
    .global clipammo
clipammo: .word 10, 4, 20, 1

    .section .rodata
inter_badthing: .asciz "P_SpecialThing: Unknown gettable thing"
inter_badammo:  .asciz "P_GiveAmmo: bad type %i"

    .text
    .balign 4

// x0 = player -> w0 = 1 if it is the local player (clobbers x9-x11, x16)
inter_IsConsole:
    adrl x9, players
    ldrw w10, consoleplayer
    mov  w11, #PLAYER_SIZE
    umaddl x9, w10, w11, x9
    cmp  x9, x0
    cset w0, eq
    ret

// ---------------------------------------------------------------- §4.1 ammo
// P_GiveAmmo(x0 player, w1 ammo, w2 loads; 0 = half a load) -> w0
func P_GiveAmmo
    cmp  w1, #am_noammo
    b.eq .Lga_no
    cmp  w1, #NUMAMMO
    b.hs .Lga_bad
    add  x9, x0, #PL_AMMO
    ldr  w10, [x9, w1, uxtw #2]             // old amount
    add  x11, x0, #PL_MAXAMMO
    ldr  w12, [x11, w1, uxtw #2]
    cmp  w10, w12                           // step 1: exactly the maximum
    b.eq .Lga_no
    adrl x13, clipammo
    ldr  w14, [x13, w1, uxtw #2]
    cbz  w2, 1f
    mul  w2, w2, w14
    b    2f
1:  asr  w2, w14, #1                        // half a load, rounded down
2:  ldrw w15, gameskill                     // step 2
    cmp  w15, #sk_baby
    b.eq 3f
    cmp  w15, #sk_nightmare
    b.ne 4f
3:  lsl  w2, w2, #1
4:  add  w15, w10, w2                       // step 3
    cmp  w15, w12
    csel w15, w12, w15, gt
    str  w15, [x9, w1, uxtw #2]
    cbnz w10, .Lga_yes                      // step 4: only if had none
    ldr  w9, [x0, #PL_READYWEAPON]
    cmp  w1, #am_clip
    b.ne 5f
    cmp  w9, #wp_fist
    b.ne .Lga_yes
    ldr  w10, [x0, #PL_WEAPONOWNED + wp_chaingun*4]
    mov  w11, #wp_pistol
    cbz  w10, .Lga_setpend
    mov  w11, #wp_chaingun
    b    .Lga_setpend
5:  cmp  w1, #am_shell
    b.ne 6f
    cmp  w9, #wp_fist
    b.eq 51f
    cmp  w9, #wp_pistol
    b.ne .Lga_yes
51: ldr  w10, [x0, #PL_WEAPONOWNED + wp_shotgun*4]
    cbz  w10, .Lga_yes
    mov  w11, #wp_shotgun
    b    .Lga_setpend
6:  cmp  w1, #am_cell
    b.ne 7f
    cmp  w9, #wp_fist
    b.eq 61f
    cmp  w9, #wp_pistol
    b.ne .Lga_yes
61: ldr  w10, [x0, #PL_WEAPONOWNED + wp_plasma*4]
    cbz  w10, .Lga_yes
    mov  w11, #wp_plasma
    b    .Lga_setpend
7:  // rockets
    cmp  w9, #wp_fist
    b.ne .Lga_yes
    ldr  w10, [x0, #PL_WEAPONOWNED + wp_missile*4]
    cbz  w10, .Lga_yes
    mov  w11, #wp_missile
.Lga_setpend:
    str  w11, [x0, #PL_PENDINGWEAPON]
.Lga_yes:
    mov  w0, #1
    ret
.Lga_no:
    mov  w0, #0
    ret
.Lga_bad:
    adrl x0, inter_badammo
    b    I_Error

// ---------------------------------------------------------------- §4.2 weapons
// P_GiveWeapon(x0 player, w1 weapon, w2 dropped) -> w0
func P_GiveWeapon
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, w2
    adrl x9, weaponinfo
    mov  w10, #WI_SIZE
    umaddl x9, w20, w10, x9
    ldr  w22, [x9, #WI_AMMO]                // ammo of the weapon
    add  x23, x19, #PL_WEAPONOWNED
    // placed weapon in a network game, unless deathmatch 2
    ldrw w9, netgame
    cbz  w9, .Lgw_normal
    ldrw w9, deathmatch
    cmp  w9, #2
    b.eq .Lgw_normal
    cbnz w21, .Lgw_normal
    ldr  w9, [x23, w20, uxtw #2]
    cbnz w9, .Lgw_no
    ldr  w9, [x19, #PL_BONUSCOUNT]
    add  w9, w9, #BONUSADD
    str  w9, [x19, #PL_BONUSCOUNT]
    mov  w9, #1
    str  w9, [x23, w20, uxtw #2]
    ldrw w9, deathmatch
    mov  w2, #2
    cbz  w9, 1f
    mov  w2, #5
1:  mov  x0, x19
    mov  w1, w22
    bl   P_GiveAmmo
    str  w20, [x19, #PL_PENDINGWEAPON]
    mov  x0, x19
    bl   inter_IsConsole
    cbz  w0, .Lgw_no
    mov  x0, #0
    mov  w1, #sfx_wpnup
    bl   S_StartSound
    b    .Lgw_no
.Lgw_normal:
    mov  w24, #0                            // gave ammo
    cmp  w22, #am_noammo                    // step 1
    b.eq 2f
    mov  x0, x19
    mov  w1, w22
    cmp  w21, #0
    mov  w2, #1
    mov  w9, #2
    csel w2, w2, w9, ne                     // 1 load if dropped, else 2
    bl   P_GiveAmmo
    mov  w24, w0
2:  ldr  w9, [x23, w20, uxtw #2]            // step 2
    cbnz w9, 3f
    mov  w9, #1
    str  w9, [x23, w20, uxtw #2]
    str  w20, [x19, #PL_PENDINGWEAPON]
    mov  w0, #1
    fexit
3:  mov  w0, w24                            // step 3
    fexit
.Lgw_no:
    mov  w0, #0
    fexit

// ---------------------------------------------------------------- §4.3 health, armor, keys, powers
// P_GiveBody(x0 player, w1 amount) -> w0
func P_GiveBody
    ldr  w9, [x0, #PL_HEALTH]
    cmp  w9, #MAXHEALTH
    b.ge 1f
    add  w9, w9, w1
    mov  w10, #MAXHEALTH
    cmp  w9, w10
    csel w9, w10, w9, gt
    str  w9, [x0, #PL_HEALTH]
    ldr  x10, [x0, #PL_MO]
    str  w9, [x10, #MO_HEALTH]
    mov  w0, #1
    ret
1:  mov  w0, #0
    ret

// P_GiveArmor(x0 player, w1 class) -> w0
func P_GiveArmor
    mov  w9, #100
    mul  w9, w9, w1
    ldr  w10, [x0, #PL_ARMORPOINTS]
    cmp  w10, w9
    b.ge 1f
    str  w1, [x0, #PL_ARMORTYPE]
    str  w9, [x0, #PL_ARMORPOINTS]
    mov  w0, #1
    ret
1:  mov  w0, #0
    ret

// P_GiveCard(x0 player, w1 card)
func P_GiveCard
    add  x9, x0, #PL_CARDS
    ldr  w10, [x9, w1, uxtw #2]
    cbnz w10, 1f
    mov  w10, #BONUSADD
    str  w10, [x0, #PL_BONUSCOUNT]          // set, not added
    mov  w10, #1
    str  w10, [x9, w1, uxtw #2]
1:  ret

// P_GivePower(x0 player, w1 power) -> w0
func P_GivePower
    add  x9, x0, #PL_POWERS
    cmp  w1, #pw_invulnerability
    b.ne 1f
    mov  w10, #INVULNTICS
    b    .Lgp_set
1:  cmp  w1, #pw_invisibility
    b.ne 2f
    ldr  x11, [x0, #PL_MO]
    ldr  w12, [x11, #MO_FLAGS]
    orr  w12, w12, #MF_SHADOWED
    str  w12, [x11, #MO_FLAGS]
    mov  w10, #INVISTICS
    b    .Lgp_set
2:  cmp  w1, #pw_infrared
    b.ne 3f
    mov  w10, #INFRATICS
    b    .Lgp_set
3:  cmp  w1, #pw_ironfeet
    b.ne 4f
    mov  w10, #IRONTICS
    b    .Lgp_set
4:  cmp  w1, #pw_strength
    b.ne 5f
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x0, [sp, #16]
    mov  w1, #100
    bl   P_GiveBody
    ldr  x0, [sp, #16]
    ldp  x29, x30, [sp], #32
    mov  w10, #1
    str  w10, [x0, #PL_POWERS + pw_strength*4]
    mov  w0, #1
    ret
5:  ldr  w10, [x9, w1, uxtw #2]             // computer map (and others): refused if not 0
    cbnz w10, 6f
    mov  w10, #1
.Lgp_set:
    str  w10, [x9, w1, uxtw #2]
    mov  w0, #1
    ret
6:  mov  w0, #0
    ret

// ---------------------------------------------------------------- §5 touching an item
// P_TouchSpecialThing(x0 special, x1 toucher)
.macro MSG lbl
    adrl x9, \lbl
    str  x9, [x21, #PL_MESSAGE]
.endm

func P_TouchSpecialThing
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  w9, [x19, #MO_Z]                   // step 1
    ldr  w10, [x20, #MO_Z]
    sub  w9, w9, w10
    ldr  w11, [x20, #MO_HEIGHT]
    cmp  w9, w11
    b.gt .Lts_ret
    mov  w11, #(-8*FRACUNIT)
    cmp  w9, w11
    b.lt .Lts_ret
    mov  w22, #sfx_itemup
    ldr  x21, [x20, #MO_PLAYER]
    ldr  w9, [x20, #MO_HEALTH]              // step 2
    cmp  w9, #0
    b.le .Lts_ret
    ldr  w9, [x19, #MO_SPRITE]              // step 3: by sprite
    subs w9, w9, #SPR_ARM1
    b.lo .Lts_bad
    cmp  w9, #(SPR_SGN2 - SPR_ARM1)
    b.hi .Lts_bad
    adr  x10, .Lts_jt
    ldrsw x11, [x10, w9, uxtw #2]
    add  x10, x10, x11
    br   x10

    .balign 4
.Lts_jt:
    .word .Lts_arm1 - .Lts_jt   // ARM1
    .word .Lts_arm2 - .Lts_jt   // ARM2
    .word .Lts_bad  - .Lts_jt   // BAR1
    .word .Lts_bad  - .Lts_jt   // BEXP
    .word .Lts_bad  - .Lts_jt   // FCAN
    .word .Lts_bon1 - .Lts_jt   // BON1
    .word .Lts_bon2 - .Lts_jt   // BON2
    .word .Lts_bkey - .Lts_jt   // BKEY
    .word .Lts_rkey - .Lts_jt   // RKEY
    .word .Lts_ykey - .Lts_jt   // YKEY
    .word .Lts_bsku - .Lts_jt   // BSKU
    .word .Lts_rsku - .Lts_jt   // RSKU
    .word .Lts_ysku - .Lts_jt   // YSKU
    .word .Lts_stim - .Lts_jt   // STIM
    .word .Lts_medi - .Lts_jt   // MEDI
    .word .Lts_soul - .Lts_jt   // SOUL
    .word .Lts_pinv - .Lts_jt   // PINV
    .word .Lts_pstr - .Lts_jt   // PSTR
    .word .Lts_pins - .Lts_jt   // PINS
    .word .Lts_mega - .Lts_jt   // MEGA
    .word .Lts_suit - .Lts_jt   // SUIT
    .word .Lts_pmap - .Lts_jt   // PMAP
    .word .Lts_pvis - .Lts_jt   // PVIS
    .word .Lts_clip - .Lts_jt   // CLIP
    .word .Lts_ammo - .Lts_jt   // AMMO
    .word .Lts_rock - .Lts_jt   // ROCK
    .word .Lts_brok - .Lts_jt   // BROK
    .word .Lts_cell - .Lts_jt   // CELL
    .word .Lts_celp - .Lts_jt   // CELP
    .word .Lts_shel - .Lts_jt   // SHEL
    .word .Lts_sbox - .Lts_jt   // SBOX
    .word .Lts_bpak - .Lts_jt   // BPAK
    .word .Lts_bfug - .Lts_jt   // BFUG
    .word .Lts_mgun - .Lts_jt   // MGUN
    .word .Lts_csaw - .Lts_jt   // CSAW
    .word .Lts_laun - .Lts_jt   // LAUN
    .word .Lts_plas - .Lts_jt   // PLAS
    .word .Lts_shot - .Lts_jt   // SHOT
    .word .Lts_sgn2 - .Lts_jt   // SGN2
.if (SPR_ARM2 != SPR_ARM1+1) || (SPR_SGN2 != SPR_ARM1+38) || (SPR_BPAK != SPR_ARM1+31) || (SPR_CLIP != SPR_ARM1+23)
.error "sprite numbering differs from the jump table"
.endif

// -- armor
.Lts_arm1:
    mov  x0, x21
    mov  w1, #1
    bl   P_GiveArmor
    cbz  w0, .Lts_ret
    MSG  txt_pickup_green_armor
    b    .Lts_common
.Lts_arm2:
    mov  x0, x21
    mov  w1, #2
    bl   P_GiveArmor
    cbz  w0, .Lts_ret
    MSG  txt_pickup_blue_armor
    b    .Lts_common
// -- bonuses
.Lts_bon1:
    ldr  w9, [x21, #PL_HEALTH]
    add  w9, w9, #1
    mov  w10, #200
    cmp  w9, w10
    csel w9, w10, w9, gt
    str  w9, [x21, #PL_HEALTH]
    ldr  x10, [x21, #PL_MO]
    str  w9, [x10, #MO_HEALTH]
    MSG  txt_pickup_health_bonus
    b    .Lts_common
.Lts_bon2:
    ldr  w9, [x21, #PL_ARMORPOINTS]
    add  w9, w9, #1
    mov  w10, #200
    cmp  w9, w10
    csel w9, w10, w9, gt
    str  w9, [x21, #PL_ARMORPOINTS]
    ldr  w9, [x21, #PL_ARMORTYPE]
    cbnz w9, 1f
    mov  w9, #1
    str  w9, [x21, #PL_ARMORTYPE]
1:  MSG  txt_pickup_armor_bonus
    b    .Lts_common
.Lts_soul:
    ldr  w9, [x21, #PL_HEALTH]
    add  w9, w9, #100
    mov  w10, #200
    cmp  w9, w10
    csel w9, w10, w9, gt
    str  w9, [x21, #PL_HEALTH]
    ldr  x10, [x21, #PL_MO]
    str  w9, [x10, #MO_HEALTH]
    MSG  txt_pickup_soulsphere
    mov  w22, #sfx_getpow
    b    .Lts_common
.Lts_mega:
    ldrw w9, gamemode
    cmp  w9, #GM_COMMERCIAL
    b.ne .Lts_ret
    mov  w9, #200
    str  w9, [x21, #PL_HEALTH]
    ldr  x10, [x21, #PL_MO]
    str  w9, [x10, #MO_HEALTH]
    mov  x0, x21
    mov  w1, #2
    bl   P_GiveArmor
    MSG  txt_pickup_megasphere
    mov  w22, #sfx_getpow
    b    .Lts_common
// -- keys: message only if new; in a network game the key stays
.macro KEY card, lbl
    ldr  w9, [x21, #PL_CARDS + \card*4]
    cbnz w9, 1f
    MSG  \lbl
1:  mov  x0, x21
    mov  w1, #\card
    bl   P_GiveCard
    ldrw w9, netgame
    cbz  w9, .Lts_common
    b    .Lts_ret
.endm
.Lts_bkey:
    KEY  it_bluecard, txt_pickup_blue_keycard
.Lts_ykey:
    KEY  it_yellowcard, txt_pickup_yellow_keycard
.Lts_rkey:
    KEY  it_redcard, txt_pickup_red_keycard
.Lts_bsku:
    KEY  it_blueskull, txt_pickup_blue_skull_key
.Lts_ysku:
    KEY  it_yellowskull, txt_pickup_yellow_skull_key
.Lts_rsku:
    KEY  it_redskull, txt_pickup_red_skull_key
// -- health
.Lts_stim:
    mov  x0, x21
    mov  w1, #10
    bl   P_GiveBody
    cbz  w0, .Lts_ret
    MSG  txt_pickup_stimpack
    b    .Lts_common
.Lts_medi:
    mov  x0, x21
    mov  w1, #25
    bl   P_GiveBody
    cbz  w0, .Lts_ret
    ldr  w9, [x21, #PL_HEALTH]              // after healing (can't be below 25)
    cmp  w9, #25
    b.ge 1f
    MSG  txt_pickup_medikit_when_badly_hurt
    b    .Lts_common
1:  MSG  txt_pickup_medikit
    b    .Lts_common
// -- powers
.macro POWER pw, lbl
    mov  x0, x21
    mov  w1, #\pw
    bl   P_GivePower
    cbz  w0, .Lts_ret
    MSG  \lbl
    mov  w22, #sfx_getpow
    b    .Lts_common
.endm
.Lts_pinv:
    POWER pw_invulnerability, txt_pickup_invulnerability
.Lts_pstr:
    mov  x0, x21
    mov  w1, #pw_strength
    bl   P_GivePower
    cbz  w0, .Lts_ret
    MSG  txt_pickup_berserk_pack
    ldr  w9, [x21, #PL_READYWEAPON]
    cmp  w9, #wp_fist
    b.eq 1f
    mov  w9, #wp_fist
    str  w9, [x21, #PL_PENDINGWEAPON]
1:  mov  w22, #sfx_getpow
    b    .Lts_common
.Lts_pins:
    POWER pw_invisibility, txt_pickup_partial_invisibility
.Lts_suit:
    POWER pw_ironfeet, txt_pickup_radiation_suit
.Lts_pmap:
    POWER pw_allmap, txt_pickup_computer_map
.Lts_pvis:
    POWER pw_infrared, txt_pickup_light_visor
// -- ammo
.macro AMMO am, loads, lbl
    mov  x0, x21
    mov  w1, #\am
    mov  w2, #\loads
    bl   P_GiveAmmo
    cbz  w0, .Lts_ret
    MSG  \lbl
    b    .Lts_common
.endm
.Lts_clip:
    mov  x0, x21
    mov  w1, #am_clip
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_DROPPED
    cset w2, eq                             // dropped: half a load (0), else 1
    bl   P_GiveAmmo
    cbz  w0, .Lts_ret
    MSG  txt_pickup_clip
    b    .Lts_common
.Lts_ammo:
    AMMO am_clip, 5, txt_pickup_box_of_bullets
.Lts_rock:
    AMMO am_misl, 1, txt_pickup_rocket
.Lts_brok:
    AMMO am_misl, 5, txt_pickup_box_of_rockets
.Lts_cell:
    AMMO am_cell, 1, txt_pickup_energy_cell
.Lts_celp:
    AMMO am_cell, 5, txt_pickup_cell_pack
.Lts_shel:
    AMMO am_shell, 1, txt_pickup_shells
.Lts_sbox:
    AMMO am_shell, 5, txt_pickup_box_of_shells
.Lts_bpak:
    ldr  w9, [x21, #PL_BACKPACK]
    cbnz w9, 2f
    mov  w10, #0
1:  add  x11, x21, #PL_MAXAMMO
    ldr  w12, [x11, w10, uxtw #2]
    lsl  w12, w12, #1
    str  w12, [x11, w10, uxtw #2]
    add  w10, w10, #1
    cmp  w10, #NUMAMMO
    b.lt 1b
    mov  w9, #1
    str  w9, [x21, #PL_BACKPACK]
2:  mov  w23, #0
3:  mov  x0, x21
    mov  w1, w23
    mov  w2, #1
    bl   P_GiveAmmo
    add  w23, w23, #1
    cmp  w23, #NUMAMMO
    b.lt 3b
    MSG  txt_pickup_backpack
    b    .Lts_common
// -- weapons
.macro WEAPON wp, lbl, dropok
    mov  x0, x21
    mov  w1, #\wp
.if \dropok
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_DROPPED
    cset w2, ne
.else
    mov  w2, #0
.endif
    bl   P_GiveWeapon
    cbz  w0, .Lts_ret
    MSG  \lbl
    mov  w22, #sfx_wpnup
    b    .Lts_common
.endm
.Lts_bfug:
    WEAPON wp_bfg, txt_pickup_BFG, 0
.Lts_mgun:
    WEAPON wp_chaingun, txt_pickup_chaingun, 1
.Lts_csaw:
    WEAPON wp_chainsaw, txt_pickup_chainsaw, 0
.Lts_laun:
    WEAPON wp_missile, txt_pickup_rocket_launcher, 0
.Lts_plas:
    WEAPON wp_plasma, txt_pickup_plasma_rifle, 0
.Lts_shot:
    WEAPON wp_shotgun, txt_pickup_shotgun, 1
.Lts_sgn2:
    WEAPON wp_supershotgun, txt_pickup_super_shotgun, 1

.Lts_bad:
    adrl x0, inter_badthing
    bl   I_Error

// steps 5-8 of §5.1
.Lts_common:
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_COUNTS_AS_ITEM
    b.eq 1f
    ldr  w9, [x21, #PL_ITEMCOUNT]
    add  w9, w9, #1
    str  w9, [x21, #PL_ITEMCOUNT]
1:  mov  x0, x19
    bl   P_RemoveMobj
    ldr  w9, [x21, #PL_BONUSCOUNT]
    add  w9, w9, #BONUSADD
    str  w9, [x21, #PL_BONUSCOUNT]
    mov  x0, x21
    bl   inter_IsConsole
    cbz  w0, .Lts_ret
    mov  x0, #0
    mov  w1, w22
    bl   S_StartSound
.Lts_ret:
    fexit

// ---------------------------------------------------------------- §7 death
// inter_KillMobj(x0 source/attacker or 0, x1 target)
inter_KillMobj:
    fenter
    mov  x20, x0                            // attacker
    mov  x19, x1                            // victim
    // step 1
    ldr  w9, [x19, #MO_FLAGS]
    ldr  w10, =(MF_SHOOTABLE | MF_FLOATS | MF_CHARGING)
    bic  w9, w9, w10
    ldr  w10, [x19, #MO_TYPE]
    cmp  w10, #MT_LOST_SOUL
    b.eq 1f
    bic  w9, w9, #MF_NO_GRAVITY
1:  ldr  w10, =(MF_CORPSE | MF_CROSSES_LEDGES)
    orr  w9, w9, w10
    str  w9, [x19, #MO_FLAGS]
    ldr  w9, [x19, #MO_HEIGHT]
    asr  w9, w9, #2
    str  w9, [x19, #MO_HEIGHT]
    // step 2: credit
    ldr  x21, [x19, #MO_PLAYER]             // victim's player or 0
    cbz  x20, .Lkm_noattplayer
    ldr  x22, [x20, #MO_PLAYER]
    cbz  x22, .Lkm_noattplayer
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_COUNTS_AS_KILL
    b.eq 2f
    ldr  w9, [x22, #PL_KILLCOUNT]
    add  w9, w9, #1
    str  w9, [x22, #PL_KILLCOUNT]
2:  cbz  x21, .Lkm_player
    mov  x0, x21
    bl   inter_PlayerNum
    add  x9, x22, #PL_FRAGS
    ldr  w10, [x9, w0, uxtw #2]
    add  w10, w10, #1
    str  w10, [x9, w0, uxtw #2]
    b    .Lkm_player
.Lkm_noattplayer:
    ldrw w9, netgame
    cbnz w9, .Lkm_player
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_COUNTS_AS_KILL
    b.eq .Lkm_player
    adrl x10, players
    ldr  w9, [x10, #PL_KILLCOUNT]
    add  w9, w9, #1
    str  w9, [x10, #PL_KILLCOUNT]
.Lkm_player:
    // step 3
    cbz  x21, .Lkm_state
    cbnz x20, 3f
    mov  x0, x21
    bl   inter_PlayerNum
    add  x9, x21, #PL_FRAGS
    ldr  w10, [x9, w0, uxtw #2]
    add  w10, w10, #1
    str  w10, [x9, w0, uxtw #2]
3:  ldr  w9, [x19, #MO_FLAGS]
    bic  w9, w9, #MF_SOLID
    str  w9, [x19, #MO_FLAGS]
    mov  w9, #PST_DEAD
    str  w9, [x21, #PL_PLAYERSTATE]
    mov  x0, x21
    bl   P_DropWeapon
    mov  x0, x21
    bl   inter_IsConsole
    cbz  w0, .Lkm_state
    ldrw w9, automapactive
    cbz  w9, .Lkm_state
    bl   AM_Stop
.Lkm_state:
    // step 4
    ldr  x9, [x19, #MO_INFO]
    ldr  w10, [x9, #MI_SPAWNHEALTH]
    neg  w10, w10
    ldr  w11, [x19, #MO_HEALTH]
    ldr  w1, [x9, #MI_DEATHSTATE]
    cmp  w11, w10
    b.ge 4f
    ldr  w12, [x9, #MI_XDEATHSTATE]
    cbz  w12, 4f
    mov  w1, w12
4:  mov  x0, x19
    bl   P_SetMobjState
    // step 5
    bl   P_Random
    and  w0, w0, #3
    ldr  w9, [x19, #MO_TICS]
    sub  w9, w9, w0
    cmp  w9, #1
    mov  w10, #1
    csel w9, w10, w9, lt
    str  w9, [x19, #MO_TICS]
    // step 6: drops
    ldr  w9, [x19, #MO_TYPE]
    mov  w3, #MT_CLIP
    cmp  w9, #MT_ZOMBIEMAN
    b.eq 5f
    cmp  w9, #MT_SS_SOLDIER
    b.eq 5f
    mov  w3, #MT_SHOTGUN_PICKUP
    cmp  w9, #MT_SHOTGUN_GUY
    b.eq 5f
    mov  w3, #MT_CHAINGUN_PICKUP
    cmp  w9, #MT_CHAINGUNNER
    b.ne .Lkm_ret
5:  ldr  w0, [x19, #MO_X]
    ldr  w1, [x19, #MO_Y]
    mov  w2, #ONFLOORZ
    bl   P_SpawnMobj
    ldr  w9, [x0, #MO_FLAGS]
    orr  w9, w9, #MF_DROPPED
    str  w9, [x0, #MO_FLAGS]
.Lkm_ret:
    fexit

// x0 = player -> w0 = its number
inter_PlayerNum:
    adrl x9, players
    sub  x0, x0, x9
    mov  x9, #PLAYER_SIZE
    udiv x0, x0, x9
    ret

// ---------------------------------------------------------------- §6 dealing damage
// P_DamageMobj(x0 target, x1 inflictor/cause, x2 source/attacker, w3 damage)
func P_DamageMobj
    fenter
    mov  x19, x0
    mov  x20, x1
    mov  x21, x2
    mov  w22, w3
    // step 1
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_SHOOTABLE
    b.eq .Ldm_ret
    ldr  w10, [x19, #MO_HEALTH]
    cmp  w10, #0
    b.le .Ldm_ret
    // step 2
    tst  w9, #MF_CHARGING
    b.eq 1f
    str  wzr, [x19, #MO_MOMX]
    str  wzr, [x19, #MO_MOMY]
    str  wzr, [x19, #MO_MOMZ]
1:  // step 3
    ldr  x23, [x19, #MO_PLAYER]
    cbz  x23, 2f
    ldrw w9, gameskill
    cmp  w9, #sk_baby
    b.ne 2f
    asr  w22, w22, #1
2:  // step 4: push (§6.1)
    cbz  x20, .Ldm_nopush
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_NO_CLIPPING
    b.ne .Ldm_nopush
    cbz  x21, 3f
    ldr  x9, [x21, #MO_PLAYER]
    cbz  x9, 3f
    ldr  w10, [x9, #PL_READYWEAPON]
    cmp  w10, #wp_chainsaw
    b.eq .Ldm_nopush
3:  ldr  w0, [x20, #MO_X]
    ldr  w1, [x20, #MO_Y]
    ldr  w2, [x19, #MO_X]
    ldr  w3, [x19, #MO_Y]
    bl   R_PointToAngle2
    mov  w24, w0                            // direction
    ldr  w9, =(8192*100)
    mul  w25, w22, w9                       // wraps in 32 bits
    ldr  x9, [x19, #MO_INFO]
    ldr  w10, [x9, #MI_MASS]
    sdiv w25, w25, w10                      // strength
    cmp  w22, #40                           // falling forward
    b.ge 4f
    ldr  w10, [x19, #MO_HEALTH]
    cmp  w22, w10
    b.le 4f
    ldr  w10, [x19, #MO_Z]
    ldr  w11, [x20, #MO_Z]
    sub  w10, w10, w11
    mov  w11, #(64*FRACUNIT)
    cmp  w10, w11
    b.le 4f
    bl   P_Random
    tbz  w0, #0, 4f
    eor  w24, w24, #ANG180
    lsl  w25, w25, #2
4:  lsr  w24, w24, #ANGLETOFINESHIFT
    adrl x9, finesine
    add  x10, x9, #(2048*4)
    ldr  w11, [x10, w24, uxtw #2]
    fmul w11, w25, w11
    ldr  w12, [x19, #MO_MOMX]
    add  w12, w12, w11
    str  w12, [x19, #MO_MOMX]
    ldr  w11, [x9, w24, uxtw #2]
    fmul w11, w25, w11
    ldr  w12, [x19, #MO_MOMY]
    add  w12, w12, w11
    str  w12, [x19, #MO_MOMY]
.Ldm_nopush:
    // step 5: the player's part (§6.2)
    cbz  x23, .Ldm_body
    ldr  x9, [x19, #MO_SUBSECTOR]
    ldr  x9, [x9, #SS_SECTOR]
    ldrsh w10, [x9, #SEC_SPECIAL]
    cmp  w10, #11
    b.ne 5f
    ldr  w10, [x19, #MO_HEALTH]
    cmp  w22, w10
    b.lt 5f
    sub  w22, w10, #1
5:  cmp  w22, #1000
    b.ge 6f
    ldr  w9, [x23, #PL_CHEATS]
    tst  w9, #CF_GODMODE
    b.ne .Ldm_ret
    ldr  w9, [x23, #PL_POWERS + pw_invulnerability*4]
    cbnz w9, .Ldm_ret
6:  ldr  w9, [x23, #PL_ARMORTYPE]           // armor
    cbz  w9, 8f
    cmp  w9, #1
    b.ne 61f
    mov  w10, #3
    sdiv w10, w22, w10
    b    62f
61: mov  w10, #2
    sdiv w10, w22, w10
62: ldr  w11, [x23, #PL_ARMORPOINTS]
    cmp  w11, w10
    b.gt 7f
    mov  w10, w11
    str  wzr, [x23, #PL_ARMORTYPE]
7:  sub  w11, w11, w10
    str  w11, [x23, #PL_ARMORPOINTS]
    sub  w22, w22, w10
8:  ldr  w9, [x23, #PL_HEALTH]
    subs w9, w9, w22
    csel w9, wzr, w9, lt
    str  w9, [x23, #PL_HEALTH]
    str  x21, [x23, #PL_ATTACKER]
    ldr  w9, [x23, #PL_DAMAGECOUNT]
    add  w9, w9, w22
    mov  w10, #100
    cmp  w9, w10
    csel w9, w10, w9, gt
    str  w9, [x23, #PL_DAMAGECOUNT]
.Ldm_body:
    // step 6
    ldr  w9, [x19, #MO_HEALTH]
    sub  w9, w9, w22
    str  w9, [x19, #MO_HEALTH]
    cmp  w9, #0
    b.gt .Ldm_pain
    mov  x0, x21
    mov  x1, x19
    bl   inter_KillMobj
    b    .Ldm_ret
.Ldm_pain:
    // step 7
    bl   P_Random
    ldr  x9, [x19, #MO_INFO]
    ldr  w10, [x9, #MI_PAINCHANCE]
    cmp  w0, w10
    b.ge 9f
    ldr  w11, [x19, #MO_FLAGS]
    tst  w11, #MF_CHARGING
    b.ne 9f
    orr  w11, w11, #MF_JUST_HURT
    str  w11, [x19, #MO_FLAGS]
    ldr  w1, [x9, #MI_PAINSTATE]
    mov  x0, x19
    bl   P_SetMobjState
9:  // step 8 (decision 13.2 #8)
    str  wzr, [x19, #MO_REACTIONTIME]
    // step 9: revenge (versions 1.5+: never on itself, ch 16 §16.5.6)
    ldr  w9, [x19, #MO_THRESHOLD]
    cbz  w9, 10f
    ldr  w9, [x19, #MO_TYPE]
    cmp  w9, #MT_ARCH_VILE
    b.ne .Ldm_ret
10: cbz  x21, .Ldm_ret
    cmp  x21, x19
    b.eq .Ldm_ret
    ldr  w9, [x21, #MO_TYPE]
    cmp  w9, #MT_ARCH_VILE
    b.eq .Ldm_ret
    str  x21, [x19, #MO_TARGET]
    mov  w9, #BASETHRESHOLD
    str  w9, [x19, #MO_THRESHOLD]
    ldr  x9, [x19, #MO_INFO]
    ldr  w10, [x9, #MI_SPAWNSTATE]
    adrl x11, states
    mov  w12, #STATE_SIZE
    umaddl x11, w10, w12, x11
    ldr  x13, [x19, #MO_STATE]
    cmp  x13, x11
    b.ne .Ldm_ret
    ldr  w1, [x9, #MI_SEESTATE]
    cbz  w1, .Ldm_ret
    mov  x0, x19
    bl   P_SetMobjState
.Ldm_ret:
    fexit

    .ltorg
