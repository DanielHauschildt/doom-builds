// r_plane.inc - floors, ceilings and sky (chapter 09 §6), included by r_main.S
    .text

// r_clearplanes: start of a picture
r_clearplanes:
    ldrw    w0, viewwidth
    ldrw    w1, viewheight
    adrl    x2, r_floorclip
    adrl    x3, r_ceilingclip
    mov     w4, #-1
    mov     w5, #0
1:  cmp     w5, w0
    b.ge    2f
    strh    w1, [x2, x5, lsl #1]
    strh    w4, [x3, x5, lsl #1]
    add     w5, w5, #1
    b       1b
2:  adrl    x0, r_visplanes
    strw    x0, r_lastvisplane
    adrl    x0, r_openings
    strw    x0, r_lastopening
    // steps per column for floors (§6.2)
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, r_viewangle
    mov     w1, #ANG90
    sub     w0, w0, w1
    lsr     w0, w0, #ANGLETOFINESHIFT
    adrl    x1, finesine+2048*4
    ldr     w0, [x1, x0, lsl #2]
    ldrw    w1, r_centerxfrac
    bl      FixedDiv
    strw    w0, r_basexscale
    ldrw    w0, r_viewangle
    mov     w1, #ANG90
    sub     w0, w0, w1
    lsr     w0, w0, #ANGLETOFINESHIFT
    adrl    x1, finesine
    ldr     w0, [x1, x0, lsl #2]
    ldrw    w1, r_centerxfrac
    bl      FixedDiv
    neg     w0, w0
    strw    w0, r_baseyscale
    ldp     x29, x30, [sp], #16
    ret

// r_newplane(w0 height, w1 pic, w2 light, w3 minx, w4 maxx) -> x0  (§15: 128 surfaces)
r_newplane:
    ldrw    x5, r_lastvisplane
    adrl    x6, r_visplanes_end
    cmp     x5, x6
    b.lo    1f
    adrl    x0, .Lstr_visplanes
    b       I_Error
1:  add     x6, x5, #VISPLANE_SIZE
    strw    x6, r_lastvisplane
    str     w0, [x5, #VP_HEIGHT]
    str     w1, [x5, #VP_PIC]
    str     w2, [x5, #VP_LIGHT]
    str     w3, [x5, #VP_MINX]
    str     w4, [x5, #VP_MAXX]
    // all of top[] becomes empty (0xff)
    add     x6, x5, #VP_TOP
    mov     x7, #-1
    mov     w8, #0
2:  stp     x7, x7, [x6], #16
    add     w8, w8, #16
    cmp     w8, #VP_BOT-VP_TOP
    b.lo    2b
    mov     x0, x5
    ret

// r_findplane(w0 height, w1 pic, w2 light) -> x0: first surface with these properties (§6.1)
r_findplane:
    ldrw    w3, skyflatnum
    cmp     w1, w3
    b.ne    1f
    mov     w0, #0                      // all of the sky is one surface
    mov     w2, #0
1:  adrl    x4, r_visplanes
    ldrw    x5, r_lastvisplane
2:  cmp     x4, x5
    b.hs    3f
    ldr     w6, [x4, #VP_HEIGHT]
    cmp     w6, w0
    b.ne    21f
    ldr     w6, [x4, #VP_PIC]
    cmp     w6, w1
    b.ne    21f
    ldr     w6, [x4, #VP_LIGHT]
    cmp     w6, w2
    b.ne    21f
    mov     x0, x4
    ret
21: add     x4, x4, #VISPLANE_SIZE
    b       2b
3:  mov     w3, #SCREENWIDTH
    mov     w4, #-1
    b       r_newplane

// r_checkplane(x0 plane, w1 start, w2 stop) -> x0: a new surface if this one already has rows there (§6.1)
r_checkplane:
    ldr     w3, [x0, #VP_MINX]
    ldr     w4, [x0, #VP_MAXX]
    cmp     w1, w3
    csel    w5, w3, w1, lt              // intrl
    csel    w6, w1, w3, lt              // unionl
    cmp     w2, w4
    csel    w7, w4, w2, gt              // intrh
    csel    w8, w2, w4, gt              // unionh
    add     x9, x0, #VP_TOP+1
1:  cmp     w5, w7
    b.gt    2f
    ldrb    w10, [x9, w5, sxtw]
    cmp     w10, #0xff
    b.ne    3f
    add     w5, w5, #1
    b       1b
2:  str     w6, [x0, #VP_MINX]
    str     w8, [x0, #VP_MAXX]
    ret
3:  mov     w3, w1
    mov     w4, w2
    ldr     w1, [x0, #VP_PIC]
    ldr     w2, [x0, #VP_LIGHT]
    ldr     w0, [x0, #VP_HEIGHT]
    b       r_newplane

// r_drawplanes: all surfaces in the order of creation (§6.2, §6.3)
r_drawplanes:
    fenter
    adrl    x19, r_visplanes
.Ldp_loop:
    ldrw    x0, r_lastvisplane
    cmp     x19, x0
    b.hs    .Ldp_done
    ldr     w20, [x19, #VP_MINX]
    ldr     w21, [x19, #VP_MAXX]
    cmp     w20, w21
    b.gt    .Ldp_next
    ldr     w0, [x19, #VP_PIC]
    ldrw    w1, skyflatnum
    cmp     w0, w1
    b.ne    .Ldp_flat
    // sky (§6.3): column (view angle + A(x)) >> 22, T = 100 units, light table 0
    ldrw    w22, r_pspriteiscale
    ldrw    w0, detailshift
    lsr     w22, w22, w0
    adrl    x23, colormaps
    ldr     x23, [x23]
    ldrw    w24, skytexture
1:  cmp     w20, w21
    b.gt    .Ldp_next
    add     x0, x19, x20
    ldrb    w25, [x0, #VP_TOP+1]
    ldrb    w26, [x0, #VP_BOT+1]
    cmp     w25, w26
    b.gt    2f
    adrl    x1, r_xtoviewangle
    ldr     w1, [x1, x20, lsl #2]
    ldrw    w2, r_viewangle
    add     w1, w1, w2
    lsr     w1, w1, #22
    mov     w0, w24
    bl      r_getcolumn
    mov     x3, x0
    mov     w0, w20
    mov     w1, w25
    mov     w2, w26
    mov     x4, x23
    mov     w5, w22
    mov     w6, #100*FRACUNIT
    bl      r_drawcolumn
2:  add     w20, w20, #1
    b       1b

.Ldp_flat:
    // flat picture, height above the eye, light
    adrl    x1, flattranslation
    ldr     x1, [x1]
    ldr     w1, [x1, w0, sxtw #2]
    ldrw    w2, firstflat
    add     w0, w1, w2
    bl      W_CacheLumpNum
    strw    x0, r_ds_source
    ldr     w0, [x19, #VP_HEIGHT]
    ldrw    w1, r_viewz
    sub     w0, w0, w1
    cmp     w0, #0
    cneg    w0, w0, lt
    strw    w0, r_planeheight
    ldr     w0, [x19, #VP_LIGHT]
    asr     w0, w0, #4
    ldrw    w1, r_extralight
    add     w0, w0, w1
    cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #LIGHTLEVELS-1
    mov     w1, #LIGHTLEVELS-1
    csel    w0, w1, w0, gt
    adrl    x1, r_zlight
    mov     w2, #MAXLIGHTZ*8
    umaddl  x0, w0, w2, x1
    strw    x0, r_planezlight
    // empty columns at both ends
    mov     w0, #0xff
    add     x1, x19, x21
    strb    w0, [x1, #VP_TOP+2]         // top[maxx+1]
    add     x1, x19, x20
    strb    w0, [x1, #VP_TOP]           // top[minx-1]
    add     w21, w21, #1                // stop
    adrl    x22, r_spanstart
    // R_MakeSpans for each column
3:  cmp     w20, w21
    b.gt    .Ldp_next
    add     x0, x19, x20
    ldrb    w23, [x0, #VP_TOP]          // t1 = top[x-1]
    ldrb    w24, [x0, #VP_BOT]          // b1
    ldrb    w25, [x0, #VP_TOP+1]        // t2 = top[x]
    ldrb    w26, [x0, #VP_BOT+1]        // b2
4:  cmp     w23, w25
    b.ge    5f
    cmp     w23, w24
    b.gt    5f
    mov     w0, w23
    ldr     w1, [x22, x23, lsl #2]
    sub     w2, w20, #1
    bl      r_mapplane
    add     w23, w23, #1
    b       4b
5:  cmp     w24, w26
    b.le    6f
    cmp     w24, w23
    b.lt    6f
    mov     w0, w24
    ldr     w1, [x22, x24, lsl #2]
    sub     w2, w20, #1
    bl      r_mapplane
    sub     w24, w24, #1
    b       5b
6:  cmp     w25, w23
    b.ge    7f
    cmp     w25, w26
    b.gt    7f
    str     w20, [x22, x25, lsl #2]
    add     w25, w25, #1
    b       6b
7:  cmp     w26, w24
    b.le    8f
    cmp     w26, w25
    b.lt    8f
    str     w20, [x22, x26, lsl #2]
    sub     w26, w26, #1
    b       7b
8:  add     w20, w20, #1
    b       3b
.Ldp_next:
    add     x19, x19, #VISPLANE_SIZE
    b       .Ldp_loop
.Ldp_done:
    fexit

// r_mapplane(w0 y, w1 x1, w2 x2): one run of a floor or ceiling (§6.2), drawn with the packed place and step
r_mapplane:
    ldrw    w3, r_planeheight
    adrl    x4, r_yslope
    ldr     w4, [x4, w0, uxtw #2]
    smull   x3, w3, w4
    asr     x3, x3, #16                 // distance t
    ldrw    w4, r_basexscale
    smull   x5, w3, w4
    asr     x5, x5, #16                 // dx
    ldrw    w4, r_baseyscale
    smull   x6, w3, w4
    asr     x6, x6, #16                 // dy
    adrl    x4, r_distscale
    ldr     w4, [x4, w1, sxtw #2]
    smull   x7, w3, w4
    asr     x7, x7, #16                 // length l
    adrl    x4, r_xtoviewangle
    ldr     w4, [x4, w1, sxtw #2]
    ldrw    w8, r_viewangle
    add     w4, w4, w8
    lsr     w4, w4, #ANGLETOFINESHIFT
    adrl    x8, finesine
    add     x9, x8, #2048*4
    ldr     w9, [x9, x4, lsl #2]        // cos
    ldr     w8, [x8, x4, lsl #2]        // sin
    smull   x9, w9, w7
    asr     x9, x9, #16
    ldrw    w10, r_viewx
    add     w9, w10, w9                 // px
    smull   x8, w8, w7
    asr     x8, x8, #16
    ldrw    w10, r_viewy
    neg     w10, w10
    sub     w8, w10, w8                 // py
    // light table
    ldrw    x10, r_fixedcolormap
    cbnz    x10, 1f
    lsr     w10, w3, #20
    cmp     w10, #MAXLIGHTZ-1
    mov     w11, #MAXLIGHTZ-1
    csel    w10, w11, w10, hi
    ldrw    x11, r_planezlight
    ldr     x10, [x11, x10, lsl #3]
1:  // pack place and step
    lsl     w9, w9, #10
    and     w9, w9, #0xffff0000
    asr     w8, w8, #6
    and     w8, w8, #0xffff
    orr     w9, w9, w8                  // position
    lsl     w5, w5, #10
    and     w5, w5, #0xffff0000
    asr     w6, w6, #6
    and     w6, w6, #0xffff
    orr     w5, w5, w6                  // step
    ldrw    x11, r_ds_source
    adrl    x12, r_ylookup
    ldr     x12, [x12, w0, uxtw #3]
    ldrw    w13, detailshift
    lsl     w14, w1, w13
    adrl    x15, r_columnofs
    ldr     w14, [x15, w14, uxtw #2]
    add     x12, x12, x14               // dest
    sub     w2, w2, w1                  // count - 1
    cbnz    w13, 3f
2:  lsr     w3, w9, #26
    ubfx    w4, w9, #10, #6
    orr     w3, w3, w4, lsl #6
    ldrb    w3, [x11, x3]
    ldrb    w3, [x10, x3]
    strb    w3, [x12], #1
    add     w9, w9, w5
    subs    w2, w2, #1
    b.ge    2b
    ret
3:  lsr     w3, w9, #26
    ubfx    w4, w9, #10, #6
    orr     w3, w3, w4, lsl #6
    ldrb    w3, [x11, x3]
    ldrb    w3, [x10, x3]
    orr     w3, w3, w3, lsl #8
    strh    w3, [x12], #2
    add     w9, w9, w5
    subs    w2, w2, #1
    b.ge    3b
    ret

    .section .rodata
.Lstr_visplanes:    .asciz "R_FindPlane: no more visplanes"
    .text
