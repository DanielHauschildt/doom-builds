# st_stuff.s - status bar, face, palette, cheats (spec 10 §1, 01 §9)
.include "defs.inc"

.equ ST_Y, 168
.equ ST_FACESTRIDE, 8
.equ ST_TURNOFFSET, 3
.equ ST_OUCHOFFSET, 5
.equ ST_EVILGRINOFFSET, 6
.equ ST_RAMPAGEOFFSET, 7
.equ ST_GODFACE, 40
.equ ST_DEADFACE, 41
# cheat record: sequence bytes (24), position (w) at 24, disabled (w) at 28
.equ CH_POS, 24
.equ CH_OFF, 28
.equ SIZEOF_CH, 32
.equ NUMCHEATS, 17
.equ SK_NIGHTMARE, 4

.section .rodata
st_n_playpal: .asciz "PLAYPAL"
st_n_stbar:   .asciz "STBAR"
st_n_stmbarl: .asciz "STMBARL"
st_n_stmbarr: .asciz "STMBARR"
st_n_starms:  .asciz "STARMS"
st_n_prcnt:   .asciz "STTPRCNT"
st_n_minus:   .asciz "STTMINUS"
st_n_god:     .asciz "STFGOD0"
st_n_dead:    .asciz "STFDEAD0"
st_ammoy:     .word 173, 179, 191, 185      # by ammo number: clip, shell, cell, missile

.section .data
.balign 8
.globl st_firsttime
st_firsttime:     .word 1
st_statusbaron:   .word 0
st_notdeathmatch: .word 0
st_armson:        .word 0
st_fragson:       .word 0
st_fragscount:    .word 0
st_faceindex:     .word 0
st_facecount:     .word 0
st_priority:      .word 0
st_lastattack:    .word -1
st_oldhealth:     .word -1
st_randomnumber:  .word 0
st_palette:       .word -1
st_clock:         .word 0
st_lupalette:     .word 0
st_calc_last:     .word 0
st_calc_old:      .word -1
st_largeammo:     .word 1994
st_keyboxes:      .word -1, -1, -1
st_armsbg_old:    .word 0
st_arms_old:      .word -1, -1, -1, -1, -1, -1
st_face_old:      .word -1
st_keys_old:      .word -1, -1, -1
st_oldweapons:    .word 0,0,0,0,0,0,0,0,0
.balign 8
st_readyptr:      .dword st_largeammo
st_namebuf:       .asciz "STFST000"
st_parambuf:      .byte 0, 0, 0, 0

.section .bss
.balign 8
st_tallnum:   .space 10*8
st_shortnum:  .space 10*8
st_keys:      .space 6*8
st_arms:      .space 6*2*8         # [i][0] grey, [i][1] yellow
st_faces:     .space 42*8
st_sbar:      .dword 0
st_sbarr:     .dword 0
st_armsbg:    .dword 0
st_percent:   .dword 0
st_minus:     .dword 0
st_faceback:  .dword 0
st_cheats:    .space NUMCHEATS*SIZEOF_CH
st_posbuf:    .space 64

.section .text

# st_plr() -> a0 = &players[consoleplayer]
st_plr:
    la t0, consoleplayer
    lw t0, 0(t0)
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la a0, players
    add a0, a0, t0
    ret

# st_load(a0 = name template, a1 = digit or -1 (put at index a2), a3 = second digit at a2+1 or -1) -> patch
# Simple helper: copies the template into st_namebuf and patches digits.
st_load:
    addi sp, sp, -16
    sd ra, 0(sp)
    la t0, st_namebuf
    mv t1, t0
1:  lbu t2, 0(a0)
    sb t2, 0(t1)
    addi a0, a0, 1
    addi t1, t1, 1
    bnez t2, 1b
    add t1, t0, a2
    bltz a1, 2f
    addi t2, a1, '0'
    sb t2, 0(t1)
2:  bltz a3, 3f
    addi t2, a3, '0'
    sb t2, 1(t1)
3:  mv a0, t0
    call W_CacheLumpName
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

.section .rodata
st_t_tnum:  .asciz "STTNUM0"
st_t_ynum:  .asciz "STYSNUM0"
st_t_gnum:  .asciz "STGNUM0"
st_t_keys:  .asciz "STKEYS0"
st_t_fst:   .asciz "STFST00"
st_t_ftr:   .asciz "STFTR00"
st_t_ftl:   .asciz "STFTL00"
st_t_ouch:  .asciz "STFOUCH0"
st_t_evl:   .asciz "STFEVL0"
st_t_kill:  .asciz "STFKILL0"
st_t_fb:    .asciz "STFB0"
.section .text

# ---------------------------------------------------------------- ST_Init
.globl ST_Init
ST_Init:
    FENTER 4
    la a0, st_n_playpal
    call W_GetNumForName
    la t0, st_lupalette
    sw a0, 0(t0)
    # digits
    li s0, 0
1:  la a0, st_t_tnum
    mv a1, s0
    li a2, 6
    li a3, -1
    call st_load
    la t0, st_tallnum
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    la a0, st_t_ynum
    mv a1, s0
    li a2, 7
    li a3, -1
    call st_load
    la t0, st_shortnum
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    addi s0, s0, 1
    li t0, 10
    blt s0, t0, 1b
    la a0, st_n_prcnt
    call W_CacheLumpName
    la t0, st_percent
    sd a0, 0(t0)
    # keys
    li s0, 0
