# r_things.s - sprites, objects, walls with holes, weapon (spec 03 §4.5, 09 §8-§12)
.include "defs.inc"

.equ MAXVISSPRITES, 128
.equ FF_FRAMEMASK, 0x7fff
.equ FF_FULLBRIGHT, 0x8000
# sprite frame (32 bytes)
.equ SF_ROTATE, 0          # w  -1 none yet, 0 one view, 1 eight views
.equ SF_LUMP, 4            # 8 halves (relative to firstspritelump)
.equ SF_FLIP, 20           # 8 bytes
.equ SIZEOF_SPRFRAME, 32
# sprite definition (16 bytes)
.equ SPD_NUMFRAMES, 0
.equ SPD_FRAMES, 8
# vissprite (56 bytes)
.equ VS_X1, 0
.equ VS_X2, 4
.equ VS_GX, 8
.equ VS_GY, 12
.equ VS_GZ, 16
.equ VS_GZT, 20
.equ VS_STARTFRAC, 24
.equ VS_SCALE, 28
.equ VS_XISCALE, 32
.equ VS_TEXTUREMID, 36
.equ VS_PATCH, 40
.equ VS_MOBJFLAGS, 44
.equ VS_COLORMAP, 48
.equ SIZEOF_VISSPRITE, 56
# drawseg (see r_segs.s)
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
.equ TX_COMPOSITE, 40
.equ TX_COMPSIZE, 48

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
# rd <- data pointer of lump number in r (clobbers t6)
.macro LUMPDATA rd, r
    la \rd, lumpinfo
    ld \rd, 0(\rd)
    li t6, SIZEOF_LUMPINFO
    mul t6, t6, \r
    add \rd, \rd, t6
    ld \rd, LI_DATA(\rd)
.endm

.section .text

# ---------------------------------------------------------------- R_InitSprites
.globl R_InitSprites
R_InitSprites:
    FENTER 8
    li a0, NUMSPRITES*16
    call Z_Malloc
    GSD a0, sprites, t0
    li s0, 0                    # sprite number
1:  li t0, NUMSPRITES
    bge s0, t0, 90f
    la s1, sprnames
    slli t0, s0, 2
    add s1, s1, t0              # name
    lw t0, 0(s1)
    la t1, rt_spritename
    sw t0, 0(t1)
    sb zero, 4(t1)
    la a0, rt_sprtemp
    li a1, -1
    li a2, 29*SIZEOF_SPRFRAME
    call memset
    li t0, -1
    GSW t0, rt_maxframe, t1
    GLW s2, firstspritelump     # l
    GLW s3, lastspritelump
2:  bgt s2, s3, 5f
    la s4, lumpinfo
    ld s4, 0(s4)
    li t0, SIZEOF_LUMPINFO
    mul t0, t0, s2
    add s4, s4, t0              # lumpinfo entry
    lw t0, 0(s4)
    lw t1, 0(s1)
    bne t0, t1, 4f
    mv a0, s2
    lbu a1, 4(s4)
    addi a1, a1, -'A'
    lbu a2, 5(s4)
    addi a2, a2, -'0'
    li a3, 0
    call rt_InstallSpriteLump
    lbu a1, 6(s4)
    beqz a1, 4f
    mv a0, s2
    addi a1, a1, -'A'
    lbu a2, 7(s4)
    addi a2, a2, -'0'
    li a3, 1
    call rt_InstallSpriteLump
4:  addiw s2, s2, 1
    j 2b
5:  GLD s5, sprites
    slli t0, s0, 4
    add s5, s5, t0
    GLW s6, rt_maxframe
    bgez s6, 6f
    sw zero, SPD_NUMFRAMES(s5)
    j 20f
6:  addiw s6, s6, 1             # number of frames
    li s7, 0
7:  bge s7, s6, 10f
    la t0, rt_sprtemp
    slli t1, s7, 5
    add t0, t0, t1
    lw t1, SF_ROTATE(t0)
    li t2, -1
    bne t1, t2, 8f
    la a0, rt_msg_nopatch
    la a1, rt_spritename
    addi a2, s7, 'A'
    call I_Error
8:  beqz t1, 9f
    li t2, 0
81: slli t3, t2, 1
    add t3, t3, t0
    lh t3, SF_LUMP(t3)
    li t4, -1
    bne t3, t4, 82f
    la a0, rt_msg_missrot
    la a1, rt_spritename
    addi a2, s7, 'A'
    call I_Error
82: addi t2, t2, 1
    li t3, 8
    blt t2, t3, 81b
9:  addiw s7, s7, 1
    j 7b
10: sw s6, SPD_NUMFRAMES(s5)
    slli a0, s6, 5
    call Z_Malloc
    sd a0, SPD_FRAMES(s5)
    la a1, rt_sprtemp
    slli a2, s6, 5
    call memcpy
