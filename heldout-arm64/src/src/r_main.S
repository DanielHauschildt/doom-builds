// r_main.S - the 3D picture (chapter 09) and the picture data of chapter 03 §4.
// One assembly unit; the parts live in include files so that only the interface symbols are global:
//   r_main.S    view size (§2), angle/column tables (§3.1), light tables (§4), frame setup (§3),
//               view border (§14.1), R_RenderPlayerView (§13 steps 2-6)
//   r_data.inc  textures (03 §4.2, §4.3), flats (§4.4), sprites (§4.5), colormaps (§4.6), player colors (§4.7)
//   r_bsp.inc   way through the level, visible boxes, wall piece columns, closed columns (§5.1, §15)
//   r_segs.inc  stretches: scale, edges, rows, wall textures (§5.2-§5.5), sprite clip info (§9.1)
//   r_plane.inc surfaces, floors/ceilings, sky (§6)
//   r_things.inc objects, clipping, masked walls, weapon (§8-§12)
//   r_draw.inc  column and span drawers, shadows (§5.5, §6.2, §8.3, §12)
.include "doom.inc"

// ------------------------------------------------------------------ constants
.equ MAXDRAWSEGS, 256
.equ MAXVISSPRITES, 128
.equ MAXVISPLANES, 128
.equ MAXOPENINGS, SCREENWIDTH*64
.equ OPENINGS_CAP, MAXDRAWSEGS*SCREENWIDTH*3 + 1024
.equ SOLIDSEGS_CAP, 1024
.equ LIGHTLEVELS, 16
.equ MAXLIGHTSCALE, 48
.equ MAXLIGHTZ, 128
.equ SIL_BOTTOM, 1
.equ SIL_TOP, 2
.equ MAXSHORT, 32767

// drawseg (stretch)
.equ DS_CURLINE, 0       // x seg
.equ DS_X1, 8
.equ DS_X2, 12
.equ DS_SCALE1, 16
.equ DS_SCALE2, 20
.equ DS_SCALESTEP, 24
.equ DS_SIL, 28
.equ DS_BSIL, 32
.equ DS_TSIL, 36
.equ DS_SPRTOP, 40       // x pointer to shorts (indexed by column)
.equ DS_SPRBOT, 48       // x
.equ DS_MASKED, 56       // x pointer to shorts or 0
.equ DRAWSEG_SIZE, 64

// visplane (surface)
.equ VP_HEIGHT, 0
.equ VP_PIC, 4
.equ VP_LIGHT, 8
.equ VP_MINX, 12
.equ VP_MAXX, 16
.equ VP_TOP, 24          // top[-1] at VP_TOP, top[x] at VP_TOP+1+x (322 bytes)
.equ VP_BOT, 360         // bottom[-1] at VP_BOT (top[] fill is 336 bytes)
.equ VISPLANE_SIZE, 704

// vissprite
.equ VS_X1, 0
.equ VS_X2, 4
.equ VS_GX, 8
.equ VS_GY, 12
.equ VS_GZ, 16
.equ VS_GZT, 20
.equ VS_STARTFRAC, 24
.equ VS_SCALE, 28
.equ VS_XISCALE, 32
.equ VS_TEXMID, 36
.equ VS_PATCH, 40        // x lump data
.equ VS_COLORMAP, 48     // x (0 = shadow)
.equ VS_FLAGS, 56
.equ VISSPRITE_SIZE, 64

