# g_game.s - game flow: commands, tic, new game / level / exit, rebirth,
# demo playback (spec 01, 12, 16).
.include "defs.inc"

.equ SLOWTURNTICS, 6
.equ BODYQUESIZE, 32
.equ DEMOMARKER, 0x80
.equ BACKUPTICS, 16
.equ PARTABLEN, 100

# KEYDOWN rd, keyvar : rd = gamekeydown[keyvar]
.macro KEYDOWN rd, var
    lw \rd, \var
    andi \rd, \rd, 255
    la t6, gamekeydown
    add t6, t6, \rd
    lbu \rd, 0(t6)
.endm
# MOUSEB rd, var : rd = mousebuttons[var] (var -1 = none)
.macro MOUSEB rd, var
    lw \rd, \var
    la t6, mousebuttons
    add t6, t6, \rd
    lbu \rd, 0(t6)
.endm
.macro JOYB rd, var
    lw \rd, \var
    la t6, joybuttons
    add t6, t6, \rd
    lbu \rd, 0(t6)
.endm
# PLAYERPTR rd, idxreg : rd = &players[idx]
.macro PLAYERPTR rd, idx
    li \rd, SIZEOF_PLAYER
    mul \rd, \rd, \idx
    la t6, players
    add \rd, \rd, t6
.endm

.section .text

# ------------------------------------------------------------------ G_BuildTiccmd(a0 = cmd)
.globl G_BuildTiccmd
G_BuildTiccmd:
    FENTER 11
    mv s0, a0
    sd zero, 0(s0)
    # strafe -> s1
    KEYDOWN s1, key_strafe
    MOUSEB t0, mousebstrafe
    or s1, s1, t0
    JOYB t0, joybstrafe
    or s1, s1, t0
    # run -> s2
    KEYDOWN s2, key_speed
    MOUSEB t0, mousebspeed
    or s2, s2, t0
    lw t0, joybspeed
    li t1, 20
    blt t0, t1, 1f
    li s2, 1
    j 2f
1:  JOYB t0, joybspeed
    or s2, s2, t0
2:  snez s2, s2
    snez s1, s1
    li s3, 0                    # forward
    li s4, 0                    # side
    li s9, 0                    # angleturn
    li s10, 0                   # buttons
    KEYDOWN s6, key_right
    MOUSEB t0, mousebturnright
    or s6, s6, t0
    KEYDOWN s7, key_left
    MOUSEB t0, mousebturnleft
    or s7, s7, t0
    lw s8, joyxmove
    or t0, s6, s7
    snez t1, s8
    or t0, t0, t1
    lw t2, turnheld
    addiw t2, t2, 1
    bnez t0, 3f
    li t2, 0
3:  sw t2, turnheld, t3
    mv s5, s2
    li t3, SLOWTURNTICS
    bge t2, t3, 4f
    li s5, 2
4:  la t0, sidemove
    slli t1, s2, 2
    add t0, t0, t1
    lw t4, 0(t0)                # side speed
    la t0, angleturntab
    slli t1, s5, 2
    add t0, t0, t1
    lw t5, 0(t0)                # turn speed
    beqz s1, 5f
    beqz s6, 41f
    addw s4, s4, t4
41: beqz s7, 42f
    subw s4, s4, t4
42: blez s8, 43f
    addw s4, s4, t4
43: bgez s8, 6f
    subw s4, s4, t4
    j 6f
5:  beqz s6, 51f
    subw s9, s9, t5
51: beqz s7, 52f
    addw s9, s9, t5
52: blez s8, 53f
    subw s9, s9, t5
53: bgez s8, 6f
    addw s9, s9, t5
6:  la t0, forwardmove
    slli t1, s2, 2
    add t0, t0, t1
    lw s5, 0(t0)                # forward speed
    KEYDOWN t0, key_up
    beqz t0, 61f
    addw s3, s3, s5
61: KEYDOWN t0, key_down
    beqz t0, 62f
    subw s3, s3, s5
62: lw t0, joyymove
    bgez t0, 63f
    addw s3, s3, s5
63: blez t0, 64f
    subw s3, s3, s5
64: KEYDOWN t0, key_strafeleft
    JOYB t1, joybstrafeleft
    or t0, t0, t1
    MOUSEB t1, mousebstrafeleft
    or t0, t0, t1
    beqz t0, 65f
    subw s4, s4, t4
65: KEYDOWN t0, key_straferight
    JOYB t1, joybstraferight
    or t0, t0, t1
    MOUSEB t1, mousebstraferight
    or t0, t0, t1
    beqz t0, 66f
    addw s4, s4, t4
66: # fire
    KEYDOWN t0, key_fire
    MOUSEB t1, mousebfire
    or t0, t0, t1
    JOYB t1, joybfire
    or t0, t0, t1
    beqz t0, 67f
    ori s10, s10, BT_ATTACK
67: KEYDOWN t0, key_use
    JOYB t1, joybuse
    or t0, t0, t1
    MOUSEB t1, mousebuse
    or t0, t0, t1
    beqz t0, 68f
    ori s10, s10, BT_USE
    sw zero, dclicks, t1
68: # weapon change
    lw t0, gamestate
    bnez t0, 7f
    lw a0, next_weapon
    beqz a0, 7f
    call G_NextWeapon
    slli a0, a0, BT_WEAPONSHIFT
    ori a0, a0, BT_CHANGE
    or s10, s10, a0
    j 8f
7:  li t1, 0
    la t2, key_weapon1
71: lw t0, 0(t2)
    andi t0, t0, 255
    la t6, gamekeydown
    add t6, t6, t0
    lbu t0, 0(t6)
    bnez t0, 72f
    addi t1, t1, 1
    addi t2, t2, 4
    li t3, 8
    blt t1, t3, 71b
    j 8f
72: slli t1, t1, BT_WEAPONSHIFT
    ori t1, t1, BT_CHANGE
    or s10, s10, t1
8:  sw zero, next_weapon, t0
    MOUSEB t0, mousebforward
    beqz t0, 81f
    addw s3, s3, s5
81: MOUSEB t0, mousebbackward
    beqz t0, 82f
    subw s3, s3, s5
82: lw t0, dclick_use
    beqz t0, 9f
    # double click of the forward mouse button
    MOUSEB t0, mousebforward
    snez t0, t0
    lw t1, dclickstate
    lw t2, dclicktime
    beq t0, t1, 84f
    li t3, 1
    ble t2, t3, 84f
    sw t0, dclickstate, t3
    lw t1, dclicks
    beqz t0, 83f
    addiw t1, t1, 1
83: li t3, 2
    bne t1, t3, 831f
    ori s10, s10, BT_USE
    sw zero, dclicks, t3
    j 85f
831: sw t1, dclicks, t3
    sw zero, dclicktime, t3
    j 85f
84: addiw t2, t2, 1
    sw t2, dclicktime, t3
    li t3, 20
    ble t2, t3, 85f
    sw zero, dclicks, t3
    sw zero, dclickstate, t3
