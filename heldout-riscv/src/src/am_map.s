# am_map.s - automap (spec 10 §3)
.include "defs.inc"

.equ F_W, 320
.equ F_H, 168
.equ AM_NUMMARKS, 10
.equ M_ZOOMIN, 66846
.equ M_ZOOMOUT, 64250
.equ C_BACKGROUND, 0
.equ C_GRID, 104
.equ C_WALL, 176
.equ C_SECRETDOOR, 184
.equ C_FDWALL, 64
.equ C_CDWALL, 231
.equ C_TSWALL, 96
.equ C_POWERUP, 99
.equ C_PLAYER, 209
.equ C_THING, 112
.equ C_XHAIR, 96

.section .rodata
.balign 4
am_arrow:                       # 7 lines: ax, ay, bx, by
    .word -1048576, 0, 1198372, 0
    .word 1198372, 0, 599186, 299593
    .word 1198372, 0, 599186, -299593
    .word -1048576, 0, -1348168, 299593
    .word -1048576, 0, -1348168, -299593
    .word -748983, 0, -1048576, 299593
    .word -748983, 0, -1048576, -299593
am_cheatarrow:                  # 16 lines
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
am_triangle:                    # 3 lines (already scaled by 16)
    .word -524288, -734000, 1048576, 0
    .word 1048576, 0, -524288, 734000
    .word -524288, 734000, -524288, -734000
am_playercolors: .word 112, 96, 64, 176
am_markfmt: .asciz "%s %d"
am_marknamet: .asciz "AMMNUM0"

.section .data
.balign 8
.globl automapactive
automapactive:  .word 0
am_cheating:    .word 0
am_grid:        .word 0
am_follow:      .word 1
am_bigstate:    .word 0
am_stopped:     .word 1
am_lastlevel:   .word -1
am_lastepisode: .word -1
am_mx:          .word 0
am_my:          .word 0
am_mw:          .word 0
am_mh:          .word 0
am_mx2:         .word 0
am_my2:         .word 0
am_oldmx:       .word 0
am_oldmy:       .word 0
am_oldmw:       .word 0
am_oldmh:       .word 0
am_minx:        .word 0
am_miny:        .word 0
am_maxx:        .word 0
am_maxy:        .word 0
am_minscale:    .word 0
am_maxscale:    .word 0
am_scalemtof:   .word 0
am_scaleftom:   .word 0
am_panx:        .word 0
am_pany:        .word 0
am_mtofzoom:    .word FRACUNIT
am_ftomzoom:    .word FRACUNIT
am_oldlocx:     .word 0
am_oldlocy:     .word 0
am_marknum:     .word 0
am_marks:       .word -1,0,-1,0,-1,0,-1,0,-1,0,-1,0,-1,0,-1,0,-1,0,-1,0
am_marksloaded: .word 0
.balign 8
am_plr:         .dword 0
am_namebuf:     .asciz "AMMNUM0"

.section .bss
.balign 8
am_marknums:    .space 10*8
am_msgbuf:      .space 96

.section .text

# helper macros: load/store word globals
.macro LDW rd, sym
    la \rd, \sym
    lw \rd, 0(\rd)
.endm
.macro STW rs, sym, tmp
    la \tmp, \sym
    sw \rs, 0(\tmp)
.endm

# am_ftom(a0 = pixels) -> FixedMul(a0 << 16, scale_ftom)
am_ftom:
    slliw a0, a0, 16
    LDW t0, am_scaleftom
    FIXMUL a0, a0, t0
    ret

# am_mtof(a0 = units) -> FixedMul(a0, scale_mtof) >> 16
am_mtof:
    LDW t0, am_scalemtof
    FIXMUL a0, a0, t0
    sraiw a0, a0, 16
    ret

# half(x) toward zero, as C x/2
.macro HALF rd, rs
    srliw a7, \rs, 31          # (a7 is scratch)
    addw \rd, a7, \rs
    sraiw \rd, \rd, 1
.endm

# am_setx2: m_x2 = m_x + m_w, m_y2 = m_y + m_h
am_setx2:
    LDW t0, am_mx
    LDW t1, am_mw
    addw t0, t0, t1
    STW t0, am_mx2, t2
    LDW t0, am_my
    LDW t1, am_mh
    addw t0, t0, t1
    STW t0, am_my2, t2
    ret