2:  la a0, st_t_keys
    mv a1, s0
    li a2, 6
    li a3, -1
    call st_load
    la t0, st_keys
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    addi s0, s0, 1
    li t0, 6
    blt s0, t0, 2b
    la a0, st_n_starms
    call W_CacheLumpName
    la t0, st_armsbg
    sd a0, 0(t0)
    # arms: grey STGNUMn, yellow = shortnum[n]
    li s0, 0
3:  la a0, st_t_gnum
    addi a1, s0, 2
    li a2, 6
    li a3, -1
    call st_load
    la t0, st_arms
    slli t1, s0, 4
    add t0, t0, t1
    sd a0, 0(t0)
    la t2, st_shortnum
    slli t1, s0, 3
    add t2, t2, t1
    ld t2, 16(t2)
    sd t2, 8(t0)
    addi s0, s0, 1
    li t0, 6
    blt s0, t0, 3b
    # face background of the player at program start
    la a0, st_t_fb
    la t0, consoleplayer
    lw a1, 0(t0)
    li a2, 4
    li a3, -1
    call st_load
    la t0, st_faceback
    sd a0, 0(t0)
    # status bar
    la a0, st_n_stbar
    call W_CheckNumForName
    bltz a0, 4f
    call W_CacheLumpNum
    la t0, st_sbar
    sd a0, 0(t0)
    j 5f
4:  la a0, st_n_stmbarl
    call W_CacheLumpName
    la t0, st_sbar
    sd a0, 0(t0)
    la a0, st_n_stmbarr
    call W_CacheLumpName
    la t0, st_sbarr
    sd a0, 0(t0)
5:  la a0, st_n_minus
    call W_CheckNumForName
    bltz a0, 6f
    call W_CacheLumpNum
    la t0, st_minus
    sd a0, 0(t0)
6:  # faces
    la s1, st_faces
    li s0, 0
7:  li s2, 0
8:  la a0, st_t_fst
    mv a1, s0
    li a2, 5
    mv a3, s2
    call st_load
    sd a0, 0(s1)
    addi s1, s1, 8
    addi s2, s2, 1
    li t0, 3
    blt s2, t0, 8b
    la a0, st_t_ftr
    mv a1, s0
    li a2, 5
    li a3, -1
    call st_load
    sd a0, 0(s1)
    la a0, st_t_ftl
    mv a1, s0
    li a2, 5
    li a3, -1
    call st_load
    sd a0, 8(s1)
    la a0, st_t_ouch
    mv a1, s0
    li a2, 7
    li a3, -1
    call st_load
    sd a0, 16(s1)
    la a0, st_t_evl
    mv a1, s0
    li a2, 6
    li a3, -1
    call st_load
    sd a0, 24(s1)
    la a0, st_t_kill
    mv a1, s0
    li a2, 7
    li a3, -1
    call st_load
    sd a0, 32(s1)
    addi s1, s1, 40
    addi s0, s0, 1
    li t0, 5
    blt s0, t0, 7b
    la a0, st_n_god
    call W_CacheLumpName
    sd a0, 0(s1)
    la a0, st_n_dead
    call W_CacheLumpName
    sd a0, 8(s1)
    call st_initcheats
    FLEAVE 4

# st_initcheats: build the cheat sequences from `cheatcodes`
st_initcheats:
    la a0, cheatcodes
    la a1, st_cheats
    li a2, 0                    # cheat number
1:  li t0, 0                    # length
2:  li t1, 15
    bge t0, t1, 3f
    add t2, a0, t0
    lbu t3, 0(t2)
    beqz t3, 3f
    li t1, 0xff
    beq t3, t1, 3f
    add t2, a1, t0
    sb t3, 0(t2)
    addi t0, t0, 1
    j 2b
3:  sw zero, CH_POS(a1)
    sw zero, CH_OFF(a1)
    li t4, -1                   # original length of a cheat with 2 parameters
    li t1, CHEAT_CHANGE_MUSIC
    bne a2, t1, 4f
    li t4, 5
4:  li t1, CHEAT_LEVEL_WARP
    bne a2, t1, 5f
    li t4, 6
5:  bltz t4, 7f
    bge t0, t4, 6f
    li t1, 1                    # shorter than the original: never works
    sw t1, CH_OFF(a1)
    j 7f
6:  add t2, a1, t0
    li t1, 1
    sb t1, 0(t2)
    sb zero, 1(t2)
    sb zero, 2(t2)
    addi t0, t0, 3
7:  add t2, a1, t0
    li t1, 0xff
    sb t1, 0(t2)
    addi a0, a0, 16
    addi a1, a1, SIZEOF_CH
    addi a2, a2, 1
    li t1, NUMCHEATS
    blt a2, t1, 1b
    ret

# st_checkcheat(a0 = cheat number, a1 = key) -> 1 when the cheat is complete
.globl st_checkcheat
st_checkcheat:
    la t0, st_cheats
    slli a0, a0, 5
    add t0, t0, a0
    lw t1, CH_OFF(t0)
    bnez t1, 9f
    andi a1, a1, 0xff
    lw t1, CH_POS(t0)
    add t2, t0, t1
    lbu t3, 0(t2)
    bnez t3, 1f
    sb a1, 0(t2)                # parameter slot takes any key
    addi t1, t1, 1
    j 3f