85: # double click of the strafe button
    MOUSEB t0, mousebstrafe
    JOYB t1, joybstrafe
    or t0, t0, t1
    snez t0, t0
    lw t1, dclickstate2
    lw t2, dclicktime2
    beq t0, t1, 87f
    li t3, 1
    ble t2, t3, 87f
    sw t0, dclickstate2, t3
    lw t1, dclicks2
    beqz t0, 86f
    addiw t1, t1, 1
86: li t3, 2
    bne t1, t3, 861f
    ori s10, s10, BT_USE
    sw zero, dclicks2, t3
    j 9f
861: sw t1, dclicks2, t3
    sw zero, dclicktime2, t3
    j 9f
87: addiw t2, t2, 1
    sw t2, dclicktime2, t3
    li t3, 20
    ble t2, t3, 9f
    sw zero, dclicks2, t3
    sw zero, dclickstate2, t3
9:  # mouse movement
    lw t0, mousey
    addw s3, s3, t0
    lw t0, mousex
    beqz s1, 91f
    slliw t0, t0, 1
    addw s4, s4, t0
    j 92f
91: slliw t0, t0, 3
    subw s9, s9, t0
92: sw zero, mousex, t1
    sw zero, mousey, t1
    # limits
    lw t0, forwardmove+4
    negw t1, t0
    ble s3, t0, 93f
    mv s3, t0
93: bge s3, t1, 94f
    mv s3, t1
94: ble s4, t0, 95f
    mv s4, t0
95: bge s4, t1, 96f
    mv s4, t1
96: sb s3, TC_FORWARD(s0)
    sb s4, TC_SIDE(s0)
    sh s9, TC_ANGLETURN(s0)
    sb s10, TC_BUTTONS(s0)
    lw t0, sendpause
    beqz t0, 97f
    sw zero, sendpause, t1
    li t1, BT_SPECIAL | BTS_PAUSE
    sb t1, TC_BUTTONS(s0)
97: lw t0, sendsave
    beqz t0, 98f
    sw zero, sendsave, t1
    lw t1, savegameslot
    slli t1, t1, BTS_SAVESHIFT
    andi t1, t1, BTS_SAVEMASK
    ori t1, t1, BT_SPECIAL | BTS_SAVEGAME
    sb t1, TC_BUTTONS(s0)
98: FLEAVE 11

# G_WeaponSelectable(a0 = weapon) -> bool (local player)
G_WeaponSelectable:
    lw t0, gamemode
    li t1, WP_SUPERSHOTGUN
    bne a0, t1, 1f
    li t2, GM_COMMERCIAL
    bne t0, t2, 8f
1:  li t1, WP_PLASMA
    beq a0, t1, 2f
    li t1, WP_BFG
    bne a0, t1, 3f
2:  li t2, GM_SHAREWARE
    beq t0, t2, 8f
3:  lw t0, consoleplayer
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    slli t1, a0, 2
    add t1, t1, t0
    lw t1, PL_WEAPONOWNED(t1)
    beqz t1, 8f
    bnez a0, 9f
    lw t1, PL_WEAPONOWNED+WP_CHAINSAW*4(t0)
    beqz t1, 9f
    lw t1, PL_POWERS+PW_STRENGTH*4(t0)
    beqz t1, 8f
9:  li a0, 1
    ret
8:  li a0, 0
    ret

# G_NextWeapon(a0 = direction) -> weapon number for the command
G_NextWeapon:
    FENTER 4
    mv s0, a0
    lw t0, consoleplayer
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    lw t1, PL_PENDINGWEAPON(t0)
    li t2, WP_NOCHANGE
    bne t1, t2, 1f
    lw t1, PL_READYWEAPON(t0)
1:  la t2, weapon_order
    li s1, 0
2:  li t3, 9
    bge s1, t3, 3f
    add t3, t2, s1
    lbu t3, 0(t3)
    beq t3, t1, 3f
    addi s1, s1, 1
    j 2b
3:  mv s2, s1                   # start index
4:  addw s1, s1, s0
    addiw s1, s1, 9
    li t0, 9
    remw s1, s1, t0
    beq s1, s2, 5f
    la t2, weapon_order
    add t2, t2, s1
    lbu a0, 0(t2)
    call G_WeaponSelectable
    beqz a0, 4b
5:  la t2, weapon_num
    add t2, t2, s1
    lbu a0, 0(t2)
    FLEAVE 4

# ------------------------------------------------------------------ G_Responder(a0 = event) -> eaten
.globl G_Responder
G_Responder:
    FENTER 2
    mv s0, a0
    lw t0, EVT_TYPE(s0)
    lw t1, EVT_DATA1(s0)
    # view change (F12)
    lw t2, gamestate
    bnez t2, 1f
    bnez t0, 1f
    lw t3, key_spy
    bne t1, t3, 1f
    lw t3, singledemo
    bnez t3, 10f
    lw t3, deathmatch
    bnez t3, 1f
10: lw t2, displayplayer
    lw t5, consoleplayer
    la t4, playeringame
11: addiw t2, t2, 1
    li t3, MAXPLAYERS
    bne t2, t3, 12f
    li t2, 0
12: slli t3, t2, 2
    add t3, t3, t4
    lw t3, 0(t3)
    bnez t3, 13f
    bne t2, t5, 11b
13: sw t2, displayplayer, t3
    j 90f
1:  # title loop and demos: any key opens the menu
    lw t2, gameaction
    bnez t2, 2f
    lw t2, singledemo
    bnez t2, 2f
    lw t2, demoplayback
    bnez t2, 14f
    lw t2, gamestate
    li t3, GS_DEMOSCREEN
    bne t2, t3, 2f
14: beqz t0, 15f                # keydown
    li t3, EV_MOUSE
    beq t0, t3, 16f
    li t3, EV_JOYSTICK
    bne t0, t3, 91f
16: beqz t1, 91f
15: call M_StartControlPanel
    j 90f
2:  lw t2, gamestate
    bnez t2, 3f
    mv a0, s0
    call HU_Responder
    bnez a0, 90f
    mv a0, s0
    call ST_Responder
    bnez a0, 90f
    mv a0, s0
    call AM_Responder
    bnez a0, 90f
3:  lw t2, gamestate
    li t3, GS_FINALE
    bne t2, t3, 4f
    mv a0, s0
    call F_Responder
    bnez a0, 90f
4:  lw t0, EVT_TYPE(s0)
    lw t1, EVT_DATA1(s0)
    bnez t0, 5f
    # key down
    lw t2, key_prevweapon
    bne t1, t2, 41f
    li t3, -1
    sw t3, next_weapon, t2
    j 42f
41: lw t2, key_nextweapon
    bne t1, t2, 42f
    li t3, 1
    sw t3, next_weapon, t2
42: lw t2, key_pause
    bne t1, t2, 43f
    li t3, 1
    sw t3, sendpause, t2
    j 90f
