# r_bsp.s - walk through the split tree, wall pieces, closed columns (spec 09 §5.1, §15)
.include "defs.inc"

.equ SANG180, -0x80000000
.equ MAXSEGS, 32
.equ MAXDRAWSEGS, 256
.equ SIZEOF_DRAWSEG, 64

.section .text

.globl R_ClearDrawSegs
R_ClearDrawSegs:
    la t0, drawsegs
    la t1, ds_p
    sd t0, 0(t1)
    ret

.globl R_ClearClipSegs
R_ClearClipSegs:
    la t0, solidsegs
    li t1, -0x7fffffff
    sw t1, 0(t0)
    li t1, -1
    sw t1, 4(t0)
    la t1, viewwidth
    lw t1, 0(t1)
    sw t1, 8(t0)
    li t1, 0x7fffffff
    sw t1, 12(t0)
    addi t0, t0, 16
    la t1, newend
    sd t0, 0(t1)
    ret

# R_ClipSolidWallSegment(first, last)
R_ClipSolidWallSegment:
    FENTER 4
    mv s0, a0
    mv s1, a1
    la s2, solidsegs
    addiw t0, s0, -1
1:  lw t1, 4(s2)
    bge t1, t0, 2f
    addi s2, s2, 8
    j 1b
2:  lw t1, 0(s2)
    bge s0, t1, 5f
    addiw t2, t1, -1
    bge s1, t2, 4f
    mv a0, s0
    mv a1, s1
    call R_StoreWallRange
    la t2, newend
    ld t0, 0(t2)
    addi t1, t0, 8
    sd t1, 0(t2)
3:  beq t0, s2, 31f
    ld t1, -8(t0)
    sd t1, 0(t0)
    addi t0, t0, -8
    j 3b
31: sw s0, 0(s2)
    sw s1, 4(s2)
    j 99f
4:  mv a0, s0
    addiw a1, t1, -1
    call R_StoreWallRange
    sw s0, 0(s2)
5:  lw t1, 4(s2)
    ble s1, t1, 99f
    mv s3, s2
6:  lw t1, 8(s3)
    addiw t1, t1, -1
    blt s1, t1, 8f
    lw a0, 4(s3)
    addiw a0, a0, 1
    lw a1, 8(s3)
    addiw a1, a1, -1
    call R_StoreWallRange
    addi s3, s3, 8
    lw t1, 4(s3)
    bgt s1, t1, 6b
    sw t1, 4(s2)
    j 9f
8:  lw a0, 4(s3)
    addiw a0, a0, 1
    mv a1, s1
    call R_StoreWallRange
    sw s1, 4(s2)
9:  beq s3, s2, 99f
    la t3, newend
    ld t0, 0(t3)
10: mv t1, s3
    addi s3, s3, 8
    beq t1, t0, 11f
    addi s2, s2, 8
    ld t2, 0(s3)
    sd t2, 0(s2)
    j 10b
11: addi s2, s2, 8
    sd s2, 0(t3)
99: FLEAVE 4

# R_ClipPassWallSegment(first, last)
R_ClipPassWallSegment:
    FENTER 3
    mv s0, a0
    mv s1, a1
    la s2, solidsegs
    addiw t0, s0, -1
1:  lw t1, 4(s2)
    bge t1, t0, 2f
    addi s2, s2, 8
    j 1b
2:  lw t1, 0(s2)
    bge s0, t1, 5f
    addiw t2, t1, -1
    bge s1, t2, 4f
    mv a0, s0
    mv a1, s1
    call R_StoreWallRange
    j 99f
4:  mv a0, s0
    addiw a1, t1, -1
    call R_StoreWallRange
5:  lw t1, 4(s2)
    ble s1, t1, 99f
6:  lw t1, 8(s2)
    addiw t1, t1, -1
    blt s1, t1, 8f
    lw a0, 4(s2)
    addiw a0, a0, 1
    lw a1, 8(s2)
    addiw a1, a1, -1
    call R_StoreWallRange
    addi s2, s2, 8
    lw t1, 4(s2)
    ble s1, t1, 99f
    j 6b
8:  lw a0, 4(s2)
    addiw a0, a0, 1
    mv a1, s1
    call R_StoreWallRange
99: FLEAVE 3

