// am_map.S - the automap.  Chapter 10 §3 (and the iddt cheat, chapter 01 §9.1).
.include "doom.inc"

.equ F_W, 320
.equ F_H, 168
.equ F_PANINC, 4
.equ M_ZOOMIN, 66846
.equ M_ZOOMOUT, 64250
.equ AM_NUMMARKS, 10
.equ AM_MSGENTERED, (('a'<<24)+('m'<<16)+('e'<<8))
// outcodes
.equ OC_LEFT, 1
.equ OC_RIGHT, 2
.equ OC_BOTTOM, 4
.equ OC_TOP, 8
// colours
.equ C_BACK, 0
.equ C_GRID, 104
.equ C_WALL, 176
.equ C_TELE, 184
.equ C_FDWALL, 64
.equ C_CDWALL, 231
.equ C_TSWALL, 96
.equ C_ALLMAP, 99
.equ C_WHITE, 209
.equ C_THING, 112
.equ C_XHAIR, 96
.equ C_INVIS, 246

// ================================================================ conversions (§3.1)
// am_mtof(w0 units) -> w0 pixels
am_mtof:
    ldrw    w1, am_scale_mtof
    smull   x0, w0, w1
    asr     x0, x0, #16
    asr     w0, w0, #16
    ret
// am_ftom(w0 pixels) -> w0 units
am_ftom:
    lsl     w0, w0, #16
    ldrw    w1, am_scale_ftom
    smull   x0, w0, w1
    asr     x0, x0, #16
    mov     w0, w0
    ret
// column of map x / row of map y
am_cxmtof:
    ldrw    w1, am_mx
    sub     w0, w0, w1
    b       am_mtof
am_cymtof:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w1, am_my
    sub     w0, w0, w1
    bl      am_mtof
    mov     w1, #F_H
    sub     w0, w1, w0
    ldp     x29, x30, [sp], #16
    ret

// right and upper edge
am_setEdges:
    ldrw    w0, am_mx
    ldrw    w1, am_mw
    add     w0, w0, w1
    strw    w0, am_mx2
    ldrw    w0, am_my
    ldrw    w1, am_mh
    add     w0, w0, w1
    strw    w0, am_my2
    ret

// rescaling around the center (§3.1)
am_activateNewScale:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldrw    w0, am_mx
    ldrw    w1, am_mw
    add     w0, w0, w1, asr #1
    strw    w0, am_mx
    ldrw    w0, am_my
    ldrw    w1, am_mh
    add     w0, w0, w1, asr #1
    strw    w0, am_my
    mov     w0, #F_W
    bl      am_ftom
    strw    w0, am_mw
    mov     w0, #F_H
    bl      am_ftom
    strw    w0, am_mh
    ldrw    w0, am_mx
    ldrw    w1, am_mw
    sub     w0, w0, w1, asr #1
    strw    w0, am_mx
    ldrw    w0, am_my
    ldrw    w1, am_mh
    sub     w0, w0, w1, asr #1
    strw    w0, am_my
    bl      am_setEdges
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// scale_ftom follows scale_mtof
am_setFtom:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #FRACUNIT
    ldrw    w1, am_scale_mtof
    bl      FixedDiv
    strw    w0, am_scale_ftom
    ldp     x29, x30, [sp], #16
    ret

am_minOutWindowScale:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, am_min_scale
    strw    w0, am_scale_mtof
    bl      am_setFtom
    bl      am_activateNewScale
    ldp     x29, x30, [sp], #16
    ret

am_maxOutWindowScale:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, am_max_scale
    strw    w0, am_scale_mtof
    bl      am_setFtom
    bl      am_activateNewScale
    ldp     x29, x30, [sp], #16
    ret

// §3.4 step 3 (also used on opening): move by the panned distance, limit the center
am_changeWindowLoc:
    ldrw    w0, am_paninc_x
    ldrw    w1, am_paninc_y
    orr     w2, w0, w1
    cbz     w2, 1f
    strw    wzr, am_followplayer
    mov     w2, #MAXINT
    strw    w2, am_oldloc_x
1:  ldrw    w2, am_mx
    add     w2, w2, w0
    ldrw    w3, am_mw
    asr     w3, w3, #1
    add     w4, w2, w3
    ldrw    w5, am_max_x
    cmp     w4, w5
    b.le    2f
    sub     w2, w5, w3
    b       3f
2:  ldrw    w5, am_min_x
    cmp     w4, w5
    b.ge    3f
    sub     w2, w5, w3
3:  strw    w2, am_mx
    ldrw    w2, am_my
    add     w2, w2, w1
    ldrw    w3, am_mh
    asr     w3, w3, #1
    add     w4, w2, w3
    ldrw    w5, am_max_y
    cmp     w4, w5
    b.le    4f
    sub     w2, w5, w3
    b       5f
4:  ldrw    w5, am_min_y
    cmp     w4, w5
    b.ge    5f
    sub     w2, w5, w3
