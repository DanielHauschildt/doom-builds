# r_draw.s - column and span drawers, view buffer, border (spec 09 §1, §2, §6.2, §8.3, §12, §14.1)
.include "defs.inc"

# Column drawers: a0 = view column x, a1 = first row yl, a2 = last row yh,
# a3 = source (texture column bytes), a4 = light table, a5 = texturemid,
# a6 = iscale (row step), a7 = translation table (translated drawers only).
# They clobber only t* and a* registers.
# Span drawers: a0 = row y, a1 = x1, a2 = x2, a3 = flat, a4 = light table,
# a5 = packed position, a6 = packed step.

.section .text

# DEST t1 <- ylookup[a1] + columnofs[a0]
.macro DEST
    la t1, ylookup
    slli t2, a1, 3
    add t1, t1, t2
    ld t1, 0(t1)
    la t2, columnofs
    slli t3, a0, 2
    add t2, t2, t3
    lw t2, 0(t2)
    add t1, t1, t2
.endm

# range check: x < 320, yl >= 0, yh < 200
.macro RCHECK
    li t2, SCREENWIDTH
    bgeu a0, t2, rd_colerr
    bltz a1, rd_colerr
    li t2, SCREENHEIGHT
    bge a2, t2, rd_colerr
.endm

# FRAC: a5 <- texturemid + (yl - centery) * iscale
.macro FRAC
    la t2, centery
    lw t2, 0(t2)
    subw t2, a1, t2
    mulw t2, t2, a6
    addw a5, a5, t2
.endm

rd_colerr:
    mv a3, a0
    la a0, rd_msg_col
    call I_Error

.globl R_DrawColumn
R_DrawColumn:
    subw t0, a2, a1
    bltz t0, 9f
    RCHECK
    DEST
    FRAC
1:  srliw t2, a5, 16
    andi t2, t2, 127
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    addi t1, t1, SCREENWIDTH
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

.globl R_DrawColumnLow
R_DrawColumnLow:
    subw t0, a2, a1
    bltz t0, 9f
    RCHECK
    DEST
    FRAC
1:  srliw t2, a5, 16
    andi t2, t2, 127
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    sb t2, 1(t1)
    addi t1, t1, SCREENWIDTH
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

# translated: no remainder by 128
.globl R_DrawTranslatedColumn
R_DrawTranslatedColumn:
    subw t0, a2, a1
    bltz t0, 9f
    RCHECK
    DEST
    FRAC
1:  sraiw t2, a5, 16
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a7
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    addi t1, t1, SCREENWIDTH
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

.globl R_DrawTranslatedColumnLow
R_DrawTranslatedColumnLow:
    subw t0, a2, a1
    bltz t0, 9f
    RCHECK
    DEST
    FRAC
1:  sraiw t2, a5, 16
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a7
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    sb t2, 1(t1)
    addi t1, t1, SCREENWIDTH
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

# shadow: never in the first and last row of the view; pattern position never resets
.macro FUZZPRE
    bnez a1, 2f
    li a1, 1
2:  la t2, viewheight
    lw t2, 0(t2)
    addiw t2, t2, -1
    bne a2, t2, 3f
    addiw a2, a2, -1
3:  subw t0, a2, a1
    bltz t0, 9f
    RCHECK
    DEST
    la t3, colormaps
    ld t3, 0(t3)
    addi t3, t3, 6*256
    la t5, fuzzpos
    lw t4, 0(t5)
    la a3, fuzzoffset
    li a4, 50
.endm

.globl R_DrawFuzzColumn
R_DrawFuzzColumn:
    FUZZPRE
1:  slli t2, t4, 1
    add t2, t2, a3
    lh t2, 0(t2)
    add t2, t2, t1
    lbu t2, 0(t2)
    add t2, t2, t3
    lbu t2, 0(t2)
    sb t2, 0(t1)
    addi t4, t4, 1
    bne t4, a4, 4f
    li t4, 0
4:  addi t1, t1, SCREENWIDTH
    addi t0, t0, -1
    bgez t0, 1b
    sw t4, 0(t5)
9:  ret

.globl R_DrawFuzzColumnLow
R_DrawFuzzColumnLow:
    FUZZPRE
1:  slli t2, t4, 1
    add t2, t2, a3
    lh t2, 0(t2)
    add t2, t2, t1
    lbu t6, 0(t2)
    add t6, t6, t3
    lbu t6, 0(t6)
    sb t6, 0(t1)
    lbu t6, 1(t2)
    add t6, t6, t3
    lbu t6, 0(t6)
    sb t6, 1(t1)
    addi t4, t4, 1
    bne t4, a4, 4f
    li t4, 0
4:  addi t1, t1, SCREENWIDTH
    addi t0, t0, -1
    bgez t0, 1b
    sw t4, 0(t5)
9:  ret

# span: packed 6.10 coordinates (spec 09 §6.2)
.macro SPANPRE
    subw t0, a2, a1
    bltz t0, 9f
    mv t2, a0
    mv a0, a1
    mv a1, t2
    DEST
    li t5, 0xfc0