am_activateNewScale:
    FENTER 2
    LDW s0, am_mw
    HALF t1, s0
    LDW t0, am_mx
    addw t0, t0, t1
    STW t0, am_mx, t2
    LDW s0, am_mh
    HALF t1, s0
    LDW t0, am_my
    addw t0, t0, t1
    STW t0, am_my, t2
    li a0, F_W
    call am_ftom
    STW a0, am_mw, t0
    mv s0, a0
    li a0, F_H
    call am_ftom
    STW a0, am_mh, t0
    HALF t1, s0
    LDW t0, am_mx
    subw t0, t0, t1
    STW t0, am_mx, t2
    HALF t1, a0
    LDW t0, am_my
    subw t0, t0, t1
    STW t0, am_my, t2
    call am_setx2
    FLEAVE 2

# am_setscale(a0 = scale_mtof): set scale and its inverse
am_setscale:
    addi sp, sp, -16
    sd ra, 0(sp)
    STW a0, am_scalemtof, t0
    mv a1, a0
    li a0, FRACUNIT
    call FixedDiv
    STW a0, am_scaleftom, t0
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

am_minOutWindowScale:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW a0, am_minscale
    call am_setscale
    call am_activateNewScale
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

am_maxOutWindowScale:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW a0, am_maxscale
    call am_setscale
    call am_activateNewScale
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

am_changeWindowLoc:
    LDW t0, am_panx
    LDW t1, am_pany
    or t2, t0, t1
    beqz t2, 1f
    STW zero, am_follow, t2
    li t2, MAXINT
    STW t2, am_oldlocx, t3
1:  LDW t2, am_mx
    addw t2, t2, t0
    LDW t3, am_my
    addw t3, t3, t1
    LDW t4, am_mw
    HALF t4, t4
    LDW t5, am_mh
    HALF t5, t5
    addw t6, t2, t4             # center x
    LDW a0, am_maxx
    ble t6, a0, 2f
    subw t2, a0, t4
    j 3f
2:  LDW a0, am_minx
    bge t6, a0, 3f
    subw t2, a0, t4
3:  addw t6, t3, t5
    LDW a0, am_maxy
    ble t6, a0, 4f
    subw t3, a0, t5
    j 5f
4:  LDW a0, am_miny
    bge t6, a0, 5f
    subw t3, a0, t5
5:  STW t2, am_mx, a0
    STW t3, am_my, a0
    j am_setx2

am_doFollowPlayer:
    FENTER 3
    la t0, am_plr
    ld t0, 0(t0)
    ld s0, PL_MO(t0)
    lw t1, MO_X(s0)
    lw t2, MO_Y(s0)
    LDW t3, am_oldlocx
    LDW t4, am_oldlocy
    bne t1, t3, 1f
    beq t2, t4, 9f
1:  lw a0, MO_X(s0)
    call am_mtof
    call am_ftom
    LDW t1, am_mw
    HALF t1, t1
    subw a0, a0, t1
    STW a0, am_mx, t0
    lw a0, MO_Y(s0)
    call am_mtof
    call am_ftom
    LDW t1, am_mh
    HALF t1, t1
    subw a0, a0, t1
    STW a0, am_my, t0
    call am_setx2
    lw t1, MO_X(s0)
    STW t1, am_oldlocx, t0
    lw t1, MO_Y(s0)
    STW t1, am_oldlocy, t0
9:  FLEAVE 3

am_changeWindowScale:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW a0, am_scalemtof
    LDW t1, am_mtofzoom
    FIXMUL a0, a0, t1
    call am_setscale
    LDW a0, am_scalemtof
    LDW t1, am_minscale
    bge a0, t1, 1f
    call am_minOutWindowScale
    j 9f
1:  LDW t1, am_maxscale
    ble a0, t1, 2f
    call am_maxOutWindowScale
    j 9f
2:  call am_activateNewScale
9:  ld ra, 0(sp)
    addi sp, sp, 16
    ret

am_saveScaleAndLoc:
    LDW t0, am_mx
    STW t0, am_oldmx, t1
    LDW t0, am_my
    STW t0, am_oldmy, t1
    LDW t0, am_mw
    STW t0, am_oldmw, t1
    LDW t0, am_mh
    STW t0, am_oldmh, t1
    ret

am_restoreScaleAndLoc:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW t0, am_oldmw
    STW t0, am_mw, t1
    LDW t0, am_oldmh
    STW t0, am_mh, t1
    LDW t0, am_follow
    bnez t0, 1f
    LDW t0, am_oldmx
    STW t0, am_mx, t1
    LDW t0, am_oldmy
    STW t0, am_my, t1
    j 2f
