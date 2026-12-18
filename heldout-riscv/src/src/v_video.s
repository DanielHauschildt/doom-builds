# v_video.s - flat (2D) pictures on 320x200 screen buffers (chapter 09 §1.2).
.include "defs.inc"
.section .text

# V_DrawPatch(a0 = x, a1 = y, a2 = patch): draws on screen0
.globl V_DrawPatch
V_DrawPatch:
    la a3, screen0
    li a4, 0
    j V_DrawPatchGeneric

# V_DrawPatchFlipped(a0 = x, a1 = y, a2 = patch): mirrored, on screen0
.globl V_DrawPatchFlipped
V_DrawPatchFlipped:
    la a3, screen0
    li a4, 1
    j V_DrawPatchGeneric

# V_DrawPatchBuf(a0 = x, a1 = y, a2 = patch, a3 = 320-wide buffer)
.globl V_DrawPatchBuf
V_DrawPatchBuf:
    li a4, 0
# V_DrawPatchGeneric(a0 = x, a1 = y, a2 = patch, a3 = buffer, a4 = flipped)
# Fatal error if the picture doesn't lie entirely on the 320x200 screen.
.globl V_DrawPatchGeneric
V_DrawPatchGeneric:
    lh t0, PATCH_LEFTOFS(a2)
    sub a0, a0, t0
    lh t0, PATCH_TOPOFS(a2)
    sub a1, a1, t0
    lh t5, PATCH_WIDTH(a2)      # width
    lh t6, PATCH_HEIGHT(a2)
    bltz a0, 90f
    bltz a1, 90f
    add t0, a0, t5
    li t1, SCREENWIDTH
    bgt t0, t1, 90f
    add t0, a1, t6
    li t1, SCREENHEIGHT
    bgt t0, t1, 90f
    li t0, SCREENWIDTH
    mul t0, a1, t0
    add t0, t0, a0
    add a3, a3, t0              # top left destination
    li t0, 0                    # column
1:  bge t0, t5, 9f
    mv t1, t0
    beqz a4, 2f
    sub t1, t5, t0
    addi t1, t1, -1
2:  slli t1, t1, 2
    add t1, t1, a2
    lwu t1, PATCH_COLOFS(t1)
    add t1, t1, a2              # column data
3:  lbu t2, 0(t1)               # topdelta
    li t3, 255
    beq t2, t3, 8f
    lbu t3, 1(t1)               # length
    addi t4, t1, 3              # pixels
    li a5, SCREENWIDTH
    mul a5, a5, t2
    add a5, a5, a3
    add a5, a5, t0              # dest
    mv a6, t3
4:  beqz a6, 5f
    lbu a7, 0(t4)
    sb a7, 0(a5)
    addi t4, t4, 1
    addi a5, a5, SCREENWIDTH
    addi a6, a6, -1
    j 4b
5:  add t1, t1, t3
    addi t1, t1, 4
    j 3b
8:  addi t0, t0, 1
    j 1b
9:  ret
90: FATAL "Bad V_DrawPatch"

# V_CopyRect(a0 = srcx, a1 = srcy, a2 = srcbuf, a3 = width, a4 = height,
#            a5 = destx, a6 = desty, a7 = destbuf)
.globl V_CopyRect
V_CopyRect:
    li t0, SCREENWIDTH
    mul t1, a1, t0
    add t1, t1, a0
    add a2, a2, t1
    mul t1, a6, t0
    add t1, t1, a5
    add a7, a7, t1
1:  blez a4, 9f
    mv t2, a2
    mv t3, a7
    mv t4, a3
2:  blez t4, 3f
    lbu t5, 0(t2)
    sb t5, 0(t3)
    addi t2, t2, 1
    addi t3, t3, 1
    addi t4, t4, -1
    j 2b
3:  add a2, a2, t0
    add a7, a7, t0
    addi a4, a4, -1
    j 1b
9:  ret

# V_DrawBlock(a0 = x, a1 = y, a2 = width, a3 = height, a4 = source bytes): onto screen0
.globl V_DrawBlock
V_DrawBlock:
    la t6, screen0
    li t0, SCREENWIDTH
    mul t1, a1, t0
    add t1, t1, a0
    add t6, t6, t1
1:  blez a3, 9f
    mv t3, t6
    mv t4, a2
2:  blez t4, 3f
    lbu t5, 0(a4)
    sb t5, 0(t3)
    addi a4, a4, 1
    addi t3, t3, 1
    addi t4, t4, -1
    j 2b
3:  add t6, t6, t0
    addi a3, a3, -1
    j 1b
9:  ret
