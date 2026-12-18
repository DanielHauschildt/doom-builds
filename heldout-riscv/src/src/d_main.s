# d_main.s - start, main loop, tics and time, events, display, screen melt,
# title loop (spec 01 §1, §3, §7; 10 §0.4, §7; 09 §14; 16 §16.2).
.include "defs.inc"

.equ BACKUPTICS, 16
.equ MAXEVENTS, 64

.macro PLAYERPTR rd, idx
    li \rd, SIZEOF_PLAYER
    mul \rd, \rd, \idx
    la t6, players
    add \rd, \rd, t6
.endm

.section .text

# ------------------------------------------------------------------ events
# D_PostEvent(a0 = event)
.globl D_PostEvent
D_PostEvent:
    lw t0, eventhead
    la t1, events
    slli t2, t0, 4
    add t1, t1, t2
    ld t2, 0(a0)
    sd t2, 0(t1)
    ld t2, 8(a0)
    sd t2, 8(t1)
    addi t0, t0, 1
    andi t0, t0, MAXEVENTS-1
    sw t0, eventhead, t1
    ret

.globl D_ProcessEvents
D_ProcessEvents:
    FENTER 2
    lw t0, d_noinput
    beqz t0, 1f
    lw t0, eventhead
    sw t0, eventtail, t1
    FLEAVE 2
1:  lw t0, eventtail
    lw t1, eventhead
    beq t0, t1, 9f
    la s0, events
    slli t2, t0, 4
    add s0, s0, t2
    addi t0, t0, 1
    andi t0, t0, MAXEVENTS-1
    sw t0, eventtail, t1
    mv a0, s0
    call M_Responder
    bnez a0, 1b
    mv a0, s0
    call G_Responder
    j 1b
9:  FLEAVE 2

# ------------------------------------------------------------------ tics
# BuildNewTic(): one time step: events, menu, one command if fewer than 3 wait
# -> a0 = 1 if a command was made, 0 if the buffer is full
BuildNewTic:
    FENTER 1
    call I_StartTic
    call D_ProcessEvents
    call M_Ticker
    lw t0, maketic
    lw t1, gametic
    subw t0, t0, t1
    li t1, 2
    bgt t0, t1, 8f
    lw t0, maketic
    andi t0, t0, BACKUPTICS-1
    slli t0, t0, 3
    la a0, localcmds
    add a0, a0, t0
    call G_BuildTiccmd
    lw t0, maketic
    addiw t0, t0, 1
    sw t0, maketic, t1
    li a0, 1
    FLEAVE 1
8:  li a0, 0
    FLEAVE 1

# NetUpdate(): handles the time steps that passed since the last call
.globl NetUpdate
NetUpdate:
    FENTER 2
    call I_GetTime
    lw t0, nettime
    subw s0, a0, t0
    sw a0, nettime, t1
1:  blez s0, 9f
    call BuildNewTic
    beqz a0, 9f
    addiw s0, s0, -1
    j 1b
9:  FLEAVE 2

# D_RunOneTic(): title loop step, G_Ticker, gametic++
D_RunOneTic:
    FENTER 1
    lw t0, advancedemo
    beqz t0, 1f
    call D_DoAdvanceDemo
1:  call G_Ticker
    lw t0, gametic
    addiw t0, t0, 1
    sw t0, gametic, t1
    FLEAVE 1

# TryRunTics(): runs one group of tics (at least one)
.globl TryRunTics
TryRunTics:
    FENTER 2
    lw t0, singletics
    beqz t0, 1f
    call BuildNewTic
    call D_RunOneTic
    FLEAVE 2
1:  call NetUpdate
    lw t0, maketic
    lw t1, gametic
    subw s0, t0, t1
    bgtz s0, 3f
    li s0, 1
2:  call I_UpdateSound
    call NetUpdate
3:  lw t0, maketic
    lw t1, gametic
    addw t1, t1, s0
    blt t0, t1, 2b
4:  call D_RunOneTic
    call NetUpdate
    addiw s0, s0, -1
    bgtz s0, 4b
    FLEAVE 2