20: addiw s0, s0, 1
    j 1b
90: FLEAVE 8

# rt_InstallSpriteLump(lump, frame, rotation, flipped)
rt_InstallSpriteLump:
    li t0, 29
    bgeu a1, t0, 1f
    li t0, 8
    bleu a2, t0, 2f
1:  mv a1, a0
    la a0, rt_msg_badframe
    call I_Error
2:  GLW t0, rt_maxframe
    ble a1, t0, 3f
    GSW a1, rt_maxframe, t0
3:  la t0, rt_sprtemp
    slli t1, a1, 5
    add t0, t0, t1              # sprtemp[frame]
    GLW t1, firstspritelump
    subw t1, a0, t1             # lump - firstspritelump
    lw t2, SF_ROTATE(t0)
    bnez a2, 10f
    # rotation 0
    beqz t2, 4f
    li t3, 1
    beq t2, t3, 5f
    sw zero, SF_ROTATE(t0)
    li t3, 0
6:  slli t4, t3, 1
    add t4, t4, t0
    sh t1, SF_LUMP(t4)
    add t4, t3, t0
    sb a3, SF_FLIP(t4)
    addi t3, t3, 1
    li t4, 8
    blt t3, t4, 6b
    ret
4:  la a0, rt_msg_multirot0
    j 7f
5:  la a0, rt_msg_rotand0
7:  addi a2, a1, 'A'
    la a1, rt_spritename
    call I_Error
10: beqz t2, 5b
    li t3, 1
    sw t3, SF_ROTATE(t0)
    addi a2, a2, -1
    slli t4, a2, 1
    add t4, t4, t0
    lh t3, SF_LUMP(t4)
    li t5, -1
    beq t3, t5, 11f
    la a0, rt_msg_twolumps
    addi a3, a2, '1'
    addi a2, a1, 'A'
    la a1, rt_spritename
    call I_Error
11: sh t1, SF_LUMP(t4)
    add t4, a2, t0
    sb a3, SF_FLIP(t4)
    ret

# R_GetSpritePatch(sprite, frame, rotation) -> a0 patch, a1 flipped
.globl R_GetSpritePatch
R_GetSpritePatch:
    GLD t0, sprites
    slli a0, a0, 4
    add t0, t0, a0
    ld t0, SPD_FRAMES(t0)
    li t1, FF_FRAMEMASK
    and a1, a1, t1
    slli a1, a1, 5
    add t0, t0, a1
    slli t1, a2, 1
    add t1, t1, t0
    lh t1, SF_LUMP(t1)
    add t2, t0, a2
    lbu a1, SF_FLIP(t2)
    GLW t2, firstspritelump
    addw t1, t1, t2
    LUMPDATA a0, t1
    ret

# ---------------------------------------------------------------- R_ClearSprites
.globl R_ClearSprites
R_ClearSprites:
    la t0, rt_numvis
    sw zero, 0(t0)
    ret

# R_AddSprites(sector)
.globl R_AddSprites
R_AddSprites:
    FENTER 2
    mv s0, a0
    GLW t0, validcount
    lw t1, SEC_VALIDCOUNT(s0)
    beq t0, t1, 9f
    sw t0, SEC_VALIDCOUNT(s0)
    lh t0, SEC_LIGHTLEVEL(s0)
    sraiw t0, t0, 4
    GLW t1, extralight
    addw t0, t0, t1
    bgez t0, 1f
    li t0, 0
1:  li t1, 15
    ble t0, t1, 2f
    mv t0, t1
2:  li t1, 48*8
    mul t0, t0, t1
    la t1, scalelight
    add t0, t0, t1
    GSD t0, spritelights, t1
    ld s1, SEC_THINGLIST(s0)
3:  beqz s1, 9f
    mv a0, s1
    call R_ProjectSprite
    ld s1, MO_SNEXT(s1)
    j 3b
9:  FLEAVE 2

# R_ProjectSprite(thing)
R_ProjectSprite:
    FENTER 11
    mv s0, a0
    lw t0, MO_X(s0)
    GLW t1, viewx
    subw s1, t0, t1             # tr_x
    lw t0, MO_Y(s0)
    GLW t1, viewy
    subw s2, t0, t1             # tr_y
    GLW t2, viewcos
    GLW t3, viewsin
    FIXMUL t0, s1, t2           # gxt
    FIXMUL t1, s2, t3
    negw t1, t1                 # gyt
    subw s3, t0, t1             # tz
    li t4, 4*FRACUNIT
    blt s3, t4, 99f
    GLW a0, projection
    mv a1, s3
    call FixedDiv
    mv s4, a0                   # xscale
    GLW t2, viewcos
    GLW t3, viewsin
    FIXMUL t0, s1, t3
    negw t0, t0                 # gxt
    FIXMUL t1, s2, t2           # gyt
    addw t0, t0, t1
    negw s5, t0                 # tx
    sraiw t1, s5, 31
    xor t0, s5, t1
    subw t0, t0, t1             # abs(tx)
    slliw t1, s3, 2
    bgt t0, t1, 99f
    lw t0, MO_SPRITE(s0)
    li t1, NUMSPRITES
    bltu t0, t1, 1f
    la a0, rt_msg_badspr
    mv a1, t0
    call I_Error
