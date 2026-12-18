// p_ceilng.S - chapter 08 §7: ceilings, crushers and the list of ceilings.
.include "doom.inc"

.equ CEILSPEED, FRACUNIT
.equ MAXCEILINGS, 30
// ceiling types (§7.1)
.equ CT_LOWERTOFLOOR, 0
.equ CT_RAISETOHIGHEST, 1
.equ CT_LOWERANDCRUSH, 2
.equ CT_CRUSHANDRAISE, 3
.equ CT_FASTCRUSH, 4
.equ CT_SILENTCRUSH, 5

.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

// ---------------------------------------------------------------- §7.2 a ceiling's turn
func T_MoveCeiling
    fenter
    mov  x19, x0
    ldr  x20, [x19, #CL_SECTOR]
    ldr  w22, [x19, #CL_TYPE]
    ldr  w9, [x19, #CL_DIRECTION]
    cmp  w9, #1
    b.eq .Lmc_up
    cmn  w9, #1
    b.eq .Lmc_down
    b    .Lmc_ret
.Lmc_up:
    mov  x0, x20
    ldr  w1, [x19, #CL_SPEED]
    ldr  w2, [x19, #CL_TOPHEIGHT]
    mov  w3, #0
    mov  w4, #1
    mov  w5, #1
    bl   T_MovePlane
    mov  w21, w0
    bl   .Lmc_stnmov
    cmp  w21, #2
    b.ne .Lmc_ret
    cmp  w22, #CT_RAISETOHIGHEST
    b.ne 1f
    mov  x0, x19
    bl   .Lmc_remove
    b    .Lmc_ret
1:  cmp  w22, #CT_SILENTCRUSH
    b.ne 2f
    bl   .Lmc_pstop
    b    3f
2:  cmp  w22, #CT_FASTCRUSH
    b.eq 3f
    cmp  w22, #CT_CRUSHANDRAISE
    b.ne .Lmc_ret
3:  mov  w9, #-1
    str  w9, [x19, #CL_DIRECTION]
    b    .Lmc_ret
.Lmc_down:
    mov  x0, x20
    ldr  w1, [x19, #CL_SPEED]
    ldr  w2, [x19, #CL_BOTTOMHEIGHT]
    ldr  w3, [x19, #CL_CRUSH]
    mov  w4, #1
    mov  w5, #-1
    bl   T_MovePlane
    mov  w21, w0
    bl   .Lmc_stnmov
    cmp  w21, #2
    b.ne 5f
    cmp  w22, #CT_SILENTCRUSH
    b.ne 1f
    bl   .Lmc_pstop
    b    2f
1:  cmp  w22, #CT_CRUSHANDRAISE
    b.ne 3f
2:  mov  w9, #CEILSPEED
    str  w9, [x19, #CL_SPEED]
    b    4f
3:  cmp  w22, #CT_FASTCRUSH
    b.eq 4f
    cmp  w22, #CT_LOWERANDCRUSH
    b.eq 6f
    cmp  w22, #CT_LOWERTOFLOOR
    b.ne .Lmc_ret
6:  mov  x0, x19
    bl   .Lmc_remove
    b    .Lmc_ret
4:  mov  w9, #1
    str  w9, [x19, #CL_DIRECTION]
    b    .Lmc_ret
5:  cmp  w21, #1
    b.ne .Lmc_ret
    cmp  w22, #CT_SILENTCRUSH
    b.eq 7f
    cmp  w22, #CT_CRUSHANDRAISE
    b.eq 7f
    cmp  w22, #CT_LOWERANDCRUSH
    b.ne .Lmc_ret
7:  mov  w9, #CEILSPEED/8
    str  w9, [x19, #CL_SPEED]
.Lmc_ret:
    fexit

// every 8th tic, all types except 5: stnmov  (x19 ceiling, x20 sector, w22 type)
.Lmc_stnmov:
    ldrw w9, leveltime
    tst  w9, #7
    b.ne 1f
    cmp  w22, #CT_SILENTCRUSH
    b.eq 1f
    add  x0, x20, #SEC_SOUNDORG
    mov  w1, #sfx_stnmov
    b    S_StartSound
1:  ret
.Lmc_pstop:
    add  x0, x20, #SEC_SOUNDORG
    mov  w1, #sfx_pstop
    b    S_StartSound

// P_RemoveActiveCeiling (x0 ceiling): only a listed ceiling ends
.Lmc_remove:
    adrl x9, activeceilings
    mov  w10, #MAXCEILINGS
1:  ldr  x11, [x9]
    cmp  x11, x0
    b.eq 2f
    add  x9, x9, #8
    subs w10, w10, #1
    b.ne 1b
    ret
2:  ldr  x11, [x0, #CL_SECTOR]
    str  xzr, [x11, #SEC_SPECIALDATA]
    str  xzr, [x9]
    b    P_RemoveThinker

// ---------------------------------------------------------------- §7.1 start ceilings
// EV_DoCeiling(x0 line, w1 type) -> w0
func EV_DoCeiling
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, #-1
    mov  w22, #0
    // resume paused ceilings with the tag for types 3, 4, 5 (§7.3)
    cmp  w20, #CT_CRUSHANDRAISE
    b.lt 3f
    ldrsh w9, [x19, #LN_TAG]
    adrl x10, activeceilings
    mov  w11, #MAXCEILINGS
    adrl x15, T_MoveCeiling
1:  ldr  x12, [x10], #8
    cbz  x12, 2f
    ldr  w13, [x12, #CL_TAG]
    cmp  w13, w9
    b.ne 2f
    ldr  w13, [x12, #CL_DIRECTION]
    cbnz w13, 2f
    ldr  w13, [x12, #CL_OLDDIRECTION]
    str  w13, [x12, #CL_DIRECTION]
    str  x15, [x12, #TH_FUNC]
2:  subs w11, w11, #1
    b.ne 1b
3:
.Ldc_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Ldc_done
    mov  w21, w0
    SECPTR x23, w21
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Ldc_loop
    mov  w22, #1
    mov  x0, #CEILING_SIZE
    bl   Z_LevelMalloc
    mov  x24, x0
    bl   P_AddThinker
    str  x24, [x23, #SEC_SPECIALDATA]
    adrl x9, T_MoveCeiling
    str  x9, [x24, #TH_FUNC]
    str  x23, [x24, #CL_SECTOR]
    str  wzr, [x24, #CL_CRUSH]
    ldr  w10, [x23, #SEC_FLOORHEIGHT]
    ldr  w11, [x23, #SEC_CEILINGHEIGHT]
    mov  w12, #8*FRACUNIT
    mov  w13, #-1
    mov  w14, #1
    mov  w15, #CEILSPEED
    cmp  w20, #CT_FASTCRUSH
    b.ne 1f
    str  w14, [x24, #CL_CRUSH]
    str  w11, [x24, #CL_TOPHEIGHT]
    add  w10, w10, w12
    str  w10, [x24, #CL_BOTTOMHEIGHT]
    str  w13, [x24, #CL_DIRECTION]
    mov  w15, #CEILSPEED*2
    str  w15, [x24, #CL_SPEED]
    b    .Ldc_fin
1:  cmp  w20, #CT_CRUSHANDRAISE
    b.eq 2f
    cmp  w20, #CT_SILENTCRUSH
    b.ne 3f
2:  str  w14, [x24, #CL_CRUSH]
    str  w11, [x24, #CL_TOPHEIGHT]
    add  w10, w10, w12
    b    4f
3:  cmp  w20, #CT_LOWERANDCRUSH
    b.ne 5f
    add  w10, w10, w12
    b    4f
5:  cmp  w20, #CT_LOWERTOFLOOR
    b.ne 6f
4:  str  w10, [x24, #CL_BOTTOMHEIGHT]
    str  w13, [x24, #CL_DIRECTION]
    str  w15, [x24, #CL_SPEED]
    b    .Ldc_fin
6:  cmp  w20, #CT_RAISETOHIGHEST
    b.ne .Ldc_fin
    mov  x0, x23
    bl   P_FindHighestCeilingSurrounding
    str  w0, [x24, #CL_TOPHEIGHT]
    mov  w9, #1
    str  w9, [x24, #CL_DIRECTION]
    mov  w9, #CEILSPEED
    str  w9, [x24, #CL_SPEED]
.Ldc_fin:
    ldrsh w9, [x23, #SEC_TAG]
    str  w9, [x24, #CL_TAG]
    str  w20, [x24, #CL_TYPE]
    mov  x0, x24
    bl   P_AddActiveCeiling
    b    .Ldc_loop
.Ldc_done:
    mov  w0, w22
    fexit

// P_AddActiveCeiling(x0 ceiling): first free place of 30; not listed if full
func P_AddActiveCeiling
    adrl x9, activeceilings
    mov  w10, #MAXCEILINGS
1:  ldr  x11, [x9]
    cbz  x11, 2f
    add  x9, x9, #8
    subs w10, w10, #1
    b.ne 1b
    ret
2:  str  x0, [x9]
    ret

// EV_CeilingCrushStop(x0 line) -> w0 : pause (57, 74)
func EV_CeilingCrushStop
    ldrsh w9, [x0, #LN_TAG]
    mov  w0, #0
    adrl x10, activeceilings
    mov  w11, #MAXCEILINGS
1:  ldr  x12, [x10], #8
    cbz  x12, 2f
    ldr  w13, [x12, #CL_TAG]
    cmp  w13, w9
    b.ne 2f
    ldr  w13, [x12, #CL_DIRECTION]
    cbz  w13, 2f
    str  w13, [x12, #CL_OLDDIRECTION]
    str  xzr, [x12, #TH_FUNC]
    str  wzr, [x12, #CL_DIRECTION]
    mov  w0, #1
2:  subs w11, w11, #1
    b.ne 1b
    ret

    .bss
    .balign 8
.global activeceilings
activeceilings: .space MAXCEILINGS*8
