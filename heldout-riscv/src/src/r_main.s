# r_main.s - renderer main: view setup, tables, light tables, frame (spec 09)
.include "defs.inc"

.equ LIGHTLEVELS, 16
.equ MAXLIGHTSCALE, 48
.equ MAXLIGHTZ, 128

# ABS32 rd, rs : 32-bit absolute value (MININT stays MININT)
.macro ABS32 rd, rs
    sraiw t6, \rs, 31
    xor \rd, \rs, t6
    subw \rd, \rd, t6
.endm

.section .text

# ---------------------------------------------------------------- R_Init
.globl R_Init
R_Init:
    FENTER 1
    call R_InitData
    # -left / -right (side screens): view angle offset, no weapon
    la a0, rm_str_left
    call M_CheckParm
    beqz a0, 1f
    li t0, ANG90
    la t1, viewangleoffset
    sw t0, 0(t1)
1:  la a0, rm_str_right
    call M_CheckParm
    beqz a0, 2f
    li t0, ANG270
    la t1, viewangleoffset
    sw t0, 0(t1)
2:  la t0, screenblocks
    lw a0, 0(t0)
    la t0, detailLevel
    lw a1, 0(t0)
    call R_SetViewSize
    call R_InitLightTables
    call R_InitSkyMap
    call R_InitTranslationTables
    # make the view tables valid right away; the size still counts as changed
    call R_ExecuteSetViewSize
    li t0, 1
    la t1, setsizeneeded
    sw t0, 0(t1)
    FLEAVE 1

# zlight[i][j] (pointers into colormaps)
R_InitLightTables:
    FENTER 5
    li s0, 0                    # i
1:  li s1, 0                    # j
2:  # startmap = (15-i)*2*32/16 = (15-i)*4
    li t0, 15
    subw s2, t0, s0
    slliw s2, s2, 2
    li a0, 160*FRACUNIT
    addiw a1, s1, 1
    slliw a1, a1, 20
    call FixedDiv
    sraiw a0, a0, 12
    srliw t0, a0, 31            # /2 rounding toward zero (C division)
    addw a0, a0, t0
    sraiw a0, a0, 1
    subw t0, s2, a0
    bgez t0, 3f
    li t0, 0
3:  li t1, 31
    ble t0, t1, 4f
    li t0, 31
4:  la t1, colormaps
    ld t1, 0(t1)
    slli t0, t0, 8
    add t0, t0, t1
    slli t2, s0, 7
    add t2, t2, s1
    slli t2, t2, 3
    la t3, zlight
    add t3, t3, t2
    sd t0, 0(t3)
    addiw s1, s1, 1
    li t0, MAXLIGHTZ
    blt s1, t0, 2b
    addiw s0, s0, 1
    li t0, LIGHTLEVELS
    blt s0, t0, 1b
    FLEAVE 5

# ---------------------------------------------------------------- R_SetViewSize(blocks, detail)
.globl R_SetViewSize
R_SetViewSize:
    li t0, 1
    la t1, setsizeneeded
    sw t0, 0(t1)
    la t1, setblocks
    sw a0, 0(t1)
    la t1, setdetail
    sw a1, 0(t1)
    ret

# ---------------------------------------------------------------- R_ExecuteSetViewSize
.globl R_ExecuteSetViewSize
R_ExecuteSetViewSize:
    FENTER 6
    la t0, setsizeneeded
    sw zero, 0(t0)
    la t0, setblocks
    lw t1, 0(t0)
    li t2, 11
    bne t1, t2, 1f
    li s0, SCREENWIDTH          # scaledviewwidth
    li s1, SCREENHEIGHT         # viewheight
    j 2f
1:  slliw s0, t1, 5
    li t2, 168
    mulw s1, t1, t2
    li t2, 10
    divw s1, s1, t2
    andi s1, s1, -8