// wall state block r_ws (accessed through a base register)
.equ WS_RWX, 0
.equ WS_STOPX, 4
.equ WS_TOPFRAC, 8
.equ WS_TOPSTEP, 12
.equ WS_BOTFRAC, 16
.equ WS_BOTSTEP, 20
.equ WS_SCALE, 24
.equ WS_SCALESTEP, 28
.equ WS_PIXHIGH, 32
.equ WS_PIXHIGHSTEP, 36
.equ WS_PIXLOW, 40
.equ WS_PIXLOWSTEP, 44
.equ WS_MIDTEX, 48
.equ WS_TOPTEX, 52
.equ WS_BOTTEX, 56
.equ WS_MASKEDF, 60
.equ WS_MARKFLOOR, 64
.equ WS_MARKCEIL, 68
.equ WS_SEGTEXTURED, 72
.equ WS_MIDMID, 76
.equ WS_TOPMID, 80
.equ WS_BOTMID, 84
.equ WS_CENTERANGLE, 88
.equ WS_OFFSET, 92
.equ WS_DISTANCE, 96
.equ WS_NORMALANGLE, 100
.equ WS_ANGLE1, 104
.equ WS_WALLLIGHTS, 112  // x pointer to 48 colormap pointers
.equ WS_MASKEDCOL, 120   // x
.equ WS_WORLDTOP, 128
.equ WS_WORLDBOT, 132
.equ WS_WORLDHIGH, 136
.equ WS_WORLDLOW, 140
.equ WS_TEXCOL, 144
.equ WS_ISCALE, 148
.equ WS_FRONTSEC, 152    // x
.equ WS_BACKSEC, 160     // x
.equ WS_CURLINE, 168     // x
.equ WS_FLOORPLANE, 176  // x
.equ WS_CEILPLANE, 184   // x
.equ WS_COLORMAP, 192    // x
.equ WS_SIZE, 208

// masked column state block r_mc
.equ MC_X, 0             // dc_x
.equ MC_TOPSCREEN, 4     // sprtopscreen
.equ MC_SCALE, 8         // spryscale
.equ MC_TEXMID, 12       // dc_texturemid (base)
.equ MC_ISCALE, 16
.equ MC_FLOORCLIP, 24    // x shorts
.equ MC_CEILCLIP, 32     // x shorts
.equ MC_COLFUNC, 40      // x
.equ MC_COLORMAP, 48     // x
.equ MC_TRANS, 56        // x translation table
.equ MC_SIZE, 64

// ================================================================== R_Init
func R_Init
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      r_initdata                  // textures, flats, sprite lumps, colormaps
    adrl    x0, screenblocks
    ldr     w0, [x0]
    adrl    x1, detailLevel
    ldr     w1, [x1]
    bl      R_SetViewSize
    bl      r_initlighttables           // floors and ceilings (§4)
    // sky (§6.3)
    adrl    x0, .Lstr_fsky1
    bl      R_FlatNumForName
    strw    w0, skyflatnum
    bl      r_inittranslationtables     // §12.2
    bl      r_initsprites               // 03 §4.5
    bl      R_ExecuteSetViewSize
    ldp     x29, x30, [sp], #16
    ret

// R_SetViewSize(w0 blocks, w1 detail): takes effect at the next picture (§2)
func R_SetViewSize
    adrl    x2, r_setblocks
    str     w0, [x2]
    adrl    x2, r_setdetail
    str     w1, [x2]
    mov     w0, #1
    strw    w0, setsizeneeded
    ret

// ------------------------------------------------------------------ §2, §3.1, §4: tables for a view size
func R_ExecuteSetViewSize
    fenter
    strw    wzr, setsizeneeded
    ldrw    w0, r_setblocks
    cmp     w0, #11
    b.ne    1f
    mov     w1, #SCREENWIDTH
    mov     w2, #SCREENHEIGHT
    b       2f
1:  lsl     w1, w0, #5                  // V = 32 * size
    mov     w3, #168
    mul     w2, w0, w3
    mov     w3, #10
    udiv    w2, w2, w3
    and     w2, w2, #~7                 // H = 16.8 * size, down to a multiple of 8
