# p_sight.s - line of sight (spec 05 §13)
.include "defs.inc"

.section .bss
.balign 8
p_strace: .space 16            # x, y, dx, dy
p_t2x: .space 4
p_t2y: .space 4
p_sightzstart: .space 4
p_stopslope: .space 4
p_sbottomslope: .space 4
.balign 8

.section .text

# p_divlineside(a0 = x, a1 = y, a2 = divline) -> 0 front, 1 back, 2 on the line (spec 05 §13.3), leaf
p_divlineside:
    lw t0, 0(a2)
    lw t1, 4(a2)
    lw t2, 8(a2)
    lw t3, 12(a2)
    bnez t2, 3f
    bne a0, t0, 1f
    li a0, 2
    ret
1:  bgt a0, t0, 2f
    sgt a0, t3, zero
    ret
2:  slt a0, t3, zero
    ret
3:  bnez t3, 6f
    bne a0, t1, 4f             # x compared with the line's y (original mistake)
    li a0, 2
    ret
4:  bgt a1, t1, 5f
    slt a0, t2, zero
    ret
5:  sgt a0, t2, zero
    ret
6:  subw a0, a0, t0
    subw a1, a1, t1
    sraiw t3, t3, 16
    sraiw a0, a0, 16
    mulw t4, t3, a0            # left
    sraiw a1, a1, 16
    sraiw t2, t2, 16
    mulw t5, a1, t2            # right
    blt t5, t4, 7f
    beq t5, t4, 8f
    li a0, 1
    ret
7:  li a0, 0
    ret
8:  li a0, 2
    ret

# p_crosssubsector(a0 = subsector number) -> bool (no blocking line)
p_crosssubsector:
    FENTER 6
    addi sp, sp, -16
    la t0, subsectors
    ld t0, 0(t0)
    slli a0, a0, 4
    add t0, t0, a0
    lw s1, SS_NUMLINES(t0)
    lw t1, SS_FIRSTLINE(t0)
    li t2, SIZEOF_SEG
    mul t1, t1, t2
    la t2, segs
    ld t2, 0(t2)
    add s0, t2, t1             # seg
1:  beqz s1, 90f
    ld s2, SG_LINEDEF(s0)
    la t0, validcount
    lw t0, 0(t0)
    lw t1, LN_VALIDCOUNT(s2)
    beq t0, t1, 50f
    sw t0, LN_VALIDCOUNT(s2)
    ld t0, LN_V1(s2)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    la a2, p_strace
    call p_divlineside
    mv s3, a0
    ld t0, LN_V2(s2)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    la a2, p_strace
    call p_divlineside
    beq a0, s3, 50f
    ld t0, LN_V1(s2)
    ld t1, LN_V2(s2)
    lw t2, VX_X(t0)
    lw t3, VX_Y(t0)
    sw t2, 0(sp)
    sw t3, 4(sp)
    lw t4, VX_X(t1)
    subw t4, t4, t2
    sw t4, 8(sp)
    lw t4, VX_Y(t1)
    subw t4, t4, t3
    sw t4, 12(sp)
    la t0, p_strace
    lw a0, 0(t0)
    lw a1, 4(t0)
    mv a2, sp
    call p_divlineside
    mv s3, a0
    la t0, p_t2x
    lw a0, 0(t0)
    la t0, p_t2y
    lw a1, 0(t0)
    mv a2, sp
    call p_divlineside
    beq a0, s3, 50f
    # crossed
    lw t0, LN_SIDENUM1(s2)
    li t1, -1
    beq t0, t1, 91f
    lhu t0, LN_FLAGS(s2)
    andi t0, t0, ML_TWOSIDED
    beqz t0, 91f
    ld t0, SG_FRONTSECTOR(s0)
    ld t1, SG_BACKSECTOR(s0)
    lw t2, SEC_FLOORHEIGHT(t0)
    lw t3, SEC_FLOORHEIGHT(t1)
    lw t4, SEC_CEILINGHEIGHT(t0)
    lw t5, SEC_CEILINGHEIGHT(t1)
    bne t2, t3, 2f
    beq t4, t5, 50f
2:  mv s4, t4                  # opentop = lower ceiling
    ble t4, t5, 3f
    mv s4, t5
3:  mv s5, t2                  # openbottom = higher floor
    bge t2, t3, 4f
    mv s5, t3
4:  bge s5, s4, 91f
    la a0, p_strace
    mv a1, sp
    call P_InterceptVector
    mv s3, a0                  # frac
    ld t0, SG_FRONTSECTOR(s0)
    ld t1, SG_BACKSECTOR(s0)
    lw t2, SEC_FLOORHEIGHT(t0)
    lw t3, SEC_FLOORHEIGHT(t1)
    beq t2, t3, 5f
    la t0, p_sightzstart
    lw t0, 0(t0)
    subw a0, s5, t0
    mv a1, s3
    call FixedDiv
    la t0, p_sbottomslope
    lw t1, 0(t0)
    ble a0, t1, 5f
    sw a0, 0(t0)
