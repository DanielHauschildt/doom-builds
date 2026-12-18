# p_map.s - position checks, moves, sliding, aiming, shots, use, blasts, crushing (spec 05)
.include "defs.inc"

.equ PT_ADDLINES, 1
.equ PT_ADDTHINGS, 2
.equ IC_FRAC, 0
.equ IC_ISALINE, 4
.equ IC_D, 8
.equ MAXSPECHIT_ALLOC, 4096

.section .bss
.balign 8
.globl tmthing
tmthing: .space 8
.globl ceilingline
ceilingline: .space 8
.globl linetarget
linetarget: .space 8
.globl tmbbox
tmbbox: .space 16
.globl tmflags
tmflags: .space 4
.globl tmx
tmx: .space 4
.globl tmy
tmy: .space 4
.globl tmfloorz
tmfloorz: .space 4
.globl tmceilingz
tmceilingz: .space 4
.globl tmdropoffz
tmdropoffz: .space 4
.globl numspechit
numspechit: .space 4
.globl floatok
floatok: .space 4
.globl attackrange
attackrange: .space 4
.globl aimslope
aimslope: .space 4
p_crushchange: .space 4
p_nofit: .space 4
p_bombdamage: .space 4
p_shootz: .space 4
p_ladamage: .space 4
p_topslope: .space 4
p_bottomslope: .space 4
p_bestslidefrac: .space 4
p_secondslidefrac: .space 4
p_tmxmove: .space 4
p_tmymove: .space 4
.balign 8
p_bombspot: .space 8
p_bombsource: .space 8
p_shootthing: .space 8
p_usething: .space 8
p_slidemo: .space 8
p_bestslideline: .space 8
p_secondslideline: .space 8
.balign 8
.globl spechit
spechit: .space 8*MAXSPECHIT_ALLOC

.section .text

# p_absw: a0 = |a0| (32-bit, MININT stays)  (leaf)
.macro ABSW r
    bgez \r, 7771f
    negw \r, \r
7771:
.endm

# ---------------------------------------------------------------- PIT_CheckThing(a0 = thing) -> bool (spec 05 §3.2)
PIT_CheckThing:
    FENTER 3
    mv s0, a0
    la t0, tmthing
    ld s1, 0(t0)
    lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_SOLID|MF_PICKUP|MF_SHOOTABLE
    beqz t1, 90f
    lw t1, MO_RADIUS(s0)
    lw t2, MO_RADIUS(s1)
    addw t1, t1, t2            # blockdist
    lw t2, MO_X(s0)
    la t3, tmx
    lw t3, 0(t3)
    subw t2, t2, t3
    ABSW t2
    bge t2, t1, 90f
    lw t2, MO_Y(s0)
    la t3, tmy
    lw t3, 0(t3)
    subw t2, t2, t3
    ABSW t2
    bge t2, t1, 90f
    beq s0, s1, 90f
    lw t1, MO_FLAGS(s1)
    li t2, MF_CHARGING
    and t2, t1, t2
    beqz t2, 10f
    # charging lost soul
    call P_Random
    andi a0, a0, 7
    addiw a0, a0, 1
    ld t0, MO_INFO(s1)
    lw t0, MI_DAMAGE(t0)
    mulw a3, a0, t0
    mv a0, s0
    mv a1, s1
    mv a2, s1
    call P_DamageMobj
    la t0, tmthing
    ld s1, 0(t0)               # may be another object now (spec 05 §0.2)
    lw t1, MO_FLAGS(s1)
    li t2, ~MF_CHARGING
    and t1, t1, t2
    sw t1, MO_FLAGS(s1)
    sw zero, MO_MOMX(s1)
    sw zero, MO_MOMY(s1)
    sw zero, MO_MOMZ(s1)
    ld t0, MO_INFO(s1)
    lw a1, MI_SPAWNSTATE(t0)
    mv a0, s1
    call P_SetMobjState
    j 91f
10: li t2, MF_MISSILE
    and t2, t1, t2
    beqz t2, 20f
    # missile
    lw t2, MO_Z(s1)
    lw t3, MO_Z(s0)
    lw t4, MO_HEIGHT(s0)
    addw t4, t4, t3
    bgt t2, t4, 90f
    lw t4, MO_HEIGHT(s1)
    addw t4, t4, t2
    blt t4, t3, 90f
    ld t2, MO_TARGET(s1)
    beqz t2, 13f
    lw t3, MO_TYPE(t2)
    lw t4, MO_TYPE(s0)
    beq t3, t4, 12f
    li t5, MT_KNIGHT
    li t6, MT_BRUISER
    bne t3, t5, 11f
    beq t4, t6, 12f
11: bne t3, t6, 13f
    bne t4, t5, 13f
12: beq s0, t2, 90f
    bnez t4, 91f               # not a player (MT_PLAYER = 0): blocked without damage
13: lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_SHOOTABLE
    bnez t1, 14f
    andi t1, t0, MF_SOLID
    seqz a0, t1
    j 99f
14: call P_Random
    andi a0, a0, 7
    addiw a0, a0, 1
    ld t0, MO_INFO(s1)
    lw t0, MI_DAMAGE(t0)
    mulw a3, a0, t0
    mv a0, s0
    mv a1, s1
    ld a2, MO_TARGET(s1)
    call P_DamageMobj
    j 91f
20: andi t1, t0, MF_PICKUP
    beqz t1, 30f
    andi s2, t0, MF_SOLID
    la t1, tmflags
    lw t1, 0(t1)
    li t2, MF_PICKS_UP_ITEMS
    and t1, t1, t2
    beqz t1, 21f
    mv a0, s0
    mv a1, s1
    call P_TouchSpecialThing
21: seqz a0, s2
    j 99f
30: andi t1, t0, MF_SOLID
    seqz a0, t1
    j 99f