.globl D_DoomLoop
D_DoomLoop:
    call I_GetTime
    sw a0, nettime, t0
    call TryRunTics             # the first group is not drawn
1:  call TryRunTics
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    ld a0, PL_MO(t1)
    call S_UpdateSounds
    call D_Display
    call I_UpdateSound
    j 1b

# ------------------------------------------------------------------ display
.globl D_Display
D_Display:
    FENTER 8
    lw t0, nodrawers
    bnez t0, 99f
    li s1, 0                    # redrawsbar
    lw t0, setsizeneeded
    beqz t0, 1f
    call R_ExecuteSetViewSize
    li t0, -1
    sw t0, oldgamestate, t1
    li t0, 3
    sw t0, borderdrawcount, t1
1:  lw s0, gamestate
    lw t0, wipegamestate
    li s2, 0                    # wipe
    beq s0, t0, 2f
    li s2, 1
    la a0, screen1
    la a1, screen0
    li a2, SCREENWIDTH*SCREENHEIGHT
    call memcpy
2:  bnez s0, 3f
    lw t0, gametic
    beqz t0, 3f
    call HU_Erase
3:  bnez s0, 4f
    lw t0, gametic
    beqz t0, 5f
    lw t0, automapactive
    beqz t0, 31f
    call AM_Drawer
31: bnez s2, 32f
    lw t0, viewheight
    li t1, 200
    beq t0, t1, 33f
    lw t0, fullscreen
    beqz t0, 33f
32: li s1, 1
33: lw t0, inhelpscreensstate
    beqz t0, 34f
    lw t0, inhelpscreens
    bnez t0, 34f
    li s1, 1
34: lw t0, viewheight
    addi t0, t0, -200
    seqz a0, t0
    mv a1, s1
    call ST_Drawer
    lw t0, viewheight
    addi t0, t0, -200
    seqz t0, t0
    sw t0, fullscreen, t1
    j 5f
4:  li t0, GS_INTERMISSION
    bne s0, t0, 41f
    call WI_Drawer
    j 5f
41: li t0, GS_FINALE
    bne s0, t0, 42f
    call F_Drawer
    j 5f
42: li t0, GS_DEMOSCREEN
    bne s0, t0, 5f
    call D_PageDrawer
5:  bnez s0, 6f
    lw t0, gametic
    beqz t0, 6f
    lw t0, automapactive
    bnez t0, 51f
    lw t0, displayplayer
    PLAYERPTR a0, t0
    call R_RenderPlayerView
51: call HU_Drawer
6:  lw t0, oldgamestate
    beq s0, t0, 7f
    beqz s0, 7f
    la a0, str_playpal
    call W_CacheLumpName
    call I_SetPalette
7:  bnez s0, 8f
    lw t0, oldgamestate
    beqz t0, 71f
    sw zero, viewactivestate, t0
    call R_FillBackScreen
71: lw t0, automapactive
    bnez t0, 8f
    lw t0, scaledviewwidth
    li t1, SCREENWIDTH
    beq t0, t1, 8f
    lw t0, menuactive
    bnez t0, 72f
    lw t0, menuactivestate
    bnez t0, 72f
    lw t0, viewactivestate
    bnez t0, 73f
72: li t0, 3
    sw t0, borderdrawcount, t1
73: lw t0, borderdrawcount
    beqz t0, 8f
    call R_DrawViewBorder
    lw t0, borderdrawcount
    addiw t0, t0, -1
    sw t0, borderdrawcount, t1
8:  lw t0, menuactive
    sw t0, menuactivestate, t1
    lw t0, viewactive
    sw t0, viewactivestate, t1
    lw t0, inhelpscreens
    sw t0, inhelpscreensstate, t1
    sw s0, oldgamestate, t1
    sw s0, wipegamestate, t1
    lw t0, paused
    beqz t0, 9f
    li s3, 4
    lw t0, automapactive
    bnez t0, 81f
    lw s3, viewwindowy
    addiw s3, s3, 4