.endm

.globl R_DrawSpan
R_DrawSpan:
    SPANPRE
1:  srliw t2, a5, 26
    srliw t3, a5, 4
    and t3, t3, t5
    or t2, t2, t3
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    addi t1, t1, 1
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

.globl R_DrawSpanLow
R_DrawSpanLow:
    SPANPRE
1:  srliw t2, a5, 26
    srliw t3, a5, 4
    and t3, t3, t5
    or t2, t2, t3
    add t2, t2, a3
    lbu t2, 0(t2)
    add t2, t2, a4
    lbu t2, 0(t2)
    sb t2, 0(t1)
    sb t2, 1(t1)
    addi t1, t1, 2
    addw a5, a5, a6
    addi t0, t0, -1
    bgez t0, 1b
9:  ret

# ---------------------------------------------------------------- R_InitBuffer(width, height)
.globl R_InitBuffer
R_InitBuffer:
    li t0, SCREENWIDTH
    subw t1, t0, a0
    sraiw t1, t1, 1             # viewwindowx
    la t2, viewwindowx
    sw t1, 0(t2)
    la t2, detailshift
    lw t2, 0(t2)
    la t3, columnofs
    li t4, 0
1:  sllw t5, t4, t2
    addw t5, t5, t1
    sw t5, 0(t3)
    addi t3, t3, 4
    addiw t4, t4, 1
    blt t4, t0, 1b
    li t1, 0
    beq a0, t0, 2f
    li t1, SCREENHEIGHT-32
    subw t1, t1, a1
    sraiw t1, t1, 1
2:  la t2, viewwindowy
    sw t1, 0(t2)
    la t3, ylookup
    li t4, 0
    la t5, screen0
    li t6, SCREENWIDTH
    mul t2, t1, t6
    add t5, t5, t2
3:  sd t5, 0(t3)
    addi t3, t3, 8
    add t5, t5, t6
    addiw t4, t4, 1
    li t2, SCREENHEIGHT
    blt t4, t2, 3b
    ret

# ---------------------------------------------------------------- R_InitTranslationTables
.globl R_InitTranslationTables
R_InitTranslationTables:
    la t0, translationtables
    li t1, 0
1:  addi t2, t1, -0x70
    li t3, 16
    bltu t2, t3, 2f
    sb t1, 0(t0)
    sb t1, 256(t0)
    sb t1, 512(t0)
    j 3f
2:  addi t3, t2, 0x60
    sb t3, 0(t0)
    addi t3, t2, 0x40
    sb t3, 256(t0)
    addi t3, t2, 0x20
    sb t3, 512(t0)
3:  addi t0, t0, 1
    addi t1, t1, 1
    li t3, 256
    blt t1, t3, 1b
    ret

# ---------------------------------------------------------------- border
# R_FillBackScreen: build the border pattern in the private back screen
.globl R_FillBackScreen
R_FillBackScreen:
    FENTER 6
    la t0, scaledviewwidth
    lw t0, 0(t0)
    li t1, SCREENWIDTH
    beq t0, t1, 9f
    la a0, rd_name_floor
    la t0, gamemode
    lw t0, 0(t0)
    li t1, GM_COMMERCIAL
    bne t0, t1, 1f
    la a0, rd_name_grnrock
1:  call W_CacheLumpName
    mv s0, a0                   # flat
    la s1, rd_backscreen
    li t0, 0                    # y
2:  andi t1, t0, 63
    slli t1, t1, 6
    add t1, t1, s0
    li t2, 0                    # x
3:  andi t3, t2, 63
    add t3, t3, t1
    lbu t3, 0(t3)
    sb t3, 0(s1)
    addi s1, s1, 1
    addi t2, t2, 1
    li t3, SCREENWIDTH
    blt t2, t3, 3b
    addi t0, t0, 1
    li t3, SCREENHEIGHT-32
    blt t0, t3, 2b
    la t0, viewwindowx
    lw s2, 0(t0)                # l
    la t0, viewwindowy
    lw s3, 0(t0)                # t
    la t0, scaledviewwidth
    lw s4, 0(t0)
    la t0, viewheight
    lw s5, 0(t0)
    # top
    la a0, rd_name_t
    call W_CacheLumpName
    mv s0, a0
    li s1, 0
4:  bge s1, s4, 5f
    addw a0, s2, s1
    addiw a1, s3, -8
    mv a2, s0
    la a3, rd_backscreen
    call V_DrawPatchBuf
    addiw s1, s1, 8
    j 4b
5:  la a0, rd_name_b
    call W_CacheLumpName
    mv s0, a0
    li s1, 0
6:  bge s1, s4, 7f
    addw a0, s2, s1
    addw a1, s3, s5
    mv a2, s0
    la a3, rd_backscreen
    call V_DrawPatchBuf
    addiw s1, s1, 8
    j 6b
7:  la a0, rd_name_l
    call W_CacheLumpName
    mv s0, a0
    li s1, 0