90: li a0, 1
    j 99f
91: li a0, 0
99: FLEAVE 3

# ---------------------------------------------------------------- PIT_CheckLine(a0 = line) -> bool (spec 05 §3.3, §14.1)
PIT_CheckLine:
    FENTER 1
    mv s0, a0
    la t6, tmbbox
    lw t0, BOXRIGHT(t6)
    lw t1, LN_BBOX+BOXLEFT(s0)
    ble t0, t1, 90f
    lw t0, BOXLEFT(t6)
    lw t1, LN_BBOX+BOXRIGHT(s0)
    bge t0, t1, 90f
    lw t0, BOXTOP(t6)
    lw t1, LN_BBOX+BOXBOTTOM(s0)
    ble t0, t1, 90f
    lw t0, BOXBOTTOM(t6)
    lw t1, LN_BBOX+BOXTOP(s0)
    bge t0, t1, 90f
    la a0, tmbbox
    mv a1, s0
    call P_BoxOnLineSide
    li t0, -1
    bne a0, t0, 90f
    ld t0, LN_BACKSECTOR(s0)
    beqz t0, 91f
    la t0, tmthing
    ld t0, 0(t0)
    lw t1, MO_FLAGS(t0)
    li t2, MF_MISSILE
    and t2, t1, t2
    bnez t2, 1f
    lhu t3, LN_FLAGS(s0)
    andi t4, t3, ML_BLOCKING
    bnez t4, 91f
    ld t4, MO_PLAYER(t0)
    bnez t4, 1f
    andi t4, t3, ML_BLOCKMONSTERS
    bnez t4, 91f
1:  mv a0, s0
    call P_LineOpening
    la t0, opentop
    lw t0, 0(t0)
    la t1, tmceilingz
    lw t2, 0(t1)
    bge t0, t2, 2f
    sw t0, 0(t1)
    la t1, ceilingline
    sd s0, 0(t1)
2:  la t0, openbottom
    lw t0, 0(t0)
    la t1, tmfloorz
    lw t2, 0(t1)
    ble t0, t2, 3f
    sw t0, 0(t1)
3:  la t0, lowfloor
    lw t0, 0(t0)
    la t1, tmdropoffz
    lw t2, 0(t1)
    bge t0, t2, 4f
    sw t0, 0(t1)
4:  lh t0, LN_SPECIAL(s0)
    beqz t0, 90f
    la t1, numspechit
    lw t2, 0(t1)
    li t3, 8
    blt t2, t3, 6f
    # overflow (spec 05 §14.1): value = 0x01C09C98 + 62 * line number
    la t3, lines
    ld t3, 0(t3)
    sub t3, s0, t3
    li t4, SIZEOF_LINE
    divu t3, t3, t4
    li t4, 62
    mulw t3, t3, t4
    li t4, 0x01C09C98
    addw t3, t3, t4
    la t5, tmbbox
    li t4, 8
    bne t2, t4, 51f
    sw t3, BOXTOP(t5)
    j 6f
51: li t4, 9
    bne t2, t4, 52f
    sw t3, BOXBOTTOM(t5)
    j 6f
52: li t4, 10
    bne t2, t4, 53f
    sw t3, BOXLEFT(t5)
    j 6f
53: li t4, 11
    bne t2, t4, 54f
    sw t3, BOXRIGHT(t5)
    j 6f
54: li t4, 12
    bne t2, t4, 55f
    la t5, p_crushchange
    sw t3, 0(t5)
    j 6f
55: li t4, 13
    bne t2, t4, 6f
    la t5, p_nofit
    sw zero, 0(t5)
6:  li t3, MAXSPECHIT_ALLOC
    bgeu t2, t3, 7f
    la t3, spechit
    slli t4, t2, 3
    add t3, t3, t4
    sd s0, 0(t3)
7:  addiw t2, t2, 1
    sw t2, 0(t1)
90: li a0, 1
    j 99f
91: li a0, 0
99: FLEAVE 1

# p_checksetup(a0 = thing, a1 = x, a2 = y): step 1 of the position check (spec 05 §3.1)
p_checksetup:
    FENTER 3
    mv s0, a0
    mv s1, a1
    mv s2, a2
    la t0, tmthing
    sd s0, 0(t0)
    lw t1, MO_FLAGS(s0)
    la t0, tmflags
    sw t1, 0(t0)
    la t0, tmx
    sw s1, 0(t0)
    la t0, tmy
    sw s2, 0(t0)
    lw t1, MO_RADIUS(s0)
    la t0, tmbbox
    addw t2, s2, t1
    sw t2, BOXTOP(t0)
    subw t2, s2, t1
    sw t2, BOXBOTTOM(t0)
    addw t2, s1, t1
    sw t2, BOXRIGHT(t0)
    subw t2, s1, t1
    sw t2, BOXLEFT(t0)
    mv a0, s1
    mv a1, s2
    call R_PointInSubsector
    la t0, ceilingline
    sd zero, 0(t0)
    ld t0, SS_SECTOR(a0)
    lw t1, SEC_FLOORHEIGHT(t0)
    lw t2, SEC_CEILINGHEIGHT(t0)
    la t0, tmfloorz
    sw t1, 0(t0)
    la t0, tmdropoffz
    sw t1, 0(t0)
    la t0, tmceilingz
    sw t2, 0(t0)
    la t0, validcount
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    la t0, numspechit
    sw zero, 0(t0)
    FLEAVE 3