43: li t2, 256
    bgeu t1, t2, 90f
    la t2, gamekeydown
    add t2, t2, t1
    li t3, 1
    sb t3, 0(t2)
    j 90f
5:  li t2, EV_KEYUP
    bne t0, t2, 6f
    li t2, 256
    bgeu t1, t2, 91f
    la t2, gamekeydown
    add t2, t2, t1
    sb zero, 0(t2)
    j 91f
6:  li t2, EV_MOUSE
    bne t0, t2, 7f
    la t2, mousebuttons
    li t3, 0
61: srlw t4, t1, t3
    andi t4, t4, 1
    add t5, t2, t3
    sb t4, 0(t5)
    addi t3, t3, 1
    li t4, 8
    blt t3, t4, 61b
    lw t2, mouseSensitivity
    addiw t2, t2, 5
    li t3, 10
    lw t4, EVT_DATA2(s0)
    mulw t4, t4, t2
    divw t4, t4, t3
    sw t4, mousex, t5
    lw t4, EVT_DATA3(s0)
    mulw t4, t4, t2
    divw t4, t4, t3
    sw t4, mousey, t5
    j 90f
7:  li t2, EV_JOYSTICK
    bne t0, t2, 91f
    la t2, joybuttons
    li t3, 0
71: srlw t4, t1, t3
    andi t4, t4, 1
    add t5, t2, t3
    sb t4, 0(t5)
    addi t3, t3, 1
    li t4, 20
    blt t3, t4, 71b
    lw t4, EVT_DATA2(s0)
    sw t4, joyxmove, t5
    lw t4, EVT_DATA3(s0)
    sw t4, joyymove, t5
90: li a0, 1
    FLEAVE 2
91: li a0, 0
    FLEAVE 2

# ------------------------------------------------------------------ G_Ticker
.globl G_Ticker
G_Ticker:
    FENTER 4
    # rebirths
    li s0, 0
1:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 2f
    PLAYERPTR t1, s0
    lw t2, PL_PLAYERSTATE(t1)
    li t3, PST_REBORN
    bne t2, t3, 2f
    mv a0, s0
    call G_DoReborn
2:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    # pending changes
10: lw t0, gameaction
    beqz t0, 20f
    li t1, GA_LOADLEVEL
    bne t0, t1, 11f
    call G_DoLoadLevel
    j 10b
11: li t1, GA_NEWGAME
    bne t0, t1, 12f
    call G_DoNewGame
    j 10b
12: li t1, GA_LOADGAME
    bne t0, t1, 13f
    call G_DoLoadGame
    j 10b
13: li t1, GA_SAVEGAME
    bne t0, t1, 14f
    call G_DoSaveGame
    j 10b
14: li t1, GA_PLAYDEMO
    bne t0, t1, 15f
    call G_DoPlayDemo
    j 10b
15: li t1, GA_COMPLETED
    bne t0, t1, 16f
    call G_DoCompleted
    j 10b
16: li t1, GA_VICTORY
    bne t0, t1, 17f
    sw zero, gameaction, t1
    call F_StartFinale
    j 10b
17: li t1, GA_WORLDDONE
    bne t0, t1, 18f
    call G_DoWorldDone
    j 10b
18: li t1, GA_SCREENSHOT
    bne t0, t1, 19f
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    la t2, textptrs
    ld t2, TXT_SCREENSHOT*8(t2)
    sd t2, PL_MESSAGE(t1)
19: sw zero, gameaction, t1
    j 10b
20: # commands of this tic
    li s0, 0
21: la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 29f
    PLAYERPTR s1, s0
    lw t0, consoleplayer
    la t2, zerocmd
    bne t0, s0, 22f
    lw t0, gametic
    andi t0, t0, BACKUPTICS-1
    slli t0, t0, 3
    la t2, localcmds
    add t2, t2, t0
22: lw t3, 0(t2)
    sw t3, PL_CMD(s1)
    lw t3, 4(t2)
    sw t3, PL_CMD+4(s1)
    lw t0, demoplayback
    beqz t0, 23f
    addi a0, s1, PL_CMD
    call G_ReadDemoTiccmd
23: # turbo warning
    lb t0, PL_CMD_FORWARD(s1)
    li t1, 50
    la t2, turbodetected
    slli t3, s0, 2
    add s2, t2, t3
    ble t0, t1, 24f
    li t1, 1
    sw t1, 0(s2)
24: lw t0, gametic
    andi t1, t0, 31
    bnez t1, 29f
    sraiw t1, t0, 5
    andi t1, t1, 3
    bne t1, s0, 29f
    lw t1, 0(s2)
    beqz t1, 29f
    sw zero, 0(s2)
    la a0, turbomessage
    la t0, textptrs
    ld a1, TXT_TURBO*8(t0)
    addi t1, s0, TXT_CHAT_PLAYER_0
    slli t1, t1, 3
    add t1, t1, t0
    ld a2, 0(t1)
    call G_FormatS
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    la t2, turbomessage
    sd t2, PL_MESSAGE(t1)
29: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 21b
    # pause and save buttons
    li s0, 0
30: la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 39f
    PLAYERPTR s1, s0
    lbu t0, PL_CMD_BUTTONS(s1)
    andi t1, t0, BT_SPECIAL
    beqz t1, 39f
    andi t1, t0, BT_SPECIALMASK
    li t2, BTS_PAUSE
    bne t1, t2, 32f
    lw t0, paused
    xori t0, t0, 1
    sw t0, paused, t1
    beqz t0, 31f
    call S_PauseSound
    j 39f
31: call S_ResumeSound
    j 39f
32: li t2, BTS_SAVEGAME
    bne t1, t2, 39f
    la t2, savedescription
    lbu t3, 0(t2)
    bnez t3, 33f
    mv a0, t2
    la a1, str_netgame
    li a2, 9
    call memcpy
    lbu t0, PL_CMD_BUTTONS(s1)
33: andi t0, t0, BTS_SAVEMASK
    srli t0, t0, BTS_SAVESHIFT
    sw t0, savegameslot, t1
    li t0, GA_SAVEGAME
    sw t0, gameaction, t1
39: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 30b
    # the phase
    lw t0, gamestate
    bnez t0, 41f
    call P_Ticker
    call ST_Ticker
    call AM_Ticker
    call HU_Ticker
    j 49f
41: li t1, GS_INTERMISSION
    bne t0, t1, 42f
    call WI_Ticker
    j 49f
42: li t1, GS_FINALE
    bne t0, t1, 43f
    call F_Ticker
    j 49f
43: li t1, GS_DEMOSCREEN
    bne t0, t1, 49f
    call D_PageTicker
49: FLEAVE 4

# G_FormatS(a0 = dst, a1 = fmt with one %s, a2 = string): dst max 80 bytes
G_FormatS:
    addi t3, a0, 79