1:  li t4, 0xff
    beq t3, t4, 2f
    bne t3, a1, 2f
    addi t1, t1, 1
    j 3f
2:  li t1, 0
3:  add t2, t0, t1
    lbu t3, 0(t2)
    li t4, 1
    bne t3, t4, 4f
    addi t1, t1, 1
    sw t1, CH_POS(t0)
    li a0, 0
    ret
4:  li t4, 0xff
    bne t3, t4, 5f
    sw zero, CH_POS(t0)
    li a0, 1
    ret
5:  sw t1, CH_POS(t0)
9:  li a0, 0
    ret

# st_getparam(a0 = cheat number) -> st_parambuf filled (as cht_GetParam)
st_getparam:
    la t0, st_cheats
    slli a0, a0, 5
    add t0, t0, a0
    li t4, 1
1:  lbu t1, 0(t0)
    addi t0, t0, 1
    bne t1, t4, 1b
    la t2, st_parambuf
    li t4, 0xff
2:  lbu t1, 0(t0)
    sb t1, 0(t2)
    addi t2, t2, 1
    sb zero, 0(t0)
    addi t0, t0, 1
    beqz t1, 3f
    lbu t3, 0(t0)
    bne t3, t4, 2b
3:  lbu t3, 0(t0)
    bne t3, t4, 4f
    sb zero, 0(t2)
4:  ret

# st_setmsg(a0 = TXT number): players[consoleplayer].message = text
st_setmsg:
    la t0, textptrs
    slli a0, a0, 3
    add t0, t0, a0
    ld t0, 0(t0)
    la t1, consoleplayer
    lw t1, 0(t1)
    li t2, SIZEOF_PLAYER
    mul t1, t1, t2
    la t2, players
    add t1, t1, t2
    sd t0, PL_MESSAGE(t1)
    ret

# ---------------------------------------------------------------- ST_Responder
.globl ST_Responder
ST_Responder:
    lw t0, EVT_TYPE(a0)
    bnez t0, 1f                 # only key downs reach the cheats
    lw a0, EVT_DATA1(a0)
    addi sp, sp, -16
    sd ra, 0(sp)
    call st_cheatkey
    ld ra, 0(sp)
    addi sp, sp, 16
1:  li a0, 0
    ret

# st_cheatkey(a0 = key): offer one key to the cheats (01 §9). Also used by
# the automap, which feeds key 0 when it closes (10 §3.2).
.globl st_cheatkey
st_cheatkey:
    FENTER 4
    mv s0, a0
    call st_plr
    mv s1, a0
    la t0, netgame
    lw t0, 0(t0)
    bnez t0, 99f
    la t0, gameskill
    lw t0, 0(t0)
    li t1, SK_NIGHTMARE
    beq t0, t1, 60f
    # ---- group 1
    li a0, CHEAT_GOD_MODE
    mv a1, s0
    call st_checkcheat
    beqz a0, 10f
    lw t0, PL_CHEATS(s1)
    xori t0, t0, CF_GODMODE
    sw t0, PL_CHEATS(s1)
    andi t0, t0, CF_GODMODE
    beqz t0, 1f
    ld t1, PL_MO(s1)
    li t2, 100
    beqz t1, 2f
    sw t2, MO_HEALTH(t1)
2:  sw t2, PL_HEALTH(s1)
    li a0, TXT_CHEAT_GOD_MODE_ON
    call st_setmsg
    j 30f
1:  li a0, TXT_CHEAT_GOD_MODE_OFF
    call st_setmsg
    j 30f
10: li a0, CHEAT_AMMO
    mv a1, s0
    call st_checkcheat
    beqz a0, 12f
    call st_givearsenal
    li a0, TXT_CHEAT_WEAPONS
    call st_setmsg
    j 30f
12: li a0, CHEAT_AMMO_KEYS
    mv a1, s0
    call st_checkcheat
    beqz a0, 14f
    call st_givearsenal
    li t0, 1
    sw t0, PL_CARDS+0(s1)
    sw t0, PL_CARDS+4(s1)
    sw t0, PL_CARDS+8(s1)
    sw t0, PL_CARDS+12(s1)
    sw t0, PL_CARDS+16(s1)
    sw t0, PL_CARDS+20(s1)
    li a0, TXT_CHEAT_WEAPONS_AND_KEYS
    call st_setmsg
    j 30f
14: li a0, CHEAT_CHANGE_MUSIC
    mv a1, s0
    call st_checkcheat
    beqz a0, 20f
    li a0, TXT_CHEAT_MUSIC
    call st_setmsg
    li a0, CHEAT_CHANGE_MUSIC
    call st_getparam
    la t0, st_parambuf
    lbu t1, 0(t0)
    lbu t2, 1(t0)
    la t3, gamemode
    lw t3, 0(t3)
    li t4, GM_COMMERCIAL
    beq t3, t4, 15f
    la t3, gameversion
    lw t3, 0(t3)
    li t4, GV_ULTIMATE
    bne t3, t4, 15f
    # Doom 1 from Ultimate on: n = 9*(a-1) + (b-1)
    addi t1, t1, -'1'
    addi t2, t2, -'1'
    li t3, 9
    mulw t1, t1, t3
    addw t1, t1, t2
    li t3, 31
    bgt t1, t3, 17f
    addiw a0, t1, MUS_E1M1
    j 16f
