# r_segs.s - wall stretches and walls with holes (spec 09 §5.2-5.5, §9.1, §10)
.include "defs.inc"

.equ SANG180, -0x80000000
.equ MAXDRAWSEGS, 256
.equ DS_CURLINE, 0
.equ DS_X1, 8
.equ DS_X2, 12
.equ DS_SCALE1, 16
.equ DS_SCALE2, 20
.equ DS_SCALESTEP, 24
.equ DS_SILHOUETTE, 28
.equ DS_BSILHEIGHT, 32
.equ DS_TSILHEIGHT, 36
.equ DS_SPRTOPCLIP, 40
.equ DS_SPRBOTTOMCLIP, 48
.equ DS_MASKEDTEXTURECOL, 56
.equ SIZEOF_DRAWSEG, 64
.equ SIL_BOTTOM, 1
.equ SIL_TOP, 2
.equ VP_TOP, 24
.equ VP_BOTTOM, 346
.equ TX_COMPOSITE, 40
.equ TX_COMPSIZE, 48

# GLW reg, sym : load word global
.macro GLW r, sym
    la \r, \sym
    lw \r, 0(\r)
.endm
.macro GLD r, sym
    la \r, \sym
    ld \r, 0(\r)
.endm
.macro GSW r, sym, tmp
    la \tmp, \sym
    sw \r, 0(\tmp)
.endm
.macro GSD r, sym, tmp
    la \tmp, \sym
    sd \r, 0(\tmp)
.endm

.section .text

# R_StoreWallRange(start, stop)
.globl R_StoreWallRange
R_StoreWallRange:
    FENTER 12
    GLD s0, ds_p
    la t0, drawsegs + MAXDRAWSEGS*SIZEOF_DRAWSEG
    beq s0, t0, 99f
    mv s6, a0
    mv s7, a1
    GLD s1, curline
    ld s2, SG_SIDEDEF(s1)
    ld s3, SG_LINEDEF(s1)
    GLD s4, frontsector
    GLD s5, backsector
    GLW s9, viewz
    lh t0, LN_FLAGS(s3)
    ori t0, t0, ML_MAPPED
    sh t0, LN_FLAGS(s3)
    lw t0, SG_ANGLE(s1)
    li t1, ANG90
    addw s10, t0, t1            # rw_normalangle
    GSW s10, rw_normalangle, t2
    GLW s11, rw_angle1
    subw t0, s10, s11
    sraiw t2, t0, 31
    xor t0, t0, t2
    subw t0, t0, t2             # abs
    bleu t0, t1, 1f
    mv t0, t1
1:  subw t0, t1, t0             # distangle
    srliw t0, t0, 19
    slli t0, t0, 2
    la t1, finesine
    add t0, t0, t1
    lw s10, 0(t0)               # sineval (temporarily)
    ld t0, SG_V1(s1)
    lw a0, VX_X(t0)
    lw a1, VX_Y(t0)
    call R_PointToDist
    mv s8, a0                   # hyp
    FIXMUL t0, s8, s10
    GSW t0, rw_distance, t1
    GLW s10, rw_normalangle
    sd s1, DS_CURLINE(s0)
    sw s6, DS_X1(s0)
    sw s7, DS_X2(s0)
    GSW s6, rw_x, t0
    addiw t0, s7, 1
    GSW t0, rw_stopx, t1
    la t0, xtoviewangle
    slli t1, s6, 2
    add t0, t0, t1
    lw a0, 0(t0)
    GLW t1, viewangle
    addw a0, a0, t1
    call R_ScaleFromGlobalAngle
    sw a0, DS_SCALE1(s0)
    GSW a0, rw_scale, t0
    ble s7, s6, 2f
    la t0, xtoviewangle
    slli t1, s7, 2
    add t0, t0, t1
    lw a0, 0(t0)
    GLW t1, viewangle
    addw a0, a0, t1
    call R_ScaleFromGlobalAngle
    sw a0, DS_SCALE2(s0)
    lw t0, DS_SCALE1(s0)
    subw t0, a0, t0
    subw t1, s7, s6
    divw t0, t0, t1
    sw t0, DS_SCALESTEP(s0)
    GSW t0, rw_scalestep, t1
    j 3f