1:  GLD t1, sprites
    slli t0, t0, 4
    add t1, t1, t0
    lw t2, MO_FRAME(s0)
    li t3, FF_FRAMEMASK
    and t2, t2, t3
    lw t3, SPD_NUMFRAMES(t1)
    blt t2, t3, 2f
    la a0, rt_msg_badframe2
    lw a1, MO_SPRITE(s0)
    lw a2, MO_FRAME(s0)
    call I_Error
2:  ld t1, SPD_FRAMES(t1)
    slli t2, t2, 5
    add s6, t1, t2              # sprframe
    lw t0, SF_ROTATE(s6)
    li s7, 0                    # rot
    beqz t0, 3f
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    call R_PointToAngle
    lw t0, MO_ANGLE(s0)
    subw a0, a0, t0
    li t0, -0x70000000          # (ANG45/2)*9
    addw a0, a0, t0
    srliw s7, a0, 29
3:  slli t0, s7, 1
    add t0, t0, s6
    lh s8, SF_LUMP(t0)          # lump
    add t0, s7, s6
    lbu s9, SF_FLIP(t0)         # flip
    slli s10, s8, 2             # lump*4
    GLD t0, spriteoffset
    add t0, t0, s10
    lw t0, 0(t0)
    subw s5, s5, t0
    GLW s11, centerxfrac
    FIXMUL t0, s5, s4
    addw t0, t0, s11
    sraiw s1, t0, 16            # x1
    GLW t1, viewwidth
    bgt s1, t1, 99f
    GLD t0, spritewidth
    add t0, t0, s10
    lw t0, 0(t0)
    addw s5, s5, t0
    FIXMUL t0, s5, s4
    addw t0, t0, s11
    sraiw s2, t0, 16
    addiw s2, s2, -1            # x2
    bltz s2, 99f
    # new vissprite
    GLW t0, rt_numvis
    li t1, MAXVISSPRITES
    bge t0, t1, 99f
    addiw t1, t0, 1
    GSW t1, rt_numvis, t2
    li t1, SIZEOF_VISSPRITE
    mul t0, t0, t1
    la s3, rt_vissprites
    add s3, s3, t0              # vis
    lw t0, MO_FLAGS(s0)
    sw t0, VS_MOBJFLAGS(s3)
    GLW t1, detailshift
    sllw t0, s4, t1
    sw t0, VS_SCALE(s3)
    lw t0, MO_X(s0)
    sw t0, VS_GX(s3)
    lw t0, MO_Y(s0)
    sw t0, VS_GY(s3)
    lw t0, MO_Z(s0)
    sw t0, VS_GZ(s3)
    GLD t1, spritetopoffset
    add t1, t1, s10
    lw t1, 0(t1)
    addw t0, t0, t1
    sw t0, VS_GZT(s3)
    GLW t1, viewz
    subw t0, t0, t1
    sw t0, VS_TEXTUREMID(s3)
    mv t0, s1
    bgez t0, 4f
    li t0, 0
4:  sw t0, VS_X1(s3)
    GLW t1, viewwidth
    mv t0, s2
    blt t0, t1, 5f
    addiw t0, t1, -1
5:  sw t0, VS_X2(s3)
    li a0, FRACUNIT
    mv a1, s4
    call FixedDiv               # iscale
    beqz s9, 6f
    GLD t0, spritewidth
    add t0, t0, s10
    lw t0, 0(t0)
    addiw t0, t0, -1
    sw t0, VS_STARTFRAC(s3)
    negw a0, a0
    sw a0, VS_XISCALE(s3)
    j 7f
6:  sw zero, VS_STARTFRAC(s3)
    sw a0, VS_XISCALE(s3)
7:  lw t0, VS_X1(s3)
    ble t0, s1, 8f
    subw t0, t0, s1
    mulw t0, t0, a0
    lw t1, VS_STARTFRAC(s3)
    addw t1, t1, t0
    sw t1, VS_STARTFRAC(s3)
8:  sw s8, VS_PATCH(s3)
    lw t0, MO_FLAGS(s0)
    li t1, MF_SHADOWED
    and t1, t0, t1
    beqz t1, 9f
    sd zero, VS_COLORMAP(s3)
    j 99f
