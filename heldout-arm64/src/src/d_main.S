// d_main.S - program start, main loop and time keeping, event queue, picture order, title loop.
// Chapter 01 §1.1 (without command line), §2.1, §2.2, §3.5, §7; chapter 10 §0.4; chapter 09 §14.
.include "doom.inc"

.equ CMDRING, 16                 // local command ring (must match g_game.S)
.equ MAXEVENTS, 64

// ================================================================ D_DoomMain
func D_DoomMain
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    // initialise everything (as if started without options)
    bl      M_Init
    bl      R_Init
    bl      P_Init
    ldrw    w0, snd_SfxVolume
    ldrw    w1, snd_MusicVolume
    bl      S_Init
    bl      HU_Init
    bl      ST_Init
    ldrw    w0, screenblocks
    ldrw    w1, detailLevel
    bl      R_SetViewSize
    adrl    x0, .Ldm_playpal
    bl      W_CacheLumpName
    bl      I_SetPalette
    // §2.1: a Doom II file without MAP01 ignores all input
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    1f
    adrl    x0, .Ldm_map01
    bl      W_CheckNumForName
    lsr     w0, w0, #31
    strw    w0, dm_noinput
1:  adrl    x0, .Ldm_hello
    bl      I_Printf
    // §1.1 step 5: the title loop
    bl      D_StartTitle
    // §3.5: one group of tics runs first, nothing is drawn after it
    bl      dm_TryRunTics