# p_iterate(a0 = margin, a1 = func, a2 = 0 things / 1 lines) -> bool
# Visits the cells of tmbbox widened by margin: columns low to high, rows low to high within.
p_iterate:
    FENTER 7
    mv s6, a1
    mv s5, a2
    la t0, tmbbox
    la t1, bmaporgx
    lw t1, 0(t1)
    la t2, bmaporgy
    lw t2, 0(t2)
    lw t3, BOXLEFT(t0)
    subw t3, t3, t1
    subw t3, t3, a0
    sraiw s0, t3, MAPBLOCKSHIFT   # xl
    lw t3, BOXRIGHT(t0)
    subw t3, t3, t1
    addw t3, t3, a0
    sraiw s1, t3, MAPBLOCKSHIFT   # xh
    lw t3, BOXBOTTOM(t0)
    subw t3, t3, t2
    subw t3, t3, a0
    sraiw s2, t3, MAPBLOCKSHIFT   # yl
    lw t3, BOXTOP(t0)
    subw t3, t3, t2
    addw t3, t3, a0
    sraiw s3, t3, MAPBLOCKSHIFT   # yh
1:  bgt s0, s1, 8f
    mv s4, s2
2:  bgt s4, s3, 3f
    mv a0, s0
    mv a1, s4
    mv a2, s6
    bnez s5, 21f
    call P_BlockThingsIterator
    j 22f
21: call P_BlockLinesIterator
22: beqz a0, 9f
    addi s4, s4, 1
    j 2b
3:  addi s0, s0, 1
    j 1b
8:  li a0, 1
9:  FLEAVE 7

# P_CheckPosition(a0 = thing, a1 = x, a2 = y) -> bool (spec 05 §3)
.globl P_CheckPosition
P_CheckPosition:
    FENTER 1
    call p_checksetup
    la t0, tmflags
    lw t0, 0(t0)
    li t1, MF_NO_CLIPPING
    and t0, t0, t1
    bnez t0, 8f
    li a0, MAXRADIUS
    la a1, PIT_CheckThing
    li a2, 0
    call p_iterate
    beqz a0, 9f
    li a0, 0
    la a1, PIT_CheckLine
    li a2, 1
    call p_iterate
    j 9f
8:  li a0, 1
9:  FLEAVE 1

# P_TryMove(a0 = thing, a1 = x, a2 = y) -> bool (spec 05 §4)
.globl P_TryMove
P_TryMove:
    FENTER 6
    mv s0, a0
    mv s1, a1
    mv s2, a2
    la t0, floatok
    sw zero, 0(t0)
    call P_CheckPosition
    beqz a0, 91f
    lw t0, MO_FLAGS(s0)
    li t1, MF_NO_CLIPPING
    and t1, t0, t1
    bnez t1, 5f
    la t1, tmceilingz
    lw t1, 0(t1)
    la t2, tmfloorz
    lw t2, 0(t2)
    lw t3, MO_HEIGHT(s0)
    subw t4, t1, t2
    blt t4, t3, 91f
    la t4, floatok
    li t5, 1
    sw t5, 0(t4)
    li t4, MF_TELEPORTING
    and t4, t0, t4
    bnez t4, 4f
    lw t5, MO_Z(s0)
    subw t4, t1, t5
    blt t4, t3, 91f
    subw t4, t2, t5
    li t6, 24*FRACUNIT
    bgt t4, t6, 91f
4:  li t4, MF_CROSSES_LEDGES|MF_FLOATS
    and t4, t0, t4
    bnez t4, 5f
    la t4, tmdropoffz
    lw t4, 0(t4)
    subw t4, t2, t4
    li t6, 24*FRACUNIT
    bgt t4, t6, 91f
5:  mv a0, s0
    call P_UnsetThingPosition
    lw s3, MO_X(s0)
    lw s4, MO_Y(s0)
    la t0, tmfloorz
    lw t0, 0(t0)
    sw t0, MO_FLOORZ(s0)
    la t0, tmceilingz
    lw t0, 0(t0)
    sw t0, MO_CEILINGZ(s0)
    sw s1, MO_X(s0)
    sw s2, MO_Y(s0)
    mv a0, s0
    call P_SetThingPosition
    lw t0, MO_FLAGS(s0)
    li t1, MF_TELEPORTING|MF_NO_CLIPPING
    and t0, t0, t1
    bnez t0, 90f
    # cross the touched lines, last to first (spec 05 §4.3)
10: la t0, numspechit
    lw t1, 0(t0)
    addiw t2, t1, -1
    sw t2, 0(t0)
    blez t1, 90f
    li t3, MAXSPECHIT_ALLOC
    bgeu t2, t3, 10b
    la t3, spechit
    slli t4, t2, 3
    add t3, t3, t4
    ld s5, 0(t3)
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    mv a2, s5
    call P_PointOnLineSide
    mv s1, a0
    mv a0, s3
    mv a1, s4
    mv a2, s5
    call P_PointOnLineSide
    beq a0, s1, 10b
    lh t0, LN_SPECIAL(s5)
    beqz t0, 10b
    mv a1, a0
    mv a0, s5
    mv a2, s0
    call P_CrossSpecialLine
    j 10b
90: li a0, 1
    j 99f
91: li a0, 0
99: FLEAVE 6

# PIT_StompThing(a0 = thing) -> bool (spec 05 §5)
PIT_StompThing:
    FENTER 2
    mv s0, a0
    la t0, tmthing
    ld s1, 0(t0)
    lw t0, MO_FLAGS(s0)
    andi t0, t0, MF_SHOOTABLE
    beqz t0, 90f
    lw t1, MO_RADIUS(s0)
    lw t2, MO_RADIUS(s1)
    addw t1, t1, t2
    lw t2, MO_X(s0)
    la t3, tmx
    lw t3, 0(t3)
    subw t2, t2, t3
    ABSW t2
    bge t2, t1, 90f
    lw t2, MO_Y(s0)
    la t3, tmy
    lw t3, 0(t3)
    subw t2, t2, t3
    ABSW t2
    bge t2, t1, 90f
    beq s0, s1, 90f
    ld t0, MO_PLAYER(s1)
    bnez t0, 1f
    la t0, gamemap
    lw t0, 0(t0)
    li t1, 30
    bne t0, t1, 91f
