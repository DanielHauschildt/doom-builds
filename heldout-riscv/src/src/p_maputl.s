# p_maputl.s - map utilities: side tests, openings, block lists, traces (spec 05 §1, §2, §7, §14.2)
.include "defs.inc"

.equ PT_ADDLINES, 1
.equ PT_ADDTHINGS, 2
.equ PT_EARLYOUT, 4
.equ IC_FRAC, 0
.equ IC_ISALINE, 4
.equ IC_D, 8
.equ SIZEOF_INTERCEPT, 16
.equ MAXINTERCEPTS_ALLOC, 8192

.section .bss
.balign 16
.globl intercepts
intercepts: .space SIZEOF_INTERCEPT*MAXINTERCEPTS_ALLOC
.balign 8
.globl p1_intercept_p
p1_intercept_p: .space 8
.globl trace
trace: .space 16                 # divline: x, y, dx, dy
.globl opentop
opentop: .space 4
.globl openbottom
openbottom: .space 4
.globl openrange
openrange: .space 4
.globl lowfloor
lowfloor: .space 4
p_earlyout: .space 4
.globl validcount
validcount: .space 4
.balign 8

.section .text

# R_PointInSubsector(a0 = x, a1 = y) -> subsector pointer
.globl R_PointInSubsector
R_PointInSubsector:
    la t0, numnodes
    lw t0, 0(t0)
    la t6, subsectors
    ld t6, 0(t6)
    beqz t0, 8f
    addiw t0, t0, -1           # nodenum
    la a7, nodes
    ld a7, 0(a7)
1:  li t1, NF_SUBSECTOR
    and t1, t0, t1
    bnez t1, 7f
    li t1, SIZEOF_NODE
    mul t1, t1, t0
    add t1, t1, a7             # node
    lw t2, ND_DX(t1)
    lw t3, ND_DY(t1)
    bnez t2, 2f
    lw t4, ND_X(t1)
    bgt a0, t4, 21f
    sgt t5, t3, zero
    j 6f
21: slt t5, t3, zero
    j 6f
2:  bnez t3, 3f
    lw t4, ND_Y(t1)
    bgt a1, t4, 22f
    slt t5, t2, zero
    j 6f
22: sgt t5, t2, zero
    j 6f
3:  lw t4, ND_X(t1)
    subw t4, a0, t4            # dx
    lw t5, ND_Y(t1)
    subw t5, a1, t5            # dy
    xor a2, t3, t2
    xor a2, a2, t4
    xor a2, a2, t5
    bgez a2, 4f
    xor a2, t3, t4
    slt t5, a2, zero           # (dy ^ dx) negative -> 1
    j 6f
4:  sraiw a2, t3, 16
    mul a2, a2, t4
    srai a2, a2, 16
    sext.w a2, a2              # left
    sraiw a3, t2, 16
    mul a3, a3, t5
    srai a3, a3, 16
    sext.w a3, a3              # right
    slt t5, a3, a2
    xori t5, t5, 1             # right < left -> 0
6:  slli t5, t5, 2
    add t5, t5, t1
    lw t0, ND_CHILDREN(t5)
    j 1b
7:  li t1, 0x7fff
    and t0, t0, t1
    slli t0, t0, 4
    add a0, t6, t0
    ret
8:  mv a0, t6
    ret

# P_PointOnLineSide(a0 = x, a1 = y, a2 = line) -> 0 front, 1 back (spec 05 §1.1)
.globl P_PointOnLineSide
P_PointOnLineSide:
    ld t0, LN_V1(a2)
    lw t1, LN_DX(a2)
    lw t2, LN_DY(a2)
    bnez t1, 2f
    lw t3, VX_X(t0)
    bgt a0, t3, 1f
    sgt a0, t2, zero
    ret
1:  slt a0, t2, zero
    ret
2:  bnez t2, 4f
    lw t3, VX_Y(t0)
    bgt a1, t3, 3f
    slt a0, t1, zero
    ret
3:  sgt a0, t1, zero
    ret