1:  bgeu a0, t3, 9f
    lbu t0, 0(a1)
    beqz t0, 9f
    li t1, '%'
    bne t0, t1, 3f
    lbu t1, 1(a1)
    li t2, 's'
    bne t1, t2, 3f
    addi a1, a1, 2
2:  bgeu a0, t3, 9f
    lbu t0, 0(a2)
    beqz t0, 1b
    sb t0, 0(a0)
    addi a0, a0, 1
    addi a2, a2, 1
    j 2b
3:  sb t0, 0(a0)
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
9:  sb zero, 0(a0)
    ret

# ------------------------------------------------------------------ demos
# G_ReadDemoTiccmd(a0 = cmd)
G_ReadDemoTiccmd:
    ld t0, demo_p
    ld t1, demoend
    bgeu t0, t1, 9f
    lbu t2, 0(t0)
    li t3, DEMOMARKER
    beq t2, t3, 9f
    sb t2, TC_FORWARD(a0)
    lbu t2, 1(t0)
    sb t2, TC_SIDE(a0)
    lbu t2, 2(t0)
    slli t2, t2, 8
    sh t2, TC_ANGLETURN(a0)
    lbu t2, 3(t0)
    sb t2, TC_BUTTONS(a0)
    addi t0, t0, 4
    sd t0, demo_p, t1
    ret
9:  tail G_CheckDemoStatus

# G_CheckDemoStatus() -> bool
.globl G_CheckDemoStatus
G_CheckDemoStatus:
    FENTER 1
    lw t0, timingdemo
    beqz t0, 1f
    call I_GetTime
    lw t0, starttime
    subw a2, a0, t0
    lw a1, gametic
    la a0, str_timed
    call I_Printf
    li a0, 0
    call I_Exit
1:  lw t0, demoplayback
    beqz t0, 8f
    lw t0, singledemo
    beqz t0, 2f
    li a0, 0
    call I_Exit
2:  sw zero, demoplayback, t0
    sw zero, netdemo, t0
    sw zero, netgame, t0
    sw zero, deathmatch, t0
    la t0, playeringame
    sw zero, 4(t0)
    sw zero, 8(t0)
    sw zero, 12(t0)
    sw zero, respawnparm, t0
    sw zero, fastparm, t0
    sw zero, nomonsters, t0
    sw zero, consoleplayer, t0
    call D_AdvanceDemo
    li a0, 1
    FLEAVE 1
8:  li a0, 0
    FLEAVE 1

# G_DeferedPlayDemo(a0 = lump name)
.globl G_DeferedPlayDemo
G_DeferedPlayDemo:
    sd a0, defdemoname, t0
    li t0, GA_PLAYDEMO
    sw t0, gameaction, t1
    ret

# G_TimeDemo(a0 = lump name)
.globl G_TimeDemo
G_TimeDemo:
    li t0, 1
    sw t0, timingdemo, t1
    sw t0, singletics, t1
    sd a0, defdemoname, t0
    li t0, GA_PLAYDEMO
    sw t0, gameaction, t1
    ret

G_DoPlayDemo:
    FENTER 5
    sw zero, gameaction, t0
    ld a0, defdemoname
    call W_GetNumForName
    mv s0, a0
    call W_LumpLength
    mv s1, a0
    mv a0, s0
    call W_CacheLumpNum
    mv s0, a0
    add t0, s0, s1
    sd t0, demoend, t1
    lbu a1, 0(s0)
    li t0, 109
    beq a1, t0, 1f
    li a2, 109
    la a0, str_demover
    call I_Error
1:  lbu s1, 1(s0)
    lbu s2, 2(s0)
    lbu s3, 3(s0)
    lbu t0, 4(s0)
    sw t0, deathmatch, t1
    lbu t0, 5(s0)
    snez t0, t0
    sw t0, respawnparm, t1
    lbu t0, 6(s0)
    snez t0, t0
    sw t0, fastparm, t1
    lbu t0, 7(s0)
    snez t0, t0
    sw t0, nomonsters, t1
    lbu t0, 8(s0)
    andi t0, t0, 3
    sw t0, consoleplayer, t1
    la t1, playeringame
    li t2, 0
2:  add t3, s0, t2
    lbu t3, 9(t3)
    snez t3, t3
    slli t4, t2, 2
    add t4, t4, t1
    sw t3, 0(t4)
    addi t2, t2, 1
    li t3, 4
    blt t2, t3, 2b
    lw t0, 4(t1)
    beqz t0, 3f
    li t0, 1
    sw t0, netgame, t1
    sw t0, netdemo, t1
3:  sw zero, precache, t0
    mv a0, s1
    mv a1, s2
    mv a2, s3
    call G_InitNew
    li t0, 1
    sw t0, precache, t1
    sw zero, usergame, t1
    sw t0, demoplayback, t1
    addi t0, s0, 13
    sd t0, demo_p, t1
    FLEAVE 5

# ------------------------------------------------------------------ new games and levels
# G_DeferedInitNew(skill, episode, map)
.globl G_DeferedInitNew
G_DeferedInitNew:
    sw a0, d_skill, t0
    sw a1, d_episode, t0
    sw a2, d_map, t0
    li t0, GA_NEWGAME
    sw t0, gameaction, t1
    ret

G_DoNewGame:
    FENTER 1
    sw zero, demoplayback, t0
    sw zero, netdemo, t0
    sw zero, netgame, t0
    sw zero, deathmatch, t0
    la t0, playeringame
    sw zero, 4(t0)
    sw zero, 8(t0)
    sw zero, 12(t0)
    sw zero, respawnparm, t0
    sw zero, fastparm, t0
    sw zero, nomonsters, t0
    sw zero, consoleplayer, t0
    lw a0, d_skill
    lw a1, d_episode
    lw a2, d_map
    call G_InitNew
    sw zero, gameaction, t0
    FLEAVE 1

# G_InitNew(a0 = skill, a1 = episode, a2 = map)
.globl G_InitNew
G_InitNew:
    FENTER 4
    mv s0, a0
    mv s1, a1
    mv s2, a2
    lw t0, paused
    beqz t0, 1f
    sw zero, paused, t0
    call S_ResumeSound
1:  li t0, 4
    ble s0, t0, 2f
    li s0, 4
2:  lw t0, gameversion
    li t1, GV_ULTIMATE
    blt t0, t1, 3f
    bnez s1, 5f
    li s1, 4
    j 5f
3:  li t0, 1
    bge s1, t0, 4f
    li s1, 1
4:  li t0, 3
    ble s1, t0, 5f
    li s1, 3
5:  lw t0, gamemode
    bnez t0, 6f                 # GM_SHAREWARE = 0
    li t1, 1
    ble s1, t1, 6f
    li s1, 1
6:  li t1, 1
    bge s2, t1, 7f
    li s2, 1
7:  li t1, GM_COMMERCIAL
    beq t0, t1, 8f
    li t1, 9
    ble s2, t1, 8f
    li s2, 9