1:  mv a0, s0
    mv a1, s1
    mv a2, s1
    li a3, 10000
    call P_DamageMobj
90: li a0, 1
    j 99f
91: li a0, 0
99: FLEAVE 2

# P_TeleportMove(a0 = thing, a1 = x, a2 = y) -> bool (spec 05 §5)
.globl P_TeleportMove
P_TeleportMove:
    FENTER 3
    mv s0, a0
    mv s1, a1
    mv s2, a2
    call p_checksetup
    li a0, MAXRADIUS
    la a1, PIT_StompThing
    li a2, 0
    call p_iterate
    beqz a0, 9f
    mv a0, s0
    call P_UnsetThingPosition
    la t0, tmfloorz
    lw t0, 0(t0)
    sw t0, MO_FLOORZ(s0)
    la t0, tmceilingz
    lw t0, 0(t0)
    sw t0, MO_CEILINGZ(s0)
    sw s1, MO_X(s0)
    sw s2, MO_Y(s0)
    mv a0, s0
    call P_SetThingPosition
    li a0, 1
9:  FLEAVE 3

# ---------------------------------------------------------------- sliding (spec 05 §6)
# PTR_SlideTraverse(a0 = intercept) -> bool
PTR_SlideTraverse:
    FENTER 2
    mv s1, a0
    ld s0, IC_D(a0)            # line
    la t0, p_slidemo
    ld t0, 0(t0)
    lhu t1, LN_FLAGS(s0)
    andi t1, t1, ML_TWOSIDED
    bnez t1, 1f
    lw a0, MO_X(t0)
    lw a1, MO_Y(t0)
    mv a2, s0
    call P_PointOnLineSide
    bnez a0, 90f
    j 5f
1:  mv a0, s0
    call P_LineOpening
    la t0, p_slidemo
    ld t0, 0(t0)
    lw t1, MO_HEIGHT(t0)
    lw t2, MO_Z(t0)
    la t3, openrange
    lw t3, 0(t3)
    blt t3, t1, 5f
    la t3, opentop
    lw t3, 0(t3)
    subw t3, t3, t2
    blt t3, t1, 5f
    la t3, openbottom
    lw t3, 0(t3)
    subw t3, t3, t2
    li t4, 24*FRACUNIT
    bgt t3, t4, 5f
90: li a0, 1
    j 99f
5:  lw t0, IC_FRAC(s1)
    la t1, p_bestslidefrac
    lw t2, 0(t1)
    bge t0, t2, 6f
    la t3, p_secondslidefrac
    sw t2, 0(t3)
    la t3, p_bestslideline
    ld t4, 0(t3)
    la t5, p_secondslideline
    sd t4, 0(t5)
    sw t0, 0(t1)
    sd s0, 0(t3)
6:  li a0, 0
99: FLEAVE 2

# p_hitslideline(a0 = line): turn tmxmove/tmymove along the wall
p_hitslideline:
    FENTER 3
    mv s0, a0
    lw t0, LN_SLOPETYPE(s0)
    li t1, ST_HORIZONTAL
    bne t0, t1, 1f
    la t0, p_tmymove
    sw zero, 0(t0)
    j 9f
1:  li t1, ST_VERTICAL
    bne t0, t1, 2f
    la t0, p_tmxmove
    sw zero, 0(t0)
    j 9f
2:  la t0, p_slidemo
    ld t0, 0(t0)
    lw a0, MO_X(t0)
    lw a1, MO_Y(t0)
    mv a2, s0
    call P_PointOnLineSide
    mv s1, a0
    li a0, 0
    li a1, 0
    lw a2, LN_DX(s0)
    lw a3, LN_DY(s0)
    call R_PointToAngle2
    mv s2, a0                  # lineangle
    beqz s1, 3f
    li t0, ANG180
    addw s2, s2, t0
3:  li a0, 0
    li a1, 0
    la t0, p_tmxmove
    lw a2, 0(t0)
    la t0, p_tmymove
    lw a3, 0(t0)
    call R_PointToAngle2
    subw s1, a0, s2            # deltaangle
    li t0, ANG180
    slli t1, s1, 32
    srli t1, t1, 32
    slli t0, t0, 32
    srli t0, t0, 32
    bleu t1, t0, 4f
    li t0, ANG180
    addw s1, s1, t0
4:  la t0, p_tmxmove
    lw a0, 0(t0)
    la t0, p_tmymove
    lw a1, 0(t0)
    call P_AproxDistance       # movelen
    srliw t0, s1, ANGLETOFINESHIFT
    slli t0, t0, 2
    la t1, finesine+2048*4
    add t1, t1, t0
    lw t1, 0(t1)
    FIXMUL a0, a0, t1          # newlen
    srliw t0, s2, ANGLETOFINESHIFT
    slli t0, t0, 2
    la t1, finesine
    add t1, t1, t0
    li t2, 2048*4
    add t2, t2, t1
    lw t2, 0(t2)
    FIXMUL t3, a0, t2
    la t4, p_tmxmove
    sw t3, 0(t4)
    lw t2, 0(t1)
    FIXMUL t3, a0, t2
    la t4, p_tmymove
    sw t3, 0(t4)
9:  FLEAVE 3

# P_SlideMove(a0 = mobj)
.globl P_SlideMove
P_SlideMove:
    FENTER 7
    mv s0, a0
    la t0, p_slidemo
    sd s0, 0(t0)
    li s1, 0                   # hitcount
1:  addi s1, s1, 1
    li t0, 3
    beq s1, t0, 50f
    lw t0, MO_X(s0)
    lw t1, MO_Y(s0)
    lw t2, MO_RADIUS(s0)
    lw t3, MO_MOMX(s0)
    lw t4, MO_MOMY(s0)
    blez t3, 2f
    addw s2, t0, t2            # leadx
    subw s4, t0, t2            # trailx
    j 3f