1:  la t0, am_plr
    ld t0, 0(t0)
    ld t0, PL_MO(t0)
    lw t1, MO_X(t0)
    LDW t2, am_mw
    HALF t2, t2
    subw t1, t1, t2
    STW t1, am_mx, t3
    lw t1, MO_Y(t0)
    LDW t2, am_mh
    HALF t2, t2
    subw t1, t1, t2
    STW t1, am_my, t3
2:  call am_setx2
    li a0, F_W << 16
    LDW a1, am_mw
    call FixedDiv
    call am_setscale
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

am_clearMarks:
    la t0, am_marks
    li t1, -1
    li t2, AM_NUMMARKS
1:  sw t1, 0(t0)
    addi t0, t0, 8
    addi t2, t2, -1
    bnez t2, 1b
    STW zero, am_marknum, t0
    ret

am_findMinMaxBoundaries:
    FENTER 2
    li t0, MAXINT               # min x
    li t1, MAXINT               # min y
    li t2, -MAXINT              # max x
    li t3, -MAXINT              # max y
    LDW t4, numvertexes
    la t5, vertexes
    ld t5, 0(t5)
1:  blez t4, 6f
    lw t6, VX_X(t5)
    bge t6, t0, 2f
    mv t0, t6
    j 3f
2:  ble t6, t2, 3f
    mv t2, t6
3:  lw t6, VX_Y(t5)
    bge t6, t1, 4f
    mv t1, t6
    j 5f
4:  ble t6, t3, 5f
    mv t3, t6
5:  addi t5, t5, SIZEOF_VERTEX
    addi t4, t4, -1
    j 1b
6:  STW t0, am_minx, t6
    STW t1, am_miny, t6
    STW t2, am_maxx, t6
    STW t3, am_maxy, t6
    subw s0, t3, t1             # max_h
    subw a1, t2, t0             # max_w
    li a0, F_W << 16
    call FixedDiv
    mv s1, a0
    li a0, F_H << 16
    mv a1, s0
    call FixedDiv
    ble s1, a0, 7f
    mv s1, a0
7:  STW s1, am_minscale, t0
    li a0, F_H << 16
    li a1, 32 << 16
    call FixedDiv
    STW a0, am_maxscale, t0
    FLEAVE 2

am_levelInit:
    FENTER 1
    call am_clearMarks
    call am_findMinMaxBoundaries
    LDW a0, am_minscale
    li a1, 45875
    call FixedDiv
    LDW t0, am_maxscale
    ble a0, t0, 1f
    LDW a0, am_minscale
1:  call am_setscale
    FLEAVE 1

am_initVariables:
    FENTER 2
    li t0, 1
    STW t0, automapactive, t1
    li t0, MAXINT
    STW t0, am_oldlocx, t1
    STW zero, am_panx, t1
    STW zero, am_pany, t1
    li t0, FRACUNIT
    STW t0, am_mtofzoom, t1
    STW t0, am_ftomzoom, t1
    li a0, F_W
    call am_ftom
    STW a0, am_mw, t0
    li a0, F_H
    call am_ftom
    STW a0, am_mh, t0
    # player to center on
    LDW t0, consoleplayer
    la t1, playeringame
    slli t2, t0, 2
    add t2, t2, t1
    lw t2, 0(t2)
    bnez t2, 2f
    li t0, 0
1:  slli t2, t0, 2
    add t2, t2, t1
    lw t2, 0(t2)
    bnez t2, 2f
    addi t0, t0, 1
    li t2, MAXPLAYERS
    blt t0, t2, 1b
2:  li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    la t1, am_plr
    sd t0, 0(t1)
    ld t0, PL_MO(t0)
    lw t1, MO_X(t0)
    LDW t2, am_mw
    HALF t2, t2
    subw t1, t1, t2
    STW t1, am_mx, t3
    lw t1, MO_Y(t0)
    LDW t2, am_mh
    HALF t2, t2
    subw t1, t1, t2
    STW t1, am_my, t3
    call am_changeWindowLoc
    call am_saveScaleAndLoc
    li t0, 1
    STW t0, st_firsttime, t1    # the status bar is drawn completely
    FLEAVE 2

am_loadPics:
    FENTER 2
    LDW t0, am_marksloaded
    bnez t0, 9f
    li s0, 0
