// p_floor.S - chapter 08 §5.1 (moving a floor or ceiling), §6 floors, stairs and donut.
.include "doom.inc"

.equ FLOORSPEED, FRACUNIT
// results of T_MovePlane
.equ RES_OK, 0
.equ RES_CRUSHED, 1
.equ RES_PASTDEST, 2
// floor types (§6.2)
.equ FT_LOWER, 0
.equ FT_LOWERTOLOWEST, 1
.equ FT_TURBOLOWER, 2
.equ FT_RAISE, 3
.equ FT_RAISENEAREST, 4
.equ FT_RAISETEXTURE, 5
.equ FT_LOWERCHANGE, 6
.equ FT_RAISE24, 7
.equ FT_RAISE24CHANGE, 8
.equ FT_RAISECRUSH, 9
.equ FT_RAISETURBO, 10
.equ FT_DONUTRAISE, 11
.equ FT_RAISE512, 12

.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

// ---------------------------------------------------------------- §5.1
// T_MovePlane(x0 sector, w1 speed, w2 dest, w3 crush, w4 floorOrCeiling (0/1), w5 direction) -> w0
func T_MovePlane
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, w2
    mov  w22, w3
    mov  w26, w4                    // 0 floor, 1 ceiling
    ubfiz x23, x4, #2, #1           // height offset: 0 or 4
    mov  w24, w5
    ldr  w25, [x19, x23]            // last position
    cmn  w24, #1
    b.eq .Lmp_down
    cmp  w24, #1
    b.eq .Lmp_up
    mov  w0, #RES_OK
    fexit
.Lmp_down:
    sub  w9, w25, w20
    cmp  w9, w21
    b.lt .Lmp_last
    str  w9, [x19, x23]
    bl   .Lmp_change
    cbz  w0, .Lmp_ok
    cbz  w26, .Lmp_back             // floor going down: back
    cmp  w22, #1                    // ceiling going down: crushing 1 keeps the height
    b.eq .Lmp_crushed
    b    .Lmp_back
.Lmp_up:
    add  w9, w25, w20
    cmp  w9, w21
    b.gt .Lmp_last
    str  w9, [x19, x23]
    bl   .Lmp_change
    cbz  w0, .Lmp_ok
    cbnz w26, .Lmp_ok               // ceiling going up: the new height stays, moved
    cmp  w22, #1
    b.eq .Lmp_crushed
.Lmp_back:
    str  w25, [x19, x23]
    bl   .Lmp_change
.Lmp_crushed:
    mov  w0, #RES_CRUSHED
    fexit
.Lmp_last:
    str  w21, [x19, x23]
    bl   .Lmp_change
    cbz  w0, 1f
    str  w25, [x19, x23]
    bl   .Lmp_change
1:  mov  w0, #RES_PASTDEST
    fexit
.Lmp_ok:
    mov  w0, #RES_OK
    fexit
.Lmp_change:
    mov  x0, x19
    mov  w1, w22
    b    P_ChangeSector