2:  la t0, scaledviewwidth
    sw s0, 0(t0)
    la t0, viewheight
    sw s1, 0(t0)
    la t0, setdetail
    lw s2, 0(t0)                # detailshift
    la t0, detailshift
    sw s2, 0(t0)
    sraw s3, s0, s2             # viewwidth
    la t0, viewwidth
    sw s3, 0(t0)
    sraiw t1, s1, 1
    la t0, centery
    sw t1, 0(t0)
    slliw t1, t1, 16
    la t0, centeryfrac
    sw t1, 0(t0)
    sraiw t1, s3, 1
    la t0, centerx
    sw t1, 0(t0)
    slliw t1, t1, 16
    la t0, centerxfrac
    sw t1, 0(t0)
    la t0, projection
    sw t1, 0(t0)
    # column functions
    la t0, colfunc
    bnez s2, 3f
    la t1, R_DrawColumn
    sd t1, 0(t0)
    la t0, basecolfunc
    sd t1, 0(t0)
    la t1, R_DrawFuzzColumn
    la t0, fuzzcolfunc
    sd t1, 0(t0)
    la t1, R_DrawTranslatedColumn
    la t0, transcolfunc
    sd t1, 0(t0)
    la t1, R_DrawSpan
    la t0, spanfunc
    sd t1, 0(t0)
    j 4f
3:  la t1, R_DrawColumnLow
    sd t1, 0(t0)
    la t0, basecolfunc
    sd t1, 0(t0)
    la t1, R_DrawFuzzColumnLow
    la t0, fuzzcolfunc
    sd t1, 0(t0)
    la t1, R_DrawTranslatedColumnLow
    la t0, transcolfunc
    sd t1, 0(t0)
    la t1, R_DrawSpanLow
    la t0, spanfunc
    sd t1, 0(t0)
4:  mv a0, s0
    mv a1, s1
    call R_InitBuffer
    call R_InitTextureMapping
    # psprite scales
    slliw t0, s3, 16
    li t1, SCREENWIDTH
    divw t0, t0, t1
    la t2, pspritescale
    sw t0, 0(t2)
    li t0, SCREENWIDTH*FRACUNIT
    divw t0, t0, s3
    la t2, pspriteiscale
    sw t0, 0(t2)
    # screenheightarray
    la t0, screenheightarray
    li t1, 0
5:  sh s1, 0(t0)
    addi t0, t0, 2
    addiw t1, t1, 1
    blt t1, s3, 5b
    # yslope
    li s4, 0
6:  bge s4, s1, 7f
    sraiw t0, s1, 1
    subw t0, s4, t0
    slliw t0, t0, 16
    li t1, FRACUNIT/2
    addw t0, t0, t1
    ABS32 a1, t0
    sllw a0, s3, s2
    sraiw a0, a0, 1
    slliw a0, a0, 16
    call FixedDiv
    la t0, yslope
    slli t1, s4, 2
    add t0, t0, t1
    sw a0, 0(t0)
    addiw s4, s4, 1
    j 6b
7:  # distscale
    li s4, 0
8:  bge s4, s3, 9f
    la t0, xtoviewangle
    slli t1, s4, 2
    add t0, t0, t1
    lw t0, 0(t0)
    srliw t0, t0, 19
    slli t0, t0, 2
    la t1, finecosine
    add t1, t1, t0
    lw t0, 0(t1)
    ABS32 a1, t0
    li a0, FRACUNIT
    call FixedDiv
    la t0, distscale
    slli t1, s4, 2
    add t0, t0, t1
    sw a0, 0(t0)
    addiw s4, s4, 1
    j 8b
9:  # scalelight
    sllw s5, s3, s2             # viewwidth<<detailshift
    li t3, 0                    # i
10: li t4, 0                    # j
11: li t0, 15
    subw t0, t0, t3
    slliw t0, t0, 2             # startmap
    li t1, SCREENWIDTH
    mulw t1, t1, t4
    divw t1, t1, s5
    sraiw t1, t1, 1
    subw t0, t0, t1
    bgez t0, 12f
    li t0, 0
12: li t1, 31
    ble t0, t1, 13f
    li t0, 31
13: la t1, colormaps
    ld t1, 0(t1)
    slli t0, t0, 8
    add t0, t0, t1
    li t1, MAXLIGHTSCALE
    mulw t2, t3, t1
    addw t2, t2, t4
    slli t2, t2, 3
    la t5, scalelight
    add t5, t5, t2
    sd t0, 0(t5)
    addiw t4, t4, 1
    blt t4, t1, 11b
    addiw t3, t3, 1
    li t1, LIGHTLEVELS
    blt t3, t1, 10b
    FLEAVE 6

