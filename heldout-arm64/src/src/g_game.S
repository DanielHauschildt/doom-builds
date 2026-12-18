// g_game.S - game flow: tics, commands, starting games and levels, lives, exits, recordings, saved games.
// Chapter 01 (§2-§7, §10.1 rules), chapter 12, chapter 16 runtime rules.
.include "doom.inc"

.equ CMDRING, 16                 // must match d_main.S (local command ring)
.equ BODYQUESIZE, 32
.equ TURBOTHRESHOLD, 0x32
.equ SLOWTURNTICS, 6
.equ MAXPLMOVE, 50
.equ SAVEGAMESIZE, 0x2C000
.equ SAVESTRINGSIZE, 24
.equ NUMSAVESLOTS, 6
.equ DEMOBUFSIZE, 0x20000
.equ DEMOMARKER, 0x80
.equ DEMOVERSION, 109
// default controls (ch 01 §8.2), doom key codes
.equ KEYD_RIGHT, KEY_RIGHTARROW
.equ KEYD_LEFT, KEY_LEFTARROW
.equ KEYD_UP, KEY_UPARROW
.equ KEYD_DOWN, KEY_DOWNARROW
.equ KEYD_STRAFELEFT, 0x2c       // ','
.equ KEYD_STRAFERIGHT, 0x2e      // '.'
.equ KEYD_FIRE, KEY_RCTRL
.equ KEYD_USE, 0x20              // space
.equ KEYD_STRAFE, KEY_RALT
.equ KEYD_SPEED, KEY_RSHIFT
.equ KEYD_DEMOQUIT, 0x71         // 'q'
.equ MOUSEB_FIRE, 0
.equ MOUSEB_STRAFE, 1
.equ MOUSEB_FORWARD, 2
.equ JOYB_FIRE, 0
.equ JOYB_STRAFE, 1
.equ JOYB_USE, 3
.equ JOYB_SPEED, 2

// x = &players[w idx]   (clobbers x9)
.macro PLAYERP dst, idx
    mov     w9, #PLAYER_SIZE
    adrl    \dst, players
    umaddl  \dst, \idx, w9, \dst
