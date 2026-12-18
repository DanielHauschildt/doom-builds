// r_draw.inc - column and span drawers (chapter 09 §5.5, §8.3, §12), included by r_main.S
// Column drawers: w0 view column, w1 first row, w2 last row, x3 source, x4 light table,
//                 w5 row step v, w6 top edge T, x7 translation table (translated drawer only)
    .text

r_drawcolumn:
    subs    w8, w2, w1
    b.lt    9f
    tbnz    w1, #31, .Ldc_err
    cmp     w2, #SCREENHEIGHT
    b.ge    .Ldc_err
    ldrw    w9, r_centery
    sub     w9, w1, w9
    madd    w6, w9, w5, w6              // T + (y - m) * v
    adrl    x9, r_ylookup
    ldr     x9, [x9, w1, uxtw #3]
    ldrw    w10, detailshift
    lsl     w11, w0, w10
    adrl    x12, r_columnofs
    ldr     w11, [x12, w11, uxtw #2]
    add     x9, x9, x11
    cbnz    w10, 2f
1:  ubfx    w11, w6, #16, #7            // row, remainder by 128
    ldrb    w11, [x3, x11]
    ldrb    w11, [x4, x11]
    strb    w11, [x9]
    add     x9, x9, #SCREENWIDTH
    add     w6, w6, w5
    subs    w8, w8, #1
    b.ge    1b
9:  ret
2:  ubfx    w11, w6, #16, #7
    ldrb    w11, [x3, x11]
    ldrb    w11, [x4, x11]
    orr     w11, w11, w11, lsl #8
    strh    w11, [x9]
    add     x9, x9, #SCREENWIDTH
    add     w6, w6, w5
    subs    w8, w8, #1
    b.ge    2b
    ret
.Ldc_err:
    mov     w3, w0
    adrl    x0, .Lstr_drawcol
    b       I_Error

// player colors (§12.2): no remainder by 128; pixel -1 is the byte before the strip
r_drawtranslatedcolumn:
    subs    w8, w2, w1
    b.lt    9f
    tbnz    w1, #31, .Ldc_err
    cmp     w2, #SCREENHEIGHT
    b.ge    .Ldc_err
    ldrw    w9, r_centery
    sub     w9, w1, w9
    madd    w6, w9, w5, w6
    adrl    x9, r_ylookup
    ldr     x9, [x9, w1, uxtw #3]
    ldrw    w10, detailshift
    lsl     w11, w0, w10
    adrl    x12, r_columnofs
    ldr     w11, [x12, w11, uxtw #2]
    add     x9, x9, x11
    cbnz    w10, 2f
1:  asr     w11, w6, #16
    ldrb    w11, [x3, w11, sxtw]
    ldrb    w11, [x7, x11]
    ldrb    w11, [x4, x11]
    strb    w11, [x9]
    add     x9, x9, #SCREENWIDTH
    add     w6, w6, w5
    subs    w8, w8, #1
    b.ge    1b
9:  ret
2:  asr     w11, w6, #16
    ldrb    w11, [x3, w11, sxtw]
    ldrb    w11, [x7, x11]
    ldrb    w11, [x4, x11]
    orr     w11, w11, w11, lsl #8
    strh    w11, [x9]
    add     x9, x9, #SCREENWIDTH
    add     w6, w6, w5
    subs    w8, w8, #1
    b.ge    2b
    ret

// shadows (§12.1): pixel from the row below or above through light table 6, persistent pattern
r_drawfuzzcolumn:
    cmp     w1, #0
    csinc   w1, w1, wzr, ne             // first row of the view -> 1
    ldrw    w9, viewheight
    sub     w10, w9, #1
    cmp     w2, w10
    b.ne    1f
    sub     w2, w9, #2
1:  subs    w8, w2, w1
    b.lt    9f
    tbnz    w1, #31, .Ldc_err
    cmp     w2, #SCREENHEIGHT
    b.ge    .Ldc_err
    adrl    x9, r_ylookup
    ldr     x9, [x9, w1, uxtw #3]
    ldrw    w10, detailshift
    lsl     w11, w0, w10
    adrl    x12, r_columnofs
    ldr     w11, [x12, w11, uxtw #2]
    add     x9, x9, x11
    adrl    x4, colormaps
    ldr     x4, [x4]
    add     x4, x4, #6*256
    adrl    x12, r_fuzzoffset
    adrl    x13, r_fuzzpos
    ldr     w14, [x13]
2:  ldrsh   x15, [x12, x14, lsl #1]
    ldrb    w11, [x9, x15]
    ldrb    w11, [x4, x11]
    strb    w11, [x9]
    cbz     w10, 3f
    add     x16, x9, #1                 // low detail: the second pixel reads its own neighbor (13.2 #17)
    ldrb    w11, [x16, x15]
    ldrb    w11, [x4, x11]
    strb    w11, [x16]
3:  add     w14, w14, #1
    cmp     w14, #50
    csel    w14, wzr, w14, eq
    add     x9, x9, #SCREENWIDTH
    subs    w8, w8, #1
    b.ge    2b
    str     w14, [x13]
9:  ret

    .section .rodata
    .balign 2
.equ FZ, SCREENWIDTH
r_fuzzoffset:
    .hword FZ,-FZ,FZ,-FZ,FZ,FZ,-FZ,FZ,FZ,-FZ
    .hword FZ,FZ,FZ,-FZ,FZ,FZ,FZ,-FZ,-FZ,-FZ
    .hword -FZ,FZ,-FZ,-FZ,FZ,FZ,FZ,FZ,-FZ,FZ
    .hword -FZ,FZ,FZ,-FZ,-FZ,FZ,FZ,-FZ,-FZ,-FZ
    .hword -FZ,FZ,FZ,FZ,FZ,-FZ,FZ,FZ,-FZ,FZ
.Lstr_drawcol:      .asciz "R_DrawColumn: %i to %i at %i"
    .text