2:  subw s2, t0, t2
    addw s4, t0, t2
3:  blez t4, 4f
    addw s3, t1, t2            # leady
    subw s5, t1, t2            # traily
    j 5f
4:  subw s3, t1, t2
    addw s5, t1, t2
5:  la t0, p_bestslidefrac
    li t1, FRACUNIT+1
    sw t1, 0(t0)
    mv a0, s2
    mv a1, s3
    lw t3, MO_MOMX(s0)
    lw t4, MO_MOMY(s0)
    addw a2, s2, t3
    addw a3, s3, t4
    li a4, PT_ADDLINES
    la a5, PTR_SlideTraverse
    call P_PathTraverse
    mv a0, s4
    mv a1, s3
    lw t3, MO_MOMX(s0)
    lw t4, MO_MOMY(s0)
    addw a2, s4, t3
    addw a3, s3, t4
    li a4, PT_ADDLINES
    la a5, PTR_SlideTraverse
    call P_PathTraverse
    mv a0, s2
    mv a1, s5
    lw t3, MO_MOMX(s0)
    lw t4, MO_MOMY(s0)
    addw a2, s2, t3
    addw a3, s5, t4
    li a4, PT_ADDLINES
    la a5, PTR_SlideTraverse
    call P_PathTraverse
    la t0, p_bestslidefrac
    lw t1, 0(t0)
    li t2, FRACUNIT+1
    beq t1, t2, 50f
    addiw t1, t1, -0x800
    sw t1, 0(t0)
    blez t1, 6f
    lw t3, MO_MOMX(s0)
    FIXMUL t3, t3, t1
    lw t4, MO_MOMY(s0)
    FIXMUL t4, t4, t1
    lw a1, MO_X(s0)
    addw a1, a1, t3
    lw a2, MO_Y(s0)
    addw a2, a2, t4
    mv a0, s0
    call P_TryMove
    beqz a0, 50f
6:  la t0, p_bestslidefrac
    lw t1, 0(t0)
    li t2, 0x800
    addw t1, t1, t2
    li t2, FRACUNIT
    subw t1, t2, t1
    ble t1, t2, 7f
    mv t1, t2
7:  sw t1, 0(t0)
    blez t1, 99f
    lw t3, MO_MOMX(s0)
    FIXMUL t3, t3, t1
    la t5, p_tmxmove
    sw t3, 0(t5)
    lw t4, MO_MOMY(s0)
    FIXMUL t4, t4, t1
    la t5, p_tmymove
    sw t4, 0(t5)
    la t0, p_bestslideline
    ld a0, 0(t0)
    call p_hitslideline
    la t0, p_tmxmove
    lw t1, 0(t0)
    sw t1, MO_MOMX(s0)
    la t0, p_tmymove
    lw t2, 0(t0)
    sw t2, MO_MOMY(s0)
    lw a1, MO_X(s0)
    addw a1, a1, t1
    lw a2, MO_Y(s0)
    addw a2, a2, t2
    mv a0, s0
    call P_TryMove
    beqz a0, 1b
    j 99f
50: # stairstep
    lw a1, MO_X(s0)
    lw a2, MO_Y(s0)
    lw t0, MO_MOMY(s0)
    addw a2, a2, t0
    mv a0, s0
    call P_TryMove
    bnez a0, 99f
    lw a1, MO_X(s0)
    lw t0, MO_MOMX(s0)
    addw a1, a1, t0
    lw a2, MO_Y(s0)
    mv a0, s0
    call P_TryMove
99: FLEAVE 7

# ---------------------------------------------------------------- aiming and shooting (spec 05 §8, §9)
# PTR_AimTraverse(a0 = intercept) -> bool
PTR_AimTraverse:
    FENTER 4
    mv s0, a0
    lw t0, IC_ISALINE(s0)
    beqz t0, 20f
    ld s1, IC_D(s0)            # line
    lhu t0, LN_FLAGS(s1)
    andi t0, t0, ML_TWOSIDED
    beqz t0, 91f
    mv a0, s1
    call P_LineOpening
    la t0, openbottom
    lw t0, 0(t0)
    la t1, opentop
    lw t1, 0(t1)
    bge t0, t1, 91f
    la t0, attackrange
    lw t0, 0(t0)
    lw t1, IC_FRAC(s0)
    FIXMUL s2, t0, t1          # dist
    ld t0, LN_FRONTSECTOR(s1)
    ld t1, LN_BACKSECTOR(s1)
    beqz t1, 1f
    lw t2, SEC_FLOORHEIGHT(t0)
    lw t3, SEC_FLOORHEIGHT(t1)
    beq t2, t3, 2f
1:  la t0, openbottom
    lw a0, 0(t0)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, p_bottomslope
    lw t1, 0(t0)
    ble a0, t1, 2f
    sw a0, 0(t0)
2:  ld t0, LN_FRONTSECTOR(s1)
    ld t1, LN_BACKSECTOR(s1)
    beqz t1, 3f
    lw t2, SEC_CEILINGHEIGHT(t0)
    lw t3, SEC_CEILINGHEIGHT(t1)
    beq t2, t3, 4f
3:  la t0, opentop
    lw a0, 0(t0)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, p_topslope
    lw t1, 0(t0)
    bge a0, t1, 4f
    sw a0, 0(t0)
4:  la t0, p_topslope
    lw t0, 0(t0)
    la t1, p_bottomslope
    lw t1, 0(t1)
    ble t0, t1, 91f
    j 90f