8:  call M_ClearRandom
    li t0, 4
    li t1, 1
    beq s0, t0, 9f
    lw t1, respawnparm
    snez t1, t1
9:  sw t1, respawnmonsters, t0
    # fast monsters
    lw t0, fastparm
    bnez t0, 10f
    lw t1, gameskill
    li t2, 4
    bne s0, t2, 91f
    bne t1, t2, 10f
    j 12f
91: bne t1, t2, 12f
    # from nightmare to another skill: slower
    li t3, 477
    li t4, 489
    la t5, states
92: li t6, 40
    mul t6, t6, t3
    add t6, t6, t5
    lw a3, ST_TICS(t6)
    slliw a3, a3, 1
    sw a3, ST_TICS(t6)
    addi t3, t3, 1
    ble t3, t4, 92b
    la t5, mobjinfo
    li t6, 15*FRACUNIT
    li a3, MT_BRUISERSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
    li t6, 10*FRACUNIT
    li a3, MT_HEADSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
    li a3, MT_TROOPSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
    j 12f
10: li t3, 477
    li t4, 489
    la t5, states
11: li t6, 40
    mul t6, t6, t3
    add t6, t6, t5
    lw a3, ST_TICS(t6)
    sraiw a3, a3, 1
    sw a3, ST_TICS(t6)
    addi t3, t3, 1
    ble t3, t4, 11b
    la t5, mobjinfo
    li t6, 20*FRACUNIT
    li a3, MT_BRUISERSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
    li a3, MT_HEADSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
    li a3, MT_TROOPSHOT*96+MI_SPEED
    add a3, a3, t5
    sw t6, 0(a3)
12: la t0, players
    li t1, PST_REBORN
    sw t1, PL_PLAYERSTATE(t0)
    sw t1, PL_PLAYERSTATE+SIZEOF_PLAYER(t0)
    sw t1, PL_PLAYERSTATE+2*SIZEOF_PLAYER(t0)
    sw t1, PL_PLAYERSTATE+3*SIZEOF_PLAYER(t0)
    li t1, 1
    sw t1, usergame, t0
    sw zero, paused, t0
    sw zero, demoplayback, t0
    sw zero, automapactive, t0
    sw t1, viewactive, t0
    sw s1, gameepisode, t0
    sw s2, gamemap, t0
    sw s0, gameskill, t0
    # sky
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 13f
    la a0, str_sky3
    li t1, 21
    bge s2, t1, 15f
    la a0, str_sky2
    li t1, 12
    bge s2, t1, 15f
    la a0, str_sky1
    j 15f
13: la a0, str_sky1
    li t1, 1
    blt s1, t1, 15f
    li t1, 4
    bgt s1, t1, 15f
    la a0, str_sky0
    addi t1, s1, '0'
    sb t1, 3(a0)
15: call R_TextureNumForName
    sw a0, skytexture, t0
    call G_DoLoadLevel
    FLEAVE 4

.globl G_DoLoadLevel
G_DoLoadLevel:
    FENTER 2
    lw t0, gametic
    sw t0, levelstarttic, t1
    lw t0, wipegamestate
    bnez t0, 1f                 # GS_LEVEL = 0
    li t0, -1
    sw t0, wipegamestate, t1
1:  sw zero, gamestate, t0
    li s0, 0
2:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    PLAYERPTR t1, s0
    beqz t0, 3f
    lw t2, PL_PLAYERSTATE(t1)
    li t3, PST_DEAD
    bne t2, t3, 3f
    li t3, PST_REBORN
    sw t3, PL_PLAYERSTATE(t1)
3:  sw zero, PL_FRAGS(t1)
    sw zero, PL_FRAGS+4(t1)
    sw zero, PL_FRAGS+8(t1)
    sw zero, PL_FRAGS+12(t1)
    la t0, turbodetected
    slli t2, s0, 2
    add t0, t0, t2
    sw zero, 0(t0)
    addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 2b
    lw a0, gameepisode
    lw a1, gamemap
    call P_SetupLevel
    lw t0, consoleplayer
    sw t0, displayplayer, t1
    call I_GetTime
    sw a0, starttime, t1
    sw zero, gameaction, t0
    la a0, gamekeydown
    li a1, 0
    li a2, 256
    call memset
    sw zero, joyxmove, t0
    sw zero, joyymove, t0
    sw zero, mousex, t0
    sw zero, mousey, t0
    sw zero, sendpause, t0
    sw zero, sendsave, t0
    sw zero, paused, t0
    la a0, mousebuttons
    li a1, 0
    li a2, 8
    call memset
    la a0, joybuttons
    li a1, 0
    li a2, 20
    call memset
    FLEAVE 2

# ------------------------------------------------------------------ rebirth and starts
# G_PlayerReborn(a0 = playernum)
.globl G_PlayerReborn
G_PlayerReborn:
    FENTER 6
    PLAYERPTR s0, a0
    lw s1, PL_KILLCOUNT(s0)
    lw s2, PL_ITEMCOUNT(s0)
    lw s3, PL_SECRETCOUNT(s0)
    ld s4, PL_FRAGS(s0)
    ld s5, PL_FRAGS+8(s0)
    mv a0, s0
    li a1, 0
    li a2, SIZEOF_PLAYER
    call memset
    sw s1, PL_KILLCOUNT(s0)
    sw s2, PL_ITEMCOUNT(s0)
    sw s3, PL_SECRETCOUNT(s0)
    sd s4, PL_FRAGS(s0)
    sd s5, PL_FRAGS+8(s0)
    li t0, 1
    sw t0, PL_USEDOWN(s0)
    sw t0, PL_ATTACKDOWN(s0)
    sw zero, PL_PLAYERSTATE(s0)
    li t1, 100
    sw t1, PL_HEALTH(s0)
    li t1, WP_PISTOL
    sw t1, PL_READYWEAPON(s0)
    sw t1, PL_PENDINGWEAPON(s0)
    sw t0, PL_WEAPONOWNED+WP_FIST*4(s0)
    sw t0, PL_WEAPONOWNED+WP_PISTOL*4(s0)
    li t1, 50
    sw t1, PL_AMMO+AM_CLIP*4(s0)
    la t0, maxammo
    lw t1, 0(t0)
    sw t1, PL_MAXAMMO(s0)
    lw t1, 4(t0)
    sw t1, PL_MAXAMMO+4(s0)
    lw t1, 8(t0)
    sw t1, PL_MAXAMMO+8(s0)
    lw t1, 12(t0)
    sw t1, PL_MAXAMMO+12(s0)
    FLEAVE 6

# G_CheckSpot(a0 = playernum, a1 = mapthing) -> bool
.globl G_CheckSpot
G_CheckSpot:
    FENTER 6
    mv s0, a0
    mv s1, a1
    PLAYERPTR s2, s0
    lh t0, MT_XPOS(s1)
    slliw s3, t0, FRACBITS
    lh t0, MT_YPOS(s1)
    slliw s4, t0, FRACBITS
    ld t0, PL_MO(s2)
    bnez t0, 5f
    # first spawn of the level: lower players standing exactly here
    li t1, 0