1:  la a0, am_namebuf
    addi t0, s0, '0'
    sb t0, 6(a0)
    call W_CacheLumpName
    la t0, am_marknums
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    addi s0, s0, 1
    li t0, 10
    blt s0, t0, 1b
    li t0, 1
    STW t0, am_marksloaded, t1
9:  FLEAVE 2

# ---------------------------------------------------------------- AM_Stop / AM_Start
.globl AM_Stop
AM_Stop:
    addi sp, sp, -16
    sd ra, 0(sp)
    STW zero, automapactive, t0
    li a0, 0                    # closing feeds the cheats a key 0 (10 §3.2)
    call st_cheatkey
    li t0, 1
    STW t0, am_stopped, t1
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

.globl AM_Start
AM_Start:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW t0, am_stopped
    bnez t0, 1f
    call AM_Stop
1:  STW zero, am_stopped, t0
    LDW t0, am_lastlevel
    LDW t1, gamemap
    bne t0, t1, 2f
    LDW t0, am_lastepisode
    LDW t2, gameepisode
    beq t0, t2, 3f
2:  call am_levelInit
    LDW t1, gamemap
    STW t1, am_lastlevel, t0
    LDW t1, gameepisode
    STW t1, am_lastepisode, t0
3:  call am_initVariables
    call am_loadPics
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

# am_setmsg(a0 = text pointer) -> plr->message
am_setmsg:
    la t0, am_plr
    ld t0, 0(t0)
    sd a0, PL_MESSAGE(t0)
    ret
.macro AMMSG txt
    la t0, textptrs
    ld a0, (\txt)*8(t0)
    call am_setmsg
.endm

# ---------------------------------------------------------------- AM_Responder
.globl AM_Responder
AM_Responder:
    FENTER 3
    lw s0, EVT_TYPE(a0)
    lw s1, EVT_DATA1(a0)
    LDW t0, automapactive
    bnez t0, 10f
    # closed: Tab opens
    bnez s0, 90f
    li t0, KEY_TAB
    bne s1, t0, 90f
    call AM_Start
    STW zero, viewactive, t0
    j 91f
10: li t0, EV_KEYDOWN
    bne s0, t0, 60f
    li s2, 1                    # rc
    LDW t3, am_follow
    li t0, KEY_RIGHTARROW
    bne s1, t0, 11f
    bnez t3, 19f
    li a0, 4
    call am_ftom
    STW a0, am_panx, t0
    j 50f
11: li t0, KEY_LEFTARROW
    bne s1, t0, 12f
    bnez t3, 19f
    li a0, 4
    call am_ftom
    negw a0, a0
    STW a0, am_panx, t0
    j 50f
12: li t0, KEY_UPARROW
    bne s1, t0, 13f
    bnez t3, 19f
    li a0, 4
    call am_ftom
    STW a0, am_pany, t0
    j 50f
13: li t0, KEY_DOWNARROW
    bne s1, t0, 14f
    bnez t3, 19f
    li a0, 4
    call am_ftom
    negw a0, a0
    STW a0, am_pany, t0
    j 50f
19: li s2, 0
    j 50f
14: li t0, '-'
    bne s1, t0, 15f
    li t1, M_ZOOMOUT
    STW t1, am_mtofzoom, t0
    li t1, M_ZOOMIN
    STW t1, am_ftomzoom, t0
    j 50f
15: li t0, '='
    bne s1, t0, 16f
    li t1, M_ZOOMIN
    STW t1, am_mtofzoom, t0
    li t1, M_ZOOMOUT
    STW t1, am_ftomzoom, t0
    j 50f
16: li t0, KEY_TAB
    bne s1, t0, 17f
    STW zero, am_bigstate, t0
    li t1, 1
    STW t1, viewactive, t0
    call AM_Stop
    j 50f
17: li t0, '0'
    bne s1, t0, 18f
    LDW t1, am_bigstate
    seqz t1, t1
    STW t1, am_bigstate, t0
    beqz t1, 171f
    call am_saveScaleAndLoc
    call am_minOutWindowScale
    j 50f
171: call am_restoreScaleAndLoc
    j 50f
18: li t0, 'f'
    bne s1, t0, 20f
    LDW t1, am_follow
    seqz t1, t1
    STW t1, am_follow, t0
    li t2, MAXINT
    STW t2, am_oldlocx, t0
    beqz t1, 181f
    AMMSG TXT_FOLLOW_MODE_ON
    j 50f