2:  strw    w1, scaledviewwidth
    strw    w2, viewheight
    ldrw    w3, r_setdetail
    strw    w3, detailshift
    lsr     w4, w1, w3                  // W
    strw    w4, viewwidth
    lsr     w5, w2, #1
    strw    w5, r_centery
    lsl     w6, w5, #16
    strw    w6, r_centeryfrac
    lsr     w5, w4, #1
    strw    w5, r_centerx
    lsl     w6, w5, #16
    strw    w6, r_centerxfrac
    strw    w6, r_projection
    // R_InitBuffer: left column and top row of the view
    mov     w5, #SCREENWIDTH
    sub     w5, w5, w1
    lsr     w5, w5, #1
    strw    w5, viewwindowx
    mov     w6, #0
    cmp     w1, #SCREENWIDTH
    b.eq    3f
    mov     w6, #168
    sub     w6, w6, w2
    lsr     w6, w6, #1
3:  strw    w6, viewwindowy
    adrl    x7, r_columnofs
    mov     w8, #0
4:  add     w9, w5, w8
    str     w9, [x7, x8, lsl #2]
    add     w8, w8, #1
    cmp     w8, #SCREENWIDTH
    b.lo    4b
    adrl    x7, screens
    ldr     x7, [x7]
    adrl    x10, r_ylookup
    mov     w8, #0
    mov     w11, #SCREENWIDTH
5:  add     w9, w8, w6
    umaddl  x12, w9, w11, x7
    str     x12, [x10, x8, lsl #3]
    add     w8, w8, #1
    cmp     w8, #SCREENHEIGHT
    b.lo    5b

    bl      r_inittexturemapping

    // weapon scales (§11)
    ldrw    w19, viewwidth
    lsl     w0, w19, #16
    mov     w1, #SCREENWIDTH
    udiv    w0, w0, w1
    strw    w0, r_pspritescale
    mov     w0, #SCREENWIDTH*65536
    udiv    w0, w0, w19
    strw    w0, r_pspriteiscale
    // screenheightarray
    ldrw    w20, viewheight
    adrl    x0, r_screenheightarray
    adrl    x2, r_negonearray
    mov     w3, #-1
    mov     w1, #0
6:  strh    w20, [x0, x1, lsl #1]
    strh    w3, [x2, x1, lsl #1]
    add     w1, w1, #1
    cmp     w1, #SCREENWIDTH
    b.lo    6b
    // yslope[y] = ((V/2)<<16) / |((y - H/2)<<16) + 0x8000|  (§6.2)
    ldrw    w0, viewwidth
    ldrw    w1, detailshift
    lsl     w0, w0, w1
    lsr     w0, w0, #1
    lsl     w21, w0, #16
    mov     w22, #0
7:  cmp     w22, w20
    b.ge    8f
    sub     w1, w22, w20, lsr #1
    lsl     w1, w1, #16
    add     w1, w1, #0x8000
    cmp     w1, #0
    cneg    w1, w1, lt
    mov     w0, w21
    bl      FixedDiv
    adrl    x1, r_yslope
    str     w0, [x1, x22, lsl #2]
    add     w22, w22, #1
    b       7b
    // distscale[x] = 1 / |cos A(x)|
8:  mov     w22, #0
9:  cmp     w22, w19
    b.ge    10f
    adrl    x1, r_xtoviewangle
    ldr     w1, [x1, x22, lsl #2]
    lsr     w1, w1, #ANGLETOFINESHIFT
    adrl    x2, finesine+2048*4
    ldr     w1, [x2, x1, lsl #2]
    cmp     w1, #0
    cneg    w1, w1, lt
    mov     w0, #FRACUNIT
    bl      FixedDiv
    adrl    x1, r_distscale
    str     w0, [x1, x22, lsl #2]
    add     w22, w22, #1
    b       9b
    // scalelight[i][j] = colormaps + clamp(4*(15-i) - (j*320/V)/2) * 256   (§4 walls and objects)
10: adrl    x0, colormaps
    ldr     x23, [x0]
    ldrw    w24, scaledviewwidth
    adrl    x25, r_scalelight
    mov     w20, #0                     // i
11: mov     w21, #15
    sub     w21, w21, w20
    lsl     w21, w21, #2                // startmap
    mov     w22, #0                     // j
12: mov     w0, #SCREENWIDTH
    mul     w0, w22, w0
    sdiv    w0, w0, w24
    lsr     w0, w0, #1
    sub     w0, w21, w0
    cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #31
    mov     w1, #31
    csel    w0, w1, w0, gt
    add     x0, x23, x0, lsl #8
    mov     w1, #MAXLIGHTSCALE
    madd    w1, w20, w1, w22
    str     x0, [x25, x1, lsl #3]
    add     w22, w22, #1
    cmp     w22, #MAXLIGHTSCALE
    b.lo    12b
    add     w20, w20, #1
    cmp     w20, #LIGHTLEVELS
    b.lo    11b

    bl      R_FillBackScreen
    fexit

// §3.1 angle -> column and column -> angle
r_inittexturemapping:
    fenter
    ldrw    w0, r_centerxfrac
    adrl    x19, finetangent
    ldr     w1, [x19, #3072*4]
    bl      FixedDiv
    mov     w20, w0                     // focal length f
    ldrw    w21, viewwidth
    ldrw    w22, r_centerxfrac
    adrl    x23, r_viewangletox
    mov     w24, #0
1:  ldr     w0, [x19, x24, lsl #2]
    mov     w1, #0x20000
    cmp     w0, w1
    b.le    2f
    mov     w2, #-1
    b       4f
2:  neg     w1, w1
    cmp     w0, w1
    b.ge    3f
    add     w2, w21, #1
    b       4f
3:  smull   x2, w0, w20
    asr     x2, x2, #16
    sub     w2, w22, w2
    mov     w3, #0xffff
    add     w2, w2, w3
    asr     w2, w2, #16
    mov     w3, #-1
    cmp     w2, w3
    csel    w2, w3, w2, lt
    add     w3, w21, #1
    cmp     w2, w3
    csel    w2, w3, w2, gt
4:  str     w2, [x23, x24, lsl #2]
    add     w24, w24, #1
    cmp     w24, #FINEANGLES/2
    b.lo    1b
    // xtoviewangle[x] = (smallest i with viewangletox[i] <= x) << 19 - 90 deg
    adrl    x25, r_xtoviewangle
    mov     w24, #0                     // x
5:  mov     w26, #0
6:  ldr     w0, [x23, x26, lsl #2]
    cmp     w0, w24
    b.le    7f
    add     w26, w26, #1
    b       6b
7:  lsl     w0, w26, #ANGLETOFINESHIFT
    mov     w1, #ANG90
    sub     w0, w0, w1
    str     w0, [x25, x24, lsl #2]
    add     w24, w24, #1
    cmp     w24, w21
    b.le    5b
    // limit to 0..W
    mov     w24, #0
8:  ldr     w0, [x23, x24, lsl #2]
    cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, w21
    csel    w0, w21, w0, gt
    str     w0, [x23, x24, lsl #2]
    add     w24, w24, #1
    cmp     w24, #FINEANGLES/2
    b.lo    8b
    ldr     w0, [x25]
    strw    w0, r_clipangle             // edge angle E
    fexit

// §4 floors and ceilings: zlight[i][j] = clamp(4*(15-i) - 80/(j+1))
r_initlighttables:
    fenter
    adrl    x0, colormaps
    ldr     x23, [x0]
    adrl    x25, r_zlight
    mov     w20, #0
1:  mov     w21, #15
    sub     w21, w21, w20
    lsl     w21, w21, #2
    mov     w22, #0
2:  add     w1, w22, #1
    lsl     w1, w1, #20
    mov     w0, #(SCREENWIDTH/2)*FRACUNIT
    bl      FixedDiv
    asr     w0, w0, #12
    asr     w0, w0, #1
    sub     w0, w21, w0
    cmp     w0, #0
    csel    w0, wzr, w0, lt
    cmp     w0, #31
    mov     w1, #31
    csel    w0, w1, w0, gt
    add     x0, x23, x0, lsl #8
    mov     w1, #MAXLIGHTZ
    madd    w1, w20, w1, w22
    str     x0, [x25, x1, lsl #3]
    add     w22, w22, #1
    cmp     w22, #MAXLIGHTZ
    b.lo    2b
    add     w20, w20, #1
    cmp     w20, #LIGHTLEVELS
    b.lo    1b
    fexit

// ------------------------------------------------------------------ R_PointToAngle(w0 x, w1 y): angle from the eye
func R_PointToAngle
    mov     w2, w0
    mov     w3, w1
    ldrw    w0, r_viewx
    ldrw    w1, r_viewy
    b       R_PointToAngle2

// distance for drawing walls (chapter 02 §7) from the eye to (w0, w1)
r_pointtodist:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldrw    w2, r_viewx
    sub     w0, w0, w2
    cmp     w0, #0
    cneg    w0, w0, lt                  // dx
    ldrw    w2, r_viewy
    sub     w1, w1, w2
    cmp     w1, #0
    cneg    w1, w1, lt                  // dy
    orr     w2, w0, w1
    cbz     w2, 9f
    cmp     w1, w0
    b.le    1f
    mov     w2, w0
    mov     w0, w1
    mov     w1, w2
1:  mov     w19, w0                     // larger
    mov     w2, w0
    mov     w0, w1
    mov     w1, w2
    bl      FixedDiv                    // smaller / larger
    asr     w0, w0, #5
    adrl    x1, tantoangle
    ldr     w0, [x1, w0, sxtw #2]
    mov     w1, #ANG90
    add     w0, w0, w1
    lsr     w0, w0, #ANGLETOFINESHIFT
    adrl    x1, finesine
    ldr     w1, [x1, x0, lsl #2]
    mov     w0, w19
    bl      FixedDiv
9:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ================================================================== R_RenderPlayerView (§3, §13)
func R_RenderPlayerView
    fenter
    mov     x19, x0
    strw    x19, r_viewplayer
    ldr     x20, [x19, #PL_MO]
    ldr     w0, [x20, #MO_X]
    strw    w0, r_viewx
    ldr     w0, [x20, #MO_Y]
    strw    w0, r_viewy
    ldr     w0, [x20, #MO_ANGLE]
    ldrw    w1, viewangleoffset
    add     w0, w0, w1
    strw    w0, r_viewangle
    lsr     w1, w0, #ANGLETOFINESHIFT
    adrl    x2, finesine
    ldr     w3, [x2, x1, lsl #2]
    strw    w3, r_viewsin
    add     x2, x2, #2048*4
    ldr     w3, [x2, x1, lsl #2]
    strw    w3, r_viewcos
    ldr     w0, [x19, #PL_EXTRALIGHT]
    strw    w0, r_extralight
    ldr     w0, [x19, #PL_VIEWZ]
    strw    w0, r_viewz
    // fixed light table (§4)
    ldr     w0, [x19, #PL_FIXEDCOLORMAP]
    mov     x1, #0
    cbz     w0, 2f
    adrl    x1, colormaps
    ldr     x1, [x1]
    add     x1, x1, x0, lsl #8
    adrl    x2, r_scalelightfixed
    mov     w3, #0
1:  str     x1, [x2, x3, lsl #3]
    add     w3, w3, #1
    cmp     w3, #MAXLIGHTSCALE
    b.lo    1b
2:  strw    x1, r_fixedcolormap
    ldrw    w0, validcount
    add     w0, w0, #1
    strw    w0, validcount

    // R_ClearClipSegs
    adrl    x0, r_solidsegs
    mov     w1, #-0x7fffffff
    mov     w2, #-1
    stp     w1, w2, [x0]
    ldrw    w1, viewwidth
    mov     w2, #0x7fffffff
    stp     w1, w2, [x0, #8]
    add     x0, x0, #16
    strw    x0, r_newend
    // R_ClearDrawSegs
    adrl    x0, r_drawsegs
    strw    x0, r_ds_p
    // R_ClearPlanes
    bl      r_clearplanes
    // R_ClearSprites
    adrl    x0, r_vissprites
    strw    x0, r_vissprite_p

    // walls (§5)
    adrl    x0, numnodes
    ldr     w0, [x0]
    sub     w0, w0, #1
    bl      r_renderbspnode
    // §15 remembered columns
    ldrw    x0, r_lastopening
    adrl    x1, r_openings
    sub     x0, x0, x1
    asr     x0, x0, #1
    cmp     x0, #MAXOPENINGS
    b.le    3f
    adrl    x0, .Lstr_openings
    bl      I_Error
3:  bl      r_drawplanes                // surfaces (§6)
    bl      r_drawmasked                // objects, masked walls, weapon (§9-§11)
    fexit

// ================================================================== view border (§14.1)
func R_FillBackScreen
    fenter
    ldrw    w0, scaledviewwidth
    cmp     w0, #SCREENWIDTH
    b.eq    9f
    adrl    x0, .Lstr_floor7
    adrl    x1, gamemode
    ldr     w1, [x1]
    cmp     w1, #GM_COMMERCIAL
    b.ne    1f
    adrl    x0, .Lstr_grnrock
1:  bl      W_CacheLumpName
    mov     x19, x0                     // flat
    adrl    x1, screens
    ldr     x20, [x1, #8]               // screens[1]
    mov     w21, #0                     // y
2:  and     w2, w21, #63
    add     x2, x19, x2, lsl #6
    mov     w3, #0
3:  ldp     x4, x5, [x2]
    stp     x4, x5, [x20]
    ldp     x4, x5, [x2, #16]
    stp     x4, x5, [x20, #16]
    ldp     x4, x5, [x2, #32]
    stp     x4, x5, [x20, #32]
    ldp     x4, x5, [x2, #48]
    stp     x4, x5, [x20, #48]
    add     x20, x20, #64
    add     w3, w3, #1
    cmp     w3, #SCREENWIDTH/64
    b.lo    3b
    add     w21, w21, #1
    cmp     w21, #SCREENHEIGHT-SBARHEIGHT
    b.lo    2b
    ldrw    w22, viewwindowx
    ldrw    w23, viewwindowy
    ldrw    w24, scaledviewwidth
    ldrw    w25, viewheight
    // top
    adrl    x0, .Lstr_brdr_t
    bl      W_CacheLumpName
    mov     x26, x0
    mov     w27, #0
4:  cmp     w27, w24
    b.ge    5f
    add     w0, w22, w27
    sub     w1, w23, #8
    mov     w2, #1
    mov     x3, x26
    bl      V_DrawPatch
    add     w27, w27, #8
    b       4b
5:  adrl    x0, .Lstr_brdr_b
    bl      W_CacheLumpName
    mov     x26, x0
    mov     w27, #0
6:  cmp     w27, w24
    b.ge    7f
    add     w0, w22, w27
    add     w1, w23, w25
    mov     w2, #1
    mov     x3, x26
    bl      V_DrawPatch
    add     w27, w27, #8
    b       6b
7:  adrl    x0, .Lstr_brdr_l
    bl      W_CacheLumpName
    mov     x26, x0
    mov     w27, #0
8:  cmp     w27, w25
    b.ge    10f
    sub     w0, w22, #8
    add     w1, w23, w27
    mov     w2, #1
    mov     x3, x26
    bl      V_DrawPatch
    add     w27, w27, #8
    b       8b
10: adrl    x0, .Lstr_brdr_r
    bl      W_CacheLumpName
    mov     x26, x0
    mov     w27, #0
11: cmp     w27, w25
    b.ge    12f
    add     w0, w22, w24
    add     w1, w23, w27
    mov     w2, #1
    mov     x3, x26
    bl      V_DrawPatch
    add     w27, w27, #8
    b       11b
12: adrl    x0, .Lstr_brdr_tl
    bl      W_CacheLumpName
    mov     x3, x0
    sub     w0, w22, #8
    sub     w1, w23, #8
    mov     w2, #1
    bl      V_DrawPatch
    adrl    x0, .Lstr_brdr_tr
    bl      W_CacheLumpName
    mov     x3, x0
    add     w0, w22, w24
    sub     w1, w23, #8
    mov     w2, #1
    bl      V_DrawPatch
    adrl    x0, .Lstr_brdr_bl
    bl      W_CacheLumpName
    mov     x3, x0
    sub     w0, w22, #8
    add     w1, w23, w25
    mov     w2, #1
    bl      V_DrawPatch
    adrl    x0, .Lstr_brdr_br
    bl      W_CacheLumpName
    mov     x3, x0
    add     w0, w22, w24
    add     w1, w23, w25
    mov     w2, #1
    bl      V_DrawPatch
9:  fexit

// R_VideoErase(w0 ofs, w1 count): copy from the border screen (screens[1]) to screens[0]
func R_VideoErase
    uxtw    x6, w1
    adrl    x2, screens
    ldr     x3, [x2]
    ldr     x4, [x2, #8]
    uxtw    x5, w0
    add     x0, x3, x5
    add     x1, x4, x5
    mov     x2, x6
    b       memcpy

func R_DrawViewBorder
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    ldrw    w0, scaledviewwidth
    cmp     w0, #SCREENWIDTH
    b.eq    9f
    mov     w1, #SCREENWIDTH
    sub     w20, w1, w0
    lsr     w20, w20, #1                // side
    ldrw    w21, viewheight
    mov     w1, #SCREENHEIGHT-SBARHEIGHT
    sub     w19, w1, w21
    lsr     w19, w19, #1                // top
    // top rows and one line of the left side
    mov     w1, #SCREENWIDTH
    madd    w1, w19, w1, w20
    mov     w0, #0
    bl      R_VideoErase
    // one line of the right side and the bottom
    add     w0, w21, w19
    mov     w1, #SCREENWIDTH
    mul     w0, w0, w1
    sub     w0, w0, w20
    madd    w1, w19, w1, w20
    bl      R_VideoErase
    // the sides, using wraparound
    mov     w1, #SCREENWIDTH
    mul     w22, w19, w1
    add     w22, w22, w1
    sub     w22, w22, w20
    lsl     w20, w20, #1
    mov     w19, #1
1:  cmp     w19, w21
    b.ge    9f
    mov     w0, w22
    mov     w1, w20
    bl      R_VideoErase
    add     w22, w22, #SCREENWIDTH
    add     w19, w19, #1
    b       1b
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ================================================================== parts
.include "r_data.inc"
.include "r_bsp.inc"
.include "r_segs.inc"
.include "r_plane.inc"
.include "r_things.inc"
.include "r_draw.inc"

// ================================================================== strings
    .section .rodata
.Lstr_fsky1:    .asciz "F_SKY1"
.Lstr_floor7:   .asciz "FLOOR7_2"
.Lstr_grnrock:  .asciz "GRNROCK"
.Lstr_brdr_t:   .asciz "BRDR_T"
.Lstr_brdr_b:   .asciz "BRDR_B"
.Lstr_brdr_l:   .asciz "BRDR_L"
.Lstr_brdr_r:   .asciz "BRDR_R"
.Lstr_brdr_tl:  .asciz "BRDR_TL"
.Lstr_brdr_tr:  .asciz "BRDR_TR"
.Lstr_brdr_bl:  .asciz "BRDR_BL"
.Lstr_brdr_br:  .asciz "BRDR_BR"
.Lstr_openings: .asciz "R_DrawPlanes: opening overflow"

// ================================================================== exported globals
    .data
    .balign 8
    .global numtextures, textureheight, texturetranslation, flattranslation, firstflat, numflats
    .global skytexture, skyflatnum, viewwidth, viewheight, scaledviewwidth, viewwindowx, viewwindowy
    .global detailshift, colormaps, viewangleoffset, setsizeneeded
textureheight:      .quad 0
texturetranslation: .quad 0
flattranslation:    .quad 0
colormaps:          .quad 0
numtextures:        .word 0
firstflat:          .word 0
numflats:           .word 0
skytexture:         .word 0
skyflatnum:         .word 0
viewwidth:          .word 0
viewheight:         .word 0
scaledviewwidth:    .word 0
viewwindowx:        .word 0
viewwindowy:        .word 0
detailshift:        .word 0
viewangleoffset:    .word 0
setsizeneeded:      .word 0
r_setblocks:        .word 9
r_setdetail:        .word 0
r_fuzzpos:          .word 0         // shadow pattern step, never reset (§12.1)

// ================================================================== private state
    .bss
    .balign 16
r_ws:               .space WS_SIZE
r_mc:               .space MC_SIZE
r_viewplayer:       .quad 0
r_fixedcolormap:    .quad 0
r_newend:           .quad 0
r_ds_p:             .quad 0
r_lastvisplane:     .quad 0
r_lastopening:      .quad 0
r_vissprite_p:      .quad 0
r_spritelights:     .quad 0
r_planezlight:      .quad 0
r_ds_source:        .quad 0
r_viewx:            .word 0
r_viewy:            .word 0
r_viewz:            .word 0
r_viewangle:        .word 0
r_viewsin:          .word 0
r_viewcos:          .word 0
r_extralight:       .word 0
r_centerx:          .word 0
r_centery:          .word 0
r_centerxfrac:      .word 0
r_centeryfrac:      .word 0
r_projection:       .word 0
r_pspritescale:     .word 0
r_pspriteiscale:    .word 0
r_clipangle:        .word 0
r_basexscale:       .word 0
r_baseyscale:       .word 0
r_planeheight:      .word 0
    .balign 16
r_viewangletox:     .space 4*FINEANGLES/2
r_xtoviewangle:     .space 4*(SCREENWIDTH+1)
r_columnofs:        .space 4*SCREENWIDTH
r_ylookup:          .space 8*SCREENHEIGHT
r_yslope:           .space 4*SCREENHEIGHT
r_distscale:        .space 4*SCREENWIDTH
r_scalelight:       .space 8*LIGHTLEVELS*MAXLIGHTSCALE
r_scalelightfixed:  .space 8*MAXLIGHTSCALE
r_zlight:           .space 8*LIGHTLEVELS*MAXLIGHTZ
r_negonearray:      .space 2*SCREENWIDTH
r_screenheightarray: .space 2*SCREENWIDTH
r_ceilingclip:      .space 2*SCREENWIDTH
r_floorclip:        .space 2*SCREENWIDTH
r_clipbot:          .space 2*SCREENWIDTH
r_cliptop:          .space 2*SCREENWIDTH
r_spanstart:        .space 4*SCREENHEIGHT
r_solidsegs:        .space 8*SOLIDSEGS_CAP
r_solidsegs_cap_end:
r_drawsegs:         .space DRAWSEG_SIZE*MAXDRAWSEGS
r_drawsegs_end:
r_visplanes:        .space VISPLANE_SIZE*MAXVISPLANES
r_visplanes_end:
r_vissprites:       .space VISSPRITE_SIZE*MAXVISSPRITES
r_vissprites_end:
r_vsorted:          .space 8*MAXVISSPRITES
r_translationtables: .space 256*3
    .balign 16
r_openings:         .space 2*OPENINGS_CAP