// ---------------------------------------------------------------- §6.1 a floor's turn
func T_MoveFloor
    fenter
    mov  x19, x0
    ldr  x20, [x19, #FL_SECTOR]
    mov  x0, x20
    ldr  w1, [x19, #FL_SPEED]
    ldr  w2, [x19, #FL_FLOORDESTHEIGHT]
    ldr  w3, [x19, #FL_CRUSH]
    mov  w4, #0
    ldr  w5, [x19, #FL_DIRECTION]
    bl   T_MovePlane
    mov  w21, w0
    ldrw w9, leveltime
    tst  w9, #7
    b.ne 1f
    add  x0, x20, #SEC_SOUNDORG
    mov  w1, #sfx_stnmov
    bl   S_StartSound
1:  cmp  w21, #RES_PASTDEST
    b.ne 9f
    str  xzr, [x20, #SEC_SPECIALDATA]
    ldr  w9, [x19, #FL_DIRECTION]
    ldr  w10, [x19, #FL_TYPE]
    cmp  w9, #1
    b.ne 2f
    cmp  w10, #FT_DONUTRAISE
    b.eq 3f
    b    4f
2:  cmn  w9, #1
    b.ne 4f
    cmp  w10, #FT_LOWERCHANGE
    b.ne 4f
3:  ldr  w11, [x19, #FL_NEWSPECIAL]
    strh w11, [x20, #SEC_SPECIAL]
    ldr  w11, [x19, #FL_TEXTURE]
    strh w11, [x20, #SEC_FLOORPIC]
4:  mov  x0, x19
    bl   P_RemoveThinker
    add  x0, x20, #SEC_SOUNDORG
    mov  w1, #sfx_pstop
    bl   S_StartSound
9:  fexit

// .Lfl_new(x0 sector) -> x0 new floor mover attached to the sector, thinker added, function set
.Lfl_new:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    stp  x19, x20, [sp, #16]
    mov  x19, x0
    mov  x0, #FLOOR_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    str  x20, [x19, #SEC_SPECIALDATA]
    adrl x9, T_MoveFloor
    str  x9, [x20, #TH_FUNC]
    str  x19, [x20, #FL_SECTOR]
    mov  x0, x20
    ldp  x19, x20, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- §6.2 floor types
// EV_DoFloor(x0 line, w1 type) -> w0
func EV_DoFloor
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, #-1
    mov  w22, #0
.Ldf_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Ldf_done
    mov  w21, w0
    SECPTR x23, w21
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Ldf_loop
    mov  w22, #1
    mov  x0, x23
    bl   .Lfl_new
    mov  x24, x0
    str  w20, [x24, #FL_TYPE]
    str  wzr, [x24, #FL_CRUSH]
    mov  w9, #FLOORSPEED
    str  w9, [x24, #FL_SPEED]
    mov  w9, #-1
    mov  w10, #1
    cmp  w20, #FT_LOWER
    b.ne 1f
    str  w9, [x24, #FL_DIRECTION]
    mov  x0, x23
    bl   P_FindHighestFloorSurrounding
    b    .Ldf_dest
1:  cmp  w20, #FT_LOWERTOLOWEST
    b.ne 1f
    str  w9, [x24, #FL_DIRECTION]
    mov  x0, x23
    bl   P_FindLowestFloorSurrounding
    b    .Ldf_dest
1:  cmp  w20, #FT_TURBOLOWER
    b.ne 1f
    str  w9, [x24, #FL_DIRECTION]
    mov  w9, #FLOORSPEED*4
    str  w9, [x24, #FL_SPEED]
    mov  x0, x23
    bl   P_FindHighestFloorSurrounding
    ldr  w9, [x23, #SEC_FLOORHEIGHT]
    cmp  w0, w9
    b.eq .Ldf_dest
    add  w0, w0, #8*FRACUNIT
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISECRUSH
    b.eq 2f
    cmp  w20, #FT_RAISE
    b.ne 1f
2:  str  w10, [x24, #FL_DIRECTION]
    cmp  w20, #FT_RAISECRUSH
    cset w9, eq
    str  w9, [x24, #FL_CRUSH]
    mov  x0, x23
    bl   P_FindLowestCeilingSurrounding
    ldr  w9, [x23, #SEC_CEILINGHEIGHT]
    cmp  w0, w9
    csel w0, w9, w0, gt
    cmp  w20, #FT_RAISECRUSH
    b.ne .Ldf_dest
    sub  w0, w0, #8*FRACUNIT
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISETURBO
    b.ne 1f
    mov  w9, #FLOORSPEED*4
    str  w9, [x24, #FL_SPEED]
    b    2f
1:  cmp  w20, #FT_RAISENEAREST
    b.ne 1f
2:  str  w10, [x24, #FL_DIRECTION]
    mov  x0, x23
    ldr  w1, [x23, #SEC_FLOORHEIGHT]
    bl   P_FindNextHighestFloor
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISE24
    b.ne 1f
    str  w10, [x24, #FL_DIRECTION]
    ldr  w0, [x23, #SEC_FLOORHEIGHT]
    add  w0, w0, #24*FRACUNIT
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISE512
    b.ne 1f
    str  w10, [x24, #FL_DIRECTION]
    ldr  w0, [x23, #SEC_FLOORHEIGHT]
    mov  w9, #512*FRACUNIT
    add  w0, w0, w9
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISE24CHANGE
    b.ne 1f
    str  w10, [x24, #FL_DIRECTION]
    ldr  w0, [x23, #SEC_FLOORHEIGHT]
    add  w0, w0, #24*FRACUNIT
    ldr  x9, [x19, #LN_FRONTSECTOR]
    ldrh w11, [x9, #SEC_FLOORPIC]
    strh w11, [x23, #SEC_FLOORPIC]
    ldrh w11, [x9, #SEC_SPECIAL]
    strh w11, [x23, #SEC_SPECIAL]
    b    .Ldf_dest
1:  cmp  w20, #FT_RAISETEXTURE
    b.ne 1f
    str  w10, [x24, #FL_DIRECTION]
    bl   .Ldf_shortest
    ldr  w9, [x23, #SEC_FLOORHEIGHT]
    add  w0, w9, w0
    b    .Ldf_dest
1:  cmp  w20, #FT_LOWERCHANGE
    b.ne .Ldf_loop                  // other types: nothing more
    str  w9, [x24, #FL_DIRECTION]
    mov  x0, x23
    bl   P_FindLowestFloorSurrounding
    str  w0, [x24, #FL_FLOORDESTHEIGHT]
    bl   .Ldf_lowerchange
    b    .Ldf_loop
.Ldf_dest:
    str  w0, [x24, #FL_FLOORDESTHEIGHT]
    b    .Ldf_loop
.Ldf_done:
    mov  w0, w22
    fexit

// shortest lower texture of the two-sided lines of sector x23 -> w0 (raw MAXINT if none). Uses x9-x15.
.macro SHORTSIDE ofs
    ldr  w14, [x13, #\ofs]
    cmn  w14, #1                    // no such side
    b.eq 98f
    mov  w15, #SIDE_SIZE
    smaddl x14, w14, w15, x11
    ldrsh w14, [x14, #SD_BOTTOMTEXTURE]
    tbnz w14, #31, 98f
    ldr  w14, [x12, w14, uxtw #2]
    cmp  w14, w0
    csel w0, w14, w0, lt
98:
.endm
.Ldf_shortest:
    mov  w0, #MAXINT
    ldr  w9, [x23, #SEC_LINECOUNT]
    ldr  x10, [x23, #SEC_LINES]
    adrp x11, sides
    ldr  x11, [x11, :lo12:sides]
    adrp x12, textureheight
    ldr  x12, [x12, :lo12:textureheight]
1:  cbz  w9, 9f
    ldr  x13, [x10], #8
    sub  w9, w9, #1
    ldrh w14, [x13, #LN_FLAGS]
    tbz  w14, #2, 1b
    SHORTSIDE LN_SIDENUM0
    SHORTSIDE LN_SIDENUM1
    b    1b
9:  ret

// lower to lowest and change (§6.2, 13.2 #32): moving sector x23 (number w21), floor x24, goal stored
.Ldf_lowerchange:
    stp  x29, x30, [sp, #-16]!
    ldrh w9, [x23, #SEC_FLOORPIC]
    str  w9, [x24, #FL_TEXTURE]
    ldr  w26, [x24, #FL_FLOORDESTHEIGHT]
    // end of the whole line list: last sector's lines + its count
    ldrw w9, numsectors
    sub  w9, w9, #1
    SECPTR x10, w9
    ldr  x11, [x10, #SEC_LINES]
    ldr  w12, [x10, #SEC_LINECOUNT]
    add  x27, x11, x12, lsl #3      // end pointer
    ldr  x25, [x23, #SEC_LINES]
    ldr  w28, [x23, #SEC_LINECOUNT] // bound
    mov  w9, #0                     // i
1:  cmp  w9, w28
    b.ge 9f
    add  x10, x25, x9, lsl #3
    cmp  x10, x27
    b.hs 9f
    ldr  x10, [x10]
    add  w9, w9, #1
    ldrh w11, [x10, #LN_FLAGS]
    tbz  w11, #2, 1b
    ldr  x11, [x10, #LN_FRONTSECTOR]
    cmp  x11, x23
    b.ne 2f
    ldr  x11, [x10, #LN_BACKSECTOR]
    cbz  x11, 1b
2:  ldr  w28, [x11, #SEC_LINECOUNT] // the bound is now that of the sector looked at
    ldr  w12, [x11, #SEC_FLOORHEIGHT]
    cmp  w12, w26
    b.ne 1b
    ldrh w12, [x11, #SEC_FLOORPIC]
    str  w12, [x24, #FL_TEXTURE]
    ldrsh w12, [x11, #SEC_SPECIAL]
    str  w12, [x24, #FL_NEWSPECIAL]
9:  ldp  x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- §6.3 stairs
// EV_BuildStairs(x0 line, w1 type: 0 slow 8, 1 fast 16) -> w0
func EV_BuildStairs
    fenter
    mov  x19, x0
    mov  w20, #FLOORSPEED/4
    mov  w25, #8*FRACUNIT
    cbz  w1, 1f
    mov  w20, #FLOORSPEED*4
    mov  w25, #16*FRACUNIT
1:  mov  w21, #-1
    mov  w22, #0
.Lbs_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Lbs_done
    mov  w21, w0
    SECPTR x23, w21
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Lbs_loop
    mov  w22, #1
    ldr  w26, [x23, #SEC_FLOORHEIGHT]
    add  w26, w26, w25              // height
    mov  x0, x23
    bl   .Lbs_step
    ldrh w27, [x23, #SEC_FLOORPIC]  // stair flat
.Lbs_next:
    ldr  w9, [x23, #SEC_LINECOUNT]
    ldr  x10, [x23, #SEC_LINES]
2:  cbz  w9, .Lbs_loop
    ldr  x11, [x10], #8
    sub  w9, w9, #1
    ldrh w12, [x11, #LN_FLAGS]
    tbz  w12, #2, 2b
    ldr  x12, [x11, #LN_FRONTSECTOR]
    cmp  x12, x23
    b.ne 2b
    ldr  x12, [x11, #LN_BACKSECTOR]
    cbz  x12, 2b
    ldrh w13, [x12, #SEC_FLOORPIC]
    cmp  w13, w27
    b.ne 2b
    add  w26, w26, w25
    ldr  x13, [x12, #SEC_SPECIALDATA]
    cbnz x13, 2b
    // next step; the tag search continues from its number
    mov  x23, x12
    adrp x13, sectors
    ldr  x13, [x13, :lo12:sectors]
    sub  x13, x23, x13
    mov  x14, #SECTOR_SIZE
    udiv x13, x13, x14
    mov  w21, w13
    mov  x0, x23
    bl   .Lbs_step
    b    .Lbs_next
.Lbs_done:
    mov  w0, w22
    fexit

// .Lbs_step(x0 sector): floor type 0, direction 1, speed w20, goal w26, crushing 10 (13.2 #26)
.Lbs_step:
    stp  x29, x30, [sp, #-16]!
    bl   .Lfl_new
    mov  w9, #1
    str  w9, [x0, #FL_DIRECTION]
    str  w20, [x0, #FL_SPEED]
    str  w26, [x0, #FL_FLOORDESTHEIGHT]
    mov  w9, #10
    str  w9, [x0, #FL_CRUSH]
    str  wzr, [x0, #FL_TYPE]
    ldp  x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- §6.4 donut (13.2 #23)
// EV_DoDonut(x0 line) -> w0
func EV_DoDonut
    fenter
    mov  x19, x0
    mov  w21, #-1
    mov  w22, #0
.Ldn_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Ldn_done
    mov  w21, w0
    SECPTR x23, w21                 // hole
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Ldn_loop
    mov  w22, #1
    ldr  x9, [x23, #SEC_LINES]
    ldr  x0, [x9]
    mov  x1, x23
    bl   getNextSector
    cbz  x0, .Ldn_done              // no ring: the whole rule ends
    mov  x24, x0                    // ring
    ldr  w9, [x24, #SEC_LINECOUNT]
    ldr  x10, [x24, #SEC_LINES]
1:  cbz  w9, .Ldn_loop
    ldr  x11, [x10], #8
    sub  w9, w9, #1
    ldr  x12, [x11, #LN_BACKSECTOR]
    cmp  x12, x23
    b.eq 1b
    // model x12 (0 = one-sided: height 0, flat 22)
    mov  w25, #0
    mov  w26, #22
    cbz  x12, 2f
    ldr  w25, [x12, #SEC_FLOORHEIGHT]
    ldrh w26, [x12, #SEC_FLOORPIC]
2:  mov  x0, x24
    bl   .Lfl_new
    mov  w9, #FT_DONUTRAISE
    str  w9, [x0, #FL_TYPE]
    mov  w9, #1
    str  w9, [x0, #FL_DIRECTION]
    mov  w9, #FLOORSPEED/2
    str  w9, [x0, #FL_SPEED]
    str  w26, [x0, #FL_TEXTURE]
    str  wzr, [x0, #FL_NEWSPECIAL]
    str  w25, [x0, #FL_FLOORDESTHEIGHT]
    mov  x0, x23
    bl   .Lfl_new
    str  wzr, [x0, #FL_TYPE]
    mov  w9, #-1
    str  w9, [x0, #FL_DIRECTION]
    mov  w9, #FLOORSPEED/2
    str  w9, [x0, #FL_SPEED]
    str  w25, [x0, #FL_FLOORDESTHEIGHT]
    b    .Ldn_loop
.Ldn_done:
    mov  w0, w22
    fexit
