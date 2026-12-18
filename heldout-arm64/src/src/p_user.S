// p_user.S - the player's tic (agent B1, "Play 1").  Chapter 04 §9.
.include "doom.inc"

.equ MAXBOB, 16*FRACUNIT
.equ ANG5, 0x038E38E3

// P_Thrust(x0 player, w1 angle, w2 move): push along an angle
func P_Thrust
    ldr     x3, [x0, #PL_MO]
    lsr     w1, w1, #ANGLETOFINESHIFT
    adrl    x4, finesine
    add     x5, x4, #2048*4             // finecosine
    ldr     w6, [x5, w1, uxtw #2]
    ldr     w7, [x4, w1, uxtw #2]
    smull   x6, w2, w6
    asr     x6, x6, #16
    smull   x7, w2, w7
    asr     x7, x7, #16
    ldp     w8, w9, [x3, #MO_MOMX]
    add     w8, w8, w6
    add     w9, w9, w7
    stp     w8, w9, [x3, #MO_MOMX]
    ret

// -------------------------------------------------------------------------------------
// §9.3 Walking.  x19 = player (caller's), x0 = player
// -------------------------------------------------------------------------------------
.text
.balign 4
.Lmove_player:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x19, x0
    ldr     x20, [x19, #PL_MO]
    // 1. turn
    ldrsh   w0, [x19, #PL_CMD_ANGLE]
    ldr     w1, [x20, #MO_ANGLE]
    add     w1, w1, w0, lsl #16
    str     w1, [x20, #MO_ANGLE]
    // 2. player on ground
    ldr     w0, [x20, #MO_Z]
    ldr     w2, [x20, #MO_FLOORZ]
    cmp     w0, w2
    cset    w3, le
    adrp    x4, onground
    str     w3, [x4, :lo12:onground]
    cbz     w3, 2f
    // 3. forward push
    ldrsb   w2, [x19, #PL_CMD_FORWARD]
    cbz     w2, 1f
    mov     x0, x19
    ldr     w1, [x20, #MO_ANGLE]
    lsl     w2, w2, #11
    bl      P_Thrust
1:  // 4. sideways push
    ldrsb   w2, [x19, #PL_CMD_SIDE]
    cbz     w2, 2f
    mov     x0, x19
    ldr     w1, [x20, #MO_ANGLE]
    mov     w3, #ANG90
    sub     w1, w1, w3
    lsl     w2, w2, #11
    bl      P_Thrust
2:  // 5. walking animation
    ldrsb   w0, [x19, #PL_CMD_FORWARD]
    ldrsb   w1, [x19, #PL_CMD_SIDE]
    orr     w0, w0, w1
    cbz     w0, 9f
    ldr     x0, [x20, #MO_STATE]
    adrl    x1, states
    mov     x2, #S_PLAYER*STATE_SIZE
    add     x1, x1, x2
    cmp     x0, x1
    b.ne    9f
    mov     x0, x20
    mov     w1, #S_PLAYER_CHASE_1
    bl      P_SetMobjState
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// -------------------------------------------------------------------------------------
// §9.4 Eye height and bob.  x0 = player
// -------------------------------------------------------------------------------------
.balign 4
.Lcalc_height:
    ldr     x1, [x0, #PL_MO]
    ldp     w2, w3, [x1, #MO_MOMX]
    smull   x2, w2, w2
    asr     x2, x2, #16
    smull   x3, w3, w3
    asr     x3, x3, #16
    add     w2, w2, w3
    asr     w2, w2, #2
    mov     w3, #MAXBOB
    cmp     w2, w3
    csel    w2, w3, w2, gt
    str     w2, [x0, #PL_BOB]
    ldr     w4, [x1, #MO_Z]
    ldr     w5, [x0, #PL_VIEWHEIGHT]
    // in the air (or no momentum mark)
    ldr     w6, [x0, #PL_CHEATS]
    tst     w6, #CF_NOMOMENTUM
    b.ne    1f
    adrp    x6, onground
    ldr     w6, [x6, :lo12:onground]
    cbnz    w6, 2f
1:  add     w4, w4, w5
    str     w4, [x0, #PL_VIEWZ]
    ret
2:  // bob ÷ 2 (cut toward zero) times sine(409 * level clock)
    add     w2, w2, w2, lsr #31
    asr     w2, w2, #1
    adrp    x6, leveltime
    ldr     w6, [x6, :lo12:leveltime]
    mov     w7, #409
    mul     w6, w6, w7
    and     w6, w6, #FINEMASK
    adrl    x7, finesine
    ldr     w7, [x7, w6, uxtw #2]
    smull   x2, w2, w7
    asr     x2, x2, #16                 // bob (w2)
    ldr     w6, [x0, #PL_PLAYERSTATE]
    cbnz    w6, 5f                      // only alive
    ldr     w6, [x0, #PL_DELTAVIEWHEIGHT]
    add     w5, w5, w6
    mov     w7, #VIEWHEIGHT
    cmp     w5, w7
    b.le    3f
    mov     w5, w7
    mov     w6, #0
3:  ldr     w7, =VIEWHEIGHT/2
    cmp     w5, w7
    b.ge    4f
    mov     w5, w7
    cmp     w6, #0
    mov     w7, #1
    csel    w6, w7, w6, le
4:  cbz     w6, 6f
    add     w6, w6, #FRACUNIT/4
    cmp     w6, #0
    mov     w7, #1
    csel    w6, w7, w6, eq
6:  str     w5, [x0, #PL_VIEWHEIGHT]
    str     w6, [x0, #PL_DELTAVIEWHEIGHT]
5:  add     w4, w4, w5
    add     w4, w4, w2
    ldr     w6, [x1, #MO_CEILINGZ]
    sub     w6, w6, #4*FRACUNIT
    cmp     w4, w6
    csel    w4, w6, w4, gt
    str     w4, [x0, #PL_VIEWZ]
    ret

// -------------------------------------------------------------------------------------
// §9.6 Dead.  x19 = player, frame of P_PlayerThink
// -------------------------------------------------------------------------------------
.balign 4
.Ldeath_think:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x19, x0
    // 1. weapon pictures
    bl      P_MovePsprites
    // 2. eye height sinks to 6 units
    ldr     w0, [x19, #PL_VIEWHEIGHT]
    mov     w1, #6*FRACUNIT
    cmp     w0, w1
    b.le    1f
    sub     w0, w0, #FRACUNIT
1:  cmp     w0, w1
    csel    w0, w1, w0, lt
    str     w0, [x19, #PL_VIEWHEIGHT]
    str     wzr, [x19, #PL_DELTAVIEWHEIGHT]
    // 3. player on ground
    ldr     x20, [x19, #PL_MO]
    ldr     w0, [x20, #MO_Z]
    ldr     w1, [x20, #MO_FLOORZ]
    cmp     w0, w1
    cset    w0, le
    adrp    x1, onground
    str     w0, [x1, :lo12:onground]
    // 4. eye height and bob
    mov     x0, x19
    bl      .Lcalc_height
    // 5. looking at the killer
    ldr     x3, [x19, #PL_ATTACKER]
    cbz     x3, 6f
    cmp     x3, x20
    b.eq    6f
    ldp     w0, w1, [x20, #MO_X]
    ldp     w2, w3, [x3, #MO_X]
    bl      R_PointToAngle2
    ldr     w1, [x20, #MO_ANGLE]
    sub     w2, w0, w1                  // difference, unsigned
    ldr     w3, =ANG5
    cmp     w2, w3
    b.lo    2f
    neg     w4, w3
    cmp     w2, w4
    b.hi    2f
    mov     w4, #ANG180
    cmp     w2, w4
    add     w5, w1, w3
    sub     w6, w1, w3
    csel    w1, w5, w6, lo
    str     w1, [x20, #MO_ANGLE]
    b       7f
2:  str     w0, [x20, #MO_ANGLE]
6:  // red flash counter
    ldr     w0, [x19, #PL_DAMAGECOUNT]
    cbz     w0, 7f
    sub     w0, w0, #1
    str     w0, [x19, #PL_DAMAGECOUNT]
7:  // 7. use -> wait to be reborn
    ldrb    w0, [x19, #PL_CMD_BUTTONS]
    tbz     w0, #1, 9f
    mov     w0, #PST_REBORN
    str     w0, [x19, #PL_PLAYERSTATE]
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// =====================================================================================
// P_PlayerThink(x0 player): §9.2
// =====================================================================================
func P_PlayerThink
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x19, x0
    ldr     x20, [x19, #PL_MO]
    // 1. no clipping follows the cheat
    ldr     w0, [x19, #PL_CHEATS]
    ldr     w1, [x20, #MO_FLAGS]
    bic     w1, w1, #MF_NO_CLIPPING
    tst     w0, #CF_NOCLIP
    orr     w2, w1, #MF_NO_CLIPPING
    csel    w1, w2, w1, ne
    // 2. chainsaw pull
    tst     w1, #MF_JUST_ATTACKED
    b.eq    1f
    strh    wzr, [x19, #PL_CMD_ANGLE]
    mov     w2, #100
    strb    w2, [x19, #PL_CMD_FORWARD]
    strb    wzr, [x19, #PL_CMD_SIDE]
    bic     w1, w1, #MF_JUST_ATTACKED
1:  str     w1, [x20, #MO_FLAGS]
    // 3. dead
    ldr     w0, [x19, #PL_PLAYERSTATE]
    cmp     w0, #PST_DEAD
    b.ne    2f
    mov     x0, x19
    bl      .Ldeath_think
    b       .Lpt_ret
2:  // 4. reaction time or walking
    ldr     w0, [x20, #MO_REACTIONTIME]
    cbz     w0, 3f
    sub     w0, w0, #1
    str     w0, [x20, #MO_REACTIONTIME]
    b       4f
3:  mov     x0, x19
    bl      .Lmove_player
4:  // 5. eye height
    mov     x0, x19
    bl      .Lcalc_height
    // 6. sector special
    ldr     x0, [x19, #PL_MO]
    ldr     x0, [x0, #MO_SUBSECTOR]
    ldr     x0, [x0, #SS_SECTOR]
    ldrsh   w0, [x0, #SEC_SPECIAL]
    cbz     w0, 5f
    mov     x0, x19
    bl      P_PlayerInSpecialSector
5:  // 7. special command: all buttons released
    ldrb    w0, [x19, #PL_CMD_BUTTONS]
    tbz     w0, #7, 6f
    strb    wzr, [x19, #PL_CMD_BUTTONS]
    mov     w0, #0
6:  // 8. choosing a weapon (§9.5)
    tbz     w0, #2, .Lpt_use
    ubfx    w1, w0, #BT_WEAPONSHIFT, #3     // wanted weapon
    ldr     w2, [x19, #PL_READYWEAPON]
    cbnz    w1, 7f
    ldr     w3, [x19, #PL_WEAPONOWNED + wp_chainsaw*4]
    cbz     w3, 7f
    cmp     w2, #wp_chainsaw
    b.ne    71f
    ldr     w3, [x19, #PL_POWERS + pw_strength*4]
    cbnz    w3, 7f
71: mov     w1, #wp_chainsaw
7:  adrp    x3, gamemode
    ldr     w3, [x3, :lo12:gamemode]
    cmp     w3, #GM_COMMERCIAL
    b.ne    8f
    cmp     w1, #wp_shotgun
    b.ne    8f
    ldr     w4, [x19, #PL_WEAPONOWNED + wp_supershotgun*4]
    cbz     w4, 8f
    cmp     w2, #wp_supershotgun
    b.eq    8f
    mov     w1, #wp_supershotgun
8:  add     x4, x19, #PL_WEAPONOWNED
    ldr     w4, [x4, w1, uxtw #2]
    cbz     w4, .Lpt_use
    cmp     w1, w2
    b.eq    .Lpt_use
    cmp     w3, #GM_SHAREWARE
    b.ne    81f
    cmp     w1, #wp_plasma
    b.eq    .Lpt_use
    cmp     w1, #wp_bfg
    b.eq    .Lpt_use
81: str     w1, [x19, #PL_PENDINGWEAPON]
.Lpt_use:
    // 9. use
    ldrb    w0, [x19, #PL_CMD_BUTTONS]
    tbz     w0, #1, 91f
    ldr     w1, [x19, #PL_USEDOWN]
    cbnz    w1, 92f
    mov     x0, x19
    bl      P_UseLines
    mov     w1, #1
    str     w1, [x19, #PL_USEDOWN]
    b       92f
91: str     wzr, [x19, #PL_USEDOWN]
92: // 10. weapon pictures
    mov     x0, x19
    bl      P_MovePsprites
    // 11. powers and flashes (§9.7)
    ldr     w0, [x19, #PL_POWERS + pw_strength*4]
    cbz     w0, 1f
    add     w0, w0, #1
    str     w0, [x19, #PL_POWERS + pw_strength*4]
1:  ldr     w0, [x19, #PL_POWERS + pw_invulnerability*4]
    cbz     w0, 2f
    sub     w0, w0, #1
    str     w0, [x19, #PL_POWERS + pw_invulnerability*4]
2:  ldr     w0, [x19, #PL_POWERS + pw_invisibility*4]
    cbz     w0, 3f
    subs    w0, w0, #1
    str     w0, [x19, #PL_POWERS + pw_invisibility*4]
    b.ne    3f
    ldr     x1, [x19, #PL_MO]
    ldr     w2, [x1, #MO_FLAGS]
    bic     w2, w2, #MF_SHADOWED
    str     w2, [x1, #MO_FLAGS]
3:  ldr     w0, [x19, #PL_POWERS + pw_infrared*4]
    cbz     w0, 4f
    sub     w0, w0, #1
    str     w0, [x19, #PL_POWERS + pw_infrared*4]
4:  ldr     w0, [x19, #PL_POWERS + pw_ironfeet*4]
    cbz     w0, 5f
    sub     w0, w0, #1
    str     w0, [x19, #PL_POWERS + pw_ironfeet*4]
5:  ldr     w0, [x19, #PL_DAMAGECOUNT]
    cbz     w0, 6f
    sub     w0, w0, #1
    str     w0, [x19, #PL_DAMAGECOUNT]
6:  ldr     w0, [x19, #PL_BONUSCOUNT]
    cbz     w0, 7f
    sub     w0, w0, #1
    str     w0, [x19, #PL_BONUSCOUNT]
7:  // fixed light table
    mov     w3, #0
    ldr     w0, [x19, #PL_POWERS + pw_invulnerability*4]
    mov     w2, #32                     // inverted colors
    cbnz    w0, 8f
    ldr     w0, [x19, #PL_POWERS + pw_infrared*4]
    mov     w2, #1
    cbz     w0, 9f
8:  cmp     w0, #4*32
    b.gt    81f
    tbz     w0, #3, 9f
81: mov     w3, w2
9:  str     w3, [x19, #PL_FIXEDCOLORMAP]
.Lpt_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

.data
.balign 4
.global onground
onground:   .word 0