4:  lw t3, VX_X(t0)
    lw t4, VX_Y(t0)
    subw a0, a0, t3
    subw a1, a1, t4
    sraiw t2, t2, 16
    mul t5, t2, a0
    srai t5, t5, 16
    sext.w t5, t5              # left
    sraiw t1, t1, 16
    mul t6, a1, t1
    srai t6, t6, 16
    sext.w t6, t6              # right
    slt a0, t6, t5
    xori a0, a0, 1
    ret

# P_PointOnDivlineSide(a0 = x, a1 = y, a2 = divline) -> 0/1 (spec 05 §1.2)
.globl P_PointOnDivlineSide
P_PointOnDivlineSide:
    lw t1, 8(a2)               # dx
    lw t2, 12(a2)              # dy
    bnez t1, 2f
    lw t3, 0(a2)
    bgt a0, t3, 1f
    sgt a0, t2, zero
    ret
1:  slt a0, t2, zero
    ret
2:  bnez t2, 4f
    lw t3, 4(a2)
    bgt a1, t3, 3f
    slt a0, t1, zero
    ret
3:  sgt a0, t1, zero
    ret
4:  lw t3, 0(a2)
    lw t4, 4(a2)
    subw a0, a0, t3            # dx
    subw a1, a1, t4            # dy
    xor t5, t2, t1
    xor t5, t5, a0
    xor t5, t5, a1
    bgez t5, 5f
    xor t5, t2, a0
    slt a0, t5, zero
    ret
5:  sraiw t2, t2, 8
    sraiw a0, a0, 8
    mul t5, t2, a0
    srai t5, t5, 16
    sext.w t5, t5              # left
    sraiw a1, a1, 8
    sraiw t1, t1, 8
    mul t6, a1, t1
    srai t6, t6, 16
    sext.w t6, t6              # right
    slt a0, t6, t5
    xori a0, a0, 1
    ret

# P_BoxOnLineSide(a0 = box, a1 = line) -> 0, 1 or -1 (crosses)
.globl P_BoxOnLineSide
P_BoxOnLineSide:
    FENTER 3
    mv s0, a0
    mv s1, a1
    lw t0, LN_SLOPETYPE(a1)
    ld t1, LN_V1(a1)
    li t2, ST_HORIZONTAL
    bne t0, t2, 1f
    lw t3, VX_Y(t1)
    lw t4, LN_DX(a1)
    lw t5, BOXTOP(a0)
    sgt s2, t5, t3
    lw t5, BOXBOTTOM(a0)
    sgt a0, t5, t3
    bgez t4, 8f
    xori s2, s2, 1
    xori a0, a0, 1
    j 8f
1:  li t2, ST_VERTICAL
    bne t0, t2, 2f
    lw t3, VX_X(t1)
    lw t4, LN_DY(a1)
    lw t5, BOXRIGHT(a0)
    slt s2, t5, t3
    lw t5, BOXLEFT(a0)
    slt a0, t5, t3
    bgez t4, 8f
    xori s2, s2, 1
    xori a0, a0, 1
    j 8f
2:  li t2, ST_POSITIVE
    bne t0, t2, 3f
    lw a0, BOXLEFT(s0)
    lw a1, BOXTOP(s0)
    mv a2, s1
    call P_PointOnLineSide
    mv s2, a0
    lw a0, BOXRIGHT(s0)
    lw a1, BOXBOTTOM(s0)
    mv a2, s1
    call P_PointOnLineSide
    j 8f
3:  lw a0, BOXRIGHT(s0)
    lw a1, BOXTOP(s0)
    mv a2, s1
    call P_PointOnLineSide
    mv s2, a0
    lw a0, BOXLEFT(s0)
    lw a1, BOXBOTTOM(s0)
    mv a2, s1
    call P_PointOnLineSide
8:  beq a0, s2, 9f
    li a0, -1
9:  FLEAVE 3

