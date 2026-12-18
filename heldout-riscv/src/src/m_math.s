# m_math.s - fixed point, angles, distance, random numbers (chapter 02).
.include "defs.inc"
.section .text

# FixedMul(a0, a1) -> a0 = floor(a*b / 65536), low 32 bits
.globl FixedMul
FixedMul:
    mul a0, a0, a1
    srai a0, a0, 16
    sext.w a0, a0
    ret

# FixedDiv(a0 = a, a1 = b) -> a0   (chapter 02 §3)
.globl FixedDiv
FixedDiv:
    sext.w a0, a0
    sext.w a1, a1
    # |a| >> 14 (32-bit abs, MININT stays negative)
    mv t0, a0
    bgez t0, 1f
    negw t0, t0
1:  sraiw t0, t0, 14
    mv t1, a1
    bgez t1, 2f
    negw t1, t1
2:  blt t0, t1, 4f
    xor t2, a0, a1
    bltz t2, 3f
    li a0, MAXINT
    ret
3:  li a0, MININT
    ret
4:  beqz a1, 5f
    slli a0, a0, 16
    div a0, a0, a1
    sext.w a0, a0
    ret
5:  FATAL "FixedDiv: division by zero"

# SlopeDiv(a0 = num, a1 = den) unsigned -> 0..2048
.globl SlopeDiv
SlopeDiv:
    slli a1, a1, 32
    srli a1, a1, 32
    li t0, 512
    bltu a1, t0, 1f
    slliw a0, a0, 3             # keep lowest 32 bits
    slli a0, a0, 32
    srli a0, a0, 32
    srli a1, a1, 8
    divu a0, a0, a1
    li t0, 2048
    bleu a0, t0, 2f
1:  li a0, 2048
2:  ret

# R_PointToAngle2(a0 = x1, a1 = y1, a2 = x2, a3 = y2) -> a0 angle (sign-extended)
.globl R_PointToAngle2
R_PointToAngle2:
    subw a2, a2, a0             # x
    subw a3, a3, a1             # y
    or t0, a2, a3
    bnez t0, 1f
    li a0, 0
    ret
1:  addi sp, sp, -16
    sd ra, 0(sp)
    bltz a2, 20f
    # x >= 0
    bltz a3, 15f
    # y >= 0
    ble a2, a3, 11f
    # x > y : tantoangle[slope(y,x)]
    mv a0, a3
    mv a1, a2
    call SlopeDiv
    call tanlookup
    j 90f
11: # ANG90-1-tantoangle[slope(x,y)]
    mv a0, a2
    mv a1, a3
    call SlopeDiv
    call tanlookup
    li t0, ANG90-1
    subw a0, t0, a0
    j 90f
15: # x >= 0, y < 0 ; y = -y
    negw a3, a3
    ble a2, a3, 16f
    mv a0, a3
    mv a1, a2
    call SlopeDiv
    call tanlookup
    negw a0, a0
    j 90f
16: mv a0, a2
    mv a1, a3
    call SlopeDiv
    call tanlookup
    li t0, ANG270
    addw a0, a0, t0
    j 90f
20: # x < 0
    negw a2, a2
    bltz a3, 25f
    ble a2, a3, 21f
    mv a0, a3
    mv a1, a2
    call SlopeDiv
    call tanlookup
    li t0, ANG180-1
    subw a0, t0, a0
    j 90f
21: mv a0, a2
    mv a1, a3
    call SlopeDiv
    call tanlookup
    li t0, ANG90
    addw a0, a0, t0
    j 90f
25: negw a3, a3
    ble a2, a3, 26f
    mv a0, a3
    mv a1, a2
    call SlopeDiv
    call tanlookup
    li t0, ANG180
    addw a0, a0, t0
    j 90f
26: mv a0, a2
    mv a1, a3
    call SlopeDiv
    call tanlookup
    li t0, ANG270-1
    subw a0, t0, a0
90: ld ra, 0(sp)
    addi sp, sp, 16
    ret

tanlookup:
    la t0, tantoangle
    slli a0, a0, 2
    add t0, t0, a0
    lw a0, 0(t0)
    ret

# P_AproxDistance(a0 = dx, a1 = dy) -> a0
.globl P_AproxDistance
P_AproxDistance:
    sext.w a0, a0
    sext.w a1, a1
    bgez a0, 1f
    negw a0, a0
1:  bgez a1, 2f
    negw a1, a1
2:  bge a0, a1, 3f
    # dx < dy: dx+dy-(dx>>1)
    addw t0, a0, a1
    sraiw a0, a0, 1
    subw a0, t0, a0
    ret
3:  addw t0, a0, a1
    sraiw a1, a1, 1
    subw a0, t0, a1
    ret

# P_Random() -> 0..255 (game sequence)
.globl P_Random
P_Random:
    la t0, prndindex
    lw t1, 0(t0)
    addi t1, t1, 1
    andi t1, t1, 255
    sw t1, 0(t0)
    la t0, rndtable
    add t0, t0, t1
    lbu a0, 0(t0)
    ret

# M_Random() -> 0..255 (display sequence)
.globl M_Random
M_Random:
    la t0, rndindex
    lw t1, 0(t0)
    addi t1, t1, 1
    andi t1, t1, 255
    sw t1, 0(t0)
    la t0, rndtable
    add t0, t0, t1
    lbu a0, 0(t0)
    ret

# M_ClearRandom(): both positions to 0
.globl M_ClearRandom
M_ClearRandom:
    la t0, prndindex
    sw zero, 0(t0)
    la t0, rndindex
    sw zero, 0(t0)
    ret

# P_SubRandom(): P_Random() - P_Random()  (first minus second)
.globl P_SubRandom
P_SubRandom:
    addi sp, sp, -16
    sd ra, 0(sp)
    sd s0, 8(sp)
    call P_Random
    mv s0, a0
    call P_Random
    sub a0, s0, a0
    ld ra, 0(sp)
    ld s0, 8(sp)
    addi sp, sp, 16
    ret

.section .data
.balign 4
.globl prndindex
prndindex: .word 0
.globl rndindex
rndindex: .word 0