9:  GLD t1, fixedcolormap
    beqz t1, 10f
    sd t1, VS_COLORMAP(s3)
    j 99f
10: lw t0, MO_FRAME(s0)
    li t1, FF_FULLBRIGHT
    and t0, t0, t1
    beqz t0, 11f
    GLD t1, colormaps
    sd t1, VS_COLORMAP(s3)
    j 99f
11: GLW t1, detailshift
    li t0, 12
    subw t0, t0, t1
    sraw t0, s4, t0
    li t1, 47
    ble t0, t1, 12f
    mv t0, t1
12: GLD t1, spritelights
    slli t0, t0, 3
    add t1, t1, t0
    ld t1, 0(t1)
    sd t1, VS_COLORMAP(s3)
99: FLEAVE 11

# ---------------------------------------------------------------- masked columns
# R_DrawMaskedColumn(column, x): strips of a column, between mceilingclip and mfloorclip
.globl R_DrawMaskedColumn
R_DrawMaskedColumn:
    FENTER 5
    mv s0, a0
    mv s1, a1
    slli t0, s1, 1
    GLD t1, mfloorclip
    add t1, t1, t0
    lh s2, 0(t1)                # floor clip
    GLD t1, mceilingclip
    add t1, t1, t0
    lh s3, 0(t1)                # ceiling clip
    GLD s4, mlimit
1:  bgeu s0, s4, 9f
    lbu t0, 0(s0)               # topdelta
    li t1, 0xff
    beq t0, t1, 9f
    lbu t1, 1(s0)               # length
    GLW t2, spryscale
    GLW t3, sprtopscreen
    mulw t4, t2, t0
    addw t4, t4, t3             # topscreen
    mulw t5, t2, t1
    addw t5, t5, t4             # bottomscreen
    li t6, FRACUNIT-1
    addw a1, t4, t6
    sraiw a1, a1, 16            # yl
    addiw a2, t5, -1
    sraiw a2, a2, 16            # yh
    blt a2, s2, 2f
    addiw a2, s2, -1
2:  bgt a1, s3, 3f
    addiw a1, s3, 1
3:  bgt a1, a2, 4f
    addi a3, s0, 3
    mv a0, s1
    GLD a4, dc_colormap
    GLW a5, dc_texturemid
    slliw t0, t0, 16
    subw a5, a5, t0
    GLW a6, dc_iscale
    GLD a7, dc_translation
    GLD t0, mcolfunc
    jalr t0
4:  lbu t1, 1(s0)
    add s0, s0, t1
    addi s0, s0, 4
    j 1b
9:  FLEAVE 5

# R_RenderMaskedSegRange(ds, x1, x2): wall with holes (spec 09 §10)
.globl R_RenderMaskedSegRange
R_RenderMaskedSegRange:
    FENTER 12
    mv s0, a0
    mv s1, a1
    mv s2, a2
    ld s3, DS_CURLINE(s0)
    ld s4, SG_FRONTSECTOR(s3)
    ld s5, SG_BACKSECTOR(s3)
    ld t0, SG_SIDEDEF(s3)
    lw t0, SD_MIDTEXTURE(t0)
    GLD t1, texturetranslation
    slli t0, t0, 2
    add t1, t1, t0
    lw s6, 0(t1)                # texnum
    # light
    lh t0, SEC_LIGHTLEVEL(s4)
    sraiw t0, t0, 4
    GLW t1, extralight
    addw t0, t0, t1
    ld t1, SG_V1(s3)
    ld t2, SG_V2(s3)
    lw t3, VX_Y(t1)
    lw t4, VX_Y(t2)
    bne t3, t4, 1f
    addiw t0, t0, -1
    j 2f
1:  lw t3, VX_X(t1)
    lw t4, VX_X(t2)
    bne t3, t4, 2f
    addiw t0, t0, 1
2:  bgez t0, 3f
    li t0, 0
3:  li t1, 15
    ble t0, t1, 4f
    mv t0, t1
4:  li t1, 48*8
    mul t0, t0, t1
    la s7, scalelight
    add s7, s7, t0              # walllights row
    ld s8, DS_MASKEDTEXTURECOL(s0)
    lw s9, DS_SCALESTEP(s0)
    lw t0, DS_X1(s0)
    subw t0, s1, t0
    mulw t0, t0, s9
    lw t1, DS_SCALE1(s0)
    addw s10, t1, t0            # spryscale
    ld t0, DS_SPRBOTTOMCLIP(s0)
    GSD t0, mfloorclip, t1
    ld t0, DS_SPRTOPCLIP(s0)
    GSD t0, mceilingclip, t1
    ld t0, SG_LINEDEF(s3)
    lh t0, LN_FLAGS(t0)
    andi t0, t0, ML_DONTPEGBOTTOM
    GLW t3, viewz
    beqz t0, 5f
    lw t1, SEC_FLOORHEIGHT(s4)
    lw t2, SEC_FLOORHEIGHT(s5)
    bge t1, t2, 41f
    mv t1, t2
