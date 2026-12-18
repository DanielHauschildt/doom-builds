// wi_stuff.S - intermission (chapter 10 §5)
.include "doom.inc"

.equ WI_STATCOUNT, 0
.equ WI_SHOWNEXTLOC, 1
.equ WI_NOSTATE, 2
.equ ANIM_ALWAYS, 0
.equ ANIM_LEVEL, 2
// animation table entry (module-private)
.equ AN_TYPE, 0
.equ AN_PERIOD, 4
.equ AN_NANIMS, 8
.equ AN_X, 12
.equ AN_Y, 16
.equ AN_DATA1, 20        // ANIM_LEVEL: the next map (counted from 0) for which it appears
.equ AN_PICS, 24         // animation whose pictures are used
.equ AN_SIZE, 32
// counters: 4 arrays of 4 players
.equ CNT_KILLS, 0
.equ CNT_ITEMS, 16
.equ CNT_SECRET, 32
.equ CNT_FRAGS, 48

// x9 = wbs pointer
.macro WBS reg
    adrp    \reg, wi_wbs
    ldr     \reg, [\reg, :lo12:wi_wbs]
.endm

// ================================================================ small helpers

// wi_P(x0 name) -> x0 patch
wi_P:
    b       W_CacheLumpName

// wi_draw(w0 x, w1 y, x2 patch)
wi_draw:
    mov     x3, x2
    mov     w2, #0
    b       V_DrawPatch

// wi_drawnamed(w0 x, w1 y, x2 name)
wi_drawnamed:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     w20, w1
    mov     x0, x2
    bl      W_CacheLumpName
    mov     x2, x0
    mov     w0, w19
    mov     w1, w20
    bl      wi_draw
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// wi_fmtP(x0 fmt, w1 a, w2 b, w3 c) -> x0 patch of the formatted name
wi_fmtP:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w4, w3
    mov     w3, w2
    mov     w2, w1
    mov     x1, x0
    adrl    x0, wi_namebuf
    bl      M_Sprintf
    adrl    x0, wi_namebuf
    bl      W_CacheLumpName
    ldp     x29, x30, [sp], #16
    ret

// wi_center(w0 width) -> w0 = (320 - width) / 2, cut toward zero
wi_center:
    mov     w1, #SCREENWIDTH
    sub     w0, w1, w0
    mov     w1, #2
    sdiv    w0, w0, w1
    ret

// wi_drawcentered(w0 y, x1 patch) : centered at y
wi_drawcentered:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     x20, x1
    ldrsh   w0, [x1]
    bl      wi_center
    mov     w1, w19
    mov     x2, x20
    bl      wi_draw
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// wi_sound(w0 sfx)
wi_sound:
    mov     w1, w0
    mov     x0, #0
    b       S_StartSound

// wi_plr(w0 player) -> x0 = &wbs->plyr[player]
wi_plr:
    WBS     x1
    add     x1, x1, #WB_PLYR
    mov     w2, #WBP_SIZE
    umaddl  x0, w0, w2, x1
    ret