181: AMMSG TXT_FOLLOW_MODE_OFF
    j 50f
20: li t0, 'g'
    bne s1, t0, 21f
    LDW t1, am_grid
    seqz t1, t1
    STW t1, am_grid, t0
    beqz t1, 201f
    AMMSG TXT_GRID_ON
    j 50f
201: AMMSG TXT_GRID_OFF
    j 50f
21: li t0, 'm'
    bne s1, t0, 22f
    la a0, am_msgbuf
    la a1, am_markfmt
    la t0, textptrs
    ld a2, TXT_MARKED_SPOT*8(t0)
    LDW a3, am_marknum
    call hu_sprintf
    la a0, am_msgbuf
    call am_setmsg
    # add mark at the center of the window
    LDW t0, am_marknum
    la t1, am_marks
    slli t2, t0, 3
    add t1, t1, t2
    LDW t2, am_mw
    HALF t2, t2
    LDW t3, am_mx
    addw t3, t3, t2
    sw t3, 0(t1)
    LDW t2, am_mh
    HALF t2, t2
    LDW t3, am_my
    addw t3, t3, t2
    sw t3, 4(t1)
    addiw t0, t0, 1
    li t1, AM_NUMMARKS
    remw t0, t0, t1
    STW t0, am_marknum, t1
    j 50f
22: li t0, 'c'
    bne s1, t0, 23f
    call am_clearMarks
    AMMSG TXT_MARKS_CLEARED
    j 50f
23: li s2, 0
50: # the map cheat
    LDW t0, deathmatch
    bnez t0, 59f
    li a0, CHEAT_MAP_CHEAT
    mv a1, s1
    call st_checkcheat
    beqz a0, 59f
    li s2, 0
    LDW t0, am_cheating
    addiw t0, t0, 1
    li t1, 3
    remw t0, t0, t1
    STW t0, am_cheating, t1
59: mv a0, s2
    FLEAVE 3
60: # key up
    li t0, EV_KEYUP
    bne s0, t0, 90f
    LDW t3, am_follow
    li t0, KEY_RIGHTARROW
    beq s1, t0, 61f
    li t0, KEY_LEFTARROW
    beq s1, t0, 61f
    li t0, KEY_UPARROW
    beq s1, t0, 62f
    li t0, KEY_DOWNARROW
    beq s1, t0, 62f
    li t0, '-'
    beq s1, t0, 63f
    li t0, '='
    beq s1, t0, 63f
    j 90f
61: bnez t3, 90f
    STW zero, am_panx, t0
    j 90f
62: bnez t3, 90f
    STW zero, am_pany, t0
    j 90f
63: li t1, FRACUNIT
    STW t1, am_mtofzoom, t0
    STW t1, am_ftomzoom, t0
90: li a0, 0
    FLEAVE 3
91: li a0, 1
    FLEAVE 3

# ---------------------------------------------------------------- AM_Ticker
.globl AM_Ticker
AM_Ticker:
    addi sp, sp, -16
    sd ra, 0(sp)
    LDW t0, automapactive
    beqz t0, 9f
    LDW t0, am_follow
    beqz t0, 1f
    call am_doFollowPlayer
1:  LDW t0, am_ftomzoom
    li t1, FRACUNIT
    beq t0, t1, 2f
    call am_changeWindowScale
2:  LDW t0, am_panx
    LDW t1, am_pany
    or t0, t0, t1
    beqz t0, 9f
    call am_changeWindowLoc
9:  ld ra, 0(sp)
    addi sp, sp, 16
    ret

# ---------------------------------------------------------------- lines
# am_outcode(a0 = x, a1 = y) -> a0 outcode (1 left, 2 right, 4 bottom, 8 top)
.macro OUTCODE rd, rx, ry, tmp
    li \rd, 0
    bgez \ry, 1001f
    li \rd, 8
    j 1002f
1001: li \tmp, F_H
    blt \ry, \tmp, 1002f
    li \rd, 4
1002: bgez \rx, 1003f
    ori \rd, \rd, 1
    j 1004f
1003: li \tmp, F_W
    blt \rx, \tmp, 1004f
    ori \rd, \rd, 2
1004:
.endm