81: la a0, str_mpause
    call W_CacheLumpName
    mv a2, a0
    lw t0, scaledviewwidth
    addiw t0, t0, -68
    li t1, 2
    divw t0, t0, t1
    lw a0, viewwindowx
    addw a0, a0, t0
    mv a1, s3
    call V_DrawPatch
9:  call M_Drawer
    call NetUpdate
    bnez s2, 10f
    call I_FinishUpdate
    j 99f
10: # melt: end screen, start screen back, offsets
    la a0, screen2
    la a1, screen0
    li a2, SCREENWIDTH*SCREENHEIGHT
    call memcpy
    la a0, screen0
    la a1, screen1
    li a2, SCREENWIDTH*SCREENHEIGHT
    call memcpy
    call wipe_InitMelt
    call I_GetTime
    addiw s4, a0, -1
11: call I_UpdateSound
    call I_GetTime
    subw s5, a0, s4
    blez s5, 11b
    mv s4, a0
    mv a0, s5
    call wipe_DoMelt
    mv s6, a0
    call M_Drawer
    call I_FinishUpdate
    beqz s6, 11b
99: FLEAVE 8

# wipe_InitMelt(): 320 display draws for the band offsets (09 §14.2)
wipe_InitMelt:
    FENTER 3
    call M_Random
    andi a0, a0, 15
    negw s1, a0
    la s0, wipe_y
    sw s1, 0(s0)
    li s2, 1
1:  call M_Random
    li t0, 3
    remuw a0, a0, t0
    addiw a0, a0, -1
    addw s1, s1, a0
    blez s1, 2f
    li s1, 0
2:  li t0, -16
    bne s1, t0, 3f
    li s1, -15
3:  slli t0, s2, 2
    add t0, t0, s0
    sw s1, 0(t0)
    addi s2, s2, 1
    li t0, 320
    blt s2, t0, 1b
    FLEAVE 3

# wipe_DoMelt(a0 = ticks) -> a0 = done; composes screen0 from screen1 (old)
# and screen2 (new)
wipe_DoMelt:
    li a1, 1                    # done
    la a2, wipe_y
1:  blez a0, 5f
    li t0, 0
2:  slli t1, t0, 2
    add t1, t1, a2
    lw t2, 0(t1)
    bgez t2, 3f
    addiw t2, t2, 1
    sw t2, 0(t1)
    li a1, 0
    j 4f
3:  li t3, SCREENHEIGHT
    bge t2, t3, 4f
    li t4, 8
    li t5, 16
    bge t2, t5, 31f
    addiw t4, t2, 1
31: addw t2, t2, t4
    ble t2, t3, 32f
    mv t2, t3
32: sw t2, 0(t1)
    li a1, 0
4:  addi t0, t0, 1
    li t1, SCREENWIDTH/2
    blt t0, t1, 2b
    addiw a0, a0, -1
    j 1b
5:  # compose
    la a3, screen0
    la a4, screen1
    la a5, screen2
    li t0, 0                    # band
6:  slli t1, t0, 2
    add t1, t1, a2
    lw t2, 0(t1)                # v
    bgez t2, 61f
    li t2, 0
61: slli t3, t0, 1              # column
    li t4, 0                    # row
    add t5, a3, t3              # dst
    add t6, a5, t3              # new picture source
7:  bge t4, t2, 8f
    lhu a6, 0(t6)
    sh a6, 0(t5)
    addi t6, t6, SCREENWIDTH
    addi t5, t5, SCREENWIDTH
    addi t4, t4, 1
    j 7b
8:  add t6, a4, t3              # old picture from its row 0
81: li a7, SCREENHEIGHT
    bge t4, a7, 9f
    lhu a6, 0(t6)
    sh a6, 0(t5)
    addi t6, t6, SCREENWIDTH
    addi t5, t5, SCREENWIDTH
    addi t4, t4, 1
    j 81b
9:  addi t0, t0, 1
    li t1, SCREENWIDTH/2
    blt t0, t1, 6b
    mv a0, a1
    ret

# ------------------------------------------------------------------ title loop
.globl D_PageTicker
D_PageTicker:
    lw t0, pagetic
    addiw t0, t0, -1
    sw t0, pagetic, t1
    bgez t0, 1f
    li t0, 1
    sw t0, advancedemo, t1
