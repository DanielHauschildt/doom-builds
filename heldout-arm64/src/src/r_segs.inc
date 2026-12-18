// r_segs.inc - stretches of walls (chapter 09 §5.2-§5.5, §9.1), included by r_main.S
    .text

// r_scalefromglobalangle(w0 visangle) -> w0: true scale (§5.2). Sines read with unsigned angles (13.2 #30).
r_scalefromglobalangle:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w9, #ANG90
    ldrw    w1, r_viewangle
    sub     w2, w0, w1
    add     w2, w2, w9                  // anglea = 90 + A(x)
    adrl    x10, r_ws
    ldr     w3, [x10, #WS_NORMALANGLE]
    sub     w4, w0, w3
    add     w4, w4, w9                  // angleb = g(x)
    adrl    x5, finesine
    lsr     w2, w2, #ANGLETOFINESHIFT
    ldr     w2, [x5, x2, lsl #2]        // sinea
    lsr     w4, w4, #ANGLETOFINESHIFT
    ldr     w4, [x5, x4, lsl #2]        // sineb
    ldrw    w6, r_projection
    smull   x6, w6, w4
    asr     x6, x6, #16
    ldrw    w7, detailshift
    lsl     w6, w6, w7                  // num = p
    ldr     w8, [x10, #WS_DISTANCE]
    smull   x8, w8, w2
    asr     x8, x8, #16                 // den = w
    asr     w7, w6, #16
    cmp     w8, w7
    b.le    2f
    mov     w0, w6
    mov     w1, w8
    bl      FixedDiv
    mov     w1, #64*FRACUNIT
    cmp     w0, w1
    b.gt    2f
    mov     w1, #256
    cmp     w0, w1
    csel    w0, w1, w0, lt
    ldp     x29, x30, [sp], #16
    ret
2:  mov     w0, #64*FRACUNIT
    ldp     x29, x30, [sp], #16
    ret

// r_storewallrange(w0 start, w1 stop): one stretch (§5.2-§5.5) and its drawseg (§9.1)
r_storewallrange:
    fenter
    mov     w19, w0
    mov     w20, w1
    adrl    x26, r_ws
    ldrw    x21, r_ds_p
    adrl    x0, r_drawsegs_end
    cmp     x21, x0
    b.hs    .Lsw_exit                   // §15: 256 stretches
    ldr     x22, [x26, #WS_CURLINE]
    ldr     x23, [x26, #WS_FRONTSEC]
    ldr     x24, [x26, #WS_BACKSEC]
    ldr     x25, [x22, #SG_SIDEDEF]
    ldr     x27, [x22, #SG_LINEDEF]
    // the line is seen (automap)
    ldrh    w0, [x27, #LN_FLAGS]
    orr     w0, w0, #ML_MAPPED
    strh    w0, [x27, #LN_FLAGS]
    // n = angle + 90, s = |n - b| at most 90
    mov     w9, #ANG90
    ldr     w0, [x22, #SG_ANGLE]
    add     w0, w0, w9
    str     w0, [x26, #WS_NORMALANGLE]
    ldr     w1, [x26, #WS_ANGLE1]
    sub     w2, w0, w1
    cmp     w2, #0
    cneg    w2, w2, lt
    cmp     w2, w9
    csel    w28, w9, w2, hi             // s
    // r = distance to the start point, D = r * sin(90 - s)
    ldr     x2, [x22, #SG_V1]
    ldr     w0, [x2, #VX_X]
    ldr     w1, [x2, #VX_Y]
    bl      r_pointtodist
    str     w0, [x26, #WS_TEXCOL]       // keep hyp (temporarily)
    mov     w9, #ANG90
    sub     w1, w9, w28
    lsr     w1, w1, #ANGLETOFINESHIFT
    adrl    x2, finesine
    ldr     w1, [x2, x1, lsl #2]
    smull   x1, w0, w1
    asr     x1, x1, #16
    str     w1, [x26, #WS_DISTANCE]
    // drawseg
    str     x22, [x21, #DS_CURLINE]
    str     w19, [x21, #DS_X1]
    str     w20, [x21, #DS_X2]
    str     w19, [x26, #WS_RWX]
    add     w0, w20, #1
    str     w0, [x26, #WS_STOPX]
    // scales of the first and last column
    adrl    x2, r_xtoviewangle
    ldr     w0, [x2, x19, lsl #2]
    ldrw    w1, r_viewangle
    add     w0, w0, w1
    bl      r_scalefromglobalangle
    str     w0, [x21, #DS_SCALE1]
    str     w0, [x26, #WS_SCALE]
    cmp     w20, w19
    b.le    1f
    adrl    x2, r_xtoviewangle
    ldr     w0, [x2, x20, lsl #2]
    ldrw    w1, r_viewangle
    add     w0, w0, w1
    bl      r_scalefromglobalangle
    str     w0, [x21, #DS_SCALE2]
    ldr     w1, [x21, #DS_SCALE1]
    sub     w0, w0, w1
    sub     w2, w20, w19
    sdiv    w0, w0, w2
    str     w0, [x21, #DS_SCALESTEP]
    str     w0, [x26, #WS_SCALESTEP]
    b       2f
1:  str     w0, [x21, #DS_SCALE2]
    str     wzr, [x21, #DS_SCALESTEP]
    str     wzr, [x26, #WS_SCALESTEP]
2:  // heights relative to the eye
    ldrw    w10, r_viewz
    ldr     w0, [x23, #SEC_CEILINGHEIGHT]
    sub     w0, w0, w10
    str     w0, [x26, #WS_WORLDTOP]
    ldr     w0, [x23, #SEC_FLOORHEIGHT]
    sub     w0, w0, w10
    str     w0, [x26, #WS_WORLDBOT]
    str     wzr, [x26, #WS_MIDTEX]
    str     wzr, [x26, #WS_TOPTEX]
    str     wzr, [x26, #WS_BOTTEX]
    str     wzr, [x26, #WS_MASKEDF]
    str     xzr, [x21, #DS_MASKED]
    ldrsh   w11, [x27, #LN_FLAGS]
    cbnz    x24, .Lsw_twosided
    // --- solid piece
    ldrsh   w0, [x25, #SD_MIDTEXTURE]
    ldrw    x1, texturetranslation
    ldr     w1, [x1, w0, sxtw #2]
    str     w1, [x26, #WS_MIDTEX]
    mov     w1, #1
    str     w1, [x26, #WS_MARKFLOOR]
    str     w1, [x26, #WS_MARKCEIL]
    ldr     w1, [x26, #WS_WORLDTOP]
    tbz     w11, #4, 3f                 // ML_DONTPEGBOTTOM
    ldrw    x2, textureheight
    ldr     w2, [x2, w0, sxtw #2]
    ldr     w1, [x23, #SEC_FLOORHEIGHT]
    add     w1, w1, w2
    sub     w1, w1, w10
3:  ldr     w2, [x25, #SD_ROWOFFSET]
    add     w1, w1, w2
    str     w1, [x26, #WS_MIDMID]
    mov     w0, #SIL_TOP|SIL_BOTTOM
    str     w0, [x21, #DS_SIL]
    adrl    x0, r_screenheightarray
    str     x0, [x21, #DS_SPRTOP]
    adrl    x0, r_negonearray
    str     x0, [x21, #DS_SPRBOT]
    mov     w0, #MAXINT
    str     w0, [x21, #DS_BSIL]
    mov     w0, #MININT
    str     w0, [x21, #DS_TSIL]
    b       .Lsw_textured

.Lsw_twosided:
    str     xzr, [x21, #DS_SPRTOP]
    str     xzr, [x21, #DS_SPRBOT]
    mov     w12, #0                     // silhouette
    ldr     w0, [x23, #SEC_FLOORHEIGHT]  // front floor
    ldr     w1, [x24, #SEC_FLOORHEIGHT]  // back floor
    ldr     w2, [x23, #SEC_CEILINGHEIGHT]
    ldr     w3, [x24, #SEC_CEILINGHEIGHT]
    cmp     w0, w1
    b.le    4f
    mov     w12, #SIL_BOTTOM
    str     w0, [x21, #DS_BSIL]
    b       5f
4:  cmp     w1, w10
    b.le    5f
    mov     w12, #SIL_BOTTOM
    mov     w4, #MAXINT
    str     w4, [x21, #DS_BSIL]
5:  cmp     w2, w3
    b.ge    6f
    orr     w12, w12, #SIL_TOP
    str     w2, [x21, #DS_TSIL]
    b       7f
6:  cmp     w3, w10
    b.ge    7f
    orr     w12, w12, #SIL_TOP
    mov     w4, #MININT
    str     w4, [x21, #DS_TSIL]
7:  cmp     w3, w0
    b.gt    8f
    adrl    x4, r_negonearray
    str     x4, [x21, #DS_SPRBOT]
    mov     w4, #MAXINT
    str     w4, [x21, #DS_BSIL]
    orr     w12, w12, #SIL_BOTTOM
8:  cmp     w1, w2
    b.lt    9f
    adrl    x4, r_screenheightarray
    str     x4, [x21, #DS_SPRTOP]
    mov     w4, #MININT
    str     w4, [x21, #DS_TSIL]
    orr     w12, w12, #SIL_TOP
9:  str     w12, [x21, #DS_SIL]
    sub     w4, w3, w10
    str     w4, [x26, #WS_WORLDHIGH]
    sub     w5, w1, w10
    str     w5, [x26, #WS_WORLDLOW]
    // between two skies: the back ceiling is used (§5.3)
    ldrsh   w6, [x23, #SEC_CEILINGPIC]
    ldrsh   w7, [x24, #SEC_CEILINGPIC]
    ldrw    w8, skyflatnum
    cmp     w6, w8
    b.ne    10f
    cmp     w7, w8
    b.ne    10f
    str     w4, [x26, #WS_WORLDTOP]
10: // does the floor end here
    ldrsh   w8, [x23, #SEC_LIGHTLEVEL]
    ldrsh   w9, [x24, #SEC_LIGHTLEVEL]
    ldr     w13, [x26, #WS_WORLDBOT]
    mov     w14, #1
    cmp     w5, w13
    b.ne    11f
    ldrsh   w15, [x23, #SEC_FLOORPIC]
    ldrsh   w16, [x24, #SEC_FLOORPIC]
    cmp     w15, w16
    b.ne    11f
    cmp     w8, w9
    b.ne    11f
    mov     w14, #0
11: str     w14, [x26, #WS_MARKFLOOR]
    // does the ceiling end here
    ldr     w13, [x26, #WS_WORLDTOP]
    mov     w14, #1
    cmp     w4, w13
    b.ne    12f
    cmp     w6, w7
    b.ne    12f
    cmp     w8, w9
    b.ne    12f
    mov     w14, #0
12: str     w14, [x26, #WS_MARKCEIL]
    // shut pieces end both
    cmp     w3, w0
    b.le    13f
    cmp     w1, w2
    b.lt    14f
13: mov     w14, #1
    str     w14, [x26, #WS_MARKCEIL]
    str     w14, [x26, #WS_MARKFLOOR]
14: // upper texture
    ldr     w13, [x26, #WS_WORLDTOP]
    cmp     w4, w13
    b.ge    16f
    ldrsh   w0, [x25, #SD_TOPTEXTURE]
    ldrw    x1, texturetranslation
    ldr     w1, [x1, w0, sxtw #2]
    str     w1, [x26, #WS_TOPTEX]
    mov     w1, w13                     // flag 8: front ceiling
    tbnz    w11, #3, 15f
    ldrw    x2, textureheight
    ldr     w2, [x2, w0, sxtw #2]
    add     w1, w3, w2
    sub     w1, w1, w10
15: ldr     w2, [x25, #SD_ROWOFFSET]
    add     w1, w1, w2
    str     w1, [x26, #WS_TOPMID]
16: // lower texture
    ldr     w13, [x26, #WS_WORLDBOT]
    cmp     w5, w13
    b.le    18f
    ldrsh   w0, [x25, #SD_BOTTOMTEXTURE]
    ldrw    x1, texturetranslation
    ldr     w1, [x1, w0, sxtw #2]
    str     w1, [x26, #WS_BOTTEX]
    mov     w1, w5                      // back floor
    tbz     w11, #4, 17f
    ldr     w1, [x26, #WS_WORLDTOP]     // flag 16: front ceiling
17: ldr     w2, [x25, #SD_ROWOFFSET]
    add     w1, w1, w2
    str     w1, [x26, #WS_BOTMID]
18: // middle texture with a back sector: drawn later (§10)
    ldrsh   w0, [x25, #SD_MIDTEXTURE]
    cbz     w0, .Lsw_textured
    mov     w0, #1
    str     w0, [x26, #WS_MASKEDF]
    ldrw    x0, r_lastopening
    sub     x1, x0, w19, sxtw #1
    str     x1, [x21, #DS_MASKED]
    str     x1, [x26, #WS_MASKEDCOL]
    ldr     w2, [x26, #WS_STOPX]
    sub     w2, w2, w19
    add     x0, x0, w2, sxtw #1
    strw    x0, r_lastopening

.Lsw_textured:
    ldr     w0, [x26, #WS_MIDTEX]
    ldr     w1, [x26, #WS_TOPTEX]
    orr     w0, w0, w1
    ldr     w1, [x26, #WS_BOTTEX]
    orr     w0, w0, w1
    ldr     w1, [x26, #WS_MASKEDF]
    orr     w0, w0, w1
    str     w0, [x26, #WS_SEGTEXTURED]
    cbz     w0, .Lsw_marks
    // texture offset o (§5.5)
    ldr     w1, [x26, #WS_TEXCOL]       // hyp
    lsr     w2, w28, #ANGLETOFINESHIFT
    adrl    x3, finesine
    ldr     w2, [x3, x2, lsl #2]
    smull   x2, w1, w2
    asr     x2, x2, #16
    ldr     w3, [x26, #WS_NORMALANGLE]
    ldr     w4, [x26, #WS_ANGLE1]
    sub     w3, w3, w4
    mov     w4, #ANG180
    cmp     w3, w4
    b.hs    19f
    neg     w2, w2
19: ldr     w3, [x25, #SD_TEXTUREOFFSET]
    add     w2, w2, w3
    ldr     w3, [x22, #SG_OFFSET]
    add     w2, w2, w3
    str     w2, [x26, #WS_OFFSET]
    mov     w3, #ANG90
    ldrw    w4, r_viewangle
    add     w3, w3, w4
    ldr     w4, [x26, #WS_NORMALANGLE]
    sub     w3, w3, w4
    str     w3, [x26, #WS_CENTERANGLE]
    // light of the wall (§4)
    ldrw    x0, r_fixedcolormap
    cbz     x0, 20f
    adrl    x0, r_scalelightfixed
    str     x0, [x26, #WS_WALLLIGHTS]
    b       .Lsw_marks
20: ldrsh   w0, [x23, #SEC_LIGHTLEVEL]
    asr     w0, w0, #4
    ldrw    w1, r_extralight
    add     w0, w0, w1
    ldr     x2, [x22, #SG_V1]
    ldr     x3, [x22, #SG_V2]
    ldr     w4, [x2, #VX_Y]
    ldr     w5, [x3, #VX_Y]
    cmp     w4, w5
    b.ne    21f
    sub     w0, w0, #1
    b       22f
21: ldr     w4, [x2, #VX_X]
    ldr     w5, [x3, #VX_X]
    cmp     w4, w5
    b.ne    22f
    add     w0, w0, #1
22: cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #LIGHTLEVELS-1
    mov     w1, #LIGHTLEVELS-1
    csel    w0, w1, w0, gt
    mov     w1, #MAXLIGHTSCALE*8
    adrl    x2, r_scalelight
    umaddl  x0, w0, w1, x2
    str     x0, [x26, #WS_WALLLIGHTS]

.Lsw_marks:
    // surfaces on the wrong side of the eye don't end here (§5.4)
    ldr     w0, [x23, #SEC_FLOORHEIGHT]
    cmp     w0, w10
    b.lt    23f
    str     wzr, [x26, #WS_MARKFLOOR]
23: ldr     w0, [x23, #SEC_CEILINGHEIGHT]
    cmp     w0, w10
    b.gt    24f
    ldrsh   w0, [x23, #SEC_CEILINGPIC]
    ldrw    w1, skyflatnum
    cmp     w0, w1
    b.eq    24f
    str     wzr, [x26, #WS_MARKCEIL]
24: // edges in 4096ths of a row (§5.3)
    ldrw    w12, r_centeryfrac
    asr     w12, w12, #4
    ldr     w13, [x26, #WS_SCALESTEP]
    ldr     w14, [x26, #WS_SCALE]
    ldr     w0, [x26, #WS_WORLDTOP]
    asr     w0, w0, #4
    str     w0, [x26, #WS_WORLDTOP]
    smull   x1, w13, w0
    asr     x1, x1, #16
    neg     w1, w1
    str     w1, [x26, #WS_TOPSTEP]
    smull   x1, w0, w14
    asr     x1, x1, #16
    sub     w1, w12, w1
    str     w1, [x26, #WS_TOPFRAC]
    ldr     w0, [x26, #WS_WORLDBOT]
    asr     w0, w0, #4
    str     w0, [x26, #WS_WORLDBOT]
    smull   x1, w13, w0
    asr     x1, x1, #16
    neg     w1, w1
    str     w1, [x26, #WS_BOTSTEP]
    smull   x1, w0, w14
    asr     x1, x1, #16
    sub     w1, w12, w1
    str     w1, [x26, #WS_BOTFRAC]
    cbz     x24, 26f
    ldr     w0, [x26, #WS_WORLDHIGH]
    asr     w0, w0, #4
    ldr     w2, [x26, #WS_WORLDTOP]
    cmp     w0, w2
    b.ge    25f
    smull   x1, w0, w14
    asr     x1, x1, #16
    sub     w1, w12, w1
    str     w1, [x26, #WS_PIXHIGH]
    smull   x1, w13, w0
    asr     x1, x1, #16
    neg     w1, w1
    str     w1, [x26, #WS_PIXHIGHSTEP]
25: ldr     w0, [x26, #WS_WORLDLOW]
    asr     w0, w0, #4
    ldr     w2, [x26, #WS_WORLDBOT]
    cmp     w0, w2
    b.le    26f
    smull   x1, w0, w14
    asr     x1, x1, #16
    sub     w1, w12, w1
    str     w1, [x26, #WS_PIXLOW]
    smull   x1, w13, w0
    asr     x1, x1, #16
    neg     w1, w1
    str     w1, [x26, #WS_PIXLOWSTEP]
26: // surfaces for this stretch (§6.1)
    ldr     w0, [x26, #WS_MARKCEIL]
    cbz     w0, 27f
    ldr     x0, [x26, #WS_CEILPLANE]
    mov     w1, w19
    mov     w2, w20
    bl      r_checkplane
    str     x0, [x26, #WS_CEILPLANE]
27: ldr     w0, [x26, #WS_MARKFLOOR]
    cbz     w0, 28f
    ldr     x0, [x26, #WS_FLOORPLANE]
    mov     w1, w19
    mov     w2, w20
    bl      r_checkplane
    str     x0, [x26, #WS_FLOORPLANE]
28: bl      r_rendersegloop
    // limits for objects (§9.1)
    ldr     w12, [x21, #DS_SIL]
    ldr     w13, [x26, #WS_MASKEDF]
    ldr     w2, [x26, #WS_STOPX]
    sub     w2, w2, w19                 // count
    tst     w12, #SIL_TOP
    ccmp    w13, #0, #0, eq             // (sil&TOP) || masked
    b.eq    30f
    ldr     x0, [x21, #DS_SPRTOP]
    cbnz    x0, 30f
    ldrw    x0, r_lastopening
    adrl    x1, r_ceilingclip
    add     x1, x1, w19, sxtw #1
    mov     w3, #0
29: ldrh    w4, [x1, x3, lsl #1]
    strh    w4, [x0, x3, lsl #1]
    add     w3, w3, #1
    cmp     w3, w2
    b.lt    29b
    sub     x1, x0, w19, sxtw #1
    str     x1, [x21, #DS_SPRTOP]
    add     x0, x0, w2, sxtw #1
    strw    x0, r_lastopening
30: tst     w12, #SIL_BOTTOM
    ccmp    w13, #0, #0, eq
    b.eq    32f
    ldr     x0, [x21, #DS_SPRBOT]
    cbnz    x0, 32f
    ldrw    x0, r_lastopening
    adrl    x1, r_floorclip
    add     x1, x1, w19, sxtw #1
    mov     w3, #0
31: ldrh    w4, [x1, x3, lsl #1]
    strh    w4, [x0, x3, lsl #1]
    add     w3, w3, #1
    cmp     w3, w2
    b.lt    31b
    sub     x1, x0, w19, sxtw #1
    str     x1, [x21, #DS_SPRBOT]
    add     x0, x0, w2, sxtw #1
    strw    x0, r_lastopening
32: cbz     w13, 34f
    tst     w12, #SIL_TOP
    b.ne    33f
    orr     w12, w12, #SIL_TOP
    mov     w0, #MININT
    str     w0, [x21, #DS_TSIL]
33: tst     w12, #SIL_BOTTOM
    b.ne    34f
    orr     w12, w12, #SIL_BOTTOM
    mov     w0, #MAXINT
    str     w0, [x21, #DS_BSIL]
34: str     w12, [x21, #DS_SIL]
    add     x21, x21, #DRAWSEG_SIZE
    strw    x21, r_ds_p
.Lsw_exit:
    fexit

// r_getcolumn(w0 texture, w1 column) -> x0: first pixel of the column (§7)
r_getcolumn:
    ldrw    x2, r_texwidthmask
    ldr     w2, [x2, w0, uxtw #2]
    and     w1, w1, w2
    ldrw    x3, r_texcols
    ldr     x3, [x3, w0, uxtw #3]
    ldr     x0, [x3, w1, uxtw #3]
    ret

// r_rendersegloop: the columns of a stretch (§5.4, §5.5)
r_rendersegloop:
    fenter
    adrl    x26, r_ws
    ldr     w19, [x26, #WS_RWX]
    ldr     w20, [x26, #WS_STOPX]
    ldr     w21, [x26, #WS_TOPFRAC]
    ldr     w22, [x26, #WS_BOTFRAC]
    ldr     w23, [x26, #WS_SCALE]
    adrl    x24, r_ceilingclip
    adrl    x25, r_floorclip
.Lsl_loop:
    cmp     w19, w20
    b.ge    .Lsl_done
    // first row a of the wall
    mov     w0, #4095
    add     w27, w21, w0
    asr     w27, w27, #12
    ldrsh   w0, [x24, x19, lsl #1]      // U
    add     w1, w0, #1
    cmp     w27, w1
    csel    w27, w1, w27, lt
    ldrsh   w2, [x25, x19, lsl #1]      // L
    ldr     w3, [x26, #WS_MARKCEIL]
    cbz     w3, 1f
    sub     w4, w27, #1                 // bottom
    cmp     w4, w2
    b.lt    2f
    sub     w4, w2, #1
2:  cmp     w1, w4
    b.gt    1f
    ldr     x5, [x26, #WS_CEILPLANE]
    add     x5, x5, x19
    strb    w1, [x5, #VP_TOP+1]
    strb    w4, [x5, #VP_BOT+1]
1:  // last row z
    asr     w28, w22, #12
    cmp     w28, w2
    b.lt    3f
    sub     w28, w2, #1
3:  ldr     w3, [x26, #WS_MARKFLOOR]
    cbz     w3, 4f
    add     w1, w28, #1                 // top
    sub     w4, w2, #1                  // bottom
    cmp     w1, w0
    b.gt    5f
    add     w1, w0, #1
5:  cmp     w1, w4
    b.gt    4f
    ldr     x5, [x26, #WS_FLOORPLANE]
    add     x5, x5, x19
    strb    w1, [x5, #VP_TOP+1]
    strb    w4, [x5, #VP_BOT+1]
4:  ldr     w3, [x26, #WS_SEGTEXTURED]
    cbz     w3, 6f
    // texture column, light, step
    ldr     w0, [x26, #WS_CENTERANGLE]
    adrl    x1, r_xtoviewangle
    ldr     w1, [x1, x19, lsl #2]
    add     w0, w0, w1
    lsr     w0, w0, #ANGLETOFINESHIFT
    adrl    x1, finetangent
    ldr     w0, [x1, x0, lsl #2]
    ldr     w1, [x26, #WS_DISTANCE]
    smull   x0, w0, w1
    asr     x0, x0, #16
    ldr     w1, [x26, #WS_OFFSET]
    sub     w0, w1, w0
    asr     w0, w0, #16
    str     w0, [x26, #WS_TEXCOL]
    lsr     w0, w23, #12
    cmp     w0, #MAXLIGHTSCALE-1
    mov     w1, #MAXLIGHTSCALE-1
    csel    w0, w1, w0, hi
    ldr     x1, [x26, #WS_WALLLIGHTS]
    ldr     x0, [x1, x0, lsl #3]
    str     x0, [x26, #WS_COLORMAP]
    mov     w0, #-1
    udiv    w0, w0, w23
    str     w0, [x26, #WS_ISCALE]
6:  ldr     w0, [x26, #WS_MIDTEX]
    cbz     w0, 7f
    // middle texture on a solid piece
    ldr     w1, [x26, #WS_TEXCOL]
    bl      r_getcolumn
    mov     x3, x0
    mov     w0, w19
    mov     w1, w27
    mov     w2, w28
    ldr     x4, [x26, #WS_COLORMAP]
    ldr     w5, [x26, #WS_ISCALE]
    ldr     w6, [x26, #WS_MIDMID]
    bl      r_drawcolumn
    ldrw    w0, viewheight
    strh    w0, [x24, x19, lsl #1]
    mov     w0, #-1
    strh    w0, [x25, x19, lsl #1]
    b       .Lsl_next
7:  ldr     w0, [x26, #WS_TOPTEX]
    cbz     w0, 9f
    // upper texture
    ldr     w1, [x26, #WS_PIXHIGH]
    asr     w2, w1, #12                 // y
    ldr     w3, [x26, #WS_PIXHIGHSTEP]
    add     w1, w1, w3
    str     w1, [x26, #WS_PIXHIGH]
    ldrsh   w3, [x25, x19, lsl #1]
    cmp     w2, w3
    b.lt    71f
    sub     w2, w3, #1
71: cmp     w2, w27
    b.lt    8f
    strh    w2, [x24, x19, lsl #1]      // U = y (stored before drawing; the drawing doesn't read it)
    str     w2, [sp, #-16]!
    ldr     w1, [x26, #WS_TEXCOL]
    bl      r_getcolumn
    mov     x3, x0
    mov     w0, w19
    mov     w1, w27
    ldr     w2, [sp], #16
    ldr     x4, [x26, #WS_COLORMAP]
    ldr     w5, [x26, #WS_ISCALE]
    ldr     w6, [x26, #WS_TOPMID]
    bl      r_drawcolumn
    b       10f
8:  sub     w0, w27, #1
    strh    w0, [x24, x19, lsl #1]
    b       10f
9:  ldr     w0, [x26, #WS_MARKCEIL]
    cbz     w0, 10f
    sub     w0, w27, #1
    strh    w0, [x24, x19, lsl #1]
10: ldr     w0, [x26, #WS_BOTTEX]
    cbz     w0, 12f
    // lower texture
    ldr     w1, [x26, #WS_PIXLOW]
    mov     w2, #4095
    add     w2, w1, w2
    asr     w2, w2, #12                 // y
    ldr     w3, [x26, #WS_PIXLOWSTEP]
    add     w1, w1, w3
    str     w1, [x26, #WS_PIXLOW]
    ldrsh   w3, [x24, x19, lsl #1]      // new U
    cmp     w2, w3
    b.gt    101f
    add     w2, w3, #1
101:cmp     w2, w28
    b.gt    11f
    strh    w2, [x25, x19, lsl #1]
    mov     w1, w2
    str     w1, [sp, #-16]!
    ldr     w0, [x26, #WS_BOTTEX]
    ldr     w1, [x26, #WS_TEXCOL]
    bl      r_getcolumn
    mov     x3, x0
    mov     w0, w19
    ldr     w1, [sp], #16
    mov     w2, w28
    ldr     x4, [x26, #WS_COLORMAP]
    ldr     w5, [x26, #WS_ISCALE]
    ldr     w6, [x26, #WS_BOTMID]
    bl      r_drawcolumn
    b       13f
11: add     w0, w28, #1
    strh    w0, [x25, x19, lsl #1]
    b       13f
12: ldr     w0, [x26, #WS_MARKFLOOR]
    cbz     w0, 13f
    add     w0, w28, #1
    strh    w0, [x25, x19, lsl #1]
13: ldr     w0, [x26, #WS_MASKEDF]
    cbz     w0, .Lsl_next
    ldr     x1, [x26, #WS_MASKEDCOL]
    ldr     w0, [x26, #WS_TEXCOL]
    strh    w0, [x1, x19, lsl #1]
.Lsl_next:
    ldr     w0, [x26, #WS_SCALESTEP]
    add     w23, w23, w0
    ldr     w0, [x26, #WS_TOPSTEP]
    add     w21, w21, w0
    ldr     w0, [x26, #WS_BOTSTEP]
    add     w22, w22, w0
    add     w19, w19, #1
    b       .Lsl_loop
.Lsl_done:
    fexit