41: GLD t2, textureheight
    slli t4, s6, 2
    add t2, t2, t4
    lw t2, 0(t2)
    addw t1, t1, t2
    subw t1, t1, t3
    j 6f
5:  lw t1, SEC_CEILINGHEIGHT(s4)
    lw t2, SEC_CEILINGHEIGHT(s5)
    ble t1, t2, 51f
    mv t1, t2
51: subw t1, t1, t3
6:  ld t0, SG_SIDEDEF(s3)
    lw t0, SD_ROWOFFSET(t0)
    addw s11, t1, t0            # texturemid
    GSW s11, dc_texturemid, t0
    GLD t0, basecolfunc
    GSD t0, mcolfunc, t1
    GLD t0, fixedcolormap
    beqz t0, 7f
    GSD t0, dc_colormap, t1
7:  # texture structure for the put-together column range
    GLD t0, textures
    slli t1, s6, 3
    add t0, t0, t1
    ld s3, 0(t0)                # (curline no longer needed)
10: bgt s1, s2, 99f
    slli t0, s1, 1
    add t0, t0, s8
    lh a1, 0(t0)
    li t1, 0x7fff
    beq a1, t1, 20f
    GLD t0, fixedcolormap
    bnez t0, 11f
    srliw t0, s10, 12
    li t1, 47
    bleu t0, t1, 12f
    mv t0, t1
12: slli t0, t0, 3
    add t0, t0, s7
    ld t0, 0(t0)
    GSD t0, dc_colormap, t1
11: FIXMUL t0, s11, s10
    GLW t1, centeryfrac
    subw t0, t1, t0
    GSW t0, sprtopscreen, t1
    GSW s10, spryscale, t1
    li t0, -1
    divuw t0, t0, s10
    GSW t0, dc_iscale, t1
    mv a0, s6
    call R_GetColumn
    ld t0, TX_COMPOSITE(s3)
    li t2, -1                   # no limit
    bltu a0, t0, 13f
    lw t1, TX_COMPSIZE(s3)
    add t1, t1, t0
    bgeu a0, t1, 13f
    beq a0, t0, 14f             # first put-together column: nothing drawn
    mv t2, t1
13: GSD t2, mlimit, t1
    addi a0, a0, -3
    mv a1, s1
    call R_DrawMaskedColumn
14: slli t0, s1, 1
    add t0, t0, s8
    li t1, 0x7fff
    sh t1, 0(t0)
20: addw s10, s10, s9
    addiw s1, s1, 1
    j 10b
99: li t0, -1
    GSD t0, mlimit, t1
    FLEAVE 12

# ---------------------------------------------------------------- R_DrawVisSprite(vis)
R_DrawVisSprite:
    FENTER 6
    mv s0, a0
    lw t0, VS_PATCH(s0)
    GLW t1, firstspritelump
    addw t0, t0, t1
    LUMPDATA s1, t0             # patch
    ld t0, VS_COLORMAP(s0)
    GSD t0, dc_colormap, t1
    lw t2, VS_MOBJFLAGS(s0)
    bnez t0, 1f
    GLD t1, fuzzcolfunc
    j 3f
1:  li t3, MF_COLOR
    and t3, t2, t3
    beqz t3, 2f
    srliw t3, t3, 26
    addi t3, t3, -1
    slli t3, t3, 8
    la t1, translationtables
    add t3, t3, t1
    GSD t3, dc_translation, t1
    GLD t1, transcolfunc
    j 3f
2:  GLD t1, basecolfunc
3:  GSD t1, mcolfunc, t3
    lw t0, VS_XISCALE(s0)
    sraiw t1, t0, 31
    xor t0, t0, t1
    subw t0, t0, t1
    GLW t1, detailshift
    sraw t0, t0, t1
    GSW t0, dc_iscale, t1
    lw t0, VS_TEXTUREMID(s0)
    GSW t0, dc_texturemid, t1
    lw t1, VS_SCALE(s0)
    GSW t1, spryscale, t2
    FIXMUL t0, t0, t1
    GLW t1, centeryfrac
    subw t0, t1, t0
    GSW t0, sprtopscreen, t1
    li t0, -1
    GSD t0, mlimit, t1
    lw s2, VS_STARTFRAC(s0)     # frac
    lw s3, VS_X1(s0)
    lw s4, VS_X2(s0)
    lw s5, VS_XISCALE(s0)