# am_drawMline(a0 = ax, a1 = ay, a2 = bx, a3 = by, a4 = color): clip and draw
am_drawMline:
    FENTER 8
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    mv s4, a4
    LDW t0, am_mx
    LDW t1, am_my
    LDW t2, am_mx2
    LDW t3, am_my2
    li s5, 0
    li s6, 0
    ble s1, t3, 1f
    li s5, 8
    j 2f
1:  bge s1, t1, 2f
    li s5, 4
2:  ble s3, t3, 3f
    li s6, 8
    j 4f
3:  bge s3, t1, 4f
    li s6, 4
4:  and t4, s5, s6
    bnez t4, 99f
    bge s0, t0, 5f
    ori s5, s5, 1
    j 6f
5:  ble s0, t2, 6f
    ori s5, s5, 2
6:  bge s2, t0, 7f
    ori s6, s6, 1
    j 8f
7:  ble s2, t2, 8f
    ori s6, s6, 2
8:  and t4, s5, s6
    bnez t4, 99f
    # to frame buffer coordinates
    LDW t0, am_mx
    subw a0, s0, t0
    call am_mtof
    mv s0, a0
    LDW t0, am_mx
    subw a0, s2, t0
    call am_mtof
    mv s2, a0
    LDW t0, am_my
    subw a0, s1, t0
    call am_mtof
    li t1, F_H
    subw s1, t1, a0
    LDW t0, am_my
    subw a0, s3, t0
    call am_mtof
    li t1, F_H
    subw s3, t1, a0
    OUTCODE s5, s0, s1, t0
    OUTCODE s6, s2, s3, t0
    and t4, s5, s6
    bnez t4, 99f
10: or t4, s5, s6
    beqz t4, 30f
    mv s7, s5                   # outside
    bnez s5, 11f
    mv s7, s6
11: andi t4, s7, 8
    beqz t4, 12f
    subw t1, s1, s3             # dy
    subw t2, s2, s0             # dx
    mulw t3, t2, s1
    divw t3, t3, t1
    addw a0, s0, t3
    li a1, 0
    j 20f
12: andi t4, s7, 4
    beqz t4, 13f
    subw t1, s1, s3
    subw t2, s2, s0
    addiw t5, s1, -F_H
    mulw t3, t2, t5
    divw t3, t3, t1
    addw a0, s0, t3
    li a1, F_H-1
    j 20f
13: andi t4, s7, 2
    beqz t4, 14f
    subw t1, s3, s1             # dy
    subw t2, s2, s0             # dx
    li t5, F_W-1
    subw t5, t5, s0
    mulw t3, t1, t5
    divw t3, t3, t2
    addw a1, s1, t3
    li a0, F_W-1
    j 20f
14: subw t1, s3, s1
    subw t2, s2, s0
    negw t5, s0
    mulw t3, t1, t5
    divw t3, t3, t2
    addw a1, s1, t3
    li a0, 0
20: bne s7, s5, 21f
    mv s0, a0
    mv s1, a1
    OUTCODE s5, s0, s1, t0
    j 22f
21: mv s2, a0
    mv s3, a1
    OUTCODE s6, s2, s3, t0
22: and t4, s5, s6
    bnez t4, 99f
    j 10b
30: # Bresenham (10 §3.7 step 4)
    li t0, F_W
    bgeu s0, t0, 99f
    bgeu s2, t0, 99f
    li t0, F_H
    bgeu s1, t0, 99f
    bgeu s3, t0, 99f
    subw t0, s2, s0             # dx
    li t2, 1                    # sx
    bgez t0, 31f
    negw t0, t0
    li t2, -1
31: slliw t0, t0, 1             # ax
    subw t1, s3, s1             # dy
    li t3, 1                    # sy
    bgez t1, 32f
    negw t1, t1
    li t3, -1
32: slliw t1, t1, 1             # ay
    mv t4, s0                   # x
    mv t5, s1                   # y
    la a5, screen0
    li a6, SCREENWIDTH
    ble t0, t1, 40f
    sraiw t6, t0, 1
    subw t6, t1, t6             # d = ay - ax/2
33: mul a7, t5, a6
    add a7, a7, t4
    add a7, a7, a5
    sb s4, 0(a7)
    beq t4, s2, 99f
    bltz t6, 34f
    add t5, t5, t3
    subw t6, t6, t0
34: add t4, t4, t2
    addw t6, t6, t1
    j 33b
40: sraiw t6, t1, 1
    subw t6, t0, t6             # d = ax - ay/2
