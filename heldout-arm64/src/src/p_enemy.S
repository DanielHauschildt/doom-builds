// p_enemy.S - monsters (spec chapter 06; ch 16 §16.5.2; decisions 13.2 #24, #27)
// Object actions A_xxx(x0 = mobj).  P_NoiseAlert(x0 target, x1 emitter).
.include "doom.inc"

.equ FLOATSPEED, 4*FRACUNIT
.equ SKULLSPEED, 20*FRACUNIT
.equ FATSPREAD, 0x08000000           // ch 06 §6.5 swing (11.25 degrees)
.equ TRACEANGLE, 0x0C000000          // ch 06 §6.4 turn limit
// classic floor_e / vldoor_e values used with EV_DoFloor / EV_DoDoor (agent E)
.equ FLOOR_LOWERTOLOWEST, 1          // lowerFloorToLowest
.equ FLOOR_RAISETOTEXTURE, 5         // raiseToTexture
.equ DOOR_OPEN, 3                    // open (normal speed, stays open)
.equ DOOR_BLAZEOPEN, 6               // blazeOpen (fast, stays open)
.equ ENEMY_MAXBRAINTARGETS, 1024

// ---------------------------------------------------------------- tables
    .section .rodata
    .balign 4
// ch 06 §0.2 step per direction
enemy_xspeed: .word FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000
enemy_yspeed: .word 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000
enemy_opposite: .byte DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST, DI_NODIR
// index ((dy<0)<<1) + (dx>0)
enemy_diags: .byte DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST
enemy_str_movedir: .asciz "Weird actor->movedir!"
enemy_str_nochase: .asciz "P_NewChaseDir: called with no actor->target"

// ---------------------------------------------------------------- variables
    .bss
    .balign 16
// stand-in for a missing target: unshadowed object at x 0, y 0, z 0 (ch 06 §6.5, §8)
enemy_nulltarget: .space MOBJ_SIZE
// fake line for the last-boss rules (only the tag is used)
enemy_junkline:   .space LINE_SIZE
enemy_soundtarget: .quad 0
enemy_corpsehit:  .quad 0
enemy_viletryx:   .word 0
enemy_viletryy:   .word 0
// Icon of Sin target spots (ch 06 §8)
enemy_numbraintargets: .word 0
enemy_braintargeton:   .word 0
enemy_brainlevel:      .word 0       // levelstarttic when the list was built
enemy_braineasy:       .word 0       // the switch of "spitting cubes" step 1 (never reset)
    .balign 8
enemy_braintargets: .space 8*ENEMY_MAXBRAINTARGETS

    .text
    .balign 4

