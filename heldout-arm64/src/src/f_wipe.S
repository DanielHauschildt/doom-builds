// f_wipe.S - the screen melt.  Chapter 10 §7, chapter 09 §14.2.
// screens[2] = old picture (start), screens[3] = new picture (end), screens[0] = what is shown.
.include "doom.inc"

.equ FW_BANDS, 160               // bands of 2 pixels
.equ FW_DRAWS, 320               // 320 offsets are made, only the first 160 are used

// ---------------------------------------------------------------- wipe_StartScreen()
// keeps the picture as it is now as the old one
func wipe_StartScreen
    adrl    x1, screens
    ldr     x0, [x1, #16]           // screens[2]
    ldr     x1, [x1]                // screens[0]
    mov     x2, #SCREENWIDTH*SCREENHEIGHT
    b       memcpy

// ---------------------------------------------------------------- wipe_EndScreen()
// the new picture has been drawn completely: keep it, show the old one again
func wipe_EndScreen
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    adrl    x1, screens
    ldr     x0, [x1, #24]           // screens[3] = new
    ldr     x1, [x1]
    mov     x2, #SCREENWIDTH*SCREENHEIGHT
    bl      memcpy
    adrl    x1, screens
    ldr     x0, [x1]                // screens[0] = old again
    ldr     x1, [x1, #16]
    mov     x2, #SCREENWIDTH*SCREENHEIGHT
    bl      memcpy
    ldp     x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- wipe_ScreenWipe(w0 ticks) -> w0 done
func wipe_ScreenWipe
    fenter
    mov     w19, w0                 // steps to make
    adrl    x20, fw_y
    ldrw    w0, fw_go
    cbnz    w0, .Lfw_steps
    mov     w0, #1
    strw    w0, fw_go
    // §14.2 start values: 320 display draws
    bl      M_Random
    and     w0, w0, #15             // remainder by 16
    neg     w21, w0
    str     w21, [x20]
    mov     w22, #1
1:  bl      M_Random
    mov     w1, #3
    udiv    w2, w0, w1
    msub    w0, w2, w1, w0          // remainder by 3
    sub     w0, w0, #1
    add     w21, w21, w0
    cmp     w21, #0
    csel    w21, wzr, w21, gt       // above 0 -> 0
    cmn     w21, #16
    b.ne    2f
    mov     w21, #-15               // -16 -> -15
2:  str     w21, [x20, w22, uxtw #2]
    add     w22, w22, #1
    cmp     w22, #FW_DRAWS
    b.lo    1b

.Lfw_steps:
    adrl    x0, screens
    ldr     x24, [x0]               // shown
    ldr     x25, [x0, #16]          // old
    ldr     x26, [x0, #24]          // new
    mov     w23, #1                 // done (no band changed in any step)
.Lfw_step:
    cmp     w19, #0
    b.le    .Lfw_end
    sub     w19, w19, #1
    mov     w21, #0                 // band
.Lfw_band:
    ldr     w9, [x20, w21, uxtw #2] // offset
    tbz     w9, #31, 3f
    add     w9, w9, #1              // below 0: +1, still waits
    str     w9, [x20, w21, uxtw #2]
    mov     w23, #0
    b       .Lfw_nextband
3:  cmp     w9, #SCREENHEIGHT
    b.ge    .Lfw_nextband           // 200: done
    mov     w10, #8
    cmp     w9, #16
    add     w11, w9, #1
    csel    w10, w11, w10, lt       // dy
    add     w11, w9, w10
    cmp     w11, #SCREENHEIGHT
    b.lt    4f
    mov     w10, #SCREENHEIGHT
    sub     w10, w10, w9
4:  // new picture rows y .. y+dy-1 of this band
    lsl     w12, w21, #1            // column
    mov     w13, #SCREENWIDTH
    madd    w14, w9, w13, w12       // offset of row y
    mov     w15, w10
5:  ldrh    w16, [x26, x14]
    strh    w16, [x24, x14]
    add     x14, x14, #SCREENWIDTH
    subs    w15, w15, #1
    b.ne    5b
    add     w9, w9, w10
    str     w9, [x20, w21, uxtw #2]
    // old picture rows 0 .. 199-y moved down to rows y .. 199
    mov     w15, #SCREENHEIGHT
    subs    w15, w15, w9
    b.le    7f
    madd    w14, w9, w13, w12       // dest offset
    mov     x11, x12                // source offset (row 0)
6:  ldrh    w16, [x25, x11]
    strh    w16, [x24, x14]
    add     x11, x11, #SCREENWIDTH
    add     x14, x14, #SCREENWIDTH
    subs    w15, w15, #1
    b.ne    6b
7:  mov     w23, #0
.Lfw_nextband:
    add     w21, w21, #1
    cmp     w21, #FW_BANDS
    b.lo    .Lfw_band
    b       .Lfw_step
.Lfw_end:
    cbz     w23, 8f
    strw    wzr, fw_go              // the melt is over
8:  mov     w0, w23
    fexit

    .data
    .balign 4
fw_go:  .word 0
fw_y:   .space 4*FW_DRAWS