1:  bge t1, s0, 9f
    la t2, playeringame
    slli t3, t1, 2
    add t2, t2, t3
    lw t2, 0(t2)
    beqz t2, 2f
    li t3, SIZEOF_PLAYER
    mul t3, t3, t1
    la t2, players
    add t3, t3, t2
    ld t3, PL_MO(t3)
    beqz t3, 2f
    lw t4, MO_X(t3)
    bne t4, s3, 2f
    lw t4, MO_Y(t3)
    beq t4, s4, 8f
2:  addi t1, t1, 1
    j 1b
5:  ld a0, PL_MO(s2)
    mv a1, s3
    mv a2, s4
    call P_CheckPosition
    beqz a0, 8f
    # the old body joins the queue
    lw t0, bodyqueslot
    li t1, BODYQUESIZE
    blt t0, t1, 6f
    andi t2, t0, BODYQUESIZE-1
    slli t2, t2, 3
    la t3, bodyque
    add t3, t3, t2
    ld a0, 0(t3)
    call P_RemoveMobj
6:  lw t0, bodyqueslot
    andi t2, t0, BODYQUESIZE-1
    slli t2, t2, 3
    la t3, bodyque
    add t3, t3, t2
    ld t4, PL_MO(s2)
    sd t4, 0(t3)
    addiw t0, t0, 1
    sw t0, bodyqueslot, t1
    # teleport fog
    mv a0, s3
    mv a1, s4
    call R_PointInSubsector
    ld t0, SS_SECTOR(a0)
    lw a2, SEC_FLOORHEIGHT(t0)
    lh t1, MT_ANGLE(s1)
    li t2, 45
    divw t1, t1, t2
    andi t1, t1, 7
    slli t1, t1, 3
    la t2, fogshift
    add t2, t2, t1
    lw t3, 0(t2)
    lw t4, 4(t2)
    addw a0, s3, t3
    addw a1, s4, t4
    li a3, MT_TFOG
    call P_SpawnMobj
    mv s5, a0
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    lw t2, PL_VIEWZ(t1)
    li t3, 1
    beq t2, t3, 9f
    mv a0, s5
    li a1, SFX_TELEPT
    call S_StartSound
9:  li a0, 1
    FLEAVE 6
8:  li a0, 0
    FLEAVE 6

# G_DeathMatchSpawnPlayer(a0 = playernum)
.globl G_DeathMatchSpawnPlayer
G_DeathMatchSpawnPlayer:
    FENTER 4
    mv s0, a0
    ld t0, deathmatch_p
    la t1, deathmatchstarts
    sub t0, t0, t1
    li t2, SIZEOF_MAPTHING
    divu s1, t0, t2
    li t0, 4
    bge s1, t0, 1f
    mv a1, s1
    la a0, str_dmspots
    call I_Error
1:  li s2, 20
2:  call P_Random
    remu a0, a0, s1
    li t0, SIZEOF_MAPTHING
    mul a0, a0, t0
    la t1, deathmatchstarts
    add s3, a0, t1
    mv a0, s0
    mv a1, s3
    call G_CheckSpot
    beqz a0, 3f
    addi t0, s0, 1
    sh t0, MT_TYPEF(s3)
    mv a0, s3
    call P_SpawnPlayer
    FLEAVE 4
3:  addi s2, s2, -1
    bnez s2, 2b
    # no free spot: the own start, if any map had it
    li t0, SIZEOF_MAPTHING
    mul t0, t0, s0
    la t1, playerstarts
    add s3, t0, t1
    lh t0, MT_TYPEF(s3)
    beqz t0, 4f
    mv a0, s3
    call P_SpawnPlayer
    FLEAVE 4
4:  PLAYERPTR t0, s0
    ld t0, PL_MO(t0)
    bnez t0, 5f
    mv a1, s0
    la a0, str_nostart
    call I_Error
5:  FLEAVE 4

# G_DoReborn(a0 = playernum)
G_DoReborn:
    FENTER 4
    mv s0, a0
    lw t0, netgame
    bnez t0, 1f
    li t0, GA_LOADLEVEL
    sw t0, gameaction, t1
    FLEAVE 4
1:  PLAYERPTR t0, s0
    ld t0, PL_MO(t0)
    beqz t0, 2f
    sd zero, MO_PLAYER(t0)
2:  lw t0, deathmatch
    beqz t0, 3f
    mv a0, s0
    call G_DeathMatchSpawnPlayer
    FLEAVE 4
3:  li t0, SIZEOF_MAPTHING
    mul t0, t0, s0
    la t1, playerstarts
    add s1, t0, t1
    mv a0, s0
    mv a1, s1
    call G_CheckSpot
    beqz a0, 4f
    mv a0, s1
    call P_SpawnPlayer
    FLEAVE 4
4:  li s2, 0
5:  li t0, SIZEOF_MAPTHING
    mul t0, t0, s2
    la t1, playerstarts
    add s1, t0, t1
    mv a0, s0
    mv a1, s1
    call G_CheckSpot
    beqz a0, 6f
    addi t0, s0, 1
    sh t0, MT_TYPEF(s1)
    mv a0, s1
    call P_SpawnPlayer
    addi t0, s2, 1
    sh t0, MT_TYPEF(s1)
    FLEAVE 4
6:  addi s2, s2, 1
    li t0, MAXPLAYERS
    blt s2, t0, 5b
    # nothing free: own start anyway
    li t0, SIZEOF_MAPTHING
    mul t0, t0, s0
    la t1, playerstarts
    add s1, t0, t1
    addi t0, s0, 1
    sh t0, MT_TYPEF(s1)
    mv a0, s1
    call P_SpawnPlayer
    FLEAVE 4

# ------------------------------------------------------------------ exits
.globl G_ExitLevel
G_ExitLevel:
    sw zero, secretexit, t0
    li t0, GA_COMPLETED
    sw t0, gameaction, t1
    ret

.globl G_SecretExitLevel
G_SecretExitLevel:
    FENTER 1
    li s0, 1
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 1f
    la a0, str_map31
    call W_CheckNumForName
    bgez a0, 1f
    li s0, 0
1:  sw s0, secretexit, t0
    li t0, GA_COMPLETED
    sw t0, gameaction, t1
    FLEAVE 1

G_DoCompleted:
    FENTER 4
    sw zero, gameaction, t0
    # players lose powers and keys
    li s0, 0
1:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 3f
    PLAYERPTR s1, s0
    addi a0, s1, PL_POWERS
    li a1, 0
    li a2, NUMPOWERS*4
    call memset
    addi a0, s1, PL_CARDS
    li a1, 0
    li a2, 6*4
    call memset
    ld t0, PL_MO(s1)
    beqz t0, 2f
    lw t1, MO_FLAGS(t0)
    li t2, ~MF_SHADOWED
    and t1, t1, t2
    sw t1, MO_FLAGS(t0)