2:  lw t0, DS_SCALE1(s0)
    sw t0, DS_SCALE2(s0)
3:  lw t0, SEC_CEILINGHEIGHT(s4)
    subw t0, t0, s9
    GSW t0, worldtop, t1
    lw t0, SEC_FLOORHEIGHT(s4)
    subw t0, t0, s9
    GSW t0, worldbottom, t1
    la t0, midtexture
    sw zero, 0(t0)
    la t0, toptexture
    sw zero, 0(t0)
    la t0, bottomtexture
    sw zero, 0(t0)
    la t0, maskedtexture
    sw zero, 0(t0)
    sd zero, DS_MASKEDTEXTURECOL(s0)
    lh t5, LN_FLAGS(s3)
    bnez s5, 10f
    # ---- single sided
    GLD t0, texturetranslation
    lw t1, SD_MIDTEXTURE(s2)
    slli t2, t1, 2
    add t0, t0, t2
    lw t0, 0(t0)
    GSW t0, midtexture, t3
    li t0, 1
    GSW t0, markfloor, t3
    GSW t0, markceiling, t3
    andi t0, t5, ML_DONTPEGBOTTOM
    beqz t0, 4f
    GLD t0, textureheight
    add t0, t0, t2
    lw t0, 0(t0)
    lw t3, SEC_FLOORHEIGHT(s4)
    addw t0, t0, t3
    subw t0, t0, s9
    j 5f
4:  GLW t0, worldtop
5:  lw t1, SD_ROWOFFSET(s2)
    addw t0, t0, t1
    GSW t0, rw_midtexturemid, t3
    li t0, SIL_BOTTOM|SIL_TOP
    sw t0, DS_SILHOUETTE(s0)
    la t0, screenheightarray
    sd t0, DS_SPRTOPCLIP(s0)
    la t0, negonearray
    sd t0, DS_SPRBOTTOMCLIP(s0)
    li t0, MAXINT
    sw t0, DS_BSILHEIGHT(s0)
    li t0, MININT
    sw t0, DS_TSILHEIGHT(s0)
    j 30f
10: # ---- two sided
    sd zero, DS_SPRTOPCLIP(s0)
    sd zero, DS_SPRBOTTOMCLIP(s0)
    li a0, 0                    # silhouette
    lw t0, SEC_FLOORHEIGHT(s4)  # ff
    lw t1, SEC_FLOORHEIGHT(s5)  # bf
    lw t2, SEC_CEILINGHEIGHT(s4) # fc
    lw t3, SEC_CEILINGHEIGHT(s5) # bc
    ble t0, t1, 11f
    li a0, SIL_BOTTOM
    sw t0, DS_BSILHEIGHT(s0)
    j 12f
11: ble t1, s9, 12f
    li a0, SIL_BOTTOM
    li t4, MAXINT
    sw t4, DS_BSILHEIGHT(s0)
12: bge t2, t3, 13f
    ori a0, a0, SIL_TOP
    sw t2, DS_TSILHEIGHT(s0)
    j 14f
13: bge t3, s9, 14f
    ori a0, a0, SIL_TOP
    li t4, MININT
    sw t4, DS_TSILHEIGHT(s0)
14: bgt t3, t0, 15f
    la t4, negonearray
    sd t4, DS_SPRBOTTOMCLIP(s0)
    li t4, MAXINT
    sw t4, DS_BSILHEIGHT(s0)
    ori a0, a0, SIL_BOTTOM
15: blt t1, t2, 16f
    la t4, screenheightarray
    sd t4, DS_SPRTOPCLIP(s0)
    li t4, MININT
    sw t4, DS_TSILHEIGHT(s0)
    ori a0, a0, SIL_TOP