5:  strw    w2, am_my
    b       am_setEdges

am_clearMarks:
    adrl    x0, am_marks
    mov     w1, #-1
    mov     w2, #0
1:  add     x3, x0, w2, uxtw #3
    str     w1, [x3]                // x = -1: not set
    add     w2, w2, #1
    cmp     w2, #AM_NUMMARKS
    b.lo    1b
    strw    wzr, am_markpointnum
    ret

// ================================================================ §3.1 limits and §3.2 step 1
am_levelInit:
    fenter
    bl      am_clearMarks
    // limits of the level
    mov     w19, #MAXINT
    mov     w20, #MAXINT
    mov     w21, #-MAXINT
    mov     w22, #-MAXINT
    ldrw    w23, numvertexes
    ldrw    x24, vertexes
1:  cbz     w23, 4f
    ldr     w0, [x24, #VX_X]
    ldr     w1, [x24, #VX_Y]
    cmp     w0, w19
    b.ge    2f
    mov     w19, w0
    b       21f
2:  cmp     w0, w21
    csel    w21, w0, w21, gt
21: cmp     w1, w20
    b.ge    3f
    mov     w20, w1
    b       31f
3:  cmp     w1, w22
    csel    w22, w1, w22, gt
31: add     x24, x24, #VERTEX_SIZE
    sub     w23, w23, #1
    b       1b
4:  strw    w19, am_min_x
    strw    w20, am_min_y
    strw    w21, am_max_x
    strw    w22, am_max_y
    mov     w0, #F_W << 16
    sub     w1, w21, w19
    bl      FixedDiv
    mov     w23, w0
    mov     w0, #F_H << 16
    sub     w1, w22, w20
    bl      FixedDiv
    cmp     w23, w0
    csel    w0, w23, w0, lt
    strw    w0, am_min_scale
    mov     w0, #F_H << 16
    mov     w1, #32 << 16
    bl      FixedDiv
    strw    w0, am_max_scale
    // starting scale
    ldrw    w0, am_min_scale
    mov     w1, #45875
    bl      FixedDiv
    ldrw    w1, am_max_scale
    cmp     w0, w1
    b.le    5f
    ldrw    w0, am_min_scale
5:  strw    w0, am_scale_mtof
    bl      am_setFtom
    fexit

// ================================================================ AM_Stop / AM_Start
func AM_Stop
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    strw    wzr, automapactive
    // closing feeds the cheats a key with the code 0 (§3.2)
    adrl    x0, am_ev_exit
    bl      ST_Responder
    mov     w0, #1
    strw    w0, am_stopped
    ldp     x29, x30, [sp], #16
    ret

am_Start:
    fenter
    ldrw    w0, am_stopped
    cbnz    w0, 1f
    bl      AM_Stop
1:  strw    wzr, am_stopped
    ldrw    w0, gamemap
    ldrw    w1, am_lastlevel
    ldrw    w2, gameepisode
    ldrw    w3, am_lastepisode
    cmp     w0, w1
    b.ne    2f
    cmp     w2, w3
    b.eq    3f
2:  bl      am_levelInit
    ldrw    w0, gamemap
    strw    w0, am_lastlevel
    ldrw    w0, gameepisode
    strw    w0, am_lastepisode
3:  // §3.2 step 2
    mov     w0, #1
    strw    w0, automapactive
    mov     w0, #MAXINT
    strw    w0, am_oldloc_x
    strw    wzr, am_paninc_x
    strw    wzr, am_paninc_y
    mov     w0, #FRACUNIT
    strw    w0, am_ftom_zoommul
    strw    w0, am_mtof_zoommul
    mov     w0, #F_W
    bl      am_ftom
    strw    w0, am_mw
    mov     w0, #F_H
    bl      am_ftom
    strw    w0, am_mh
    // the player shown
    ldrw    w19, consoleplayer
    adrl    x1, playeringame
    ldr     w0, [x1, w19, uxtw #2]
    cbnz    w0, 5f
    mov     w19, #0
4:  ldr     w0, [x1, w19, uxtw #2]
    cbnz    w0, 5f
    add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    4b
5:  adrl    x0, players
    mov     w1, #PLAYER_SIZE
    umaddl  x0, w19, w1, x0
    strw    x0, am_plr
    ldr     x2, [x0, #PL_MO]
    ldr     w0, [x2, #MO_X]
    ldrw    w1, am_mw
    sub     w0, w0, w1, asr #1
    strw    w0, am_mx
    ldr     w0, [x2, #MO_Y]
    ldrw    w1, am_mh
    sub     w0, w0, w1, asr #1
    strw    w0, am_my
    bl      am_changeWindowLoc
    bl      am_saveScaleAndLoc
    // §3.2 step 3: the status bar is drawn completely
    adrl    x0, am_ev_enter
    bl      ST_Responder
    // graphics of the marks
    ldrw    w0, am_picsloaded
    cbnz    w0, 7f
    mov     w19, #0
6:  adrl    x0, am_namebuf
    adrl    x1, .Lam_f_mark
    mov     w2, w19
    bl      M_Sprintf
    adrl    x0, am_namebuf
    bl      W_CacheLumpName
    adrl    x1, am_markpics
    str     x0, [x1, w19, uxtw #3]
    add     w19, w19, #1
    cmp     w19, #AM_NUMMARKS
    b.lo    6b
    mov     w0, #1
    strw    w0, am_picsloaded
7:  fexit

am_saveScaleAndLoc:
    ldrw    w0, am_mx
    strw    w0, am_old_mx
    ldrw    w0, am_my
    strw    w0, am_old_my
    ldrw    w0, am_mw
    strw    w0, am_old_mw
    ldrw    w0, am_mh
    strw    w0, am_old_mh
    ret

am_restoreScaleAndLoc:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, am_old_mw
    strw    w0, am_mw
    ldrw    w1, am_old_mh
    strw    w1, am_mh
    ldrw    w2, am_followplayer
    cbnz    w2, 1f
    ldrw    w2, am_old_mx
    strw    w2, am_mx
    ldrw    w2, am_old_my
    strw    w2, am_my
    b       2f
1:  ldrw    x3, am_plr
    ldr     x3, [x3, #PL_MO]
    ldr     w2, [x3, #MO_X]
    sub     w2, w2, w0, asr #1
    strw    w2, am_mx
    ldr     w2, [x3, #MO_Y]
    sub     w2, w2, w1, asr #1
    strw    w2, am_my
2:  bl      am_setEdges
    mov     w0, #F_W << 16
    ldrw    w1, am_mw
    bl      FixedDiv
    strw    w0, am_scale_mtof
    bl      am_setFtom
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ AM_Responder(x0 ev) -> w0  (§3.2, §3.3)
func AM_Responder
    fenter
    mov     w19, #0                 // rc
    ldr     w20, [x0, #EV_TYPE]
    ldr     w21, [x0, #EV_DATA1]
    ldrw    w0, automapactive
    cbnz    w0, 1f
    cmp     w20, #ev_keydown
    b.ne    .Lar_out
    cmp     w21, #KEY_TAB
    b.ne    .Lar_out
    bl      am_Start
    strw    wzr, viewactive         // mark "automap hides the view"
    mov     w19, #1
    b       .Lar_out
1:  cmp     w20, #ev_keydown
    b.ne    .Lar_up
    mov     w19, #1
    ldrw    x22, am_plr
    ldrw    w23, am_followplayer
    cmp     w21, #KEY_RIGHTARROW
    b.ne    2f
    cbnz    w23, .Lar_pass
    mov     w0, #F_PANINC
    bl      am_ftom
    strw    w0, am_paninc_x
    b       .Lar_cheat
2:  cmp     w21, #KEY_LEFTARROW
    b.ne    3f
    cbnz    w23, .Lar_pass
    mov     w0, #F_PANINC
    bl      am_ftom
    neg     w0, w0
    strw    w0, am_paninc_x
    b       .Lar_cheat
3:  cmp     w21, #KEY_UPARROW
    b.ne    4f
    cbnz    w23, .Lar_pass
    mov     w0, #F_PANINC
    bl      am_ftom
    strw    w0, am_paninc_y
    b       .Lar_cheat
4:  cmp     w21, #KEY_DOWNARROW
    b.ne    5f
    cbnz    w23, .Lar_pass
    mov     w0, #F_PANINC
    bl      am_ftom
    neg     w0, w0
    strw    w0, am_paninc_y
    b       .Lar_cheat
5:  cmp     w21, #'-'
    b.ne    6f
    mov     w0, #M_ZOOMOUT
    strw    w0, am_mtof_zoommul
    mov     w0, #(M_ZOOMIN & 0xffff)
    movk    w0, #(M_ZOOMIN >> 16), lsl #16
    strw    w0, am_ftom_zoommul
    b       .Lar_cheat
6:  cmp     w21, #'='
    b.ne    7f
    mov     w0, #(M_ZOOMIN & 0xffff)
    movk    w0, #(M_ZOOMIN >> 16), lsl #16
    strw    w0, am_mtof_zoommul
    mov     w0, #M_ZOOMOUT
    strw    w0, am_ftom_zoommul
    b       .Lar_cheat
7:  cmp     w21, #KEY_TAB
    b.ne    8f
    strw    wzr, am_bigstate
    mov     w0, #1
    strw    w0, viewactive
    bl      AM_Stop
    b       .Lar_cheat
8:  cmp     w21, #'0'
    b.ne    9f
    ldrw    w0, am_bigstate
    eor     w0, w0, #1
    strw    w0, am_bigstate
    cbz     w0, 81f
    bl      am_saveScaleAndLoc
    bl      am_minOutWindowScale
    b       .Lar_cheat
81: bl      am_restoreScaleAndLoc
    b       .Lar_cheat
9:  cmp     w21, #'f'
    b.ne    10f
    eor     w23, w23, #1
    strw    w23, am_followplayer
    mov     w0, #MAXINT
    strw    w0, am_oldloc_x
    adrl    x1, txt_follow_mode_off
    cbz     w23, 91f
    adrl    x1, txt_follow_mode_on
91: str     x1, [x22, #PL_MESSAGE]
    b       .Lar_cheat
10: cmp     w21, #'g'
    b.ne    11f
    ldrw    w0, am_grid
    eor     w0, w0, #1
    strw    w0, am_grid
    adrl    x1, txt_grid_off
    cbz     w0, 101f
    adrl    x1, txt_grid_on
101: str    x1, [x22, #PL_MESSAGE]
    b       .Lar_cheat
11: cmp     w21, #'m'
    b.ne    12f
    adrl    x0, am_msgbuf
    adrl    x1, .Lam_f_marked
    adrl    x2, txt_marked_spot
    ldrw    w3, am_markpointnum
    bl      M_Sprintf
    adrl    x1, am_msgbuf
    str     x1, [x22, #PL_MESSAGE]
    // the mark at the center of the window
    ldrw    w3, am_markpointnum
    adrl    x4, am_marks
    add     x4, x4, w3, uxtw #3
    ldrw    w0, am_mx
    ldrw    w1, am_mw
    add     w0, w0, w1, asr #1
    str     w0, [x4]
    ldrw    w0, am_my
    ldrw    w1, am_mh
    add     w0, w0, w1, asr #1
    str     w0, [x4, #4]
    add     w3, w3, #1
    cmp     w3, #AM_NUMMARKS
    csel    w3, wzr, w3, eq
    strw    w3, am_markpointnum
    b       .Lar_cheat
12: cmp     w21, #'c'
    b.ne    .Lar_pass
    bl      am_clearMarks
    adrl    x1, txt_marks_cleared
    str     x1, [x22, #PL_MESSAGE]
    b       .Lar_cheat
.Lar_pass:
    mov     w19, #0
.Lar_cheat:
    // iddt: every key down while the map is open; not in deathmatch
    ldrw    w0, deathmatch
    cbnz    w0, .Lar_out
    adrl    x0, cheat_map_cheat
    adrl    x1, am_chs_iddt
    mov     w2, w21
    mov     w3, #0
    bl      cht_CheckCheat
    cbz     w0, .Lar_out
    mov     w19, #0                 // the last key is passed on
    ldrw    w0, am_cheating
    add     w0, w0, #1
    cmp     w0, #3
    csel    w0, wzr, w0, eq
    strw    w0, am_cheating
    b       .Lar_out
.Lar_up:
    cmp     w20, #ev_keyup
    b.ne    .Lar_out
    ldrw    w23, am_followplayer
    cmp     w21, #KEY_RIGHTARROW
    b.eq    13f
    cmp     w21, #KEY_LEFTARROW
    b.ne    14f
13: cbnz    w23, .Lar_out
    strw    wzr, am_paninc_x
    b       .Lar_out
14: cmp     w21, #KEY_UPARROW
    b.eq    15f
    cmp     w21, #KEY_DOWNARROW
    b.ne    16f
15: cbnz    w23, .Lar_out
    strw    wzr, am_paninc_y
    b       .Lar_out
16: cmp     w21, #'-'
    b.eq    17f
    cmp     w21, #'='
    b.ne    .Lar_out
17: mov     w0, #FRACUNIT
    strw    w0, am_mtof_zoommul
    strw    w0, am_ftom_zoommul
.Lar_out:
    mov     w0, w19
    fexit

// ================================================================ AM_Ticker  (§3.4)
func AM_Ticker
    fenter
    ldrw    w0, automapactive
    cbz     w0, 9f
    // 1. following
    ldrw    w0, am_followplayer
    cbz     w0, 2f
    ldrw    x19, am_plr
    ldr     x19, [x19, #PL_MO]
    ldr     w20, [x19, #MO_X]
    ldr     w21, [x19, #MO_Y]
    ldrw    w0, am_oldloc_x
    ldrw    w1, am_oldloc_y
    cmp     w0, w20
    b.ne    1f
    cmp     w1, w21
    b.eq    2f
1:  mov     w0, w20
    bl      am_mtof
    bl      am_ftom
    ldrw    w1, am_mw
    sub     w0, w0, w1, asr #1
    strw    w0, am_mx
    mov     w0, w21
    bl      am_mtof
    bl      am_ftom
    ldrw    w1, am_mh
    sub     w0, w0, w1, asr #1
    strw    w0, am_my
    bl      am_setEdges
    strw    w20, am_oldloc_x
    strw    w21, am_oldloc_y
2:  // 2. zooming
    ldrw    w0, am_ftom_zoommul
    cmp     w0, #FRACUNIT
    b.eq    5f
    ldrw    w0, am_scale_mtof
    ldrw    w1, am_mtof_zoommul
    fmul    w0, w0, w1
    strw    w0, am_scale_mtof
    bl      am_setFtom
    ldrw    w0, am_scale_mtof
    ldrw    w1, am_min_scale
    cmp     w0, w1
    b.ge    3f
    bl      am_minOutWindowScale
    b       5f
3:  ldrw    w1, am_max_scale
    cmp     w0, w1
    b.le    4f
    bl      am_maxOutWindowScale
    b       5f
4:  bl      am_activateNewScale
5:  // 3. panning
    ldrw    w0, am_paninc_x
    ldrw    w1, am_paninc_y
    orr     w0, w0, w1
    cbz     w0, 9f
    bl      am_changeWindowLoc
9:  fexit

// ================================================================ §3.7 lines
// am_outcode(w0 col, w1 row) -> w0
am_outcode:
    mov     w2, #0
    tbz     w1, #31, 1f
    mov     w2, #OC_TOP
    b       2f
1:  cmp     w1, #F_H
    b.lt    2f
    mov     w2, #OC_BOTTOM
2:  tbz     w0, #31, 3f
    orr     w2, w2, #OC_LEFT
    b       4f
3:  cmp     w0, #F_W
    b.lt    4f
    orr     w2, w2, #OC_RIGHT
4:  mov     w0, w2
    ret

// am_drawMline(w0 ax, w1 ay, w2 bx, w3 by, w4 color)   map coordinates
am_drawMline:
    fenter
    mov     w25, w4
    // 1. outside the window
    ldrw    w5, am_mx
    ldrw    w6, am_my
    ldrw    w7, am_mx2
    ldrw    w8, am_my2
    mov     w23, #0
    mov     w24, #0
    cmp     w1, w8
    b.le    1f
    mov     w23, #OC_TOP
    b       2f
1:  cmp     w1, w6
    b.ge    2f
    mov     w23, #OC_BOTTOM
2:  cmp     w3, w8
    b.le    3f
    mov     w24, #OC_TOP
    b       4f
3:  cmp     w3, w6
    b.ge    4f
    mov     w24, #OC_BOTTOM
4:  tst     w23, w24
    b.ne    .Ldm_out
    cmp     w0, w5
    b.ge    5f
    orr     w23, w23, #OC_LEFT
    b       6f
5:  cmp     w0, w7
    b.le    6f
    orr     w23, w23, #OC_RIGHT
6:  cmp     w2, w5
    b.ge    7f
    orr     w24, w24, #OC_LEFT
    b       8f
7:  cmp     w2, w7
    b.le    8f
    orr     w24, w24, #OC_RIGHT
8:  tst     w23, w24
    b.ne    .Ldm_out
    // 2. to columns and rows
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    mov     w0, w19
    bl      am_cxmtof
    mov     w19, w0
    mov     w0, w20
    bl      am_cymtof
    mov     w20, w0
    mov     w0, w21
    bl      am_cxmtof
    mov     w21, w0
    mov     w0, w22
    bl      am_cymtof
    mov     w22, w0
    mov     w0, w19
    mov     w1, w20
    bl      am_outcode
    mov     w23, w0
    mov     w0, w21
    mov     w1, w22
    bl      am_outcode
    mov     w24, w0
    tst     w23, w24
    b.ne    .Ldm_out
    // 3. cutting
.Ldm_clip:
    orr     w0, w23, w24
    cbz     w0, .Ldm_draw
    cmp     w23, #0
    csel    w26, w23, w24, ne       // outside
    tbz     w26, #3, 1f             // TOP
    sub     w9, w20, w22            // dy = a.y - b.y
    sub     w10, w21, w19           // dx
    mul     w11, w10, w20
    sdiv    w11, w11, w9
    add     w27, w19, w11
    mov     w28, #0
    b       5f
1:  tbz     w26, #2, 2f             // BOTTOM
    sub     w9, w20, w22
    sub     w10, w21, w19
    sub     w11, w20, #F_H
    mul     w11, w10, w11
    sdiv    w11, w11, w9
    add     w27, w19, w11
    mov     w28, #F_H - 1
    b       5f
2:  tbz     w26, #1, 3f             // RIGHT
    sub     w9, w22, w20            // dy = b.y - a.y
    sub     w10, w21, w19           // dx
    mov     w11, #F_W - 1
    sub     w11, w11, w19
    mul     w11, w9, w11
    sdiv    w11, w11, w10
    add     w28, w20, w11
    mov     w27, #F_W - 1
    b       5f
3:  // LEFT
    sub     w9, w22, w20
    sub     w10, w21, w19
    neg     w11, w19
    mul     w11, w9, w11
    sdiv    w11, w11, w10
    add     w28, w20, w11
    mov     w27, #0
5:  cbz     w23, 6f
    mov     w19, w27
    mov     w20, w28
    mov     w0, w19
    mov     w1, w20
    bl      am_outcode
    mov     w23, w0
    b       7f
6:  mov     w21, w27
    mov     w22, w28
    mov     w0, w21
    mov     w1, w22
    bl      am_outcode
    mov     w24, w0
7:  tst     w23, w24
    b.ne    .Ldm_out
    b       .Ldm_clip
.Ldm_draw:
    // 4. pixels (safety: both points must lie in the map area after cutting)
    mov     w0, #F_W
    cmp     w19, w0
    b.hs    .Ldm_out
    cmp     w21, w0
    b.hs    .Ldm_out
    mov     w0, #F_H
    cmp     w20, w0
    b.hs    .Ldm_out
    cmp     w22, w0
    b.hs    .Ldm_out
    adrl    x8, screens
    ldr     x8, [x8]
    sub     w9, w21, w19            // dx
    cmp     w9, #0
    cneg    w10, w9, lt
    lsl     w10, w10, #1            // a
    mov     w11, #1
    cneg    w11, w11, lt            // sx
    sub     w12, w22, w20           // dy
    cmp     w12, #0
    cneg    w13, w12, lt
    lsl     w13, w13, #1            // b
    mov     w14, #1
    cneg    w14, w14, lt            // sy
    mov     w0, w19                 // x
    mov     w1, w20                 // y
    mov     w15, #F_W
    cmp     w10, w13
    b.le    20f
    sub     w2, w13, w10, asr #1    // d = b - a/2
10: madd    w3, w1, w15, w0
    strb    w25, [x8, w3, uxtw]
    cmp     w0, w21
    b.eq    .Ldm_out
    tbnz    w2, #31, 11f
    add     w1, w1, w14
    sub     w2, w2, w10
11: add     w0, w0, w11
    add     w2, w2, w13
    b       10b
20: sub     w2, w10, w13, asr #1    // d = a - b/2
21: madd    w3, w1, w15, w0
    strb    w25, [x8, w3, uxtw]
    cmp     w1, w22
    b.eq    .Ldm_out
    tbnz    w2, #31, 22f
    add     w0, w0, w11
    sub     w2, w2, w13
22: add     w1, w1, w14
    add     w2, w2, w10
    b       21b
.Ldm_out:
    fexit

// am_drawLineCharacter(x0 shape, w1 lines, w2 angle, w3 color, w4 x, w5 y)  (§3.6)
am_drawLineCharacter:
    fenter
    mov     x19, x0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    mov     w23, w4
    mov     w24, w5
    lsr     w0, w21, #ANGLETOFINESHIFT
    adrl    x1, finesine
    ldr     w25, [x1, w0, uxtw #2]  // sine
    add     w0, w0, #2048
    ldr     w26, [x1, w0, uxtw #2]  // cosine
1:  cbz     w20, 9f
    ldr     w0, [x19]
    ldr     w1, [x19, #4]
    bl      .Ldl_point
    mov     w27, w0
    mov     w28, w1
    ldr     w0, [x19, #8]
    ldr     w1, [x19, #12]
    bl      .Ldl_point
    mov     w2, w0
    mov     w3, w1
    mov     w0, w27
    mov     w1, w28
    mov     w4, w22
    bl      am_drawMline
    add     x19, x19, #16
    sub     w20, w20, #1
    b       1b
9:  fexit
// turn (w0, w1) by the angle (unless 0) and add the position
.Ldl_point:
    cbz     w21, 1f
    fmul    w2, w0, w26             // x cos
    fmul    w3, w1, w25             // y sin
    sub     w2, w2, w3
    fmul    w3, w0, w25             // x sin
    fmul    w4, w1, w26             // y cos
    add     w1, w3, w4
    mov     w0, w2
1:  add     w0, w0, w23
    add     w1, w1, w24
    ret

// ================================================================ AM_Drawer  (§3.5)
func AM_Drawer
    fenter
    ldrw    w0, automapactive
    cbz     w0, .Lad_out
    // 1. clear
    adrl    x0, screens
    ldr     x0, [x0]
    mov     w1, #C_BACK
    mov     x2, #F_W*F_H
    bl      memset
    // 2. grid
    ldrw    w0, am_grid
    cbz     w0, 3f
    mov     w26, #128 << 16
    ldrw    w19, am_mx
    ldrw    w0, bmaporgx
    sub     w0, w19, w0
    sdiv    w1, w0, w26
    msub    w0, w1, w26, w0         // remainder, sign of the dividend
    cbz     w0, 1f
    sub     w0, w26, w0
    add     w19, w19, w0
1:  ldrw    w20, am_mx
    ldrw    w0, am_mw
    add     w20, w20, w0            // end
11: cmp     w19, w20
    b.ge    12f
    mov     w0, w19
    ldrw    w1, am_my
    mov     w2, w19
    ldrw    w3, am_mh
    add     w3, w1, w3
    mov     w4, #C_GRID
    bl      am_drawMline
    add     w19, w19, w26
    b       11b
12: ldrw    w19, am_my
    ldrw    w0, bmaporgy
    sub     w0, w19, w0
    sdiv    w1, w0, w26
    msub    w0, w1, w26, w0
    cbz     w0, 2f
    sub     w0, w26, w0
    add     w19, w19, w0
2:  ldrw    w20, am_my
    ldrw    w0, am_mh
    add     w20, w20, w0
21: cmp     w19, w20
    b.ge    3f
    ldrw    w0, am_mx
    mov     w1, w19
    ldrw    w2, am_mw
    add     w2, w0, w2
    mov     w3, w19
    mov     w4, #C_GRID
    bl      am_drawMline
    add     w19, w19, w26
    b       21b
3:  // 3. lines of the level
    ldrw    x19, lines
    ldrw    w20, numlines
    ldrw    w21, am_cheating
    ldrw    x0, am_plr
    ldr     w22, [x0, #PL_POWERS + 4*pw_allmap]
4:  cbz     w20, 5f
    ldrsh   w23, [x19, #LN_FLAGS]
    cbnz    w21, 41f
    tst     w23, #ML_MAPPED
    b.ne    40f
    // not seen yet
    cbz     w22, 49f
    tst     w23, #ML_DONTDRAW
    b.ne    49f
    mov     w4, #C_ALLMAP
    b       48f
40: tst     w23, #ML_DONTDRAW
    b.ne    49f
41: ldr     x1, [x19, #LN_BACKSECTOR]
    mov     w4, #C_WALL
    cbz     x1, 48f
    ldrsh   w2, [x19, #LN_SPECIAL]
    mov     w4, #C_TELE
    cmp     w2, #39
    b.eq    48f
    mov     w4, #C_WALL
    tst     w23, #ML_SECRET
    b.ne    48f
    ldr     x2, [x19, #LN_FRONTSECTOR]
    ldr     w5, [x1, #SEC_FLOORHEIGHT]
    ldr     w6, [x2, #SEC_FLOORHEIGHT]
    mov     w4, #C_FDWALL
    cmp     w5, w6
    b.ne    48f
    ldr     w5, [x1, #SEC_CEILINGHEIGHT]
    ldr     w6, [x2, #SEC_CEILINGHEIGHT]
    mov     w4, #C_CDWALL
    cmp     w5, w6
    b.ne    48f
    cbz     w21, 49f
    mov     w4, #C_TSWALL
48: ldr     x5, [x19, #LN_V1]
    ldr     x6, [x19, #LN_V2]
    ldr     w0, [x5, #VX_X]
    ldr     w1, [x5, #VX_Y]
    ldr     w2, [x6, #VX_X]
    ldr     w3, [x6, #VX_Y]
    bl      am_drawMline
49: add     x19, x19, #LINE_SIZE
    sub     w20, w20, #1
    b       4b
5:  // 4. players
    ldrw    w0, netgame
    cbnz    w0, 51f
    ldrw    x0, am_plr
    ldr     x5, [x0, #PL_MO]
    adrl    x0, .Lam_arrow
    mov     w1, #7
    ldrw    w2, am_cheating
    cbz     w2, 50f
    adrl    x0, .Lam_cheatarrow
    mov     w1, #16
50: ldr     w2, [x5, #MO_ANGLE]
    mov     w3, #C_WHITE
    ldr     w4, [x5, #MO_X]
    ldr     w5, [x5, #MO_Y]
    bl      am_drawLineCharacter
    b       6f
51: mov     w19, #0
52: adrl    x20, players
    mov     w0, #PLAYER_SIZE
    umaddl  x20, w19, w0, x20
    ldrw    w0, deathmatch
    cbz     w0, 53f
    ldrw    w0, singledemo
    cbnz    w0, 53f
    ldrw    x0, am_plr
    cmp     x0, x20
    b.ne    55f
53: adrl    x0, playeringame
    ldr     w0, [x0, w19, uxtw #2]
    cbz     w0, 55f
    adrl    x0, .Lam_theircolors
    ldr     w3, [x0, w19, uxtw #2]
    ldr     w0, [x20, #PL_POWERS + 4*pw_invisibility]
    cbz     w0, 54f
    mov     w3, #C_INVIS
54: ldr     x5, [x20, #PL_MO]
    adrl    x0, .Lam_arrow
    mov     w1, #7
    ldr     w2, [x5, #MO_ANGLE]
    ldr     w4, [x5, #MO_X]
    ldr     w5, [x5, #MO_Y]
    bl      am_drawLineCharacter
55: add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lo    52b
6:  // 5. objects with cheat state 2
    ldrw    w0, am_cheating
    cmp     w0, #2
    b.ne    7f
    ldrw    x19, sectors
    ldrw    w20, numsectors
61: cbz     w20, 7f
    ldr     x21, [x19, #SEC_THINGLIST]
62: cbz     x21, 63f
    adrl    x0, .Lam_thing
    mov     w1, #3
    ldr     w2, [x21, #MO_ANGLE]
    mov     w3, #C_THING
    ldr     w4, [x21, #MO_X]
    ldr     w5, [x21, #MO_Y]
    bl      am_drawLineCharacter
    ldr     x21, [x21, #MO_SNEXT]
    b       62b
63: add     x19, x19, #SECTOR_SIZE
    sub     w20, w20, #1
    b       61b
7:  // 6. crosshair
    adrl    x0, screens
    ldr     x0, [x0]
    mov     w1, #C_XHAIR
    mov     x2, #(F_W*(F_H+1))/2
    strb    w1, [x0, x2]
    // 7. marks
    mov     w19, #0
71: adrl    x0, am_marks
    add     x0, x0, w19, uxtw #3
    ldr     w20, [x0]
    ldr     w21, [x0, #4]
    cmn     w20, #1
    b.eq    72f
    mov     w0, w20
    bl      am_cxmtof
    mov     w20, w0
    mov     w0, w21
    bl      am_cymtof
    mov     w21, w0
    tbnz    w20, #31, 72f
    cmp     w20, #F_W - 5
    b.gt    72f
    tbnz    w21, #31, 72f
    cmp     w21, #F_H - 6
    b.gt    72f
    adrl    x0, am_markpics
    ldr     x3, [x0, w19, uxtw #3]
    mov     w0, w20
    mov     w1, w21
    mov     w2, #0
    bl      V_DrawPatch
72: add     w19, w19, #1
    cmp     w19, #AM_NUMMARKS
    b.lo    71b
.Lad_out:
    fexit

// ================================================================ data
    .section .rodata
    .balign 4
.Lam_arrow:
    .word -1048576, 0, 1198372, 0
    .word 1198372, 0, 599186, 299593
    .word 1198372, 0, 599186, -299593
    .word -1048576, 0, -1348168, 299593
    .word -1048576, 0, -1348168, -299593
    .word -748983, 0, -1048576, 299593
    .word -748983, 0, -1048576, -299593
.Lam_cheatarrow:
    .word -1048576, 0, 1198372, 0
    .word 1198372, 0, 599186, 199728
    .word 1198372, 0, 599186, -199728
    .word -1048576, 0, -1348168, 199728
    .word -1048576, 0, -1348168, -199728
    .word -748983, 0, -1048576, 199728
    .word -748983, 0, -1048576, -199728
    .word -599186, 0, -599186, -199728
    .word -599186, -199728, -399458, -199728
    .word -399458, -199728, -399458, 299593
    .word -199728, 0, -199728, -199728
    .word -199728, -199728, 0, -199728
    .word 0, -199728, 0, 299593
    .word 199728, 299593, 199728, -171196
    .word 199728, -171196, 237177, -208645
    .word 237177, -208645, 319565, -171196
.Lam_thing:
    .word -524288, -734000, 1048576, 0
    .word 1048576, 0, -524288, 734000
    .word -524288, 734000, -524288, -734000
.Lam_theircolors:
    .word 112, 96, 64, 176
.Lam_f_mark:    .asciz "AMMNUM%d"
.Lam_f_marked:  .asciz "%s %d"

    .data
    .balign 8
am_plr:             .quad 0
am_markpics:        .space 8*AM_NUMMARKS
am_marks:           .space 8*AM_NUMMARKS    // x, y; x = -1: not set
am_chs_iddt:        .quad 0
am_ev_enter:        .word ev_keyup, AM_MSGENTERED, 0, 0
am_ev_exit:         .word ev_keydown, 0, 0, 0
am_namebuf:         .space 16
am_msgbuf:          .space 96
    .balign 4
    .global automapactive
automapactive:      .word 0
am_stopped:         .word 1
am_lastlevel:       .word -1
am_lastepisode:     .word -1
am_picsloaded:      .word 0
am_followplayer:    .word 1
am_grid:            .word 0
am_cheating:        .word 0
am_bigstate:        .word 0
am_markpointnum:    .word 0
am_mx:              .word 0
am_my:              .word 0
am_mw:              .word 0
am_mh:              .word 0
am_mx2:             .word 0
am_my2:             .word 0
am_old_mx:          .word 0
am_old_my:          .word 0
am_old_mw:          .word 0
am_old_mh:          .word 0
am_scale_mtof:      .word 0
am_scale_ftom:      .word 0
am_min_scale:       .word 0
am_max_scale:       .word 0
am_min_x:           .word 0
am_min_y:           .word 0
am_max_x:           .word 0
am_max_y:           .word 0
am_paninc_x:        .word 0
am_paninc_y:        .word 0
am_mtof_zoommul:    .word FRACUNIT
am_ftom_zoommul:    .word FRACUNIT
am_oldloc_x:        .word MAXINT
am_oldloc_y:        .word 0