15: # Doom II numbering: n = 10*a + b
    addi t1, t1, -'0'
    addi t2, t2, -'0'
    li t3, 10
    mulw t1, t1, t3
    addw t1, t1, t2
    li t3, 35
    bgt t1, t3, 17f
    addiw a0, t1, MUS_RUNNIN-1
16: blez a0, 18f
    li a1, 1
    call S_ChangeMusic
    j 30f
17: li a0, TXT_CHEAT_NO_SUCH_MUSIC
    call st_setmsg
    j 30f
18: FATAL "idmus: music number before the first piece"
20: li s2, CHEAT_NO_CLIPPING_1
    la t0, gamemode
    lw t0, 0(t0)
    li t1, GM_COMMERCIAL
    bne t0, t1, 21f
    li s2, CHEAT_NO_CLIPPING_2
21: mv a0, s2
    mv a1, s0
    call st_checkcheat
    beqz a0, 30f
    lw t0, PL_CHEATS(s1)
    xori t0, t0, CF_NOCLIP
    sw t0, PL_CHEATS(s1)
    andi t0, t0, CF_NOCLIP
    li a0, TXT_CHEAT_NO_CLIPPING_ON
    bnez t0, 22f
    li a0, TXT_CHEAT_NO_CLIPPING_OFF
22: call st_setmsg
30: # ---- group 2: power-ups
    li s2, 0
31: addi a0, s2, CHEAT_INVINCIBILITY
    mv a1, s0
    call st_checkcheat
    beqz a0, 34f
    slli t0, s2, 2
    add t0, t0, s1
    lw t1, PL_POWERS(t0)
    bnez t1, 32f
    mv a0, s1
    mv a1, s2
    call P_GivePower
    j 33f
32: li t1, 1
    li t2, PW_STRENGTH
    bne s2, t2, 35f
    li t1, 0
35: sw t1, PL_POWERS(t0)
33: li a0, TXT_CHEAT_POWER_UP_TOGGLED
    call st_setmsg
34: addi s2, s2, 1
    li t0, 6
    blt s2, t0, 31b
    # ---- group 3
    li a0, CHEAT_BEHOLD_MENU
    mv a1, s0
    call st_checkcheat
    beqz a0, 40f
    li a0, TXT_CHEAT_POWER_UP_LIST
    call st_setmsg
    j 60f
40: li a0, CHEAT_CHAINSAW
    mv a1, s0
    call st_checkcheat
    beqz a0, 42f
    li t0, 1
    sw t0, PL_WEAPONOWNED+WP_CHAINSAW*4(s1)
    sw t0, PL_POWERS+PW_INVULNERABILITY*4(s1)
    li a0, TXT_CHEAT_CHAINSAW
    call st_setmsg
    j 60f
42: li a0, CHEAT_PLAYER_POSITION
    mv a1, s0
    call st_checkcheat
    beqz a0, 60f
    ld t0, PL_MO(s1)
    beqz t0, 60f
    la a0, st_posbuf
    la t1, textptrs
    ld a1, TXT_CHEAT_POSITION*8(t1)
    lw a2, MO_ANGLE(t0)
    lw a3, MO_X(t0)
    lw a4, MO_Y(t0)
    call hu_sprintf
    la t0, st_posbuf
    sd t0, PL_MESSAGE(s1)
60: # ---- group 4: level warp
    li a0, CHEAT_LEVEL_WARP
    mv a1, s0
    call st_checkcheat
    beqz a0, 99f
    li a0, CHEAT_LEVEL_WARP
    call st_getparam
    la t0, st_parambuf
    lbu t1, 0(t0)
    lbu t2, 1(t0)
    addi t1, t1, -'0'
    addi t2, t2, -'0'
    la t3, gamemode
    lw t3, 0(t3)
    li t4, GM_COMMERCIAL
    bne t3, t4, 61f
    li t3, 10
    mulw t1, t1, t3
    addw s3, t1, t2             # map
    li s2, 0                    # episode 0 (13.2 decision 12)
    li t3, 1
    blt s3, t3, 99f
    li t3, 40
    bgt s3, t3, 99f
    j 65f
61: mv s2, t1
    mv s3, t2
    li t3, 1
    blt s2, t3, 99f
    blt s3, t3, 99f
    li t3, 9
    bgt s3, t3, 99f
    li t3, 3
    la t4, gameversion
    lw t4, 0(t4)
    li t5, GV_ULTIMATE
    beq t4, t5, 62f
    la t4, gamemode
    lw t4, 0(t4)
    li t5, GM_RETAIL
    bne t4, t5, 63f
62: li t3, 4
63: bgt s2, t3, 99f
65: li a0, TXT_CHEAT_CHANGING_LEVEL
    call st_setmsg
    la t0, gameskill
    lw a0, 0(t0)
    mv a1, s2
    mv a2, s3
    call G_DeferedInitNew
99: FLEAVE 4

# st_givearsenal (s1 = player): armor 200 class 2, all weapons, full ammo
st_givearsenal:
    li t0, 200
    sw t0, PL_ARMORPOINTS(s1)
    li t0, 2
    sw t0, PL_ARMORTYPE(s1)
    li t0, 1
    li t1, 0