16: sw a0, DS_SILHOUETTE(s0)
    subw a1, t3, s9             # worldhigh
    GSW a1, worldhigh, t4
    subw a2, t1, s9             # worldlow
    GSW a2, worldlow, t4
    GLW a3, worldtop
    GLW a4, worldbottom
    GLW a5, skyflatnum
    lw t4, SEC_CEILINGPIC(s4)
    bne t4, a5, 17f
    lw t4, SEC_CEILINGPIC(s5)
    bne t4, a5, 17f
    mv a3, a1
    GSW a3, worldtop, t4
17: lh a6, SEC_LIGHTLEVEL(s4)
    lh a7, SEC_LIGHTLEVEL(s5)
    # markfloor
    li t6, 1
    bne a2, a4, 18f
    lw t4, SEC_FLOORPIC(s4)
    lw t6, SEC_FLOORPIC(s5)
    xor t6, t6, t4
    xor t4, a6, a7
    or t6, t6, t4
    snez t6, t6
18: GSW t6, markfloor, t4
    li t6, 1
    bne a1, a3, 19f
    lw t4, SEC_CEILINGPIC(s4)
    lw t6, SEC_CEILINGPIC(s5)
    xor t6, t6, t4
    xor t4, a6, a7
    or t6, t6, t4
    snez t6, t6
19: GSW t6, markceiling, t4
    ble t3, t0, 20f
    blt t1, t2, 21f
20: li t6, 1
    GSW t6, markceiling, t4
    GSW t6, markfloor, t4
21: GLD a5, texturetranslation
    GLD a6, textureheight
    lw a7, SD_ROWOFFSET(s2)
    bge a1, a3, 23f
    lw t4, SD_TOPTEXTURE(s2)
    slli t4, t4, 2
    add t6, a5, t4
    lw t6, 0(t6)
    GSW t6, toptexture, t0
    andi t6, t5, ML_DONTPEGTOP
    beqz t6, 22f
    mv t6, a3
    j 225f
22: add t6, a6, t4
    lw t6, 0(t6)
    addw t6, t6, t3
    subw t6, t6, s9
225:addw t6, t6, a7
    GSW t6, rw_toptexturemid, t0
23: ble a2, a4, 25f
    lw t4, SD_BOTTOMTEXTURE(s2)
    slli t4, t4, 2
    add t6, a5, t4
    lw t6, 0(t6)
    GSW t6, bottomtexture, t0
    andi t6, t5, ML_DONTPEGBOTTOM
    mv t0, a2
    beqz t6, 24f
    mv t0, a3
24: addw t0, t0, a7
    GSW t0, rw_bottomtexturemid, t6
25: lw t4, SD_MIDTEXTURE(s2)
    beqz t4, 30f
    li t0, 1
    GSW t0, maskedtexture, t1
    GLD t0, lastopening
    slli t1, s6, 1
    sub t2, t0, t1
    GSD t2, maskedtexturecol, t3
    sd t2, DS_MASKEDTEXTURECOL(s0)
    subw t1, s7, s6
    addiw t1, t1, 1
    slli t1, t1, 1
    add t0, t0, t1
    GSD t0, lastopening, t3
30: # ---- texture placement and light
    GLW t0, midtexture
    GLW t1, toptexture
    or t0, t0, t1
    GLW t1, bottomtexture
    or t0, t0, t1
    GLW t1, maskedtexture
    or t0, t0, t1
    GSW t0, segtextured, t1
    beqz t0, 40f
    subw t2, s10, s11           # normal - angle1
    mv t0, t2
    li t1, SANG180
    bleu t0, t1, 31f
    negw t0, t0
31: li t1, ANG90
    bleu t0, t1, 32f
    mv t0, t1
32: srliw t0, t0, 19
    slli t0, t0, 2
    la t1, finesine
    add t0, t0, t1
    lw t0, 0(t0)
    FIXMUL t0, s8, t0
    li t1, SANG180
    bgeu t2, t1, 33f
    negw t0, t0