5:  ld t0, SG_FRONTSECTOR(s0)
    ld t1, SG_BACKSECTOR(s0)
    lw t2, SEC_CEILINGHEIGHT(t0)
    lw t3, SEC_CEILINGHEIGHT(t1)
    beq t2, t3, 6f
    la t0, p_sightzstart
    lw t0, 0(t0)
    subw a0, s4, t0
    mv a1, s3
    call FixedDiv
    la t0, p_stopslope
    lw t1, 0(t0)
    bge a0, t1, 6f
    sw a0, 0(t0)
6:  la t0, p_stopslope
    lw t0, 0(t0)
    la t1, p_sbottomslope
    lw t1, 0(t1)
    ble t0, t1, 91f
50: addi s0, s0, SIZEOF_SEG
    addi s1, s1, -1
    j 1b
90: li a0, 1
    j 99f
91: li a0, 0
99: addi sp, sp, 16
    FLEAVE 6

# p_crossbspnode(a0 = bsp number) -> bool
p_crossbspnode:
    FENTER 2
    li t0, NF_SUBSECTOR
    and t1, a0, t0
    beqz t1, 2f
    li t0, -1
    bne a0, t0, 1f
    li a0, 0
    call p_crosssubsector
    j 99f
1:  li t0, 0x7fff
    and a0, a0, t0
    call p_crosssubsector
    j 99f
2:  li t0, SIZEOF_NODE
    mul t0, t0, a0
    la t1, nodes
    ld t1, 0(t1)
    add s0, t1, t0             # node (x, y, dx, dy first: a divline)
    la t0, p_strace
    lw a0, 0(t0)
    lw a1, 4(t0)
    mv a2, s0
    call p_divlineside
    li t0, 2
    bne a0, t0, 3f
    li a0, 0
3:  mv s1, a0
    slli t0, s1, 2
    add t0, t0, s0
    lw a0, ND_CHILDREN(t0)
    call p_crossbspnode
    beqz a0, 99f
    la t0, p_t2x
    lw a0, 0(t0)
    la t0, p_t2y
    lw a1, 0(t0)
    mv a2, s0
    call p_divlineside
    beq a0, s1, 90f
    xori t0, s1, 1
    slli t0, t0, 2
    add t0, t0, s0
    lw a0, ND_CHILDREN(t0)
    call p_crossbspnode
    j 99f
90: li a0, 1
99: FLEAVE 2

# P_CheckSight(a0 = viewer, a1 = seen) -> bool (spec 05 §13)
.globl P_CheckSight
P_CheckSight:
    FENTER 0
    ld t0, MO_SUBSECTOR(a0)
    ld t0, SS_SECTOR(t0)
    ld t1, MO_SUBSECTOR(a1)
    ld t1, SS_SECTOR(t1)
    la t2, sectors
    ld t2, 0(t2)
    sub t0, t0, t2
    srli t0, t0, 7
    sub t1, t1, t2
    srli t1, t1, 7
    la t2, numsectors
    lw t2, 0(t2)
    mulw t0, t0, t2
    addw t0, t0, t1            # pnum
    srliw t1, t0, 3
    andi t2, t0, 7
    la t3, rejectmatrix
    ld t3, 0(t3)
    add t3, t3, t1
    lbu t3, 0(t3)
    srl t3, t3, t2
    andi t3, t3, 1
    bnez t3, 91f
    la t0, validcount
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    lw t0, MO_Z(a0)
    lw t1, MO_HEIGHT(a0)
    addw t2, t0, t1
    sraiw t1, t1, 2
    subw t2, t2, t1            # sightzstart
    la t0, p_sightzstart
    sw t2, 0(t0)
    lw t0, MO_Z(a1)
    lw t1, MO_HEIGHT(a1)
    addw t1, t1, t0
    subw t1, t1, t2
    la t3, p_stopslope
    sw t1, 0(t3)
    subw t0, t0, t2
    la t3, p_sbottomslope
    sw t0, 0(t3)
    la t3, p_strace
    lw t0, MO_X(a0)
    lw t1, MO_Y(a0)
    sw t0, 0(t3)
    sw t1, 4(t3)
    lw t4, MO_X(a1)
    lw t5, MO_Y(a1)
    la t6, p_t2x
    sw t4, 0(t6)
    la t6, p_t2y
    sw t5, 0(t6)
    subw t4, t4, t0
    sw t4, 8(t3)
    subw t5, t5, t1
    sw t5, 12(t3)
    la t0, numnodes
    lw a0, 0(t0)
    addiw a0, a0, -1
    call p_crossbspnode
    j 99f
91: li a0, 0
99: FLEAVE 0