.endm
// w dst = playeringame[w idx]
.macro INGAME dst, idx
    adrl    x9, playeringame
    ldr     \dst, [x9, \idx, uxtw #2]
.endm

// ================================================================ G_Ticker (ch 01 §3.1)
func G_Ticker
    fenter
    // step 2: the title loop takes its next step
    ldrw    w0, advancedemo
    cbz     w0, 1f
    bl      D_DoAdvanceDemo
1:  // step 3: rebirth of waiting players, in number order (§5.1)
    mov     w19, #0
.Lgt_reb:
    INGAME  w1, w19
    cbz     w1, 2f
    PLAYERP x2, w19
    ldr     w1, [x2, #PL_PLAYERSTATE]
    cmp     w1, #PST_REBORN
    b.ne    2f
    mov     w0, w19
    bl      gg_DoReborn
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    .Lgt_reb
    // step 4: pending changes (§3.2); one may leave another pending
.Lgt_act:
    ldrw    w0, gameaction
    cbz     w0, .Lgt_cmds
    cmp     w0, #ga_screenshot
    b.ls    3f
    strw    wzr, gameaction
    b       .Lgt_cmds
3:  adrl    x1, .Lgt_jt
    ldr     x1, [x1, w0, uxtw #3]
    blr     x1
    b       .Lgt_act
    // step 5: commands of this tic (§3.3)
.Lgt_cmds:
    mov     w19, #0
.Lgt_cmd:
    INGAME  w1, w19
    cbz     w1, .Lgt_cmdnext
    PLAYERP x20, w19
    add     x21, x20, #PL_CMD
    mov     x3, #0
    ldrw    w0, consoleplayer
    cmp     w0, w19
    b.ne    1f
    ldrw    w1, gametic
    and     w1, w1, #(CMDRING-1)
    adrl    x2, localcmds
    ldr     x3, [x2, w1, uxtw #3]
1:  str     x3, [x21]
    ldrw    w0, demoplayback
    cbz     w0, 2f
    mov     x0, x21
    bl      gg_ReadDemoTiccmd
2:  ldrw    w0, demorecording
    cbz     w0, 3f
    mov     x0, x21
    bl      gg_WriteDemoTiccmd
3:  // turbo warning
    ldrsb   w0, [x20, #PL_CMD_FORWARD]
    cmp     w0, #TURBOTHRESHOLD
    b.le    4f
    mov     w1, #1
    str     w1, [x20, #PL_TURBOMARK]
4:  ldrw    w0, gametic
    tst     w0, #31
    b.ne    .Lgt_cmdnext
    ubfx    w1, w0, #5, #2
    cmp     w1, w19
    b.ne    .Lgt_cmdnext
    ldr     w1, [x20, #PL_TURBOMARK]
    cbz     w1, .Lgt_cmdnext
    adrl    x0, gg_turbomsg
    adrl    x1, txt_turbo
    adrl    x2, gg_playernames
    ldr     x2, [x2, w19, uxtw #3]
    bl      M_Sprintf
    ldrw    w0, consoleplayer
    PLAYERP x1, w0
    adrl    x2, gg_turbomsg
    str     x2, [x1, #PL_MESSAGE]
    str     wzr, [x20, #PL_TURBOMARK]
.Lgt_cmdnext:
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    .Lgt_cmd
    // step 6: pause and save buttons (§3.4)
    mov     w19, #0
.Lgt_sp:
    INGAME  w1, w19
    cbz     w1, .Lgt_spnext
    PLAYERP x20, w19
    ldrb    w1, [x20, #PL_CMD_BUTTONS]
    tbz     w1, #7, .Lgt_spnext
    and     w2, w1, #BT_SPECIALMASK
    cmp     w2, #BTS_PAUSE
    b.ne    5f
    ldrw    w0, paused
    eor     w0, w0, #1
    strw    w0, paused
    cbz     w0, 6f
    bl      S_PauseSound
    b       .Lgt_spnext
6:  bl      S_ResumeSound
    b       .Lgt_spnext
5:  cmp     w2, #BTS_SAVEGAME
    b.ne    .Lgt_spnext
    adrl    x0, savedescription
    ldrb    w3, [x0]
    cbnz    w3, 7f
    adrl    x1, txt_save_name_in_network_game
    bl      strcpy
7:  ldrb    w1, [x20, #PL_CMD_BUTTONS]
    and     w1, w1, #BTS_SAVEMASK
    lsr     w1, w1, #BTS_SAVESHIFT
    strw    w1, savegameslot
    mov     w0, #ga_savegame
    strw    w0, gameaction
.Lgt_spnext:
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    .Lgt_sp
    // step 7: the phase does its work
    ldrw    w0, gamestate
    cmp     w0, #GS_LEVEL
    b.ne    8f
    bl      P_Ticker
    bl      ST_Ticker
    bl      AM_Ticker
    bl      HU_Ticker
    b       9f
8:  cmp     w0, #GS_INTERMISSION
    b.ne    10f
    bl      WI_Ticker
    b       9f
10: cmp     w0, #GS_FINALE
    b.ne    11f
    bl      F_Ticker
    b       9f
11: cmp     w0, #GS_DEMOSCREEN
    b.ne    9f
    bl      D_PageTicker
9:  // step 8: game clock
    ldrw    w0, gametic
    add     w0, w0, #1
    strw    w0, gametic
    fexit

// ================================================================ rebirth (§5.1, ch 04 §7.2)
gg_DoReborn:
    fenter
    mov     w19, w0
    ldrw    w1, netgame
    cbnz    w1, 1f
    mov     w1, #ga_loadlevel               // not a network game: reload the level
    strw    w1, gameaction
    b       .Ldr_out
1:  PLAYERP x20, w19
    ldr     x1, [x20, #PL_MO]
    cbz     x1, 2f
    str     xzr, [x1, #MO_PLAYER]           // old body becomes an ordinary corpse
2:  ldrw    w1, deathmatch
    cbz     w1, 3f
    mov     w0, w19
    bl      G_DeathMatchSpawnPlayer
    b       .Ldr_out
3:  adrl    x21, playerstarts
    mov     w2, #MAPTHING_SIZE
    umaddl  x22, w19, w2, x21               // own start
    mov     w0, w19
    mov     x1, x22
    bl      G_CheckSpot
    cbz     w0, 4f
    mov     x0, x22
    bl      P_SpawnPlayer
    b       .Ldr_out
4:  mov     w23, #0
5:  mov     w2, #MAPTHING_SIZE
    umaddl  x24, w23, w2, x21
    mov     w0, w19
    mov     x1, x24
    bl      G_CheckSpot
    cbz     w0, 6f
    add     w1, w19, #1
    strh    w1, [x24, #MT_TYPE_OFS]
    mov     x0, x24
    bl      P_SpawnPlayer
    add     w1, w23, #1
    strh    w1, [x24, #MT_TYPE_OFS]
    b       .Ldr_out
6:  add     w23, w23, #1
    cmp     w23, #MAXPLAYERS
    b.lo    5b
    mov     x0, x22                         // none free: own start anyway
    bl      P_SpawnPlayer
.Ldr_out:
    fexit

// G_CheckSpot(w0 player, x1 mapthing) -> w0 (ch 04 §7.2 test, §7.3 test while loading)
func G_CheckSpot
    fenter
    mov     w19, w0
    mov     x20, x1
    ldrsh   w22, [x20, #MT_X_OFS]
    lsl     w22, w22, #FRACBITS
    ldrsh   w23, [x20, #MT_Y_OFS]
    lsl     w23, w23, #FRACBITS
    PLAYERP x21, w19
    ldr     x24, [x21, #PL_MO]
    cbnz    x24, .Lcs_live
    // level being loaded: free unless a lower player's body stands exactly there
    mov     w25, #0
1:  cmp     w25, w19
    b.ge    .Lcs_yes
    INGAME  w1, w25
    cbz     w1, 2f
    PLAYERP x1, w25
    ldr     x1, [x1, #PL_MO]
    cbz     x1, 2f
    ldr     w2, [x1, #MO_X]
    cmp     w2, w22
    b.ne    2f
    ldr     w2, [x1, #MO_Y]
    cmp     w2, w23
    b.eq    .Lcs_no
2:  add     w25, w25, #1
    b       1b
.Lcs_live:
    mov     x0, x24
    mov     w1, w22
    mov     w2, w23
    bl      P_CheckPosition
    cbz     w0, .Lcs_no
    // old body joins the body queue (flush the oldest if full)
    adrl    x25, bodyque
    ldrw    w0, bodyqueslot
    cmp     w0, #BODYQUESIZE
    b.lt    3f
    and     w1, w0, #(BODYQUESIZE-1)
    ldr     x0, [x25, w1, uxtw #3]
    bl      P_RemoveMobj
3:  ldrw    w0, bodyqueslot
    and     w1, w0, #(BODYQUESIZE-1)
    str     x24, [x25, w1, uxtw #3]
    add     w0, w0, #1
    strw    w0, bodyqueslot
    // teleport fog: an = (ANG45 * (angle/45)) >> 19, signed (reads finetangent below finesine)
    mov     w0, w22
    mov     w1, w23
    bl      R_PointInSubsector
    ldr     x0, [x0, #SS_SECTOR]
    ldr     w26, [x0, #SEC_FLOORHEIGHT]
    ldrsh   w0, [x20, #MT_ANGLE_OFS]
    mov     w1, #45
    sdiv    w0, w0, w1
    mov     w1, #ANG45
    mul     w0, w0, w1
    asr     w0, w0, #ANGLETOFINESHIFT
    adrl    x1, finesine
    add     w2, w0, #2048
    ldr     w3, [x1, w2, sxtw #2]           // finecosine[an]
    ldr     w4, [x1, w0, sxtw #2]           // finesine[an]
    mov     w5, #20
    madd    w0, w3, w5, w22
    madd    w1, w4, w5, w23
    mov     w2, w26
    mov     w3, #MT_TELEPORT_FOG
    bl      P_SpawnMobj
    mov     x25, x0
    ldrw    w1, consoleplayer
    PLAYERP x2, w1
    ldr     w1, [x2, #PL_VIEWZ]
    cmp     w1, #1
    b.eq    .Lcs_yes
    mov     x0, x25
    mov     w1, #sfx_telept
    bl      S_StartSound
.Lcs_yes:
    mov     w0, #1
    fexit
.Lcs_no:
    mov     w0, #0
    fexit

// G_DeathMatchSpawnPlayer(w0 player) (ch 04 §7.3)
func G_DeathMatchSpawnPlayer
    fenter
    mov     w19, w0
    adrl    x1, deathmatch_p
    ldr     x1, [x1]
    adrl    x2, deathmatchstarts
    sub     x1, x1, x2
    mov     x3, #MAPTHING_SIZE
    udiv    x20, x1, x3
    cmp     w20, #4
    b.ge    1f
    adrl    x0, .Lmsg_dmspots
    mov     w1, w20
    bl      I_Error
1:  mov     w21, #0
2:  bl      P_Random
    udiv    w1, w0, w20
    msub    w1, w1, w20, w0
    adrl    x2, deathmatchstarts
    mov     w3, #MAPTHING_SIZE
    umaddl  x22, w1, w3, x2
    mov     w0, w19
    mov     x1, x22
    bl      G_CheckSpot
    cbz     w0, 3f
    add     w1, w19, #1
    strh    w1, [x22, #MT_TYPE_OFS]
    mov     x0, x22
    bl      P_SpawnPlayer
    b       5f
3:  add     w21, w21, #1
    cmp     w21, #20
    b.lo    2b
    // 20 failures: the player's own start, if any map had it
    adrl    x2, playerstarts
    mov     w3, #MAPTHING_SIZE
    umaddl  x22, w19, w3, x2
    ldrsh   w1, [x22, #MT_TYPE_OFS]
    cbnz    w1, 4f
    PLAYERP x1, w19
    ldr     x1, [x1, #PL_MO]
    cbnz    x1, 5f                          // later: keeps waiting to be reborn
    adrl    x0, .Lmsg_nostart
    add     w1, w19, #1
    bl      I_Error
4:  mov     x0, x22
    bl      P_SpawnPlayer
5:  fexit

// G_PlayerReborn(w0 player): starting values (ch 04 §7.4)
func G_PlayerReborn
    fenter
    PLAYERP x19, w0
    ldr     x20, [x19, #PL_FRAGS]
    ldr     x21, [x19, #PL_FRAGS+8]
    ldr     w22, [x19, #PL_KILLCOUNT]
    ldr     w23, [x19, #PL_ITEMCOUNT]
    ldr     w24, [x19, #PL_SECRETCOUNT]
    ldr     w25, [x19, #PL_TURBOMARK]
    mov     x0, x19
    mov     w1, #0
    mov     x2, #PL_PRIV
    bl      memset
    str     x20, [x19, #PL_FRAGS]
    str     x21, [x19, #PL_FRAGS+8]
    str     w22, [x19, #PL_KILLCOUNT]
    str     w23, [x19, #PL_ITEMCOUNT]
    str     w24, [x19, #PL_SECRETCOUNT]
    str     w25, [x19, #PL_TURBOMARK]
    mov     w1, #1
    str     w1, [x19, #PL_USEDOWN]
    str     w1, [x19, #PL_ATTACKDOWN]
    str     wzr, [x19, #PL_PLAYERSTATE]     // PST_LIVE
    mov     w1, #100
    str     w1, [x19, #PL_HEALTH]
    mov     w1, #wp_pistol
    str     w1, [x19, #PL_READYWEAPON]
    str     w1, [x19, #PL_PENDINGWEAPON]
    mov     w1, #1
    str     w1, [x19, #PL_WEAPONOWNED + 4*wp_fist]
    str     w1, [x19, #PL_WEAPONOWNED + 4*wp_pistol]
    mov     w1, #50
    str     w1, [x19, #PL_AMMO + 4*am_clip]
    adrl    x1, maxammo
    ldr     x2, [x1]
    ldr     x3, [x1, #8]
    str     x2, [x19, #PL_MAXAMMO]
    str     x3, [x19, #PL_MAXAMMO+8]
    fexit

// level completed: powers, keys, shadow, lights, counters (§6.2 step 1)
gg_PlayerFinishLevel:
    PLAYERP x1, w0
    add     x2, x1, #PL_POWERS
    mov     x3, #0
1:  str     wzr, [x2, x3, lsl #2]           // 6 powers + 6 cards (contiguous)
    add     x3, x3, #1
    cmp     x3, #(NUMPOWERS + NUMCARDS)
    b.lo    1b
    ldr     x2, [x1, #PL_MO]
    cbz     x2, 2f
    ldr     w3, [x2, #MO_FLAGS]
    bic     w3, w3, #MF_SHADOWED
    str     w3, [x2, #MO_FLAGS]
2:  str     wzr, [x1, #PL_EXTRALIGHT]
    str     wzr, [x1, #PL_FIXEDCOLORMAP]
    str     wzr, [x1, #PL_DAMAGECOUNT]
    str     wzr, [x1, #PL_BONUSCOUNT]
    ret

// ================================================================ starting levels and games (§4)
// G_DoLoadLevel (§4.2)
func G_DoLoadLevel
    fenter
    ldrw    w0, gametic
    strw    w0, levelstarttic
    mov     w0, #-1                         // next picture melts, also from level to level
    strw    w0, wipegamestate
    mov     w0, #GS_LEVEL
    strw    w0, gamestate
    mov     w19, #0
1:  PLAYERP x20, w19
    INGAME  w1, w19
    cbz     w1, 2f
    ldr     w1, [x20, #PL_PLAYERSTATE]
    cmp     w1, #PST_DEAD
    b.ne    2f
    mov     w1, #PST_REBORN
    str     w1, [x20, #PL_PLAYERSTATE]
2:  str     xzr, [x20, #PL_FRAGS]
    str     xzr, [x20, #PL_FRAGS+8]
    str     wzr, [x20, #PL_TURBOMARK]       // level start removes turbo marks
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    1b
    // serial note
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    3f
    adrl    x0, .Lmsg_loadlevel2
    ldrw    w1, gamemap
    bl      I_Printf
    b       4f
3:  adrl    x0, .Lmsg_loadlevel1
    ldrw    w1, gameepisode
    ldrw    w2, gamemap
    bl      I_Printf
4:  ldrw    w0, gameepisode
    ldrw    w1, gamemap
    mov     w2, #0
    ldrw    w3, gameskill
    bl      P_SetupLevel
    ldrw    w0, consoleplayer
    strw    w0, displayplayer
    strw    wzr, gameaction
    // all keys and buttons released, movement dropped, no pause/save requests, not paused
    adrl    x0, gamekeydown
    mov     w1, #0
    mov     x2, #256
    bl      memset
    strw    wzr, mousex
    strw    wzr, mousey
    strw    wzr, joyxmove
    strw    wzr, joyymove
    strw    wzr, sendpause
    strw    wzr, sendsave
    strw    wzr, paused
    strw    wzr, mousebuttons
    strw    wzr, joybuttons
    fexit

// G_InitNew(w0 skill, w1 episode, w2 map) (§4.1, ch 16 §16.5.17)
func G_InitNew
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    ldrw    w0, paused
    cbz     w0, 1f
    strw    wzr, paused
    bl      S_ResumeSound
1:  cmp     w19, #sk_nightmare
    b.le    2f
    mov     w19, #sk_nightmare
2:  ldrw    w0, gameversion
    cmp     w0, #GV_ULTIMATE
    b.lt    3f
    cbnz    w20, 4f                         // from Ultimate Doom on: 0 becomes 4
    mov     w20, #4
    b       4f
3:  cmp     w20, #1
    b.ge    31f
    mov     w20, #1
31: cmp     w20, #3
    b.le    4f
    mov     w20, #3
4:  ldrw    w0, gamemode
    cmp     w0, #GM_SHAREWARE
    b.ne    5f
    cmp     w20, #1
    b.le    5f
    mov     w20, #1
5:  cmp     w21, #1
    b.ge    6f
    mov     w21, #1
6:  ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    7f
    cmp     w21, #9
    b.le    7f
    mov     w21, #9
7:  bl      M_ClearRandom                   // step 5: both sequences to their start
    ldrw    w0, respawnparm
    cmp     w0, #0
    cset    w0, ne
    cmp     w19, #sk_nightmare
    cset    w1, eq
    orr     w0, w0, w1
    strw    w0, respawnmonsters
    // step 7: fast monsters (§4.4)
    adrl    x22, states
    mov     x1, #(S_DEMON_CHASE_1 * STATE_SIZE)
    add     x22, x22, x1
    adrl    x23, mobjinfo
    ldrw    w24, gameskill                  // skill of the game before
    ldrw    w0, fastparm
    cbnz    w0, .Lin_fast
    cmp     w19, #sk_nightmare
    b.ne    8f
    cmp     w24, #sk_nightmare
    b.ne    .Lin_fast
    b       .Lin_fastdone
8:  cmp     w24, #sk_nightmare
    b.ne    .Lin_fastdone
    // from nightmare to another skill: durations doubled, missiles slower
    mov     w1, #(S_DEMON_PAIN_2 - S_DEMON_CHASE_1 + 1)
    mov     x2, x22
9:  ldr     w3, [x2, #ST_TICS]
    lsl     w3, w3, #1
    str     w3, [x2, #ST_TICS]
    add     x2, x2, #STATE_SIZE
    subs    w1, w1, #1
    b.ne    9b
    mov     w3, #(15*FRACUNIT)
    str     w3, [x23, #(MT_BARON_SHOT*MI_SIZE + MI_SPEED)]
    mov     w3, #(10*FRACUNIT)
    str     w3, [x23, #(MT_CACODEMON_SHOT*MI_SIZE + MI_SPEED)]
    str     w3, [x23, #(MT_IMP_SHOT*MI_SIZE + MI_SPEED)]
    b       .Lin_fastdone
.Lin_fast:
    mov     w1, #(S_DEMON_PAIN_2 - S_DEMON_CHASE_1 + 1)
    mov     x2, x22
10: ldr     w3, [x2, #ST_TICS]
    asr     w3, w3, #1
    str     w3, [x2, #ST_TICS]
    add     x2, x2, #STATE_SIZE
    subs    w1, w1, #1
    b.ne    10b
    mov     w3, #(20*FRACUNIT)
    str     w3, [x23, #(MT_BARON_SHOT*MI_SIZE + MI_SPEED)]
    str     w3, [x23, #(MT_CACODEMON_SHOT*MI_SIZE + MI_SPEED)]
    str     w3, [x23, #(MT_IMP_SHOT*MI_SIZE + MI_SPEED)]
.Lin_fastdone:
    // step 8: all four players wait to be reborn
    mov     w1, #0
11: PLAYERP x2, w1
    mov     w3, #PST_REBORN
    str     w3, [x2, #PL_PLAYERSTATE]
    add     w1, w1, #1
    cmp     w1, #MAXPLAYERS
    b.lo    11b
    // step 9
    mov     w0, #1
    strw    w0, usergame
    strw    wzr, paused
    strw    wzr, demoplayback
    strw    wzr, automapactive
    strw    w0, viewactive
    strw    w20, gameepisode
    strw    w21, gamemap
    strw    w19, gameskill
    // step 10: the sky (decision #11)
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    12f
    mov     w1, #1
    cmp     w21, #12
    b.lt    13f
    mov     w1, #2
    cmp     w21, #21
    b.lt    13f
    mov     w1, #3
    b       13f
12: mov     w1, w20
    sub     w2, w20, #1
    cmp     w2, #3
    b.ls    13f
    mov     w1, #1
13: adrl    x0, gg_skyname
    add     w1, w1, #'0'
    strb    w1, [x0, #3]
    bl      R_TextureNumForName
    strw    w0, skytexture
    // step 11
    bl      G_DoLoadLevel
    fexit

// G_DeferedInitNew(w0 skill, w1 episode, w2 map): new game as pending change (§4.3)
func G_DeferedInitNew
    strw    w0, gg_dskill
    strw    w1, gg_depisode
    strw    w2, gg_dmap
    mov     w0, #ga_newgame
    strw    w0, gameaction
    ret

gg_DoNewGame:
    fenter
    strw    wzr, demoplayback
    strw    wzr, gg_netdemo
    strw    wzr, netgame
    strw    wzr, deathmatch
    adrl    x0, playeringame
    str     wzr, [x0, #4]
    str     wzr, [x0, #8]
    str     wzr, [x0, #12]
    strw    wzr, respawnparm
    strw    wzr, fastparm
    strw    wzr, nomonsters
    strw    wzr, consoleplayer
    ldrw    w0, gg_dskill
    ldrw    w1, gg_depisode
    ldrw    w2, gg_dmap
    bl      G_InitNew
    strw    wzr, gameaction
    fexit

// ================================================================ finishing levels (§6)
func G_ExitLevel
    strw    wzr, gg_secretexit
    mov     w0, #ga_completed
    strw    w0, gameaction
    ret

func G_SecretExitLevel
    stp     x29, x30, [sp, #-16]!
    mov     w1, #1
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    1f
    adrl    x0, .Lname_map31
    bl      W_CheckNumForName
    lsr     w1, w0, #31
    eor     w1, w1, #1                      // secret only if MAP31 exists
1:  strw    w1, gg_secretexit
    mov     w0, #ga_completed
    strw    w0, gameaction
    ldp     x29, x30, [sp], #16
    ret

gg_DoCompleted:
    fenter
    strw    wzr, gameaction
    mov     w19, #0
1:  INGAME  w1, w19
    cbz     w1, 2f
    mov     w0, w19
    bl      gg_PlayerFinishLevel
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    1b
    ldrw    w0, automapactive
    cbz     w0, 3f
    bl      AM_Stop
3:  adrl    x20, wminfo
    ldrw    w21, gamemap
    ldrw    w22, gameepisode
    ldrw    w23, gamemode
    cmp     w23, #GM_COMMERCIAL
    b.eq    5f
    cmp     w21, #8                         // Doom 1 map 8: episode completed (§16.5.16)
    b.ne    4f
    mov     w0, #ga_victory
    strw    w0, gameaction
    b       .Ldc_out
4:  cmp     w21, #9
    b.ne    5f
    mov     w1, #0
41: PLAYERP x2, w1
    mov     w3, #1
    str     w3, [x2, #PL_DIDSECRET]
    add     w1, w1, #1
    cmp     w1, #MAXPLAYERS
    b.lo    41b
5:  ldrw    w0, consoleplayer
    PLAYERP x1, w0
    ldr     w1, [x1, #PL_DIDSECRET]
    str     w1, [x20, #WB_DIDSECRET]
    sub     w1, w22, #1
    str     w1, [x20, #WB_EPSD]
    sub     w1, w21, #1
    str     w1, [x20, #WB_LAST]
    // next map (§6.3); "unchanged" keeps WB_NEXT
    ldrw    w2, gg_secretexit
    cmp     w23, #GM_COMMERCIAL
    b.ne    6f
    cbz     w2, 51f
    cmp     w21, #15
    mov     w1, #30
    b.eq    .Ldc_setnext
    cmp     w21, #31
    mov     w1, #31
    b.eq    .Ldc_setnext
    b       .Ldc_nextdone
51: cmp     w21, #31
    mov     w1, #15
    b.eq    .Ldc_setnext
    cmp     w21, #32
    b.eq    .Ldc_setnext
    mov     w1, w21
    b       .Ldc_setnext
6:  cbz     w2, 61f
    mov     w1, #8
    b       .Ldc_setnext
61: cmp     w21, #9
    mov     w1, w21
    b.ne    .Ldc_setnext
    cmp     w22, #1
    mov     w1, #3
    b.eq    .Ldc_setnext
    cmp     w22, #2
    mov     w1, #5
    b.eq    .Ldc_setnext
    cmp     w22, #3
    mov     w1, #6
    b.eq    .Ldc_setnext
    cmp     w22, #4
    mov     w1, #2
    b.eq    .Ldc_setnext
    b       .Ldc_nextdone
.Ldc_setnext:
    str     w1, [x20, #WB_NEXT]
.Ldc_nextdone:
    ldrw    w1, totalkills
    str     w1, [x20, #WB_MAXKILLS]
    ldrw    w1, totalitems
    str     w1, [x20, #WB_MAXITEMS]
    ldrw    w1, totalsecret
    str     w1, [x20, #WB_MAXSECRET]
    str     wzr, [x20, #WB_MAXFRAGS]
    // par time (§6.5)
    adrl    x3, gg_pars                     // pars[4][10] directly followed by cpars[32]
    cmp     w23, #GM_COMMERCIAL
    b.ne    7f
    cmp     w21, #33
    b.ne    71f
    ldr     w1, =-168538955                 // MAP33: raw value, not multiplied
    b       .Ldc_par
71: sub     w2, w21, #1
    add     w2, w2, #40
    b       72f
7:  cmp     w22, #4
    b.ge    73f
    mov     w2, #10
    madd    w2, w22, w2, w21
    b       72f
73: add     w2, w21, #40                    // episode 4 and up: cpars[map]
72: mov     w1, #0
    cmp     w2, #72
    b.hs    .Ldc_par
    ldr     w1, [x3, w2, uxtw #2]
    mov     w4, #TICRATE
    mul     w1, w1, w4
.Ldc_par:
    str     w1, [x20, #WB_PARTIME]
    ldrw    w1, consoleplayer
    str     w1, [x20, #WB_PNUM]
    mov     w19, #0
8:  PLAYERP x1, w19
    mov     w2, #WBP_SIZE
    umaddl  x2, w19, w2, x20
    add     x2, x2, #WB_PLYR
    INGAME  w3, w19
    str     w3, [x2, #WBP_IN]
    ldr     w3, [x1, #PL_KILLCOUNT]
    str     w3, [x2, #WBP_SKILLS]
    ldr     w3, [x1, #PL_ITEMCOUNT]
    str     w3, [x2, #WBP_SITEMS]
    ldr     w3, [x1, #PL_SECRETCOUNT]
    str     w3, [x2, #WBP_SSECRET]
    ldrw    w3, leveltime
    str     w3, [x2, #WBP_STIME]
    ldr     x3, [x1, #PL_FRAGS]
    str     x3, [x2, #WBP_FRAGS]
    ldr     x3, [x1, #PL_FRAGS+8]
    str     x3, [x2, #WBP_FRAGS+8]
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    8b
    mov     w0, #GS_INTERMISSION
    strw    w0, gamestate
    strw    wzr, viewactive
    strw    wzr, automapactive
    mov     x0, x20
    bl      WI_Start
.Ldc_out:
    fexit

// G_WorldDone: the intermission has ended (§6.4)
func G_WorldDone
    stp     x29, x30, [sp, #-16]!
    mov     w0, #ga_worlddone
    strw    w0, gameaction
    ldrw    w1, gg_secretexit
    cbz     w1, 1f
    ldrw    w0, consoleplayer
    PLAYERP x2, w0
    mov     w3, #1
    str     w3, [x2, #PL_DIDSECRET]
1:  ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    3f
    ldrw    w0, gamemap
    cmp     w0, #15
    b.eq    2f
    cmp     w0, #31
    b.eq    2f
    cmp     w0, #6
    b.eq    4f
    cmp     w0, #11
    b.eq    4f
    cmp     w0, #20
    b.eq    4f
    cmp     w0, #30
    b.eq    4f
    b       3f
2:  cbz     w1, 3f
4:  bl      F_StartFinale
3:  ldp     x29, x30, [sp], #16
    ret

gg_DoWorldDone:
    stp     x29, x30, [sp, #-16]!
    mov     w0, #GS_LEVEL
    strw    w0, gamestate
    adrl    x0, wminfo
    ldr     w0, [x0, #WB_NEXT]
    add     w0, w0, #1
    strw    w0, gamemap
    bl      G_DoLoadLevel
    strw    wzr, gameaction
    mov     w0, #1
    strw    w0, viewactive
    ldp     x29, x30, [sp], #16
    ret

gg_Victory:
    stp     x29, x30, [sp, #-16]!
    strw    wzr, gameaction
    bl      F_StartFinale
    ldp     x29, x30, [sp], #16
    ret

func G_ScreenShot
    mov     w0, #ga_screenshot
    strw    w0, gameaction
    ret

gg_DoScreenShot:
    stp     x29, x30, [sp, #-16]!
    adrl    x0, .Lmsg_screenshot
    bl      I_Printf
    ldrw    w0, consoleplayer
    PLAYERP x1, w0
    adrl    x2, txt_screenshot
    str     x2, [x1, #PL_MESSAGE]
    strw    wzr, gameaction
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ recordings (ch 12 §1-§3)
// G_DeferedPlayDemo(x0 lump name)
func G_DeferedPlayDemo
    adrl    x1, gg_defdemoname
    str     x0, [x1]
    mov     w0, #ga_playdemo
    strw    w0, gameaction
    ret

gg_DoPlayDemo:
    fenter
    strw    wzr, gameaction
    adrl    x0, gg_defdemoname
    ldr     x0, [x0]
    bl      W_GetNumForName                 // missing recording: fatal error
    mov     w19, w0
    bl      W_CacheLumpNum
    mov     x20, x0
    mov     w0, w19
    bl      W_LumpLength
    add     x1, x20, w0, uxtw
    adrl    x2, gg_demoend
    str     x1, [x2]
    adrl    x0, .Lmsg_demostart
    adrl    x1, gg_defdemoname
    ldr     x1, [x1]
    bl      I_Printf
    // §3.1 step 1: version
    ldrb    w1, [x20, #0]
    cmp     w1, #DEMOVERSION
    b.eq    1f
    adrl    x0, .Lmsg_demoversion
    mov     w2, #DEMOVERSION
    bl      I_Error
1:  ldrb    w21, [x20, #1]                  // skill
    ldrb    w22, [x20, #2]                  // episode
    ldrb    w23, [x20, #3]                  // map
    ldrb    w0, [x20, #4]
    strw    w0, deathmatch
    ldrb    w0, [x20, #5]
    strw    w0, respawnparm
    ldrb    w0, [x20, #6]
    strw    w0, fastparm
    ldrb    w0, [x20, #7]
    strw    w0, nomonsters
    ldrb    w0, [x20, #8]
    strw    w0, consoleplayer
    adrl    x1, playeringame
    mov     x2, #0
2:  add     x3, x20, #9
    ldrb    w0, [x3, x2]
    str     w0, [x1, x2, lsl #2]
    add     x2, x2, #1
    cmp     x2, #MAXPLAYERS
    b.lo    2b
    // §3.1 step 3: player 1 in the game makes it a network game
    ldr     w0, [x1, #4]
    cbz     w0, 3f
    mov     w0, #1
    strw    w0, netgame
    strw    w0, gg_netdemo
3:  add     x0, x20, #13
    adrl    x1, gg_demo_p
    str     x0, [x1]
    mov     w0, w21
    mov     w1, w22
    mov     w2, w23
    bl      G_InitNew
    strw    wzr, usergame
    mov     w0, #1
    strw    w0, demoplayback
    fexit

// read one player's command from the recording (§3.2); the marker ends it (§3.3)
gg_ReadDemoTiccmd:
    fenter
    mov     x19, x0
    adrl    x20, gg_demo_p
    ldr     x1, [x20]
    adrl    x2, gg_demoend
    ldr     x2, [x2]
    add     x3, x1, #4
    cmp     x3, x2
    b.hi    1f                              // end of the data counts as the marker
    ldrb    w3, [x1]
    cmp     w3, #DEMOMARKER
    b.eq    1f
    ldrb    w3, [x1, #0]
    strb    w3, [x19, #0]                   // forward
    ldrb    w3, [x1, #1]
    strb    w3, [x19, #1]                   // sideways
    ldrb    w3, [x1, #2]
    lsl     w3, w3, #8
    strh    w3, [x19, #2]                   // turn: upper byte
    ldrb    w3, [x1, #3]
    strb    w3, [x19, #7]                   // buttons
    add     x1, x1, #4
    str     x1, [x20]
    fexit
1:  bl      G_CheckDemoStatus
    fexit

// write one command while recording (§2)
gg_WriteDemoTiccmd:
    fenter
    mov     x19, x0
    adrl    x0, gamekeydown
    ldrb    w0, [x0, #KEYD_DEMOQUIT]
    cbz     w0, 1f
    bl      G_CheckDemoStatus
1:  adrl    x20, gg_demo_p
    ldr     x1, [x20]
    adrl    x2, gg_demoend
    ldr     x2, [x2]
    sub     x2, x2, #16
    cmp     x1, x2
    b.ls    2f
    bl      G_CheckDemoStatus
2:  ldr     x1, [x20]
    mov     x21, x1
    ldrb    w3, [x19, #0]
    strb    w3, [x1, #0]
    ldrb    w3, [x19, #1]
    strb    w3, [x1, #1]
    ldrsh   w3, [x19, #2]
    add     w3, w3, #128
    asr     w3, w3, #8
    strb    w3, [x1, #2]
    ldrb    w3, [x19, #7]
    strb    w3, [x1, #3]
    add     x1, x1, #4
    // read it back so the game uses what a playback reads
    str     x21, [x20]
    mov     x0, x19
    bl      gg_ReadDemoTiccmd
    fexit

// G_BeginRecording: header (§1.1) into the RAM recording buffer
func G_BeginRecording
    adrl    x0, gg_demobuf
    adrl    x1, gg_demoend
    mov     x2, #DEMOBUFSIZE
    add     x2, x0, x2
    str     x2, [x1]
    mov     w1, #DEMOVERSION
    strb    w1, [x0, #0]
    ldrw    w1, gameskill
    strb    w1, [x0, #1]
    ldrw    w1, gameepisode
    strb    w1, [x0, #2]
    ldrw    w1, gamemap
    strb    w1, [x0, #3]
    ldrw    w1, deathmatch
    strb    w1, [x0, #4]
    ldrw    w1, respawnparm
    strb    w1, [x0, #5]
    ldrw    w1, fastparm
    strb    w1, [x0, #6]
    ldrw    w1, nomonsters
    strb    w1, [x0, #7]
    ldrw    w1, consoleplayer
    strb    w1, [x0, #8]
    adrl    x2, playeringame
    ldr     w1, [x2, #0]
    strb    w1, [x0, #9]
    ldr     w1, [x2, #4]
    strb    w1, [x0, #10]
    ldr     w1, [x2, #8]
    strb    w1, [x0, #11]
    ldr     w1, [x2, #12]
    strb    w1, [x0, #12]
    add     x0, x0, #13
    adrl    x1, gg_demo_p
    str     x0, [x1]
    mov     w0, #1
    strw    w0, demorecording
    ret

// G_CheckDemoStatus -> w0 1 if a playback ended (§3.3)
func G_CheckDemoStatus
    fenter
    ldrw    w0, demoplayback
    cbz     w0, 2f
    adrl    x0, .Lmsg_demoend
    adrl    x1, gg_defdemoname
    ldr     x1, [x1]
    bl      I_Printf
    ldrw    w0, singledemo
    cbz     w0, 1f
    bl      I_Quit
1:  strw    wzr, demoplayback
    strw    wzr, gg_netdemo
    strw    wzr, netgame
    strw    wzr, deathmatch
    adrl    x0, playeringame
    str     wzr, [x0, #4]
    str     wzr, [x0, #8]
    str     wzr, [x0, #12]
    strw    wzr, respawnparm
    strw    wzr, fastparm
    strw    wzr, nomonsters
    strw    wzr, consoleplayer
    bl      D_AdvanceDemo
    mov     w0, #1
    fexit
2:  ldrw    w0, demorecording
    cbz     w0, 3f
    adrl    x0, gg_demo_p
    ldr     x0, [x0]
    mov     w1, #DEMOMARKER
    strb    w1, [x0]
    strw    wzr, demorecording
    adrl    x0, .Lmsg_demorecorded
    bl      I_Printf
    bl      I_Quit
3:  mov     w0, #0
    fexit

// ================================================================ saved games (ch 12 §4-§6), RAM slots
// G_SaveGame(w0 slot, x1 description)
func G_SaveGame
    stp     x29, x30, [sp, #-16]!
    strw    w0, savegameslot
    adrl    x0, savedescription
    mov     x2, #SAVESTRINGSIZE
    bl      strncpy
    adrl    x0, savedescription
    strb    wzr, [x0, #SAVESTRINGSIZE]
    mov     w0, #1
    strw    w0, sendsave
    ldp     x29, x30, [sp], #16
    ret

// G_LoadGame(w0 slot)
func G_LoadGame
    strw    w0, gg_loadslot
    mov     w0, #ga_loadgame
    strw    w0, gameaction
    ret

// G_ReadSaveDescription(w0 slot, x1 dest) -> w0 1 if the slot holds a game; dest gets the 24-byte description + NUL
func G_ReadSaveDescription
    strb    wzr, [x1]
    cmp     w0, #NUMSAVESLOTS
    b.hs    2f
    adrl    x2, gg_slotlen
    ldr     w3, [x2, w0, uxtw #2]
    cbz     w3, 2f
    adrl    x2, gg_slots
    ldr     w3, =SAVEGAMESIZE
    umaddl  x2, w0, w3, x2
    mov     x3, #0
1:  ldrb    w4, [x2, x3]
    strb    w4, [x1, x3]
    add     x3, x3, #1
    cmp     x3, #SAVESTRINGSIZE
    b.lo    1b
    strb    wzr, [x1, #SAVESTRINGSIZE]
    mov     w0, #1
    ret
2:  mov     w0, #0
    ret

gg_DoSaveGame:
    fenter
    adrl    x19, gg_savescratch
    ldr     x0, =SAVEGAMESIZE
    add     x0, x19, x0
    adrl    x1, savebuffer_limit
    str     x0, [x1]
    // header (§5.1)
    mov     x0, x19
    mov     w1, #0
    mov     x2, #50
    bl      memset
    adrl    x1, savedescription
    mov     x2, #0
1:  ldrb    w3, [x1, x2]
    cbz     w3, 2f
    strb    w3, [x19, x2]
    add     x2, x2, #1
    cmp     x2, #SAVESTRINGSIZE
    b.lo    1b
2:  add     x0, x19, #SAVESTRINGSIZE
    adrl    x1, .Lsave_version
    bl      strcpy
    ldrw    w1, gameskill
    strb    w1, [x19, #40]
    ldrw    w1, gameepisode
    strb    w1, [x19, #41]
    ldrw    w1, gamemap
    strb    w1, [x19, #42]
    adrl    x2, playeringame
    mov     x3, #0
3:  ldr     w1, [x2, x3, lsl #2]
    add     x4, x19, #43
    strb    w1, [x4, x3]
    add     x3, x3, #1
    cmp     x3, #MAXPLAYERS
    b.lo    3b
    ldrw    w1, leveltime
    lsr     w2, w1, #16
    strb    w2, [x19, #47]
    lsr     w2, w1, #8
    strb    w2, [x19, #48]
    strb    w1, [x19, #49]
    add     x0, x19, #50
    bl      P_ArchivePlayers
    bl      P_ArchiveWorld
    bl      P_ArchiveThinkers
    bl      P_ArchiveSpecials
    mov     w1, #0x1d
    strb    w1, [x0], #1
    sub     x20, x0, x19                    // length
    ldr     x1, =SAVEGAMESIZE
    cmp     x20, x1
    b.ls    4f
    adrl    x0, .Lpsg_overrun_g
    bl      I_Error
4:  ldrw    w21, savegameslot
    cmp     w21, #NUMSAVESLOTS
    b.lo    5f
    mov     w21, #0
5:  adrl    x0, gg_slots
    ldr     w1, =SAVEGAMESIZE
    umaddl  x0, w21, w1, x0
    mov     x1, x19
    mov     x2, x20
    bl      memcpy
    adrl    x0, gg_slotlen
    str     w20, [x0, w21, uxtw #2]
    adrl    x0, .Lmsg_saved
    mov     w1, w21
    mov     w2, w20
    bl      I_Printf
    strw    wzr, gameaction
    adrl    x0, savedescription
    strb    wzr, [x0]
    ldrw    w0, consoleplayer
    PLAYERP x1, w0
    adrl    x2, txt_game_saved
    str     x2, [x1, #PL_MESSAGE]
    bl      R_FillBackScreen
    fexit

gg_DoLoadGame:
    fenter
    strw    wzr, gameaction
    ldrw    w21, gg_loadslot
    cmp     w21, #NUMSAVESLOTS
    b.hs    1f
    adrl    x0, gg_slotlen
    ldr     w0, [x0, w21, uxtw #2]
    cbnz    w0, 2f
1:  adrl    x0, .Lmsg_noslot
    mov     w1, w21
    bl      I_Error
2:  adrl    x19, gg_slots
    ldr     w1, =SAVEGAMESIZE
    umaddl  x19, w21, w1, x19
    add     x0, x19, #SAVESTRINGSIZE
    adrl    x1, .Lsave_version
    bl      strcmp
    cbnz    w0, .Ldl_out                    // wrong version: nothing happens
    adrl    x0, .Lmsg_loaded
    mov     w1, w21
    bl      I_Printf
    ldrb    w0, [x19, #40]
    strw    w0, gameskill
    ldrb    w0, [x19, #41]
    strw    w0, gameepisode
    ldrb    w0, [x19, #42]
    strw    w0, gamemap
    adrl    x2, playeringame
    mov     x3, #0
3:  add     x4, x19, #43
    ldrb    w1, [x4, x3]
    str     w1, [x2, x3, lsl #2]
    add     x3, x3, #1
    cmp     x3, #MAXPLAYERS
    b.lo    3b
    ldrw    w0, gameskill
    ldrw    w1, gameepisode
    ldrw    w2, gamemap
    bl      G_InitNew
    ldrb    w0, [x19, #47]
    ldrb    w1, [x19, #48]
    ldrb    w2, [x19, #49]
    lsl     w0, w0, #16
    orr     w0, w0, w1, lsl #8
    orr     w0, w0, w2
    strw    w0, leveltime
    add     x0, x19, #50
    bl      P_UnArchivePlayers
    bl      P_UnArchiveWorld
    bl      P_UnArchiveThinkers
    bl      P_UnArchiveSpecials
    ldrb    w1, [x0]
    cmp     w1, #0x1d
    b.eq    4f
    adrl    x0, .Lmsg_badsave
    bl      I_Error
4:  ldrw    w0, setsizeneeded
    cbz     w0, 5f
    bl      R_ExecuteSetViewSize
5:  bl      R_FillBackScreen
.Ldl_out:
    fexit

// ================================================================ input (ch 01 §2.2 step 2-6)
func G_Responder
    fenter
    mov     x19, x0
    ldr     w20, [x19, #EV_TYPE]
    ldr     w21, [x19, #EV_DATA1]
    // F12: change the viewed player (§2.3)
    ldrw    w0, gamestate
    cmp     w0, #GS_LEVEL
    b.ne    2f
    cmp     w20, #ev_keydown
    b.ne    2f
    cmp     w21, #KEY_F12
    b.ne    2f
    ldrw    w0, singledemo
    cbnz    w0, 1f
    ldrw    w0, deathmatch
    cbnz    w0, 2f
1:  ldrw    w0, displayplayer
    ldrw    w2, consoleplayer
11: add     w0, w0, #1
    cmp     w0, #MAXPLAYERS
    csel    w0, wzr, w0, eq
    INGAME  w1, w0
    cbnz    w1, 12f
    cmp     w0, w2
    b.ne    11b
12: strw    w0, displayplayer
    b       .Lgr_true
    // title loop: any key or button opens the menu, everything else is dropped
2:  ldrw    w0, gameaction
    cbnz    w0, 3f
    ldrw    w0, singledemo
    cbnz    w0, 3f
    ldrw    w0, demoplayback
    cbnz    w0, 21f
    ldrw    w0, gamestate
    cmp     w0, #GS_DEMOSCREEN
    b.ne    3f
21: cmp     w20, #ev_keydown
    b.eq    22f
    cmp     w20, #ev_mouse
    b.eq    23f
    cmp     w20, #ev_joystick
    b.ne    .Lgr_false
23: cbz     w21, .Lgr_false
22: bl      M_StartControlPanel
    b       .Lgr_true
    // in a level: chat, cheats (status bar), automap
3:  ldrw    w0, gamestate
    cmp     w0, #GS_LEVEL
    b.ne    4f
    mov     x0, x19
    bl      HU_Responder
    cbnz    w0, .Lgr_true
    mov     x0, x19
    bl      ST_Responder
    cbnz    w0, .Lgr_true
    mov     x0, x19
    bl      AM_Responder
    cbnz    w0, .Lgr_true
4:  ldrw    w0, gamestate
    cmp     w0, #GS_FINALE
    b.ne    5f
    mov     x0, x19
    bl      F_Responder
    cbnz    w0, .Lgr_true
    // the player's controls
5:  cmp     w20, #ev_keydown
    b.ne    6f
    cmp     w21, #KEY_PAUSE
    b.ne    51f
    mov     w0, #1
    strw    w0, sendpause
    b       .Lgr_true
51: cmp     w21, #256
    b.hs    .Lgr_true
    adrl    x0, gamekeydown
    mov     w1, #1
    strb    w1, [x0, w21, uxtw]
    b       .Lgr_true
6:  cmp     w20, #ev_keyup
    b.ne    7f
    cmp     w21, #256
    b.hs    .Lgr_false
    adrl    x0, gamekeydown
    strb    wzr, [x0, w21, uxtw]
    b       .Lgr_false
7:  cmp     w20, #ev_mouse
    b.ne    8f
    strw    w21, mousebuttons
    ldrw    w2, mouseSensitivity
    add     w2, w2, #5
    mov     w3, #10
    ldr     w1, [x19, #EV_DATA2]
    mul     w1, w1, w2
    sdiv    w1, w1, w3
    strw    w1, mousex                      // replaces unused movement
    ldr     w1, [x19, #EV_DATA3]
    mul     w1, w1, w2
    sdiv    w1, w1, w3
    strw    w1, mousey
    b       .Lgr_true
8:  cmp     w20, #ev_joystick
    b.ne    .Lgr_false
    strw    w21, joybuttons
    ldr     w1, [x19, #EV_DATA2]
    strw    w1, joyxmove
    ldr     w1, [x19, #EV_DATA3]
    strw    w1, joyymove
.Lgr_true:
    mov     w0, #1
    fexit
.Lgr_false:
    mov     w0, #0
    fexit

// G_BuildTiccmd(x0 cmd) (§2.5)
func G_BuildTiccmd
    fenter
    mov     x19, x0
    str     xzr, [x19]                      // everything 0; check value 0 (never stored outside network play)
    adrl    x27, gamekeydown
    ldrw    w9, mousebuttons
    ldrw    w10, joybuttons
    // step 1: strafe, run
    ldrb    w20, [x27, #KEYD_STRAFE]
    ubfx    w1, w9, #MOUSEB_STRAFE, #1
    orr     w20, w20, w1
    ubfx    w1, w10, #JOYB_STRAFE, #1
    orr     w20, w20, w1
    ldrb    w21, [x27, #KEYD_SPEED]
    ubfx    w1, w10, #JOYB_SPEED, #1
    orr     w21, w21, w1
    mov     w22, #0                         // forward
    mov     w23, #0                         // side
    mov     w24, #0                         // turn
    // step 2: how long a turn is held
    ldrw    w11, joyxmove
    ldrb    w1, [x27, #KEYD_RIGHT]
    ldrb    w2, [x27, #KEYD_LEFT]
    orr     w1, w1, w2
    cmp     w11, #0
    cset    w2, ne
    orr     w1, w1, w2
    ldrw    w3, gg_turnheld
    add     w3, w3, #1
    cmp     w1, #0
    csel    w3, w3, wzr, ne
    strw    w3, gg_turnheld
    mov     w25, #320
    cmp     w3, #SLOWTURNTICS
    b.lt    1f
    mov     w25, #640
    cbz     w21, 1f
    mov     w25, #1280
1:  mov     w26, #25                        // forward speed
    mov     w28, #24                        // sideways speed
    cbz     w21, 2f
    mov     w26, #50
    mov     w28, #40
2:  // step 3: right and left
    ldrb    w1, [x27, #KEYD_RIGHT]
    ldrb    w2, [x27, #KEYD_LEFT]
    cbz     w20, 3f
    cbz     w1, 21f
    add     w23, w23, w28
21: cbz     w2, 22f
    sub     w23, w23, w28
22: cmp     w11, #0
    b.le    23f
    add     w23, w23, w28
23: b.ge    4f
    sub     w23, w23, w28
    b       4f
3:  cbz     w1, 31f
    sub     w24, w24, w25
31: cbz     w2, 32f
    add     w24, w24, w25
32: cmp     w11, #0
    b.le    33f
    sub     w24, w24, w25
33: b.ge    4f
    add     w24, w24, w25
4:  // step 4: forward and backward
    ldrb    w1, [x27, #KEYD_UP]
    cbz     w1, 41f
    add     w22, w22, w26
41: ldrb    w1, [x27, #KEYD_DOWN]
    cbz     w1, 42f
    sub     w22, w22, w26
42: ldrw    w1, joyymove
    cmp     w1, #0
    b.ge    43f
    add     w22, w22, w26
43: b.le    44f
    sub     w22, w22, w26
44: // step 5: strafe keys
    ldrb    w1, [x27, #KEYD_STRAFERIGHT]
    cbz     w1, 45f
    add     w23, w23, w28
45: ldrb    w1, [x27, #KEYD_STRAFELEFT]
    cbz     w1, 46f
    sub     w23, w23, w28
46: // step 6: chat letter
    bl      HU_dequeueChatChar
    strb    w0, [x19, #6]
    ldrw    w9, mousebuttons
    ldrw    w10, joybuttons
    mov     w25, #0                         // buttons
    // step 7: fire, use
    ldrb    w1, [x27, #KEYD_FIRE]
    ubfx    w2, w9, #MOUSEB_FIRE, #1
    orr     w1, w1, w2
    ubfx    w2, w10, #JOYB_FIRE, #1
    orr     w1, w1, w2
    cbz     w1, 5f
    orr     w25, w25, #BT_ATTACK
5:  ldrb    w1, [x27, #KEYD_USE]
    ubfx    w2, w10, #JOYB_USE, #1
    orr     w1, w1, w2
    cbz     w1, 6f
    orr     w25, w25, #BT_USE
    strw    wzr, gg_dclicks
6:  // step 8: weapon keys 1..8, lowest held
    mov     w1, #0
61: add     w2, w1, #'1'
    ldrb    w2, [x27, w2, uxtw]
    cbnz    w2, 62f
    add     w1, w1, #1
    cmp     w1, #8
    b.lo    61b
    b       7f
62: orr     w25, w25, #BT_CHANGE
    orr     w25, w25, w1, lsl #BT_WEAPONSHIFT
7:  // step 9: mouse forward button
    ubfx    w12, w9, #MOUSEB_FORWARD, #1
    cbz     w12, 71f
    add     w22, w22, w26
71: // step 10: double clicks (dclick_use = 1)
    ldrw    w1, gg_dclickstate
    ldrw    w3, gg_dclicktime
    cmp     w12, w1
    b.eq    73f
    cmp     w3, #1
    b.le    73f
    strw    w12, gg_dclickstate
    ldrw    w4, gg_dclicks
    add     w5, w4, #1
    cmp     w12, #0
    csel    w4, w5, w4, ne
    cmp     w4, #2
    b.ne    72f
    orr     w25, w25, #BT_USE
    strw    wzr, gg_dclicks
    b       74f
72: strw    w4, gg_dclicks
    strw    wzr, gg_dclicktime
    b       74f
73: add     w3, w3, #1
    strw    w3, gg_dclicktime
    cmp     w3, #20
    b.le    74f
    strw    wzr, gg_dclicks
    strw    wzr, gg_dclickstate
74: ubfx    w12, w9, #MOUSEB_STRAFE, #1
    ubfx    w2, w10, #JOYB_STRAFE, #1
    orr     w12, w12, w2
    ldrw    w1, gg_dclickstate2
    ldrw    w3, gg_dclicktime2
    cmp     w12, w1
    b.eq    76f
    cmp     w3, #1
    b.le    76f
    strw    w12, gg_dclickstate2
    ldrw    w4, gg_dclicks2
    add     w5, w4, #1
    cmp     w12, #0
    csel    w4, w5, w4, ne
    cmp     w4, #2
    b.ne    75f
    orr     w25, w25, #BT_USE
    strw    wzr, gg_dclicks2
    b       77f
75: strw    w4, gg_dclicks2
    strw    wzr, gg_dclicktime2
    b       77f
76: add     w3, w3, #1
    strw    w3, gg_dclicktime2
    cmp     w3, #20
    b.le    77f
    strw    wzr, gg_dclicks2
    strw    wzr, gg_dclickstate2
77: // step 11: mouse movement
    ldrw    w1, mousey
    add     w22, w22, w1
    ldrw    w1, mousex
    cbz     w20, 78f
    add     w23, w23, w1, lsl #1
    b       79f
78: sub     w24, w24, w1, lsl #3
79: strw    wzr, mousex
    strw    wzr, mousey
    // step 12: limits
    mov     w1, #MAXPLMOVE
    mov     w2, #-MAXPLMOVE
    cmp     w22, w1
    csel    w22, w1, w22, gt
    cmp     w22, w2
    csel    w22, w2, w22, lt
    cmp     w23, w1
    csel    w23, w1, w23, gt
    cmp     w23, w2
    csel    w23, w2, w23, lt
    strb    w22, [x19, #0]
    strb    w23, [x19, #1]
    // step 13: pause and save requests
    ldrw    w0, sendpause
    cbz     w0, 8f
    strw    wzr, sendpause
    mov     w25, #(BT_SPECIAL | BTS_PAUSE)
8:  ldrw    w0, sendsave
    cbz     w0, 81f
    strw    wzr, sendsave
    ldrw    w1, savegameslot
    lsl     w1, w1, #BTS_SAVESHIFT
    mov     w2, #(BT_SPECIAL | BTS_SAVEGAME)
    orr     w25, w2, w1
81: strb    w25, [x19, #7]
    // step 14: coarse turning while recording
    ldrw    w0, demorecording
    cbz     w0, 82f
    ldrw    w1, gg_turncarry
    add     w2, w24, w1
    sxth    w2, w2                          // desired (16 bits)
    add     w3, w2, #128
    and     w3, w3, #0xff00
    sxth    w3, w3
    sub     w1, w2, w3
    sxth    w1, w1
    strw    w1, gg_turncarry
    mov     w24, w3
82: strh    w24, [x19, #2]
    fexit

// ================================================================ data
.section .data.rel.ro, "aw"
.balign 8
.Lgt_jt:
    .quad 0, G_DoLoadLevel, gg_DoNewGame, gg_DoLoadGame, gg_DoSaveGame, gg_DoPlayDemo
    .quad gg_DoCompleted, gg_Victory, gg_DoWorldDone, gg_DoScreenShot
gg_playernames:
    .quad txt_chat_player_0, txt_chat_player_1, txt_chat_player_2, txt_chat_player_3

.section .rodata
.balign 4
// par times: pars[4][10] (episode 0 unused, map 0 unused), directly followed by cpars[32]
gg_pars:
    .word 0,0,0,0,0,0,0,0,0,0
    .word 0,30,75,120,90,165,180,180,30,165
    .word 0,90,90,90,120,90,360,240,30,170
    .word 0,90,45,90,150,90,90,165,30,135
    .word 30,90,120,120,90,150,120,120,270,90
    .word 210,150,150,150,210,150,420,150,210,150
    .word 240,150,180,150,150,300,330,420,300,180
    .word 120,30
.Lsave_version:     .asciz "version 109"
.Lname_map31:       .asciz "MAP31"
.Lmsg_dmspots:      .asciz "Only %i deathmatch spots, 4 required"
.Lmsg_nostart:      .asciz "No start for player %d"
.Lmsg_loadlevel1:   .asciz "G_DoLoadLevel E%dM%d\n"
.Lmsg_loadlevel2:   .asciz "G_DoLoadLevel MAP%02d\n"
.Lmsg_screenshot:   .asciz "screen shot\n"
.Lmsg_demostart:    .asciz "demo %s start\n"
.Lmsg_demoend:      .asciz "demo %s end\n"
.Lmsg_demoversion:  .asciz "Demo is from a different game version! (read %d, should be %d)"
.Lmsg_demorecorded: .asciz "Demo demo recorded\n"
.Lmsg_saved:        .asciz "game saved in slot %d (%d bytes)\n"
.Lmsg_loaded:       .asciz "loading game from slot %d\n"
.Lmsg_noslot:       .asciz "Savegame slot %d is empty"
.Lmsg_badsave:      .asciz "Bad savegame"
.Lpsg_overrun_g:    .asciz "Savegame buffer overrun"

.data
.balign 4
gg_skyname: .asciz "SKY1"
.balign 4
.global gamemode, gameversion, gamestate, gameaction, gameskill, gameepisode, gamemap
.global respawnmonsters, respawnparm, fastparm, nomonsters, netgame, deathmatch, timelimit
.global playeringame, players, consoleplayer, displayplayer, leveltime, gametic, paused, usergame
.global demoplayback, demorecording, singledemo, viewactive, totalkills, totalitems, totalsecret
.global wminfo, bodyqueslot, bodyque, levelstarttic, savegameslot, savedescription, gamekeydown
gamemode:        .word GAMEMODE_BUILD
gameversion:     .word GAMEVERSION_BUILD
gamestate:       .word GS_DEMOSCREEN
gameaction:      .word 0
gameskill:       .word 0
gameepisode:     .word 0
gamemap:         .word 0
respawnmonsters: .word 0
respawnparm:     .word 0
fastparm:        .word 0
nomonsters:      .word 0
netgame:         .word 0
deathmatch:      .word 0
timelimit:       .word 0
consoleplayer:   .word 0
displayplayer:   .word 0
leveltime:       .word 0
gametic:         .word 0
paused:          .word 0
usergame:        .word 0
demoplayback:    .word 0
demorecording:   .word 0
singledemo:      .word 0
viewactive:      .word 1
totalkills:      .word 0
totalitems:      .word 0
totalsecret:     .word 0
bodyqueslot:     .word 0
levelstarttic:   .word 0
savegameslot:    .word 0
gg_netdemo:      .word 0
gg_secretexit:   .word 0
gg_dskill:       .word 0
gg_depisode:     .word 0
gg_dmap:         .word 0
gg_loadslot:     .word 0
gg_turnheld:     .word 0
gg_dclicks:      .word 0
gg_dclicktime:   .word 0
gg_dclickstate:  .word 0
gg_dclicks2:     .word 0
gg_dclicktime2:  .word 0
gg_dclickstate2: .word 0
gg_turncarry:    .word 0
sendpause:       .word 0
sendsave:        .word 0
mousebuttons:    .word 0
joybuttons:      .word 0
mousex:          .word 0
mousey:          .word 0
joyxmove:        .word 0
joyymove:        .word 0
playeringame:    .word 1, 0, 0, 0
.balign 8
gg_defdemoname:  .quad 0
gg_demo_p:       .quad 0
gg_demoend:      .quad 0

.bss
.balign 16
players:         .skip MAXPLAYERS*PLAYER_SIZE
wminfo:          .skip WBSTARTSTRUCT_SIZE
.balign 8
bodyque:         .skip BODYQUESIZE*8
savedescription: .skip 32
gamekeydown:     .skip 256
gg_turbomsg:     .skip 64
gg_slotlen:      .skip NUMSAVESLOTS*4
.balign 16
gg_demobuf:      .skip DEMOBUFSIZE
gg_slots:        .skip NUMSAVESLOTS*SAVEGAMESIZE
gg_savescratch:  .skip 0x400000
