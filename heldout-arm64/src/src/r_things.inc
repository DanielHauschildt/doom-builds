// r_things.inc - objects, what hides them, walls with holes, the weapon (chapter 09 §8-§12), included by r_main.S
    .text

// r_addsprites(x0 sector): objects of a sector, once per picture (§8.1)
r_addsprites:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldrw    w1, validcount
    ldr     w2, [x0, #SEC_VALIDCOUNT]
    cmp     w1, w2
    b.eq    9f
    str     w1, [x0, #SEC_VALIDCOUNT]
    ldrsh   w1, [x0, #SEC_LIGHTLEVEL]
    asr     w1, w1, #4
    ldrw    w2, r_extralight
    add     w1, w1, w2
    cmp     w1, #0
    csel    w1, wzr, w1, lt
    cmp     w1, #LIGHTLEVELS-1
    mov     w2, #LIGHTLEVELS-1
    csel    w1, w2, w1, gt
    adrl    x2, r_scalelight
    mov     w3, #MAXLIGHTSCALE*8
    umaddl  x1, w1, w3, x2
    strw    x1, r_spritelights
    ldr     x19, [x0, #SEC_THINGLIST]
1:  cbz     x19, 9f
    mov     x0, x19
    bl      r_projectsprite
    ldr     x19, [x19, #MO_SNEXT]
    b       1b
9:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// r_spriteframe(w0 sprite, w1 frame) -> x0 spriteframe (fatal error if it doesn't exist)
r_spriteframe:
    cmp     w0, #NUMSPRITES
    b.hs    8f
    adrl    x2, r_sprites
    add     x2, x2, x0, lsl #4
    ldr     w3, [x2, #SPD_NUMFRAMES]
    and     w1, w1, #FF_FRAMEMASK
    cmp     w1, w3
    b.ge    8f
    ldr     x2, [x2, #SPD_FRAMES]
    mov     w3, #SPRITEFRAME_SIZE
    umaddl  x0, w1, w3, x2
    ret
8:  mov     w2, w1
    mov     w1, w0
    adrl    x0, .Lstr_badframe2
    b       I_Error

// r_projectsprite(x0 mobj): depth, side distance, picture, columns (§8.1, §8.2)
r_projectsprite:
    fenter
    mov     x19, x0
    ldr     w0, [x19, #MO_X]
    ldrw    w1, r_viewx
    sub     w20, w0, w1                 // ox
    ldr     w0, [x19, #MO_Y]
    ldrw    w1, r_viewy
    sub     w21, w0, w1                 // oy
    ldrw    w22, r_viewcos
    ldrw    w23, r_viewsin
    smull   x0, w20, w22
    asr     x0, x0, #16
    smull   x1, w21, w23
    asr     x1, x1, #16
    neg     w1, w1
    sub     w24, w0, w1                 // depth tz
    mov     w0, #4*FRACUNIT
    cmp     w24, w0
    b.lt    .Lps_exit
    ldrw    w0, r_projection
    mov     w1, w24
    bl      FixedDiv
    mov     w25, w0                     // xscale a
    smull   x0, w20, w23
    asr     x0, x0, #16
    neg     w0, w0                      // gxt
    smull   x1, w21, w22
    asr     x1, x1, #16                 // gyt
    add     w0, w1, w0
    neg     w26, w0                     // tx = q
    cmp     w26, #0
    cneg    w0, w26, lt
    lsl     w1, w24, #2
    cmp     w0, w1
    b.gt    .Lps_exit
    // picture
    ldr     w0, [x19, #MO_SPRITE]
    ldr     w1, [x19, #MO_FRAME]
    bl      r_spriteframe
    mov     x27, x0
    ldr     w0, [x27, #FR_ROTATE]
    mov     w28, #0                     // view index
    cbz     w0, 1f
    ldr     w0, [x19, #MO_X]
    ldr     w1, [x19, #MO_Y]
    bl      R_PointToAngle
    ldr     w1, [x19, #MO_ANGLE]
    sub     w0, w0, w1
    mov     w1, #0x90000000
    add     w0, w0, w1
    lsr     w28, w0, #29
1:  add     x0, x27, #FR_LUMP
    ldr     w0, [x0, x28, lsl #2]
    add     x1, x27, #FR_FLIP
    ldrb    w27, [x1, x28]              // flip
    ldrw    w1, r_firstspritelump
    add     w0, w0, w1
    bl      W_CacheLumpNum
    mov     x28, x0                     // patch
    // first and last column
    ldrsh   w0, [x28, #4]
    lsl     w0, w0, #16
    sub     w26, w26, w0                // tx -= left offset
    smull   x0, w26, w25
    asr     x0, x0, #16
    ldrw    w1, r_centerxfrac
    add     w0, w1, w0
    asr     w20, w0, #16                // x1
    ldrw    w2, viewwidth
    cmp     w20, w2
    b.gt    .Lps_exit
    ldrsh   w0, [x28]
    lsl     w0, w0, #16
    add     w26, w26, w0
    smull   x0, w26, w25
    asr     x0, x0, #16
    add     w0, w1, w0
    asr     w0, w0, #16
    sub     w21, w0, #1                 // x2
    tbnz    w21, #31, .Lps_exit
    // new vissprite (§15: 128)
    ldrw    x22, r_vissprite_p
    adrl    x0, r_vissprites_end
    cmp     x22, x0
    b.hs    .Lps_exit
    add     x0, x22, #VISSPRITE_SIZE
    strw    x0, r_vissprite_p
    ldr     w0, [x19, #MO_FLAGS]
    str     w0, [x22, #VS_FLAGS]
    ldrw    w0, detailshift
    lsl     w0, w25, w0
    str     w0, [x22, #VS_SCALE]
    ldr     w0, [x19, #MO_X]
    str     w0, [x22, #VS_GX]
    ldr     w0, [x19, #MO_Y]
    str     w0, [x22, #VS_GY]
    ldr     w0, [x19, #MO_Z]
    str     w0, [x22, #VS_GZ]
    ldrsh   w1, [x28, #6]
    lsl     w1, w1, #16
    add     w0, w0, w1
    str     w0, [x22, #VS_GZT]
    ldrw    w1, r_viewz
    sub     w0, w0, w1
    str     w0, [x22, #VS_TEXMID]
    cmp     w20, #0
    csel    w0, wzr, w20, lt
    str     w0, [x22, #VS_X1]
    ldrw    w2, viewwidth
    sub     w2, w2, #1
    cmp     w21, w2
    csel    w0, w2, w21, gt
    str     w0, [x22, #VS_X2]
    mov     w0, #FRACUNIT
    mov     w1, w25
    bl      FixedDiv                    // i = 1 / a
    cbz     w27, 2f
    ldrsh   w1, [x28]
    lsl     w1, w1, #16
    sub     w1, w1, #1
    neg     w0, w0
    b       3f
2:  mov     w1, #0
3:  str     w0, [x22, #VS_XISCALE]
    ldr     w2, [x22, #VS_X1]
    subs    w3, w2, w20
    b.le    4f
    madd    w1, w0, w3, w1
4:  str     w1, [x22, #VS_STARTFRAC]
    str     x28, [x22, #VS_PATCH]
    // light (§4)
    ldr     w0, [x19, #MO_FLAGS]
    mov     x1, #0
    tst     w0, #MF_SHADOWED
    b.ne    5f
    ldrw    x1, r_fixedcolormap
    cbnz    x1, 5f
    ldr     w2, [x19, #MO_FRAME]
    adrl    x1, colormaps
    ldr     x1, [x1]
    tst     w2, #FF_FULLBRIGHT
    b.ne    5f
    ldrw    w3, detailshift
    mov     w4, #12
    sub     w4, w4, w3
    asr     w2, w25, w4
    cmp     w2, #MAXLIGHTSCALE-1
    mov     w3, #MAXLIGHTSCALE-1
    csel    w2, w3, w2, gt
    ldrw    x3, r_spritelights
    ldr     x1, [x3, w2, sxtw #3]
5:  str     x1, [x22, #VS_COLORMAP]
.Lps_exit:
    fexit

// r_drawmaskedcol(x0 column (strip heads), x1 limit): one column of strips (§8.3)
// uses r_mc: MC_X, MC_TOPSCREEN, MC_SCALE, MC_TEXMID, MC_ISCALE, clips, colfunc, colormap
r_drawmaskedcol:
    stp     x29, x30, [sp, #-64]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    stp     x23, x24, [sp, #48]
    mov     x19, x0
    mov     x20, x1
    adrl    x21, r_mc
    ldr     w22, [x21, #MC_X]
1:  cmp     x19, x20
    b.hs    9f
    ldrb    w23, [x19]                  // row of the strip
    cmp     w23, #0xff
    b.eq    9f
    ldrb    w24, [x19, #1]              // count
    ldr     w2, [x21, #MC_SCALE]
    ldr     w3, [x21, #MC_TOPSCREEN]
    madd    w4, w2, w23, w3             // topscreen
    madd    w5, w2, w24, w4             // bottomscreen
    mov     w6, #0xffff
    add     w1, w4, w6
    asr     w1, w1, #16                 // yl
    sub     w2, w5, #1
    asr     w2, w2, #16                 // yh
    ldr     x6, [x21, #MC_FLOORCLIP]
    ldrsh   w6, [x6, x22, lsl #1]
    cmp     w2, w6
    b.lt    2f
    sub     w2, w6, #1
2:  ldr     x6, [x21, #MC_CEILCLIP]
    ldrsh   w6, [x6, x22, lsl #1]
    cmp     w1, w6
    b.gt    3f
    add     w1, w6, #1
3:  cmp     w1, w2
    b.gt    4f
    mov     w0, w22
    add     x3, x19, #3
    ldr     x4, [x21, #MC_COLORMAP]
    ldr     w5, [x21, #MC_ISCALE]
    ldr     w6, [x21, #MC_TEXMID]
    sub     w6, w6, w23, lsl #16
    ldr     x7, [x21, #MC_TRANS]
    ldr     x8, [x21, #MC_COLFUNC]
    blr     x8
4:  add     x19, x19, x24
    add     x19, x19, #4
    b       1b
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x23, x24, [sp, #48]
    ldp     x29, x30, [sp], #64
    ret

// r_drawvissprite(x0 vissprite): uses MC_FLOORCLIP / MC_CEILCLIP already set (§8.2, §12)
r_drawvissprite:
    fenter
    mov     x19, x0
    adrl    x20, r_mc
    ldr     x0, [x19, #VS_COLORMAP]
    str     x0, [x20, #MC_COLORMAP]
    adrl    x1, r_drawcolumn
    cbnz    x0, 1f
    adrl    x1, r_drawfuzzcolumn
    b       2f
1:  ldr     w2, [x19, #VS_FLAGS]
    and     w2, w2, #MF_COLOR
    cbz     w2, 2f
    lsr     w2, w2, #MF_TRANSSHIFT
    sub     w2, w2, #1
    adrl    x3, r_translationtables
    add     x3, x3, x2, lsl #8
    str     x3, [x20, #MC_TRANS]
    adrl    x1, r_drawtranslatedcolumn
2:  str     x1, [x20, #MC_COLFUNC]
    ldr     w0, [x19, #VS_XISCALE]
    cmp     w0, #0
    cneg    w0, w0, lt
    ldrw    w1, detailshift
    lsr     w0, w0, w1
    str     w0, [x20, #MC_ISCALE]
    ldr     w0, [x19, #VS_TEXMID]
    str     w0, [x20, #MC_TEXMID]
    ldr     w1, [x19, #VS_SCALE]
    str     w1, [x20, #MC_SCALE]
    smull   x2, w0, w1
    asr     x2, x2, #16
    ldrw    w3, r_centeryfrac
    sub     w3, w3, w2
    str     w3, [x20, #MC_TOPSCREEN]
    ldr     x21, [x19, #VS_PATCH]
    ldrsh   w22, [x21]                  // width
    ldr     w23, [x19, #VS_STARTFRAC]
    ldr     w24, [x19, #VS_XISCALE]
    ldr     w25, [x19, #VS_X1]
    ldr     w26, [x19, #VS_X2]
3:  cmp     w25, w26
    b.gt    9f
    asr     w0, w23, #16
    tbnz    w0, #31, 8f
    cmp     w0, w22
    b.ge    8f
    str     w25, [x20, #MC_X]
    add     x1, x21, #8
    ldr     w0, [x1, w0, uxtw #2]
    add     x0, x21, x0
    mov     x1, #-1
    bl      r_drawmaskedcol
    add     w23, w23, w24
    add     w25, w25, #1
    b       3b
8:  adrl    x0, .Lstr_badcolumn
    bl      I_Error
9:  fexit

// r_drawsprite(x0 vissprite): what hides it (§9.2), then draw
r_drawsprite:
    fenter
    mov     x19, x0
    ldr     w20, [x19, #VS_X1]
    ldr     w21, [x19, #VS_X2]
    adrl    x22, r_clipbot
    adrl    x23, r_cliptop
    mov     w0, #-2
    mov     w1, w20
1:  cmp     w1, w21
    b.gt    2f
    strh    w0, [x22, x1, lsl #1]
    strh    w0, [x23, x1, lsl #1]
    add     w1, w1, #1
    b       1b
2:  ldrw    x24, r_ds_p
    adrl    x25, r_drawsegs
3:  sub     x24, x24, #DRAWSEG_SIZE
    cmp     x24, x25
    b.lo    .Ldsp_fill
    ldr     w0, [x24, #DS_X1]
    cmp     w0, w21
    b.gt    3b
    ldr     w1, [x24, #DS_X2]
    cmp     w1, w20
    b.lt    3b
    ldr     w2, [x24, #DS_SIL]
    ldr     x3, [x24, #DS_MASKED]
    cbnz    w2, 4f
    cbz     x3, 3b
4:  cmp     w0, w20
    csel    w26, w20, w0, lt            // r1
    cmp     w1, w21
    csel    w27, w21, w1, gt            // r2
    ldr     w4, [x24, #DS_SCALE1]
    ldr     w5, [x24, #DS_SCALE2]
    cmp     w4, w5
    csel    w6, w5, w4, gt              // lowscale
    csel    w7, w4, w5, gt              // scale
    ldr     w8, [x19, #VS_SCALE]
    cmp     w7, w8
    b.lt    5f
    cmp     w6, w8
    b.ge    6f
    // on the front side of the wall piece?
    ldr     x9, [x24, #DS_CURLINE]
    ldr     x10, [x9, #SG_V1]
    ldr     x11, [x9, #SG_V2]
    ldr     w3, [x10, #VX_X]
    ldr     w4, [x10, #VX_Y]
    ldr     w5, [x11, #VX_X]
    sub     w5, w5, w3
    ldr     w6, [x11, #VX_Y]
    sub     w6, w6, w4
    ldr     w0, [x19, #VS_GX]
    ldr     w1, [x19, #VS_GY]
    bl      r_pointonline
    cbnz    w0, 6f
5:  // behind: only its wall with holes is drawn now
    ldr     x3, [x24, #DS_MASKED]
    cbz     x3, 3b
    mov     x0, x24
    mov     w1, w26
    mov     w2, w27
    bl      r_rendermaskedsegrange
    b       3b
6:  // it hides the object
    ldr     w2, [x24, #DS_SIL]
    ldr     w0, [x19, #VS_GZ]
    ldr     w1, [x24, #DS_BSIL]
    cmp     w0, w1
    b.lt    7f
    and     w2, w2, #~SIL_BOTTOM
7:  ldr     w0, [x19, #VS_GZT]
    ldr     w1, [x24, #DS_TSIL]
    cmp     w0, w1
    b.gt    8f
    and     w2, w2, #~SIL_TOP
8:  ldr     x9, [x24, #DS_SPRBOT]
    ldr     x10, [x24, #DS_SPRTOP]
    mov     w11, w26
10: cmp     w11, w27
    b.gt    3b
    tbz     w2, #0, 11f
    ldrsh   w12, [x22, x11, lsl #1]
    cmn     w12, #2
    b.ne    11f
    ldrh    w12, [x9, x11, lsl #1]
    strh    w12, [x22, x11, lsl #1]
11: tbz     w2, #1, 12f
    ldrsh   w12, [x23, x11, lsl #1]
    cmn     w12, #2
    b.ne    12f
    ldrh    w12, [x10, x11, lsl #1]
    strh    w12, [x23, x11, lsl #1]
12: add     w11, w11, #1
    b       10b
.Ldsp_fill:
    ldrw    w0, viewheight
    mov     w1, #-1
    mov     w2, w20
13: cmp     w2, w21
    b.gt    14f
    ldrsh   w3, [x22, x2, lsl #1]
    cmn     w3, #2
    b.ne    131f
    strh    w0, [x22, x2, lsl #1]
131:ldrsh   w3, [x23, x2, lsl #1]
    cmn     w3, #2
    b.ne    132f
    strh    w1, [x23, x2, lsl #1]
132:add     w2, w2, #1
    b       13b
14: adrl    x0, r_mc
    str     x22, [x0, #MC_FLOORCLIP]
    str     x23, [x0, #MC_CEILCLIP]
    mov     x0, x19
    bl      r_drawvissprite
    fexit

// r_rendermaskedsegrange(x0 drawseg, w1 x1, w2 x2): a wall with holes (§10)
r_rendermaskedsegrange:
    fenter
    mov     x19, x0
    mov     w20, w1
    mov     w21, w2
    ldr     x22, [x19, #DS_CURLINE]
    ldr     x23, [x22, #SG_FRONTSECTOR]
    ldr     x24, [x22, #SG_BACKSECTOR]
    ldr     x0, [x22, #SG_SIDEDEF]
    ldrsh   w0, [x0, #SD_MIDTEXTURE]
    ldrw    x1, texturetranslation
    ldr     w25, [x1, w0, sxtw #2]      // texture shown
    // light of the seg's own front sector (§4)
    ldrsh   w0, [x23, #SEC_LIGHTLEVEL]
    asr     w0, w0, #4
    ldrw    w1, r_extralight
    add     w0, w0, w1
    ldr     x2, [x22, #SG_V1]
    ldr     x3, [x22, #SG_V2]
    ldr     w4, [x2, #VX_Y]
    ldr     w5, [x3, #VX_Y]
    cmp     w4, w5
    b.ne    1f
    sub     w0, w0, #1
    b       2f
1:  ldr     w4, [x2, #VX_X]
    ldr     w5, [x3, #VX_X]
    cmp     w4, w5
    b.ne    2f
    add     w0, w0, #1
2:  cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #LIGHTLEVELS-1
    mov     w1, #LIGHTLEVELS-1
    csel    w0, w1, w0, gt
    adrl    x1, r_scalelight
    mov     w2, #MAXLIGHTSCALE*8
    umaddl  x26, w0, w2, x1             // walllights
    // scale at x1
    ldr     w27, [x19, #DS_SCALESTEP]
    ldr     w0, [x19, #DS_X1]
    sub     w0, w20, w0
    ldr     w28, [x19, #DS_SCALE1]
    madd    w28, w0, w27, w28           // spryscale
    adrl    x9, r_mc
    ldr     x0, [x19, #DS_SPRBOT]
    str     x0, [x9, #MC_FLOORCLIP]
    ldr     x0, [x19, #DS_SPRTOP]
    str     x0, [x9, #MC_CEILCLIP]
    adrl    x0, r_drawcolumn
    str     x0, [x9, #MC_COLFUNC]
    // top edge of the texture
    ldr     x0, [x22, #SG_LINEDEF]
    ldrsh   w0, [x0, #LN_FLAGS]
    tbz     w0, #4, 3f
    ldr     w1, [x23, #SEC_FLOORHEIGHT]
    ldr     w2, [x24, #SEC_FLOORHEIGHT]
    cmp     w1, w2
    csel    w1, w1, w2, gt
    ldrw    x2, textureheight
    ldr     w2, [x2, w25, sxtw #2]
    add     w1, w1, w2
    b       4f
3:  ldr     w1, [x23, #SEC_CEILINGHEIGHT]
    ldr     w2, [x24, #SEC_CEILINGHEIGHT]
    cmp     w1, w2
    csel    w1, w1, w2, lt
4:  ldrw    w2, r_viewz
    sub     w1, w1, w2
    ldr     x0, [x22, #SG_SIDEDEF]
    ldr     w2, [x0, #SD_ROWOFFSET]
    add     w1, w1, w2
    str     w1, [x9, #MC_TEXMID]
    ldrw    x0, r_fixedcolormap
    str     x0, [x9, #MC_COLORMAP]
    ldr     x22, [x19, #DS_MASKED]
    // columns
5:  cmp     w20, w21
    b.gt    9f
    ldrsh   w1, [x22, x20, lsl #1]
    mov     w0, #MAXSHORT
    cmp     w1, w0
    b.eq    8f
    adrl    x9, r_mc
    ldrw    x0, r_fixedcolormap
    cbnz    x0, 6f
    lsr     w0, w28, #12
    cmp     w0, #MAXLIGHTSCALE-1
    mov     w2, #MAXLIGHTSCALE-1
    csel    w0, w2, w0, hi
    ldr     x0, [x26, x0, lsl #3]
    str     x0, [x9, #MC_COLORMAP]
6:  str     w20, [x9, #MC_X]
    str     w28, [x9, #MC_SCALE]
    ldr     w0, [x9, #MC_TEXMID]
    smull   x0, w0, w28
    asr     x0, x0, #16
    ldrw    w2, r_centeryfrac
    sub     w2, w2, w0
    str     w2, [x9, #MC_TOPSCREEN]
    mov     w0, #-1
    udiv    w0, w0, w28
    str     w0, [x9, #MC_ISCALE]
    mov     w0, w25
    bl      r_getcolumn
    // put-together column: the first draws nothing, others stop at the end of the columns
    ldrw    x1, r_texcomp
    ldr     x1, [x1, w25, uxtw #3]
    cmp     x0, x1
    b.eq    7f
    mov     x2, #-1
    b.lo    61f
    ldrw    x3, r_texcompend
    ldr     x3, [x3, w25, uxtw #3]
    cmp     x0, x3
    csel    x2, x3, x2, lo
61: mov     x1, x2
    sub     x0, x0, #3
    bl      r_drawmaskedcol
7:  mov     w0, #MAXSHORT
    strh    w0, [x22, x20, lsl #1]
8:  add     w28, w28, w27
    add     w20, w20, #1
    b       5b
9:  fexit

// r_drawmasked: objects far to near, remaining walls with holes, the weapon (§13 steps 4-6)
r_drawmasked:
    fenter
    // sort by scale, stable (insertion sort into r_vsorted)
    adrl    x19, r_vsorted
    adrl    x20, r_vissprites
    ldrw    x21, r_vissprite_p
    mov     x22, #0                     // count
1:  cmp     x20, x21
    b.hs    4f
    ldr     w0, [x20, #VS_SCALE]
    mov     x1, x22
2:  cbz     x1, 3f
    sub     x2, x1, #1
    ldr     x3, [x19, x2, lsl #3]
    ldr     w4, [x3, #VS_SCALE]
    cmp     w4, w0
    b.le    3f
    str     x3, [x19, x1, lsl #3]
    mov     x1, x2
    b       2b
3:  str     x20, [x19, x1, lsl #3]
    add     x22, x22, #1
    add     x20, x20, #VISSPRITE_SIZE
    b       1b
4:  mov     x23, #0
5:  cmp     x23, x22
    b.hs    6f
    ldr     x0, [x19, x23, lsl #3]
    bl      r_drawsprite
    add     x23, x23, #1
    b       5b
6:  // remaining walls with holes, from the last stretch to the first
    ldrw    x24, r_ds_p
    adrl    x25, r_drawsegs
7:  sub     x24, x24, #DRAWSEG_SIZE
    cmp     x24, x25
    b.lo    8f
    ldr     x0, [x24, #DS_MASKED]
    cbz     x0, 7b
    mov     x0, x24
    ldr     w1, [x24, #DS_X1]
    ldr     w2, [x24, #DS_X2]
    bl      r_rendermaskedsegrange
    b       7b
8:  ldrw    w0, viewangleoffset
    cbnz    w0, 9f
    bl      r_drawplayersprites
9:  fexit

// r_drawplayersprites: weapon, then flash (§11)
r_drawplayersprites:
    fenter
    ldrw    x19, r_viewplayer
    ldr     x0, [x19, #PL_MO]
    ldr     x0, [x0, #MO_SUBSECTOR]
    ldr     x0, [x0, #SS_SECTOR]
    ldrsh   w0, [x0, #SEC_LIGHTLEVEL]
    asr     w0, w0, #4
    ldrw    w1, r_extralight
    add     w0, w0, w1
    cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #LIGHTLEVELS-1
    mov     w1, #LIGHTLEVELS-1
    csel    w0, w1, w0, gt
    adrl    x1, r_scalelight
    mov     w2, #MAXLIGHTSCALE*8
    umaddl  x0, w0, w2, x1
    strw    x0, r_spritelights
    adrl    x0, r_mc
    adrl    x1, r_screenheightarray
    str     x1, [x0, #MC_FLOORCLIP]
    adrl    x1, r_negonearray
    str     x1, [x0, #MC_CEILCLIP]
    add     x20, x19, #PL_PSPRITES
    mov     w21, #0
1:  ldr     x0, [x20, #PSP_STATE]
    cbz     x0, 2f
    mov     x0, x20
    bl      r_drawpsprite
2:  add     x20, x20, #PSP_SIZE
    add     w21, w21, #1
    cmp     w21, #NUMPSPRITES
    b.lo    1b
    fexit

// r_drawpsprite(x0 pspdef)
r_drawpsprite:
    fenter
    mov     x19, x0
    ldr     x20, [x19, #PSP_STATE]
    ldr     w0, [x20, #ST_SPRITE]
    ldr     w1, [x20, #ST_FRAME]
    bl      r_spriteframe
    ldr     w1, [x0, #FR_LUMP]
    ldrb    w27, [x0, #FR_FLIP]
    ldrw    w2, r_firstspritelump
    add     w0, w1, w2
    bl      W_CacheLumpNum
    mov     x28, x0                     // patch
    ldr     w0, [x19, #PSP_SX]
    mov     w1, #160*FRACUNIT
    sub     w26, w0, w1
    ldrsh   w0, [x28, #4]
    sub     w26, w26, w0, lsl #16       // tx
    ldrw    w25, r_pspritescale
    ldrw    w24, r_centerxfrac
    smull   x0, w26, w25
    asr     x0, x0, #16
    add     w0, w24, w0
    asr     w21, w0, #16                // x1
    ldrw    w2, viewwidth
    cmp     w21, w2
    b.gt    9f
    ldrsh   w0, [x28]
    add     w26, w26, w0, lsl #16
    smull   x0, w26, w25
    asr     x0, x0, #16
    add     w0, w24, w0
    asr     w0, w0, #16
    sub     w22, w0, #1                 // x2
    tbnz    w22, #31, 9f
    adrl    x23, r_avis
    str     wzr, [x23, #VS_FLAGS]
    // T = 100.5 units - y + top offset
    ldr     w0, [x19, #PSP_SY]
    ldrsh   w1, [x28, #6]
    sub     w0, w0, w1, lsl #16
    mov     w1, #FRACUNIT/2
    movk    w1, #100, lsl #16
    sub     w0, w1, w0
    str     w0, [x23, #VS_TEXMID]
    cmp     w21, #0
    csel    w0, wzr, w21, lt
    str     w0, [x23, #VS_X1]
    sub     w2, w2, #1
    cmp     w22, w2
    csel    w0, w2, w22, gt
    str     w0, [x23, #VS_X2]
    ldrw    w0, detailshift
    lsl     w0, w25, w0
    str     w0, [x23, #VS_SCALE]
    ldrw    w0, r_pspriteiscale
    mov     w1, #0
    cbz     w27, 1f
    neg     w0, w0
    ldrsh   w1, [x28]
    lsl     w1, w1, #16
    sub     w1, w1, #1
1:  str     w0, [x23, #VS_XISCALE]
    ldr     w2, [x23, #VS_X1]
    subs    w3, w2, w21
    b.le    2f
    madd    w1, w0, w3, w1
2:  str     w1, [x23, #VS_STARTFRAC]
    str     x28, [x23, #VS_PATCH]
    // light: shadow while invisible (blinking at the end), fixed, full bright, or j = 47
    ldrw    x0, r_viewplayer
    ldr     w0, [x0, #PL_POWERS+pw_invisibility*4]
    mov     x1, #0
    cmp     w0, #4*32
    b.gt    3f
    tbnz    w0, #3, 3f
    ldrw    x1, r_fixedcolormap
    cbnz    x1, 3f
    ldr     w2, [x20, #ST_FRAME]
    adrl    x1, colormaps
    ldr     x1, [x1]
    tst     w2, #FF_FULLBRIGHT
    b.ne    3f
    ldrw    x1, r_spritelights
    ldr     x1, [x1, #(MAXLIGHTSCALE-1)*8]
3:  str     x1, [x23, #VS_COLORMAP]
    mov     x0, x23
    bl      r_drawvissprite
9:  fexit

    .section .rodata
.Lstr_badframe2:    .asciz "R_ProjectSprite: invalid sprite %i frame %i"
.Lstr_badcolumn:    .asciz "R_DrawSpriteRange: bad texturecolumn"
    .bss
    .balign 16
r_avis:             .space VISSPRITE_SIZE
    .text