1:  slli t2, t1, 2
    add t2, t2, s1
    sw t0, PL_WEAPONOWNED(t2)
    addi t1, t1, 1
    li t3, NUMWEAPONS
    blt t1, t3, 1b
    li t1, 0
2:  slli t2, t1, 2
    add t2, t2, s1
    lw t3, PL_MAXAMMO(t2)
    sw t3, PL_AMMO(t2)
    addi t1, t1, 1
    li t3, NUMAMMO
    blt t1, t3, 2b
    ret

# ---------------------------------------------------------------- ST_Start
.globl ST_Start
ST_Start:
    FENTER 2
    # the creation of the local player's body shows palette 0 (10 §1.5)
    la t0, st_lupalette
    lw a0, 0(t0)
    call W_CacheLumpNum
    call I_SetPalette
    call st_plr
    mv s0, a0
    li t0, 1
    la t1, st_firsttime
    sw t0, 0(t1)
    la t1, st_statusbaron
    sw t0, 0(t1)
    la t1, st_clock
    sw zero, 0(t1)
    la t1, st_faceindex
    sw zero, 0(t1)
    li t0, -1
    la t1, st_palette
    sw t0, 0(t1)
    la t1, st_oldhealth
    sw t0, 0(t1)
    la t1, st_keyboxes
    sw t0, 0(t1)
    sw t0, 4(t1)
    sw t0, 8(t1)
    la t1, st_arms_old
    li t2, 6
1:  sw t0, 0(t1)
    addi t1, t1, 4
    addi t2, t2, -1
    bnez t2, 1b
    la t1, st_face_old
    sw t0, 0(t1)
    la t1, st_keys_old
    sw t0, 0(t1)
    sw t0, 4(t1)
    sw t0, 8(t1)
    la t1, st_armsbg_old
    sw zero, 0(t1)
    la t1, st_oldweapons
    li t2, 0
2:  slli t3, t2, 2
    add t4, s0, t3
    lw t4, PL_WEAPONOWNED(t4)
    add t5, t1, t3
    sw t4, 0(t5)
    addi t2, t2, 1
    li t3, NUMWEAPONS
    blt t2, t3, 2b
    FLEAVE 2

# ---------------------------------------------------------------- ST_Ticker
.globl ST_Ticker
ST_Ticker:
    FENTER 2
    la t0, st_clock
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    call M_Random
    la t0, st_randomnumber
    sw a0, 0(t0)
    call st_plr
    mv s0, a0
    # ready weapon ammo pointer
    lw t0, PL_READYWEAPON(s0)
    li t1, 24
    mul t0, t0, t1
    la t1, weaponinfo
    add t0, t0, t1
    lw t0, WI_AMMO(t0)
    la t2, st_largeammo
    li t1, AM_NOAMMO
    beq t0, t1, 1f
    slli t0, t0, 2
    add t2, s0, t0
    addi t2, t2, PL_AMMO
1:  la t0, st_readyptr
    sd t2, 0(t0)
    # keys
    la t0, st_keyboxes
    li t1, 0
2:  slli t2, t1, 2
    add t3, s0, t2
    lw t4, PL_CARDS(t3)
    li t5, -1
    beqz t4, 3f
    mv t5, t1
3:  lw t4, PL_CARDS+12(t3)
    beqz t4, 4f
    addi t5, t1, 3
4:  add t3, t0, t2
    sw t5, 0(t3)
    addi t1, t1, 1
    li t2, 3
    blt t1, t2, 2b
    call st_updateface
    la t0, deathmatch
    lw t0, 0(t0)
    seqz t1, t0
    la t2, st_notdeathmatch
    sw t1, 0(t2)
    la t2, st_statusbaron
    lw t2, 0(t2)
    and t1, t1, t2
    la t3, st_armson
    sw t1, 0(t3)
    snez t1, t0
    and t1, t1, t2
    la t3, st_fragson
    sw t1, 0(t3)
    # frags
    li t1, 0                    # sum
    li t2, 0
    la t3, consoleplayer
    lw t3, 0(t3)
5:  slli t4, t2, 2
    add t4, t4, s0
    lw t4, PL_FRAGS(t4)
    beq t2, t3, 6f
    addw t1, t1, t4
    j 7f
6:  subw t1, t1, t4
7:  addi t2, t2, 1
    li t4, MAXPLAYERS
    blt t2, t4, 5b
    la t0, st_fragscount
    sw t1, 0(t0)
    lw t0, PL_HEALTH(s0)
    la t1, st_oldhealth
    sw t0, 0(t1)
    FLEAVE 2

# st_painoffset (s0 = player) -> a0
st_painoffset:
    lw t0, PL_HEALTH(s0)
    li t1, 100
    ble t0, t1, 1f
    li t0, 100
1:  la t2, st_calc_old
    lw t3, 0(t2)
    la t4, st_calc_last
    beq t0, t3, 2f
    sw t0, 0(t2)
    subw t1, t1, t0
    li t3, 5
    mulw t1, t1, t3
    li t3, 101
    divw t1, t1, t3
    slliw t1, t1, 3
    sw t1, 0(t4)
2:  lw a0, 0(t4)
    ret

# st_updateface (s0 = player): 10 §1.4
st_updateface:
    FENTER 5
    la s1, st_priority
    lw s2, 0(s1)                # priority
    # 1. dead
    li t0, 10
    bge s2, t0, 10f
    lw t0, PL_HEALTH(s0)
    bnez t0, 10f
    li s2, 9
    li a0, ST_DEADFACE
    li a1, 1
    call st_setface