# rb_ClipAngles: s1 = angle1, s2 = angle2 (relative), s3 = span.
# Returns a0 = 1 if not visible; else a0 = 0 and a1 = x1, a2 = x2.
rb_ClipAngles:
    la t0, clipangle
    lw t0, 0(t0)
    slliw t1, t0, 1             # 2*clipangle
    addw t2, s1, t0
    bleu t2, t1, 1f
    subw t2, t2, t1
    bgeu t2, s3, 9f
    mv s1, t0
1:  subw t2, t0, s2
    bleu t2, t1, 2f
    subw t2, t2, t1
    bgeu t2, s3, 9f
    negw s2, t0
2:  li t3, ANG90
    la t4, viewangletox
    addw t2, s1, t3
    srliw t2, t2, 19
    slli t2, t2, 2
    add t2, t2, t4
    lw a1, 0(t2)
    addw t2, s2, t3
    srliw t2, t2, 19
    slli t2, t2, 2
    add t2, t2, t4
    lw a2, 0(t2)
    li a0, 0
    ret
9:  li a0, 1
    ret

# R_AddLine(seg)
R_AddLine:
    FENTER 4
    mv s0, a0
    la t0, curline
    sd s0, 0(t0)
    ld t0, SG_V1(s0)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    call R_PointToAngle
    mv s1, a0
    ld t0, SG_V2(s0)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    call R_PointToAngle
    mv s2, a0
    subw s3, s1, s2             # span
    li t0, SANG180
    bgeu s3, t0, 99f
    la t0, rw_angle1
    sw s1, 0(t0)
    la t0, viewangle
    lw t0, 0(t0)
    subw s1, s1, t0
    subw s2, s2, t0
    call rb_ClipAngles
    bnez a0, 99f
    beq a1, a2, 99f
    mv s1, a1
    addiw s2, a2, -1
    ld t0, SG_BACKSECTOR(s0)
    la t1, backsector
    sd t0, 0(t1)
    beqz t0, 50f
    la t1, frontsector
    ld t1, 0(t1)
    lw t2, SEC_CEILINGHEIGHT(t0)
    lw t3, SEC_FLOORHEIGHT(t1)
    ble t2, t3, 50f
    lw t4, SEC_FLOORHEIGHT(t0)
    lw t5, SEC_CEILINGHEIGHT(t1)
    bge t4, t5, 50f
    bne t2, t5, 40f
    bne t4, t3, 40f
    lw t2, SEC_CEILINGPIC(t0)
    lw t3, SEC_CEILINGPIC(t1)
    bne t2, t3, 40f
    lw t2, SEC_FLOORPIC(t0)
    lw t3, SEC_FLOORPIC(t1)
    bne t2, t3, 40f
    lh t2, SEC_LIGHTLEVEL(t0)
    lh t3, SEC_LIGHTLEVEL(t1)
    bne t2, t3, 40f
    ld t2, SG_SIDEDEF(s0)
    lw t2, SD_MIDTEXTURE(t2)
    beqz t2, 99f
40: mv a0, s1
    mv a1, s2
    call R_ClipPassWallSegment
    j 99f
50: mv a0, s1
    mv a1, s2
    call R_ClipSolidWallSegment
99: FLEAVE 4

# R_CheckBBox(box) -> 1 if possibly visible
R_CheckBBox:
    FENTER 4
    mv s0, a0
    la t0, viewx
    lw t0, 0(t0)
    la t1, viewy
    lw t1, 0(t1)
    lw t2, BOXLEFT(s0)
    li t3, 0
    ble t0, t2, 1f
    lw t2, BOXRIGHT(s0)
    li t3, 1
    blt t0, t2, 1f
    li t3, 2
1:  lw t2, BOXTOP(s0)
    li t4, 0
    bge t1, t2, 2f
    lw t2, BOXBOTTOM(s0)
    li t4, 4
    bgt t1, t2, 2f
    li t4, 8
2:  add t3, t3, t4              # boxpos
    li t4, 5
    beq t3, t4, 90f
    la t4, rb_checkcoord
    slli t3, t3, 2
    add s3, t4, t3
    lbu t0, 0(s3)
    slli t0, t0, 2
    add t0, t0, s0
    lw a0, 0(t0)
    lbu t0, 1(s3)
    slli t0, t0, 2
    add t0, t0, s0
    lw a1, 0(t0)
    call R_PointToAngle
    la t0, viewangle
    lw t0, 0(t0)
    subw s1, a0, t0
    lbu t0, 2(s3)
    slli t0, t0, 2
    add t0, t0, s0
    lw a0, 0(t0)
    lbu t0, 3(s3)
    slli t0, t0, 2
    add t0, t0, s0
    lw a1, 0(t0)
    call R_PointToAngle
    la t0, viewangle
    lw t0, 0(t0)
    subw s2, a0, t0
    subw s3, s1, s2             # span
    li t0, SANG180
    bgeu s3, t0, 90f
    call rb_ClipAngles
    bnez a0, 91f
    beq a1, a2, 91f
    addiw a2, a2, -1            # sx2
    la t0, solidsegs