8:  bge s1, s5, 10f
    addiw a0, s2, -8
    addw a1, s3, s1
    mv a2, s0
    la a3, rd_backscreen
    call V_DrawPatchBuf
    addiw s1, s1, 8
    j 8b
10: la a0, rd_name_r
    call W_CacheLumpName
    mv s0, a0
    li s1, 0
11: bge s1, s5, 12f
    addw a0, s2, s4
    addw a1, s3, s1
    mv a2, s0
    la a3, rd_backscreen
    call V_DrawPatchBuf
    addiw s1, s1, 8
    j 11b
12: la a0, rd_name_tl
    call W_CacheLumpName
    mv a2, a0
    addiw a0, s2, -8
    addiw a1, s3, -8
    la a3, rd_backscreen
    call V_DrawPatchBuf
    la a0, rd_name_tr
    call W_CacheLumpName
    mv a2, a0
    addw a0, s2, s4
    addiw a1, s3, -8
    la a3, rd_backscreen
    call V_DrawPatchBuf
    la a0, rd_name_bl
    call W_CacheLumpName
    mv a2, a0
    addiw a0, s2, -8
    addw a1, s3, s5
    la a3, rd_backscreen
    call V_DrawPatchBuf
    la a0, rd_name_br
    call W_CacheLumpName
    mv a2, a0
    addw a0, s2, s4
    addw a1, s3, s5
    la a3, rd_backscreen
    call V_DrawPatchBuf
9:  FLEAVE 6

# R_VideoErase(ofs, count): copy from the back screen to screen0
.globl R_VideoErase
R_VideoErase:
    blez a1, 1f
    la t0, screen0
    la t1, rd_backscreen
    mv a2, a1
    add a1, t1, a0
    add a0, t0, a0
    tail memcpy
1:  ret

# R_DrawViewBorder: whole border from the back screen
.globl R_DrawViewBorder
R_DrawViewBorder:
    FENTER 5
    la t0, scaledviewwidth
    lw t0, 0(t0)
    li t1, SCREENWIDTH
    beq t0, t1, 9f
    la t2, viewheight
    lw s4, 0(t2)
    li t2, SCREENHEIGHT-32
    subw t2, t2, s4
    sraiw s0, t2, 1             # top
    subw t2, t1, t0
    sraiw s1, t2, 1             # side
    li t1, SCREENWIDTH
    mulw s2, s0, t1
    addw s2, s2, s1             # top*320+side
    li a0, 0
    mv a1, s2
    call R_VideoErase
    addw t0, s4, s0
    li t1, SCREENWIDTH
    mulw a0, t0, t1
    subw a0, a0, s1
    mv a1, s2
    call R_VideoErase
    li t1, SCREENWIDTH
    mulw s2, s0, t1
    addw s2, s2, t1
    subw s2, s2, s1             # ofs
    slliw s1, s1, 1
    li s3, 1
1:  bge s3, s4, 9f
    mv a0, s2
    mv a1, s1
    call R_VideoErase
    addiw s2, s2, SCREENWIDTH
    addiw s3, s3, 1
    j 1b
9:  FLEAVE 5

.section .rodata
rd_msg_col: .asciz "R_DrawColumn: %d to %d at %d"
rd_name_floor: .asciz "FLOOR7_2"
rd_name_grnrock: .asciz "GRNROCK"
rd_name_t: .asciz "BRDR_T"
rd_name_b: .asciz "BRDR_B"
rd_name_l: .asciz "BRDR_L"
rd_name_r: .asciz "BRDR_R"
rd_name_tl: .asciz "BRDR_TL"
rd_name_tr: .asciz "BRDR_TR"
rd_name_bl: .asciz "BRDR_BL"
rd_name_br: .asciz "BRDR_BR"
.balign 2
#  + - + - + + - + + -   + + + - + + + - - -   - + - - + + + + - +
#  - + + - - + + - - -   - + + + + - + + - +
.equ FP, SCREENWIDTH
.equ FM, -SCREENWIDTH
fuzzoffset:
    .half FP,FM,FP,FM,FP,FP,FM,FP,FP,FM
    .half FP,FP,FP,FM,FP,FP,FP,FM,FM,FM
    .half FM,FP,FM,FM,FP,FP,FP,FP,FM,FP
    .half FM,FP,FP,FM,FM,FP,FP,FM,FM,FM
    .half FM,FP,FP,FP,FP,FM,FP,FP,FM,FP

.section .data
.balign 8
.globl fuzzpos
fuzzpos: .word 0
.globl viewwindowx
viewwindowx: .word 0
.globl viewwindowy
viewwindowy: .word 0

.section .bss
.balign 8
.globl ylookup
ylookup: .space SCREENHEIGHT*8
.globl columnofs
columnofs: .space SCREENWIDTH*4
.globl translationtables
translationtables: .space 768
.balign 16
rd_backscreen: .space SCREENWIDTH*SCREENHEIGHT