# P_InterceptVector(a0 = v2 (trace), a1 = v1 (other line)) -> crossing fraction (spec 05 §1.4)
.globl P_InterceptVector
P_InterceptVector:
    lw t0, 0(a0)               # v2.x
    lw t1, 4(a0)               # v2.y
    lw t2, 8(a0)               # v2.dx
    lw t3, 12(a0)              # v2.dy
    lw t4, 0(a1)               # v1.x
    lw t5, 4(a1)               # v1.y
    lw a2, 8(a1)               # v1.dx
    lw a3, 12(a1)              # v1.dy
    sraiw a4, a3, 8
    FIXMUL a4, a4, t2
    sraiw a5, a2, 8
    FIXMUL a5, a5, t3
    subw a4, a4, a5            # den
    beqz a4, 1f
    subw a5, t4, t0
    sraiw a5, a5, 8
    FIXMUL a5, a5, a3
    subw a6, t1, t5
    sraiw a6, a6, 8
    FIXMUL a6, a6, a2
    addw a0, a5, a6            # num
    mv a1, a4
    tail FixedDiv
1:  li a0, 0
    ret

# P_LineOpening(a0 = line): sets opentop, openbottom, openrange, lowfloor (spec 05 §1.5)
.globl P_LineOpening
P_LineOpening:
    lw t0, LN_SIDENUM1(a0)
    li t1, -1
    bne t0, t1, 1f
    la t0, openrange
    sw zero, 0(t0)
    ret
1:  ld t0, LN_FRONTSECTOR(a0)
    ld t1, LN_BACKSECTOR(a0)
    lw t2, SEC_CEILINGHEIGHT(t0)
    lw t3, SEC_CEILINGHEIGHT(t1)
    blt t2, t3, 2f
    mv t2, t3
2:  la t4, opentop
    sw t2, 0(t4)
    lw t3, SEC_FLOORHEIGHT(t0)
    lw t4, SEC_FLOORHEIGHT(t1)
    ble t3, t4, 3f
    mv t5, t3                  # openbottom = front floor
    mv t6, t4                  # lowfloor = back floor
    j 4f
3:  mv t5, t4
    mv t6, t3
4:  la t0, openbottom
    sw t5, 0(t0)
    la t0, lowfloor
    sw t6, 0(t0)
    subw t2, t2, t5
    la t0, openrange
    sw t2, 0(t0)
    ret

# p1_blockindex(a0 = x, a1 = y) -> a0 = cell index or -1 if outside (private helper, leaf)
.globl p1_blockindex
p1_blockindex:
    la t0, bmaporgx
    lw t0, 0(t0)
    subw a0, a0, t0
    sraiw a0, a0, MAPBLOCKSHIFT
    la t0, bmaporgy
    lw t0, 0(t0)
    subw a1, a1, t0
    sraiw a1, a1, MAPBLOCKSHIFT
# p1_cellindex(a0 = column, a1 = row) -> a0 = cell index or -1 (outside grid or beyond the stored cells)
.globl p1_cellindex
p1_cellindex:
    bltz a0, 1f
    bltz a1, 1f
    la t0, bmapwidth
    lw t0, 0(t0)
    bge a0, t0, 1f
    la t1, bmapheight
    lw t1, 0(t1)
    bge a1, t1, 1f
    mulw t1, a1, t0
    addw a0, a0, t1
    la t0, p1_numblockcells
    lw t0, 0(t0)
    bgeu a0, t0, 1f
    ret
1:  li a0, -1
    ret

# P_UnsetThingPosition(a0 = thing)
.globl P_UnsetThingPosition
P_UnsetThingPosition:
    lw t0, MO_FLAGS(a0)
    andi t1, t0, MF_NOT_IN_SECTOR_LIST
    bnez t1, 2f
    ld t2, MO_SNEXT(a0)
    ld t3, MO_SPREV(a0)
    beqz t2, 1f
    sd t3, MO_SPREV(t2)
1:  beqz t3, 11f
    sd t2, MO_SNEXT(t3)
    j 2f
11: ld t4, MO_SUBSECTOR(a0)
    ld t4, SS_SECTOR(t4)
    sd t2, SEC_THINGLIST(t4)
2:  andi t1, t0, MF_NOT_IN_BLOCKMAP
    bnez t1, 9f
    ld t2, MO_BNEXT(a0)
    ld t3, MO_BPREV(a0)
    beqz t2, 3f
    sd t3, MO_BPREV(t2)
3:  beqz t3, 4f
    sd t2, MO_BNEXT(t3)
    ret
