// p_plats.S - chapter 08 §8: lifts and the list of lifts.
.include "doom.inc"

.equ PLATSPEED, FRACUNIT
.equ PLATWAIT, 3
.equ MAXPLATS, 30
// lift types (§8.1)
.equ PT_PERPETUAL, 0
.equ PT_DOWNWAITUP, 1
.equ PT_RAISECHANGE, 2
.equ PT_RAISENEARESTCHANGE, 3
.equ PT_BLAZEDWUS, 4
// phases
.equ PS_UP, 0
.equ PS_DOWN, 1
.equ PS_WAITING, 2
.equ PS_STASIS, 3

.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

.macro SECSOUND xs, sfx
    add  x0, \xs, #SEC_SOUNDORG
    mov  w1, #\sfx
    bl   S_StartSound
.endm

// ---------------------------------------------------------------- §8.2 a lift's turn
func T_PlatRaise
    fenter
    mov  x19, x0
    ldr  x20, [x19, #PT_SECTOR]
    ldr  w22, [x19, #PT_TYPE]
    ldr  w9, [x19, #PT_STATUS]
    cmp  w9, #PS_UP
    b.eq .Lpr_up
    cmp  w9, #PS_DOWN
    b.eq .Lpr_down
    cmp  w9, #PS_WAITING
    b.eq .Lpr_wait
    b    .Lpr_ret
.Lpr_up:
    mov  x0, x20
    ldr  w1, [x19, #PT_SPEED]
    ldr  w2, [x19, #PT_HIGH]
    ldr  w3, [x19, #PT_CRUSH]
    mov  w4, #0
    mov  w5, #1
    bl   T_MovePlane
    mov  w21, w0
    cmp  w22, #PT_RAISECHANGE
    b.eq 1f
    cmp  w22, #PT_RAISENEARESTCHANGE
    b.ne 2f
1:  ldrw w9, leveltime
    tst  w9, #7
    b.ne 2f
    SECSOUND x20, sfx_stnmov
2:  cmp  w21, #1
    b.ne 3f
    ldr  w9, [x19, #PT_CRUSH]
    cbnz w9, 3f
    // blocked: down again
    ldr  w9, [x19, #PT_WAIT]
    str  w9, [x19, #PT_COUNT]
    mov  w9, #PS_DOWN
    str  w9, [x19, #PT_STATUS]
    SECSOUND x20, sfx_pstart
    b    .Lpr_ret
3:  cmp  w21, #2
    b.ne .Lpr_ret
    ldr  w9, [x19, #PT_WAIT]
    str  w9, [x19, #PT_COUNT]
    mov  w9, #PS_WAITING
    str  w9, [x19, #PT_STATUS]
    SECSOUND x20, sfx_pstop
    cmp  w22, #PT_PERPETUAL
    b.eq .Lpr_ret
    mov  x0, x19
    bl   .Lpr_remove
    b    .Lpr_ret
.Lpr_down:
    mov  x0, x20
    ldr  w1, [x19, #PT_SPEED]
    ldr  w2, [x19, #PT_LOW]
    mov  w3, #0
    mov  w4, #0
    mov  w5, #-1
    bl   T_MovePlane
    cmp  w0, #2
    b.ne .Lpr_ret
    ldr  w9, [x19, #PT_WAIT]
    str  w9, [x19, #PT_COUNT]
    mov  w9, #PS_WAITING
    str  w9, [x19, #PT_STATUS]
    SECSOUND x20, sfx_pstop
    b    .Lpr_ret
.Lpr_wait:
    ldr  w9, [x19, #PT_COUNT]
    sub  w9, w9, #1
    str  w9, [x19, #PT_COUNT]
    cbnz w9, .Lpr_ret
    ldr  w10, [x20, #SEC_FLOORHEIGHT]
    ldr  w11, [x19, #PT_LOW]
    cmp  w10, w11
    mov  w9, #PS_UP
    mov  w12, #PS_DOWN
    csel w9, w9, w12, eq
    str  w9, [x19, #PT_STATUS]
    SECSOUND x20, sfx_pstart
.Lpr_ret:
    fexit

// P_RemoveActivePlat(x0 plat)
.Lpr_remove:
    adrl x9, activeplats
    mov  w10, #MAXPLATS
1:  ldr  x11, [x9]
    cmp  x11, x0
    b.eq 2f
    add  x9, x9, #8
    subs w10, w10, #1
    b.ne 1b
    adrl x0, .Lpl_cantfind
    b    I_Error
2:  ldr  x11, [x0, #PT_SECTOR]
    str  xzr, [x11, #SEC_SPECIALDATA]
    str  xzr, [x9]
    b    P_RemoveThinker

// ---------------------------------------------------------------- §8.1 start lifts
// EV_DoPlat(x0 line, w1 type, w2 amount in units) -> w0
func EV_DoPlat
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w25, w2
    mov  w21, #-1
    mov  w22, #0
    cmp  w20, #PT_PERPETUAL
    b.ne 3f
    // resume paused lifts with the tag (§8.3)
    ldrsh w9, [x19, #LN_TAG]
    adrl x10, activeplats
    mov  w11, #MAXPLATS
    adrl x15, T_PlatRaise
1:  ldr  x12, [x10], #8
    cbz  x12, 2f
    ldr  w13, [x12, #PT_TAG]
    cmp  w13, w9
    b.ne 2f
    ldr  w13, [x12, #PT_STATUS]
    cmp  w13, #PS_STASIS
    b.ne 2f
    ldr  w13, [x12, #PT_OLDSTATUS]
    str  w13, [x12, #PT_STATUS]
    str  x15, [x12, #TH_FUNC]
2:  subs w11, w11, #1
    b.ne 1b
3:
.Ldp_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Ldp_done
    mov  w21, w0
    SECPTR x23, w21
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Ldp_loop
    mov  w22, #1
    mov  x0, #PLAT_SIZE
    bl   Z_LevelMalloc
    mov  x24, x0
    bl   P_AddThinker
    str  w20, [x24, #PT_TYPE]
    str  x23, [x24, #PT_SECTOR]
    str  x24, [x23, #SEC_SPECIALDATA]
    adrl x9, T_PlatRaise
    str  x9, [x24, #TH_FUNC]
    str  wzr, [x24, #PT_CRUSH]
    ldrsh w9, [x19, #LN_TAG]
    str  w9, [x24, #PT_TAG]
    cmp  w20, #PT_RAISENEARESTCHANGE
    b.eq 1f
    cmp  w20, #PT_RAISECHANGE
    b.ne 4f
1:  // types 2, 3: flat of the sector in front of the line
    mov  w9, #PLATSPEED/2
    str  w9, [x24, #PT_SPEED]
    adrp x9, sides
    ldr  x9, [x9, :lo12:sides]
    ldr  w10, [x19, #LN_SIDENUM0]
    mov  w11, #SIDE_SIZE
    smaddl x9, w10, w11, x9
    ldr  x9, [x9, #SD_SECTOR]
    ldrh w9, [x9, #SEC_FLOORPIC]
    strh w9, [x23, #SEC_FLOORPIC]
    cmp  w20, #PT_RAISECHANGE
    b.eq 2f
    mov  x0, x23
    ldr  w1, [x23, #SEC_FLOORHEIGHT]
    bl   P_FindNextHighestFloor
    str  w0, [x24, #PT_HIGH]
    str  wzr, [x24, #PT_WAIT]
    str  wzr, [x24, #PT_STATUS]     // up
    strh wzr, [x23, #SEC_SPECIAL]
    b    3f
2:  ldr  w9, [x23, #SEC_FLOORHEIGHT]
    lsl  w10, w25, #FRACBITS
    add  w9, w9, w10
    str  w9, [x24, #PT_HIGH]
    str  wzr, [x24, #PT_WAIT]
    str  wzr, [x24, #PT_STATUS]
3:  SECSOUND x23, sfx_stnmov
    b    .Ldp_fin
4:  cmp  w20, #PT_DOWNWAITUP
    b.ne 5f
    mov  w26, #PLATSPEED*4
    b    6f
5:  cmp  w20, #PT_BLAZEDWUS
    b.ne 7f
    mov  w26, #PLATSPEED*8
6:  str  w26, [x24, #PT_SPEED]
    bl   .Ldp_low
    ldr  w9, [x23, #SEC_FLOORHEIGHT]
    str  w9, [x24, #PT_HIGH]
    mov  w9, #35*PLATWAIT
    str  w9, [x24, #PT_WAIT]
    mov  w9, #PS_DOWN
    str  w9, [x24, #PT_STATUS]
    SECSOUND x23, sfx_pstart
    b    .Ldp_fin
7:  cmp  w20, #PT_PERPETUAL
    b.ne .Ldp_fin
    mov  w9, #PLATSPEED
    str  w9, [x24, #PT_SPEED]
    bl   .Ldp_low
    mov  x0, x23
    bl   P_FindHighestFloorSurrounding
    ldr  w9, [x23, #SEC_FLOORHEIGHT]
    cmp  w0, w9
    csel w0, w9, w0, lt
    str  w0, [x24, #PT_HIGH]
    mov  w9, #35*PLATWAIT
    str  w9, [x24, #PT_WAIT]
    bl   P_Random
    and  w0, w0, #1
    str  w0, [x24, #PT_STATUS]
    SECSOUND x23, sfx_pstart
.Ldp_fin:
    mov  x0, x24
    bl   P_AddActivePlat
    b    .Ldp_loop
.Ldp_done:
    mov  w0, w22
    fexit

// low = lowest floor, but at most the own floor (x23 sector, x24 plat)
.Ldp_low:
    stp  x29, x30, [sp, #-16]!
    mov  x0, x23
    bl   P_FindLowestFloorSurrounding
    ldr  w9, [x23, #SEC_FLOORHEIGHT]
    cmp  w0, w9
    csel w0, w9, w0, gt
    str  w0, [x24, #PT_LOW]
    ldp  x29, x30, [sp], #16
    ret

// P_AddActivePlat(x0 plat): 30 places, one more is a fatal error
func P_AddActivePlat
    adrl x9, activeplats
    mov  w10, #MAXPLATS
1:  ldr  x11, [x9]
    cbz  x11, 2f
    add  x9, x9, #8
    subs w10, w10, #1
    b.ne 1b
    adrl x0, .Lpl_nomore
    b    I_Error
2:  str  x0, [x9]
    ret

// EV_StopPlat(x0 line): pause (54, 89)
func EV_StopPlat
    ldrsh w9, [x0, #LN_TAG]
    adrl x10, activeplats
    mov  w11, #MAXPLATS
1:  ldr  x12, [x10], #8
    cbz  x12, 2f
    ldr  w13, [x12, #PT_STATUS]
    cmp  w13, #PS_STASIS
    b.eq 2f
    ldr  w14, [x12, #PT_TAG]
    cmp  w14, w9
    b.ne 2f
    str  w13, [x12, #PT_OLDSTATUS]
    mov  w13, #PS_STASIS
    str  w13, [x12, #PT_STATUS]
    str  xzr, [x12, #TH_FUNC]
2:  subs w11, w11, #1
    b.ne 1b
    mov  w0, #1
    ret

    .bss
    .balign 8
.global activeplats
activeplats: .space MAXPLATS*8
    .section .rodata
.Lpl_nomore:    .asciz "P_AddActivePlat: no more plats!"
.Lpl_cantfind:  .asciz "P_RemoveActivePlat: can't find plat!"