20: ld s1, IC_D(s0)            # thing
    la t0, p_shootthing
    ld t0, 0(t0)
    beq s1, t0, 90f
    lw t0, MO_FLAGS(s1)
    andi t0, t0, MF_SHOOTABLE
    beqz t0, 90f
    la t0, attackrange
    lw t0, 0(t0)
    lw t1, IC_FRAC(s0)
    FIXMUL s2, t0, t1          # dist
    lw a0, MO_Z(s1)
    lw t0, MO_HEIGHT(s1)
    addw a0, a0, t0
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    mv s3, a0                  # thingtopslope
    la t0, p_bottomslope
    lw t0, 0(t0)
    blt s3, t0, 90f
    lw a0, MO_Z(s1)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv              # thingbottomslope
    la t0, p_topslope
    lw t0, 0(t0)
    bgt a0, t0, 90f
    ble s3, t0, 21f
    mv s3, t0
21: la t1, p_bottomslope
    lw t1, 0(t1)
    bge a0, t1, 22f
    mv a0, t1
22: addw a0, a0, s3
    srliw t0, a0, 31
    addw a0, a0, t0
    sraiw a0, a0, 1
    la t0, aimslope
    sw a0, 0(t0)
    la t0, linetarget
    sd s1, 0(t0)
91: li a0, 0
    j 99f
90: li a0, 1
99: FLEAVE 4

# p_hitpoint(a0 = intercept frac, a1 = distance to step back (fixed)) -> a0 = x, a1 = y, a2 = z
p_hitpoint:
    FENTER 2
    mv s0, a0
    mv a0, a1
    la t0, attackrange
    lw a1, 0(t0)
    call FixedDiv
    subw s0, s0, a0            # frac
    la t0, trace
    lw t1, 8(t0)
    FIXMUL t1, t1, s0
    lw t2, 0(t0)
    addw a0, t2, t1
    lw t1, 12(t0)
    FIXMUL t1, t1, s0
    lw t2, 4(t0)
    addw a1, t2, t1
    la t0, attackrange
    lw t0, 0(t0)
    FIXMUL t0, s0, t0
    la t1, aimslope
    lw t1, 0(t1)
    FIXMUL t0, t1, t0
    la t1, p_shootz
    lw t1, 0(t1)
    addw a2, t1, t0
    FLEAVE 2

# PTR_ShootTraverse(a0 = intercept) -> bool
PTR_ShootTraverse:
    FENTER 4
    mv s0, a0
    lw t0, IC_ISALINE(s0)
    beqz t0, 20f
    ld s1, IC_D(s0)            # line
    lh t0, LN_SPECIAL(s1)
    beqz t0, 1f
    la t0, p_shootthing
    ld a0, 0(t0)
    mv a1, s1
    call P_ShootSpecialLine
1:  lhu t0, LN_FLAGS(s1)
    andi t0, t0, ML_TWOSIDED
    beqz t0, 10f
    mv a0, s1
    call P_LineOpening
    la t0, attackrange
    lw t0, 0(t0)
    lw t1, IC_FRAC(s0)
    FIXMUL s2, t0, t1          # dist
    ld t0, LN_FRONTSECTOR(s1)
    ld t1, LN_BACKSECTOR(s1)
    beqz t1, 2f
    lw t2, SEC_FLOORHEIGHT(t0)
    lw t3, SEC_FLOORHEIGHT(t1)
    beq t2, t3, 3f
2:  la t0, openbottom
    lw a0, 0(t0)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, aimslope
    lw t0, 0(t0)
    bgt a0, t0, 10f
3:  ld t0, LN_FRONTSECTOR(s1)
    ld t1, LN_BACKSECTOR(s1)
    beqz t1, 4f
    lw t2, SEC_CEILINGHEIGHT(t0)
    lw t3, SEC_CEILINGHEIGHT(t1)
    beq t2, t3, 90f
4:  la t0, opentop
    lw a0, 0(t0)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, aimslope
    lw t0, 0(t0)
    blt a0, t0, 10f
    j 90f
10: # hit the line
    lw a0, IC_FRAC(s0)
    li a1, 4*FRACUNIT
    call p_hitpoint
    ld t0, LN_FRONTSECTOR(s1)
    lw t1, SEC_CEILINGPIC(t0)
    la t2, skyflatnum
    lw t2, 0(t2)
    bne t1, t2, 11f
    lw t3, SEC_CEILINGHEIGHT(t0)
    bgt a2, t3, 91f
    ld t0, LN_BACKSECTOR(s1)
    beqz t0, 11f
    lw t1, SEC_CEILINGPIC(t0)
    beq t1, t2, 91f
11: call P_SpawnPuff
    j 91f
20: ld s1, IC_D(s0)            # thing
    la t0, p_shootthing
    ld t0, 0(t0)
    beq s1, t0, 90f
    lw t0, MO_FLAGS(s1)
    andi t0, t0, MF_SHOOTABLE
    beqz t0, 90f
    la t0, attackrange
    lw t0, 0(t0)
    lw t1, IC_FRAC(s0)
    FIXMUL s2, t0, t1
    lw a0, MO_Z(s1)
    lw t0, MO_HEIGHT(s1)
    addw a0, a0, t0
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, aimslope
    lw t0, 0(t0)
    blt a0, t0, 90f
    lw a0, MO_Z(s1)
    la t0, p_shootz
    lw t0, 0(t0)
    subw a0, a0, t0
    mv a1, s2
    call FixedDiv
    la t0, aimslope
    lw t0, 0(t0)
    bgt a0, t0, 90f
    lw a0, IC_FRAC(s0)
    li a1, 10*FRACUNIT
    call p_hitpoint
    lw t0, MO_FLAGS(s1)
    li t1, MF_NO_BLOOD
    and t0, t0, t1
    beqz t0, 21f
    call P_SpawnPuff
    j 22f
21: la t0, p_ladamage
    lw a3, 0(t0)
    call P_SpawnBlood
