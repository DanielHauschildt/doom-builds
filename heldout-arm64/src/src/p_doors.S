// p_doors.S - chapter 08 §5.2-§5.5: doors.
.include "doom.inc"

.equ VDOORSPEED, 2*FRACUNIT
.equ VDOORWAIT, 150
// door types (§5.2)
.equ DT_NORMAL, 0
.equ DT_CLOSE30OPEN, 1
.equ DT_CLOSE, 2
.equ DT_OPEN, 3
.equ DT_RAISEIN5, 4
.equ DT_BLAZERAISE, 5
.equ DT_BLAZEOPEN, 6
.equ DT_BLAZECLOSE, 7

.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

// sound from the middle of sector xs
.macro SECSOUND xs, sfx
    add  x0, \xs, #SEC_SOUNDORG
    mov  w1, #\sfx
    bl   S_StartSound
.endm

// ---------------------------------------------------------------- §5.3 a door's turn
func T_VerticalDoor
    fenter
    mov  x19, x0
    ldr  x20, [x19, #DR_SECTOR]
    ldr  w21, [x19, #DR_TYPE]
    ldr  w9, [x19, #DR_DIRECTION]
    cbz  w9, .Ldv_wait
    cmp  w9, #2
    b.eq .Ldv_initwait
    cmn  w9, #1
    b.eq .Ldv_down
    cmp  w9, #1
    b.eq .Ldv_up
    b    .Ldv_ret
.Ldv_wait:
    ldr  w9, [x19, #DR_TOPCOUNTDOWN]
    sub  w9, w9, #1
    str  w9, [x19, #DR_TOPCOUNTDOWN]
    cbnz w9, .Ldv_ret
    cmp  w21, #DT_BLAZERAISE
    b.ne 1f
    mov  w9, #-1
    str  w9, [x19, #DR_DIRECTION]
    SECSOUND x20, sfx_bdcls
    b    .Ldv_ret
1:  cmp  w21, #DT_NORMAL
    b.ne 1f
    mov  w9, #-1
    str  w9, [x19, #DR_DIRECTION]
    SECSOUND x20, sfx_dorcls
    b    .Ldv_ret
1:  cmp  w21, #DT_CLOSE30OPEN
    b.ne .Ldv_ret
    mov  w9, #1
    str  w9, [x19, #DR_DIRECTION]
    SECSOUND x20, sfx_doropn
    b    .Ldv_ret
.Ldv_initwait:
    ldr  w9, [x19, #DR_TOPCOUNTDOWN]
    sub  w9, w9, #1
    str  w9, [x19, #DR_TOPCOUNTDOWN]
    cbnz w9, .Ldv_ret
    cmp  w21, #DT_RAISEIN5
    b.ne .Ldv_ret
    mov  w9, #1
    str  w9, [x19, #DR_DIRECTION]
    mov  w9, #DT_NORMAL
    str  w9, [x19, #DR_TYPE]
    SECSOUND x20, sfx_doropn
    b    .Ldv_ret
.Ldv_down:
    mov  x0, x20
    ldr  w1, [x19, #DR_SPEED]
    ldr  w2, [x20, #SEC_FLOORHEIGHT]
    mov  w3, #0
    mov  w4, #1
    mov  w5, #-1
    bl   T_MovePlane
    cmp  w0, #2
    b.ne 5f
    // arrived
    cmp  w21, #DT_BLAZERAISE
    b.eq 2f
    cmp  w21, #DT_BLAZECLOSE
    b.ne 3f
2:  str  xzr, [x20, #SEC_SPECIALDATA]
    mov  x0, x19
    bl   P_RemoveThinker
    SECSOUND x20, sfx_bdcls
    b    .Ldv_ret
3:  cmp  w21, #DT_NORMAL
    b.eq 4f
    cmp  w21, #DT_CLOSE
    b.ne 6f
4:  str  xzr, [x20, #SEC_SPECIALDATA]
    mov  x0, x19
    bl   P_RemoveThinker
    b    .Ldv_ret
6:  cmp  w21, #DT_CLOSE30OPEN
    b.ne .Ldv_ret
    str  wzr, [x19, #DR_DIRECTION]
    mov  w9, #35*30
    str  w9, [x19, #DR_TOPCOUNTDOWN]
    b    .Ldv_ret
5:  cmp  w0, #1
    b.ne .Ldv_ret
    // blocked
    cmp  w21, #DT_BLAZECLOSE
    b.eq .Ldv_ret
    cmp  w21, #DT_CLOSE
    b.eq .Ldv_ret
    mov  w9, #1
    str  w9, [x19, #DR_DIRECTION]
    SECSOUND x20, sfx_doropn
    b    .Ldv_ret
.Ldv_up:
    mov  x0, x20
    ldr  w1, [x19, #DR_SPEED]
    ldr  w2, [x19, #DR_TOPHEIGHT]
    mov  w3, #0
    mov  w4, #1
    mov  w5, #1
    bl   T_MovePlane
    cmp  w0, #2
    b.ne .Ldv_ret
    cmp  w21, #DT_BLAZERAISE
    b.eq 1f
    cmp  w21, #DT_NORMAL
    b.ne 2f
1:  str  wzr, [x19, #DR_DIRECTION]
    ldr  w9, [x19, #DR_TOPWAIT]
    str  w9, [x19, #DR_TOPCOUNTDOWN]
    b    .Ldv_ret
2:  cmp  w21, #DT_CLOSE30OPEN
    b.eq 3f
    cmp  w21, #DT_BLAZEOPEN
    b.eq 3f
    cmp  w21, #DT_OPEN
    b.ne .Ldv_ret
3:  str  xzr, [x20, #SEC_SPECIALDATA]
    mov  x0, x19
    bl   P_RemoveThinker
.Ldv_ret:
    fexit

// ---------------------------------------------------------------- §5.2 tagged doors
// EV_DoDoor(x0 line, w1 type) -> w0 started
func EV_DoDoor
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, #-1
    mov  w22, #0
.Ldd_loop:
    mov  x0, x19
    mov  w1, w21
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, .Ldd_done
    mov  w21, w0
    SECPTR x23, w21
    ldr  x9, [x23, #SEC_SPECIALDATA]
    cbnz x9, .Ldd_loop
    mov  w22, #1
    mov  x0, #DOOR_SIZE
    bl   Z_LevelMalloc
    mov  x24, x0
    bl   P_AddThinker
    str  x24, [x23, #SEC_SPECIALDATA]
    adrl x9, T_VerticalDoor
    str  x9, [x24, #TH_FUNC]
    str  x23, [x24, #DR_SECTOR]
    str  w20, [x24, #DR_TYPE]
    mov  w9, #VDOORWAIT
    str  w9, [x24, #DR_TOPWAIT]
    mov  w9, #VDOORSPEED
    str  w9, [x24, #DR_SPEED]
    cmp  w20, #DT_CLOSE30OPEN
    b.ne 1f
    ldr  w9, [x23, #SEC_CEILINGHEIGHT]
    str  w9, [x24, #DR_TOPHEIGHT]
    mov  w9, #-1
    str  w9, [x24, #DR_DIRECTION]
    SECSOUND x23, sfx_dorcls
    b    .Ldd_loop
1:  mov  x0, x23
    bl   P_FindLowestCeilingSurrounding
    sub  w0, w0, #4*FRACUNIT
    str  w0, [x24, #DR_TOPHEIGHT]
    mov  w25, w0
    cmp  w20, #DT_CLOSE
    b.ne 2f
    mov  w9, #-1
    str  w9, [x24, #DR_DIRECTION]
    SECSOUND x23, sfx_dorcls
    b    .Ldd_loop
2:  cmp  w20, #DT_BLAZECLOSE
    b.ne 3f
    mov  w9, #-1
    str  w9, [x24, #DR_DIRECTION]
    mov  w9, #VDOORSPEED*4
    str  w9, [x24, #DR_SPEED]
    SECSOUND x23, sfx_bdcls
    b    .Ldd_loop
3:  cmp  w20, #DT_NORMAL
    b.eq 4f
    cmp  w20, #DT_OPEN
    b.ne 5f
4:  mov  w9, #1
    str  w9, [x24, #DR_DIRECTION]
    ldr  w9, [x23, #SEC_CEILINGHEIGHT]
    cmp  w25, w9
    b.eq .Ldd_loop
    SECSOUND x23, sfx_doropn
    b    .Ldd_loop
5:  cmp  w20, #DT_BLAZERAISE
    b.eq 6f
    cmp  w20, #DT_BLAZEOPEN
    b.ne .Ldd_loop
6:  mov  w9, #1
    str  w9, [x24, #DR_DIRECTION]
    mov  w9, #VDOORSPEED*4
    str  w9, [x24, #DR_SPEED]
    ldr  w9, [x23, #SEC_CEILINGHEIGHT]
    cmp  w25, w9
    b.eq .Ldd_loop
    SECSOUND x23, sfx_bdopn
    b    .Ldd_loop
.Ldd_done:
    mov  w0, w22
    fexit

// .Ldr_haskey(x0 player, w1 card, w2 skull) -> w0 nonzero if the player has either
.Ldr_haskey:
    add  x9, x0, #PL_CARDS
    ldr  w10, [x9, w1, uxtw #2]
    ldr  w11, [x9, w2, uxtw #2]
    orr  w0, w10, w11
    ret

// EV_DoLockedDoor(x0 line, w1 type, x2 thing) -> w0   (99, 133-137, §5.2)
func EV_DoLockedDoor
    fenter
    mov  x19, x0
    mov  w20, w1
    ldr  x21, [x2, #MO_PLAYER]
    cbz  x21, .Lld_no
    ldrsh w9, [x19, #LN_SPECIAL]
    cmp  w9, #99
    b.eq 1f
    cmp  w9, #133
    b.ne 2f
1:  mov  w1, #it_bluecard
    mov  w2, #it_blueskull
    adrl x22, txt_need_blue_key_for_switch
    b    5f
2:  cmp  w9, #134
    b.eq 3f
    cmp  w9, #135
    b.ne 4f
3:  mov  w1, #it_redcard
    mov  w2, #it_redskull
    adrl x22, txt_need_red_key_for_switch
    b    5f
4:  cmp  w9, #136
    b.eq 6f
    cmp  w9, #137
    b.ne .Lld_do
6:  mov  w1, #it_yellowcard
    mov  w2, #it_yellowskull
    adrl x22, txt_need_yellow_key_for_switch
5:  mov  x0, x21
    bl   .Ldr_haskey
    cbnz w0, .Lld_do
    str  x22, [x21, #PL_MESSAGE]
    mov  x0, #0
    mov  w1, #sfx_oof
    bl   S_StartSound
.Lld_no:
    mov  w0, #0
    fexit
.Lld_do:
    mov  x0, x19
    mov  w1, w20
    bl   EV_DoDoor
    fexit

// ---------------------------------------------------------------- §5.4 direct doors
// EV_VerticalDoor(x0 line, x1 thing)
func EV_VerticalDoor
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  x21, [x20, #MO_PLAYER]
    ldrsh w22, [x19, #LN_SPECIAL]
    // 1. keys
    cmp  w22, #26
    b.eq 1f
    cmp  w22, #32
    b.ne 2f
1:  mov  w1, #it_bluecard
    mov  w2, #it_blueskull
    adrl x23, txt_need_blue_key_for_door
    b    5f
2:  cmp  w22, #27
    b.eq 3f
    cmp  w22, #34
    b.ne 4f
3:  mov  w1, #it_yellowcard
    mov  w2, #it_yellowskull
    adrl x23, txt_need_yellow_key_for_door
    b    5f
4:  cmp  w22, #28
    b.eq 6f
    cmp  w22, #33
    b.ne .Lvd_side
6:  mov  w1, #it_redcard
    mov  w2, #it_redskull
    adrl x23, txt_need_red_key_for_door
5:  cbz  x21, .Lvd_ret
    mov  x0, x21
    bl   .Ldr_haskey
    cbnz w0, .Lvd_side
    str  x23, [x21, #PL_MESSAGE]
    mov  x0, #0
    mov  w1, #sfx_oof
    bl   S_StartSound
    b    .Lvd_ret
.Lvd_side:
    // 2. the sector behind the line
    ldr  w9, [x19, #LN_SIDENUM1]
    cmn  w9, #1
    b.eq .Lvd_onesided
    adrp x10, sides
    ldr  x10, [x10, :lo12:sides]
    mov  w11, #SIDE_SIZE
    smaddl x10, w9, w11, x10
    ldr  x23, [x10, #SD_SECTOR]
    // 3. attached mover and a repeatable special
    ldr  x24, [x23, #SEC_SPECIALDATA]
    cbz  x24, .Lvd_new
    cmp  w22, #1
    b.eq 7f
    cmp  w22, #26
    b.lt .Lvd_new
    cmp  w22, #28
    b.le 7f
    cmp  w22, #117
    b.ne .Lvd_new
7:  // the value that a door keeps as its direction (§5.4 table for other movers)
    ldr  x9, [x24, #TH_FUNC]
    mov  x25, #DR_DIRECTION
    adrl x10, T_VerticalDoor
    cmp  x9, x10
    b.eq 8f
    mov  x25, #FL_NEWSPECIAL
    adrl x10, T_MoveFloor
    cmp  x9, x10
    b.eq 8f
    mov  x25, #CL_SPEED
    adrl x10, T_MoveCeiling
    cmp  x9, x10
    b.eq 8f
    mov  x25, #PT_WAIT
    adrl x10, T_PlatRaise
    cmp  x9, x10
    b.eq 8f
    cbnz x9, 8f
    // paused: a listed ceiling, otherwise a lift
    adrl x10, activeceilings
    mov  w11, #30
9:  ldr  x12, [x10], #8
    cmp  x12, x24
    b.eq 10f
    subs w11, w11, #1
    b.ne 9b
    b    8f
10: mov  x25, #CL_SPEED
8:  ldr  w9, [x24, x25]
    cmn  w9, #1
    b.ne 11f
    mov  w9, #1
    str  w9, [x24, x25]
    b    .Lvd_ret
11: cbz  x21, .Lvd_ret              // monsters never close doors
    mov  w9, #-1
    str  w9, [x24, x25]
    b    .Lvd_ret
.Lvd_new:
    // 4. new door; the sound always plays
    cmp  w22, #117
    b.eq 1f
    cmp  w22, #118
    b.eq 1f
    SECSOUND x23, sfx_doropn
    b    2f
1:  SECSOUND x23, sfx_bdopn
2:  mov  x0, #DOOR_SIZE
    bl   Z_LevelMalloc
    mov  x24, x0
    bl   P_AddThinker
    str  x24, [x23, #SEC_SPECIALDATA]
    adrl x9, T_VerticalDoor
    str  x9, [x24, #TH_FUNC]
    str  x23, [x24, #DR_SECTOR]
    mov  w9, #1
    str  w9, [x24, #DR_DIRECTION]
    mov  w9, #VDOORSPEED
    str  w9, [x24, #DR_SPEED]
    mov  w9, #VDOORWAIT
    str  w9, [x24, #DR_TOPWAIT]
    cmp  w22, #117
    b.ne 3f
    mov  w9, #DT_BLAZERAISE
    str  w9, [x24, #DR_TYPE]
    mov  w9, #VDOORSPEED*4
    str  w9, [x24, #DR_SPEED]
    b    6f
3:  cmp  w22, #118
    b.ne 4f
    mov  w9, #DT_BLAZEOPEN
    str  w9, [x24, #DR_TYPE]
    mov  w9, #VDOORSPEED*4
    str  w9, [x24, #DR_SPEED]
    strh wzr, [x19, #LN_SPECIAL]
    b    6f
4:  cmp  w22, #31
    b.lt 5f
    cmp  w22, #34
    b.gt 5f
    mov  w9, #DT_OPEN
    str  w9, [x24, #DR_TYPE]
    strh wzr, [x19, #LN_SPECIAL]
    b    6f
5:  str  wzr, [x24, #DR_TYPE]       // normal
6:  mov  x0, x23
    bl   P_FindLowestCeilingSurrounding
    sub  w0, w0, #4*FRACUNIT
    str  w0, [x24, #DR_TOPHEIGHT]
.Lvd_ret:
    fexit
.Lvd_onesided:
    adrl x0, .Ldr_onesided
    bl   I_Error

// ---------------------------------------------------------------- §5.5 doors that start with the level
// P_SpawnDoorCloseIn30(x0 sector)
func P_SpawnDoorCloseIn30
    fenter
    mov  x19, x0
    mov  x0, #DOOR_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    str  x20, [x19, #SEC_SPECIALDATA]
    strh wzr, [x19, #SEC_SPECIAL]
    adrl x9, T_VerticalDoor
    str  x9, [x20, #TH_FUNC]
    str  x19, [x20, #DR_SECTOR]
    str  wzr, [x20, #DR_DIRECTION]
    str  wzr, [x20, #DR_TYPE]
    mov  w9, #VDOORSPEED
    str  w9, [x20, #DR_SPEED]
    mov  w9, #30*35
    str  w9, [x20, #DR_TOPCOUNTDOWN]
    fexit

// P_SpawnDoorRaiseIn5Mins(x0 sector)
func P_SpawnDoorRaiseIn5Mins
    fenter
    mov  x19, x0
    mov  x0, #DOOR_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    str  x20, [x19, #SEC_SPECIALDATA]
    strh wzr, [x19, #SEC_SPECIAL]
    adrl x9, T_VerticalDoor
    str  x9, [x20, #TH_FUNC]
    str  x19, [x20, #DR_SECTOR]
    mov  w9, #2
    str  w9, [x20, #DR_DIRECTION]
    mov  w9, #DT_RAISEIN5
    str  w9, [x20, #DR_TYPE]
    mov  w9, #VDOORSPEED
    str  w9, [x20, #DR_SPEED]
    mov  x0, x19
    bl   P_FindLowestCeilingSurrounding
    sub  w0, w0, #4*FRACUNIT
    str  w0, [x20, #DR_TOPHEIGHT]
    mov  w9, #VDOORWAIT
    str  w9, [x20, #DR_TOPWAIT]
    mov  w9, #5*60*35
    str  w9, [x20, #DR_TOPCOUNTDOWN]
    fexit

    .section .rodata
.Ldr_onesided: .asciz "EV_VerticalDoor: DR special type on 1-sided linedef"