10: # 2. new weapon
    li t0, 9
    bge s2, t0, 20f
    lw t0, PL_BONUSCOUNT(s0)
    beqz t0, 20f
    li t3, 0                    # doevilgrin
    li t1, 0
    la t2, st_oldweapons
11: slli t4, t1, 2
    add t5, t2, t4
    add t4, t4, s0
    lw t4, PL_WEAPONOWNED(t4)
    lw t6, 0(t5)
    beq t4, t6, 12f
    li t3, 1
    sw t4, 0(t5)
12: addi t1, t1, 1
    li t4, NUMWEAPONS
    blt t1, t4, 11b
    beqz t3, 20f
    li s2, 8
    call st_painoffset
    addi a0, a0, ST_EVILGRINOFFSET
    li a1, 70
    call st_setface
20: # 3. attacked
    li t0, 8
    bge s2, t0, 30f
    lw t0, PL_DAMAGECOUNT(s0)
    beqz t0, 30f
    ld s3, PL_ATTACKER(s0)
    beqz s3, 30f
    ld t1, PL_MO(s0)
    beq s3, t1, 30f
    li s2, 7
    lw t0, PL_HEALTH(s0)
    la t1, st_oldhealth
    lw t1, 0(t1)
    subw t0, t0, t1
    li t1, 20
    ble t0, t1, 21f
    call st_painoffset
    addi a0, a0, ST_OUCHOFFSET
    li a1, 35
    call st_setface
    j 30f
21: ld s4, PL_MO(s0)
    lw a0, MO_X(s4)
    lw a1, MO_Y(s4)
    lw a2, MO_X(s3)
    lw a3, MO_Y(s3)
    call R_PointToAngle2        # badguyangle
    lw t1, MO_ANGLE(s4)
    bleu a0, t1, 22f
    subw t2, a0, t1             # diffang
    li t3, ANG180
    sext.w t3, t3
    sgtu t4, t2, t3             # i = diffang > ANG180
    j 23f
22: subw t2, t1, a0
    li t3, ANG180
    sext.w t3, t3
    sgtu t4, t2, t3
    xori t4, t4, 1              # i = diffang <= ANG180
23: mv s3, t2
    mv s4, t4
    call st_painoffset
    li t0, ANG45
    bgeu s3, t0, 24f
    addi a0, a0, ST_RAMPAGEOFFSET
    j 26f
24: beqz s4, 25f
    addi a0, a0, ST_TURNOFFSET
    j 26f
25: addi a0, a0, ST_TURNOFFSET+1
26: li a1, 35
    call st_setface
30: # 4. other damage
    li t0, 7
    bge s2, t0, 40f
    lw t0, PL_DAMAGECOUNT(s0)
    beqz t0, 40f
    lw t0, PL_HEALTH(s0)
    la t1, st_oldhealth
    lw t1, 0(t1)
    subw t0, t0, t1
    li t1, 20
    ble t0, t1, 31f
    li s2, 7
    call st_painoffset
    addi a0, a0, ST_OUCHOFFSET
    j 32f
31: li s2, 6
    call st_painoffset
    addi a0, a0, ST_RAMPAGEOFFSET
32: li a1, 35
    call st_setface
40: # 5. firing
    li t0, 6
    bge s2, t0, 50f
    la s3, st_lastattack
    lw t0, PL_ATTACKDOWN(s0)
    beqz t0, 43f
    lw t1, 0(s3)
    li t2, -1
    bne t1, t2, 41f
    li t1, 70
    sw t1, 0(s3)
    j 50f
41: addiw t1, t1, -1
    sw t1, 0(s3)
    bnez t1, 50f
    li s2, 5
    call st_painoffset
    addi a0, a0, ST_RAMPAGEOFFSET
    li a1, 1
    call st_setface
    li t1, 1
    sw t1, 0(s3)
    j 50f
43: li t1, -1
    sw t1, 0(s3)
50: # 6. god
    li t0, 5
    bge s2, t0, 60f
    lw t0, PL_CHEATS(s0)
    andi t0, t0, CF_GODMODE
    lw t1, PL_POWERS+PW_INVULNERABILITY*4(s0)
    or t0, t0, t1
    beqz t0, 60f
    li s2, 4
    li a0, ST_GODFACE
    li a1, 1
    call st_setface
60: # 7. straight
    la t0, st_facecount
    lw t1, 0(t0)
    bnez t1, 61f
    call st_painoffset
    la t0, st_randomnumber
    lw t0, 0(t0)
    li t1, 3
    remw t0, t0, t1
    addw a0, a0, t0
    li a1, 17
    call st_setface
    li s2, 0
61: la t0, st_facecount
    lw t1, 0(t0)
    addiw t1, t1, -1
    sw t1, 0(t0)
    sw s2, 0(s1)
    FLEAVE 5

# st_setface(a0 = index, a1 = count)
st_setface:
    la t0, st_faceindex
    sw a0, 0(t0)
    la t0, st_facecount
    sw a1, 0(t0)
    ret