33: lw t1, SD_TEXTUREOFFSET(s2)
    addw t0, t0, t1
    lw t1, SG_OFFSET(s1)
    addw t0, t0, t1
    GSW t0, rw_offset, t1
    GLW t0, viewangle
    li t1, ANG90
    addw t0, t0, t1
    subw t0, t0, s10
    GSW t0, rw_centerangle, t1
    GLD t0, fixedcolormap
    bnez t0, 40f
    lh t0, SEC_LIGHTLEVEL(s4)
    sraiw t0, t0, 4
    GLW t1, extralight
    addw t0, t0, t1
    ld t1, SG_V1(s1)
    ld t2, SG_V2(s1)
    lw t3, VX_Y(t1)
    lw t4, VX_Y(t2)
    bne t3, t4, 34f
    addiw t0, t0, -1
    j 35f
34: lw t3, VX_X(t1)
    lw t4, VX_X(t2)
    bne t3, t4, 35f
    addiw t0, t0, 1
35: bgez t0, 36f
    li t0, 0
36: li t1, 15
    ble t0, t1, 37f
    mv t0, t1
37: li t1, 48*8
    mul t0, t0, t1
    la t1, scalelight
    add t0, t0, t1
    GSD t0, walllights, t1
40: # ---- surfaces end here?
    lw t0, SEC_FLOORHEIGHT(s4)
    blt t0, s9, 41f
    la t1, markfloor
    sw zero, 0(t1)
41: lw t0, SEC_CEILINGHEIGHT(s4)
    bgt t0, s9, 42f
    lw t0, SEC_CEILINGPIC(s4)
    GLW t1, skyflatnum
    beq t0, t1, 42f
    la t1, markceiling
    sw zero, 0(t1)
42: # ---- edges in 4096ths of a row
    GLW a0, centeryfrac
    sraiw a0, a0, 4
    GLW a1, rw_scalestep
    GLW a2, rw_scale
    GLW t0, worldtop
    sraiw t0, t0, 4
    GSW t0, worldtop, t1
    FIXMUL t1, a1, t0
    negw t1, t1
    GSW t1, topstep, t2
    FIXMUL t1, t0, a2
    subw t1, a0, t1
    GSW t1, topfrac, t2
    GLW t0, worldbottom
    sraiw t0, t0, 4
    GSW t0, worldbottom, t1
    FIXMUL t1, a1, t0
    negw t1, t1
    GSW t1, bottomstep, t2
    FIXMUL t1, t0, a2
    subw t1, a0, t1
    GSW t1, bottomfrac, t2
    beqz s5, 45f
    GLW t0, worldhigh
    sraiw t0, t0, 4
    FIXMUL t1, t0, a2
    subw t1, a0, t1
    GSW t1, pixhigh, t2
    FIXMUL t1, a1, t0
    negw t1, t1
    GSW t1, pixhighstep, t2
    GLW t0, worldlow
    sraiw t0, t0, 4
    FIXMUL t1, t0, a2
    subw t1, a0, t1
    GSW t1, pixlow, t2
    FIXMUL t1, a1, t0
    negw t1, t1
    GSW t1, pixlowstep, t2
45: GLW t0, markceiling
    beqz t0, 46f
    GLD a0, ceilingplane
    mv a1, s6
    mv a2, s7
    call R_CheckPlane
    GSD a0, ceilingplane, t0
46: GLW t0, markfloor
    beqz t0, 47f
    GLD a0, floorplane
    mv a1, s6
    mv a2, s7
    call R_CheckPlane
    GSD a0, floorplane, t0
47: call R_RenderSegLoop
    # ---- save the limits for objects
    GLW s1, maskedtexture
    subw s2, s7, s6
    addiw s2, s2, 1
    slli s2, s2, 1              # bytes
    slli s3, s6, 1              # start*2
    lw s4, DS_SILHOUETTE(s0)
    andi t0, s4, SIL_TOP
    or t0, t0, s1
    beqz t0, 50f
    ld t0, DS_SPRTOPCLIP(s0)
    bnez t0, 50f
    GLD a0, lastopening
    la a1, ceilingclip
    add a1, a1, s3
    mv a2, s2
    call memcpy
    GLD t0, lastopening
    sub t1, t0, s3
    sd t1, DS_SPRTOPCLIP(s0)
    add t0, t0, s2
    GSD t0, lastopening, t1
