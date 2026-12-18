# r_plane.s - floors, ceilings and sky surfaces (spec 09 §6, §15)
.include "defs.inc"

.equ MAXVISPLANES, 128
.equ MAXOPENINGS, SCREENWIDTH*64
.equ VP_HEIGHT, 0
.equ VP_PICNUM, 4
.equ VP_LIGHT, 8
.equ VP_MINX, 12
.equ VP_MAXX, 16
.equ VP_TOP, 24             # top[-1] (pad) at 23, top[320] (pad) at 344
.equ VP_BOTTOM, 346         # bottom[-1] at 345, bottom[320] at 666
.equ SIZEOF_VISPLANE, 672

.section .text

.globl R_ClearPlanes
R_ClearPlanes:
    FENTER 1
    la t0, viewwidth
    lw t0, 0(t0)
    la t1, viewheight
    lw t1, 0(t1)
    la t2, floorclip
    la t3, ceilingclip
    li t4, -1
1:  blez t0, 2f
    sh t1, 0(t2)
    sh t4, 0(t3)
    addi t2, t2, 2
    addi t3, t3, 2
    addi t0, t0, -1
    j 1b
2:  la t0, visplanes
    la t1, lastvisplane
    sd t0, 0(t1)
    la t0, openings
    la t1, lastopening
    sd t0, 0(t1)
    # base scales for the angle 90 degrees to the left of the view
    la t0, viewangle
    lw t0, 0(t0)
    li t1, ANG90
    subw t0, t0, t1
    srliw s0, t0, 19
    slli s0, s0, 2
    la t0, finecosine
    add t0, t0, s0
    lw a0, 0(t0)
    la t1, centerxfrac
    lw a1, 0(t1)
    call FixedDiv
    la t0, basexscale
    sw a0, 0(t0)
    la t0, finesine
    add t0, t0, s0
    lw a0, 0(t0)
    la t1, centerxfrac
    lw a1, 0(t1)
    call FixedDiv
    negw a0, a0
    la t0, baseyscale
    sw a0, 0(t0)
    FLEAVE 1

# R_FindPlane(height, picnum, lightlevel) -> visplane
.globl R_FindPlane
R_FindPlane:
    la t0, skyflatnum
    lw t0, 0(t0)
    bne a1, t0, 1f
    li a0, 0
    li a2, 0
1:  la t0, visplanes
    la t1, lastvisplane
    ld t1, 0(t1)
2:  bgeu t0, t1, 4f
    lw t2, VP_HEIGHT(t0)
    bne t2, a0, 3f
    lw t2, VP_PICNUM(t0)
    bne t2, a1, 3f
    lw t2, VP_LIGHT(t0)
    bne t2, a2, 3f
    mv a0, t0
    ret
3:  addi t0, t0, SIZEOF_VISPLANE
    j 2b
4:  la t2, visplanes + MAXVISPLANES*SIZEOF_VISPLANE
    bltu t0, t2, 5f
    FATAL "R_FindPlane: no more visplanes"
5:  addi t2, t0, SIZEOF_VISPLANE
    la t3, lastvisplane
    sd t2, 0(t3)
    sw a0, VP_HEIGHT(t0)
    sw a1, VP_PICNUM(t0)
    sw a2, VP_LIGHT(t0)
    li t2, SCREENWIDTH
    sw t2, VP_MINX(t0)
    li t2, -1
    sw t2, VP_MAXX(t0)
    addi sp, sp, -16
    sd ra, 0(sp)
    sd t0, 8(sp)
    addi a0, t0, VP_TOP
    li a1, 0xff
    li a2, SCREENWIDTH
    call memset
    ld a0, 8(sp)
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

# R_CheckPlane(pl, start, stop) -> visplane
.globl R_CheckPlane
R_CheckPlane:
    lw t0, VP_MINX(a0)
    lw t1, VP_MAXX(a0)
    # intrl/unionl
    bge a1, t0, 1f
    mv t2, t0                   # intrl
    mv t3, a1                   # unionl
    j 2f
1:  mv t3, t0
    mv t2, a1
2:  ble a2, t1, 3f
    mv t4, t1                   # intrh
    mv t5, a2                   # unionh
    j 4f
3:  mv t5, t1
    mv t4, a2
4:  addi t6, a0, VP_TOP
5:  bgt t2, t4, 7f
    add a3, t6, t2
    lbu a3, 0(a3)
    li a4, 0xff
    bne a3, a4, 8f
    addiw t2, t2, 1
    j 5b
7:  sw t3, VP_MINX(a0)
    sw t5, VP_MAXX(a0)
    ret
8:  # make a new visplane with the same properties
    la t0, lastvisplane
    ld t1, 0(t0)
    la t2, visplanes + MAXVISPLANES*SIZEOF_VISPLANE
    bltu t1, t2, 9f
    FATAL "R_FindPlane: no more visplanes"