.Ldm_loop:
    bl      dm_TryRunTics
    ldrw    w0, consoleplayer
    mov     w1, #PLAYER_SIZE
    adrl    x2, players
    umaddl  x2, w0, w1, x2
    ldr     x0, [x2, #PL_MO]
    bl      S_UpdateSounds
    ldrw    w0, nodrawers
    cbnz    w0, .Ldm_loop
    bl      D_Display
    b       .Ldm_loop

// ================================================================ events (§2.1)
// D_PostEvent(x0 ev): copy into the ring of 64; no overflow protection
func D_PostEvent
    ldrw    w1, dm_eventhead
    adrl    x2, dm_events
    add     x2, x2, x1, lsl #4
    ldp     x3, x4, [x0]
    stp     x3, x4, [x2]
    add     w1, w1, #1
    and     w1, w1, #(MAXEVENTS-1)
    strw    w1, dm_eventhead
    ret

// handle waiting reports: menu first, then the game (§2.2)
dm_ProcessEvents:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldrw    w0, dm_noinput
    cbz     w0, 1f
    ldrw    w0, dm_eventhead
    strw    w0, dm_eventtail
    b       3f
1:  ldrw    w0, dm_eventtail
    ldrw    w1, dm_eventhead
    cmp     w0, w1
    b.eq    3f
    adrl    x19, dm_events
    add     x19, x19, x0, lsl #4
    add     w0, w0, #1
    and     w0, w0, #(MAXEVENTS-1)
    strw    w0, dm_eventtail
    mov     x0, x19
    bl      M_Responder
    cbnz    w0, 1b
    mov     x0, x19
    bl      G_Responder
    b       1b
3:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ================================================================ time keeping (§3.5)
// for each new time step: reports, menu animation, one command (none if more than 2 wait)
dm_NetUpdate:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    bl      I_GetTime
    ldrw    w1, dm_lasttime
    strw    w0, dm_lasttime
    subs    w19, w0, w1
    b.le    9f
1:  bl      I_StartTic
    bl      dm_ProcessEvents
    bl      M_Ticker
    ldrw    w0, maketic
    ldrw    w1, gametic
    sub     w2, w0, w1
    cmp     w2, #2
    b.gt    9f
    and     w0, w0, #(CMDRING-1)
    adrl    x1, localcmds
    add     x0, x1, x0, lsl #3
    bl      G_BuildTiccmd
    ldrw    w0, maketic
    add     w0, w0, #1
    strw    w0, maketic
    subs    w19, w19, #1
    b.ne    1b
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// wait for at least one command, then run one tic for every waiting command
dm_TryRunTics:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    bl      dm_NetUpdate
1:  ldrw    w0, maketic
    ldrw    w1, gametic
    subs    w19, w0, w1
    b.gt    2f
    bl      I_Sleep
    bl      dm_NetUpdate
    b       1b
2:  bl      G_Ticker                        // §3.1 (increments the game clock)
    subs    w19, w19, #1
    b.ne    2b
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ================================================================ D_Display (ch 10 §0.4, ch 09 §14)
func D_Display
    fenter
    ldrw    w0, nodrawers
    cbnz    w0, .Ldd_out
    mov     w19, #0                         // redrawsbar
    // 1. changed view size or detail
    ldrw    w0, setsizeneeded
    cbz     w0, 1f
    bl      R_ExecuteSetViewSize
    mov     w0, #-1
    strw    w0, dm_oldgamestate
    mov     w0, #3
    strw    w0, dm_borderdrawcount
1:  // 2. melt if the kind of screen changed: keep the old picture
    mov     w20, #0
    ldrw    w0, gamestate
    ldrw    w1, wipegamestate
    cmp     w0, w1
    b.eq    2f
    mov     w20, #1
    bl      wipe_StartScreen
2:  // 3. border strips behind messages
    ldrw    w21, gamestate
    ldrw    w22, gametic
    cmp     w21, #GS_LEVEL
    b.ne    3f
    cbz     w22, 3f
    bl      HU_Erase
3:  // 4. the screen itself
    cmp     w21, #GS_LEVEL
    b.ne    .Ldd_notlevel
    cbz     w22, .Ldd_drawn
    ldrw    w0, automapactive
    cbz     w0, 4f
    bl      AM_Drawer
4:  cbnz    w20, 5f
    ldrw    w0, viewheight
    cmp     w0, #SCREENHEIGHT
    b.eq    6f
    ldrw    w0, dm_fullscreen
    cbz     w0, 6f
5:  mov     w19, #1
6:  ldrw    w0, dm_inhelpscreensstate
    cbz     w0, 7f
    ldrw    w0, inhelpscreens
    cbnz    w0, 7f
    mov     w19, #1
7:  ldrw    w0, viewheight
    cmp     w0, #SCREENHEIGHT
    cset    w0, eq
    strw    w0, dm_fullscreen
    mov     w1, w19
    bl      ST_Drawer
    b       .Ldd_drawn
.Ldd_notlevel:
    cmp     w21, #GS_INTERMISSION
    b.ne    8f
    bl      WI_Drawer
    b       .Ldd_drawn
8:  cmp     w21, #GS_FINALE
    b.ne    9f
    bl      F_Drawer
    b       .Ldd_drawn
9:  cmp     w21, #GS_DEMOSCREEN
    b.ne    .Ldd_drawn
    bl      D_PageDrawer
.Ldd_drawn:
    // the 3D view, then messages
    cmp     w21, #GS_LEVEL
    b.ne    11f
    cbz     w22, 11f
    ldrw    w0, automapactive
    cbnz    w0, 10f
    ldrw    w0, displayplayer
    mov     w1, #PLAYER_SIZE
    adrl    x2, players
    umaddl  x0, w0, w1, x2
    bl      R_RenderPlayerView
10: bl      HU_Drawer
11: // 5. palette 0 when the kind changed to something other than a level
    ldrw    w0, dm_oldgamestate
    cmp     w21, w0
    b.eq    12f
    cmp     w21, #GS_LEVEL
    b.eq    12f
    adrl    x0, .Ldm_playpal
    bl      W_CacheLumpName
    bl      I_SetPalette
12: // first picture of the level phase: border needed, back screen pattern
    cmp     w21, #GS_LEVEL
    b.ne    13f
    ldrw    w0, dm_oldgamestate
    cmp     w0, #GS_LEVEL
    b.eq    13f
    strw    wzr, dm_viewactivestate
    bl      R_FillBackScreen
13: // 6. view border
    cmp     w21, #GS_LEVEL
    b.ne    15f
    ldrw    w0, automapactive
    cbnz    w0, 15f
    ldrw    w0, scaledviewwidth
    cmp     w0, #SCREENWIDTH
    b.eq    15f
    ldrw    w0, menuactive
    ldrw    w1, dm_menuactivestate
    orr     w0, w0, w1
    ldrw    w1, dm_viewactivestate
    cmp     w1, #0
    cset    w1, eq
    orr     w0, w0, w1
    cbz     w0, 14f
    mov     w0, #3
    strw    w0, dm_borderdrawcount
14: ldrw    w0, dm_borderdrawcount
    cbz     w0, 15f
    sub     w0, w0, #1
    strw    w0, dm_borderdrawcount
    bl      R_DrawViewBorder
15: ldrw    w0, menuactive
    strw    w0, dm_menuactivestate
    ldrw    w0, viewactive
    strw    w0, dm_viewactivestate
    ldrw    w0, inhelpscreens
    strw    w0, dm_inhelpscreensstate
    strw    w21, dm_oldgamestate
    strw    w21, wipegamestate
    // 7. pause graphic
    ldrw    w0, paused
    cbz     w0, 17f
    mov     w23, #4
    ldrw    w0, automapactive
    cbnz    w0, 16f
    ldrw    w23, viewwindowy
    add     w23, w23, #4
16: adrl    x0, .Ldm_mpause
    bl      W_CacheLumpName
    mov     x3, x0
    ldrw    w0, scaledviewwidth
    sub     w0, w0, #68
    asr     w0, w0, #1
    ldrw    w1, viewwindowx
    add     w0, w0, w1
    mov     w1, w23
    mov     w2, #0
    bl      V_DrawPatch
17: // 8. menu on top
    bl      M_Drawer
    bl      dm_NetUpdate                    // new time steps are looked after once more
    cbnz    w20, .Ldd_wipe
    bl      I_FinishUpdate
    b       .Ldd_out
.Ldd_wipe:
    // melt: no tics, no input; steps per elapsed tic, menu over every refresh
    bl      wipe_EndScreen
    bl      I_GetTime
    sub     w21, w0, #1
18: bl      I_GetTime
    subs    w22, w0, w21
    b.gt    19f
    bl      I_Sleep
    b       18b
19: mov     w21, w0
    mov     w0, w22
    bl      wipe_ScreenWipe
    mov     w23, w0
    bl      M_Drawer
    bl      I_FinishUpdate
    cbz     w23, 18b
.Ldd_out:
    fexit

// ================================================================ title loop (§7)
func D_PageTicker
    ldrw    w0, dm_pagetic
    sub     w0, w0, #1
    strw    w0, dm_pagetic
    tbnz    w0, #31, D_AdvanceDemo
    ret

func D_PageDrawer
    stp     x29, x30, [sp, #-16]!
    adrl    x0, dm_pagename
    ldr     x0, [x0]
    bl      W_CacheLumpName
    mov     x3, x0
    mov     w0, #0
    mov     w1, #0
    mov     w2, #0
    bl      V_DrawPatch
    ldp     x29, x30, [sp], #16
    ret

// D_AdvanceDemo: the next step is taken at the start of the next tic
func D_AdvanceDemo
    mov     w0, #1
    strw    w0, advancedemo
    ret

func D_StartTitle
    strw    wzr, gameaction
    mov     w0, #-1
    strw    w0, dm_demosequence
    b       D_AdvanceDemo

func D_DoAdvanceDemo
    stp     x29, x30, [sp, #-16]!
    ldrw    w0, consoleplayer
    mov     w1, #PLAYER_SIZE
    adrl    x2, players
    umaddl  x2, w0, w1, x2
    mov     w1, #PST_LIVE
    str     w1, [x2, #PL_PLAYERSTATE]
    strw    wzr, advancedemo
    strw    wzr, usergame
    strw    wzr, paused
    strw    wzr, gameaction
    // 7 steps in Ultimate Doom and Final Doom first release, else 6 (§16.5.19)
    mov     w2, #6
    ldrw    w0, gameversion
    cmp     w0, #GV_ULTIMATE
    b.eq    1f
    cmp     w0, #GV_ULTIMATE+1
    b.ne    2f
1:  mov     w2, #7
2:  ldrw    w0, dm_demosequence
    add     w0, w0, #1
    udiv    w1, w0, w2
    msub    w0, w1, w2, w0
    strw    w0, dm_demosequence
    ldrw    w3, gamemode
    cmp     w0, #0
    b.eq    .Lda_title
    cmp     w0, #1
    b.eq    .Lda_demo1
    cmp     w0, #2
    b.eq    .Lda_credit
    cmp     w0, #3
    b.eq    .Lda_demo2
    cmp     w0, #4
    b.eq    .Lda_page5
    cmp     w0, #5
    b.eq    .Lda_demo3
    adrl    x0, .Ldm_demo4
    b       .Lda_demo
.Lda_demo1:
    adrl    x0, .Ldm_demo1
    b       .Lda_demo
.Lda_demo2:
    adrl    x0, .Ldm_demo2
    b       .Lda_demo
.Lda_demo3:
    adrl    x0, .Ldm_demo3
.Lda_demo:
    bl      G_DeferedPlayDemo
    b       .Lda_out
.Lda_title:
    mov     w0, #170
    mov     w1, #mus_intro
    cmp     w3, #GM_COMMERCIAL
    b.ne    3f
    mov     w0, #(TICRATE*11)
    mov     w1, #mus_dm2ttl
3:  adrl    x2, .Ldm_titlepic
    b       .Lda_pagemusic
.Lda_credit:
    mov     w0, #200
    adrl    x2, .Ldm_credit
    b       .Lda_page
.Lda_page5:
    cmp     w3, #GM_COMMERCIAL
    b.ne    4f
    mov     w0, #(TICRATE*11)
    mov     w1, #mus_dm2ttl
    adrl    x2, .Ldm_titlepic
    b       .Lda_pagemusic
4:  mov     w0, #200
    adrl    x2, .Ldm_credit
    ldrw    w4, gameversion
    cmp     w4, #GV_ULTIMATE
    b.ge    .Lda_page
    adrl    x2, .Ldm_help2
.Lda_page:
    strw    w0, dm_pagetic
    adrl    x0, dm_pagename
    str     x2, [x0]
    mov     w0, #GS_DEMOSCREEN
    strw    w0, gamestate
    b       .Lda_out
.Lda_pagemusic:
    strw    w0, dm_pagetic
    adrl    x0, dm_pagename
    str     x2, [x0]
    mov     w0, #GS_DEMOSCREEN
    strw    w0, gamestate
    mov     w0, w1
    bl      S_StartMusic
.Lda_out:
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ data
.section .rodata
.Ldm_playpal:  .asciz "PLAYPAL"
.Ldm_map01:    .asciz "MAP01"
.Ldm_mpause:   .asciz "M_PAUSE"
.Ldm_titlepic: .asciz "TITLEPIC"
.Ldm_credit:   .asciz "CREDIT"
.Ldm_help2:    .asciz "HELP2"
.Ldm_demo1:    .asciz "DEMO1"
.Ldm_demo2:    .asciz "DEMO2"
.Ldm_demo3:    .asciz "DEMO3"
.Ldm_demo4:    .asciz "DEMO4"
.Ldm_hello:    .asciz "D_DoomMain: init done, title loop\n"

.data
.balign 4
.global wipegamestate, nodrawers, advancedemo, maketic, localcmds
wipegamestate:        .word GS_DEMOSCREEN
nodrawers:            .word 0
advancedemo:          .word 0
maketic:              .word 0
dm_noinput:           .word 0
dm_eventhead:         .word 0
dm_eventtail:         .word 0
dm_lasttime:          .word 0
dm_demosequence:      .word 0
dm_pagetic:           .word 0
dm_oldgamestate:      .word -1
dm_borderdrawcount:   .word 0
dm_viewactivestate:   .word 0
dm_menuactivestate:   .word 0
dm_inhelpscreensstate: .word 0
dm_fullscreen:        .word 0
.balign 8
dm_pagename:          .quad .Ldm_titlepic

.bss
.balign 16
localcmds:            .skip CMDRING*8
dm_events:            .skip MAXEVENTS*EV_SIZE