# R_InitTextureMapping: viewangletox, xtoviewangle, clipangle (spec 09 §3.1)
R_InitTextureMapping:
    FENTER 6
    la t0, centerxfrac
    lw s0, 0(t0)                # centerxfrac
    la t0, viewwidth
    lw s1, 0(t0)                # viewwidth
    la t0, finetangent
    li t1, 3072*4
    add t0, t0, t1
    lw a1, 0(t0)
    mv a0, s0
    call FixedDiv
    mv s2, a0                   # focallength
    la t0, finetangent
    la t1, viewangletox
    li t2, 0
    li t3, 2*FRACUNIT
    li t4, -2*FRACUNIT
    addiw t5, s1, 1             # viewwidth+1
1:  lw a0, 0(t0)
    ble a0, t3, 2f
    li a0, -1
    j 5f
2:  bge a0, t4, 3f
    mv a0, t5
    j 5f
3:  FIXMUL a0, a0, s2
    subw a0, s0, a0
    li a1, FRACUNIT-1
    addw a0, a0, a1
    sraiw a0, a0, 16
    li a1, -1
    bge a0, a1, 4f
    li a0, -1
    j 5f
4:  ble a0, t5, 5f
    mv a0, t5
5:  sw a0, 0(t1)
    addi t0, t0, 4
    addi t1, t1, 4
    addiw t2, t2, 1
    li a2, 4096
    blt t2, a2, 1b
    # xtoviewangle[x] for x = 0..viewwidth
    li t2, 0                    # x
    la t1, viewangletox
6:  li t3, 0                    # i
7:  slli a0, t3, 2
    add a0, a0, t1
    lw a0, 0(a0)
    ble a0, t2, 8f
    addiw t3, t3, 1
    j 7b
8:  slliw a0, t3, 19
    li a1, ANG90
    subw a0, a0, a1
    la a1, xtoviewangle
    slli a2, t2, 2
    add a1, a1, a2
    sw a0, 0(a1)
    addiw t2, t2, 1
    ble t2, s1, 6b
    # take out the fencepost values
    li t2, 0
9:  slli a0, t2, 2
    add a0, a0, t1
    lw a1, 0(a0)
    li a2, -1
    bne a1, a2, 10f
    sw zero, 0(a0)
    j 11f
10: bne a1, t5, 11f
    sw s1, 0(a0)
11: addiw t2, t2, 1
    li a2, 4096
    blt t2, a2, 9b
    la t0, xtoviewangle
    lw t0, 0(t0)
    la t1, clipangle
    sw t0, 0(t1)
    FLEAVE 6

# ---------------------------------------------------------------- geometry helpers
# R_PointToAngle(x, y) -> angle from the eye
.globl R_PointToAngle
R_PointToAngle:
    mv a2, a0
    mv a3, a1
    la t0, viewx
    lw a0, 0(t0)
    la t0, viewy
    lw a1, 0(t0)
    tail R_PointToAngle2

# R_PointToDist(x, y) -> distance for drawing walls (spec 02 §7)
.globl R_PointToDist
R_PointToDist:
    FENTER 2
    la t0, viewx
    lw t0, 0(t0)
    subw a0, a0, t0
    ABS32 s0, a0                # dx
    la t0, viewy
    lw t0, 0(t0)
    subw a1, a1, t0
    ABS32 s1, a1                # dy
    or t0, s0, s1
    bnez t0, 1f
    li a0, 0
    FLEAVE 2
1:  ble s1, s0, 2f
    mv t0, s0
    mv s0, s1
    mv s1, t0
2:  mv a0, s1
    mv a1, s0
    call FixedDiv
    sraiw a0, a0, 5
    slli a0, a0, 2
    la t0, tantoangle
    add t0, t0, a0
    lw t0, 0(t0)
    li t1, ANG90
    addw t0, t0, t1
    srliw t0, t0, 19
    slli t0, t0, 2
    la t1, finesine
    add t1, t1, t0
    lw a1, 0(t1)
    mv a0, s0
    call FixedDiv
    FLEAVE 2