50: andi t0, s4, SIL_BOTTOM
    or t0, t0, s1
    beqz t0, 51f
    ld t0, DS_SPRBOTTOMCLIP(s0)
    bnez t0, 51f
    GLD a0, lastopening
    la a1, floorclip
    add a1, a1, s3
    mv a2, s2
    call memcpy
    GLD t0, lastopening
    sub t1, t0, s3
    sd t1, DS_SPRBOTTOMCLIP(s0)
    add t0, t0, s2
    GSD t0, lastopening, t1
51: beqz s1, 53f
    andi t0, s4, SIL_TOP
    bnez t0, 52f
    ori s4, s4, SIL_TOP
    li t0, MININT
    sw t0, DS_TSILHEIGHT(s0)
52: andi t0, s4, SIL_BOTTOM
    bnez t0, 53f
    ori s4, s4, SIL_BOTTOM
    li t0, MAXINT
    sw t0, DS_BSILHEIGHT(s0)
53: sw s4, DS_SILHOUETTE(s0)
    addi s0, s0, SIZEOF_DRAWSEG
    GSD s0, ds_p, t0
99: FLEAVE 12

# R_RenderSegLoop: the columns of one stretch (spec 09 §5.4)
# locals: 0(sp) light table, 8(sp) iscale, 16(sp) mid
R_RenderSegLoop:
    FENTER 12
    addi sp, sp, -32
    GLW s0, rw_x
    GLW s1, rw_stopx
    GLW s2, rw_scale
    GLW s3, topfrac
    GLW s4, bottomfrac
    GLW s5, pixhigh
    GLW s6, pixlow
    la s10, ceilingclip
    la s11, floorclip
1:  bge s0, s1, 99f
    slli t0, s0, 1
    add a6, s10, t0             # &ceilingclip[x]
    add a7, s11, t0             # &floorclip[x]
    lh t1, 0(a6)                # cc
    lh t2, 0(a7)                # fc
    # yl
    li t3, 4095
    addw s8, s3, t3
    sraiw s8, s8, 12
    addiw t4, t1, 1
    bge s8, t4, 2f
    mv s8, t4
2:  GLW t3, markceiling
    beqz t3, 3f
    addiw t5, s8, -1            # bottom
    blt t5, t2, 21f
    addiw t5, t2, -1
21: bgt t4, t5, 3f
    GLD t3, ceilingplane
    add t3, t3, s0
    sb t4, VP_TOP(t3)
    sb t5, VP_BOTTOM(t3)
3:  # yh
    sraiw s9, s4, 12
    blt s9, t2, 4f
    addiw s9, t2, -1
4:  GLW t3, markfloor
    beqz t3, 5f
    addiw t4, s9, 1             # top
    addiw t5, t2, -1            # bottom
    bgt t4, t1, 41f
    addiw t4, t1, 1
41: bgt t4, t5, 5f
    GLD t3, floorplane
    add t3, t3, s0
    sb t4, VP_TOP(t3)
    sb t5, VP_BOTTOM(t3)
5:  GLW t3, segtextured
    beqz t3, 6f
    GLW t3, rw_centerangle
    la t4, xtoviewangle
    slli t5, s0, 2
    add t4, t4, t5
    lw t4, 0(t4)
    addw t3, t3, t4
    srliw t3, t3, 19
    slli t3, t3, 2
    la t4, finetangent
    add t3, t3, t4
    lw t3, 0(t3)
    GLW t4, rw_distance
    FIXMUL t3, t3, t4
    GLW t4, rw_offset
    subw t3, t4, t3
    sraiw s7, t3, 16            # texturecolumn
    srliw t3, s2, 12
    li t4, 47
    bleu t3, t4, 51f
    mv t3, t4
51: GLD t4, walllights
    slli t3, t3, 3
    add t4, t4, t3
    ld t4, 0(t4)
    sd t4, 0(sp)
    li t3, -1
    divuw t3, t3, s2
    sw t3, 8(sp)
