// video.S - the five 320x200 screens and flat-picture drawing (chapter 09 §1.2)
.include "doom.inc"

func V_Init
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, #0
1:  mov     x0, #SCREENWIDTH*SCREENHEIGHT
    bl      Z_Malloc
    adrl    x1, screens
    str     x0, [x1, x19, lsl #3]
    add     x19, x19, #1
    cmp     x19, #5
    b.lo    1b
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// V_DrawPatch(w0 x, w1 y, w2 scrn, x3 patch)   V_DrawPatchFlipped: same, mirrored
func V_DrawPatchFlipped
    mov     w8, #1
    b       vdp_common
func V_DrawPatch
    mov     w8, #0
vdp_common:
    ldrsh   w4, [x3, #4]            // leftoffset
    ldrsh   w5, [x3, #6]            // topoffset
    sub     w0, w0, w4
    sub     w1, w1, w5
    ldrsh   w6, [x3]                // width
    adrl    x7, screens
    ldr     x7, [x7, w2, uxtw #3]   // screen base
    mov     w9, #0                  // column
.Lvdp_col:
    cmp     w9, w6
    b.ge    .Lvdp_done
    add     w10, w0, w9             // dest x
    cmp     w10, #SCREENWIDTH
    b.hs    .Lvdp_next              // unsigned: also skips negative
    mov     w11, w9
    cbz     w8, 1f
    sub     w11, w6, w9
    sub     w11, w11, #1
1:  add     x12, x3, #8
    ldr     w12, [x12, w11, uxtw #2]
    add     x12, x3, x12            // column data
.Lvdp_post:
    ldrb    w13, [x12]              // topdelta
    cmp     w13, #255
    b.eq    .Lvdp_next
    ldrb    w14, [x12, #1]          // length
    add     x15, x12, #3            // pixels
    add     w16, w1, w13            // dest y of first pixel
    mov     w17, #0
2:  cmp     w17, w14
    b.ge    3f
    add     w4, w16, w17
    cmp     w4, #SCREENHEIGHT
    b.hs    4f
    mov     w5, #SCREENWIDTH
    madd    w5, w4, w5, w10
    ldrb    w4, [x15, x17]
    strb    w4, [x7, x5]
4:  add     w17, w17, #1
    b       2b
3:  add     x12, x12, x14
    add     x12, x12, #4
    b       .Lvdp_post
.Lvdp_next:
    add     w9, w9, #1
    b       .Lvdp_col
.Lvdp_done:
    ret

// V_CopyRect(w0 srcx, w1 srcy, w2 srcscrn, w3 width, w4 height, w5 destx, w6 desty, w7 destscrn)
func V_CopyRect
    adrl    x8, screens
    ldr     x9, [x8, w2, uxtw #3]
    ldr     x10, [x8, w7, uxtw #3]
    mov     w11, #SCREENWIDTH
    madd    w12, w1, w11, w0
    add     x9, x9, x12
    madd    w12, w6, w11, w5
    add     x10, x10, x12
1:  cmp     w4, #0
    b.le    9f
    mov     w12, #0
2:  cmp     w12, w3
    b.ge    3f
    ldrb    w13, [x9, x12]
    strb    w13, [x10, x12]
    add     w12, w12, #1
    b       2b
3:  add     x9, x9, #SCREENWIDTH
    add     x10, x10, #SCREENWIDTH
    sub     w4, w4, #1
    b       1b
9:  ret

// V_DrawBlock(w0 x, w1 y, w2 scrn, w3 width, w4 height, x5 src)
func V_DrawBlock
    adrl    x8, screens
    ldr     x9, [x8, w2, uxtw #3]
    mov     w11, #SCREENWIDTH
    madd    w12, w1, w11, w0
    add     x9, x9, x12
1:  cmp     w4, #0
    b.le    9f
    mov     w12, #0
2:  cmp     w12, w3
    b.ge    3f
    ldrb    w13, [x5, x12]
    strb    w13, [x9, x12]
    add     w12, w12, #1
    b       2b
3:  add     x9, x9, #SCREENWIDTH
    add     x5, x5, w3, uxtw
    sub     w4, w4, #1
    b       1b
9:  ret

// V_GetBlock(w0 x, w1 y, w2 scrn, w3 width, w4 height, x5 dest)
func V_GetBlock
    adrl    x8, screens
    ldr     x9, [x8, w2, uxtw #3]
    mov     w11, #SCREENWIDTH
    madd    w12, w1, w11, w0
    add     x9, x9, x12
1:  cmp     w4, #0
    b.le    9f
    mov     w12, #0
2:  cmp     w12, w3
    b.ge    3f
    ldrb    w13, [x9, x12]
    strb    w13, [x5, x12]
    add     w12, w12, #1
    b       2b
3:  add     x9, x9, #SCREENWIDTH
    add     x5, x5, w3, uxtw
    sub     w4, w4, #1
    b       1b
9:  ret

    .data
    .balign 8
    .global screens, usegamma
screens:  .quad 0, 0, 0, 0, 0
usegamma: .word 0