1:  ret

.globl D_PageDrawer
D_PageDrawer:
    FENTER 1
    ld a0, pagename
    call W_CacheLumpName
    mv a2, a0
    li a0, 0
    li a1, 0
    call V_DrawPatch
    FLEAVE 1

.globl D_AdvanceDemo
D_AdvanceDemo:
    li t0, 1
    sw t0, advancedemo, t1
    ret

.globl D_DoAdvanceDemo
D_DoAdvanceDemo:
    FENTER 2
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    sw zero, PL_PLAYERSTATE(t1)
    sw zero, advancedemo, t0
    sw zero, usergame, t0
    sw zero, paused, t0
    sw zero, gameaction, t0
    lw t0, demosequence
    addiw t0, t0, 1
    li t1, 6
    lw t2, gameversion
    li t3, GV_ULTIMATE
    bne t2, t3, 1f
    li t1, 7
1:  remw t0, t0, t1
    sw t0, demosequence, t1
    lw s0, gamemode
    li t1, GM_COMMERCIAL
    sub s0, s0, t1              # s0 = 0 in Doom II
    bnez t0, 2f
    # 0: title page
    li t1, GS_DEMOSCREEN
    sw t1, gamestate, t2
    la t1, str_titlepic
    sd t1, pagename, t2
    bnez s0, 15f
    li t1, TICRATE*11
    sw t1, pagetic, t2
    li a0, MUS_DM2TTL
    call S_StartMusic
    FLEAVE 2
15: li t1, 170
    sw t1, pagetic, t2
    li a0, MUS_INTRO
    call S_StartMusic
    FLEAVE 2
2:  li t1, 1
    bne t0, t1, 3f
    la a0, str_demo1
    call G_DeferedPlayDemo
    FLEAVE 2
3:  li t1, 2
    bne t0, t1, 4f
    li t1, 200
    sw t1, pagetic, t2
    li t1, GS_DEMOSCREEN
    sw t1, gamestate, t2
    la t1, str_credit
    sd t1, pagename, t2
    FLEAVE 2
4:  li t1, 3
    bne t0, t1, 5f
    la a0, str_demo2
    call G_DeferedPlayDemo
    FLEAVE 2
5:  li t1, 4
    bne t0, t1, 6f
    li t1, GS_DEMOSCREEN
    sw t1, gamestate, t2
    bnez s0, 51f
    li t1, TICRATE*11
    sw t1, pagetic, t2
    la t1, str_titlepic
    sd t1, pagename, t2
    li a0, MUS_DM2TTL
    call S_StartMusic
    FLEAVE 2
51: li t1, 200
    sw t1, pagetic, t2
    la t1, str_credit
    lw t2, gameversion
    li t3, GV_ULTIMATE
    beq t2, t3, 52f
    la t1, str_help2
52: sd t1, pagename, t2
    FLEAVE 2
6:  li t1, 5
    bne t0, t1, 7f
    la a0, str_demo3
    call G_DeferedPlayDemo
    FLEAVE 2
7:  la a0, str_demo4
    call G_DeferedPlayDemo
    FLEAVE 2

.globl D_StartTitle
D_StartTitle:
    sw zero, gameaction, t0
    li t0, -1
    sw t0, demosequence, t1
    li t0, 1
    sw t0, advancedemo, t1
    ret

# ------------------------------------------------------------------ start
# d_atoi(a0 = string) -> a0
d_atoi:
    li t0, 0
    li t2, 0
    lbu t1, 0(a0)
    li t3, '-'
    bne t1, t3, 1f
    li t2, 1
    addi a0, a0, 1
1:  lbu t1, 0(a0)
    addi t1, t1, -'0'
    li t3, 10
    bgeu t1, t3, 2f
    mulw t0, t0, t3
    addw t0, t0, t1
    addi a0, a0, 1
    j 1b
2:  beqz t2, 3f
    negw t0, t0
3:  mv a0, t0
    ret