// wi_ingame(w0 player) -> w0
wi_ingame:
    adrl    x1, playeringame
    ldr     w0, [x1, w0, uxtw #2]
    ret

// wi_goal(w0 player, w1 k: 0 kills, 1 items, 2 secrets) -> w0 = value * 100 / total
wi_goal:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w5, w1
    bl      wi_plr
    add     x0, x0, w5, uxtw #2
    ldr     w0, [x0, #WBP_SKILLS]
    mov     w2, #100
    mul     w0, w0, w2
    WBS     x1
    add     x1, x1, w5, uxtw #2
    ldr     w1, [x1, #WB_MAXKILLS]
    sdiv    w0, w0, w1
    ldp     x29, x30, [sp], #16
    ret

// wi_fragSum(w0 player) -> w0 (frags on the others in the game minus those on the own self)
wi_fragSum:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     w19, w0
    bl      wi_plr
    add     x20, x0, #WBP_FRAGS
    mov     w21, #0                 // sum
    mov     w22, #0
1:  cmp     w22, w19
    b.eq    2f
    mov     w0, w22
    bl      wi_ingame
    cbz     w0, 2f
    ldr     w0, [x20, w22, uxtw #2]
    add     w21, w21, w0
2:  add     w22, w22, #1
    cmp     w22, #MAXPLAYERS
    b.lt    1b
    ldr     w0, [x20, w19, uxtw #2]
    sub     w0, w21, w0
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ================================================================ numbers (§5.3)

// wi_drawNum(w0 x, w1 y, w2 n, w3 digits or -1) -> w0 x of the leftmost thing drawn
wi_drawNum:
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    adrl    x0, wi_num
    ldr     x0, [x0]
    ldrsh   w23, [x0]               // digit width
    tbz     w22, #31, 2f
    mov     w22, #1
    cbz     w21, 2f
    mov     w22, #0
    mov     w0, w21
    mov     w1, #10
1:  cbz     w0, 2f
    sdiv    w0, w0, w1
    add     w22, w22, #1
    b       1b
2:  lsr     w24, w21, #31           // negative?
    cbz     w24, 3f
    neg     w21, w21
3:  mov     w0, #1994
    cmp     w21, w0
    b.ne    4f
    mov     w0, #0
    b       9f
4:  cbz     w22, 5f
    sub     w22, w22, #1
    sub     w19, w19, w23
    mov     w1, #10
    udiv    w2, w21, w1
    msub    w3, w2, w1, w21         // digit
    mov     w21, w2
    adrl    x0, wi_num
    ldr     x2, [x0, w3, uxtw #3]
    mov     w0, w19
    mov     w1, w20
    bl      wi_draw
    b       4b
5:  cbz     w24, 6f
    adrl    x0, .Ls_wiminus         // left out if the game file has none
    bl      W_CheckNumForName
    tbnz    w0, #31, 6f
    bl      W_CacheLumpNum
    mov     x2, x0
    sub     w19, w19, #8
    mov     w0, w19
    mov     w1, w20
    bl      wi_draw
6:  mov     w0, w19
9:  fexit

// wi_drawPercent(w0 x, w1 y, w2 p)
wi_drawPercent:
    tbnz    w2, #31, 1f
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     w20, w1
    str     w2, [sp, #32]
    adrl    x2, .Ls_wipcnt
    bl      wi_drawnamed
    mov     w0, w19
    mov     w1, w20
    ldr     w2, [sp, #32]
    mov     w3, #-1
    bl      wi_drawNum
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #48
1:  ret

// wi_drawTime(w0 x, w1 y, w2 t)
wi_drawTime:
    tbnz    w2, #31, 1f
    b       2f
1:  ret
2:  fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w0, #3599
    cmp     w21, w0
    b.gt    .Ltm_sucks
    adrl    x0, .Ls_wicolon
    bl      wi_P
    mov     x23, x0                 // colon
    mov     w22, #1                 // div
.Ltm_loop:
    udiv    w0, w21, w22
    mov     w1, #60
    udiv    w2, w0, w1
    msub    w2, w2, w1, w0          // (t / div) % 60
    mov     w0, w19
    mov     w1, w20
    mov     w3, #2
    bl      wi_drawNum
    ldrsh   w1, [x23]
    sub     w19, w0, w1
    mov     w1, #60
    mul     w22, w22, w1
    udiv    w24, w21, w22
    cmp     w22, #60
    b.eq    1f
    cbz     w24, 2f
1:  mov     w0, w19
    mov     w1, w20
    mov     x2, x23
    bl      wi_draw
2:  cbnz    w24, .Ltm_loop
    fexit
.Ltm_sucks:
    adrl    x0, .Ls_wisucks
    bl      wi_P
    mov     x2, x0
    ldrsh   w0, [x0]
    sub     w0, w19, w0
    mov     w1, w20
    bl      wi_draw
    fexit

// ================================================================ titles (§5.3)

// wi_lname(w0 map counted from 0) -> x0 patch of the map's name
wi_lname:
    mov     w1, w0
    ldrw    w2, gamemode
    cmp     w2, #GM_COMMERCIAL
    b.ne    1f
    adrl    x0, .Ls_cwilv
    b       wi_fmtP
1:  mov     w2, w1
    WBS     x1
    ldr     w1, [x1, #WB_EPSD]
    adrl    x0, .Ls_wilv
    b       wi_fmtP

// "finished"
wi_drawLF:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    WBS     x0
    ldr     w19, [x0, #WB_LAST]
    ldrw    w1, gamemode
    cmp     w1, #GM_COMMERCIAL
    b.ne    1f
    cmp     w19, #32
    b.lt    1f
    b.gt    .Llf_err
    mov     w20, #2                 // MAP33: only "finished" at y 2
    b       2f
1:  mov     w0, w19
    bl      wi_lname
    mov     x19, x0
    mov     w0, #2
    mov     x1, x19
    bl      wi_drawcentered
    ldrsh   w0, [x19, #2]
    add     w0, w0, w0, lsl #2
    mov     w1, #4
    sdiv    w0, w0, w1
    add     w20, w0, #2
2:  adrl    x0, .Ls_wif
    bl      wi_P
    mov     x1, x0
    mov     w0, w20
    bl      wi_drawcentered
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret
.Llf_err:
    adrl    x0, .Ls_lferr
    add     w1, w19, #1
    bl      I_Error

// "entering"
wi_drawEL:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    adrl    x0, .Ls_wienter
    bl      wi_P
    mov     x1, x0
    mov     w0, #2
    bl      wi_drawcentered
    WBS     x0
    ldr     w0, [x0, #WB_NEXT]
    bl      wi_lname
    mov     x19, x0
    ldrsh   w0, [x19, #2]
    add     w0, w0, w0, lsl #2
    mov     w1, #4
    sdiv    w0, w0, w1
    add     w0, w0, #2
    mov     x1, x19
    bl      wi_drawcentered
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ================================================================ background and animations (§5.3, §5.7)

wi_animsOn:                         // -> w0 1 if the episode has animations
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    1f
    WBS     x1
    ldr     w1, [x1, #WB_EPSD]
    cmp     w1, #2
    b.gt    1f
    mov     w0, #1
    ret
1:  mov     w0, #0
    ret

// wi_animtab() -> x0 table, w1 count  (for the current episode)
wi_animtab:
    WBS     x1
    ldr     w2, [x1, #WB_EPSD]
    adrl    x3, wi_animtabs
    ldr     x0, [x3, w2, uxtw #3]
    adrl    x3, wi_numanims
    ldr     w1, [x3, w2, uxtw #2]
    ret

wi_slamBackground:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    1f
    WBS     x1
    ldr     w1, [x1, #WB_EPSD]
    cmp     w1, #2
    b.gt    1f
    adrl    x0, .Ls_wimap
    bl      wi_fmtP
    b       2f
1:  adrl    x0, .Ls_interpic
    bl      wi_P
2:  mov     x2, x0
    mov     w0, #0
    mov     w1, #0
    bl      wi_draw
    ldp     x29, x30, [sp], #16
    ret

wi_initAnimatedBack:
    fenter
    bl      wi_animsOn
    cbz     w0, 9f
    bl      wi_animtab
    mov     x19, x0
    mov     w20, w1
    mov     w21, #0
    adrl    x22, wi_anim_ctr
    adrl    x23, wi_anim_next
1:  cmp     w21, w20
    b.ge    9f
    mov     w0, #-1
    str     w0, [x22, w21, uxtw #2]
    ldr     w0, [x19, #AN_TYPE]
    ldrw    w24, wi_bcnt
    add     w24, w24, #1
    cmp     w0, #ANIM_ALWAYS
    b.ne    2f
    bl      M_Random                // display draw
    ldr     w1, [x19, #AN_PERIOD]
    udiv    w2, w0, w1
    msub    w0, w2, w1, w0
    add     w24, w24, w0
2:  str     w24, [x23, w21, uxtw #2]
    add     x19, x19, #AN_SIZE
    add     w21, w21, #1
    b       1b
9:  fexit

wi_updateAnimatedBack:
    fenter
    bl      wi_animsOn
    cbz     w0, 9f
    bl      wi_animtab
    mov     x19, x0
    mov     w20, w1
    mov     w21, #0
    adrl    x22, wi_anim_ctr
    adrl    x23, wi_anim_next
    ldrw    w24, wi_bcnt
1:  cmp     w21, w20
    b.ge    9f
    ldr     w0, [x23, w21, uxtw #2]
    cmp     w0, w24
    b.ne    8f
    ldr     w0, [x19, #AN_TYPE]
    ldr     w1, [x22, w21, uxtw #2]  // ctr
    ldr     w2, [x19, #AN_NANIMS]
    ldr     w3, [x19, #AN_PERIOD]
    cmp     w0, #ANIM_ALWAYS
    b.ne    2f
    add     w1, w1, #1
    cmp     w1, w2
    csel    w1, wzr, w1, ge
    b       3f
2:  // ANIM_LEVEL: not animation 7 during the statistics; only for its next map
    ldrw    w4, wi_state
    cmp     w4, #WI_STATCOUNT
    b.ne    4f
    cmp     w21, #7
    b.eq    8f
4:  WBS     x4
    ldr     w4, [x4, #WB_NEXT]
    ldr     w5, [x19, #AN_DATA1]
    cmp     w4, w5
    b.ne    8f
    add     w1, w1, #1
    cmp     w1, w2
    b.ne    3f
    sub     w1, w1, #1
3:  str     w1, [x22, w21, uxtw #2]
    add     w3, w24, w3
    str     w3, [x23, w21, uxtw #2]
8:  add     x19, x19, #AN_SIZE
    add     w21, w21, #1
    b       1b
9:  fexit

wi_drawAnimatedBack:
    fenter
    bl      wi_animsOn
    cbz     w0, 9f
    bl      wi_animtab
    mov     x19, x0
    mov     w20, w1
    mov     w21, #0
    adrl    x22, wi_anim_ctr
1:  cmp     w21, w20
    b.ge    9f
    ldr     w3, [x22, w21, uxtw #2]
    tbnz    w3, #31, 2f
    WBS     x0
    ldr     w1, [x0, #WB_EPSD]
    ldr     w2, [x19, #AN_PICS]
    adrl    x0, .Ls_wia
    bl      wi_fmtP
    mov     x2, x0
    ldr     w0, [x19, #AN_X]
    ldr     w1, [x19, #AN_Y]
    bl      wi_draw
2:  add     x19, x19, #AN_SIZE
    add     w21, w21, #1
    b       1b
9:  fexit

// ================================================================ map of the episode (§5.7)

// wi_drawOnLnode(w0 n, x1 first patch, x2 second patch): the first that fits completely
wi_drawOnLnode:
    fenter
    WBS     x3
    ldr     w3, [x3, #WB_EPSD]
    mov     w4, #9
    madd    w3, w3, w4, w0
    adrl    x4, wi_lnodes
    add     x4, x4, w3, uxtw #3
    ldr     w19, [x4]               // x
    ldr     w20, [x4, #4]           // y
    mov     x21, x1
    mov     x22, x2
    mov     w23, #0
1:  ldrsh   w0, [x21, #4]
    sub     w0, w19, w0             // left
    ldrsh   w1, [x21, #6]
    sub     w1, w20, w1             // top
    ldrsh   w2, [x21]
    add     w2, w0, w2              // right
    ldrsh   w3, [x21, #2]
    add     w3, w1, w3              // bottom
    tbnz    w0, #31, 2f
    tbnz    w1, #31, 2f
    cmp     w2, #SCREENWIDTH
    b.ge    2f
    cmp     w3, #SCREENHEIGHT
    b.ge    2f
    mov     w0, w19
    mov     w1, w20
    mov     x2, x21
    bl      wi_draw
    b       9f
2:  add     w23, w23, #1
    mov     x21, x22
    cmp     w23, #2
    b.lt    1b
9:  fexit

// map and end phase picture
wi_drawShowNextLoc:
    fenter
    bl      wi_slamBackground
    bl      wi_drawAnimatedBack
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    .Lsn_el
    WBS     x19
    ldr     w0, [x19, #WB_EPSD]
    cmp     w0, #2
    b.gt    .Lsn_elonly
    ldr     w20, [x19, #WB_LAST]
    cmp     w20, #8
    b.ne    1f
    ldr     w20, [x19, #WB_NEXT]
    sub     w20, w20, #1
1:  adrl    x0, .Ls_wisplat
    bl      wi_P
    mov     x22, x0
    mov     w21, #0
2:  cmp     w21, w20
    b.gt    3f
    mov     w0, w21
    mov     x1, x22
    mov     x2, x22
    bl      wi_drawOnLnode
    add     w21, w21, #1
    b       2b
3:  ldr     w0, [x19, #WB_DIDSECRET]
    cbz     w0, 4f
    mov     w0, #8
    mov     x1, x22
    mov     x2, x22
    bl      wi_drawOnLnode
4:  ldrw    w0, wi_snl_pointeron
    cbz     w0, .Lsn_el
    adrl    x0, .Ls_wiurh0
    bl      wi_P
    mov     x20, x0
    adrl    x0, .Ls_wiurh1
    bl      wi_P
    mov     x2, x0
    mov     x1, x20
    ldr     w0, [x19, #WB_NEXT]
    bl      wi_drawOnLnode
.Lsn_el:
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    .Lsn_elonly
    WBS     x0
    ldr     w0, [x0, #WB_NEXT]
    cmp     w0, #30
    b.eq    9f
.Lsn_elonly:
    bl      wi_drawEL
9:  fexit

wi_drawNoState:
    mov     w0, #1
    strw    w0, wi_snl_pointeron
    b       wi_drawShowNextLoc

// ================================================================ phase changes (§5.1, §5.2)

wi_initNoState:
    mov     w0, #WI_NOSTATE
    strw    w0, wi_state
    strw    wzr, wi_accel
    mov     w0, #10
    strw    w0, wi_cnt
    ret

wi_initShowNextLoc:
    mov     w0, #WI_SHOWNEXTLOC
    strw    w0, wi_state
    strw    wzr, wi_accel
    mov     w0, #140
    strw    w0, wi_cnt
    b       wi_initAnimatedBack

// after the wait
wi_nextPhase:
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    wi_initNoState
    b       wi_initShowNextLoc

wi_updateShowNextLoc:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      wi_updateAnimatedBack
    ldrw    w0, wi_cnt
    sub     w0, w0, #1
    strw    w0, wi_cnt
    cbz     w0, 1f
    ldrw    w1, wi_accel
    cbnz    w1, 1f
    and     w0, w0, #31
    cmp     w0, #20
    cset    w0, lt
    strw    w0, wi_snl_pointeron
    b       2f
1:  bl      wi_initNoState
2:  ldp     x29, x30, [sp], #16
    ret

wi_updateNoState:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      wi_updateAnimatedBack
    ldrw    w0, wi_cnt
    sub     w0, w0, #1
    strw    w0, wi_cnt
    cbnz    w0, 1f
    bl      G_WorldDone
1:  ldp     x29, x30, [sp], #16
    ret

// pause step shared by all tables: odd state counts down 35 tics
wi_pauseStep:
    ldrw    w0, wi_cnt_pause
    sub     w0, w0, #1
    cbnz    w0, 1f
    ldrw    w1, wi_sp_state
    add     w1, w1, #1
    strw    w1, wi_sp_state
    mov     w0, #TICRATE
1:  strw    w0, wi_cnt_pause
    ret

// pistol if the intermission clock is divisible by 4
wi_pistol:
    ldrw    w0, wi_bcnt
    tst     w0, #3
    b.ne    1f
    mov     w0, #sfx_pistol
    b       wi_sound
1:  ret

// ================================================================ single player (§5.4)

wi_initStats:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #WI_STATCOUNT
    strw    w0, wi_state
    strw    wzr, wi_accel
    mov     w0, #1
    strw    w0, wi_sp_state
    mov     w0, #-1
    adrl    x1, wi_counts
    str     w0, [x1, #CNT_KILLS]
    str     w0, [x1, #CNT_ITEMS]
    str     w0, [x1, #CNT_SECRET]
    strw    w0, wi_cnt_time
    strw    w0, wi_cnt_par
    mov     w0, #TICRATE
    strw    w0, wi_cnt_pause
    bl      wi_initAnimatedBack
    ldp     x29, x30, [sp], #16
    ret

wi_updateStats:
    fenter
    bl      wi_updateAnimatedBack
    ldrw    w19, wi_me
    adrl    x20, wi_counts
    ldrw    w0, wi_accel
    cbz     w0, 1f
    ldrw    w1, wi_sp_state
    cmp     w1, #10
    b.eq    1f
    // hurrying: all values become their goals
    strw    wzr, wi_accel
    mov     w21, #0
0:  mov     w0, w19
    mov     w1, w21
    bl      wi_goal
    lsl     w1, w21, #4
    str     w0, [x20, w1, uxtw]
    add     w21, w21, #1
    cmp     w21, #3
    b.lt    0b
    mov     w0, w19
    bl      wi_plr
    ldr     w0, [x0, #WBP_STIME]
    mov     w1, #TICRATE
    sdiv    w0, w0, w1
    strw    w0, wi_cnt_time
    WBS     x0
    ldr     w0, [x0, #WB_PARTIME]
    sdiv    w0, w0, w1
    strw    w0, wi_cnt_par
    mov     w0, #sfx_barexp
    bl      wi_sound
    mov     w0, #10
    strw    w0, wi_sp_state
1:  ldrw    w21, wi_sp_state
    cmp     w21, #8
    b.eq    .Lus_time
    b.gt    .Lus_wait
    tbnz    w21, #0, .Lus_pause
    cbz     w21, 9f
    // 2, 4, 6: percentages
    lsr     w21, w21, #1
    sub     w21, w21, #1            // k
    lsl     w22, w21, #4
    ldr     w0, [x20, w22, uxtw]
    add     w0, w0, #2
    str     w0, [x20, w22, uxtw]
    bl      wi_pistol
    mov     w0, w19
    mov     w1, w21
    bl      wi_goal
    ldr     w1, [x20, w22, uxtw]
    cmp     w1, w0
    b.lt    9f
    str     w0, [x20, w22, uxtw]
    mov     w0, #sfx_barexp
    bl      wi_sound
    ldrw    w0, wi_sp_state
    add     w0, w0, #1
    strw    w0, wi_sp_state
    b       9f
.Lus_time:
    bl      wi_pistol
    mov     w0, w19
    bl      wi_plr
    ldr     w0, [x0, #WBP_STIME]
    mov     w1, #TICRATE
    sdiv    w21, w0, w1             // time goal
    ldrw    w0, wi_cnt_time
    add     w0, w0, #3
    cmp     w0, w21
    csel    w0, w21, w0, ge
    strw    w0, wi_cnt_time
    WBS     x0
    ldr     w0, [x0, #WB_PARTIME]
    sdiv    w22, w0, w1             // par goal
    ldrw    w0, wi_cnt_par
    add     w0, w0, #3
    cmp     w0, w22
    b.lt    2f
    mov     w0, w22
    strw    w0, wi_cnt_par
    ldrw    w1, wi_cnt_time
    cmp     w1, w21
    b.lt    9f
    mov     w0, #sfx_barexp
    bl      wi_sound
    ldrw    w0, wi_sp_state
    add     w0, w0, #1
    strw    w0, wi_sp_state
    b       9f
2:  strw    w0, wi_cnt_par
    b       9f
.Lus_wait:
    cmp     w21, #10
    b.ne    .Lus_pause
    ldrw    w0, wi_accel
    cbz     w0, 9f
    mov     w0, #sfx_sgcock
    bl      wi_sound
    bl      wi_nextPhase
    b       9f
.Lus_pause:
    tbz     w21, #0, 9f
    bl      wi_pauseStep
9:  fexit

wi_drawStats:
    fenter
    adrl    x0, wi_num
    ldr     x0, [x0]
    ldrsh   w0, [x0, #2]
    add     w0, w0, w0, lsl #1
    mov     w1, #2
    sdiv    w19, w0, w1             // lh
    bl      wi_slamBackground
    bl      wi_drawAnimatedBack
    bl      wi_drawLF
    adrl    x20, wi_counts
    mov     w0, #50
    mov     w1, #50
    adrl    x2, .Ls_wiostk
    bl      wi_drawnamed
    mov     w0, #270
    mov     w1, #50
    ldr     w2, [x20, #CNT_KILLS]
    bl      wi_drawPercent
    add     w21, w19, #50
    mov     w0, #50
    mov     w1, w21
    adrl    x2, .Ls_wiosti
    bl      wi_drawnamed
    mov     w0, #270
    mov     w1, w21
    ldr     w2, [x20, #CNT_ITEMS]
    bl      wi_drawPercent
    add     w21, w21, w19
    mov     w0, #50
    mov     w1, w21
    adrl    x2, .Ls_wiscrt2
    bl      wi_drawnamed
    mov     w0, #270
    mov     w1, w21
    ldr     w2, [x20, #CNT_SECRET]
    bl      wi_drawPercent
    mov     w0, #16
    mov     w1, #168
    adrl    x2, .Ls_witime
    bl      wi_drawnamed
    mov     w0, #144
    mov     w1, #168
    ldrw    w2, wi_cnt_time
    bl      wi_drawTime
    WBS     x0
    ldr     w0, [x0, #WB_EPSD]
    cmp     w0, #3
    b.ge    9f
    mov     w0, #176
    mov     w1, #168
    adrl    x2, .Ls_wipar
    bl      wi_drawnamed
    mov     w0, #304
    mov     w1, #168
    ldrw    w2, wi_cnt_par
    bl      wi_drawTime
9:  fexit

// ================================================================ cooperative (§5.5)

wi_initNetgameStats:
    fenter
    mov     w0, #WI_STATCOUNT
    strw    w0, wi_state
    strw    wzr, wi_accel
    mov     w0, #1
    strw    w0, wi_sp_state
    mov     w0, #TICRATE
    strw    w0, wi_cnt_pause
    adrl    x20, wi_counts
    ldrw    w21, wi_dofrags         // kept from the last cooperative intermission
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 2f
    add     x1, x20, w19, uxtw #2
    str     wzr, [x1, #CNT_KILLS]
    str     wzr, [x1, #CNT_ITEMS]
    str     wzr, [x1, #CNT_SECRET]
    str     wzr, [x1, #CNT_FRAGS]
    mov     w0, w19
    bl      wi_fragSum
    add     w21, w21, w0
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    cmp     w21, #0
    cset    w21, ne
    strw    w21, wi_dofrags
    bl      wi_initAnimatedBack
    fexit

wi_updateNetgameStats:
    fenter
    bl      wi_updateAnimatedBack
    adrl    x20, wi_counts
    ldrw    w0, wi_accel
    cbz     w0, .Lun_steps
    ldrw    w1, wi_sp_state
    cmp     w1, #10
    b.eq    .Lun_steps
    strw    wzr, wi_accel
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 3f
    mov     w21, #0
2:  mov     w0, w19
    mov     w1, w21
    bl      wi_goal
    add     x1, x20, w19, uxtw #2
    lsl     w2, w21, #4
    str     w0, [x1, w2, uxtw]
    add     w21, w21, #1
    cmp     w21, #3
    b.lt    2b
    ldrw    w0, wi_dofrags
    cbz     w0, 3f
    mov     w0, w19
    bl      wi_fragSum
    add     x1, x20, w19, uxtw #2
    str     w0, [x1, #CNT_FRAGS]
3:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    mov     w0, #sfx_barexp
    bl      wi_sound
    mov     w0, #10
    strw    w0, wi_sp_state
.Lun_steps:
    ldrw    w23, wi_sp_state
    cmp     w23, #8
    b.eq    .Lun_frags
    b.gt    .Lun_wait
    tbnz    w23, #0, .Lun_pause
    cbz     w23, 9f
    // 2, 4, 6: percentages of all players
    lsr     w21, w23, #1
    sub     w21, w21, #1            // k
    bl      wi_pistol
    mov     w22, #0                 // still ticking
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 2f
    add     x24, x20, w19, uxtw #2
    add     x24, x24, w21, uxtw #4
    ldr     w0, [x24]
    add     w0, w0, #2
    str     w0, [x24]
    mov     w0, w19
    mov     w1, w21
    bl      wi_goal
    ldr     w1, [x24]
    cmp     w1, w0
    b.lt    3f
    str     w0, [x24]
    b       2f
3:  mov     w22, #1
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    cbnz    w22, 9f
    mov     w0, #sfx_barexp
    bl      wi_sound
    add     w23, w23, #1
    cmp     w23, #7
    b.ne    4f
    ldrw    w0, wi_dofrags
    cbnz    w0, 4f
    add     w23, w23, #2            // without frags: straight to the pause before the wait
4:  strw    w23, wi_sp_state
    b       9f
.Lun_frags:
    bl      wi_pistol
    mov     w22, #0
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 2f
    add     x24, x20, w19, uxtw #2
    ldr     w21, [x24, #CNT_FRAGS]
    add     w21, w21, #1
    mov     w0, w19
    bl      wi_fragSum
    cmp     w21, w0
    b.lt    3f
    mov     w21, w0
    b       5f
3:  mov     w22, #1
5:  str     w21, [x24, #CNT_FRAGS]
2:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    cbnz    w22, 9f
    mov     w0, #sfx_pldeth
    bl      wi_sound
    add     w23, w23, #1
    strw    w23, wi_sp_state
    b       9f
.Lun_wait:
    cmp     w23, #10
    b.ne    .Lun_pause
    ldrw    w0, wi_accel
    cbz     w0, 9f
    mov     w0, #sfx_sgcock
    bl      wi_sound
    bl      wi_nextPhase
    b       9f
.Lun_pause:
    tbz     w23, #0, 9f
    bl      wi_pauseStep
9:  fexit

wi_drawNetgameStats:
    fenter
    sub     sp, sp, #16
    bl      wi_slamBackground
    bl      wi_drawAnimatedBack
    bl      wi_drawLF
    adrl    x0, .Ls_wipcnt
    bl      wi_P
    ldrsh   w0, [x0]
    str     w0, [sp]                // pwidth
    adrl    x0, .Ls_stfst01
    bl      wi_P
    mov     x25, x0                 // star
    ldrsh   w0, [x0]
    mov     w1, #2
    sdiv    w0, w0, w1
    add     w19, w0, #32            // L
    ldrw    w26, wi_dofrags
    cbnz    w26, 1f
    add     w19, w19, #32
1:  // headings
    adrl    x0, .Ls_wiostk
    bl      wi_P
    mov     x20, x0
    ldrsh   w0, [x20]
    add     w1, w19, #64
    sub     w0, w1, w0
    mov     w1, #50
    mov     x2, x20
    bl      wi_draw
    adrl    x0, .Ls_wiobj
    bl      W_CheckNumForName
    tbnz    w0, #31, 2f
    bl      W_CacheLumpNum
    b       3f
2:  adrl    x0, .Ls_wiosti
    bl      wi_P
3:  mov     x2, x0
    ldrsh   w0, [x2]
    add     w1, w19, #128
    sub     w0, w1, w0
    mov     w1, #50
    bl      wi_draw
    adrl    x0, .Ls_wiosts
    bl      wi_P
    mov     x2, x0
    ldrsh   w0, [x2]
    add     w1, w19, #192
    sub     w0, w1, w0
    mov     w1, #50
    bl      wi_draw
    cbz     w26, 4f
    adrl    x0, .Ls_wifrgs
    bl      wi_P
    mov     x2, x0
    ldrsh   w0, [x2]
    add     w1, w19, #256
    sub     w0, w1, w0
    mov     w1, #50
    bl      wi_draw
4:  // rows
    ldrsh   w21, [x20, #2]
    add     w21, w21, #50           // y
    mov     w22, #0                 // player
    adrl    x23, wi_counts
.Lng_row:
    mov     w0, w22
    bl      wi_ingame
    cbz     w0, .Lng_next
    adrl    x0, .Ls_stpb
    mov     w1, w22
    bl      wi_fmtP
    mov     x24, x0
    ldrsh   w0, [x24]
    sub     w0, w19, w0
    str     w0, [sp, #4]
    mov     w1, w21
    mov     x2, x24
    bl      wi_draw
    ldrw    w0, wi_me
    cmp     w0, w22
    b.ne    5f
    ldr     w0, [sp, #4]
    mov     w1, w21
    mov     x2, x25
    bl      wi_draw
5:  add     x24, x23, w22, uxtw #2
    ldr     w3, [sp]
    add     w0, w19, #64
    sub     w0, w0, w3
    add     w1, w21, #10
    ldr     w2, [x24, #CNT_KILLS]
    bl      wi_drawPercent
    ldr     w3, [sp]
    add     w0, w19, #128
    sub     w0, w0, w3
    add     w1, w21, #10
    ldr     w2, [x24, #CNT_ITEMS]
    bl      wi_drawPercent
    ldr     w3, [sp]
    add     w0, w19, #192
    sub     w0, w0, w3
    add     w1, w21, #10
    ldr     w2, [x24, #CNT_SECRET]
    bl      wi_drawPercent
    cbz     w26, 6f
    add     w0, w19, #256
    add     w1, w21, #10
    ldr     w2, [x24, #CNT_FRAGS]
    mov     w3, #-1
    bl      wi_drawNum
6:  add     w21, w21, #33
.Lng_next:
    add     w22, w22, #1
    cmp     w22, #MAXPLAYERS
    b.lt    .Lng_row
    add     sp, sp, #16
    fexit

// ================================================================ deathmatch (§5.6)

wi_initDeathmatchStats:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #WI_STATCOUNT
    strw    w0, wi_state
    strw    wzr, wi_accel
    mov     w0, #1
    strw    w0, wi_sp_state
    mov     w0, #TICRATE
    strw    w0, wi_cnt_pause
    adrl    x0, wi_dm_frags
    mov     w1, #0
    mov     x2, #16*4 + 4*4         // frags and totals
    bl      memset
    bl      wi_initAnimatedBack
    ldp     x29, x30, [sp], #16
    ret

// wi_clamp99(w0) -> w0 limited to -99..99
wi_clamp99:
    mov     w1, #99
    cmp     w0, w1
    csel    w0, w1, w0, gt
    mov     w1, #-99
    cmp     w0, w1
    csel    w0, w1, w0, lt
    ret

wi_updateDeathmatchStats:
    fenter
    bl      wi_updateAnimatedBack
    adrl    x20, wi_dm_frags
    ldrw    w0, wi_accel
    cbz     w0, .Lud_steps
    ldrw    w1, wi_sp_state
    cmp     w1, #4
    b.eq    .Lud_steps
    strw    wzr, wi_accel
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 3f
    mov     w0, w19
    bl      wi_plr
    add     x22, x0, #WBP_FRAGS
    mov     w21, #0
2:  mov     w0, w21
    bl      wi_ingame
    cbz     w0, 4f
    ldr     w0, [x22, w21, uxtw #2]
    add     w1, w21, w19, lsl #2
    str     w0, [x20, w1, uxtw #2]
4:  add     w21, w21, #1
    cmp     w21, #MAXPLAYERS
    b.lt    2b
    mov     w0, w19
    bl      wi_fragSum
    add     x1, x20, #64
    str     w0, [x1, w19, uxtw #2]
3:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    mov     w0, #sfx_barexp
    bl      wi_sound
    mov     w0, #4
    strw    w0, wi_sp_state
.Lud_steps:
    ldrw    w23, wi_sp_state
    cmp     w23, #2
    b.ne    .Lud_wait
    bl      wi_pistol
    mov     w24, #0                 // still ticking
    mov     w19, #0
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 3f
    mov     w0, w19
    bl      wi_plr
    add     x22, x0, #WBP_FRAGS
    mov     w21, #0
2:  mov     w0, w21
    bl      wi_ingame
    cbz     w0, 4f
    add     w1, w21, w19, lsl #2
    add     x25, x20, w1, uxtw #2
    ldr     w0, [x25]
    ldr     w2, [x22, w21, uxtw #2]
    cmp     w0, w2
    b.eq    4f
    tbz     w2, #31, 5f
    sub     w0, w0, #2
5:  add     w0, w0, #1
    bl      wi_clamp99
    str     w0, [x25]
    mov     w24, #1
4:  add     w21, w21, #1
    cmp     w21, #MAXPLAYERS
    b.lt    2b
    mov     w0, w19
    bl      wi_fragSum
    bl      wi_clamp99
    add     x1, x20, #64
    str     w0, [x1, w19, uxtw #2]
3:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    cbnz    w24, 9f
    mov     w0, #sfx_barexp
    bl      wi_sound
    mov     w0, #3
    strw    w0, wi_sp_state
    b       9f
.Lud_wait:
    cmp     w23, #4
    b.ne    .Lud_pause
    ldrw    w0, wi_accel
    cbz     w0, 9f
    mov     w0, #sfx_slop
    bl      wi_sound
    bl      wi_nextPhase
    b       9f
.Lud_pause:
    tbz     w23, #0, 9f
    bl      wi_pauseStep
9:  fexit

wi_drawDeathmatchStats:
    fenter
    bl      wi_slamBackground
    bl      wi_drawAnimatedBack
    bl      wi_drawLF
    adrl    x0, .Ls_wimstt
    bl      wi_P
    mov     x2, x0
    ldrsh   w0, [x0]
    mov     w1, #2
    sdiv    w0, w0, w1
    mov     w1, #269
    sub     w0, w1, w0
    mov     w1, #45
    bl      wi_draw
    mov     w0, #10
    mov     w1, #100
    adrl    x2, .Ls_wikilrs
    bl      wi_drawnamed
    mov     w0, #5
    mov     w1, #50
    adrl    x2, .Ls_wivctms
    bl      wi_drawnamed
    // player graphics
    mov     w19, #0
    mov     w20, #82                // column
    mov     w21, #68                // row
1:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 2f
    adrl    x0, .Ls_stpb
    mov     w1, w19
    bl      wi_fmtP
    mov     x22, x0
    ldrsh   w0, [x22]
    mov     w1, #2
    sdiv    w23, w0, w1             // half width
    sub     w0, w20, w23
    mov     w1, #35
    mov     x2, x22
    bl      wi_draw
    mov     w0, #42
    sub     w0, w0, w23
    mov     w1, w21
    mov     x2, x22
    bl      wi_draw
    ldrw    w0, wi_me
    cmp     w0, w19
    b.ne    2f
    sub     w0, w20, w23
    mov     w1, #35
    adrl    x2, .Ls_stfdead0
    bl      wi_drawnamed
    mov     w0, #42
    sub     w0, w0, w23
    mov     w1, w21
    adrl    x2, .Ls_stfst01
    bl      wi_drawnamed
2:  add     w20, w20, #40
    add     w21, w21, #33
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    1b
    // numbers
    adrl    x0, wi_num
    ldr     x0, [x0]
    ldrsh   w24, [x0]               // w
    adrl    x25, wi_dm_frags
    mov     w19, #0
    mov     w21, #78                // y = 68 + 10
3:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 6f
    mov     w20, #82
    mov     w22, #0
4:  mov     w0, w22
    bl      wi_ingame
    cbz     w0, 5f
    add     w0, w20, w24
    mov     w1, w21
    add     w2, w22, w19, lsl #2
    ldr     w2, [x25, w2, uxtw #2]
    mov     w3, #2
    bl      wi_drawNum
5:  add     w20, w20, #40
    add     w22, w22, #1
    cmp     w22, #MAXPLAYERS
    b.lt    4b
    mov     w0, #269
    add     w0, w0, w24
    mov     w1, w21
    add     x2, x25, #64
    ldr     w2, [x2, w19, uxtw #2]
    mov     w3, #2
    bl      wi_drawNum
6:  add     w21, w21, #33
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    3b
    fexit

// ================================================================ interface

// WI_Start(x0 wbstartstruct)
func WI_Start
    fenter
    adrl    x1, wi_wbs
    str     x0, [x1]
    mov     x19, x0
    strw    wzr, wi_accel
    strw    wzr, wi_cnt
    strw    wzr, wi_bcnt
    ldr     w0, [x19, #WB_PNUM]
    strw    w0, wi_me
    mov     w1, #1
    ldr     w0, [x19, #WB_MAXKILLS]     // a total of 0 counts as 1
    cmp     w0, #0
    csel    w0, w1, w0, eq
    str     w0, [x19, #WB_MAXKILLS]
    ldr     w0, [x19, #WB_MAXITEMS]
    cmp     w0, #0
    csel    w0, w1, w0, eq
    str     w0, [x19, #WB_MAXITEMS]
    ldr     w0, [x19, #WB_MAXSECRET]
    cmp     w0, #0
    csel    w0, w1, w0, eq
    str     w0, [x19, #WB_MAXSECRET]
    ldrw    w0, gamemode                // before Ultimate: episode above 3 counts 3 less (ch 16)
    cmp     w0, #GM_RETAIL
    b.eq    1f
    ldr     w0, [x19, #WB_EPSD]
    cmp     w0, #2
    b.le    1f
    sub     w0, w0, #3
    str     w0, [x19, #WB_EPSD]
1:  // numbers winum0 .. winum9
    mov     w20, #0
    adrl    x21, wi_num
2:  adrl    x0, .Ls_winum
    mov     w1, w20
    bl      wi_fmtP
    str     x0, [x21, w20, uxtw #3]
    add     w20, w20, #1
    cmp     w20, #10
    b.lt    2b
    ldrw    w0, deathmatch
    cbz     w0, 3f
    bl      wi_initDeathmatchStats
    b       9f
3:  ldrw    w0, netgame
    cbz     w0, 4f
    bl      wi_initNetgameStats
    b       9f
4:  bl      wi_initStats
9:  fexit

func WI_Ticker
    fenter
    ldrw    w0, wi_bcnt
    add     w0, w0, #1
    strw    w0, wi_bcnt
    cmp     w0, #1
    b.ne    1f
    ldrw    w1, gamemode
    mov     w0, #mus_inter
    cmp     w1, #GM_COMMERCIAL
    b.ne    0f
    mov     w0, #mus_dm2int
0:  mov     w1, #1
    bl      S_ChangeMusic
1:  // buttons (§5.2): fire and use of each player in the game
    mov     w19, #0
    adrl    x20, players
2:  mov     w0, w19
    bl      wi_ingame
    cbz     w0, 5f
    ldrb    w21, [x20, #PL_CMD_BUTTONS]
    ldr     w0, [x20, #PL_ATTACKDOWN]
    tbz     w21, #0, 3f             // BT_ATTACK
    cbnz    w0, 30f
    mov     w1, #1
    strw    w1, wi_accel
30: mov     w0, #1
    b       31f
3:  mov     w0, #0
31: str     w0, [x20, #PL_ATTACKDOWN]
    ldr     w0, [x20, #PL_USEDOWN]
    tbz     w21, #1, 4f             // BT_USE
    cbnz    w0, 40f
    mov     w1, #1
    strw    w1, wi_accel
40: mov     w0, #1
    b       41f
4:  mov     w0, #0
41: str     w0, [x20, #PL_USEDOWN]
5:  add     x20, x20, #PLAYER_SIZE
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    2b
    // the phase
    ldrw    w0, wi_state
    cmp     w0, #WI_STATCOUNT
    b.ne    7f
    ldrw    w0, deathmatch
    cbz     w0, 6f
    bl      wi_updateDeathmatchStats
    b       9f
6:  ldrw    w0, netgame
    cbz     w0, 61f
    bl      wi_updateNetgameStats
    b       9f
61: bl      wi_updateStats
    b       9f
7:  cmp     w0, #WI_SHOWNEXTLOC
    b.ne    8f
    bl      wi_updateShowNextLoc
    b       9f
8:  bl      wi_updateNoState
9:  fexit

func WI_Drawer
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, wi_state
    cmp     w0, #WI_STATCOUNT
    b.ne    2f
    ldrw    w0, deathmatch
    cbz     w0, 1f
    bl      wi_drawDeathmatchStats
    b       9f
1:  ldrw    w0, netgame
    cbz     w0, 11f
    bl      wi_drawNetgameStats
    b       9f
11: bl      wi_drawStats
    b       9f
2:  cmp     w0, #WI_SHOWNEXTLOC
    b.ne    3f
    bl      wi_drawShowNextLoc
    b       9f
3:  bl      wi_drawNoState
9:  ldp     x29, x30, [sp], #16
    ret

// ================================================================ data
    .section .rodata
.Ls_wiminus:  .asciz "WIMINUS"
.Ls_wipcnt:   .asciz "WIPCNT"
.Ls_wicolon:  .asciz "WICOLON"
.Ls_wisucks:  .asciz "WISUCKS"
.Ls_cwilv:    .asciz "CWILV%02d"
.Ls_wilv:     .asciz "WILV%d%d"
.Ls_wif:      .asciz "WIF"
.Ls_wienter:  .asciz "WIENTER"
.Ls_wimap:    .asciz "WIMAP%d"
.Ls_interpic: .asciz "INTERPIC"
.Ls_wia:      .asciz "WIA%d%02d%02d"
.Ls_wisplat:  .asciz "WISPLAT"
.Ls_wiurh0:   .asciz "WIURH0"
.Ls_wiurh1:   .asciz "WIURH1"
.Ls_wiostk:   .asciz "WIOSTK"
.Ls_wiosti:   .asciz "WIOSTI"
.Ls_wiobj:    .asciz "WIOBJ"
.Ls_wiosts:   .asciz "WIOSTS"
.Ls_wiscrt2:  .asciz "WISCRT2"
.Ls_wifrgs:   .asciz "WIFRGS"
.Ls_witime:   .asciz "WITIME"
.Ls_wipar:    .asciz "WIPAR"
.Ls_stfst01:  .asciz "STFST01"
.Ls_stfdead0: .asciz "STFDEAD0"
.Ls_stpb:     .asciz "STPB%d"
.Ls_wimstt:   .asciz "WIMSTT"
.Ls_wikilrs:  .asciz "WIKILRS"
.Ls_wivctms:  .asciz "WIVCTMS"
.Ls_winum:    .asciz "WINUM%d"
.Ls_lferr:    .asciz "WI_drawLF: map %d is above MAP33"

    .balign 4
// places of the maps (§5.7)
wi_lnodes:
    .word 185,164, 148,143, 69,122, 209,102, 116,89, 166,55, 71,56, 135,29, 71,24
    .word 254,25, 97,50, 188,64, 128,78, 214,92, 133,130, 208,136, 148,140, 235,158
    .word 156,168, 48,154, 174,95, 265,75, 130,48, 279,23, 198,48, 140,25, 281,136

.macro ANIM type, period, nanims, x, y, data1, pics
    .word \type, \period, \nanims, \x, \y, \data1, \pics, 0
.endm
wi_anims0:
    ANIM ANIM_ALWAYS, 11, 3, 224, 104, 0, 0
    ANIM ANIM_ALWAYS, 11, 3, 184, 160, 0, 1
    ANIM ANIM_ALWAYS, 11, 3, 112, 136, 0, 2
    ANIM ANIM_ALWAYS, 11, 3, 72, 112, 0, 3
    ANIM ANIM_ALWAYS, 11, 3, 88, 96, 0, 4
    ANIM ANIM_ALWAYS, 11, 3, 64, 48, 0, 5
    ANIM ANIM_ALWAYS, 11, 3, 192, 40, 0, 6
    ANIM ANIM_ALWAYS, 11, 3, 136, 16, 0, 7
    ANIM ANIM_ALWAYS, 11, 3, 80, 16, 0, 8
    ANIM ANIM_ALWAYS, 11, 3, 64, 24, 0, 9
wi_anims1:
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 1, 0
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 2, 1
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 3, 2
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 4, 3
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 5, 4
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 6, 5
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 7, 6
    ANIM ANIM_LEVEL, 11, 3, 192, 144, 8, 7
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 8, 4
wi_anims2:
    ANIM ANIM_ALWAYS, 11, 3, 104, 168, 0, 0
    ANIM ANIM_ALWAYS, 11, 3, 40, 136, 0, 1
    ANIM ANIM_ALWAYS, 11, 3, 160, 96, 0, 2
    ANIM ANIM_ALWAYS, 11, 3, 104, 80, 0, 3
    ANIM ANIM_ALWAYS, 11, 3, 120, 32, 0, 4
    ANIM ANIM_ALWAYS, 8, 3, 40, 0, 0, 5
    .balign 8
wi_animtabs: .quad wi_anims0, wi_anims1, wi_anims2
wi_numanims: .word 10, 9, 6

    .data
    .balign 8
wi_wbs:            .quad 0
wi_state:          .word 0
wi_accel:          .word 0
wi_me:             .word 0
wi_bcnt:           .word 0
wi_cnt:            .word 0
wi_snl_pointeron:  .word 0      // kept: invisible only the first time since the program started
wi_sp_state:       .word 0
wi_cnt_pause:      .word 0
wi_cnt_time:       .word 0
wi_cnt_par:        .word 0
wi_dofrags:        .word 0      // kept from intermission to intermission
    .balign 8
wi_counts:         .space 64    // kills, items, secrets, frags x 4 players
wi_dm_frags:       .space 64    // [4][4]
wi_dm_totals:      .space 16
wi_anim_ctr:       .space 4*10
wi_anim_next:      .space 4*10
    .balign 8
wi_num:            .space 8*10
wi_namebuf:        .space 32
