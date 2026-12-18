// p_tick.S - thinkers and the level part of a tic (agent B1, "Play 1").
// Chapter 04 §1 (order, turns, removed objects), chapter 01 §3.1 "The level".
.include "doom.inc"

// P_InitThinkers(): empty list
func P_InitThinkers
    adrl    x0, thinkercap
    str     x0, [x0, #TH_PREV]
    str     x0, [x0, #TH_NEXT]
    str     xzr, [x0, #TH_FUNC]
    ret

// P_AddThinker(x0): new one comes last in the order (04 §1.2)
func P_AddThinker
    adrl    x1, thinkercap
    ldr     x2, [x1, #TH_PREV]
    str     x0, [x2, #TH_NEXT]
    str     x1, [x0, #TH_NEXT]
    str     x2, [x0, #TH_PREV]
    str     x0, [x1, #TH_PREV]
    ret

// P_RemoveThinker(x0): marked; unlinked by the runner, memory kept (04 §1.3)
func P_RemoveThinker
    mov     x1, #-1
    str     x1, [x0, #TH_FUNC]
    ret

// P_RunThinkers(): every object and mover takes its turn in order of creation.
// The list is followed live, so things created during the run take their turn in this tic.
func P_RunThinkers
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    adrl    x20, thinkercap
    ldr     x19, [x20, #TH_NEXT]
1:  cmp     x19, x20
    b.eq    9f
    ldr     x1, [x19, #TH_FUNC]
    cmn     x1, #1
    b.ne    2f
    // removed: unlink (its own next pointer stays valid)
    ldp     x2, x3, [x19, #TH_PREV]     // prev, next
    str     x2, [x3, #TH_PREV]
    str     x3, [x2, #TH_NEXT]
    b       3f
2:  cbz     x1, 3f                      // no turn (paused mover)
    mov     x0, x19
    blr     x1
3:  ldr     x19, [x19, #TH_NEXT]
    b       1b
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// P_Ticker(): the level part of a tic (01 §3.1 "The level", 04 §1.1)
func P_Ticker
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    // 1. paused
    ldrw    w0, paused
    cbnz    w0, .Ltk_ret
    // 2. menu open: stands still unless network game, playback, or eye height raw 1
    ldrw    w0, menuactive
    cbz     w0, .Ltk_run
    ldrw    w0, netgame
    cbnz    w0, .Ltk_run
    ldrw    w0, demoplayback
    cbnz    w0, .Ltk_run
    ldrw    w0, consoleplayer
    adrl    x1, players
    mov     w2, #PLAYER_SIZE
    umaddl  x1, w0, w2, x1
    ldr     w0, [x1, #PL_VIEWZ]
    cmp     w0, #1
    b.ne    .Ltk_ret
.Ltk_run:
    // 3. players in number order
    mov     w19, #0
1:  adrl    x0, playeringame
    ldr     w0, [x0, w19, uxtw #2]
    cbz     w0, 2f
    adrl    x0, players
    mov     w2, #PLAYER_SIZE
    umaddl  x0, w19, w2, x0
    bl      P_PlayerThink
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    // 4. objects and movers
    bl      P_RunThinkers
    // 5. time limit, animations, scrolling, switches
    bl      P_UpdateSpecials
    // 6. items may come back
    bl      P_RespawnSpecials
    // 7. level clock
    adrp    x0, leveltime
    ldr     w1, [x0, :lo12:leveltime]
    add     w1, w1, #1
    str     w1, [x0, :lo12:leveltime]
.Ltk_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

.data
.balign 16
.global thinkercap
thinkercap:
    .quad thinkercap, thinkercap, 0