6:  GLW t3, midtexture
    beqz t3, 10f
    # solid wall: middle texture
    mv a0, t3
    mv a1, s7
    call R_GetColumn
    mv a3, a0
    mv a0, s0
    mv a1, s8
    mv a2, s9
    ld a4, 0(sp)
    GLW a5, rw_midtexturemid
    lw a6, 8(sp)
    GLD t0, basecolfunc
    jalr t0
    slli t0, s0, 1
    GLW t1, viewheight
    add t2, s10, t0
    sh t1, 0(t2)
    add t2, s11, t0
    li t1, -1
    sh t1, 0(t2)
    j 90f
10: GLW t3, toptexture
    beqz t3, 14f
    sraiw t4, s5, 12            # mid
    GLW t5, pixhighstep
    addw s5, s5, t5
    blt t4, t2, 11f
    addiw t4, t2, -1
11: blt t4, s8, 13f
    sw t4, 16(sp)
    mv a0, t3
    mv a1, s7
    call R_GetColumn
    mv a3, a0
    mv a0, s0
    mv a1, s8
    lw a2, 16(sp)
    ld a4, 0(sp)
    GLW a5, rw_toptexturemid
    lw a6, 8(sp)
    GLD t0, basecolfunc
    jalr t0
    lw t4, 16(sp)
    j 131f
13: addiw t4, s8, -1
131:slli t0, s0, 1
    add t0, t0, s10
    sh t4, 0(t0)
    j 15f
14: GLW t3, markceiling
    beqz t3, 15f
    addiw t4, s8, -1
    slli t0, s0, 1
    add t0, t0, s10
    sh t4, 0(t0)
15: GLW t3, bottomtexture
    beqz t3, 18f
    li t4, 4095
    addw t4, s6, t4
    sraiw t4, t4, 12            # mid
    GLW t5, pixlowstep
    addw s6, s6, t5
    slli t0, s0, 1
    add t0, t0, s10
    lh t1, 0(t0)                # ceilingclip[x] (new)
    bgt t4, t1, 16f
    addiw t4, t1, 1
16: bgt t4, s9, 17f
    sw t4, 16(sp)
    mv a0, t3
    mv a1, s7
    call R_GetColumn
    mv a3, a0
    mv a0, s0
    lw a1, 16(sp)
    mv a2, s9
    ld a4, 0(sp)
    GLW a5, rw_bottomtexturemid
    lw a6, 8(sp)
    GLD t0, basecolfunc
    jalr t0
    lw t4, 16(sp)
    j 171f
17: addiw t4, s9, 1
171:slli t0, s0, 1
    add t0, t0, s11
    sh t4, 0(t0)
    j 19f
18: GLW t3, markfloor
    beqz t3, 19f
    addiw t4, s9, 1
    slli t0, s0, 1
    add t0, t0, s11
    sh t4, 0(t0)
19: GLW t3, maskedtexture
    beqz t3, 90f
    GLD t3, maskedtexturecol
    slli t0, s0, 1
    add t3, t3, t0
    sh s7, 0(t3)
90: GLW t0, rw_scalestep
    addw s2, s2, t0
    GLW t0, topstep
    addw s3, s3, t0
    GLW t0, bottomstep
    addw s4, s4, t0
    addiw s0, s0, 1
    j 1b
99: addi sp, sp, 32
    FLEAVE 12

.section .bss
.balign 8
.globl maskedtexturecol
maskedtexturecol: .dword 0
rw_x: .word 0
rw_stopx: .word 0
rw_scale: .word 0
rw_scalestep: .word 0
rw_centerangle: .word 0
rw_offset: .word 0
rw_midtexturemid: .word 0
rw_toptexturemid: .word 0
rw_bottomtexturemid: .word 0
worldtop: .word 0
worldbottom: .word 0
worldhigh: .word 0
worldlow: .word 0
pixhigh: .word 0
pixlow: .word 0
pixhighstep: .word 0
pixlowstep: .word 0
topfrac: .word 0
topstep: .word 0
bottomfrac: .word 0
bottomstep: .word 0
midtexture: .word 0
toptexture: .word 0
bottomtexture: .word 0
maskedtexture: .word 0
segtextured: .word 0
markfloor: .word 0
markceiling: .word 0