2:  sw zero, PL_EXTRALIGHT(s1)
    sw zero, PL_FIXEDCOLORMAP(s1)
    sw zero, PL_DAMAGECOUNT(s1)
    sw zero, PL_BONUSCOUNT(s1)
3:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    lw t0, automapactive
    beqz t0, 4f
    call AM_Stop
4:  lw s2, gamemap
    lw s3, gamemode
    li t0, GM_COMMERCIAL
    beq s3, t0, 6f
    li t0, 8
    bne s2, t0, 5f
    li t0, GA_VICTORY
    sw t0, gameaction, t1
    FLEAVE 4
5:  li t0, 9
    bne s2, t0, 6f
    la t0, players
    li t1, 1
    sw t1, PL_DIDSECRET(t0)
    sw t1, PL_DIDSECRET+SIZEOF_PLAYER(t0)
    sw t1, PL_DIDSECRET+2*SIZEOF_PLAYER(t0)
    sw t1, PL_DIDSECRET+3*SIZEOF_PLAYER(t0)
6:  la s0, wminfo
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    lw t2, PL_DIDSECRET(t1)
    sw t2, WB_DIDSECRET(s0)
    lw t0, gameepisode
    addiw t0, t0, -1
    sw t0, WB_EPSD(s0)
    addiw t0, s2, -1
    sw t0, WB_LAST(s0)
    lw t4, secretexit
    li t0, GM_COMMERCIAL
    bne s3, t0, 7f
    # Doom II
    beqz t4, 61f
    li t0, 15
    bne s2, t0, 60f
    li t1, 30
    sw t1, WB_NEXT(s0)
    j 8f
60: li t0, 31
    bne s2, t0, 8f
    li t1, 31
    sw t1, WB_NEXT(s0)
    j 8f
61: li t0, 31
    beq s2, t0, 62f
    li t0, 32
    beq s2, t0, 62f
    sw s2, WB_NEXT(s0)
    j 8f
62: li t1, 15
    sw t1, WB_NEXT(s0)
    j 8f
7:  # Doom 1
    beqz t4, 71f
    li t1, 8
    sw t1, WB_NEXT(s0)
    j 8f
71: li t0, 9
    beq s2, t0, 72f
    sw s2, WB_NEXT(s0)
    j 8f
72: lw t0, gameepisode
    addi t0, t0, -1
    li t1, 4
    bgeu t0, t1, 8f
    la t1, secretreturn
    add t1, t1, t0
    lbu t1, 0(t1)
    sw t1, WB_NEXT(s0)
8:  lw t0, totalkills
    sw t0, WB_MAXKILLS(s0)
    lw t0, totalitems
    sw t0, WB_MAXITEMS(s0)
    lw t0, totalsecret
    sw t0, WB_MAXSECRET(s0)
    sw zero, WB_MAXFRAGS(s0)
    # par time
    li t0, GM_COMMERCIAL
    bne s3, t0, 81f
    li t0, 33
    bne s2, t0, 80f
    li t1, -168538955
    j 84f
80: addiw t0, s2, -1
    j 82f
81: lw t0, gameepisode
    li t1, 10
    mulw t0, t0, t1
    addw t0, t0, s2
    addiw t0, t0, -40           # relative to cpars
82: li t1, 0
    addiw t2, t0, 40
    bltz t2, 83f
    li t3, PARTABLEN
    bge t2, t3, 83f
    la t3, pars
    slli t2, t2, 2
    add t3, t3, t2
    lw t1, 0(t3)
83: li t2, TICRATE
    mulw t1, t1, t2
84: sw t1, WB_PARTIME(s0)
    lw t0, consoleplayer
    sw t0, WB_PNUM(s0)
    li s1, 0
9:  la t0, playeringame
    slli t1, s1, 2
    add t0, t0, t1
    lw t0, 0(t0)
    li t1, SIZEOF_WBPLAYER
    mul t1, t1, s1
    add t1, t1, s0
    addi t1, t1, WB_PLYR
    sw t0, WBP_IN(t1)
    PLAYERPTR t2, s1
    lw t3, PL_KILLCOUNT(t2)
    sw t3, WBP_SKILLS(t1)
    lw t3, PL_ITEMCOUNT(t2)
    sw t3, WBP_SITEMS(t1)
    lw t3, PL_SECRETCOUNT(t2)
    sw t3, WBP_SSECRET(t1)
    lw t3, leveltime
    sw t3, WBP_STIME(t1)
    lw t3, PL_FRAGS(t2)
    sw t3, WBP_FRAGS(t1)
    lw t3, PL_FRAGS+4(t2)
    sw t3, WBP_FRAGS+4(t1)
    lw t3, PL_FRAGS+8(t2)
    sw t3, WBP_FRAGS+8(t1)
    lw t3, PL_FRAGS+12(t2)
    sw t3, WBP_FRAGS+12(t1)
    addi s1, s1, 1
    li t0, MAXPLAYERS
    blt s1, t0, 9b
    li t0, GS_INTERMISSION
    sw t0, gamestate, t1
    sw zero, viewactive, t1
    sw zero, automapactive, t1
    mv a0, s0
    call WI_Start
    FLEAVE 4

.globl G_WorldDone
G_WorldDone:
    FENTER 1
    li t0, GA_WORLDDONE
    sw t0, gameaction, t1
    lw t2, secretexit
    beqz t2, 1f
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    li t0, 1
    sw t0, PL_DIDSECRET(t1)
1:  lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 9f
    lw t0, gamemap
    li t1, 15
    beq t0, t1, 2f
    li t1, 31
    beq t0, t1, 2f
    li t1, 6
    beq t0, t1, 3f
    li t1, 11
    beq t0, t1, 3f
    li t1, 20
    beq t0, t1, 3f
    li t1, 30
    beq t0, t1, 3f
    j 9f
2:  beqz t2, 9f
3:  sw zero, gameaction, t0
    call F_StartFinale
9:  FLEAVE 1

G_DoWorldDone:
    FENTER 1
    sw zero, gamestate, t0
    la t0, wminfo
    lw t0, WB_NEXT(t0)
    addiw t0, t0, 1
    sw t0, gamemap, t1
    call G_DoLoadLevel
    sw zero, gameaction, t0
    li t0, 1
    sw t0, viewactive, t1
    FLEAVE 1

.globl G_ScreenShot
G_ScreenShot:
    li t0, GA_SCREENSHOT
    sw t0, gameaction, t1
    ret

# ------------------------------------------------------------------ data
.section .rodata
weapon_order: .byte WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG
weapon_num:   .byte WP_FIST, WP_FIST, WP_PISTOL, WP_SHOTGUN, WP_SHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG
secretreturn: .byte 3, 5, 6, 2
.balign 4
angleturntab: .word 640, 1280, 320
# teleport fog shift per (angle/45)&7 (spec 04 §7.2)
fogshift:
    .word 1310700, 500
    .word 926460, 927160
    .word -500, 1310700
    .word -927160, 926460
    .word 500, 876761216
    .word 1311720, -1309700
    .word 500, 500
    .word 927160, 1311720