# ---------------------------------------------------------------- palette
st_dopalette:
    FENTER 2
    call st_plr
    lw t0, PL_DAMAGECOUNT(a0)
    lw t1, PL_POWERS+PW_STRENGTH*4(a0)
    beqz t1, 1f
    sraiw t1, t1, 6
    li t2, 12
    subw t1, t2, t1
    ble t1, t0, 1f
    mv t0, t1
1:  beqz t0, 2f
    addiw t0, t0, 7
    sraiw t0, t0, 3
    li t1, 7
    ble t0, t1, 11f
    li t0, 7
11: addi s0, t0, 1
    j 5f
2:  lw t0, PL_BONUSCOUNT(a0)
    beqz t0, 3f
    addiw t0, t0, 7
    sraiw t0, t0, 3
    li t1, 3
    ble t0, t1, 21f
    li t0, 3
21: addi s0, t0, 9
    j 5f
3:  lw t0, PL_POWERS+PW_IRONFEET*4(a0)
    li s0, 13
    li t1, 4*32
    bgt t0, t1, 5f
    andi t0, t0, 8
    bnez t0, 5f
    li s0, 0
5:  la t0, st_palette
    lw t1, 0(t0)
    beq t1, s0, 9f
    sw s0, 0(t0)
    la t0, st_lupalette
    lw a0, 0(t0)
    call W_CacheLumpNum
    li t0, 768
    mul t0, t0, s0
    add a0, a0, t0
    call I_SetPalette
9:  FLEAVE 2

# ---------------------------------------------------------------- drawing
# st_drawnum(a0 = x, a1 = y, a2 = digits, a3 = patch table, a4 = value)
st_drawnum:
    FENTER 8
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    sext.w s4, a4
    ld t0, 0(s3)
    lh s5, PATCH_WIDTH(t0)      # w
    lh t1, PATCH_HEIGHT(t0)     # h
    li s6, 0                    # neg
    bgez s4, 2f
    li s6, 1
    li t2, 2
    bne s2, t2, 1f
    li t2, -9
    bge s4, t2, 11f
    mv s4, t2
    j 11f
1:  li t2, 3
    bne s2, t2, 11f
    li t2, -99
    bge s4, t2, 11f
    mv s4, t2
11: negw s4, s4
2:  mul t2, s2, s5
    sub a0, s0, t2              # x - digits*w
    mv a5, a0
    addi a1, s1, -ST_Y
    bltz a1, 90f
    la a2, screen4
    mv a3, t2
    mv a4, t1
    mv a6, s1
    la a7, screen0
    call V_CopyRect
    li t0, 1994
    beq s4, t0, 9f
    mv s7, s0                   # x
    bnez s4, 3f
    sub a0, s7, s5
    mv a1, s1
    ld a2, 0(s3)
    call V_DrawPatch
3:  beqz s4, 4f
    beqz s2, 4f
    addi s2, s2, -1
    sub s7, s7, s5
    li t0, 10
    remw t1, s4, t0
    divw s4, s4, t0
    slli t1, t1, 3
    add t1, t1, s3
    ld a2, 0(t1)
    mv a0, s7
    mv a1, s1
    call V_DrawPatch
    j 3b
4:  beqz s6, 9f
    la t0, st_minus
    ld a2, 0(t0)
    beqz a2, 9f
    addi a0, s7, -8
    mv a1, s1
    call V_DrawPatch
9:  FLEAVE 8
90: FATAL "drawNum: n->y - ST_Y < 0"

# st_restore(a0 = x, a1 = y, a2 = patch): copy the field of the patch from the empty bar
st_restore:
    lh t0, PATCH_LEFTOFS(a2)
    sub a0, a0, t0
    lh t0, PATCH_TOPOFS(a2)
    sub a1, a1, t0
    lh a3, PATCH_WIDTH(a2)
    lh a4, PATCH_HEIGHT(a2)
    mv a5, a0
    mv a6, a1
    addi a1, a1, -ST_Y
    bltz a1, 1f
    la a2, screen4
    la a7, screen0
    tail V_CopyRect
1:  FATAL "updateMultIcon: y - ST_Y < 0"

# st_multicon(a0 = x, a1 = y, a2 = patch table, a3 = inum, a4 = &oldinum, a5 = refresh)
st_multicon:
    FENTER 6
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    mv s4, a4
    lw t0, 0(s4)
    bne t0, s3, 1f
    beqz a5, 9f
1:  li t1, -1
    beq s3, t1, 9f
    beq t0, t1, 2f
    slli t0, t0, 3
    add t0, t0, s2
    ld a2, 0(t0)
    mv a0, s0
    mv a1, s1
    call st_restore
2:  slli t0, s3, 3
    add t0, t0, s2
    ld a2, 0(t0)
    mv a0, s0
    mv a1, s1
    call V_DrawPatch
    sw s3, 0(s4)
9:  FLEAVE 6

# st_drawwidgets(a0 = refresh)
st_drawwidgets:
    FENTER 6
    mv s0, a0
    call st_plr
    mv s1, a0
    la t0, deathmatch
    lw t0, 0(t0)
    la t1, st_statusbaron
    lw s2, 0(t1)                # status bar on
    seqz t2, t0
    and t2, t2, s2
    la t3, st_armson
    sw t2, 0(t3)
    snez t2, t0
    and t2, t2, s2
    la t3, st_fragson
    sw t2, 0(t3)
    beqz s2, 50f
    # ready ammo
    li a0, 44
    li a1, 171
    li a2, 3
    la a3, st_tallnum
    la t0, st_readyptr
    ld t0, 0(t0)
    lw a4, 0(t0)
    call st_drawnum
    # ammo and maximum, by ammo number
    li s3, 0