22: la t0, p_ladamage
    lw a3, 0(t0)
    beqz a3, 91f
    mv a0, s1
    la t0, p_shootthing
    ld a1, 0(t0)
    mv a2, a1
    call P_DamageMobj
91: li a0, 0
    j 99f
90: li a0, 1
99: FLEAVE 4

# p_tracesetup(a0 = t1, a1 = angle, a2 = distance) -> a0..a3 = x1, y1, x2, y2; sets shootthing, shootz, attackrange
p_tracesetup:
    la t0, p_shootthing
    sd a0, 0(t0)
    la t0, attackrange
    sw a2, 0(t0)
    li t1, 0
    li t2, 0
    li t3, 0
    li t4, 0
    beqz a0, 1f
    lw t1, MO_X(a0)
    lw t2, MO_Y(a0)
    lw t3, MO_Z(a0)
    lw t4, MO_HEIGHT(a0)
1:  sraiw t4, t4, 1
    addw t3, t3, t4
    li t4, 8*FRACUNIT
    addw t3, t3, t4
    la t0, p_shootz
    sw t3, 0(t0)
    srliw a1, a1, ANGLETOFINESHIFT
    slli a1, a1, 2
    la t0, finesine
    add t0, t0, a1
    lw t5, 0(t0)               # sine
    li t6, 2048*4
    add t0, t0, t6
    lw t6, 0(t0)               # cosine
    sraiw a2, a2, 16
    mulw t6, t6, a2
    mulw t5, t5, a2
    mv a0, t1
    mv a1, t2
    addw a2, t1, t6
    addw a3, t2, t5
    ret

# P_AimLineAttack(a0 = t1, a1 = angle, a2 = distance) -> slope (spec 05 §8)
.globl P_AimLineAttack
P_AimLineAttack:
    FENTER 0
    call p_tracesetup
    la t0, p_topslope
    li t1, 40960
    sw t1, 0(t0)
    la t0, p_bottomslope
    li t1, -40960
    sw t1, 0(t0)
    la t0, linetarget
    sd zero, 0(t0)
    li a4, PT_ADDLINES|PT_ADDTHINGS
    la a5, PTR_AimTraverse
    call P_PathTraverse
    la t0, linetarget
    ld t0, 0(t0)
    li a0, 0
    beqz t0, 9f
    la t0, aimslope
    lw a0, 0(t0)
9:  FLEAVE 0

# P_LineAttack(a0 = t1, a1 = angle, a2 = distance, a3 = slope, a4 = damage) (spec 05 §9)
.globl P_LineAttack
P_LineAttack:
    FENTER 0
    la t0, p_ladamage
    sw a4, 0(t0)
    la t0, aimslope
    sw a3, 0(t0)
    call p_tracesetup
    li a4, PT_ADDLINES|PT_ADDTHINGS
    la a5, PTR_ShootTraverse
    call P_PathTraverse
    FLEAVE 0

# ---------------------------------------------------------------- use (spec 05 §10)
PTR_UseTraverse:
    FENTER 1
    ld s0, IC_D(a0)
    lh t0, LN_SPECIAL(s0)
    bnez t0, 2f
    mv a0, s0
    call P_LineOpening
    la t0, openrange
    lw t0, 0(t0)
    bgtz t0, 90f
    la t0, p_usething
    ld a0, 0(t0)
    li a1, SFX_NOWAY
    call S_StartSound
    j 91f
2:  la t0, p_usething
    ld t0, 0(t0)
    lw a0, MO_X(t0)
    lw a1, MO_Y(t0)
    mv a2, s0
    call P_PointOnLineSide
    mv a2, a0
    la t0, p_usething
    ld a0, 0(t0)
    mv a1, s0
    call P_UseSpecialLine
91: li a0, 0
    j 99f
90: li a0, 1
99: FLEAVE 1

# P_UseLines(a0 = player)
.globl P_UseLines
P_UseLines:
    FENTER 0
    ld t0, PL_MO(a0)
    la t1, p_usething
    sd t0, 0(t1)
    lw t1, MO_ANGLE(t0)
    srliw t1, t1, ANGLETOFINESHIFT
    slli t1, t1, 2
    la t2, finesine
    add t2, t2, t1
    lw t3, 0(t2)
    li t4, 2048*4
    add t2, t2, t4
    lw t4, 0(t2)
    li t5, USERANGE>>FRACBITS
    mulw t3, t3, t5
    mulw t4, t4, t5
    lw a0, MO_X(t0)
    lw a1, MO_Y(t0)
    addw a2, a0, t4
    addw a3, a1, t3
    li a4, PT_ADDLINES
    la a5, PTR_UseTraverse
    call P_PathTraverse
    FLEAVE 0

# ---------------------------------------------------------------- blasts (spec 05 §11)
PIT_RadiusAttack:
    FENTER 2
    mv s0, a0
    lw t0, MO_FLAGS(s0)
    andi t0, t0, MF_SHOOTABLE
    beqz t0, 90f
    lw t0, MO_TYPE(s0)
    li t1, MT_CYBORG
    beq t0, t1, 90f
    li t1, MT_SPIDER
    beq t0, t1, 90f
    la t0, p_bombspot
    ld t0, 0(t0)
    lw t1, MO_X(s0)
    lw t2, MO_X(t0)
    subw t1, t1, t2
    ABSW t1
    lw t3, MO_Y(s0)
    lw t4, MO_Y(t0)
    subw t3, t3, t4
    ABSW t3
    bgt t1, t3, 1f
    mv t1, t3
1:  lw t2, MO_RADIUS(s0)
    subw t1, t1, t2
    sraiw t1, t1, FRACBITS
    bgez t1, 2f
    li t1, 0