4:  mv a2, a0
    lw a0, MO_X(a2)
    lw a1, MO_Y(a2)
    mv a3, t2
    addi sp, sp, -16
    sd ra, 0(sp)
    call p1_blockindex
    ld ra, 0(sp)
    addi sp, sp, 16
    bltz a0, 9f
    la t0, blocklinks
    ld t0, 0(t0)
    slli a0, a0, 3
    add t0, t0, a0
    sd a3, 0(t0)
9:  ret

# P_SetThingPosition(a0 = thing): link into subsector/sector and block lists
.globl P_SetThingPosition
P_SetThingPosition:
    FENTER 1
    mv s0, a0
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    call R_PointInSubsector
    sd a0, MO_SUBSECTOR(s0)
    lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_NOT_IN_SECTOR_LIST
    bnez t1, 2f
    ld t2, SS_SECTOR(a0)
    sd zero, MO_SPREV(s0)
    ld t3, SEC_THINGLIST(t2)
    sd t3, MO_SNEXT(s0)
    beqz t3, 1f
    sd s0, MO_SPREV(t3)
1:  sd s0, SEC_THINGLIST(t2)
2:  lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_NOT_IN_BLOCKMAP
    bnez t1, 9f
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    call p1_blockindex
    bltz a0, 5f
    la t0, blocklinks
    ld t0, 0(t0)
    slli a0, a0, 3
    add t0, t0, a0
    sd zero, MO_BPREV(s0)
    ld t1, 0(t0)
    sd t1, MO_BNEXT(s0)
    beqz t1, 4f
    sd s0, MO_BPREV(t1)
4:  sd s0, 0(t0)
    j 9f
5:  sd zero, MO_BNEXT(s0)
    sd zero, MO_BPREV(s0)
9:  FLEAVE 1

# P_BlockLinesIterator(a0 = column, a1 = row, a2 = func(line) -> bool) -> bool
.globl P_BlockLinesIterator
P_BlockLinesIterator:
    FENTER 2
    mv s1, a2
    call p1_cellindex
    bltz a0, 8f
    la t0, blockmap
    ld t0, 0(t0)
    slli a0, a0, 1
    add t0, t0, a0
    lh t1, 0(t0)               # offset (signed 16-bit)
    la t0, blockmaplump
    ld t0, 0(t0)
    slli t1, t1, 1
    add s0, t0, t1             # list
1:  lh t0, 0(s0)
    li t1, -1
    beq t0, t1, 8f
    addi s0, s0, 2
    li t1, SIZEOF_LINE
    mul t0, t0, t1
    la t1, lines
    ld t1, 0(t1)
    add a0, t1, t0
    la t2, validcount
    lw t2, 0(t2)
    lw t3, LN_VALIDCOUNT(a0)
    beq t2, t3, 1b
    sw t2, LN_VALIDCOUNT(a0)
    jalr s1
    bnez a0, 1b
    j 9f
8:  li a0, 1
9:  FLEAVE 2

# P_BlockThingsIterator(a0 = column, a1 = row, a2 = func(mobj) -> bool) -> bool
.globl P_BlockThingsIterator
P_BlockThingsIterator:
    FENTER 2
    mv s1, a2
    call p1_cellindex
    bltz a0, 8f
    la t0, blocklinks
    ld t0, 0(t0)
    slli a0, a0, 3
    add t0, t0, a0
    ld s0, 0(t0)
1:  beqz s0, 8f
    mv a0, s0
    jalr s1
    beqz a0, 9f
    ld s0, MO_BNEXT(s0)
    j 1b
8:  li a0, 1
9:  FLEAVE 2

# p_addintercept(a0 = frac, a1 = kind (1 line, 0 thing), a2 = pointer)
# Stores a crossing; from the 131st on applies the overflow effects of spec 05 §14.2.
p_addintercept:
    la t0, p1_intercept_p
    ld t1, 0(t0)
    la t2, intercepts
    sub t3, t1, t2
    srli t3, t3, 4             # n = index of this crossing (0-based)
    li t4, 130
    blt t3, t4, 8f
    # overflow effects: crossing number n+1
    li t4, 130
    bne t3, t4, 1f
    la t5, openbottom          # 131st
    sw a1, 0(t5)
    j 8f