1:  la t0, st_ammoy
    slli t1, s3, 2
    add t0, t0, t1
    lw s4, 0(t0)
    add t1, t1, s1
    lw a4, PL_AMMO(t1)
    li a0, 288
    mv a1, s4
    li a2, 3
    la a3, st_shortnum
    call st_drawnum
    slli t1, s3, 2
    add t1, t1, s1
    lw a4, PL_MAXAMMO(t1)
    li a0, 314
    mv a1, s4
    li a2, 3
    la a3, st_shortnum
    call st_drawnum
    addi s3, s3, 1
    li t0, 4
    blt s3, t0, 1b
    # health
    beqz s0, 2f
    li a0, 90
    li a1, 171
    la t0, st_percent
    ld a2, 0(t0)
    call V_DrawPatch
2:  li a0, 90
    li a1, 171
    li a2, 3
    la a3, st_tallnum
    lw a4, PL_HEALTH(s1)
    call st_drawnum
    # armor
    beqz s0, 3f
    li a0, 221
    li a1, 171
    la t0, st_percent
    ld a2, 0(t0)
    call V_DrawPatch
3:  li a0, 221
    li a1, 171
    li a2, 3
    la a3, st_tallnum
    lw a4, PL_ARMORPOINTS(s1)
    call st_drawnum
    # arms panel (binary icon)
    la t0, st_notdeathmatch
    lw t1, 0(t0)
    la t2, st_armsbg_old
    lw t3, 0(t2)
    bne t1, t3, 4f
    beqz s0, 6f
4:  sw t1, 0(t2)
    la t0, st_armsbg
    ld a2, 0(t0)
    li a0, 104
    li a1, 168
    beqz t1, 5f
    call V_DrawPatch
    j 6f
5:  call st_restore
6:  # weapon numbers
    la t0, st_armson
    lw t0, 0(t0)
    beqz t0, 20f
    li s3, 0
7:  li t0, 3
    remw t1, s3, t0
    divw t2, s3, t0
    li t3, 12
    mulw t1, t1, t3
    addi a0, t1, 111
    li t3, 10
    mulw t2, t2, t3
    addi a1, t2, 172
    la a2, st_arms
    slli t0, s3, 4
    add a2, a2, t0
    slli t0, s3, 2
    add t1, t0, s1
    lw a3, PL_WEAPONOWNED+4(t1)
    la a4, st_arms_old
    add a4, a4, t0
    mv a5, s0
    call st_multicon
    addi s3, s3, 1
    li t0, 6
    blt s3, t0, 7b
20: # face
    li a0, 143
    li a1, 168
    la a2, st_faces
    la t0, st_faceindex
    lw a3, 0(t0)
    la a4, st_face_old
    mv a5, s0
    call st_multicon
    # keys
    li s3, 0
21: li t0, 10
    mulw t0, t0, s3
    addi a1, t0, 171
    li a0, 239
    la a2, st_keys
    la t0, st_keyboxes
    slli t1, s3, 2
    add t0, t0, t1
    lw a3, 0(t0)
    la a4, st_keys_old
    add a4, a4, t1
    mv a5, s0
    call st_multicon
    addi s3, s3, 1
    li t0, 3
    blt s3, t0, 21b
50: # frags
    la t0, st_fragson
    lw t0, 0(t0)
    beqz t0, 9f
    li a0, 138
    li a1, 171
    li a2, 2
    la a3, st_tallnum
    la t0, st_fragscount
    lw a4, 0(t0)
    call st_drawnum
9:  FLEAVE 6

# ---------------------------------------------------------------- ST_Drawer
.globl ST_Drawer
ST_Drawer:
    FENTER 2
    seqz t0, a0
    la t1, automapactive
    lw t1, 0(t1)
    or t0, t0, t1
    snez t0, t0
    la t1, st_statusbaron
    sw t0, 0(t1)
    mv s0, a1
    call st_dopalette
    la t0, st_firsttime
    lw t1, 0(t0)
    or t1, t1, s0
    beqz t1, 5f
    sw zero, 0(t0)
    la t0, st_statusbaron
    lw t0, 0(t0)
    beqz t0, 4f
    li a0, 0
    li a1, 0
    la t0, st_sbar
    ld a2, 0(t0)
    la a3, screen4
    call V_DrawPatchBuf
    la t0, st_sbarr
    ld a2, 0(t0)
    beqz a2, 2f
    li a0, 104
    li a1, 0
    la a3, screen4
    call V_DrawPatchBuf
2:  la t0, netgame
    lw t0, 0(t0)
    beqz t0, 3f
    li a0, 143
    li a1, 0
    la t0, st_faceback
    ld a2, 0(t0)
    la a3, screen4
    call V_DrawPatchBuf
3:  li a0, 0
    li a1, 0
    la a2, screen4
    li a3, SCREENWIDTH
    li a4, 32
    li a5, 0
    li a6, ST_Y
    la a7, screen0
    call V_CopyRect
4:  li a0, 1
    call st_drawwidgets
    FLEAVE 2
5:  li a0, 0
    call st_drawwidgets
    FLEAVE 2