// ================================================================ small helpers
// -> w0 = first draw minus second draw (ch 00 §3 spread, before shifting)
enemy_Spread:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    bl   P_Random
    mov  w19, w0
    bl   P_Random
    sub  w0, w19, w0
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// w0 = s, w1 = k -> w0 = roll s x k  (one draw)
enemy_Roll:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    stp  x19, x20, [sp, #16]
    mov  w19, w0
    mov  w20, w1
    bl   P_Random
    udiv w9, w0, w19
    msub w0, w9, w19, w0
    add  w0, w0, #1
    mul  w0, w0, w20
    ldp  x19, x20, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// x0 = mobj, w1 = angle: momx/momy = type speed along angle (ch 06 §6.4 step 5, §6.5)
enemy_SetMomFromAngle:
    lsr  w9, w1, #ANGLETOFINESHIFT
    ldr  x10, [x0, #MO_INFO]
    ldr  w10, [x10, #MI_SPEED]
    adrl x11, finesine
    ldr  w12, [x11, w9, uxtw #2]          // sine
    add  x11, x11, #2048*4
    ldr  w13, [x11, w9, uxtw #2]          // cosine
    fmul w14, w10, w13
    str  w14, [x0, #MO_MOMX]
    fmul w14, w10, w12
    str  w14, [x0, #MO_MOMY]
    ret

// x0 = mobj -> w0 = 1 if another mobj of the same type has health > 0 (ch 06 §7.1)
enemy_OtherAlive:
    adrl x9, thinkercap
    adrl x10, P_MobjThinker
    ldr  w11, [x0, #MO_TYPE]
    ldr  x12, [x9, #TH_NEXT]
1:  cmp  x12, x9
    b.eq 3f
    ldr  x13, [x12, #TH_FUNC]
    cmp  x13, x10
    b.ne 2f
    cmp  x12, x0
    b.eq 2f
    ldr  w13, [x12, #MO_TYPE]
    cmp  w13, w11
    b.ne 2f
    ldr  w13, [x12, #MO_HEALTH]
    cmp  w13, #0
    b.le 2f
    mov  w0, #1
    ret
2:  ldr  x12, [x12, #TH_NEXT]
    b    1b
3:  mov  w0, #0
    ret

// ================================================================ §1 hearing a shot
// P_NoiseAlert(x0 target, x1 emitter)
func P_NoiseAlert
    stp  x29, x30, [sp, #-16]!
    mov  x29, sp
    adrl x9, enemy_soundtarget
    str  x0, [x9]
    adrl x9, validcount
    ldr  w10, [x9]
    add  w10, w10, #1
    str  w10, [x9]
    ldr  x0, [x1, #MO_SUBSECTOR]
    ldr  x0, [x0, #SS_SECTOR]
    mov  w1, #0
    bl   enemy_RecursiveSound
    ldp  x29, x30, [sp], #16
    ret

// x0 = sector, w1 = blocking lines passed (0/1)
enemy_RecursiveSound:
    fenter
    mov  x19, x0
    mov  w20, w1
    add  w23, w20, #1                     // noise value
    ldrw w9, validcount
    ldr  w10, [x19, #SEC_VALIDCOUNT]
    cmp  w10, w9
    b.ne 1f
    ldr  w11, [x19, #SEC_SOUNDTRAVERSED]
    cmp  w11, w23
    b.le .Lrs_done                        // already reached with equal or smaller value
1:  str  w9, [x19, #SEC_VALIDCOUNT]
    str  w23, [x19, #SEC_SOUNDTRAVERSED]
    adrl x9, enemy_soundtarget
    ldr  x9, [x9]
    str  x9, [x19, #SEC_SOUNDTARGET]
    mov  w21, #0
.Lrs_loop:
    ldr  w9, [x19, #SEC_LINECOUNT]
    cmp  w21, w9
    b.ge .Lrs_done
    ldr  x9, [x19, #SEC_LINES]
    ldr  x22, [x9, w21, uxtw #3]
    ldrsh w9, [x22, #LN_FLAGS]
    tst  w9, #ML_TWOSIDED
    b.eq .Lrs_next
    mov  x0, x22
    bl   P_LineOpening
    ldrw w9, openrange
    cmp  w9, #0
    b.le .Lrs_next                        // closed
    ldr  x0, [x22, #LN_FRONTSECTOR]
    cmp  x0, x19
    b.ne 2f
    ldr  x0, [x22, #LN_BACKSECTOR]
2:  ldrsh w9, [x22, #LN_FLAGS]
    tst  w9, #ML_SOUNDBLOCK
    b.eq 3f
    cbnz w20, .Lrs_next                   // second blocking line stops it
    mov  w1, #1
    bl   enemy_RecursiveSound
    b    .Lrs_next
3:  mov  w1, w20
    bl   enemy_RecursiveSound
.Lrs_next:
    add  w21, w21, #1
    b    .Lrs_loop
.Lrs_done:
    fexit

// ================================================================ §2.1 looking for a player
// x0 = actor, w1 = all around -> w0
enemy_LookForPlayers:
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, #0                          // slots with players examined
    ldr  w23, [x19, #MO_LASTLOOK]
    sub  w22, w23, #1
    and  w22, w22, #3                     // last slot
.Llp_loop:
    adrl x9, playeringame
    ldr  w9, [x9, w23, uxtw #2]
    cbz  w9, .Llp_cont
    cmp  w21, #2
    add  w21, w21, #1
    b.eq .Llp_fail
    cmp  w23, w22
    b.eq .Llp_fail
    adrl x9, players
    mov  w10, #PLAYER_SIZE
    umaddl x24, w23, w10, x9
    ldr  w9, [x24, #PL_HEALTH]
    cmp  w9, #0
    b.le .Llp_cont
    ldr  x25, [x24, #PL_MO]
    mov  x0, x19
    mov  x1, x25
    bl   P_CheckSight
    cbz  w0, .Llp_cont
    cbnz w20, .Llp_found
    ldr  w0, [x19, #MO_X]
    ldr  w1, [x19, #MO_Y]
    ldr  w2, [x25, #MO_X]
    ldr  w3, [x25, #MO_Y]
    bl   R_PointToAngle2
    ldr  w9, [x19, #MO_ANGLE]
    sub  w0, w0, w9
    mov  w9, #ANG90
    cmp  w0, w9
    b.ls .Llp_found
    mov  w9, #ANG270
    cmp  w0, w9
    b.hs .Llp_found
    ldr  w0, [x25, #MO_X]
    ldr  w9, [x19, #MO_X]
    sub  w0, w0, w9
    ldr  w1, [x25, #MO_Y]
    ldr  w9, [x19, #MO_Y]
    sub  w1, w1, w9
    bl   P_AproxDistance
    mov  w9, #MELEERANGE
    cmp  w0, w9
    b.gt .Llp_cont                        // behind and farther than 64 units
.Llp_found:
    str  x25, [x19, #MO_TARGET]
    mov  w0, #1
    fexit
.Llp_cont:
    add  w23, w23, #1
    and  w23, w23, #3
    str  w23, [x19, #MO_LASTLOOK]
    b    .Llp_loop
.Llp_fail:
    mov  w0, #0
    fexit

// ================================================================ §2 waking up
func A_look_for_a_target
    fenter
    mov  x19, x0
    str  wzr, [x19, #MO_THRESHOLD]
    ldr  x9, [x19, #MO_SUBSECTOR]
    ldr  x9, [x9, #SS_SECTOR]
    ldr  x20, [x9, #SEC_SOUNDTARGET]
    cbz  x20, .Llook_players
    ldr  w9, [x20, #MO_FLAGS]
    tst  w9, #MF_SHOOTABLE
    b.eq .Llook_players
    str  x20, [x19, #MO_TARGET]
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_AMBUSH
    b.eq .Llook_seeyou
    mov  x0, x19
    mov  x1, x20
    bl   P_CheckSight
    cbnz w0, .Llook_seeyou
.Llook_players:
    mov  x0, x19
    mov  w1, #0
    bl   enemy_LookForPlayers
    cbz  w0, .Llook_done
.Llook_seeyou:
    ldr  x21, [x19, #MO_INFO]
    ldr  w22, [x21, #MI_SEESOUND]
    cbz  w22, .Llook_state
    cmp  w22, #sfx_posit1
    b.lt 2f
    cmp  w22, #sfx_posit3
    b.gt 2f
    bl   P_Random
    mov  w9, #3
    udiv w10, w0, w9
    msub w22, w10, w9, w0
    add  w22, w22, #sfx_posit1
    b    3f
2:  cmp  w22, #sfx_bgsit1
    b.lt 3f
    cmp  w22, #sfx_bgsit2
    b.gt 3f
    bl   P_Random
    and  w22, w0, #1
    add  w22, w22, #sfx_bgsit1
3:  mov  x0, x19
    ldr  w9, [x19, #MO_TYPE]
    cmp  w9, #MT_SPIDER_MASTERMIND
    b.eq 4f
    cmp  w9, #MT_CYBERDEMON
    b.ne 5f
4:  mov  x0, #0                           // heard everywhere
5:  mov  w1, w22
    bl   S_StartSound
.Llook_state:
    mov  x0, x19
    ldr  w1, [x21, #MI_SEESTATE]
    bl   P_SetMobjState
.Llook_done:
    fexit

// ================================================================ §3.1 melee reach
// x0 = actor -> w0
enemy_CheckMeleeRange:
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_TARGET]
    cbz  x20, .Lmr_no
    ldr  w0, [x20, #MO_X]
    ldr  w9, [x19, #MO_X]
    sub  w0, w0, w9
    ldr  w1, [x20, #MO_Y]
    ldr  w9, [x19, #MO_Y]
    sub  w1, w1, w9
    bl   P_AproxDistance
    ldr  x9, [x20, #MO_INFO]
    ldr  w9, [x9, #MI_RADIUS]
    add  w9, w9, #44<<4, lsl #12
    cmp  w0, w9
    b.ge .Lmr_no
    mov  x0, x19
    mov  x1, x20
    bl   P_CheckSight
    fexit
.Lmr_no:
    mov  w0, #0
    fexit

// ================================================================ §3.2 deciding to shoot
// x0 = actor -> w0
enemy_CheckMissileRange:
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_TARGET]
    mov  x1, x20
    bl   P_CheckSight
    cbz  w0, .Lmsr_no
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_JUST_HURT
    b.eq 1f
    bic  w9, w9, #MF_JUST_HURT
    str  w9, [x19, #MO_FLAGS]
    b    .Lmsr_yes
1:  ldr  w9, [x19, #MO_REACTIONTIME]
    cbnz w9, .Lmsr_no
    ldr  w0, [x20, #MO_X]
    ldr  w9, [x19, #MO_X]
    sub  w0, w0, w9
    ldr  w1, [x20, #MO_Y]
    ldr  w9, [x19, #MO_Y]
    sub  w1, w1, w9
    bl   P_AproxDistance
    sub  w21, w0, #(64)<<4, lsl #12
    ldr  x9, [x19, #MO_INFO]
    ldr  w9, [x9, #MI_MELEESTATE]
    cbnz w9, 2f
    sub  w21, w21, #(128)<<4, lsl #12
2:  asr  w21, w21, #16
    ldr  w9, [x19, #MO_TYPE]
    cmp  w9, #MT_ARCH_VILE
    b.ne 3f
    cmp  w21, #896
    b.gt .Lmsr_no
    b    5f
3:  cmp  w9, #MT_REVENANT
    b.ne 4f
    cmp  w21, #196
    b.lt .Lmsr_no
    asr  w21, w21, #1
    b    5f
4:  cmp  w9, #MT_CYBERDEMON
    b.eq 41f
    cmp  w9, #MT_SPIDER_MASTERMIND
    b.eq 41f
    cmp  w9, #MT_LOST_SOUL
    b.ne 5f
41: asr  w21, w21, #1
5:  mov  w10, #200
    cmp  w21, w10
    csel w21, w10, w21, gt
    cmp  w9, #MT_CYBERDEMON
    b.ne 6f
    mov  w10, #160
    cmp  w21, w10
    csel w21, w10, w21, gt
6:  bl   P_Random
    cmp  w0, w21
    b.lt .Lmsr_no
.Lmsr_yes:
    mov  w0, #1
    fexit
.Lmsr_no:
    mov  w0, #0
    fexit

// ================================================================ §4.1 taking a step
// x0 = actor -> w0
enemy_Move:
    fenter
    mov  x19, x0
    ldr  w20, [x19, #MO_MOVEDIR]
    cmp  w20, #DI_NODIR
    b.eq .Lmv_fail
    b.hi .Lmv_weird
    ldr  x9, [x19, #MO_INFO]
    ldr  w9, [x9, #MI_SPEED]
    adrl x10, enemy_xspeed
    ldr  w11, [x10, w20, uxtw #2]
    adrl x10, enemy_yspeed
    ldr  w12, [x10, w20, uxtw #2]
    ldr  w1, [x19, #MO_X]
    madd w1, w9, w11, w1
    ldr  w2, [x19, #MO_Y]
    madd w2, w9, w12, w2
    mov  x0, x19
    bl   P_TryMove
    cbz  w0, .Lmv_blocked
    ldr  w9, [x19, #MO_FLAGS]
    bic  w9, w9, #MF_ADJUSTING_HEIGHT
    str  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_FLOATS
    b.ne .Lmv_ok
    ldr  w10, [x19, #MO_FLOORZ]
    str  w10, [x19, #MO_Z]
.Lmv_ok:
    mov  w0, #1
    fexit
.Lmv_blocked:
    // case 1: floating monster that would fit at another height
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_FLOATS
    b.eq 2f
    ldrw w10, floatok
    cbz  w10, 2f
    ldr  w11, [x19, #MO_Z]
    ldrw w12, tmfloorz
    mov  w13, #FLOATSPEED
    cmp  w11, w12
    b.lt 1f
    neg  w13, w13
1:  add  w11, w11, w13
    str  w11, [x19, #MO_Z]
    orr  w9, w9, #MF_ADJUSTING_HEIGHT
    str  w9, [x19, #MO_FLAGS]
    b    .Lmv_ok
2:  // case 2: no touched lines (a count of -1 also counts as none, 13.2 #27)
    ldrw w9, numspechit
    cmp  w9, #0
    b.le .Lmv_fail
    // case 3: use the touched lines from last to first; the count ends at -1
    mov  w10, #DI_NODIR
    str  w10, [x19, #MO_MOVEDIR]
    mov  w21, #0
3:  ldrw w9, numspechit
    sub  w10, w9, #1
    strw w10, numspechit
    cbz  w9, 4f
    adrl x11, spechit
    ldr  x1, [x11, w10, sxtw #3]
    mov  x0, x19
    mov  w2, #0
    bl   P_UseSpecialLine
    cbz  w0, 3b
    mov  w21, #1
    b    3b
4:  mov  w0, w21
    fexit
.Lmv_fail:
    mov  w0, #0
    fexit
.Lmv_weird:
    adrl x0, enemy_str_movedir
    bl   I_Error

// ================================================================ §4.2 trying a direction (direction already set)
// x0 = actor -> w0
enemy_TryWalk:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    bl   enemy_Move
    cbz  w0, 1f
    bl   P_Random
    and  w0, w0, #15
    str  w0, [x19, #MO_MOVECOUNT]
    mov  w0, #1
1:  ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// x19 = actor, w1 = direction: set it and try -> w0
enemy_TryDir:
    str  w1, [x19, #MO_MOVEDIR]
    mov  x0, x19
    b    enemy_TryWalk

// ================================================================ §4.3 choosing a new direction
// x0 = actor
enemy_NewChaseDir:
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, .Lncd_notarget
    ldr  w20, [x19, #MO_MOVEDIR]          // old
    adrl x10, enemy_opposite
    ldrb w21, [x10, w20, uxtw]            // back
    ldr  w22, [x9, #MO_X]
    ldr  w10, [x19, #MO_X]
    sub  w22, w22, w10                    // deltax
    ldr  w23, [x9, #MO_Y]
    ldr  w10, [x19, #MO_Y]
    sub  w23, w23, w10                    // deltay
    mov  w10, #10*FRACUNIT
    neg  w11, w10
    // x wish
    mov  w24, #DI_NODIR
    cmp  w22, w10
    b.le 1f
    mov  w24, #DI_EAST
    b    2f
1:  cmp  w22, w11
    b.ge 2f
    mov  w24, #DI_WEST
2:  // y wish
    mov  w25, #DI_NODIR
    cmp  w23, w11
    b.ge 3f
    mov  w25, #DI_SOUTH
    b    4f
3:  cmp  w23, w10
    b.le 4f
    mov  w25, #DI_NORTH
4:  // 1. diagonal
    cmp  w24, #DI_NODIR
    b.eq 5f
    cmp  w25, #DI_NODIR
    b.eq 5f
    cmp  w23, #0
    cset w9, lt
    cmp  w22, #0
    cset w10, gt
    add  w9, w10, w9, lsl #1
    adrl x10, enemy_diags
    ldrb w1, [x10, w9, uxtw]
    str  w1, [x19, #MO_MOVEDIR]
    cmp  w1, w21
    b.eq 5f
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
5:  // 2. straight: one draw always
    bl   P_Random
    cmp  w0, #200
    b.gt 6f
    cmp  w23, #0
    cneg w9, w23, lt
    cmp  w22, #0
    cneg w10, w22, lt
    cmp  w9, w10
    b.le 7f
6:  mov  w9, w24
    mov  w24, w25
    mov  w25, w9
7:  cmp  w24, w21
    b.ne 8f
    mov  w24, #DI_NODIR
8:  cmp  w25, w21
    b.ne 9f
    mov  w25, #DI_NODIR
9:  cmp  w24, #DI_NODIR
    b.eq 10f
    mov  w1, w24
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
10: cmp  w25, #DI_NODIR
    b.eq 11f
    mov  w1, w25
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
11: // 3. old way
    cmp  w20, #DI_NODIR
    b.eq 12f
    mov  w1, w20
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
12: // 4. any way
    bl   P_Random
    tbz  w0, #0, 15f
    mov  w26, #DI_EAST
13: cmp  w26, w21
    b.eq 14f
    mov  w1, w26
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
14: add  w26, w26, #1
    cmp  w26, #DI_SOUTHEAST
    b.le 13b
    b    18f
15: mov  w26, #DI_SOUTHEAST
16: cmp  w26, w21
    b.eq 17f
    mov  w1, w26
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
17: subs w26, w26, #1
    b.ge 16b
18: // 5. back
    cmp  w21, #DI_NODIR
    b.eq 19f
    mov  w1, w21
    bl   enemy_TryDir
    cbnz w0, .Lncd_done
19: mov  w9, #DI_NODIR
    str  w9, [x19, #MO_MOVEDIR]
.Lncd_done:
    fexit
.Lncd_notarget:
    adrl x0, enemy_str_nochase
    bl   I_Error

// ================================================================ §5 chasing
func A_chase
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_INFO]
    // 1. reaction
    ldr  w9, [x19, #MO_REACTIONTIME]
    cbz  w9, 1f
    sub  w9, w9, #1
    str  w9, [x19, #MO_REACTIONTIME]
1:  // 2. loyalty
    ldr  w9, [x19, #MO_THRESHOLD]
    cbz  w9, 3f
    ldr  x10, [x19, #MO_TARGET]
    cbz  x10, 2f
    ldr  w11, [x10, #MO_HEALTH]
    cmp  w11, #0
    b.le 2f
    sub  w9, w9, #1
    str  w9, [x19, #MO_THRESHOLD]
    b    3f
2:  str  wzr, [x19, #MO_THRESHOLD]
3:  // 3. turning
    ldr  w9, [x19, #MO_MOVEDIR]
    cmp  w9, #8
    b.hs 4f
    ldr  w10, [x19, #MO_ANGLE]
    and  w10, w10, #0xE0000000
    sub  w11, w10, w9, lsl #29
    mov  w12, #ANG45
    cmp  w11, #0
    b.eq 31f
    b.lt 30f
    sub  w10, w10, w12
    b    31f
30: add  w10, w10, w12
31: str  w10, [x19, #MO_ANGLE]
4:  // 4. lost target
    ldr  x10, [x19, #MO_TARGET]
    cbz  x10, 41f
    ldr  w11, [x10, #MO_FLAGS]
    tst  w11, #MF_SHOOTABLE
    b.ne 5f
41: mov  x0, x19
    mov  w1, #1
    bl   enemy_LookForPlayers
    cbnz w0, .Lch_done
    mov  x0, x19
    ldr  w1, [x20, #MI_SPAWNSTATE]
    bl   P_SetMobjState
    b    .Lch_done
5:  // 5. pause after an attack
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_JUST_ATTACKED
    b.eq 6f
    bic  w9, w9, #MF_JUST_ATTACKED
    str  w9, [x19, #MO_FLAGS]
    ldrw w10, gameskill
    cmp  w10, #sk_nightmare
    b.eq .Lch_done
    ldrw w10, fastparm
    cbnz w10, .Lch_done
    mov  x0, x19
    bl   enemy_NewChaseDir
    b    .Lch_done
6:  // 6. melee
    ldr  w9, [x20, #MI_MELEESTATE]
    cbz  w9, 7f
    mov  x0, x19
    bl   enemy_CheckMeleeRange
    cbz  w0, 7f
    ldr  w1, [x20, #MI_ATTACKSOUND]
    cbz  w1, 61f
    mov  x0, x19
    bl   S_StartSound
61: mov  x0, x19
    ldr  w1, [x20, #MI_MELEESTATE]
    bl   P_SetMobjState
    b    .Lch_done
7:  // 7. shooting
    ldr  w9, [x20, #MI_MISSILESTATE]
    cbz  w9, 8f
    ldrw w10, gameskill
    cmp  w10, #sk_nightmare
    b.ge 71f
    ldrw w10, fastparm
    cbnz w10, 71f
    ldr  w10, [x19, #MO_MOVECOUNT]
    cbnz w10, 8f
71: mov  x0, x19
    bl   enemy_CheckMissileRange
    cbz  w0, 8f
    mov  x0, x19
    ldr  w1, [x20, #MI_MISSILESTATE]
    bl   P_SetMobjState
    ldr  w9, [x19, #MO_FLAGS]
    orr  w9, w9, #MF_JUST_ATTACKED
    str  w9, [x19, #MO_FLAGS]
    b    .Lch_done
8:  // 8. changing player
    ldrw w9, netgame
    cbz  w9, 9f
    ldr  w9, [x19, #MO_THRESHOLD]
    cbnz w9, 9f
    mov  x0, x19
    ldr  x1, [x19, #MO_TARGET]
    bl   P_CheckSight
    cbnz w0, 9f
    mov  x0, x19
    mov  w1, #1
    bl   enemy_LookForPlayers
    cbnz w0, .Lch_done
9:  // 9. walking
    ldr  w9, [x19, #MO_MOVECOUNT]
    subs w9, w9, #1
    str  w9, [x19, #MO_MOVECOUNT]
    b.lt 91f
    mov  x0, x19
    bl   enemy_Move
    cbnz w0, 10f
91: mov  x0, x19
    bl   enemy_NewChaseDir
10: // 10. noise
    ldr  w21, [x20, #MI_ACTIVESOUND]
    cbz  w21, .Lch_done
    bl   P_Random
    cmp  w0, #3
    b.ge .Lch_done
    mov  x0, x19
    mov  w1, w21
    bl   S_StartSound
.Lch_done:
    fexit

// chase with a footstep sound (§12)
func A_chase_with_hoof_step
    mov  w1, #sfx_hoof
    b    enemy_ChaseStep
func A_chase_with_metal_step
    mov  w1, #sfx_metal
    b    enemy_ChaseStep
func A_chase_with_arachnotron_step
    mov  w1, #sfx_bspwlk
enemy_ChaseStep:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    bl   S_StartSound
    mov  x0, x19
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    b    A_chase

// ================================================================ §6.1 facing the target
func A_face_target
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_TARGET]
    cbz  x20, 1f
    ldr  w9, [x19, #MO_FLAGS]
    bic  w9, w9, #MF_AMBUSH
    str  w9, [x19, #MO_FLAGS]
    ldr  w0, [x19, #MO_X]
    ldr  w1, [x19, #MO_Y]
    ldr  w2, [x20, #MO_X]
    ldr  w3, [x20, #MO_Y]
    bl   R_PointToAngle2
    str  w0, [x19, #MO_ANGLE]
    ldr  w9, [x20, #MO_FLAGS]
    tst  w9, #MF_SHADOWED
    b.eq 1f
    bl   enemy_Spread
    ldr  w9, [x19, #MO_ANGLE]
    add  w9, w9, w0, lsl #21
    str  w9, [x19, #MO_ANGLE]
1:  fexit

// ================================================================ §6.2 bullets
// x0 = actor, w1 = bullets, w2 = slope: each bullet spread 20, damage roll 5 x 3, fire
enemy_FireBullets:
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, w2
    ldr  w22, [x19, #MO_ANGLE]
1:  bl   enemy_Spread
    add  w23, w22, w0, lsl #20
    mov  w0, #5
    mov  w1, #3
    bl   enemy_Roll
    mov  w4, w0
    mov  x0, x19
    mov  w1, w23
    mov  w2, #MISSILERANGE
    mov  w3, w21
    bl   P_LineAttack
    subs w20, w20, #1
    b.gt 1b
    fexit

// x0 = actor -> w0 = slope of an aim along its angle over gun range
enemy_Aim:
    ldr  w1, [x0, #MO_ANGLE]
    mov  w2, #MISSILERANGE
    b    P_AimLineAttack

func A_zombieman_shot
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    mov  x0, x19
    bl   enemy_Aim
    mov  w20, w0
    mov  x0, x19
    mov  w1, #sfx_pistol
    bl   S_StartSound
    mov  x0, x19
    mov  w1, #1
    mov  w2, w20
    bl   enemy_FireBullets
1:  fexit

func A_shotgun_guy_shot
    mov  w1, #3
    b    enemy_ShotgunShot
func A_chaingunner_shot
    mov  w1, #1
// x0 = actor, w1 = bullets: sound shotgn, face, aim, fire
enemy_ShotgunShot:
    fenter
    mov  x19, x0
    mov  w21, w1
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    mov  w1, #sfx_shotgn
    bl   S_StartSound
    mov  x0, x19
    bl   A_face_target
    mov  x0, x19
    bl   enemy_Aim
    mov  w2, w0
    mov  x0, x19
    mov  w1, w21
    bl   enemy_FireBullets
1:  fexit

// keeping on firing (§6.2)
func A_chaingunner_keeps_firing
    mov  w1, #40
    b    enemy_Refire
func A_mastermind_keeps_firing
    mov  w1, #10
enemy_Refire:
    fenter
    mov  x19, x0
    mov  w20, w1
    bl   A_face_target
    bl   P_Random
    cmp  w0, w20
    b.lt 2f
    ldr  x1, [x19, #MO_TARGET]
    cbz  x1, 1f
    ldr  w9, [x1, #MO_HEALTH]
    cmp  w9, #0
    b.le 1f
    mov  x0, x19
    bl   P_CheckSight
    cbnz w0, 2f
1:  mov  x0, x19
    ldr  x9, [x19, #MO_INFO]
    ldr  w1, [x9, #MI_SEESTATE]
    bl   P_SetMobjState
2:  fexit

// ================================================================ §6.3 claws, bites and simple missiles
// x0 = actor, w1 = face (0/1), w2 = strike sound (0 = none), w3 = roll s, w4 = roll k (0 = never strikes),
// w5 = missile type (-1 = none)
enemy_MeleeOrMissile:
    fenter
    mov  x19, x0
    mov  w21, w2
    mov  w22, w3
    mov  w23, w4
    mov  w24, w5
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, .Lmom_done
    cbz  w1, 1f
    bl   A_face_target
1:  cbz  w23, 3f
    mov  x0, x19
    bl   enemy_CheckMeleeRange
    cbz  w0, 3f
    cbz  w21, 2f
    mov  x0, x19
    mov  w1, w21
    bl   S_StartSound
2:  mov  w0, w22
    mov  w1, w23
    bl   enemy_Roll
    mov  w3, w0
    ldr  x0, [x19, #MO_TARGET]
    mov  x1, x19
    mov  x2, x19
    bl   P_DamageMobj
    b    .Lmom_done
3:  tbnz w24, #31, .Lmom_done
    mov  x0, x19
    ldr  x1, [x19, #MO_TARGET]
    mov  w2, w24
    bl   P_SpawnMissile
.Lmom_done:
    fexit

func A_imp_attack
    mov  w1, #1
    mov  w2, #sfx_claw
    mov  w3, #8
    mov  w4, #3
    mov  w5, #MT_IMP_SHOT
    b    enemy_MeleeOrMissile
func A_demon_bite
    mov  w1, #1
    mov  w2, #0
    mov  w3, #10
    mov  w4, #4
    mov  w5, #-1
    b    enemy_MeleeOrMissile
func A_cacodemon_attack
    mov  w1, #1
    mov  w2, #0
    mov  w3, #6
    mov  w4, #10
    mov  w5, #MT_CACODEMON_SHOT
    b    enemy_MeleeOrMissile
func A_baron_attack
    mov  w1, #0                           // doesn't face (§10.5)
    mov  w2, #sfx_claw
    mov  w3, #8
    mov  w4, #10
    mov  w5, #MT_BARON_SHOT
    b    enemy_MeleeOrMissile
func A_cyberdemon_rocket
    mov  w1, #1
    mov  w2, #0
    mov  w3, #1
    mov  w4, #0
    mov  w5, #MT_ROCKET
    b    enemy_MeleeOrMissile
func A_arachnotron_shot
    mov  w1, #1
    mov  w2, #0
    mov  w3, #1
    mov  w4, #0
    mov  w5, #MT_ARACHNOTRON_SHOT
    b    enemy_MeleeOrMissile

// revenant: before the punch
func A_revenant_swing
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    mov  x0, x19
    mov  w1, #sfx_skeswg
    bl   S_StartSound
1:  fexit

// revenant punch: face, roll, then sound skepch, then damage
func A_revenant_punch
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    mov  x0, x19
    bl   enemy_CheckMeleeRange
    cbz  w0, 1f
    mov  w0, #10
    mov  w1, #6
    bl   enemy_Roll
    mov  w20, w0
    mov  x0, x19
    mov  w1, #sfx_skepch
    bl   S_StartSound
    ldr  x0, [x19, #MO_TARGET]
    mov  x1, x19
    mov  x2, x19
    mov  w3, w20
    bl   P_DamageMobj
1:  fexit

// ================================================================ §6.4 revenant homing missile
func A_revenant_launch
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    ldr  w9, [x19, #MO_Z]
    add  w9, w9, #(16)<<4, lsl #12
    str  w9, [x19, #MO_Z]
    mov  x0, x19
    ldr  x1, [x19, #MO_TARGET]
    mov  w2, #MT_REVENANT_MISSILE
    bl   P_SpawnMissile
    ldr  w9, [x19, #MO_Z]
    sub  w9, w9, #(16)<<4, lsl #12
    str  w9, [x19, #MO_Z]
    ldr  w9, [x0, #MO_X]
    ldr  w10, [x0, #MO_MOMX]
    add  w9, w9, w10
    str  w9, [x0, #MO_X]
    ldr  w9, [x0, #MO_Y]
    ldr  w10, [x0, #MO_MOMY]
    add  w9, w9, w10
    str  w9, [x0, #MO_Y]
    ldr  x9, [x19, #MO_TARGET]
    str  x9, [x0, #MO_TRACER]
1:  fexit

func A_homing
    fenter
    mov  x19, x0
    ldrw w9, gametic
    tst  w9, #3
    b.ne .Lhm_done
    // 1. puff
    ldr  w0, [x19, #MO_X]
    ldr  w1, [x19, #MO_Y]
    ldr  w2, [x19, #MO_Z]
    bl   P_SpawnPuff
    // 2. smoke
    ldr  w0, [x19, #MO_X]
    ldr  w9, [x19, #MO_MOMX]
    sub  w0, w0, w9
    ldr  w1, [x19, #MO_Y]
    ldr  w9, [x19, #MO_MOMY]
    sub  w1, w1, w9
    ldr  w2, [x19, #MO_Z]
    mov  w3, #MT_SMOKE
    bl   P_SpawnMobj
    mov  x20, x0
    mov  w9, #FRACUNIT
    str  w9, [x20, #MO_MOMZ]
    bl   P_Random
    and  w0, w0, #3
    ldr  w9, [x20, #MO_TICS]
    sub  w9, w9, w0
    cmp  w9, #1
    mov  w10, #1
    csel w9, w10, w9, lt
    str  w9, [x20, #MO_TICS]
    // 3. second target
    ldr  x21, [x19, #MO_TRACER]
    cbz  x21, .Lhm_done
    ldr  w9, [x21, #MO_HEALTH]
    cmp  w9, #0
    b.le .Lhm_done
    // 4. turn
    ldr  w0, [x19, #MO_X]
    ldr  w1, [x19, #MO_Y]
    ldr  w2, [x21, #MO_X]
    ldr  w3, [x21, #MO_Y]
    bl   R_PointToAngle2                   // w0 = exact
    ldr  w9, [x19, #MO_ANGLE]
    cmp  w0, w9
    b.eq 3f
    mov  w12, #TRACEANGLE
    mov  w13, #ANG180
    sub  w10, w0, w9
    cmp  w10, w13
    b.ls 1f
    sub  w9, w9, w12                      // clockwise
    sub  w10, w0, w9
    cmp  w10, w13
    csel w9, w0, w9, lo
    b    2f
1:  add  w9, w9, w12                      // counter-clockwise
    sub  w10, w0, w9
    cmp  w10, w13
    csel w9, w0, w9, hi
2:  str  w9, [x19, #MO_ANGLE]
3:  // 5. momentum
    mov  x0, x19
    ldr  w1, [x19, #MO_ANGLE]
    bl   enemy_SetMomFromAngle
    // 6. climb
    ldr  w0, [x21, #MO_X]
    ldr  w9, [x19, #MO_X]
    sub  w0, w0, w9
    ldr  w1, [x21, #MO_Y]
    ldr  w9, [x19, #MO_Y]
    sub  w1, w1, w9
    bl   P_AproxDistance
    ldr  x9, [x19, #MO_INFO]
    ldr  w9, [x9, #MI_SPEED]
    sdiv w0, w0, w9
    cmp  w0, #1
    mov  w10, #1
    csel w0, w10, w0, lt
    ldr  w9, [x21, #MO_Z]
    add  w9, w9, #(40)<<4, lsl #12
    ldr  w10, [x19, #MO_Z]
    sub  w9, w9, w10
    sdiv w9, w9, w0
    ldr  w10, [x19, #MO_MOMZ]
    mov  w11, #FRACUNIT/8
    cmp  w9, w10
    b.ge 4f
    neg  w11, w11
4:  add  w10, w10, w11
    str  w10, [x19, #MO_MOMZ]
.Lhm_done:
    fexit

// ================================================================ §6.5 mancubus
func A_mancubus_ready
    fenter
    mov  x19, x0
    bl   A_face_target
    mov  x0, x19
    mov  w1, #sfx_manatk
    bl   S_StartSound
    fexit

func A_mancubus_volley_1
    mov  w1, #FATSPREAD
    mov  w2, #0
    mov  w3, #FATSPREAD
    b    enemy_FatVolley
func A_mancubus_volley_2
    mov  w1, #-FATSPREAD
    mov  w2, #0
    mov  w3, #-2*FATSPREAD
    b    enemy_FatVolley
func A_mancubus_volley_3
    mov  w1, #0
    mov  w2, #-FATSPREAD/2
    mov  w3, #FATSPREAD/2
// x0 = actor, w1 = own turn, w2 = first shot turn, w3 = second shot turn (0 = straight)
enemy_FatVolley:
    fenter
    mov  x19, x0
    mov  w20, w1
    mov  w21, w2
    mov  w22, w3
    bl   A_face_target
    ldr  w9, [x19, #MO_ANGLE]
    add  w9, w9, w20
    str  w9, [x19, #MO_ANGLE]
    ldr  x23, [x19, #MO_TARGET]
    cbnz x23, 1f
    adrl x23, enemy_nulltarget
1:  mov  w24, w21
    bl   .Lfat_shot
    mov  w24, w22
    bl   .Lfat_shot
    fexit
// local: launch one shot at x23, turn it by w24
.Lfat_shot:
    stp  x29, x30, [sp, #-16]!
    mov  x29, sp
    mov  x0, x19
    mov  x1, x23
    mov  w2, #MT_MANCUBUS_SHOT
    bl   P_SpawnMissile
    cbz  w24, 1f
    ldr  w1, [x0, #MO_ANGLE]
    add  w1, w1, w24
    str  w1, [x0, #MO_ANGLE]
    bl   enemy_SetMomFromAngle
1:  ldp  x29, x30, [sp], #16
    ret

// ================================================================ §6.6 arch-vile
// blockmap callback: x0 = thing -> w0 = 0 when a corpse to raise is found
enemy_VileCheck:
    fenter
    mov  x19, x0
    ldr  w9, [x19, #MO_FLAGS]
    tst  w9, #MF_CORPSE
    b.eq .Lvc_go
    ldr  w9, [x19, #MO_TICS]
    cmn  w9, #1
    b.ne .Lvc_go
    ldr  x20, [x19, #MO_INFO]
    ldr  w9, [x20, #MI_RAISESTATE]
    cbz  w9, .Lvc_go
    ldr  w9, [x20, #MI_RADIUS]
    adrl x10, mobjinfo
    ldr  w10, [x10, #MT_ARCH_VILE*MI_SIZE+MI_RADIUS]
    add  w9, w9, w10                      // maxdist
    ldr  w10, [x19, #MO_X]
    ldrw w11, enemy_viletryx
    sub  w10, w10, w11
    cmp  w10, #0
    cneg w10, w10, lt
    cmp  w10, w9
    b.gt .Lvc_go
    ldr  w10, [x19, #MO_Y]
    ldrw w11, enemy_viletryy
    sub  w10, w10, w11
    cmp  w10, #0
    cneg w10, w10, lt
    cmp  w10, w9
    b.gt .Lvc_go
    adrl x9, enemy_corpsehit
    str  x19, [x9]
    str  wzr, [x19, #MO_MOMX]
    str  wzr, [x19, #MO_MOMY]
    ldr  w9, [x19, #MO_HEIGHT]
    lsl  w9, w9, #2
    str  w9, [x19, #MO_HEIGHT]
    mov  x0, x19
    ldr  w1, [x19, #MO_X]
    ldr  w2, [x19, #MO_Y]
    bl   P_CheckPosition
    ldr  w9, [x19, #MO_HEIGHT]
    asr  w9, w9, #2
    str  w9, [x19, #MO_HEIGHT]
    cbz  w0, .Lvc_go
    mov  w0, #0
    fexit
.Lvc_go:
    mov  w0, #1
    fexit

func A_arch_vile_chase
    fenter
    mov  x19, x0
    ldr  w9, [x19, #MO_MOVEDIR]
    cmp  w9, #DI_NODIR
    b.eq .Lvch_chase
    ldr  x10, [x19, #MO_INFO]
    ldr  w10, [x10, #MI_SPEED]
    adrl x11, enemy_xspeed
    ldr  w12, [x11, w9, uxtw #2]
    adrl x11, enemy_yspeed
    ldr  w13, [x11, w9, uxtw #2]
    ldr  w20, [x19, #MO_X]
    madd w20, w10, w12, w20               // viletryx
    ldr  w21, [x19, #MO_Y]
    madd w21, w10, w13, w21               // viletryy
    strw w20, enemy_viletryx
    strw w21, enemy_viletryy
    ldrw w9, bmaporgx
    ldrw w10, bmaporgy
    sub  w11, w20, w9
    sub  w22, w11, #(2*32)<<4, lsl #12
    asr  w22, w22, #MAPBLOCKSHIFT         // xl
    add  w23, w11, #(2*32)<<4, lsl #12
    asr  w23, w23, #MAPBLOCKSHIFT         // xh
    sub  w11, w21, w10
    sub  w24, w11, #(2*32)<<4, lsl #12
    asr  w24, w24, #MAPBLOCKSHIFT         // yl
    add  w25, w11, #(2*32)<<4, lsl #12
    asr  w25, w25, #MAPBLOCKSHIFT         // yh
    mov  w26, w22                         // bx
1:  cmp  w26, w23
    b.gt .Lvch_chase
    mov  w27, w24                         // by
2:  cmp  w27, w25
    b.gt 3f
    mov  w0, w26
    mov  w1, w27
    adrl x2, enemy_VileCheck
    bl   P_BlockThingsIterator
    cbz  w0, .Lvch_raise
    add  w27, w27, #1
    b    2b
3:  add  w26, w26, #1
    b    1b
.Lvch_raise:
    adrl x9, enemy_corpsehit
    ldr  x20, [x9]
    // 1. turn to the corpse, target stays
    ldr  x21, [x19, #MO_TARGET]
    str  x20, [x19, #MO_TARGET]
    mov  x0, x19
    bl   A_face_target
    str  x21, [x19, #MO_TARGET]
    // 2. heal state, slop, raise state
    mov  x0, x19
    mov  w1, #S_ARCH_VILE_HEAL_1
    bl   P_SetMobjState
    mov  x0, x20
    mov  w1, #sfx_slop
    bl   S_StartSound
    ldr  x21, [x20, #MO_INFO]
    mov  x0, x20
    ldr  w1, [x21, #MI_RAISESTATE]
    bl   P_SetMobjState
    // 3. reset
    ldr  w9, [x20, #MO_HEIGHT]
    lsl  w9, w9, #2
    str  w9, [x20, #MO_HEIGHT]
    ldr  w9, [x21, #MI_FLAGS]
    str  w9, [x20, #MO_FLAGS]
    ldr  w9, [x21, #MI_SPAWNHEALTH]
    str  w9, [x20, #MO_HEALTH]
    str  xzr, [x20, #MO_TARGET]
    fexit
.Lvch_chase:
    mov  x0, x19
    bl   A_chase
    fexit

func A_arch_vile_start
    mov  w1, #sfx_vilatk
    b    S_StartSound

// keeping the fire on the victim: x0 = fire
func A_fire_follows
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_TRACER]
    cbz  x20, 1f
    ldr  x0, [x19, #MO_TARGET]
    mov  x1, x20
    bl   P_CheckSight
    cbz  w0, 1f
    mov  x0, x19
    bl   P_UnsetThingPosition
    ldr  w9, [x20, #MO_ANGLE]
    lsr  w9, w9, #ANGLETOFINESHIFT
    adrl x10, finesine
    ldr  w11, [x10, w9, uxtw #2]
    add  x10, x10, #2048*4
    ldr  w12, [x10, w9, uxtw #2]
    mov  w13, #24*FRACUNIT
    fmul w14, w13, w12
    ldr  w15, [x20, #MO_X]
    add  w15, w15, w14
    str  w15, [x19, #MO_X]
    fmul w14, w13, w11
    ldr  w15, [x20, #MO_Y]
    add  w15, w15, w14
    str  w15, [x19, #MO_Y]
    ldr  w15, [x20, #MO_Z]
    str  w15, [x19, #MO_Z]
    mov  x0, x19
    bl   P_SetThingPosition
1:  fexit

func A_fire_follows_with_crackle
    mov  w1, #sfx_flame
    b    enemy_FireSound
func A_fire_starts
    mov  w1, #sfx_flamst
enemy_FireSound:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    bl   S_StartSound
    mov  x0, x19
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    b    A_fire_follows

// marking the victim
func A_arch_vile_mark
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    ldr  x9, [x19, #MO_TARGET]
    ldr  w0, [x9, #MO_X]
    ldr  w1, [x9, #MO_X]                  // y = target x: original mistake (§10.7)
    ldr  w2, [x9, #MO_Z]
    mov  w3, #MT_ARCH_VILE_FIRE
    bl   P_SpawnMobj
    str  x0, [x19, #MO_TRACER]
    str  x19, [x0, #MO_TARGET]
    ldr  x9, [x19, #MO_TARGET]
    str  x9, [x0, #MO_TRACER]
    bl   A_fire_follows
1:  fexit

// the blast
func A_arch_vile_blast
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    mov  x0, x19
    ldr  x1, [x19, #MO_TARGET]
    bl   P_CheckSight
    cbz  w0, 1f
    mov  x0, x19
    mov  w1, #sfx_barexp
    bl   S_StartSound
    ldr  x0, [x19, #MO_TARGET]
    mov  x1, x19
    mov  x2, x19
    mov  w3, #20
    bl   P_DamageMobj
    ldr  x20, [x19, #MO_TARGET]
    ldr  x9, [x20, #MO_INFO]
    ldr  w9, [x9, #MI_MASS]
    mov  w10, #1000*FRACUNIT & 0xffff
    movk w10, #(1000*FRACUNIT) >> 16, lsl #16
    sdiv w10, w10, w9
    str  w10, [x20, #MO_MOMZ]
    ldr  x21, [x19, #MO_TRACER]
    cbz  x21, 1f
    ldr  w9, [x19, #MO_ANGLE]
    lsr  w9, w9, #ANGLETOFINESHIFT
    adrl x10, finesine
    ldr  w11, [x10, w9, uxtw #2]
    add  x10, x10, #2048*4
    ldr  w12, [x10, w9, uxtw #2]
    mov  w13, #24*FRACUNIT
    fmul w14, w13, w12
    ldr  w15, [x20, #MO_X]
    sub  w15, w15, w14
    str  w15, [x21, #MO_X]
    fmul w14, w13, w11
    ldr  w15, [x20, #MO_Y]
    sub  w15, w15, w14
    str  w15, [x21, #MO_Y]
    mov  x0, x21
    mov  x1, x19
    mov  w2, #70
    bl   P_RadiusAttack
1:  fexit

// ================================================================ §6.7 lost soul
func A_lost_soul_charge
    fenter
    mov  x19, x0
    ldr  x20, [x19, #MO_TARGET]
    cbz  x20, 1f
    ldr  w9, [x19, #MO_FLAGS]
    orr  w9, w9, #MF_CHARGING
    str  w9, [x19, #MO_FLAGS]
    ldr  x9, [x19, #MO_INFO]
    ldr  w1, [x9, #MI_ATTACKSOUND]
    bl   S_StartSound
    mov  x0, x19
    bl   A_face_target
    ldr  w9, [x19, #MO_ANGLE]
    lsr  w9, w9, #ANGLETOFINESHIFT
    adrl x10, finesine
    ldr  w11, [x10, w9, uxtw #2]
    add  x10, x10, #2048*4
    ldr  w12, [x10, w9, uxtw #2]
    mov  w13, #SKULLSPEED
    fmul w14, w13, w12
    str  w14, [x19, #MO_MOMX]
    fmul w14, w13, w11
    str  w14, [x19, #MO_MOMY]
    ldr  w0, [x20, #MO_X]
    ldr  w9, [x19, #MO_X]
    sub  w0, w0, w9
    ldr  w1, [x20, #MO_Y]
    ldr  w9, [x19, #MO_Y]
    sub  w1, w1, w9
    bl   P_AproxDistance
    mov  w9, #SKULLSPEED
    sdiv w0, w0, w9
    cmp  w0, #1
    mov  w10, #1
    csel w0, w10, w0, lt
    ldr  w9, [x20, #MO_HEIGHT]
    ldr  w10, [x20, #MO_Z]
    add  w9, w10, w9, asr #1
    ldr  w10, [x19, #MO_Z]
    sub  w9, w9, w10
    sdiv w9, w9, w0
    str  w9, [x19, #MO_MOMZ]
1:  fexit

// ================================================================ §6.8 pain elemental
// x0 = pain elemental, w1 = angle: spit one lost soul
enemy_PainShootSkull:
    fenter
    mov  x19, x0
    mov  w20, w1
    // 1. count lost souls
    adrl x9, thinkercap
    adrl x10, P_MobjThinker
    ldr  x12, [x9, #TH_NEXT]
    mov  w11, #0
1:  cmp  x12, x9
    b.eq 3f
    ldr  x13, [x12, #TH_FUNC]
    cmp  x13, x10
    b.ne 2f
    ldr  w13, [x12, #MO_TYPE]
    cmp  w13, #MT_LOST_SOUL
    cinc w11, w11, eq
2:  ldr  x12, [x12, #TH_NEXT]
    b    1b
3:  cmp  w11, #20
    b.gt .Lps_done
    // 2. create
    ldr  x9, [x19, #MO_INFO]
    ldr  w9, [x9, #MI_RADIUS]
    adrl x10, mobjinfo
    ldr  w10, [x10, #MT_LOST_SOUL*MI_SIZE+MI_RADIUS]
    add  w9, w9, w10
    add  w9, w9, w9, lsl #1
    mov  w10, #2
    sdiv w9, w9, w10
    add  w9, w9, #(4)<<4, lsl #12              // prestep
    lsr  w10, w20, #ANGLETOFINESHIFT
    adrl x11, finesine
    ldr  w12, [x11, w10, uxtw #2]
    add  x11, x11, #2048*4
    ldr  w13, [x11, w10, uxtw #2]
    fmul w14, w9, w13
    ldr  w0, [x19, #MO_X]
    add  w0, w0, w14
    fmul w14, w9, w12
    ldr  w1, [x19, #MO_Y]
    add  w1, w1, w14
    ldr  w2, [x19, #MO_Z]
    add  w2, w2, #(8)<<4, lsl #12
    mov  w3, #MT_LOST_SOUL
    bl   P_SpawnMobj
    mov  x21, x0
    // 3. try to move it where it is
    ldr  w1, [x21, #MO_X]
    ldr  w2, [x21, #MO_Y]
    bl   P_TryMove
    cbnz w0, 4f
    mov  x0, x21
    mov  x1, x19
    mov  x2, x19
    mov  w3, #10000
    bl   P_DamageMobj
    b    .Lps_done
4:  // 4. target and charge
    ldr  x9, [x19, #MO_TARGET]
    str  x9, [x21, #MO_TARGET]
    mov  x0, x21
    bl   A_lost_soul_charge
.Lps_done:
    fexit

func A_pain_elemental_attack
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_TARGET]
    cbz  x9, 1f
    bl   A_face_target
    mov  x0, x19
    ldr  w1, [x19, #MO_ANGLE]
    bl   enemy_PainShootSkull
1:  fexit

func A_pain_elemental_death
    fenter
    mov  x19, x0
    bl   A_become_passable
    mov  w20, #ANG90
    mov  w21, #3
1:  mov  x0, x19
    ldr  w1, [x19, #MO_ANGLE]
    add  w1, w1, w20
    bl   enemy_PainShootSkull
    mov  w9, #ANG90
    add  w20, w20, w9
    subs w21, w21, #1
    b.ne 1b
    fexit

// ================================================================ §7 pain and death
func A_pain_sound
    ldr  x9, [x0, #MO_INFO]
    ldr  w1, [x9, #MI_PAINSOUND]
    cbz  w1, 1f
    b    S_StartSound
1:  ret

func A_become_passable
    ldr  w9, [x0, #MO_FLAGS]
    bic  w9, w9, #MF_SOLID
    str  w9, [x0, #MO_FLAGS]
    ret

func A_death_cry
    fenter
    mov  x19, x0
    ldr  x9, [x19, #MO_INFO]
    ldr  w20, [x9, #MI_DEATHSOUND]
    cbz  w20, 9f
    cmp  w20, #sfx_podth1
    b.lt 2f
    cmp  w20, #sfx_podth3
    b.gt 2f
    bl   P_Random
    mov  w9, #3
    udiv w10, w0, w9
    msub w20, w10, w9, w0
    add  w20, w20, #sfx_podth1
    b    3f
2:  cmp  w20, #sfx_bgdth1
    b.lt 3f
    cmp  w20, #sfx_bgdth2
    b.gt 3f
    bl   P_Random
    and  w20, w0, #1
    add  w20, w20, #sfx_bgdth1
3:  mov  x0, x19
    ldr  w9, [x19, #MO_TYPE]
    cmp  w9, #MT_SPIDER_MASTERMIND
    b.eq 4f
    cmp  w9, #MT_CYBERDEMON
    b.ne 5f
4:  mov  x0, #0
5:  mov  w1, w20
    bl   S_StartSound
9:  fexit

func A_gib_sound
    mov  w1, #sfx_slop
    b    S_StartSound

func A_player_death_cry
    mov  w1, #sfx_pldeth
    ldrw w9, gamemode
    cmp  w9, #GM_COMMERCIAL
    b.ne 1f
    ldr  w9, [x0, #MO_HEALTH]
    cmn  w9, #50
    b.ge 1f
    mov  w1, #sfx_pdiehi
1:  b    S_StartSound

func A_explode
    ldr  x1, [x0, #MO_TARGET]
    mov  w2, #128
    b    P_RadiusAttack

// ================================================================ §7.1 last boss of a level (ch 16 §16.5.2)
func A_last_boss
    fenter
    mov  x19, x0
    ldr  w20, [x19, #MO_TYPE]
    ldrw w21, gamemap
    ldrw w22, gameepisode
    ldrw w9, gamemode
    cmp  w9, #GM_COMMERCIAL
    b.ne 1f
    // Doom II: MAP07, mancubus or arachnotron
    cmp  w21, #7
    b.ne .Llb_done
    cmp  w20, #MT_MANCUBUS
    b.eq .Llb_check
    cmp  w20, #MT_ARACHNOTRON
    b.eq .Llb_check
    b    .Llb_done
1:  ldrw w9, gameversion
    cmp  w9, #GV_ULTIMATE
    b.ge 2f
    // before Ultimate: any boss on map 8, a baron only in episode 1
    cmp  w21, #8
    b.ne .Llb_done
    cmp  w20, #MT_BARON
    b.ne .Llb_check
    cmp  w22, #1
    b.ne .Llb_done
    b    .Llb_check
2:  // from Ultimate on: table of §7.1
    cmp  w22, #1
    b.ne 3f
    cmp  w21, #8
    b.ne .Llb_done
    cmp  w20, #MT_BARON
    b.ne .Llb_done
    b    .Llb_check
3:  cmp  w22, #2
    b.ne 4f
    cmp  w21, #8
    b.ne .Llb_done
    cmp  w20, #MT_CYBERDEMON
    b.ne .Llb_done
    b    .Llb_check
4:  cmp  w22, #3
    b.ne 5f
    cmp  w21, #8
    b.ne .Llb_done
    cmp  w20, #MT_SPIDER_MASTERMIND
    b.ne .Llb_done
    b    .Llb_check
5:  cmp  w22, #4
    b.ne 7f
    cmp  w21, #6
    b.ne 6f
    cmp  w20, #MT_CYBERDEMON
    b.ne .Llb_done
    b    .Llb_check
6:  cmp  w21, #8
    b.ne .Llb_done
    cmp  w20, #MT_SPIDER_MASTERMIND
    b.ne .Llb_done
    b    .Llb_check
7:  cmp  w21, #8
    b.ne .Llb_done
.Llb_check:
    // a player in the game with health left
    adrl x9, playeringame
    adrl x10, players
    mov  w11, #0
8:  ldr  w12, [x9, w11, uxtw #2]
    cbz  w12, 81f
    mov  w13, #PLAYER_SIZE
    umaddl x13, w11, w13, x10
    ldr  w13, [x13, #PL_HEALTH]
    cmp  w13, #0
    b.gt 82f
81: add  w11, w11, #1
    cmp  w11, #MAXPLAYERS
    b.lt 8b
    b    .Llb_done
82: // no other of the same type alive
    mov  x0, x19
    bl   enemy_OtherAlive
    cbnz w0, .Llb_done
    // what happens
    adrl x23, enemy_junkline
    ldrw w9, gamemode
    cmp  w9, #GM_COMMERCIAL
    b.ne 10f
    cmp  w20, #MT_MANCUBUS
    b.ne 9f
    mov  w9, #666
    strh w9, [x23, #LN_TAG]
    mov  x0, x23
    mov  w1, #FLOOR_LOWERTOLOWEST
    bl   EV_DoFloor
    b    .Llb_done
9:  mov  w9, #667
    strh w9, [x23, #LN_TAG]
    mov  x0, x23
    mov  w1, #FLOOR_RAISETOTEXTURE
    bl   EV_DoFloor
    b    .Llb_done
10: cmp  w22, #1
    b.eq 11f
    cmp  w22, #4
    b.ne 13f
    cmp  w21, #6
    b.eq 12f
    cmp  w21, #8
    b.ne 13f
11: mov  w9, #666
    strh w9, [x23, #LN_TAG]
    mov  x0, x23
    mov  w1, #FLOOR_LOWERTOLOWEST
    bl   EV_DoFloor
    b    .Llb_done
12: mov  w9, #666
    strh w9, [x23, #LN_TAG]
    mov  x0, x23
    mov  w1, #DOOR_BLAZEOPEN
    bl   EV_DoDoor
    b    .Llb_done
13: bl   G_ExitLevel
.Llb_done:
    fexit

// Commander Keen (§7.1)
func A_last_Keen
    fenter
    mov  x19, x0
    bl   A_become_passable
    mov  x0, x19
    bl   enemy_OtherAlive
    cbnz w0, 1f
    adrl x0, enemy_junkline
    mov  w9, #666
    strh w9, [x0, #LN_TAG]
    mov  w1, #DOOR_OPEN
    bl   EV_DoDoor
1:  fexit

// ================================================================ §8 Icon of Sin
func A_Icon_wakes
    fenter
    adrl x9, thinkercap
    adrl x10, P_MobjThinker
    adrl x11, enemy_braintargets
    mov  w12, #0
    ldr  x13, [x9, #TH_NEXT]
1:  cmp  x13, x9
    b.eq 2f
    ldr  x14, [x13, #TH_FUNC]
    cmp  x14, x10
    b.ne 11f
    ldr  w14, [x13, #MO_TYPE]
    cmp  w14, #MT_CUBE_TARGET
    b.ne 11f
    cmp  w12, #ENEMY_MAXBRAINTARGETS
    b.hs 11f
    str  x13, [x11, w12, uxtw #3]
    add  w12, w12, #1
11: ldr  x13, [x13, #TH_NEXT]
    b    1b
2:  strw w12, enemy_numbraintargets
    strw wzr, enemy_braintargeton
    ldrw w9, levelstarttic
    strw w9, enemy_brainlevel
    mov  x0, #0
    mov  w1, #sfx_bossit
    bl   S_StartSound
    fexit

func A_Icon_pain
    mov  x0, #0
    mov  w1, #sfx_bospn
    b    S_StartSound

// x0 = x, w1 = y: one explosion (height draw, rocket, momz draw, state, duration draw)
enemy_BrainExplosion:
    fenter
    mov  w19, w0
    mov  w20, w1
    bl   P_Random
    lsl  w21, w0, #17                     // draw x 2 units
    add  w21, w21, #128
    mov  w0, w19
    mov  w1, w20
    mov  w2, w21
    mov  w3, #MT_ROCKET
    bl   P_SpawnMobj
    mov  x22, x0
    bl   P_Random
    lsl  w0, w0, #9
    str  w0, [x22, #MO_MOMZ]
    mov  x0, x22
    mov  w1, #S_ICON_EXPLOSION_1
    bl   P_SetMobjState
    bl   P_Random
    and  w0, w0, #7
    ldr  w9, [x22, #MO_TICS]
    sub  w9, w9, w0
    cmp  w9, #1
    mov  w10, #1
    csel w9, w10, w9, lt
    str  w9, [x22, #MO_TICS]
    fexit

func A_Icon_death_explosions
    fenter
    mov  x19, x0
    ldr  w20, [x19, #MO_X]
    sub  w20, w20, #(196)<<4, lsl #12
    ldr  w21, [x19, #MO_Y]
    mov  w9, #320*FRACUNIT
    sub  w21, w21, w9
    mov  w22, #65
1:  mov  w0, w20
    mov  w1, w21
    bl   enemy_BrainExplosion
    add  w20, w20, #(8)<<4, lsl #12
    subs w22, w22, #1
    b.ne 1b
    mov  x0, #0
    mov  w1, #sfx_bosdth
    bl   S_StartSound
    fexit

func A_Icon_explosion_again
    fenter
    mov  x19, x0
    bl   enemy_Spread
    ldr  w9, [x19, #MO_X]
    add  w0, w9, w0, lsl #11
    ldr  w1, [x19, #MO_Y]
    bl   enemy_BrainExplosion
    fexit

func A_Icon_ends_level
    b    G_ExitLevel

func A_spit_cube
    fenter
    mov  x19, x0
    // 1. the switch
    ldrw w9, enemy_braineasy
    eor  w9, w9, #1
    strw w9, enemy_braineasy
    ldrw w10, gameskill
    cmp  w10, #sk_easy
    b.gt 1f
    cbz  w9, .Lsc_done
1:  // no spots (13.2 #24): none listed, or the list belongs to an earlier level start / a loaded game
    ldrw w9, enemy_numbraintargets
    cbz  w9, .Lsc_done
    ldrw w10, enemy_brainlevel
    ldrw w11, levelstarttic
    cmp  w10, w11
    b.ne .Lsc_done
    // 2. current spot, advance
    ldrw w10, enemy_braintargeton
    adrl x11, enemy_braintargets
    ldr  x20, [x11, w10, uxtw #3]
    add  w10, w10, #1
    udiv w11, w10, w9
    msub w10, w11, w9, w10
    strw w10, enemy_braintargeton
    // 3. launch
    mov  x0, x19
    mov  x1, x20
    mov  w2, #MT_SPAWN_CUBE
    bl   P_SpawnMissile
    str  x20, [x0, #MO_TARGET]
    // 4. reaction time
    ldr  w9, [x20, #MO_Y]
    ldr  w10, [x19, #MO_Y]
    sub  w9, w9, w10
    ldr  w10, [x0, #MO_MOMY]
    sdiv w9, w9, w10
    ldr  x10, [x0, #MO_STATE]
    ldr  w10, [x10, #ST_TICS]
    sdiv w9, w9, w10
    str  w9, [x0, #MO_REACTIONTIME]
    // 5. sound
    mov  x0, #0
    mov  w1, #sfx_bospit
    bl   S_StartSound
.Lsc_done:
    fexit

func A_cube_flies_with_sound
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    mov  w1, #sfx_boscub
    bl   S_StartSound
    mov  x0, x19
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
func A_cube_flies
    fenter
    mov  x19, x0
    ldr  w9, [x19, #MO_REACTIONTIME]
    subs w9, w9, #1
    str  w9, [x19, #MO_REACTIONTIME]
    b.ne .Lcf_done
    ldr  x20, [x19, #MO_TARGET]
    cbnz x20, 1f
    adrl x20, enemy_nulltarget
1:  // 1. spawn fire with telept
    ldr  w0, [x20, #MO_X]
    ldr  w1, [x20, #MO_Y]
    ldr  w2, [x20, #MO_Z]
    mov  w3, #MT_SPAWN_FIRE
    bl   P_SpawnMobj
    mov  w1, #sfx_telept
    bl   S_StartSound
    // 2. choose the monster
    bl   P_Random
    adrl x9, enemy_cubetable
2:  ldrh w10, [x9], #4
    cmp  w0, w10
    b.hs 2b
    ldurh w21, [x9, #-2]
    // 3. create, look all around
    ldr  w0, [x20, #MO_X]
    ldr  w1, [x20, #MO_Y]
    ldr  w2, [x20, #MO_Z]
    mov  w3, w21
    bl   P_SpawnMobj
    mov  x22, x0
    mov  w1, #1
    bl   enemy_LookForPlayers
    cbz  w0, 3f
    ldr  x9, [x22, #MO_INFO]
    mov  x0, x22
    ldr  w1, [x9, #MI_SEESTATE]
    bl   P_SetMobjState
3:  // 4. telefrag
    mov  x0, x22
    ldr  w1, [x22, #MO_X]
    ldr  w2, [x22, #MO_Y]
    bl   P_TeleportMove
    // 5. remove the cube
    mov  x0, x19
    bl   P_RemoveMobj
.Lcf_done:
    fexit

    .section .rodata
    .balign 4
// (draw below, monster type) pairs, last one catches everything (§8 flying cube step 2)
enemy_cubetable:
    .hword 50, MT_IMP
    .hword 90, MT_DEMON
    .hword 120, MT_SPECTRE
    .hword 130, MT_PAIN_ELEMENTAL
    .hword 160, MT_CACODEMON
    .hword 162, MT_ARCH_VILE
    .hword 172, MT_REVENANT
    .hword 192, MT_ARACHNOTRON
    .hword 222, MT_MANCUBUS
    .hword 246, MT_HELL_KNIGHT
    .hword 0xffff, MT_BARON