1:  li t4, 142
    bne t3, t4, 2f
    la t5, bulletslope         # 143rd
    sw a1, 0(t5)
    j 8f
2:  la t5, playerstarts
    sraiw t6, a0, 16           # high
    li t4, 144
    bne t3, t4, 3f
    sh a0, 0*SIZEOF_MAPTHING+MT_ANGLE(t5)   # 145th
    sh t6, 0*SIZEOF_MAPTHING+MT_TYPEF(t5)
    sh a1, 0*SIZEOF_MAPTHING+MT_OPTIONS(t5)
    sh zero, 1*SIZEOF_MAPTHING+MT_XPOS(t5)
    j 8f
3:  li t4, 145
    bne t3, t4, 4f
    sh a0, 1*SIZEOF_MAPTHING+MT_TYPEF(t5)   # 146th
    sh t6, 1*SIZEOF_MAPTHING+MT_OPTIONS(t5)
    sh a1, 2*SIZEOF_MAPTHING+MT_XPOS(t5)
    sh zero, 2*SIZEOF_MAPTHING+MT_YPOS(t5)
    j 8f
4:  li t4, 146
    bne t3, t4, 5f
    sh a0, 2*SIZEOF_MAPTHING+MT_OPTIONS(t5) # 147th
    sh t6, 3*SIZEOF_MAPTHING+MT_XPOS(t5)
    sh a1, 3*SIZEOF_MAPTHING+MT_YPOS(t5)
    sh zero, 3*SIZEOF_MAPTHING+MT_ANGLE(t5)
    j 8f
5:  li t4, 147
    bne t3, t4, 6f
    la t5, bmapwidth           # 148th
    sw a1, 0(t5)
    j 8f
6:  li t4, 148
    bne t3, t4, 7f
    la t5, bmaporgx            # 149th
    sw a0, 0(t5)
    la t5, bmaporgy
    sw a1, 0(t5)
    j 8f
7:  li t4, 149
    bne t3, t4, 8f
    la t5, bmapheight          # 150th
    sw a0, 0(t5)
8:  li t4, MAXINTERCEPTS_ALLOC
    bgeu t3, t4, 9f
    sw a0, IC_FRAC(t1)
    sw a1, IC_ISALINE(t1)
    sd a2, IC_D(t1)
    addi t1, t1, SIZEOF_INTERCEPT
    sd t1, 0(t0)
9:  ret

# PIT_AddLineIntercepts(a0 = line) -> bool
PIT_AddLineIntercepts:
    FENTER 3
    addi sp, sp, -16
    mv s0, a0
    la t0, trace
    lw t1, 8(t0)
    lw t2, 12(t0)
    li t3, 16*FRACUNIT
    bgt t1, t3, 1f
    bgt t2, t3, 1f
    li t3, -16*FRACUNIT
    blt t1, t3, 1f
    blt t2, t3, 1f
    # short trace: start and end against the line
    lw a0, 0(t0)
    lw a1, 4(t0)
    mv a2, s0
    call P_PointOnLineSide
    mv s1, a0
    la t0, trace
    lw a0, 0(t0)
    lw t1, 8(t0)
    addw a0, a0, t1
    lw a1, 4(t0)
    lw t1, 12(t0)
    addw a1, a1, t1
    mv a2, s0
    call P_PointOnLineSide
    j 2f
1:  ld t1, LN_V1(s0)
    lw a0, VX_X(t1)
    lw a1, VX_Y(t1)
    la a2, trace
    call P_PointOnDivlineSide
    mv s1, a0
    ld t1, LN_V2(s0)
    lw a0, VX_X(t1)
    lw a1, VX_Y(t1)
    la a2, trace
    call P_PointOnDivlineSide
