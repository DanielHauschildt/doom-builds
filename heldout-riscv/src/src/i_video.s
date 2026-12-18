# i_video.s - screen buffers, ramfb display (640x480, 4:3), palette.
.include "defs.inc"

.equ FWCFG, 0x10100000
.equ FB_W, 640
.equ FB_H, 480

.section .text

# fwcfg_dma(a0 = control, a1 = length, a2 = address)
fwcfg_dma:
    FENTER 4
    mv s0, a0
    mv s1, a1
    mv s2, a2
    la s3, dma_access
    mv a0, s0
    call bswap32
    sw a0, 0(s3)
    mv a0, s1
    call bswap32
    sw a0, 4(s3)
    srli a0, s2, 32
    call bswap32
    sw a0, 8(s3)
    mv a0, s2
    call bswap32
    sw a0, 12(s3)
    fence
    srli a0, s3, 32
    call bswap32
    li t3, FWCFG
    sw a0, 16(t3)
    mv a0, s3
    call bswap32
    li t3, FWCFG
    fence
    sw a0, 20(t3)
    fence
1:  lwu a0, 0(s3)
    call bswap32
    andi t1, a0, 1
    bnez t1, 2f
    andi t1, a0, 0x1e
    bnez t1, 1b
2:  FLEAVE 4

# I_InitGraphics(): finds etc/ramfb and sets up the 640x480 XRGB8888 framebuffer
.globl I_InitGraphics
I_InitGraphics:
    FENTER 4
    li a0, FB_W*FB_H*4
    call Z_Malloc
    la t0, framebuffer
    sd a0, 0(t0)
    # read file directory: control = (0x19<<16) | select(8) | read(2)
    li a0, (0x19 << 16) | 8 | 2
    li a1, 4096
    la a2, fwdir
    call fwcfg_dma
    la t0, fwdir
    lwu a0, 0(t0)
    call bswap32
    mv s0, a0                   # count
    la s1, fwdir+4
    li s2, 0
1:  bge s2, s0, 8f
    li t0, 63
    bge s2, t0, 8f
    # name at +8
    addi a0, s1, 8
    la a1, str_ramfb
    call strcasecmp
    beqz a0, 2f
    addi s1, s1, 64
    addi s2, s2, 1
    j 1b
2:  lhu a0, 4(s1)               # select (big endian 16)
    srli t0, a0, 8
    andi t1, a0, 0xff
    slli t1, t1, 8
    or s3, t0, t1
    # build config
    la t0, framebuffer
    ld a0, 0(t0)
    srli a0, a0, 32
    call bswap32
    la t0, ramfbcfg
    sw a0, 0(t0)
    la t0, framebuffer
    ld a0, 0(t0)
    call bswap32
    la t0, ramfbcfg
    sw a0, 4(t0)
    li a0, 0x34325258
    call bswap32
    la t0, ramfbcfg
    sw a0, 8(t0)
    sw zero, 12(t0)
    li a0, FB_W
    call bswap32
    la t0, ramfbcfg
    sw a0, 16(t0)
    li a0, FB_H
    call bswap32
    la t0, ramfbcfg
    sw a0, 20(t0)
    li a0, FB_W*4
    call bswap32
    la t0, ramfbcfg
    sw a0, 24(t0)
    slli a0, s3, 16
    ori a0, a0, 8 | 16          # select | write
    li a1, 28
    la a2, ramfbcfg
    call fwcfg_dma
    li t0, 1
    la t1, have_display
    sw t0, 0(t1)
    j 9f
8:  la a0, msg_noramfb
    call I_Print
9:  # row map: source row for each of the 480 display rows
    la t0, rowmap
    li t1, 0
3:  li t2, FB_H
    bge t1, t2, 4f
    li t2, 5
    mul t3, t1, t2
    li t2, 12
    divu t3, t3, t2
    slli t4, t1, 1
    add t4, t4, t0
    sh t3, 0(t4)
    addi t1, t1, 1
    j 3b
4:  FLEAVE 4

# I_SetPalette(a0 = 768 bytes of PLAYPAL): applies the gamma curve and the
# 6-bit limit of the original hardware
.globl I_SetPalette
I_SetPalette:
    la t0, usegamma
    lw t0, 0(t0)
    li t1, 256
    mul t0, t0, t1
    la t1, gammatable
    add t1, t1, t0              # curve
    la t2, palette32
    li t3, 256
1:  lbu t4, 0(a0)
    add t4, t4, t1
    lbu t4, 0(t4)
    andi t4, t4, 0xfc
    slli t4, t4, 16
    lbu t5, 1(a0)
    add t5, t5, t1
    lbu t5, 0(t5)
    andi t5, t5, 0xfc
    slli t5, t5, 8
    or t4, t4, t5
    lbu t5, 2(a0)
    add t5, t5, t1
    lbu t5, 0(t5)
    andi t5, t5, 0xfc
    or t4, t4, t5
    sw t4, 0(t2)
    addi a0, a0, 3
    addi t2, t2, 4
    addi t3, t3, -1
    bnez t3, 1b
    ret

# I_FinishUpdate(): shows screen0 on the display
.globl I_FinishUpdate
I_FinishUpdate:
    la t0, have_display
    lw t0, 0(t0)
    beqz t0, 9f
    FENTER 6
    la t0, framebuffer
    ld s0, 0(t0)                # dest
    la s1, rowmap
    la s2, palette32
    li s3, 0                    # display row
    li s4, -1                   # previous source row
    la s5, screen0
1:  li t0, FB_H
    bge s3, t0, 8f
    lhu t1, 0(s1)
    bne t1, s4, 3f
    # same source row: copy the previous display row
    li t2, FB_W*4
    sub t3, s0, t2
    mv t4, s0
    li t5, FB_W*4/8
2:  ld t6, 0(t3)
    sd t6, 0(t4)
    addi t3, t3, 8
    addi t4, t4, 8
    addi t5, t5, -1
    bnez t5, 2b
    j 5f
3:  mv s4, t1
    li t2, SCREENWIDTH
    mul t3, t1, t2
    add t3, t3, s5              # source row
    mv t4, s0
    li t5, SCREENWIDTH
4:  lbu t6, 0(t3)
    slli t6, t6, 2
    add t6, t6, s2
    lwu t6, 0(t6)
    slli a0, t6, 32
    or t6, t6, a0
    sd t6, 0(t4)
    addi t3, t3, 1
    addi t4, t4, 8
    addi t5, t5, -1
    bnez t5, 4b
5:  li t0, FB_W*4
    add s0, s0, t0
    addi s1, s1, 2
    addi s3, s3, 1
    j 1b
8:  FLEAVE 6
9:  ret

.section .rodata
str_ramfb: .asciz "etc/ramfb"
msg_noramfb: .asciz "no ramfb device: no picture\n"

.section .data
.balign 4
.globl usegamma
usegamma: .word 0

.section .bss
.balign 16
dma_access: .space 16
ramfbcfg: .space 32
framebuffer: .dword 0
have_display: .word 0
.balign 4
palette32: .space 1024
rowmap: .space FB_H*2
.balign 8
fwdir: .space 4096
.balign 64
.globl screen0
screen0: .space 64000
.globl screen1
screen1: .space 64000
.globl screen2
screen2: .space 64000
.globl screen3
screen3: .space 64000
.globl screen4
screen4: .space 64000