9:  addi t2, t1, SIZEOF_VISPLANE
    sd t2, 0(t0)
    lw t2, VP_HEIGHT(a0)
    sw t2, VP_HEIGHT(t1)
    lw t2, VP_PICNUM(a0)
    sw t2, VP_PICNUM(t1)
    lw t2, VP_LIGHT(a0)
    sw t2, VP_LIGHT(t1)
    sw a1, VP_MINX(t1)
    sw a2, VP_MAXX(t1)
    addi sp, sp, -16
    sd ra, 0(sp)
    sd t1, 8(sp)
    addi a0, t1, VP_TOP
    li a1, 0xff
    li a2, SCREENWIDTH
    call memset
    ld a0, 8(sp)
    ld ra, 0(sp)
    addi sp, sp, 16
    ret

# rp_MapPlane(y, x1, x2): one run of a floor or ceiling
rp_MapPlane:
    li t0, SCREENHEIGHT
    bgeu a0, t0, 90f
    la t0, planeheight
    lw t0, 0(t0)
    la t1, yslope
    slli t2, a0, 2
    add t1, t1, t2
    lw t1, 0(t1)
    FIXMUL t0, t0, t1           # distance
    la t1, basexscale
    lw t1, 0(t1)
    FIXMUL t1, t0, t1           # xstep
    la t2, baseyscale
    lw t2, 0(t2)
    FIXMUL t2, t0, t2           # ystep
    la t3, distscale
    slli t4, a1, 2
    add t3, t3, t4
    lw t3, 0(t3)
    FIXMUL t3, t0, t3           # length
    la t4, xtoviewangle
    slli t5, a1, 2
    add t4, t4, t5
    lw t4, 0(t4)
    la t5, viewangle
    lw t5, 0(t5)
    addw t4, t4, t5
    srliw t4, t4, 19
    slli t4, t4, 2
    la t5, finesine
    add t5, t5, t4
    lw t6, 0(t5)                # sine
    li a3, 2048*4
    add t5, t5, a3
    lw t5, 0(t5)                # cosine
    FIXMUL t5, t5, t3
    la a3, viewx
    lw a3, 0(a3)
    addw a5, a3, t5             # xfrac
    FIXMUL t6, t6, t3
    la a3, viewy
    lw a3, 0(a3)
    negw a3, a3
    subw a6, a3, t6             # yfrac
    # light table
    la a4, fixedcolormap
    ld a4, 0(a4)
    bnez a4, 1f
    srliw t3, t0, 20
    li t4, 127
    bleu t3, t4, 2f
    mv t3, t4
2:  la a4, planezlight
    ld a4, 0(a4)
    slli t3, t3, 3
    add a4, a4, t3
    ld a4, 0(a4)
1:  # pack position and step
    slliw a5, a5, 10
    srliw a5, a5, 16
    slliw a5, a5, 16
    sraiw a6, a6, 6
    slli a6, a6, 48
    srli a6, a6, 48
    or a5, a5, a6
    sext.w a5, a5
    slliw t1, t1, 10
    srliw t1, t1, 16
    slliw t1, t1, 16
    sraiw t2, t2, 6
    slli t2, t2, 48
    srli t2, t2, 48
    or a6, t1, t2
    sext.w a6, a6
    la a3, ds_source
    ld a3, 0(a3)
    la t0, spanfunc
    ld t0, 0(t0)
    jr t0                       # tail call
90: mv a3, a0
    la a0, rp_msg_map
    call I_Error

# R_DrawPlanes: all surfaces in the order of creation
.globl R_DrawPlanes
R_DrawPlanes:
    FENTER 9
    la t0, lastopening
    ld t0, 0(t0)
    la t1, openings
    sub t0, t0, t1
    srai t0, t0, 1
    li t1, MAXOPENINGS
    ble t0, t1, 1f
    FATAL "R_DrawPlanes: opening overflow"
1:  la s0, visplanes
2:  la t0, lastvisplane
    ld t0, 0(t0)
    bgeu s0, t0, 99f
    lw s1, VP_MINX(s0)
    lw s2, VP_MAXX(s0)
    bgt s1, s2, 50f
    lw t0, VP_PICNUM(s0)
    la t1, skyflatnum
    lw t1, 0(t1)
    bne t0, t1, 20f
    # sky
    la t0, pspriteiscale
    lw s3, 0(t0)
    la t0, detailshift
    lw t0, 0(t0)
    sraw s3, s3, t0             # iscale