# R_ScaleFromGlobalAngle(visangle) -> scale (spec 09 §5.2); uses rw_normalangle, rw_distance
.globl R_ScaleFromGlobalAngle
R_ScaleFromGlobalAngle:
    la t0, viewangle
    lw t0, 0(t0)
    li t1, ANG90
    addw t2, t1, a0
    subw t2, t2, t0             # anglea
    la t0, rw_normalangle
    lw t0, 0(t0)
    addw t3, t1, a0
    subw t3, t3, t0             # angleb
    la t4, finesine
    srliw t2, t2, 19
    slli t2, t2, 2
    add t2, t2, t4
    lw t2, 0(t2)                # sinea
    srliw t3, t3, 19
    slli t3, t3, 2
    add t3, t3, t4
    lw t3, 0(t3)                # sineb
    la t0, projection
    lw t0, 0(t0)
    FIXMUL t0, t0, t3
    la t1, detailshift
    lw t1, 0(t1)
    sllw a0, t0, t1             # num
    la t0, rw_distance
    lw t0, 0(t0)
    FIXMUL a1, t0, t2           # den
    sraiw t0, a0, 16
    ble a1, t0, 2f
    addi sp, sp, -16
    sd ra, 0(sp)
    call FixedDiv
    ld ra, 0(sp)
    addi sp, sp, 16
    li t0, 64*FRACUNIT
    bgt a0, t0, 2f
    li t0, 256
    bge a0, t0, 1f
    li a0, 256
1:  ret
2:  li a0, 64*FRACUNIT
    ret

# R_PointOnSideL(x, y, p) : p -> 4 words {x, y, dx, dy}; returns 0 front (right) / 1 back
.globl R_PointOnSideL
R_PointOnSideL:
    lw t0, 0(a2)                # lx
    lw t1, 4(a2)                # ly
    lw t2, 8(a2)                # ldx
    lw t3, 12(a2)               # ldy
# R_PointOnSideV: a0 x, a1 y, t0 lx, t1 ly, t2 ldx, t3 ldy
R_PointOnSideV:
    bnez t2, 2f
    bgt a0, t0, 1f
    sgt a0, t3, zero
    ret
1:  slt a0, t3, zero
    ret
2:  bnez t3, 4f
    bgt a1, t1, 3f
    slt a0, t2, zero
    ret
3:  sgt a0, t2, zero
    ret
4:  subw a0, a0, t0             # dx
    subw a1, a1, t1             # dy
    xor t4, t3, t2
    xor t4, t4, a0
    xor t4, t4, a1
    bgez t4, 6f
    xor t4, t3, a0
    sltz a0, t4
    ret
6:  sraiw t3, t3, 16
    FIXMUL t4, t3, a0           # left
    sraiw t2, t2, 16
    FIXMUL t5, a1, t2           # right
    slt a0, t5, t4
    xori a0, a0, 1
    ret

# R_PointOnSegSide(x, y, seg)
.globl R_PointOnSegSide
R_PointOnSegSide:
    ld t4, SG_V1(a2)
    ld t5, SG_V2(a2)
    lw t0, VX_X(t4)
    lw t1, VX_Y(t4)
    lw t2, VX_X(t5)
    lw t3, VX_Y(t5)
    subw t2, t2, t0
    subw t3, t3, t1
    j R_PointOnSideV

