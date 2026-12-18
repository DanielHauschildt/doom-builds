# w_wad.s - the game file (chapter 03 §1). The IWAD is part of the image
# (wad_start .. wad_end, see tables.s).
.include "defs.inc"
.section .text

# W_Init(): reads the directory into lumpinfo[]
.globl W_Init
W_Init:
    FENTER 4
    la s0, wad_start
    lwu t0, 0(s0)
    li t1, 0x44415749           # "IWAD"
    beq t0, t1, 1f
    li t1, 0x44415750           # "PWAD"
    beq t0, t1, 1f
    FATAL "W_Init: not a WAD file"
1:  lw s1, 4(s0)                # numlumps
    lw s2, 8(s0)                # directory offset
    la t0, numlumps
    sw s1, 0(t0)
    li t0, SIZEOF_LUMPINFO
    mul a0, s1, t0
    call Z_Malloc
    la t0, lumpinfo
    sd a0, 0(t0)
    mv s3, a0
    add s2, s2, s0              # directory pointer
    la t5, wad_end
    sub t5, t5, s0              # file size
2:  beqz s1, 9f
    lw t0, 0(s2)                # offset
    lw t1, 4(s2)                # size
    add t2, t0, s0
    sd t2, LI_DATA(s3)
    sw t1, LI_SIZE(s3)
    # name: upper case, zero padded after first zero
    li t3, 0
    li t4, 0                    # ended
    mv a1, zero                 # result
3:  li t6, 8
    bge t3, t6, 5f
    add a2, s2, t3
    lbu a2, 8(a2)
    bnez t4, 4f
    bnez a2, 41f
    li t4, 1
4:  li a2, 0
41: addi a3, a2, -'a'
    li a4, 26
    bgeu a3, a4, 42f
    addi a2, a2, -32
42: slli a3, t3, 3
    sll a2, a2, a3
    or a1, a1, a2
    addi t3, t3, 1
    j 3b
5:  sd a1, LI_NAME(s3)
    addi s2, s2, 16
    addi s3, s3, SIZEOF_LUMPINFO
    addi s1, s1, -1
    j 2b
9:  FLEAVE 4

# W_NameKey(a0 = name): 8 bytes upper case zero padded as a 64-bit number
.globl W_NameKey
W_NameKey:
    li t3, 0
    li a1, 0
1:  li t6, 8
    bge t3, t6, 5f
    add a2, a0, t3
    lbu a2, 0(a2)
    beqz a2, 5f
    addi a3, a2, -'a'
    li a4, 26
    bgeu a3, a4, 2f
    addi a2, a2, -32
2:  slli a3, t3, 3
    sll a2, a2, a3
    or a1, a1, a2
    addi t3, t3, 1
    j 1b
5:  mv a0, a1
    ret

# W_CheckNumForName(a0 = name) -> lump number or -1 (last one wins)
.globl W_CheckNumForName
W_CheckNumForName:
    addi sp, sp, -16
    sd ra, 0(sp)
    call W_NameKey
    ld ra, 0(sp)
    addi sp, sp, 16
# W_CheckNumForKey(a0 = 64-bit key) -> lump number or -1
.globl W_CheckNumForKey
W_CheckNumForKey:
    la t0, numlumps
    lw t1, 0(t0)
    la t0, lumpinfo
    ld t0, 0(t0)
    li t2, SIZEOF_LUMPINFO
1:  addi t1, t1, -1
    bltz t1, 2f
    mul t3, t1, t2
    add t3, t3, t0
    ld t4, LI_NAME(t3)
    bne t4, a0, 1b
2:  mv a0, t1
    ret

# W_GetNumForName(a0 = name) -> lump number; fatal error if missing
.globl W_GetNumForName
W_GetNumForName:
    FENTER 1
    mv s0, a0
    call W_CheckNumForName
    bltz a0, 1f
    FLEAVE 1
1:  la a0, msg_notfound
    mv a1, s0
    call I_Error

# W_LumpLength(a0 = lump) -> size
.globl W_LumpLength
W_LumpLength:
    la t0, lumpinfo
    ld t0, 0(t0)
    li t1, SIZEOF_LUMPINFO
    mul t1, t1, a0
    add t0, t0, t1
    lw a0, LI_SIZE(t0)
    ret

# W_CacheLumpNum(a0 = lump) -> pointer to its data
.globl W_CacheLumpNum
W_CacheLumpNum:
    la t0, lumpinfo
    ld t0, 0(t0)
    li t1, SIZEOF_LUMPINFO
    mul t1, t1, a0
    add t0, t0, t1
    ld a0, LI_DATA(t0)
    ret

# W_CacheLumpName(a0 = name) -> pointer; fatal error if missing
.globl W_CacheLumpName
W_CacheLumpName:
    addi sp, sp, -16
    sd ra, 0(sp)
    call W_GetNumForName
    call W_CacheLumpNum
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

# W_LumpName(a0 = lump) -> pointer to its 8-byte name in lumpinfo
.globl W_LumpName
W_LumpName:
    la t0, lumpinfo
    ld t0, 0(t0)
    li t1, SIZEOF_LUMPINFO
    mul t1, t1, a0
    add a0, t0, t1
    ret

.section .rodata
msg_notfound: .asciz "W_GetNumForName: %s not found!"

.section .bss
.balign 8
.globl lumpinfo
lumpinfo: .dword 0
.globl numlumps
numlumps: .word 0