41: mul a7, t5, a6
    add a7, a7, t4
    add a7, a7, a5
    sb s4, 0(a7)
    beq t5, s3, 99f
    bltz t6, 42f
    add t4, t4, t2
    subw t6, t6, t1
42: add t5, t5, t3
    addw t6, t6, t0
    j 41b
99: FLEAVE 8

# am_drawLineCharacter(a0 = table, a1 = lines, a2 = angle, a3 = color, a4 = x, a5 = y)
am_drawLineCharacter:
    FENTER 12
    mv s0, a0
    mv s1, a1
    mv s3, a3
    mv s4, a4
    mv s5, a5
    mv s2, a2
    beqz a2, 1f
    srliw t0, a2, ANGLETOFINESHIFT
    slli t0, t0, 2
    la t1, finesine
    add t1, t1, t0
    lw s6, 0(t1)                # sine
    li t2, 2048*4
    add t1, t1, t2
    lw s7, 0(t1)                # cosine
1:  blez s1, 9f
    lw s8, 0(s0)
    lw s9, 4(s0)
    lw s10, 8(s0)
    lw s11, 12(s0)
    beqz s2, 2f
    # rotate a
    FIXMUL t0, s8, s7
    FIXMUL t1, s9, s6
    subw t0, t0, t1
    FIXMUL t2, s8, s6
    FIXMUL t3, s9, s7
    addw s9, t2, t3
    mv s8, t0
    # rotate b
    FIXMUL t0, s10, s7
    FIXMUL t1, s11, s6
    subw t0, t0, t1
    FIXMUL t2, s10, s6
    FIXMUL t3, s11, s7
    addw s11, t2, t3
    mv s10, t0
2:  addw a0, s8, s4
    addw a1, s9, s5
    addw a2, s10, s4
    addw a3, s11, s5
    mv a4, s3
    call am_drawMline
    addi s0, s0, 16
    addi s1, s1, -1
    j 1b
9:  FLEAVE 12

# ---------------------------------------------------------------- AM_Drawer
.globl AM_Drawer
AM_Drawer:
    FENTER 6
    LDW t0, automapactive
    beqz t0, 99f
    la a0, screen0
    li a1, C_BACKGROUND
    li a2, F_W*F_H
    call memset
    # ---- grid
    LDW t0, am_grid
    beqz t0, 20f
    LDW s0, am_mx               # start
    LDW t1, bmaporgx
    subw t1, s0, t1
    li t2, MAPBLOCKUNITS << FRACBITS
    remw t1, t1, t2
    beqz t1, 1f
    subw t1, t2, t1
    addw s0, s0, t1
1:  LDW s1, am_mx
    LDW t0, am_mw
    addw s1, s1, t0             # end
2:  bge s0, s1, 3f
    mv a0, s0
    LDW a1, am_my
    mv a2, s0
    LDW a3, am_mh
    addw a3, a3, a1
    li a4, C_GRID
    call am_drawMline
    li t2, MAPBLOCKUNITS << FRACBITS
    addw s0, s0, t2
    j 2b
3:  LDW s0, am_my
    LDW t1, bmaporgy
    subw t1, s0, t1
    li t2, MAPBLOCKUNITS << FRACBITS
    remw t1, t1, t2
    beqz t1, 4f
    subw t1, t2, t1
    addw s0, s0, t1
4:  LDW s1, am_my
    LDW t0, am_mh
    addw s1, s1, t0
5:  bge s0, s1, 20f
    LDW a0, am_mx
    mv a1, s0
    LDW a2, am_mw
    addw a2, a2, a0
    mv a3, s0
    li a4, C_GRID
    call am_drawMline
    li t2, MAPBLOCKUNITS << FRACBITS
    addw s0, s0, t2
    j 5b
20: # ---- walls
    la t0, lines
    ld s0, 0(t0)
    LDW s1, numlines
    LDW s2, am_cheating
    la t0, am_plr
    ld t0, 0(t0)
    lw s3, PL_POWERS+PW_ALLMAP*4(t0)
21: blez s1, 40f
    lhu t0, LN_FLAGS(s0)
    andi t1, t0, ML_MAPPED
    or t1, t1, s2
    beqz t1, 30f
    andi t1, t0, ML_DONTDRAW
    beqz t1, 22f
    beqz s2, 39f