# ---------------------------------------------------------------- R_RenderPlayerView(player)
.globl R_RenderPlayerView
R_RenderPlayerView:
    FENTER 2
    mv s0, a0
    la t0, viewplayer
    sd a0, 0(t0)
    ld t1, PL_MO(a0)
    lw t2, MO_X(t1)
    la t0, viewx
    sw t2, 0(t0)
    lw t2, MO_Y(t1)
    la t0, viewy
    sw t2, 0(t0)
    lw t2, MO_ANGLE(t1)
    la t0, viewangleoffset
    lw t3, 0(t0)
    addw t2, t2, t3
    la t0, viewangle
    sw t2, 0(t0)
    srliw t2, t2, 19
    slli t2, t2, 2
    la t3, finesine
    add t3, t3, t2
    lw t4, 0(t3)
    la t0, viewsin
    sw t4, 0(t0)
    li t4, 2048*4
    add t3, t3, t4
    lw t4, 0(t3)
    la t0, viewcos
    sw t4, 0(t0)
    lw t2, PL_EXTRALIGHT(a0)
    la t0, extralight
    sw t2, 0(t0)
    lw t2, PL_VIEWZ(a0)
    la t0, viewz
    sw t2, 0(t0)
    lw t2, PL_FIXEDCOLORMAP(a0)
    la t0, fixedcolormap
    beqz t2, 2f
    la t3, colormaps
    ld t3, 0(t3)
    slli t2, t2, 8
    add t2, t2, t3
    sd t2, 0(t0)
    la t3, scalelightfixed
    li t4, MAXLIGHTSCALE
1:  sd t2, 0(t3)
    addi t3, t3, 8
    addi t4, t4, -1
    bnez t4, 1b
    la t3, scalelightfixed
    la t0, walllights
    sd t3, 0(t0)
    j 3f
2:  sd zero, 0(t0)
3:  la t0, validcount
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    call R_ClearClipSegs
    call R_ClearDrawSegs
    call R_ClearPlanes
    call R_ClearSprites
    la t0, numnodes
    lw a0, 0(t0)
    addiw a0, a0, -1
    call R_RenderBSPNode
    call R_DrawPlanes
    call R_DrawMasked
    FLEAVE 2

.section .rodata
rm_str_left: .asciz "-left"
rm_str_right: .asciz "-right"

.section .data
.balign 8
.globl viewangleoffset
viewangleoffset: .word 0
.globl setsizeneeded
setsizeneeded: .word 0
.globl setblocks
setblocks: .word 9
.globl setdetail
setdetail: .word 0

.section .bss
.balign 8
.globl viewplayer
viewplayer: .dword 0
.globl fixedcolormap
fixedcolormap: .dword 0
.globl walllights
walllights: .dword 0
.globl viewx
viewx: .word 0
.globl viewy
viewy: .word 0
.globl viewz
viewz: .word 0
.globl viewangle
viewangle: .word 0
.globl viewsin
viewsin: .word 0
.globl viewcos
viewcos: .word 0
.globl extralight
extralight: .word 0
.globl centerx
centerx: .word 0
.globl centery
centery: .word 0
.globl centerxfrac
centerxfrac: .word 0
.globl centeryfrac
centeryfrac: .word 0
.globl projection
projection: .word 0
.globl viewwidth
viewwidth: .word 0
.globl viewheight
viewheight: .word 0
.globl scaledviewwidth
scaledviewwidth: .word 0
.globl detailshift
detailshift: .word 0
.globl clipangle
clipangle: .word 0
.globl pspritescale
pspritescale: .word 0
.globl pspriteiscale
pspriteiscale: .word 0
.globl rw_normalangle
rw_normalangle: .word 0
.globl rw_distance
rw_distance: .word 0
.balign 8
.globl colfunc
colfunc: .dword 0
.globl basecolfunc
basecolfunc: .dword 0
.globl fuzzcolfunc
fuzzcolfunc: .dword 0
.globl transcolfunc
transcolfunc: .dword 0
.globl spanfunc
spanfunc: .dword 0
.globl scalelight
scalelight: .space LIGHTLEVELS*MAXLIGHTSCALE*8
.globl scalelightfixed
scalelightfixed: .space MAXLIGHTSCALE*8
.globl zlight
zlight: .space LIGHTLEVELS*MAXLIGHTZ*8
.globl viewangletox
viewangletox: .space 4096*4
.globl xtoviewangle
xtoviewangle: .space (SCREENWIDTH+1)*4
.globl yslope
yslope: .space SCREENHEIGHT*4
.globl distscale
distscale: .space SCREENWIDTH*4
.globl screenheightarray
screenheightarray: .space SCREENWIDTH*2

.section .data
.balign 8
.globl negonearray
negonearray: .fill SCREENWIDTH, 2, -1