4:  bgt s3, s4, 9f
    sraiw t0, s2, 16
    bltz t0, 8f
    lh t1, PATCH_WIDTH(s1)
    bge t0, t1, 8f
    slli t0, t0, 2
    add t0, t0, s1
    lwu t0, PATCH_COLOFS(t0)
    add a0, s1, t0
    mv a1, s3
    call R_DrawMaskedColumn
    addiw s3, s3, 1
    addw s2, s2, s5
    j 4b
8:  FATAL "R_DrawSpriteRange: bad texturecolumn"
9:  FLEAVE 6

# ---------------------------------------------------------------- R_DrawSprite(vis)
R_DrawSprite:
    FENTER 8
    mv s0, a0
    lw s1, VS_X1(s0)
    lw s2, VS_X2(s0)
    la t0, rt_clipbot
    la t1, rt_cliptop
    li t2, -2
    mv t3, s1
1:  bgt t3, s2, 2f
    slli t4, t3, 1
    add t5, t0, t4
    sh t2, 0(t5)
    add t5, t1, t4
    sh t2, 0(t5)
    addiw t3, t3, 1
    j 1b
2:  GLD s3, ds_p
3:  addi s3, s3, -SIZEOF_DRAWSEG
    la t0, drawsegs
    bltu s3, t0, 30f
    lw t0, DS_X1(s3)
    bgt t0, s2, 3b
    lw t1, DS_X2(s3)
    blt t1, s1, 3b
    lw t2, DS_SILHOUETTE(s3)
    bnez t2, 4f
    ld t3, DS_MASKEDTEXTURECOL(s3)
    beqz t3, 3b
4:  mv s4, t0                   # r1
    bge t0, s1, 5f
    mv s4, s1
5:  mv s5, t1                   # r2
    ble t1, s2, 6f
    mv s5, s2
6:  lw t0, DS_SCALE1(s3)
    lw t1, DS_SCALE2(s3)
    mv s6, t1                   # lowscale
    mv s7, t0                   # scale
    bgt t0, t1, 7f
    mv s6, t0
    mv s7, t1
7:  lw t2, VS_SCALE(s0)
    blt s7, t2, 8f
    bge s6, t2, 10f
    lw a0, VS_GX(s0)
    lw a1, VS_GY(s0)
    ld a2, DS_CURLINE(s3)
    call R_PointOnSegSide
    bnez a0, 10f
8:  ld t0, DS_MASKEDTEXTURECOL(s3)
    beqz t0, 3b
    mv a0, s3
    mv a1, s4
    mv a2, s5
    call R_RenderMaskedSegRange
    j 3b
10: lw t2, DS_SILHOUETTE(s3)
    lw t0, VS_GZ(s0)
    lw t1, DS_BSILHEIGHT(s3)
    blt t0, t1, 11f
    andi t2, t2, ~1
11: lw t0, VS_GZT(s0)
    lw t1, DS_TSILHEIGHT(s3)
    bgt t0, t1, 12f
    andi t2, t2, ~2
12: beqz t2, 3b
    ld a3, DS_SPRBOTTOMCLIP(s3)
    ld a4, DS_SPRTOPCLIP(s3)
    la a5, rt_clipbot
    la a6, rt_cliptop
    li a7, -2
    mv t3, s4
13: bgt t3, s5, 3b
    slli t4, t3, 1
    andi t0, t2, 1
    beqz t0, 14f
    add t5, a5, t4
    lh t6, 0(t5)
    bne t6, a7, 14f
    add t6, a3, t4
    lh t6, 0(t6)
    sh t6, 0(t5)
14: andi t0, t2, 2
    beqz t0, 15f
    add t5, a6, t4
    lh t6, 0(t5)
    bne t6, a7, 15f
    add t6, a4, t4
    lh t6, 0(t6)
    sh t6, 0(t5)
15: addiw t3, t3, 1
    j 13b
30: # columns without a limit
    la t0, rt_clipbot
    la t1, rt_cliptop
    GLW t2, viewheight
    li a7, -2
    li a6, -1
    mv t3, s1
31: bgt t3, s2, 32f
    slli t4, t3, 1
    add t5, t0, t4
    lh t6, 0(t5)
    bne t6, a7, 33f
    sh t2, 0(t5)
33: add t5, t1, t4
    lh t6, 0(t5)
    bne t6, a7, 34f
    sh a6, 0(t5)
34: addiw t3, t3, 1
    j 31b
32: la t0, rt_clipbot
    GSD t0, mfloorclip, t1
    la t0, rt_cliptop
    GSD t0, mceilingclip, t1
    mv a0, s0
    call R_DrawVisSprite
    FLEAVE 8