3:  bgt s1, s2, 50f
    add t0, s0, s1
    lbu s4, VP_TOP(t0)
    lbu s5, VP_BOTTOM(t0)
    bgt s4, s5, 4f
    la t0, xtoviewangle
    slli t1, s1, 2
    add t0, t0, t1
    lw a1, 0(t0)
    la t0, viewangle
    lw t0, 0(t0)
    addw a1, a1, t0
    srliw a1, a1, 22
    la t0, skytexture
    lw a0, 0(t0)
    call R_GetColumn
    mv a3, a0
    mv a0, s1
    mv a1, s4
    mv a2, s5
    la a4, colormaps
    ld a4, 0(a4)
    la a5, skytexturemid
    lw a5, 0(a5)
    mv a6, s3
    la t0, colfunc
    ld t0, 0(t0)
    jalr t0
4:  addiw s1, s1, 1
    j 3b
20: # flat
    la t1, flattranslation
    ld t1, 0(t1)
    slli t0, t0, 2
    add t1, t1, t0
    lw t0, 0(t1)
    la t1, firstflat
    lw t1, 0(t1)
    addw t0, t0, t1
    la t1, lumpinfo
    ld t1, 0(t1)
    li t2, SIZEOF_LUMPINFO
    mul t0, t0, t2
    add t1, t1, t0
    ld t1, LI_DATA(t1)
    la t0, ds_source
    sd t1, 0(t0)
    lw t0, VP_HEIGHT(s0)
    la t1, viewz
    lw t1, 0(t1)
    subw t0, t0, t1
    sraiw t1, t0, 31
    xor t0, t0, t1
    subw t0, t0, t1
    la t1, planeheight
    sw t0, 0(t1)
    lw t0, VP_LIGHT(s0)
    sraiw t0, t0, 4
    la t1, extralight
    lw t1, 0(t1)
    addw t0, t0, t1
    bgez t0, 21f
    li t0, 0
21: li t1, 15
    ble t0, t1, 22f
    mv t0, t1
22: slli t0, t0, 10             # *128*8
    la t1, zlight
    add t0, t0, t1
    la t1, planezlight
    sd t0, 0(t1)
    li t0, 0xff
    add t1, s0, s2
    sb t0, VP_TOP+1(t1)
    add t1, s0, s1
    sb t0, VP_TOP-1(t1)
    addiw s2, s2, 1             # stop
    # make spans: x = s1 .. s2
23: bgt s1, s2, 50f
    add t0, s0, s1
    lbu s3, VP_TOP-1(t0)        # t1
    lbu s4, VP_BOTTOM-1(t0)     # b1
    lbu s5, VP_TOP(t0)          # t2
    lbu s6, VP_BOTTOM(t0)       # b2
    addiw s7, s1, -1            # x-1
30: bge s3, s5, 31f
    bgt s3, s4, 31f
    mv a0, s3
    la t0, rp_spanstart
    slli t1, s3, 2
    add t0, t0, t1
    lw a1, 0(t0)
    mv a2, s7
    call rp_MapPlane
    addiw s3, s3, 1
    j 30b
31: ble s4, s6, 32f
    blt s4, s3, 32f
    mv a0, s4
    la t0, rp_spanstart
    slli t1, s4, 2
    add t0, t0, t1
    lw a1, 0(t0)
    mv a2, s7
    call rp_MapPlane
    addiw s4, s4, -1
    j 31b
32: la t2, rp_spanstart
33: bge s5, s3, 34f
    bgt s5, s6, 34f
    slli t1, s5, 2
    add t1, t1, t2
    sw s1, 0(t1)
    addiw s5, s5, 1
    j 33b
34: ble s6, s4, 35f
    blt s6, s5, 35f
    slli t1, s6, 2
    add t1, t1, t2
    sw s1, 0(t1)
    addiw s6, s6, -1
    j 34b
35: addiw s1, s1, 1
    j 23b
50: addi s0, s0, SIZEOF_VISPLANE
    j 2b
99: FLEAVE 9

.section .rodata
rp_msg_map: .asciz "R_MapPlane: %d, %d to %d"

.section .bss
.balign 8
.globl floorplane
floorplane: .dword 0
.globl ceilingplane
ceilingplane: .dword 0
.globl lastvisplane
lastvisplane: .dword 0
.globl lastopening
lastopening: .dword 0
planezlight: .dword 0
ds_source: .dword 0
planeheight: .word 0
.globl basexscale
basexscale: .word 0
.globl baseyscale
baseyscale: .word 0
.balign 8
rp_spanstart: .space 256*4
.globl floorclip
floorclip: .space SCREENWIDTH*2
.globl ceilingclip
ceilingclip: .space SCREENWIDTH*2
.balign 16
visplanes: .space (MAXVISPLANES+1)*SIZEOF_VISPLANE
.balign 16
.globl openings
openings: .space 256*SCREENWIDTH*3*2+4096