# d_argafter(a0 = option) -> a0 = pointer to the following word or 0
d_argafter:
    FENTER 1
    call M_CheckParm
    beqz a0, 9f
    lw t0, myargc
    addi t1, t0, -1
    bge a0, t1, 8f
    la t1, myargv
    addi a0, a0, 1
    slli a0, a0, 3
    add t1, t1, a0
    ld a0, 0(t1)
    FLEAVE 1
8:  li a0, 0
9:  FLEAVE 1

# D_IdentifyVersion(): game, edition and version (16 §16.2)
D_IdentifyVersion:
    FENTER 6
    # file name without folder
    la s0, wad_filename
    mv t0, s0
1:  lbu t1, 0(t0)
    beqz t1, 2f
    addi t0, t0, 1
    li t2, '/'
    beq t1, t2, 11f
    li t2, 92
    bne t1, t2, 1b
11: mv s0, t0
    j 1b
2:  la s1, iwadnames
    li s2, 0                    # game: 1 Doom, 2 Doom II, 3 Final Doom
3:  ld a1, 0(s1)
    beqz a1, 4f
    mv a0, s0
    call strcasecmp
    bnez a0, 31f
    lw s2, 8(s1)
    j 5f
31: addi s1, s1, 16
    j 3b
4:  # unknown name: the first MAP01 or E1M1 in the file
    la a0, str_map01
    call W_NameKey
    mv s3, a0
    la a0, str_e1m1
    call W_NameKey
    mv s4, a0
    ld t0, lumpinfo
    lw t1, numlumps
41: blez t1, 42f
    ld t2, LI_NAME(t0)
    li s2, 2
    beq t2, s3, 5f
    li s2, 1
    beq t2, s4, 5f
    addi t0, t0, SIZEOF_LUMPINFO
    addi t1, t1, -1
    j 41b
42: FATAL "Unknown or invalid IWAD file."
5:  # edition
    li t0, 1
    beq s2, t0, 51f
    li t0, GM_COMMERCIAL
    sw t0, gamemode, t1
    j 6f
51: la a0, str_e4m1
    call W_CheckNumForName
    li t0, GM_RETAIL
    bgtz a0, 52f
    la a0, str_e3m1
    call W_CheckNumForName
    li t0, GM_REGISTERED
    bgtz a0, 52f
    li t0, GM_SHAREWARE
52: sw t0, gamemode, t1
6:  # version
    la a0, str_pgameversion
    call d_argafter
    beqz a0, 65f
    mv s3, a0
    la s1, versionnames
61: ld a1, 0(s1)
    bnez a1, 62f
    mv a1, s3
    la a0, str_badversion
    call I_Error
62: mv a0, s3
    call strcasecmp
    beqz a0, 63f
    addi s1, s1, 16
    j 61b
63: lw t0, 8(s1)
    j 69f
65: li t0, GV_19
    li t1, 3
    bne s2, t1, 66f
    li t0, GV_ULTIMATE
66: lw t1, gamemode
    li t2, GM_RETAIL
    bne t1, t2, 69f
    li t0, GV_ULTIMATE
69: sw t0, gameversion, t1
    li t1, GV_ULTIMATE
    beq t0, t1, 7f
    lw t1, gamemode
    li t2, GM_RETAIL
    bne t1, t2, 7f
    li t1, GM_REGISTERED
    sw t1, gamemode, t2
7:  FLEAVE 6

# d_scalemove(a0 = word ptr, a1 = percent)
d_scalemove:
    lw t0, 0(a0)
    mulw t0, t0, a1
    li t1, 100
    divw t0, t0, t1
    sw t0, 0(a0)
    ret

.globl D_DoomMain
D_DoomMain:
    FENTER 6
    la a0, str_starting
    call I_Print
    la t0, playeringame         # D_CheckNetGame: single player 0
    li t1, 1
    sw t1, 0(t0)
    la a0, str_pnomonsters
    call M_CheckParm
    snez a0, a0
    sw a0, nomonsters, t0
    la a0, str_prespawn
    call M_CheckParm
    snez a0, a0
    sw a0, respawnparm, t0
    la a0, str_pfast
    call M_CheckParm
    snez a0, a0
    sw a0, fastparm, t0
    la a0, str_paltdeath
    call M_CheckParm
    li t1, 2
    bnez a0, 1f
    la a0, str_pdeathmatch
    call M_CheckParm
    snez t1, a0