2:  beq a0, s1, 8f
    ld t1, LN_V1(s0)
    lw t2, VX_X(t1)
    sw t2, 0(sp)
    lw t2, VX_Y(t1)
    sw t2, 4(sp)
    lw t2, LN_DX(s0)
    sw t2, 8(sp)
    lw t2, LN_DY(s0)
    sw t2, 12(sp)
    la a0, trace
    mv a1, sp
    call P_InterceptVector
    bltz a0, 8f
    la t0, p_earlyout
    lw t0, 0(t0)
    beqz t0, 3f
    li t1, FRACUNIT
    bge a0, t1, 3f
    ld t1, LN_BACKSECTOR(s0)
    bnez t1, 3f
    li a0, 0
    j 9f
3:  li a1, 1
    mv a2, s0
    call p_addintercept
8:  li a0, 1
9:  addi sp, sp, 16
    FLEAVE 3

# PIT_AddThingIntercepts(a0 = thing) -> bool
PIT_AddThingIntercepts:
    FENTER 6
    addi sp, sp, -16
    mv s0, a0
    la t0, trace
    lw t1, 8(t0)
    lw t2, 12(t0)
    xor t3, t1, t2
    lw t4, MO_X(s0)
    lw t5, MO_Y(s0)
    lw t6, MO_RADIUS(s0)
    subw s1, t4, t6            # x1 = x - r
    addw s3, t4, t6            # x2 = x + r
    blez t3, 1f
    addw s2, t5, t6            # positive: y1 = y + r, y2 = y - r
    subw s4, t5, t6
    j 2f
1:  subw s2, t5, t6            # y1 = y - r, y2 = y + r
    addw s4, t5, t6
2:  mv a0, s1
    mv a1, s2
    la a2, trace
    call P_PointOnDivlineSide
    mv s5, a0
    mv a0, s3
    mv a1, s4
    la a2, trace
    call P_PointOnDivlineSide
    beq a0, s5, 8f
    sw s1, 0(sp)
    sw s2, 4(sp)
    subw t0, s3, s1
    sw t0, 8(sp)
    subw t0, s4, s2
    sw t0, 12(sp)
    la a0, trace
    mv a1, sp
    call P_InterceptVector
    bltz a0, 8f
    li a1, 0
    mv a2, s0
    call p_addintercept
8:  li a0, 1
    addi sp, sp, 16
    FLEAVE 6

# P_TraverseIntercepts(a0 = func, a1 = maxfrac) -> bool
.globl P_TraverseIntercepts
P_TraverseIntercepts:
    FENTER 4
    mv s0, a0
    mv s1, a1
    la t0, p1_intercept_p
    ld t0, 0(t0)
    la t1, intercepts
    sub s2, t0, t1
    srli s2, s2, 4             # count
1:  beqz s2, 8f
    addi s2, s2, -1
    li t2, MAXINT              # dist
    li s3, 0                   # in
    la t0, intercepts
    la t1, p1_intercept_p
    ld t1, 0(t1)
2:  bgeu t0, t1, 3f
    lw t3, IC_FRAC(t0)
    bge t3, t2, 21f
    mv t2, t3
    mv s3, t0
21: addi t0, t0, SIZEOF_INTERCEPT
    j 2b
3:  bgt t2, s1, 8f
    mv a0, s3
    jalr s0
    beqz a0, 9f
    li t0, MAXINT
    sw t0, IC_FRAC(s3)
    j 1b
8:  li a0, 1
9:  FLEAVE 4

# P_PathTraverse(a0 = x1, a1 = y1, a2 = x2, a3 = y2, a4 = flags, a5 = func(intercept) -> bool) -> bool
# (spec 05 §7)
.globl P_PathTraverse
P_PathTraverse:
    FENTER 12
    addi sp, sp, -32
    mv s0, a4
    mv s1, a5
    andi t0, a4, PT_EARLYOUT
    la t1, p_earlyout
    sw t0, 0(t1)
    la t0, validcount
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    la t0, p1_intercept_p
    la t1, intercepts
    sd t1, 0(t0)
    la t0, bmaporgx
    lw t5, 0(t0)
    la t0, bmaporgy
    lw t6, 0(t0)
    subw t0, a0, t5
    slli t0, t0, 41
    bnez t0, 1f
    li t0, FRACUNIT
    addw a0, a0, t0
1:  subw t0, a1, t6
    slli t0, t0, 41
    bnez t0, 2f
    li t0, FRACUNIT
    addw a1, a1, t0