# ---------------------------------------------------------------- R_DrawMasked
.globl R_DrawMasked
R_DrawMasked:
    FENTER 4
    # stable sort by scale (smallest first)
    GLW s0, rt_numvis
    la s1, rt_sorted
    la t0, rt_vissprites
    li t1, 0
1:  bge t1, s0, 5f
    li t2, SIZEOF_VISSPRITE
    mul t2, t2, t1
    add t2, t2, t0              # element
    lw t3, VS_SCALE(t2)
    mv t4, t1                   # insertion position
2:  beqz t4, 3f
    addi t5, t4, -1
    slli t5, t5, 3
    add t5, t5, s1
    ld t6, 0(t5)
    lw a0, VS_SCALE(t6)
    ble a0, t3, 3f
    sd t6, 8(t5)
    addi t4, t4, -1
    j 2b
3:  slli t5, t4, 3
    add t5, t5, s1
    sd t2, 0(t5)
    addi t1, t1, 1
    j 1b
5:  li s2, 0
6:  bge s2, s0, 7f
    slli t0, s2, 3
    add t0, t0, s1
    ld a0, 0(t0)
    call R_DrawSprite
    addiw s2, s2, 1
    j 6b
7:  GLD s3, ds_p
8:  addi s3, s3, -SIZEOF_DRAWSEG
    la t0, drawsegs
    bltu s3, t0, 9f
    ld t0, DS_MASKEDTEXTURECOL(s3)
    beqz t0, 8b
    mv a0, s3
    lw a1, DS_X1(s3)
    lw a2, DS_X2(s3)
    call R_RenderMaskedSegRange
    j 8b
9:  GLW t0, viewangleoffset
    bnez t0, 10f
    call R_DrawPlayerSprites
10: FLEAVE 4

# ---------------------------------------------------------------- weapon
R_DrawPlayerSprites:
    FENTER 2
    GLD s0, viewplayer
    ld t0, PL_MO(s0)
    ld t0, MO_SUBSECTOR(t0)
    ld t0, SS_SECTOR(t0)
    lh t0, SEC_LIGHTLEVEL(t0)
    sraiw t0, t0, 4
    GLW t1, extralight
    addw t0, t0, t1
    bgez t0, 1f
    li t0, 0
1:  li t1, 15
    ble t0, t1, 2f
    mv t0, t1
2:  li t1, 48*8
    mul t0, t0, t1
    la t1, scalelight
    add t0, t0, t1
    GSD t0, spritelights, t1
    la t0, screenheightarray
    GSD t0, mfloorclip, t1
    la t0, negonearray
    GSD t0, mceilingclip, t1
    addi s1, s0, PL_PSPRITES
    ld t0, PSP_STATE(s1)
    beqz t0, 3f
    mv a0, s1
    call R_DrawPSprite
3:  addi s1, s1, SIZEOF_PSP
    ld t0, PSP_STATE(s1)
    beqz t0, 4f
    mv a0, s1
    call R_DrawPSprite
4:  FLEAVE 2

# R_DrawPSprite(psp)
R_DrawPSprite:
    FENTER 8
    mv s0, a0
    ld s1, PSP_STATE(s0)
    lw t0, ST_SPRITE(s1)
    li t1, NUMSPRITES
    bltu t0, t1, 1f
    la a0, rt_msg_badpspr
    mv a1, t0
    call I_Error
1:  GLD t1, sprites
    slli t0, t0, 4
    add t1, t1, t0
    lw t2, ST_FRAME(s1)
    li t3, FF_FRAMEMASK
    and t2, t2, t3
    lw t3, SPD_NUMFRAMES(t1)
    blt t2, t3, 2f
    la a0, rt_msg_badpframe
    lw a1, ST_SPRITE(s1)
    lw a2, ST_FRAME(s1)
    call I_Error
2:  ld t1, SPD_FRAMES(t1)
    slli t2, t2, 5
    add t1, t1, t2
    lh s2, SF_LUMP(t1)          # lump
    lbu s3, SF_FLIP(t1)         # flip
    slli s4, s2, 2
    la s5, rt_avis
    lw t0, PSP_SX(s0)
    li t1, 160*FRACUNIT
    subw t0, t0, t1
    GLD t1, spriteoffset
    add t1, t1, s4
    lw t1, 0(t1)
    subw s6, t0, t1             # tx
    GLW t2, pspritescale
    GLW t3, centerxfrac
    FIXMUL t0, s6, t2
    addw t0, t0, t3
    sraiw s7, t0, 16            # x1
    GLW t1, viewwidth
    bgt s7, t1, 99f
    GLD t1, spritewidth
    add t1, t1, s4
    lw t1, 0(t1)
    addw s6, s6, t1
    FIXMUL t0, s6, t2
    addw t0, t0, t3
    sraiw t0, t0, 16
    addiw t0, t0, -1            # x2
    bltz t0, 99f
    sw zero, VS_MOBJFLAGS(s5)
    GLW t1, viewwidth
    blt t0, t1, 3f
    addiw t0, t1, -1