1:  sw t1, deathmatch, t0
    la a0, str_pnodraw
    call M_CheckParm
    snez a0, a0
    sw a0, nodrawers, t0
    call W_Init
    call D_IdentifyVersion
    # -turbo
    la a0, str_pturbo
    call M_CheckParm
    beqz a0, 2f
    li s0, 200
    lw t0, myargc
    addi t0, t0, -1
    bge a0, t0, 11f
    la t1, myargv
    addi a0, a0, 1
    slli a0, a0, 3
    add t1, t1, a0
    ld a0, 0(t1)
    call d_atoi
    mv s0, a0
11: li t0, 10
    bge s0, t0, 12f
    li s0, 10
12: li t0, 400
    ble s0, t0, 13f
    li s0, 400
13: la a0, forwardmove
    mv a1, s0
    call d_scalemove
    la a0, forwardmove+4
    mv a1, s0
    call d_scalemove
    la a0, sidemove
    mv a1, s0
    call d_scalemove
    la a0, sidemove+4
    mv a1, s0
    call d_scalemove
2:  li s1, 2                    # start skill
    li s2, 1                    # episode
    li s3, 1                    # map
    li s4, 0                    # autostart
    la a0, str_pskill
    call d_argafter
    beqz a0, 21f
    lbu t0, 0(a0)
    addiw s1, t0, -'1'
    li s4, 1
21: la a0, str_pepisode
    call d_argafter
    beqz a0, 22f
    lbu t0, 0(a0)
    addiw s2, t0, -'0'
    li s3, 1
    li s4, 1
22: la a0, str_pwarp
    call M_CheckParm
    beqz a0, 23f
    lw t0, myargc
    addi t1, t0, -1
    bge a0, t1, 23f
    li s4, 1
    la t2, myargv
    slli t3, a0, 3
    add t3, t3, t2
    ld t4, 8(t3)
    lw t5, gamemode
    li t6, GM_COMMERCIAL
    bne t5, t6, 221f
    mv a0, t4
    call d_atoi
    mv s3, a0
    j 23f
221: lbu t5, 0(t4)
    addiw s2, t5, -'0'
    li s3, 1
    addi t1, a0, 2
    bge t1, t0, 23f
    ld t4, 16(t3)
    lbu t5, 0(t4)
    addiw s3, t5, -'0'
23: la a0, str_precord
    call d_argafter
    beqz a0, 24f
    li s4, 1
24: # subsystems
    call I_InitGraphics
    call I_InitInput
    call R_Init
    call P_Init
    lw a0, snd_SfxVolume
    lw a1, snd_MusicVolume
    call S_Init
    call HU_Init
    call ST_Init
    call M_Init
    # Doom II file without MAP01: input is ignored
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 25f
    la a0, str_map01
    call W_CheckNumForName
    bgez a0, 25f
    li t0, 1
    sw t0, d_noinput, t1
25: la a0, str_pplaydemo
    call d_argafter
    beqz a0, 26f
    li t0, 1
    sw t0, singledemo, t1
    call G_DeferedPlayDemo
    call D_DoomLoop
26: la a0, str_ptimedemo
    call d_argafter
    beqz a0, 27f
    call G_TimeDemo
    call D_DoomLoop
27: la a0, str_ploadgame
    call d_argafter
    beqz a0, 28f
    lbu a0, 0(a0)
    addiw a0, a0, -'0'
    call G_LoadGame
28: lw t0, gameaction
    li t1, GA_LOADGAME
    beq t0, t1, 30f
    bnez s4, 29f
    lw t0, netgame
    bnez t0, 29f
    call D_StartTitle
    j 30f
29: mv a0, s1
    mv a1, s2
    mv a2, s3
    call G_InitNew
30: call D_DoomLoop
    FLEAVE 6