2:  mv s1, t1
    la t0, p_bombdamage
    lw t0, 0(t0)
    bge s1, t0, 90f
    mv a0, s0
    la t0, p_bombspot
    ld a1, 0(t0)
    call P_CheckSight
    beqz a0, 90f
    mv a0, s0
    la t0, p_bombspot
    ld a1, 0(t0)
    la t0, p_bombsource
    ld a2, 0(t0)
    la t0, p_bombdamage
    lw a3, 0(t0)
    subw a3, a3, s1
    call P_DamageMobj
90: li a0, 1
    FLEAVE 2

# P_RadiusAttack(a0 = spot, a1 = source, a2 = damage)
.globl P_RadiusAttack
P_RadiusAttack:
    FENTER 5
    la t0, p_bombspot
    sd a0, 0(t0)
    la t0, p_bombsource
    sd a1, 0(t0)
    la t0, p_bombdamage
    sw a2, 0(t0)
    slliw t0, a2, FRACBITS     # dist (no margin, spec 13 #6)
    la t1, bmaporgx
    lw t1, 0(t1)
    la t2, bmaporgy
    lw t2, 0(t2)
    lw t3, MO_Y(a0)
    addw t4, t3, t0
    subw t4, t4, t2
    sraiw s3, t4, MAPBLOCKSHIFT  # yh
    subw t4, t3, t0
    subw t4, t4, t2
    sraiw s2, t4, MAPBLOCKSHIFT  # yl
    lw t3, MO_X(a0)
    addw t4, t3, t0
    subw t4, t4, t1
    sraiw s1, t4, MAPBLOCKSHIFT  # xh
    subw t4, t3, t0
    subw t4, t4, t1
    sraiw s0, t4, MAPBLOCKSHIFT  # xl
1:  bgt s2, s3, 9f
    mv s4, s0
2:  bgt s4, s1, 3f
    mv a0, s4
    mv a1, s2
    la a2, PIT_RadiusAttack
    call P_BlockThingsIterator
    addi s4, s4, 1
    j 2b
3:  addi s2, s2, 1
    j 1b
9:  FLEAVE 5

# ---------------------------------------------------------------- moving floors and ceilings (spec 05 §12)
# p_thingheightclip(a0 = thing) -> bool fits
p_thingheightclip:
    FENTER 2
    mv s0, a0
    lw t0, MO_Z(s0)
    lw t1, MO_FLOORZ(s0)
    sub s1, t0, t1
    seqz s1, s1                # onfloor
    lw a1, MO_X(s0)
    lw a2, MO_Y(s0)
    call P_CheckPosition
    la t0, tmfloorz
    lw t0, 0(t0)
    sw t0, MO_FLOORZ(s0)
    la t1, tmceilingz
    lw t1, 0(t1)
    sw t1, MO_CEILINGZ(s0)
    lw t2, MO_HEIGHT(s0)
    beqz s1, 1f
    sw t0, MO_Z(s0)
    j 2f
1:  lw t3, MO_Z(s0)
    addw t4, t3, t2
    ble t4, t1, 2f
    subw t3, t1, t2
    sw t3, MO_Z(s0)
2:  subw t3, t1, t0
    slt a0, t3, t2
    xori a0, a0, 1
    FLEAVE 2

PIT_ChangeSector:
    FENTER 2
    mv s0, a0
    call p_thingheightclip
    bnez a0, 90f
    lw t0, MO_HEALTH(s0)
    bgtz t0, 1f
    mv a0, s0
    li a1, S_CRUSHED_REMAINS
    call P_SetMobjState
    lw t0, MO_FLAGS(s0)
    andi t0, t0, ~MF_SOLID
    sw t0, MO_FLAGS(s0)
    sw zero, MO_HEIGHT(s0)
    sw zero, MO_RADIUS(s0)
    j 90f
1:  lw t0, MO_FLAGS(s0)
    li t1, MF_DROPPED
    and t1, t0, t1
    beqz t1, 2f
    mv a0, s0
    call P_RemoveMobj
    j 90f
2:  andi t1, t0, MF_SHOOTABLE
    beqz t1, 90f
    la t0, p_nofit
    li t1, 1
    sw t1, 0(t0)
    la t0, p_crushchange
    lw t0, 0(t0)
    beqz t0, 90f
    la t0, leveltime
    lw t0, 0(t0)
    andi t0, t0, 3
    bnez t0, 90f
    mv a0, s0
    li a1, 0
    li a2, 0
    li a3, 10
    call P_DamageMobj
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    lw t0, MO_HEIGHT(s0)
    srliw t1, t0, 31
    addw t0, t0, t1
    sraiw t0, t0, 1
    lw a2, MO_Z(s0)
    addw a2, a2, t0
    li a3, MT_BLOOD
    call P_SpawnMobj
    mv s1, a0
    call P_SubRandom
    slliw a0, a0, 12
    sw a0, MO_MOMX(s1)
    call P_SubRandom
    slliw a0, a0, 12
    sw a0, MO_MOMY(s1)
90: li a0, 1
    FLEAVE 2

# P_ChangeSector(a0 = sector, a1 = crunch) -> nofit
.globl P_ChangeSector
P_ChangeSector:
    FENTER 5
    la t0, p_nofit
    sw zero, 0(t0)
    la t0, p_crushchange
    sw a1, 0(t0)
    lw s0, SEC_BLOCKBOX+BOXLEFT(a0)
    lw s1, SEC_BLOCKBOX+BOXRIGHT(a0)
    lw s2, SEC_BLOCKBOX+BOXBOTTOM(a0)
    lw s3, SEC_BLOCKBOX+BOXTOP(a0)
1:  bgt s0, s1, 9f
    mv s4, s2
2:  bgt s4, s3, 3f
    mv a0, s0
    mv a1, s4
    la a2, PIT_ChangeSector
    call P_BlockThingsIterator
    addi s4, s4, 1
    j 2b
3:  addi s0, s0, 1
    j 1b
9:  la t0, p_nofit
    lw a0, 0(t0)
    FLEAVE 5