22: ld t2, LN_BACKSECTOR(s0)
    li a4, C_WALL
    beqz t2, 38f
    lh t3, LN_SPECIAL(s0)
    li t4, 39
    li a4, C_SECRETDOOR
    beq t3, t4, 38f
    andi t1, t0, ML_SECRET
    li a4, C_WALL
    bnez t1, 38f
    ld t3, LN_FRONTSECTOR(s0)
    lw t4, SEC_FLOORHEIGHT(t2)
    lw t5, SEC_FLOORHEIGHT(t3)
    li a4, C_FDWALL
    bne t4, t5, 38f
    lw t4, SEC_CEILINGHEIGHT(t2)
    lw t5, SEC_CEILINGHEIGHT(t3)
    li a4, C_CDWALL
    bne t4, t5, 38f
    li a4, C_TSWALL
    bnez s2, 38f
    j 39f
30: beqz s3, 39f
    andi t1, t0, ML_DONTDRAW
    bnez t1, 39f
    li a4, C_POWERUP
38: ld t0, LN_V1(s0)
    ld t1, LN_V2(s0)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    lw a2, VX_X(t1)
    lw a3, VX_Y(t1)
    call am_drawMline
39: addi s0, s0, SIZEOF_LINE
    addi s1, s1, -1
    j 21b
40: # ---- players
    LDW t0, netgame
    bnez t0, 42f
    la t0, am_plr
    ld t0, 0(t0)
    ld t0, PL_MO(t0)
    la a0, am_arrow
    li a1, 7
    LDW t1, am_cheating
    beqz t1, 41f
    la a0, am_cheatarrow
    li a1, 16
41: lw a2, MO_ANGLE(t0)
    li a3, C_PLAYER
    lw a4, MO_X(t0)
    lw a5, MO_Y(t0)
    call am_drawLineCharacter
    j 50f
42: li s0, 0
43: li t0, SIZEOF_PLAYER
    mul t0, t0, s0
    la s1, players
    add s1, s1, t0
    LDW t0, deathmatch
    beqz t0, 44f
    LDW t0, singledemo
    bnez t0, 44f
    la t0, am_plr
    ld t0, 0(t0)
    bne t0, s1, 49f
44: la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 49f
    la t0, am_playercolors
    slli t1, s0, 2
    add t0, t0, t1
    lw a3, 0(t0)
    lw t0, PL_POWERS+PW_INVISIBILITY*4(s1)
    beqz t0, 45f
    li a3, 246
45: ld t0, PL_MO(s1)
    la a0, am_arrow
    li a1, 7
    lw a2, MO_ANGLE(t0)
    lw a4, MO_X(t0)
    lw a5, MO_Y(t0)
    call am_drawLineCharacter
49: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 43b
50: # ---- things
    LDW t0, am_cheating
    li t1, 2
    bne t0, t1, 60f
    la t0, sectors
    ld s0, 0(t0)
    LDW s1, numsectors
51: blez s1, 60f
    ld s2, SEC_THINGLIST(s0)
52: beqz s2, 53f
    la a0, am_triangle
    li a1, 3
    lw a2, MO_ANGLE(s2)
    li a3, C_THING
    lw a4, MO_X(s2)
    lw a5, MO_Y(s2)
    call am_drawLineCharacter
    ld s2, MO_SNEXT(s2)
    j 52b
53: addi s0, s0, SIZEOF_SECTOR
    addi s1, s1, -1
    j 51b
60: # ---- crosshair
    la t0, screen0
    li t1, (F_W*(F_H+1))/2
    add t0, t0, t1
    li t1, C_XHAIR
    sb t1, 0(t0)
    # ---- marks
    li s0, 0
61: la t0, am_marks
    slli t1, s0, 3
    add s1, t0, t1
    lw t0, 0(s1)
    li t1, -1
    beq t0, t1, 69f
    LDW t1, am_mx
    subw a0, t0, t1
    call am_mtof
    mv s2, a0
    lw t0, 4(s1)
    LDW t1, am_my
    subw a0, t0, t1
    call am_mtof
    li t1, F_H
    subw s3, t1, a0
    bltz s2, 69f
    li t0, F_W-5
    bgt s2, t0, 69f
    bltz s3, 69f
    li t0, F_H-6
    bgt s3, t0, 69f
    la t0, am_marknums
    slli t1, s0, 3
    add t0, t0, t1
    ld a2, 0(t0)
    mv a0, s2
    mv a1, s3
    call V_DrawPatch
69: addi s0, s0, 1
    li t0, AM_NUMMARKS
    blt s0, t0, 61b
99: FLEAVE 6