# ------------------------------------------------------------------ data
.section .rodata
str_starting: .asciz "D_DoomMain: starting\n"
str_playpal: .asciz "PLAYPAL"
str_mpause: .asciz "M_PAUSE"
str_titlepic: .asciz "TITLEPIC"
str_credit: .asciz "CREDIT"
str_help2: .asciz "HELP2"
str_demo1: .asciz "DEMO1"
str_demo2: .asciz "DEMO2"
str_demo3: .asciz "DEMO3"
str_demo4: .asciz "DEMO4"
str_map01: .asciz "MAP01"
str_e1m1: .asciz "E1M1"
str_e3m1: .asciz "E3M1"
str_e4m1: .asciz "E4M1"
str_badversion: .asciz "Unknown game version '%s'"
str_pnomonsters: .asciz "-nomonsters"
str_prespawn: .asciz "-respawn"
str_pfast: .asciz "-fast"
str_pdeathmatch: .asciz "-deathmatch"
str_paltdeath: .asciz "-altdeath"
str_pnodraw: .asciz "-nodraw"
str_pturbo: .asciz "-turbo"
str_pskill: .asciz "-skill"
str_pepisode: .asciz "-episode"
str_pwarp: .asciz "-warp"
str_precord: .asciz "-record"
str_pplaydemo: .asciz "-playdemo"
str_ptimedemo: .asciz "-timedemo"
str_ploadgame: .asciz "-loadgame"
str_pgameversion: .asciz "-gameversion"
n_doom2: .asciz "doom2.wad"
n_doom2f: .asciz "doom2f.wad"
n_freedoom2: .asciz "freedoom2.wad"
n_freedm: .asciz "freedm.wad"
n_plutonia: .asciz "plutonia.wad"
n_tnt: .asciz "tnt.wad"
n_hacx: .asciz "hacx.wad"
n_doom: .asciz "doom.wad"
n_doom1: .asciz "doom1.wad"
n_freedoom1: .asciz "freedoom1.wad"
n_chex: .asciz "chex.wad"
v_12: .asciz "1.2"
v_15: .asciz "1.5"
v_1666: .asciz "1.666"
v_17: .asciz "1.7"
v_18: .asciz "1.8"
v_19: .asciz "1.9"
v_hacx: .asciz "hacx"
v_ult: .asciz "ultimate"
v_final: .asciz "final"
v_final2: .asciz "final2"
v_chex: .asciz "chex"
.balign 8
iwadnames:
    .dword n_doom2, 2
    .dword n_doom2f, 2
    .dword n_freedoom2, 2
    .dword n_freedm, 2
    .dword n_plutonia, 3
    .dword n_tnt, 3
    .dword n_hacx, 2
    .dword n_doom, 1
    .dword n_doom1, 1
    .dword n_freedoom1, 1
    .dword n_chex, 1
    .dword 0, 0
# only 1.9 and Ultimate Doom are emulated; the other names map to the nearest
versionnames:
    .dword v_12, GV_19
    .dword v_15, GV_19
    .dword v_1666, GV_19
    .dword v_17, GV_19
    .dword v_18, GV_19
    .dword v_19, GV_19
    .dword v_hacx, GV_19
    .dword v_ult, GV_ULTIMATE
    .dword v_final, GV_ULTIMATE
    .dword v_final2, GV_ULTIMATE
    .dword v_chex, GV_ULTIMATE
    .dword 0, 0

.section .data
.balign 4
.globl wipegamestate
wipegamestate: .word GS_DEMOSCREEN
oldgamestate: .word -1

.section .bss
.balign 8
events: .space MAXEVENTS*SIZEOF_EVENT
.globl localcmds
localcmds: .space BACKUPTICS*SIZEOF_TICCMD
pagename: .dword 0
wipe_y: .space 320*4
eventhead: .word 0
eventtail: .word 0
d_noinput: .word 0
.globl maketic
maketic: .word 0
nettime: .word 0
.globl advancedemo
advancedemo: .word 0
demosequence: .word 0
pagetic: .word 0
viewactivestate: .word 0
menuactivestate: .word 0
inhelpscreensstate: .word 0
fullscreen: .word 0
borderdrawcount: .word 0