3:  sw t0, VS_X2(s5)
    mv t0, s7
    bgez t0, 4f
    li t0, 0
4:  sw t0, VS_X1(s5)
    lw t0, PSP_SY(s0)
    GLD t1, spritetopoffset
    add t1, t1, s4
    lw t1, 0(t1)
    subw t0, t0, t1
    li t1, 100*FRACUNIT+FRACUNIT/2
    subw t0, t1, t0
    sw t0, VS_TEXTUREMID(s5)
    GLW t0, pspritescale
    GLW t1, detailshift
    sllw t0, t0, t1
    sw t0, VS_SCALE(s5)
    GLW t0, pspriteiscale
    beqz s3, 5f
    negw t0, t0
    sw t0, VS_XISCALE(s5)
    GLD t1, spritewidth
    add t1, t1, s4
    lw t1, 0(t1)
    addiw t1, t1, -1
    sw t1, VS_STARTFRAC(s5)
    j 6f
5:  sw t0, VS_XISCALE(s5)
    sw zero, VS_STARTFRAC(s5)
6:  lw t1, VS_X1(s5)
    ble t1, s7, 7f
    subw t1, t1, s7
    mulw t1, t1, t0
    lw t2, VS_STARTFRAC(s5)
    addw t2, t2, t1
    sw t2, VS_STARTFRAC(s5)
7:  sw s2, VS_PATCH(s5)
    GLD t0, viewplayer
    lw t1, PL_POWERS+PW_INVISIBILITY*4(t0)
    li t2, 4*32
    bgt t1, t2, 8f
    andi t1, t1, 8
    beqz t1, 9f
8:  sd zero, VS_COLORMAP(s5)
    j 20f
9:  GLD t0, fixedcolormap
    beqz t0, 10f
    sd t0, VS_COLORMAP(s5)
    j 20f
10: lw t0, ST_FRAME(s1)
    li t1, FF_FULLBRIGHT
    and t0, t0, t1
    beqz t0, 11f
    GLD t0, colormaps
    sd t0, VS_COLORMAP(s5)
    j 20f
11: GLD t0, spritelights
    ld t0, 47*8(t0)
    sd t0, VS_COLORMAP(s5)
20: mv a0, s5
    call R_DrawVisSprite
99: FLEAVE 8

.section .rodata
rt_msg_badframe: .asciz "R_InstallSpriteLump: Bad frame characters in lump %d"
rt_msg_multirot0: .asciz "R_InitSprites: Sprite %s frame %c has multip rot=0 lump"
rt_msg_rotand0: .asciz "R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump"
rt_msg_twolumps: .asciz "R_InitSprites: Sprite %s : %c : %c has two lumps mapped to it"
rt_msg_nopatch: .asciz "R_InitSprites: No patches found for %s frame %c"
rt_msg_missrot: .asciz "R_InitSprites: Sprite %s frame %c is missing rotations"
rt_msg_badspr: .asciz "R_ProjectSprite: invalid sprite number %d"
rt_msg_badframe2: .asciz "R_ProjectSprite: invalid sprite frame %d : %d"
rt_msg_badpspr: .asciz "R_DrawPSprite: invalid sprite number %d"
rt_msg_badpframe: .asciz "R_DrawPSprite: invalid sprite frame %d : %d"

.section .data
.balign 8
.globl mlimit
mlimit: .dword -1

.section .bss
.balign 8
.globl sprites
sprites: .dword 0
.globl spritelights
spritelights: .dword 0
.globl mfloorclip
mfloorclip: .dword 0
.globl mceilingclip
mceilingclip: .dword 0
.globl mcolfunc
mcolfunc: .dword 0
.globl dc_colormap
dc_colormap: .dword 0
.globl dc_translation
dc_translation: .dword 0
.globl dc_texturemid
dc_texturemid: .word 0
.globl dc_iscale
dc_iscale: .word 0
.globl sprtopscreen
sprtopscreen: .word 0
.globl spryscale
spryscale: .word 0
rt_numvis: .word 0
rt_maxframe: .word 0
rt_spritename: .space 8
.balign 8
rt_sprtemp: .space 29*SIZEOF_SPRFRAME
rt_vissprites: .space (MAXVISSPRITES+1)*SIZEOF_VISSPRITE
rt_avis: .space SIZEOF_VISSPRITE+8
rt_sorted: .space (MAXVISSPRITES+1)*8
rt_clipbot: .space SCREENWIDTH*2
rt_cliptop: .space SCREENWIDTH*2