# par times in seconds: pars[episode*10 + map] (rows 0..3), followed by
# cpars (Doom II maps 1..32), then zeros
pars:
    .word 0,0,0,0,0,0,0,0,0,0
    .word 0,30,75,120,90,165,180,180,30,165
    .word 0,90,90,90,120,90,360,240,30,170
    .word 0,90,45,90,150,90,90,165,30,135
cpars:
    .word 30,90,120,120,90,150,120,120,270,90
    .word 210,150,150,150,210,150,420,150,210,150
    .word 240,150,180,150,150,300,330,420,300,180
    .word 120,30
    .fill 28, 4, 0

zerocmd: .dword 0
str_netgame: .asciz "NET GAME"
str_timed: .asciz "timed %d gametics in %d realtics\n"
str_demover: .asciz "Demo is from a different game version! (read %d, should be %d)"
str_dmspots: .asciz "Only %d deathmatch spots, 4 required"
str_nostart: .asciz "No player %d start"
str_map31: .asciz "MAP31"
str_sky1: .asciz "SKY1"
str_sky2: .asciz "SKY2"
str_sky3: .asciz "SKY3"

.section .data
.balign 8
str_sky0: .asciz "SKY1"
.balign 4
.globl gamestate
gamestate: .word GS_DEMOSCREEN
.globl precache
precache: .word 1
# key bindings (internal key codes) and buttons
.globl key_right, key_left, key_up, key_down, key_strafeleft, key_straferight
.globl key_fire, key_use, key_strafe, key_speed, key_pause, key_spy
.globl key_weapon1, key_weapon2, key_weapon3, key_weapon4, key_weapon5, key_weapon6, key_weapon7, key_weapon8
.globl key_prevweapon, key_nextweapon, key_demo_quit
key_right: .word KEY_RIGHTARROW
key_left: .word KEY_LEFTARROW
key_up: .word KEY_UPARROW
key_down: .word KEY_DOWNARROW
key_strafeleft: .word ','
key_straferight: .word '.'
key_fire: .word KEY_RCTRL
key_use: .word ' '
key_strafe: .word KEY_RALT
key_speed: .word KEY_RSHIFT
key_pause: .word KEY_PAUSE
key_spy: .word KEY_F12
key_weapon1: .word '1'
key_weapon2: .word '2'
key_weapon3: .word '3'
key_weapon4: .word '4'
key_weapon5: .word '5'
key_weapon6: .word '6'
key_weapon7: .word '7'
key_weapon8: .word '8'
key_prevweapon: .word 0
key_nextweapon: .word 0
key_demo_quit: .word 'q'
.globl mousebfire, mousebstrafe, mousebforward, mousebspeed, mousebstrafeleft, mousebstraferight
.globl mousebturnleft, mousebturnright, mousebbackward, mousebuse, mousebprevweapon, mousebnextweapon
.globl joybfire, joybstrafe, joybuse, joybspeed, joybstrafeleft, joybstraferight, joybprevweapon, joybnextweapon
.globl usemouse, usejoystick, dclick_use
mousebfire: .word 0
mousebstrafe: .word 1
mousebforward: .word 2
mousebspeed: .word 3
mousebstrafeleft: .word -1
mousebstraferight: .word -1
mousebturnleft: .word -1
mousebturnright: .word -1
mousebbackward: .word -1
mousebuse: .word -1
mousebprevweapon: .word -1
mousebnextweapon: .word -1
joybfire: .word 0
joybstrafe: .word 1
joybuse: .word 3
joybspeed: .word 2
joybstrafeleft: .word -1
joybstraferight: .word -1
joybprevweapon: .word -1
joybnextweapon: .word -1
usemouse: .word 1
usejoystick: .word 0
dclick_use: .word 1
.globl forwardmove, sidemove
forwardmove: .word 25, 50
sidemove: .word 24, 40

.section .bss
.balign 8
.globl players
players: .space MAXPLAYERS*SIZEOF_PLAYER
.globl wminfo
wminfo: .space SIZEOF_WBSTART
.globl bodyque
bodyque: .space BODYQUESIZE*8
.globl deathmatch_p
deathmatch_p: .dword 0
demo_p: .dword 0
demoend: .dword 0
defdemoname: .dword 0
.globl gameaction, gameskill, gameepisode, gamemap, gamemode, gameversion, netgame, netdemo
.globl deathmatch, playeringame, consoleplayer, displayplayer, gametic, totalkills, totalitems
.globl totalsecret, paused, usergame, demoplayback, demorecording, singledemo, viewactive
.globl respawnmonsters, respawnparm, fastparm, nomonsters, secretexit, bodyqueslot
.globl turbodetected, starttime, levelstarttic, timingdemo, singletics, nodrawers
.globl savegameslot, sendsave, sendpause, consistancy
gameaction: .word 0
gameskill: .word 0
gameepisode: .word 0
gamemap: .word 0
gamemode: .word 0
gameversion: .word 0
netgame: .word 0
netdemo: .word 0
deathmatch: .word 0
playeringame: .space 16
consoleplayer: .word 0
displayplayer: .word 0
gametic: .word 0
totalkills: .word 0
totalitems: .word 0
totalsecret: .word 0
paused: .word 0
usergame: .word 0
demoplayback: .word 0
demorecording: .word 0
singledemo: .word 0
viewactive: .word 0
respawnmonsters: .word 0
respawnparm: .word 0
fastparm: .word 0
nomonsters: .word 0
secretexit: .word 0
bodyqueslot: .word 0
turbodetected: .space 16
starttime: .word 0
levelstarttic: .word 0
timingdemo: .word 0
singletics: .word 0
nodrawers: .word 0
savegameslot: .word 0
sendsave: .word 0
sendpause: .word 0
d_skill: .word 0
d_episode: .word 0
d_map: .word 0
turnheld: .word 0
next_weapon: .word 0
dclickstate: .word 0
dclicktime: .word 0
dclicks: .word 0
dclickstate2: .word 0
dclicktime2: .word 0
dclicks2: .word 0
.globl mousex, mousey, joyxmove, joyymove
mousex: .word 0
mousey: .word 0
joyxmove: .word 0
joyymove: .word 0
consistancy: .space MAXPLAYERS*128*2
.globl playerstarts, deathmatchstarts
playerstarts: .space MAXPLAYERS*SIZEOF_MAPTHING
deathmatchstarts: .space 10*SIZEOF_MAPTHING
.balign 4
.globl gamekeydown
gamekeydown: .space 256
.globl savedescription
savedescription: .space 32
mousearray: .space 1
.globl mousebuttons
mousebuttons: .space 8
joyarray: .space 1
.globl joybuttons
joybuttons: .space 20
turbomessage: .space 80