2:  la t0, trace
    sw a0, 0(t0)
    sw a1, 4(t0)
    subw t1, a2, a0
    sw t1, 8(t0)
    subw t1, a3, a1
    sw t1, 12(t0)
    subw a0, a0, t5            # x1 rel
    subw a1, a1, t6            # y1 rel
    subw a2, a2, t5            # x2 rel
    subw a3, a3, t6            # y2 rel
    sraiw s2, a0, MAPBLOCKSHIFT  # mapx = xt1
    sraiw s3, a1, MAPBLOCKSHIFT  # mapy = yt1
    sraiw s4, a2, MAPBLOCKSHIFT  # xt2
    sraiw s5, a3, MAPBLOCKSHIFT  # yt2
    sw a0, 0(sp)
    sw a1, 4(sp)
    sw a2, 8(sp)
    sw a3, 12(sp)
    # x direction
    sraiw t0, a0, 7
    li t1, 0xffff
    and t0, t0, t1             # fraction of x1 in cells
    ble s4, s2, 3f
    li s6, 1
    li t1, FRACUNIT
    subw t0, t1, t0
    j 4f
3:  bge s4, s2, 5f
    li s6, -1
4:  sw t0, 16(sp)              # partial
    subw a0, a3, a1            # y2 - y1
    lw t1, 8(sp)
    lw t2, 0(sp)
    subw a1, t1, t2
    bgez a1, 41f
    negw a1, a1
41: call FixedDiv
    mv s11, a0                 # ystep
    j 6f
5:  li s6, 0
    li t0, FRACUNIT
    sw t0, 16(sp)
    li s11, 256*FRACUNIT
6:  lw a0, 16(sp)
    FIXMUL t0, a0, s11
    lw t1, 4(sp)
    sraiw t1, t1, 7
    addw s9, t1, t0            # yintercept
    # y direction
    lw t1, 4(sp)
    sraiw t0, t1, 7
    li t1, 0xffff
    and t0, t0, t1
    ble s5, s3, 7f
    li s7, 1
    li t1, FRACUNIT
    subw t0, t1, t0
    j 71f
7:  bge s5, s3, 72f
    li s7, -1
71: sw t0, 16(sp)
    lw t1, 8(sp)
    lw t2, 0(sp)
    subw a0, t1, t2            # x2 - x1
    lw t1, 12(sp)
    lw t2, 4(sp)
    subw a1, t1, t2
    bgez a1, 73f
    negw a1, a1
73: call FixedDiv
    mv s10, a0                 # xstep
    j 74f
72: li s7, 0
    li t0, FRACUNIT
    sw t0, 16(sp)
    li s10, 256*FRACUNIT
74: lw a0, 16(sp)
    FIXMUL t0, a0, s10
    lw t1, 0(sp)
    sraiw t1, t1, 7
    addw s8, t1, t0            # xintercept
    # walk
    sw zero, 20(sp)            # count
10: lw t0, 20(sp)
    li t1, 64
    bge t0, t1, 20f
    andi t0, s0, PT_ADDLINES
    beqz t0, 11f
    mv a0, s2
    mv a1, s3
    la a2, PIT_AddLineIntercepts
    call P_BlockLinesIterator
    beqz a0, 99f
11: andi t0, s0, PT_ADDTHINGS
    beqz t0, 12f
    mv a0, s2
    mv a1, s3
    la a2, PIT_AddThingIntercepts
    call P_BlockThingsIterator
    beqz a0, 99f
12: bne s2, s4, 13f
    beq s3, s5, 20f
13: sraiw t0, s9, 16
    bne t0, s3, 14f
    addw s9, s9, s11
    addw s2, s2, s6
    j 15f
14: sraiw t0, s8, 16
    bne t0, s2, 15f
    addw s8, s8, s10
    addw s3, s3, s7
15: lw t0, 20(sp)
    addi t0, t0, 1
    sw t0, 20(sp)
    j 10b
20: mv a0, s1
    li a1, FRACUNIT
    call P_TraverseIntercepts
99: addi sp, sp, 32
    FLEAVE 12