3:  lw t1, 4(t0)
    bge t1, a2, 4f
    addi t0, t0, 8
    j 3b
4:  lw t2, 0(t0)
    blt a1, t2, 90f
    bgt a2, t1, 90f
91: li a0, 0
    FLEAVE 4
90: li a0, 1
    FLEAVE 4

# R_Subsector(num)
R_Subsector:
    FENTER 4
    la t0, subsectors
    ld t0, 0(t0)
    slli t1, a0, 4
    add s0, t0, t1
    ld s1, SS_SECTOR(s0)
    la t0, frontsector
    sd s1, 0(t0)
    la t0, viewz
    lw s2, 0(t0)
    li t0, 0
    lw a0, SEC_FLOORHEIGHT(s1)
    bge a0, s2, 1f
    lw a1, SEC_FLOORPIC(s1)
    lh a2, SEC_LIGHTLEVEL(s1)
    call R_FindPlane
    mv t0, a0
1:  la t1, floorplane
    sd t0, 0(t1)
    lw a0, SEC_CEILINGHEIGHT(s1)
    lw a1, SEC_CEILINGPIC(s1)
    bgt a0, s2, 2f
    la t0, skyflatnum
    lw t0, 0(t0)
    li t1, 0
    bne a1, t0, 3f
2:  lh a2, SEC_LIGHTLEVEL(s1)
    call R_FindPlane
    mv t1, a0
3:  la t0, ceilingplane
    sd t1, 0(t0)
    mv a0, s1
    call R_AddSprites
    lw s2, SS_NUMLINES(s0)
    lw t0, SS_FIRSTLINE(s0)
    li t1, SIZEOF_SEG
    mul t0, t0, t1
    la t1, segs
    ld t1, 0(t1)
    add s3, t1, t0
4:  blez s2, 5f
    mv a0, s3
    call R_AddLine
    addi s3, s3, SIZEOF_SEG
    addiw s2, s2, -1
    j 4b
5:  la t0, newend
    ld t0, 0(t0)
    la t1, solidsegs
    sub t0, t0, t1
    srai t0, t0, 3
    li t1, MAXSEGS
    ble t0, t1, 6f
    FATAL "R_Subsector: solidsegs overflow"
6:  FLEAVE 4

# R_RenderBSPNode(bspnum)
.globl R_RenderBSPNode
R_RenderBSPNode:
    FENTER 2
1:  li t0, NF_SUBSECTOR
    and t1, a0, t0
    bnez t1, 5f
    la t0, nodes
    ld t0, 0(t0)
    li t1, SIZEOF_NODE
    mul t1, t1, a0
    add s0, t0, t1
    la t0, viewx
    lw a0, 0(t0)
    la t0, viewy
    lw a1, 0(t0)
    mv a2, s0
    call R_PointOnSideL
    mv s1, a0
    slli t0, s1, 2
    add t0, t0, s0
    lw a0, ND_CHILDREN(t0)
    call R_RenderBSPNode
    xori s1, s1, 1
    slli t0, s1, 4
    add a0, s0, t0
    addi a0, a0, ND_BBOX
    call R_CheckBBox
    beqz a0, 9f
    slli t0, s1, 2
    add t0, t0, s0
    lw a0, ND_CHILDREN(t0)
    j 1b
5:  li t0, -1
    bne a0, t0, 6f
    li a0, 0
    j 7f
6:  li t0, 0x7fff
    and a0, a0, t0
7:  call R_Subsector
9:  FLEAVE 2

.section .rodata
rb_checkcoord:
    .byte 3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0
    .byte 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0
    .byte 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0

.section .bss
.balign 8
.globl curline
curline: .dword 0
.globl frontsector
frontsector: .dword 0
.globl backsector
backsector: .dword 0
.globl ds_p
ds_p: .dword 0
newend: .dword 0
.globl rw_angle1
rw_angle1: .word 0
.balign 8
solidsegs: .space 1024*8
.globl drawsegs
drawsegs: .space (MAXDRAWSEGS+1)*SIZEOF_DRAWSEG
