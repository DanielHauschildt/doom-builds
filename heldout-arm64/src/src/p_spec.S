// p_spec.S - chapter 08: neighbour heights (§0.2), line special dispatch (§1, §2), sector specials (§3),
// teleport (§9), animated textures/flats and scrolling walls (§11), start of a level (§12), level timer.
.include "doom.inc"

.equ MAXANIMS, 32
.equ MAXLINEANIMS, 64
// effect kinds
.equ K_DOOR, 1
.equ K_FLOOR, 2
.equ K_CEIL, 3
.equ K_PLAT, 4
.equ K_STAIRS, 5
.equ K_LIGHT, 6
.equ K_STROBE, 7
.equ K_LOFF, 8
.equ K_TELE, 9
.equ K_TELEMON, 10
.equ K_EXIT, 11
.equ K_SEXIT, 12
.equ K_CSTOP, 13
.equ K_PSTOP, 14
.equ K_C40, 15
.equ K_DONUT, 16
.equ K_LOCKED, 17
.equ K_VDOOR, 18

// x dst = sectors + idx*SECTOR_SIZE   (clobbers x16, x17)
.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

// neighbour across a line (§0.1): dst = 0 unless two-sided flag; front==sec ? back : front
.macro NEXTSEC dst, line, sec, tmpw
    ldrh \tmpw, [\line, #LN_FLAGS]
    mov  \dst, #0
    tbz  \tmpw, #2, 99f
    ldr  \dst, [\line, #LN_FRONTSECTOR]
    cmp  \dst, \sec
    b.ne 99f
    ldr  \dst, [\line, #LN_BACKSECTOR]
99:
.endm

// ================================================================ §0.2 heights from the neighbours
// getNextSector(x0 line, x1 sec) -> x0 neighbour or 0
func getNextSector
    NEXTSEC x2, x0, x1, w3
    mov  x0, x2
    ret

// P_FindSectorFromLineTag(x0 line, w1 start) -> w0 next sector number > start with the line's tag, or -1
func P_FindSectorFromLineTag
    ldrsh w2, [x0, #LN_TAG]
    ldrw w3, numsectors
    adrp x4, sectors
    ldr  x4, [x4, :lo12:sectors]
    mov  w5, #SECTOR_SIZE
    add  w1, w1, #1
1:  cmp  w1, w3
    b.ge 3f
    smaddl x6, w1, w5, x4
    ldrsh w7, [x6, #SEC_TAG]
    cmp  w7, w2
    b.eq 2f
    add  w1, w1, #1
    b    1b
2:  mov  w0, w1
    ret
3:  mov  w0, #-1
    ret

// P_FindLowestFloorSurrounding(x0 sec) -> w0 (own floor included)
func P_FindLowestFloorSurrounding
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    ldr  w11, [x0, #SEC_FLOORHEIGHT]
1:  cbz  w9, 2f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldr  w14, [x13, #SEC_FLOORHEIGHT]
    cmp  w14, w11
    csel w11, w14, w11, lt
    b    1b
2:  mov  w0, w11
    ret

// P_FindHighestFloorSurrounding(x0 sec) -> w0 (at least -500 units)
func P_FindHighestFloorSurrounding
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    mov  w11, #-500
    lsl  w11, w11, #16
1:  cbz  w9, 2f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldr  w14, [x13, #SEC_FLOORHEIGHT]
    cmp  w14, w11
    csel w11, w14, w11, gt
    b    1b
2:  mov  w0, w11
    ret

// P_FindLowestCeilingSurrounding(x0 sec) -> w0 (MAXINT without neighbour)
func P_FindLowestCeilingSurrounding
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    mov  w11, #MAXINT
1:  cbz  w9, 2f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldr  w14, [x13, #SEC_CEILINGHEIGHT]
    cmp  w14, w11
    csel w11, w14, w11, lt
    b    1b
2:  mov  w0, w11
    ret

// P_FindHighestCeilingSurrounding(x0 sec) -> w0 (at least 0)
func P_FindHighestCeilingSurrounding
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    mov  w11, #0
1:  cbz  w9, 2f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldr  w14, [x13, #SEC_CEILINGHEIGHT]
    cmp  w14, w11
    csel w11, w14, w11, gt
    b    1b
2:  mov  w0, w11
    ret

// P_FindMinSurroundingLight(x0 sec, w1 max) -> w0 lowest light of the neighbours, starting from max
func P_FindMinSurroundingLight
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    mov  w11, w1
1:  cbz  w9, 2f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldrsh w14, [x13, #SEC_LIGHTLEVEL]
    cmp  w14, w11
    csel w11, w14, w11, lt
    b    1b
2:  mov  w0, w11
    ret

// P_FindNextHighestFloor(x0 sec, w1 currentheight) -> w0   (§0.2 "next floor", 13.2 #9)
// Collect every neighbour floor above the limit; the 22nd collected becomes the new limit; a 23rd is fatal.
func P_FindNextHighestFloor
    ldr  w9, [x0, #SEC_LINECOUNT]
    ldr  x10, [x0, #SEC_LINES]
    mov  w11, w1                    // limit
    mov  w15, #0                    // count collected
    mov  w2, #MAXINT                // lowest collected
1:  cbz  w9, 3f
    ldr  x12, [x10], #8
    NEXTSEC x13, x12, x0, w14
    sub  w9, w9, #1
    cbz  x13, 1b
    ldr  w14, [x13, #SEC_FLOORHEIGHT]
    cmp  w14, w11
    b.le 1b
    add  w15, w15, #1
    cmp  w15, #23
    b.eq 4f
    cmp  w15, #22
    csel w11, w14, w11, eq
    cmp  w14, w2
    csel w2, w14, w2, lt
    b    1b
3:  cmp  w15, #0
    csel w0, w1, w2, eq
    ret
4:  adrl x0, .Lps_toomany
    bl   I_Error

// ================================================================ §1.1 crossing a line
// P_CrossSpecialLine(w0 linenum, w1 side, x2 thing)
func P_CrossSpecialLine
    fenter
    adrp x9, lines
    ldr  x9, [x9, :lo12:lines]
    mov  w10, #LINE_SIZE
    smaddl x19, w0, w10, x9         // line
    mov  w20, w1                    // side
    mov  x21, x2                    // thing
    ldrsh w22, [x19, #LN_SPECIAL]
    ldr  x9, [x21, #MO_PLAYER]
    cbnz x9, 2f
    // other objects: six missile types trigger nothing (16.5.11), others only some specials
    ldr  w9, [x21, #MO_TYPE]
    cmp  w9, #MT_ROCKET
    b.eq .Lcr_done
    cmp  w9, #MT_PLASMA_SHOT
    b.eq .Lcr_done
    cmp  w9, #MT_BFG_SHOT
    b.eq .Lcr_done
    cmp  w9, #MT_IMP_SHOT
    b.eq .Lcr_done
    cmp  w9, #MT_CACODEMON_SHOT
    b.eq .Lcr_done
    cmp  w9, #MT_BARON_SHOT
    b.eq .Lcr_done
    cmp  w22, #39
    b.eq 2f
    cmp  w22, #97
    b.eq 2f
    cmp  w22, #125
    b.eq 2f
    cmp  w22, #126
    b.eq 2f
    cmp  w22, #4
    b.eq 2f
    cmp  w22, #10
    b.eq 2f
    cmp  w22, #88
    b.ne .Lcr_done
2:  adrl x0, .Lcross_tab
    mov  w1, w22
    bl   .Lps_lookup
    cbz  x0, .Lcr_done
    mov  x23, x0                    // table entry
    ldrb w9, [x23, #2]
    cmp  w9, #K_TELEMON
    b.ne 3f
    // 125/126: not for players; a player doesn't use it up
    ldr  x9, [x21, #MO_PLAYER]
    cbnz x9, .Lcr_done
3:  mov  x0, x23
    mov  x1, x19
    mov  x2, x21
    mov  w3, w20
    bl   .Lps_effect
    ldrb w9, [x23, #5]
    tbz  w9, #0, .Lcr_done
    strh wzr, [x19, #LN_SPECIAL]    // works once: used up whatever happened
.Lcr_done:
    fexit

// ================================================================ §1.2 using a line
// P_UseSpecialLine(x0 thing, x1 line, w2 side) -> w0 success
func P_UseSpecialLine
    fenter
    mov  x21, x0
    mov  x19, x1
    ldrsh w22, [x19, #LN_SPECIAL]
    cbz  w2, 1f
    // back side: nothing; 124 counts as success
    cmp  w22, #124
    cset w0, eq
    b    .Lus_ret
1:  ldr  x9, [x21, #MO_PLAYER]
    cbnz x9, 2f
    ldrh w9, [x19, #LN_FLAGS]
    tbnz w9, #5, .Lus_fail          // ML_SECRET
    cmp  w22, #1
    b.eq 2f
    cmp  w22, #32
    b.lt .Lus_fail
    cmp  w22, #34
    b.gt .Lus_fail
2:  adrl x0, .Luse_tab
    mov  w1, w22
    bl   .Lps_lookup
    cbz  x0, .Lus_ok
    mov  x23, x0
    ldrb w24, [x23, #5]             // flags: 1 once, 2 always change texture, 4 exit (texture first)
    tbz  w24, #2, 3f
    // 11, 51: change the switch texture first, then the exit
    mov  x0, x19
    mov  w1, #0
    bl   P_ChangeSwitchTexture
    mov  x0, x23
    mov  x1, x19
    mov  x2, x21
    mov  w3, #0
    bl   .Lps_effect
    b    .Lus_ok
3:  mov  x0, x23
    mov  x1, x19
    mov  x2, x21
    mov  w3, #0
    bl   .Lps_effect
    ldrb w9, [x23, #2]
    cmp  w9, #K_VDOOR
    b.eq .Lus_ok
    tst  w24, #2
    ccmp w0, #0, #0, eq             // always-change -> treat as started
    b.eq .Lus_ok
    mov  x0, x19
    and  w1, w24, #1
    eor  w1, w1, #1                 // useAgain = !once
    bl   P_ChangeSwitchTexture
.Lus_ok:
    mov  w0, #1
    b    .Lus_ret
.Lus_fail:
    mov  w0, #0
.Lus_ret:
    fexit

// ================================================================ §1.3 shooting a line
// P_ShootSpecialLine(x0 thing, x1 line)
func P_ShootSpecialLine
    fenter
    mov  x21, x0
    mov  x19, x1
    ldrsh w22, [x19, #LN_SPECIAL]
    ldr  x9, [x21, #MO_PLAYER]
    cbnz x9, 1f
    cmp  w22, #46
    b.ne 9f
1:  adrl x0, .Lshoot_tab
    mov  w1, w22
    bl   .Lps_lookup
    cbz  x0, 9f
    mov  x23, x0
    mov  x1, x19
    mov  x2, x21
    mov  w3, #0
    bl   .Lps_effect
    mov  x0, x19
    ldrb w1, [x23, #5]
    and  w1, w1, #1
    eor  w1, w1, #1
    bl   P_ChangeSwitchTexture
9:  fexit

// .Lps_lookup(x0 table, w1 special) -> x0 entry or 0
.Lps_lookup:
1:  ldrh w9, [x0]
    cbz  w9, 2f
    cmp  w9, w1
    b.eq 3f
    add  x0, x0, #8
    b    1b
2:  mov  x0, #0
3:  ret


// .Lps_effect(x0 entry, x1 line, x2 thing, w3 side) -> w0 "started"
.Lps_effect:
    stp  x29, x30, [sp, #-48]!
    mov  x29, sp
    stp  x19, x20, [sp, #16]
    stp  x21, x22, [sp, #32]
    mov  x19, x1
    mov  x20, x2
    mov  w21, w3
    ldrb w9, [x0, #2]               // kind
    ldrb w22, [x0, #3]              // arg
    ldrb w10, [x0, #4]              // amount
    mov  x0, x19
    mov  w1, w22
    cmp  w9, #K_DOOR
    b.ne 1f
    bl   EV_DoDoor
    b    .Lef_ret
1:  cmp  w9, #K_FLOOR
    b.ne 1f
    bl   EV_DoFloor
    b    .Lef_ret
1:  cmp  w9, #K_CEIL
    b.ne 1f
    bl   EV_DoCeiling
    b    .Lef_ret
1:  cmp  w9, #K_PLAT
    b.ne 1f
    mov  w2, w10
    bl   EV_DoPlat
    b    .Lef_ret
1:  cmp  w9, #K_STAIRS
    b.ne 1f
    bl   EV_BuildStairs
    b    .Lef_ret
1:  cmp  w9, #K_LIGHT
    b.ne 1f
    bl   EV_LightTurnOn
    b    .Lef_one
1:  cmp  w9, #K_STROBE
    b.ne 1f
    bl   EV_StartLightStrobing
    b    .Lef_one
1:  cmp  w9, #K_LOFF
    b.ne 1f
    bl   EV_TurnTagLightsOff
    b    .Lef_one
1:  cmp  w9, #K_TELE
    b.eq 2f
    cmp  w9, #K_TELEMON
    b.ne 1f
2:  mov  w1, w21
    mov  x2, x20
    bl   EV_Teleport
    b    .Lef_ret
1:  cmp  w9, #K_EXIT
    b.ne 1f
    bl   G_ExitLevel
    b    .Lef_one
1:  cmp  w9, #K_SEXIT
    b.ne 1f
    bl   G_SecretExitLevel
    b    .Lef_one
1:  cmp  w9, #K_CSTOP
    b.ne 1f
    bl   EV_CeilingCrushStop
    b    .Lef_ret
1:  cmp  w9, #K_PSTOP
    b.ne 1f
    bl   EV_StopPlat
    b    .Lef_one
1:  cmp  w9, #K_C40
    b.ne 1f
    // 40: ceiling raise to highest, then (never effective) floor lower to lowest
    mov  w1, #1
    bl   EV_DoCeiling
    mov  x0, x19
    mov  w1, #1
    bl   EV_DoFloor
    b    .Lef_one
1:  cmp  w9, #K_DONUT
    b.ne 1f
    bl   EV_DoDonut
    b    .Lef_ret
1:  cmp  w9, #K_LOCKED
    b.ne 1f
    mov  x2, x20
    bl   EV_DoLockedDoor
    b    .Lef_ret
1:  cmp  w9, #K_VDOOR
    b.ne .Lef_zero
    mov  x1, x20
    bl   EV_VerticalDoor
.Lef_one:
    mov  w0, #1
    b    .Lef_ret
.Lef_zero:
    mov  w0, #0
.Lef_ret:
    ldp  x19, x20, [sp, #16]
    ldp  x21, x22, [sp, #32]
    ldp  x29, x30, [sp], #48
    ret

// table entry: .hword special; .byte kind, arg, amount, flags; .hword 0
.macro SPE spc, kind, arg=0, amt=0, fl=0
    .hword \spc
    .byte \kind, \arg, \amt, \fl
    .hword 0
.endm

    .section .rodata
    .balign 8
// §2 crossing specials. flag 1 = works once
.Lcross_tab:
    SPE 2, K_DOOR, 3, 0, 1
    SPE 3, K_DOOR, 2, 0, 1
    SPE 4, K_DOOR, 0, 0, 1
    SPE 5, K_FLOOR, 3, 0, 1
    SPE 6, K_CEIL, 4, 0, 1
    SPE 8, K_STAIRS, 0, 0, 1
    SPE 10, K_PLAT, 1, 0, 1
    SPE 12, K_LIGHT, 0, 0, 1
    SPE 13, K_LIGHT, 255, 0, 1
    SPE 16, K_DOOR, 1, 0, 1
    SPE 17, K_STROBE, 0, 0, 1
    SPE 19, K_FLOOR, 0, 0, 1
    SPE 22, K_PLAT, 3, 0, 1
    SPE 25, K_CEIL, 3, 0, 1
    SPE 30, K_FLOOR, 5, 0, 1
    SPE 35, K_LIGHT, 35, 0, 1
    SPE 36, K_FLOOR, 2, 0, 1
    SPE 37, K_FLOOR, 6, 0, 1
    SPE 38, K_FLOOR, 1, 0, 1
    SPE 39, K_TELE, 0, 0, 1
    SPE 40, K_C40, 0, 0, 1
    SPE 44, K_CEIL, 2, 0, 1
    SPE 52, K_EXIT, 0, 0, 0
    SPE 53, K_PLAT, 0, 0, 1
    SPE 54, K_PSTOP, 0, 0, 1
    SPE 56, K_FLOOR, 9, 0, 1
    SPE 57, K_CSTOP, 0, 0, 1
    SPE 58, K_FLOOR, 7, 0, 1
    SPE 59, K_FLOOR, 8, 0, 1
    SPE 100, K_STAIRS, 1, 0, 1
    SPE 104, K_LOFF, 0, 0, 1
    SPE 108, K_DOOR, 5, 0, 1
    SPE 109, K_DOOR, 6, 0, 1
    SPE 110, K_DOOR, 7, 0, 1
    SPE 119, K_FLOOR, 4, 0, 1
    SPE 121, K_PLAT, 4, 0, 1
    SPE 124, K_SEXIT, 0, 0, 0
    SPE 125, K_TELEMON, 0, 0, 1
    SPE 130, K_FLOOR, 10, 0, 1
    SPE 141, K_CEIL, 5, 0, 1
    // again
    SPE 72, K_CEIL, 2
    SPE 73, K_CEIL, 3
    SPE 74, K_CSTOP
    SPE 75, K_DOOR, 2
    SPE 76, K_DOOR, 1
    SPE 77, K_CEIL, 4
    SPE 79, K_LIGHT, 35
    SPE 80, K_LIGHT, 0
    SPE 81, K_LIGHT, 255
    SPE 82, K_FLOOR, 1
    SPE 83, K_FLOOR, 0
    SPE 84, K_FLOOR, 6
    SPE 86, K_DOOR, 3
    SPE 87, K_PLAT, 0
    SPE 88, K_PLAT, 1
    SPE 89, K_PSTOP
    SPE 90, K_DOOR, 0
    SPE 91, K_FLOOR, 3
    SPE 92, K_FLOOR, 7
    SPE 93, K_FLOOR, 8
    SPE 94, K_FLOOR, 9
    SPE 95, K_PLAT, 3
    SPE 96, K_FLOOR, 5
    SPE 97, K_TELE
    SPE 98, K_FLOOR, 2
    SPE 105, K_DOOR, 5
    SPE 106, K_DOOR, 6
    SPE 107, K_DOOR, 7
    SPE 120, K_PLAT, 4
    SPE 126, K_TELEMON
    SPE 128, K_FLOOR, 4
    SPE 129, K_FLOOR, 10
    .hword 0, 0, 0, 0

// §2 use specials. flags: 1 once, 2 always change the texture, 4 exit (texture before effect)
.Luse_tab:
    SPE 1, K_VDOOR
    SPE 26, K_VDOOR
    SPE 27, K_VDOOR
    SPE 28, K_VDOOR
    SPE 31, K_VDOOR
    SPE 32, K_VDOOR
    SPE 33, K_VDOOR
    SPE 34, K_VDOOR
    SPE 117, K_VDOOR
    SPE 118, K_VDOOR
    SPE 7, K_STAIRS, 0, 0, 1
    SPE 9, K_DONUT, 0, 0, 1
    SPE 11, K_EXIT, 0, 0, 4
    SPE 14, K_PLAT, 2, 32, 1
    SPE 15, K_PLAT, 2, 24, 1
    SPE 18, K_FLOOR, 4, 0, 1
    SPE 20, K_PLAT, 3, 0, 1
    SPE 21, K_PLAT, 1, 0, 1
    SPE 23, K_FLOOR, 1, 0, 1
    SPE 29, K_DOOR, 0, 0, 1
    SPE 41, K_CEIL, 0, 0, 1
    SPE 71, K_FLOOR, 2, 0, 1
    SPE 49, K_CEIL, 3, 0, 1
    SPE 50, K_DOOR, 2, 0, 1
    SPE 51, K_SEXIT, 0, 0, 4
    SPE 55, K_FLOOR, 9, 0, 1
    SPE 101, K_FLOOR, 3, 0, 1
    SPE 102, K_FLOOR, 0, 0, 1
    SPE 103, K_DOOR, 3, 0, 1
    SPE 111, K_DOOR, 5, 0, 1
    SPE 112, K_DOOR, 6, 0, 1
    SPE 113, K_DOOR, 7, 0, 1
    SPE 122, K_PLAT, 4, 0, 1
    SPE 127, K_STAIRS, 1, 0, 1
    SPE 131, K_FLOOR, 10, 0, 1
    SPE 133, K_LOCKED, 6, 0, 1
    SPE 135, K_LOCKED, 6, 0, 1
    SPE 137, K_LOCKED, 6, 0, 1
    SPE 140, K_FLOOR, 12, 0, 1
    // buttons (again)
    SPE 42, K_DOOR, 2
    SPE 43, K_CEIL, 0
    SPE 45, K_FLOOR, 0
    SPE 60, K_FLOOR, 1
    SPE 61, K_DOOR, 3
    SPE 62, K_PLAT, 1
    SPE 63, K_DOOR, 0
    SPE 64, K_FLOOR, 3
    SPE 66, K_PLAT, 2, 24
    SPE 67, K_PLAT, 2, 32
    SPE 65, K_FLOOR, 9
    SPE 68, K_PLAT, 3
    SPE 69, K_FLOOR, 4
    SPE 70, K_FLOOR, 2
    SPE 114, K_DOOR, 5
    SPE 115, K_DOOR, 6
    SPE 116, K_DOOR, 7
    SPE 123, K_PLAT, 4
    SPE 132, K_FLOOR, 10
    SPE 99, K_LOCKED, 6
    SPE 134, K_LOCKED, 6
    SPE 136, K_LOCKED, 6
    SPE 138, K_LIGHT, 255, 0, 2
    SPE 139, K_LIGHT, 35, 0, 2
    .hword 0, 0, 0, 0

// §1.3 shooting
.Lshoot_tab:
    SPE 24, K_FLOOR, 3, 0, 1
    SPE 46, K_DOOR, 3, 0, 0
    SPE 47, K_PLAT, 3, 0, 1
    .hword 0, 0, 0, 0
    .text

// ================================================================ §3.2 standing in a special sector
// P_PlayerInSpecialSector(x0 player)
func P_PlayerInSpecialSector
    fenter
    mov  x19, x0
    ldr  x20, [x19, #PL_MO]
    ldr  x9, [x20, #MO_SUBSECTOR]
    ldr  x21, [x9, #SS_SECTOR]
    ldr  w9, [x20, #MO_Z]
    ldr  w10, [x21, #SEC_FLOORHEIGHT]
    cmp  w9, w10
    b.ne .Lpis_ret
    ldrsh w22, [x21, #SEC_SPECIAL]
    cbz  w22, .Lpis_ret
    ldrw w23, leveltime
    and  w23, w23, #31              // 0 = damage tic
    cmp  w22, #5
    b.ne 1f
    ldr  w9, [x19, #PL_POWERS + 4*pw_ironfeet]
    cbnz w9, .Lpis_ret
    mov  w3, #10
    b    .Lpis_dmg
1:  cmp  w22, #7
    b.ne 1f
    ldr  w9, [x19, #PL_POWERS + 4*pw_ironfeet]
    cbnz w9, .Lpis_ret
    mov  w3, #5
    b    .Lpis_dmg
1:  cmp  w22, #4
    b.eq 2f
    cmp  w22, #16
    b.ne 1f
2:  ldr  w9, [x19, #PL_POWERS + 4*pw_ironfeet]
    cbz  w9, 3f
    bl   P_Random                   // a draw in every tic while the suit is worn
    cmp  w0, #5
    b.ge .Lpis_ret
3:  mov  w3, #20
    b    .Lpis_dmg
1:  cmp  w22, #9
    b.ne 1f
    ldr  w9, [x19, #PL_SECRETCOUNT]
    add  w9, w9, #1
    str  w9, [x19, #PL_SECRETCOUNT]
    strh wzr, [x21, #SEC_SPECIAL]
    b    .Lpis_ret
1:  cmp  w22, #11
    b.ne .Lpis_bad
    ldr  w9, [x19, #PL_CHEATS]
    and  w9, w9, #~CF_GODMODE
    str  w9, [x19, #PL_CHEATS]
    cbnz w23, 4f
    mov  x0, x20
    mov  x1, #0
    mov  x2, #0
    mov  w3, #20
    bl   P_DamageMobj
4:  ldr  w9, [x19, #PL_HEALTH]
    cmp  w9, #10
    b.gt .Lpis_ret
    bl   G_ExitLevel
    b    .Lpis_ret
.Lpis_dmg:
    cbnz w23, .Lpis_ret
    mov  x0, x20
    mov  x1, #0
    mov  x2, #0
    bl   P_DamageMobj
.Lpis_ret:
    fexit
.Lpis_bad:
    adrl x0, .Lps_badspecial
    mov  w1, w22
    bl   I_Error

// ================================================================ §9 teleport
// EV_Teleport(x0 line, w1 side, x2 thing) -> w0
func EV_Teleport
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  x21, x2
    ldr  w9, [x21, #MO_FLAGS]
    tst  w9, #MF_MISSILE
    b.ne .Ltp_fail
    cmp  w20, #1
    b.eq .Ltp_fail
    ldrsh w22, [x19, #LN_TAG]
    mov  w23, #0                    // sector number
    adrl x26, thinkercap
    adrl x27, P_MobjThinker
.Ltp_secloop:
    ldrw w9, numsectors
    cmp  w23, w9
    b.ge .Ltp_fail
    SECPTR x24, w23
    ldrsh w9, [x24, #SEC_TAG]
    cmp  w9, w22
    b.ne .Ltp_nextsec
    ldr  x25, [x26, #TH_NEXT]
.Ltp_thloop:
    cmp  x25, x26
    b.eq .Ltp_nextsec
    ldr  x9, [x25, #TH_FUNC]
    cmp  x9, x27
    b.ne .Ltp_nextth
    ldr  w9, [x25, #MO_TYPE]
    cmp  w9, #MT_TELEPORT_DESTINATION
    b.ne .Ltp_nextth
    ldr  x9, [x25, #MO_SUBSECTOR]
    ldr  x9, [x9, #SS_SECTOR]
    cmp  x9, x24
    b.eq .Ltp_found
.Ltp_nextth:
    ldr  x25, [x25, #TH_NEXT]
    b    .Ltp_thloop
.Ltp_nextsec:
    add  w23, w23, #1
    b    .Ltp_secloop
.Ltp_found:
    ldr  w22, [x21, #MO_X]          // old position
    ldr  w23, [x21, #MO_Y]
    ldr  w24, [x21, #MO_Z]
    mov  x0, x21
    ldr  w1, [x25, #MO_X]
    ldr  w2, [x25, #MO_Y]
    bl   P_TeleportMove
    cbz  w0, .Ltp_fail
    ldr  w9, [x21, #MO_FLOORZ]
    str  w9, [x21, #MO_Z]
    ldr  x10, [x21, #MO_PLAYER]
    cbz  x10, 1f
    ldr  w11, [x10, #PL_VIEWHEIGHT]
    add  w11, w9, w11
    str  w11, [x10, #PL_VIEWZ]
1:  mov  w0, w22
    mov  w1, w23
    mov  w2, w24
    mov  w3, #MT_TELEPORT_FOG
    bl   P_SpawnMobj
    mov  w1, #sfx_telept
    bl   S_StartSound
    ldr  w9, [x25, #MO_ANGLE]
    lsr  w9, w9, #ANGLETOFINESHIFT
    adrl x10, finesine
    add  x11, x10, #2048*4
    ldr  w11, [x11, w9, uxtw #2]    // cosine
    ldr  w12, [x10, w9, uxtw #2]    // sine
    mov  w13, #20
    mul  w11, w11, w13
    mul  w12, w12, w13
    ldr  w0, [x25, #MO_X]
    add  w0, w0, w11
    ldr  w1, [x25, #MO_Y]
    add  w1, w1, w12
    ldr  w2, [x21, #MO_Z]
    mov  w3, #MT_TELEPORT_FOG
    bl   P_SpawnMobj
    mov  w1, #sfx_telept
    bl   S_StartSound
    ldr  x9, [x21, #MO_PLAYER]
    cbz  x9, 2f
    mov  w9, #18
    str  w9, [x21, #MO_REACTIONTIME]
2:  ldr  w9, [x25, #MO_ANGLE]
    str  w9, [x21, #MO_ANGLE]
    str  wzr, [x21, #MO_MOMX]
    str  wzr, [x21, #MO_MOMY]
    str  wzr, [x21, #MO_MOMZ]
    mov  w0, #1
    fexit
.Ltp_fail:
    mov  w0, #0
    fexit

// ================================================================ §12 start of a level
func P_SpawnSpecials
    fenter
    // 1. level timer
    strw wzr, levelTimer
    ldrw w9, deathmatch
    cbz  w9, 1f
    ldrw w10, timelimit
    cmp  w10, #0
    b.le 1f
    mov  w11, #2100
    mul  w10, w10, w11
    strw w10, levelTimeCount
    mov  w9, #1
    strw w9, levelTimer
1:  // 2. sectors in map order
    mov  w20, #0
.Lss_loop:
    ldrw w9, numsectors
    cmp  w20, w9
    b.ge .Lss_lines
    SECPTR x19, w20
    ldrsh w21, [x19, #SEC_SPECIAL]
    mov  x0, x19
    cmp  w21, #1
    b.ne 2f
    bl   P_SpawnLightFlash
    b    .Lss_next
2:  cmp  w21, #2
    b.ne 2f
    mov  w1, #15
    mov  w2, #0
    bl   P_SpawnStrobeFlash
    b    .Lss_next
2:  cmp  w21, #3
    b.ne 2f
    mov  w1, #35
    mov  w2, #0
    bl   P_SpawnStrobeFlash
    b    .Lss_next
2:  cmp  w21, #4
    b.ne 2f
    mov  w1, #15
    mov  w2, #0
    bl   P_SpawnStrobeFlash
    mov  w9, #4
    strh w9, [x19, #SEC_SPECIAL]
    b    .Lss_next
2:  cmp  w21, #8
    b.ne 2f
    bl   P_SpawnGlowingLight
    b    .Lss_next
2:  cmp  w21, #9
    b.ne 2f
    ldrw w9, totalsecret
    add  w9, w9, #1
    strw w9, totalsecret
    b    .Lss_next
2:  cmp  w21, #10
    b.ne 2f
    bl   P_SpawnDoorCloseIn30
    b    .Lss_next
2:  cmp  w21, #12
    b.ne 2f
    mov  w1, #35
    mov  w2, #1
    bl   P_SpawnStrobeFlash
    b    .Lss_next
2:  cmp  w21, #13
    b.ne 2f
    mov  w1, #15
    mov  w2, #1
    bl   P_SpawnStrobeFlash
    b    .Lss_next
2:  cmp  w21, #14
    b.ne 2f
    bl   P_SpawnDoorRaiseIn5Mins
    b    .Lss_next
2:  cmp  w21, #17
    b.ne .Lss_next
    bl   P_SpawnFireFlicker
.Lss_next:
    add  w20, w20, #1
    b    .Lss_loop
.Lss_lines:
    // 3. lines with special 48
    adrl x22, .Lps_linespecials
    mov  w23, #0                    // count
    mov  w20, #0
    adrp x24, lines
    ldr  x24, [x24, :lo12:lines]
3:  ldrw w9, numlines
    cmp  w20, w9
    b.ge 5f
    ldrsh w9, [x24, #LN_SPECIAL]
    cmp  w9, #48
    b.ne 4f
    cmp  w23, #MAXLINEANIMS
    b.ge .Lss_toomany
    str  x24, [x22, w23, uxtw #3]
    add  w23, w23, #1
4:  add  x24, x24, #LINE_SIZE
    add  w20, w20, #1
    b    3b
5:  strw w23, .Lps_numlinespecials
    // 4. empty the lists
    adrl x0, activeceilings
    mov  w1, #0
    mov  x2, #30*8
    bl   memset
    adrl x0, activeplats
    mov  w1, #0
    mov  x2, #30*8
    bl   memset
    bl   P_ClearButtons
    fexit
.Lss_toomany:
    adrl x0, .Lps_toomanyscroll
    bl   I_Error

// ================================================================ §1 step 3: end of each tic
func P_UpdateSpecials
    fenter
    // level timer (§12.1)
    ldrw w9, levelTimer
    cbz  w9, 1f
    ldrw w10, levelTimeCount
    sub  w10, w10, #1
    strw w10, levelTimeCount
    cbnz w10, 1f
    bl   G_ExitLevel
1:  // animated textures and flats (§11.1)
    adrl x19, .Lps_anims
    ldr  x20, .Lps_lastanim_ref
    ldr  x20, [x20]
    ldrw w21, leveltime
2:  cmp  x19, x20
    b.hs 6f
    ldr  w9, [x19, #0]              // istexture
    ldr  w10, [x19, #4]             // basepic
    ldr  w11, [x19, #8]             // numpics
    ldr  w12, [x19, #12]            // speed
    sdiv w13, w21, w12              // level clock / speed
    adrp x14, texturetranslation
    ldr  x14, [x14, :lo12:texturetranslation]
    adrp x15, flattranslation
    ldr  x15, [x15, :lo12:flattranslation]
    cmp  w9, #0
    csel x14, x14, x15, ne
    mov  w2, w10                    // i
    add  w3, w10, w11               // end
3:  cmp  w2, w3
    b.ge 4f
    add  w4, w13, w2
    sdiv w5, w4, w11
    msub w5, w5, w11, w4            // remainder
    add  w5, w5, w10
    str  w5, [x14, w2, sxtw #2]
    add  w2, w2, #1
    b    3b
4:  add  x19, x19, #16
    b    2b
6:  // scrolling walls (§11.2)
    adrl x19, .Lps_linespecials
    ldrw w20, .Lps_numlinespecials
    adrp x21, sides
    ldr  x21, [x21, :lo12:sides]
7:  cbz  w20, 8f
    ldr  x9, [x19], #8
    sub  w20, w20, #1
    ldrsh w10, [x9, #LN_SPECIAL]
    cmp  w10, #48
    b.ne 7b
    ldr  w10, [x9, #LN_SIDENUM0]
    mov  w11, #SIDE_SIZE
    smaddl x10, w10, w11, x21
    ldr  w11, [x10, #SD_TEXTUREOFFSET]
    add  w11, w11, #FRACUNIT
    str  w11, [x10, #SD_TEXTUREOFFSET]
    b    7b
8:  // switches that return (§10)
    bl   P_UpdateButtons
    fexit

// ================================================================ §11.1 P_InitPicAnims (program start)
func P_InitPicAnims
    fenter
    sub  sp, sp, #32
    adrl x19, animdefs
    adrl x20, .Lps_anims
1:  ldr  w21, [x19]
    cmn  w21, #1
    b.eq 9f
    cbz  w21, 3f
    // wall texture cycle
    add  x0, x19, #12               // first
    bl   R_CheckTextureNumForName
    cmn  w0, #1
    b.eq 8f
    add  x0, x19, #4                // last
    bl   R_TextureNumForName
    mov  w22, w0
    add  x0, x19, #12
    bl   R_TextureNumForName
    mov  w23, w0
    b    4f
3:  // flat cycle
    add  x0, x19, #12
    bl   W_CheckNumForName
    cmn  w0, #1
    b.eq 8f
    add  x0, x19, #4
    bl   R_FlatNumForName
    mov  w22, w0
    add  x0, x19, #12
    bl   R_FlatNumForName
    mov  w23, w0
4:  sub  w24, w22, w23
    add  w24, w24, #1               // numpics
    cmp  w24, #2
    b.lt 7f
    str  w21, [x20, #0]
    str  w23, [x20, #4]
    str  w24, [x20, #8]
    ldr  w9, [x19, #20]
    str  w9, [x20, #12]
    add  x20, x20, #16
8:  add  x19, x19, #24
    b    1b
7:  // bad cycle: names as NUL-terminated strings
    ldr  x9, [x19, #12]
    str  x9, [sp, #0]
    strb wzr, [sp, #8]
    ldr  x9, [x19, #4]
    str  x9, [sp, #16]
    strb wzr, [sp, #24]
    adrl x0, .Lps_badcycle
    mov  x1, sp
    add  x2, sp, #16
    bl   I_Error
9:  ldr  x9, .Lps_lastanim_ref
    str  x20, [x9]
    add  sp, sp, #32
    fexit

.Lps_lastanim_ref: .quad .Lps_lastanim

// ---------------------------------------------------------------- data
    .data
    .balign 8
.global levelTimer, levelTimeCount
levelTimer:          .word 0
levelTimeCount:      .word 0
.Lps_numlinespecials: .word 0
    .word 0
.Lps_lastanim:       .quad .Lps_anims

    .bss
    .balign 8
.Lps_linespecials:   .space MAXLINEANIMS*8
.Lps_anims:          .space MAXANIMS*16     // istexture, basepic, numpics, speed

    .section .rodata
.Lps_toomany:      .asciz "Sector with more than 22 adjoining sectors"
.Lps_badspecial:   .asciz "P_PlayerInSpecialSector: unknown special %i"
.Lps_toomanyscroll: .asciz "Too many scrolling wall linedefs"
.Lps_badcycle:     .asciz "P_InitPicAnims: bad cycle from %s to %s"
