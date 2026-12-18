// p_mobj.S - objects: states, creation, removal, an object's turn, map things,
// missiles, puffs, blood, player bodies, coming back.  (Play 2, agent B2)
// Spec: chapter 04 §2-§8, §10; chapter 16 §16.5.1; 13.2 decision #7.
.include "doom.inc"

.equ ITEMQUESIZE, 128            // the queue holds 127 (04 §8.2)
.equ STOPSPEED, 0x1000
.equ FRICTION, 0xe800
.equ FLOATSPEED, 4*FRACUNIT
.equ GV_1_2_LOCAL, 1             // version 1.2 (chapter 16 table number 1)

// wd = ANG45 * (ws / 45)   (04 §5.2 step 13: cut toward zero, wraps)
.macro mapangle wd, ws, tmp
    mov     \tmp, #45
    sdiv    \wd, \ws, \tmp
    mov     \tmp, #ANG45
    mul     \wd, \wd, \tmp
.endm

// copy the 10-byte map entry: dst <- src  (clobbers x9, w10)
.macro copything dst, src
    ldr     x9, [\src]
    ldrh    w10, [\src, #8]
    str     x9, [\dst]
    strh    w10, [\dst, #8]
.endm

// ===================================================================== 04 §2 states
// P_SetMobjState(x0 mo, w1 state) -> w0 (0 if the object was removed)
func P_SetMobjState
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x19, x0
    mov     w20, w1
    mov     w22, #0                         // guard against endless 0-duration chains
    adrl    x21, states
.Lsms_loop:
    cbz     w20, .Lsms_remove               // step 1: state 0 removes
    mov     w9, #STATE_SIZE
    umaddl  x9, w20, w9, x21
    str     x9, [x19, #MO_STATE]            // step 2
    ldr     w10, [x9, #ST_TICS]
    str     w10, [x19, #MO_TICS]
    ldr     w10, [x9, #ST_SPRITE]
    str     w10, [x19, #MO_SPRITE]
    ldr     w10, [x9, #ST_FRAME]
    str     w10, [x19, #MO_FRAME]
    ldr     w20, [x9, #ST_NEXTSTATE]        // next state of the state of step 2
    ldr     x10, [x9, #ST_ACTION]           // step 3
    cbz     x10, 1f
    mov     x0, x19
    blr     x10
1:  ldr     w10, [x19, #MO_TICS]            // step 4: duration read after the action
    cbnz    w10, .Lsms_ok
    add     w22, w22, #1
    mov     w9, #0x100000
    cmp     w22, w9
    b.lo    .Lsms_loop
    adrl    x0, .Lsms_err
    bl      I_Error
.Lsms_ok:
    mov     w0, #1
    b       .Lsms_ret
.Lsms_remove:
    str     x21, [x19, #MO_STATE]           // (original: null state) -> state 0
    mov     x0, x19
    bl      P_RemoveMobj
    mov     w0, #0
.Lsms_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ===================================================================== 04 §3.1 creating
// P_SpawnMobj(w0 x, w1 y, w2 z, w3 type) -> x0
func P_SpawnMobj
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    mov     x0, #MOBJ_SIZE
    bl      Z_LevelMalloc
    mov     x23, x0
    adrl    x9, mobjinfo
    mov     w10, #MI_SIZE
    umaddl  x24, w22, w10, x9
    str     w22, [x23, #MO_TYPE]
    str     x24, [x23, #MO_INFO]
    str     w19, [x23, #MO_X]
    str     w20, [x23, #MO_Y]
    ldr     w9, [x24, #MI_RADIUS]           // step 1
    str     w9, [x23, #MO_RADIUS]
    ldr     w9, [x24, #MI_HEIGHT]
    str     w9, [x23, #MO_HEIGHT]
    ldr     w9, [x24, #MI_FLAGS]
    str     w9, [x23, #MO_FLAGS]
    ldr     w9, [x24, #MI_SPAWNHEALTH]
    str     w9, [x23, #MO_HEALTH]
    ldrw    w9, gameskill                   // step 2
    cmp     w9, #sk_nightmare
    b.eq    1f
    ldr     w9, [x24, #MI_REACTIONTIME]
    str     w9, [x23, #MO_REACTIONTIME]
1:  bl      P_Random                        // step 3: the one draw
    and     w0, w0, #3
    str     w0, [x23, #MO_LASTLOOK]
    ldr     w9, [x24, #MI_SPAWNSTATE]       // step 4 (action doesn't run)
    adrl    x10, states
    mov     w11, #STATE_SIZE
    umaddl  x9, w9, w11, x10
    str     x9, [x23, #MO_STATE]
    ldr     w10, [x9, #ST_TICS]
    str     w10, [x23, #MO_TICS]
    ldr     w10, [x9, #ST_SPRITE]
    str     w10, [x23, #MO_SPRITE]
    ldr     w10, [x9, #ST_FRAME]
    str     w10, [x23, #MO_FRAME]
    mov     x0, x23                         // step 5
    bl      P_SetThingPosition
    ldr     x9, [x23, #MO_SUBSECTOR]
    ldr     x9, [x9, #SS_SECTOR]
    ldr     w10, [x9, #SEC_FLOORHEIGHT]
    ldr     w11, [x9, #SEC_CEILINGHEIGHT]
    str     w10, [x23, #MO_FLOORZ]
    str     w11, [x23, #MO_CEILINGZ]
    mov     w12, #ONFLOORZ                  // step 6
    cmp     w21, w12
    b.eq    2f
    mov     w12, #ONCEILINGZ
    cmp     w21, w12
    b.ne    3f
    ldr     w12, [x24, #MI_HEIGHT]
    sub     w10, w11, w12
    b       2f
3:  mov     w10, w21
2:  str     w10, [x23, #MO_Z]
    adrl    x9, P_MobjThinker
    str     x9, [x23, #TH_FUNC]
    mov     x0, x23
    bl      P_AddThinker
    mov     x0, x23
    fexit

// ===================================================================== 04 §3.2 removing
// P_RemoveMobj(x0 mo)
func P_RemoveMobj
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_PICKUP
    b.eq    1f
    tst     w9, #MF_DROPPED
    b.ne    1f
    ldr     w9, [x19, #MO_TYPE]
    cmp     w9, #MT_INVULNERABILITY
    b.eq    1f
    cmp     w9, #MT_PARTIAL_INVISIBILITY
    b.eq    1f
    // step 1: join the item respawn queue
    adrl    x11, iquehead
    ldr     w12, [x11]
    adrl    x13, pmo_itemque
    mov     w14, #MAPTHING_SIZE
    umaddl  x13, w12, w14, x13
    add     x15, x19, #MO_SPAWNPOINT
    copything x13, x15
    adrl    x13, pmo_itemtime
    ldrw    w14, leveltime
    str     w14, [x13, w12, uxtw #2]
    add     w12, w12, #1
    and     w12, w12, #(ITEMQUESIZE-1)
    str     w12, [x11]
    adrl    x13, iquetail
    ldr     w14, [x13]
    cmp     w12, w14
    b.ne    1f
    add     w14, w14, #1
    and     w14, w14, #(ITEMQUESIZE-1)
    str     w14, [x13]
1:  mov     x0, x19                         // step 2
    bl      P_UnsetThingPosition
    mov     x0, x19                         // step 3
    bl      S_StopSound
    mov     x0, x19                         // step 4 (TH_FUNC = -1, memory kept)
    bl      P_RemoveThinker
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ===================================================================== 04 §4 an object's turn
// P_MobjThinker(x0 mo)
func P_MobjThinker
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    // step 1: sideways movement
    ldr     w9, [x19, #MO_MOMX]
    ldr     w10, [x19, #MO_MOMY]
    orr     w9, w9, w10
    cbnz    w9, 1f
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_CHARGING
    b.eq    2f
1:  mov     x0, x19
    bl      pmo_XYMovement
    ldr     x9, [x19, #TH_FUNC]
    cmn     x9, #1
    b.eq    .Lmt_ret
2:  // step 2: vertical movement
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_FLOORZ]
    cmp     w9, w10
    b.ne    3f
    ldr     w9, [x19, #MO_MOMZ]
    cbz     w9, 4f
3:  mov     x0, x19
    bl      pmo_ZMovement
    ldr     x9, [x19, #TH_FUNC]
    cmn     x9, #1
    b.eq    .Lmt_ret
4:  // step 3: animation
    ldr     w9, [x19, #MO_TICS]
    cmn     w9, #1
    b.eq    .Lmt_respawn
    sub     w9, w9, #1
    str     w9, [x19, #MO_TICS]
    cbnz    w9, .Lmt_ret
    ldr     x10, [x19, #MO_STATE]
    ldr     w1, [x10, #ST_NEXTSTATE]
    mov     x0, x19
    bl      P_SetMobjState
    b       .Lmt_ret
.Lmt_respawn:
    // step 4: coming back to life (§8.1)
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_COUNTS_AS_KILL
    b.eq    .Lmt_ret
    ldrw    w9, respawnmonsters
    cbz     w9, .Lmt_ret
    ldr     w9, [x19, #MO_MOVECOUNT]        // 1
    add     w9, w9, #1
    str     w9, [x19, #MO_MOVECOUNT]
    cmp     w9, #420                        // 2
    b.lt    .Lmt_ret
    ldrw    w9, leveltime                   // 3
    tst     w9, #31
    b.ne    .Lmt_ret
    bl      P_Random                        // 4
    cmp     w0, #4
    b.gt    .Lmt_ret
    mov     x0, x19
    bl      pmo_NightmareRespawn
.Lmt_ret:
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- 04 §4.1 sideways movement
// pmo_XYMovement(x0 mo)
    .text
    .balign 4
pmo_XYMovement:
    fenter
    mov     x19, x0
    ldr     w9, [x19, #MO_MOMX]
    ldr     w10, [x19, #MO_MOMY]
    orr     w11, w9, w10
    cbnz    w11, .Lxy_go
    // the end of a charge
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_CHARGING
    b.eq    .Lxy_ret
    and     w9, w9, #~MF_CHARGING
    str     w9, [x19, #MO_FLAGS]
    str     wzr, [x19, #MO_MOMX]
    str     wzr, [x19, #MO_MOMY]
    str     wzr, [x19, #MO_MOMZ]
    ldr     x9, [x19, #MO_INFO]
    ldr     w1, [x9, #MI_SPAWNSTATE]
    mov     x0, x19
    bl      P_SetMobjState
    b       .Lxy_ret
.Lxy_go:
    ldr     x20, [x19, #MO_PLAYER]          // "has a player" as at the start
    mov     w11, #MAXMOVE
    neg     w12, w11
    cmp     w9, w11
    csel    w9, w11, w9, gt
    cmp     w9, w12
    csel    w9, w12, w9, lt
    cmp     w10, w11
    csel    w10, w11, w10, gt
    cmp     w10, w12
    csel    w10, w12, w10, lt
    str     w9, [x19, #MO_MOMX]
    str     w10, [x19, #MO_MOMY]
    mov     w21, w9                         // xmove
    mov     w22, w10                        // ymove
.Lxy_step:
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    mov     w11, #(MAXMOVE/2)
    cmp     w21, w11
    b.gt    1f
    cmp     w22, w11
    b.gt    1f
    add     w1, w1, w21                     // one step the whole way
    add     w2, w2, w22
    mov     w21, #0
    mov     w22, #0
    b       2f
1:  add     w9, w21, w21, lsr #31           // first step: half, cut toward zero
    add     w1, w1, w9, asr #1
    add     w9, w22, w22, lsr #31
    add     w2, w2, w9, asr #1
    asr     w21, w21, #1                    // rest: halved, rounded down
    asr     w22, w22, #1
2:  mov     x0, x19
    bl      P_TryMove
    cbnz    w0, .Lxy_next
    ldr     x9, [x19, #MO_PLAYER]
    cbz     x9, 3f
    mov     x0, x19                         // player: slide
    bl      P_SlideMove
    b       .Lxy_next
3:  ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_MISSILE
    b.eq    5f
    ldrw    x9, ceilingline                 // sky wall?
    cbz     x9, 4f
    ldr     x10, [x9, #LN_BACKSECTOR]
    cbz     x10, 4f
    ldrh    w11, [x10, #SEC_CEILINGPIC]
    ldrw    w12, skyflatnum
    cmp     w11, w12
    b.ne    4f
    mov     x0, x19                         // vanishes, turn ends
    bl      P_RemoveMobj
    b       .Lxy_ret
4:  mov     x0, x19
    bl      P_ExplodeMissile
    b       .Lxy_next
5:  str     wzr, [x19, #MO_MOMX]
    str     wzr, [x19, #MO_MOMY]
.Lxy_next:
    orr     w9, w21, w22
    cbnz    w9, .Lxy_step
    // slowing down
    cbz     x20, 1f
    ldr     w9, [x20, #PL_CHEATS]
    tst     w9, #CF_NOMOMENTUM
    b.eq    1f
    str     wzr, [x19, #MO_MOMX]
    str     wzr, [x19, #MO_MOMY]
    b       .Lxy_ret
1:  ldr     w9, [x19, #MO_FLAGS]
    mov     w10, #(MF_MISSILE|MF_CHARGING)
    tst     w9, w10
    b.ne    .Lxy_ret
    ldr     w10, [x19, #MO_Z]
    ldr     w11, [x19, #MO_FLOORZ]
    cmp     w10, w11
    b.gt    .Lxy_ret
    ldr     w12, [x19, #MO_MOMX]
    ldr     w13, [x19, #MO_MOMY]
    tst     w9, #MF_CORPSE
    b.eq    2f
    mov     w14, #(FRACUNIT/4)
    neg     w15, w14
    cmp     w12, w14
    b.gt    3f
    cmp     w12, w15
    b.lt    3f
    cmp     w13, w14
    b.gt    3f
    cmp     w13, w15
    b.ge    2f
3:  ldr     x14, [x19, #MO_SUBSECTOR]
    ldr     x14, [x14, #SS_SECTOR]
    ldr     w14, [x14, #SEC_FLOORHEIGHT]
    cmp     w11, w14
    b.ne    .Lxy_ret                        // slides off the ledge
2:  mov     w14, #STOPSPEED
    neg     w15, w14
    cmp     w12, w15
    b.le    .Lxy_friction
    cmp     w12, w14
    b.ge    .Lxy_friction
    cmp     w13, w15
    b.le    .Lxy_friction
    cmp     w13, w14
    b.ge    .Lxy_friction
    cbz     x20, .Lxy_stop
    ldrsb   w9, [x20, #PL_CMD_FORWARD]
    cbnz    w9, .Lxy_friction
    ldrsb   w9, [x20, #PL_CMD_SIDE]
    cbnz    w9, .Lxy_friction
    // player's real body leaves the walking animation
    ldr     x0, [x20, #PL_MO]
    ldr     x9, [x0, #MO_STATE]
    adrl    x10, states + S_PLAYER_CHASE_1*STATE_SIZE
    sub     x9, x9, x10
    cmp     x9, #(4*STATE_SIZE)
    b.hs    .Lxy_stop
    mov     w1, #S_PLAYER
    bl      P_SetMobjState
.Lxy_stop:
    str     wzr, [x19, #MO_MOMX]
    str     wzr, [x19, #MO_MOMY]
    b       .Lxy_ret
.Lxy_friction:
    mov     w14, #FRICTION
    fmul    w12, w12, w14
    fmul    w13, w13, w14
    str     w12, [x19, #MO_MOMX]
    str     w13, [x19, #MO_MOMY]
.Lxy_ret:
    fexit

// ---------------------------------------------------------------- 04 §4.2 vertical movement
// pmo_ZMovement(x0 mo)
    .balign 4
pmo_ZMovement:
    fenter
    mov     x19, x0
    ldr     x20, [x19, #MO_PLAYER]
    // 1. steps up
    cbz     x20, 1f
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_FLOORZ]
    cmp     w9, w10
    b.ge    1f
    ldr     w11, [x20, #PL_VIEWHEIGHT]
    sub     w12, w10, w9
    sub     w11, w11, w12
    str     w11, [x20, #PL_VIEWHEIGHT]
    mov     w12, #VIEWHEIGHT
    sub     w12, w12, w11
    asr     w12, w12, #3
    str     w12, [x20, #PL_DELTAVIEWHEIGHT]
1:  // 2. momentum
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_MOMZ]
    add     w9, w9, w10
    str     w9, [x19, #MO_Z]
    // 3. floating
    ldr     w11, [x19, #MO_FLAGS]
    tst     w11, #MF_FLOATS
    b.eq    2f
    ldr     x21, [x19, #MO_TARGET]
    cbz     x21, 2f
    mov     w12, #(MF_CHARGING|MF_ADJUSTING_HEIGHT)
    tst     w11, w12
    b.ne    2f
    ldr     w0, [x19, #MO_X]
    ldr     w9, [x21, #MO_X]
    sub     w0, w0, w9
    ldr     w1, [x19, #MO_Y]
    ldr     w9, [x21, #MO_Y]
    sub     w1, w1, w9
    bl      P_AproxDistance                 // w0 = dist
    ldr     w9, [x21, #MO_Z]
    ldr     w10, [x19, #MO_HEIGHT]
    add     w9, w9, w10, asr #1
    ldr     w10, [x19, #MO_Z]
    sub     w9, w9, w10                     // gap
    add     w11, w9, w9, lsl #1             // 3*gap (wraps)
    cmp     w9, #0
    b.ge    3f
    neg     w11, w11
    cmp     w0, w11
    b.ge    2f
    mov     w12, #FLOATSPEED
    sub     w10, w10, w12
    str     w10, [x19, #MO_Z]
    b       2f
3:  b.eq    2f
    cmp     w0, w11
    b.ge    2f
    mov     w12, #FLOATSPEED
    add     w10, w10, w12
    str     w10, [x19, #MO_Z]
2:  // 4. on or below the floor
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_FLOORZ]
    cmp     w9, w10
    b.gt    .Lzm_air
    ldrw    w22, gameversion
    cmp     w22, #GV_ULTIMATE               // 4.1 (16.5.1)
    b.lt    4f
    ldr     w11, [x19, #MO_FLAGS]
    tst     w11, #MF_CHARGING
    b.eq    4f
    ldr     w12, [x19, #MO_MOMZ]
    neg     w12, w12
    str     w12, [x19, #MO_MOMZ]
4:  ldr     w12, [x19, #MO_MOMZ]            // 4.2
    cmp     w12, #0
    b.ge    5f
    ldr     x13, [x19, #MO_PLAYER]
    cbz     x13, 6f
    mov     w14, #-(8*GRAVITY)
    cmp     w12, w14
    b.ge    6f
    asr     w14, w12, #3
    str     w14, [x13, #PL_DELTAVIEWHEIGHT]
    mov     x0, x19
    mov     w1, #sfx_oof
    bl      S_StartSound
6:  str     wzr, [x19, #MO_MOMZ]
5:  ldr     w10, [x19, #MO_FLOORZ]          // 4.3
    str     w10, [x19, #MO_Z]
    cmp     w22, #GV_ULTIMATE               // 4.4
    b.ge    7f
    ldr     w11, [x19, #MO_FLAGS]
    tst     w11, #MF_CHARGING
    b.eq    7f
    ldr     w12, [x19, #MO_MOMZ]
    neg     w12, w12
    str     w12, [x19, #MO_MOMZ]
7:  ldr     w11, [x19, #MO_FLAGS]           // 4.5
    tst     w11, #MF_MISSILE
    b.eq    .Lzm_ceil
    tst     w11, #MF_NO_CLIPPING
    b.ne    .Lzm_ceil
    mov     x0, x19
    bl      P_ExplodeMissile
    b       .Lzm_ret
.Lzm_air:
    // 5. in the air
    ldr     w11, [x19, #MO_FLAGS]
    tst     w11, #MF_NO_GRAVITY
    b.ne    .Lzm_ceil
    ldr     w12, [x19, #MO_MOMZ]
    mov     w13, #GRAVITY
    sub     w12, w12, w13
    mov     w14, #-(2*GRAVITY)
    ldr     w13, [x19, #MO_MOMZ]
    cmp     w13, #0
    csel    w12, w14, w12, eq
    str     w12, [x19, #MO_MOMZ]
.Lzm_ceil:
    // 6. at the ceiling
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_HEIGHT]
    ldr     w11, [x19, #MO_CEILINGZ]
    add     w12, w9, w10
    cmp     w12, w11
    b.le    .Lzm_ret
    ldr     w12, [x19, #MO_MOMZ]
    cmp     w12, #0
    csel    w12, wzr, w12, gt
    sub     w9, w11, w10
    str     w9, [x19, #MO_Z]
    ldr     w13, [x19, #MO_FLAGS]
    tst     w13, #MF_CHARGING
    cneg    w12, w12, ne
    str     w12, [x19, #MO_MOMZ]
    tst     w13, #MF_MISSILE
    b.eq    .Lzm_ret
    tst     w13, #MF_NO_CLIPPING
    b.ne    .Lzm_ret
    mov     x0, x19
    bl      P_ExplodeMissile
.Lzm_ret:
    fexit

// ===================================================================== 04 §8.1 monsters come back
// pmo_NightmareRespawn(x0 mo)
    .balign 4
pmo_NightmareRespawn:
    fenter
    mov     x19, x0
    ldrsh   w20, [x19, #MO_SP_X]
    lsl     w20, w20, #FRACBITS
    ldrsh   w21, [x19, #MO_SP_Y]
    lsl     w21, w21, #FRACBITS
    mov     x0, x19                         // 5
    mov     w1, w20
    mov     w2, w21
    bl      P_CheckPosition
    cbz     w0, .Lnr_ret
    ldr     w0, [x19, #MO_X]                // 6
    ldr     w1, [x19, #MO_Y]
    bl      R_PointInSubsector
    ldr     x9, [x0, #SS_SECTOR]
    ldr     w2, [x9, #SEC_FLOORHEIGHT]
    ldr     w0, [x19, #MO_X]
    ldr     w1, [x19, #MO_Y]
    mov     w3, #MT_TELEPORT_FOG
    bl      P_SpawnMobj
    mov     w1, #sfx_telept
    bl      S_StartSound
    mov     w0, w20                         // 7
    mov     w1, w21
    bl      R_PointInSubsector
    ldr     x9, [x0, #SS_SECTOR]
    ldr     w2, [x9, #SEC_FLOORHEIGHT]
    mov     w0, w20
    mov     w1, w21
    mov     w3, #MT_TELEPORT_FOG
    bl      P_SpawnMobj
    mov     w1, #sfx_telept
    bl      S_StartSound
    ldr     x9, [x19, #MO_INFO]             // 8
    ldr     w9, [x9, #MI_FLAGS]
    mov     w2, #ONFLOORZ
    mov     w10, #ONCEILINGZ
    tst     w9, #MF_HANGS_FROM_CEILING
    csel    w2, w10, w2, ne
    mov     w0, w20
    mov     w1, w21
    ldr     w3, [x19, #MO_TYPE]
    bl      P_SpawnMobj
    mov     x22, x0
    add     x11, x22, #MO_SPAWNPOINT
    add     x12, x19, #MO_SPAWNPOINT
    copything x11, x12
    ldrsh   w9, [x22, #MO_SP_ANGLE]
    mapangle w10, w9, w11
    str     w10, [x22, #MO_ANGLE]
    ldrsh   w9, [x22, #MO_SP_OPTIONS]
    tst     w9, #8
    b.eq    1f
    ldr     w10, [x22, #MO_FLAGS]
    orr     w10, w10, #MF_AMBUSH
    str     w10, [x22, #MO_FLAGS]
1:  mov     w9, #18                         // 9
    str     w9, [x22, #MO_REACTIONTIME]
    mov     x0, x19                         // 10
    bl      P_RemoveMobj
.Lnr_ret:
    fexit

// ===================================================================== 04 §8.2 items come back
// P_RespawnSpecials()
func P_RespawnSpecials
    fenter
    ldrw    w9, deathmatch
    cmp     w9, #2
    b.ne    .Lrs_ret
    adrl    x9, iquehead
    ldr     w9, [x9]
    adrl    x10, iquetail
    ldr     w19, [x10]
    cmp     w9, w19
    b.eq    .Lrs_ret
    adrl    x10, pmo_itemtime
    ldr     w10, [x10, w19, uxtw #2]
    ldrw    w11, leveltime
    sub     w11, w11, w10
    mov     w12, #(30*TICRATE)
    cmp     w11, w12
    b.lt    .Lrs_ret
    adrl    x20, pmo_itemque
    mov     w9, #MAPTHING_SIZE
    umaddl  x20, w19, w9, x20               // x20 = map entry
    ldrsh   w21, [x20, #MT_X_OFS]
    lsl     w21, w21, #FRACBITS
    ldrsh   w22, [x20, #MT_Y_OFS]
    lsl     w22, w22, #FRACBITS
    mov     w0, w21                         // 1. item fog
    mov     w1, w22
    bl      R_PointInSubsector
    ldr     x9, [x0, #SS_SECTOR]
    ldr     w2, [x9, #SEC_FLOORHEIGHT]
    mov     w0, w21
    mov     w1, w22
    mov     w3, #MT_ITEM_FOG
    bl      P_SpawnMobj
    mov     w1, #sfx_itmbk
    bl      S_StartSound
    ldrsh   w0, [x20, #MT_TYPE_OFS]         // 2. find the type
    bl      pmo_FindType
    mov     w23, w0
    adrl    x9, mobjinfo
    mov     w10, #MI_SIZE
    umaddl  x9, w23, w10, x9
    ldr     w9, [x9, #MI_FLAGS]
    mov     w2, #ONFLOORZ
    mov     w10, #ONCEILINGZ
    tst     w9, #MF_HANGS_FROM_CEILING
    csel    w2, w10, w2, ne
    mov     w0, w21                         // 3
    mov     w1, w22
    mov     w3, w23
    bl      P_SpawnMobj
    add     x11, x0, #MO_SPAWNPOINT
    copything x11, x20
    ldrsh   w9, [x20, #MT_ANGLE_OFS]
    mapangle w10, w9, w11
    str     w10, [x0, #MO_ANGLE]
    add     w19, w19, #1                    // 4
    and     w19, w19, #(ITEMQUESIZE-1)
    adrl    x10, iquetail
    str     w19, [x10]
.Lrs_ret:
    fexit

// pmo_FindType(w0 doomednum) -> w0 type; fatal error if none
    .balign 4
pmo_FindType:
    adrl    x9, mobjinfo
    mov     w10, #0
1:  ldr     w11, [x9, #MI_DOOMEDNUM]
    cmp     w11, w0
    b.eq    2f
    add     x9, x9, #MI_SIZE
    add     w10, w10, #1
    cmp     w10, #NUMMOBJTYPES
    b.lt    1b
    mov     w1, w0
    adrl    x0, .Lft_err
    bl      I_Error
2:  mov     w0, w10
    ret

// ===================================================================== 04 §7.1 a player's body
// P_SpawnPlayer(x0 mapthing)
func P_SpawnPlayer
    fenter
    mov     x19, x0
    ldrsh   w20, [x19, #MT_TYPE_OFS]
    sub     w20, w20, #1                    // player number
    cmp     w20, #MAXPLAYERS
    b.hs    .Lsp_ret                        // type 0 / outside 1..4: no body
    adrl    x9, playeringame
    ldr     w9, [x9, w20, uxtw #2]
    cbz     w9, .Lsp_ret
    adrl    x21, players
    mov     w9, #PLAYER_SIZE
    umaddl  x21, w20, w9, x21
    ldr     w9, [x21, #PL_PLAYERSTATE]      // 1
    cmp     w9, #PST_REBORN
    b.ne    1f
    mov     w0, w20
    bl      G_PlayerReborn
1:  ldrsh   w0, [x19, #MT_X_OFS]            // 2
    lsl     w0, w0, #FRACBITS
    ldrsh   w1, [x19, #MT_Y_OFS]
    lsl     w1, w1, #FRACBITS
    mov     w2, #ONFLOORZ
    mov     w3, #MT_PLAYER
    bl      P_SpawnMobj
    mov     x22, x0
    ldr     w9, [x22, #MO_FLAGS]            // 3
    add     w9, w9, w20, lsl #MF_TRANSSHIFT
    str     w9, [x22, #MO_FLAGS]
    ldrsh   w9, [x19, #MT_ANGLE_OFS]        // 4
    mapangle w10, w9, w11
    str     w10, [x22, #MO_ANGLE]
    str     x21, [x22, #MO_PLAYER]
    ldr     w9, [x21, #PL_HEALTH]
    str     w9, [x22, #MO_HEALTH]
    str     x22, [x21, #PL_MO]              // 5
    mov     w9, #PST_LIVE                   // 6
    str     w9, [x21, #PL_PLAYERSTATE]
    str     wzr, [x21, #PL_REFIRE]
    str     xzr, [x21, #PL_MESSAGE]
    str     wzr, [x21, #PL_DAMAGECOUNT]
    str     wzr, [x21, #PL_BONUSCOUNT]
    str     wzr, [x21, #PL_EXTRALIGHT]
    str     wzr, [x21, #PL_FIXEDCOLORMAP]
    mov     w9, #VIEWHEIGHT
    str     w9, [x21, #PL_VIEWHEIGHT]
    mov     x0, x21                         // 7
    bl      P_SetupPsprites
    ldrw    w9, deathmatch                  // 8
    cbz     w9, 2f
    mov     w9, #1
    add     x10, x21, #PL_CARDS
    str     w9, [x10, #0]
    str     w9, [x10, #4]
    str     w9, [x10, #8]
    str     w9, [x10, #12]
    str     w9, [x10, #16]
    str     w9, [x10, #20]
2:  ldrw    w9, consoleplayer               // 9
    cmp     w9, w20
    b.ne    .Lsp_ret
    bl      ST_Start
    bl      HU_Start
.Lsp_ret:
    fexit

// ===================================================================== 04 §5.2 one map thing
// P_SpawnMapThing(x0 mapthing)
func P_SpawnMapThing
    fenter
    mov     x19, x0
    ldrsh   w20, [x19, #MT_TYPE_OFS]
    // 1. deathmatch start
    cmp     w20, #11
    b.ne    1f
    adrl    x11, deathmatch_p
    ldr     x12, [x11]
    adrl    x13, deathmatchstarts + 10*MAPTHING_SIZE
    cmp     x12, x13
    b.hs    .Lsmt_ret
    copything x12, x19
    add     x12, x12, #MAPTHING_SIZE
    str     x12, [x11]
    b       .Lsmt_ret
1:  // 2.
    cmp     w20, #0
    b.le    .Lsmt_ret
    // 3. player start
    cmp     w20, #4
    b.gt    2f
    adrl    x11, playerstarts
    sub     w12, w20, #1
    mov     w13, #MAPTHING_SIZE
    umaddl  x11, w12, w13, x11
    copything x11, x19
    ldrw    w9, deathmatch
    cbnz    w9, .Lsmt_ret
    mov     x0, x19
    bl      P_SpawnPlayer
    b       .Lsmt_ret
2:  ldrsh   w21, [x19, #MT_OPTIONS_OFS]
    // 4. multiplayer only
    tst     w21, #16
    b.eq    3f
    ldrw    w9, netgame
    cbz     w9, .Lsmt_ret
3:  // 5. skill
    ldrw    w9, gameskill
    mov     w10, #1
    cbz     w9, 4f
    mov     w10, #4
    cmp     w9, #sk_nightmare
    b.eq    4f
    sub     w9, w9, #1
    mov     w10, #1
    lsl     w10, w10, w9                    // shift count mod 32 (skill -1 -> bit 30)
4:  tst     w21, w10
    b.eq    .Lsmt_ret
    // 6. type
    mov     w0, w20
    adrl    x9, mobjinfo
    mov     w22, #0
5:  ldr     w11, [x9, #MI_DOOMEDNUM]
    cmp     w11, w20
    b.eq    6f
    add     x9, x9, #MI_SIZE
    add     w22, w22, #1
    cmp     w22, #NUMMOBJTYPES
    b.lt    5b
    adrl    x0, .Lsmt_err
    mov     w1, w20
    ldrsh   w2, [x19, #MT_X_OFS]
    ldrsh   w3, [x19, #MT_Y_OFS]
    bl      I_Error
6:  ldr     w23, [x9, #MI_FLAGS]
    // 7. deathmatch
    ldrw    w9, deathmatch
    cbz     w9, 7f
    tst     w23, #MF_NOT_IN_DEATHMATCH
    b.ne    .Lsmt_ret
7:  // 8. no monsters
    ldrw    w9, nomonsters
    cbz     w9, 8f
    cmp     w22, #MT_LOST_SOUL
    b.eq    .Lsmt_ret
    tst     w23, #MF_COUNTS_AS_KILL
    b.ne    .Lsmt_ret
8:  // 9. create
    ldrsh   w0, [x19, #MT_X_OFS]
    lsl     w0, w0, #FRACBITS
    ldrsh   w1, [x19, #MT_Y_OFS]
    lsl     w1, w1, #FRACBITS
    mov     w2, #ONFLOORZ
    mov     w10, #ONCEILINGZ
    tst     w23, #MF_HANGS_FROM_CEILING
    csel    w2, w10, w2, ne
    mov     w3, w22
    bl      P_SpawnMobj
    mov     x24, x0
    // 10. map entry
    add     x11, x24, #MO_SPAWNPOINT
    copything x11, x19
    // 11. random duration
    ldr     w25, [x24, #MO_TICS]
    cmp     w25, #0
    b.le    9f
    bl      P_Random
    udiv    w9, w0, w25
    msub    w9, w9, w25, w0
    add     w9, w9, #1
    str     w9, [x24, #MO_TICS]
9:  // 12. totals
    ldr     w9, [x24, #MO_FLAGS]
    tst     w9, #MF_COUNTS_AS_KILL
    b.eq    10f
    adrl    x10, totalkills
    ldr     w11, [x10]
    add     w11, w11, #1
    str     w11, [x10]
10: tst     w9, #MF_COUNTS_AS_ITEM
    b.eq    11f
    adrl    x10, totalitems
    ldr     w11, [x10]
    add     w11, w11, #1
    str     w11, [x10]
11: // 13. angle
    ldrsh   w10, [x19, #MT_ANGLE_OFS]
    mapangle w11, w10, w12
    str     w11, [x24, #MO_ANGLE]
    // 14. ambush
    tst     w21, #8
    b.eq    .Lsmt_ret
    orr     w9, w9, #MF_AMBUSH
    str     w9, [x24, #MO_FLAGS]
.Lsmt_ret:
    fexit

// ===================================================================== 04 §6 missiles, puffs, blood
// pmo_Shorten(x0 mo): one draw, remainder by 4 off the duration, at least 1
    .balign 4
pmo_Shorten:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    bl      P_Random
    and     w0, w0, #3
    ldr     w9, [x19, #MO_TICS]
    sub     w9, w9, w0
    cmp     w9, #1
    csinc   w9, w9, wzr, ge
    str     w9, [x19, #MO_TICS]
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// P_ExplodeMissile(x0 mo)   (04 §6.1)
func P_ExplodeMissile
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    str     wzr, [x19, #MO_MOMX]            // 1
    str     wzr, [x19, #MO_MOMY]
    str     wzr, [x19, #MO_MOMZ]
    ldr     w9, [x19, #MO_TYPE]             // 2
    adrl    x10, mobjinfo
    mov     w11, #MI_SIZE
    umaddl  x10, w9, w11, x10
    ldr     w1, [x10, #MI_DEATHSTATE]
    bl      P_SetMobjState
    mov     x0, x19                         // 3
    bl      pmo_Shorten
    ldr     w9, [x19, #MO_FLAGS]            // 4
    and     w9, w9, #~MF_MISSILE
    str     w9, [x19, #MO_FLAGS]
    ldr     x9, [x19, #MO_INFO]             // 5
    ldr     w1, [x9, #MI_DEATHSOUND]
    cbz     w1, 1f
    mov     x0, x19
    bl      S_StartSound
1:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// P_CheckMissileSpawn(x0 th)   (04 §6.2 launch check)
func P_CheckMissileSpawn
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    bl      pmo_Shorten                     // 1
    ldr     w9, [x19, #MO_X]                // 2
    ldr     w10, [x19, #MO_MOMX]
    add     w1, w9, w10, asr #1
    str     w1, [x19, #MO_X]
    ldr     w9, [x19, #MO_Y]
    ldr     w10, [x19, #MO_MOMY]
    add     w2, w9, w10, asr #1
    str     w2, [x19, #MO_Y]
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_MOMZ]
    add     w9, w9, w10, asr #1
    str     w9, [x19, #MO_Z]
    mov     x0, x19                         // 3
    bl      P_TryMove
    cbnz    w0, 1f
    mov     x0, x19
    bl      P_ExplodeMissile
1:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// P_SpawnMissile(x0 source, x1 dest, w2 type) -> x0   (monster's missile)
func P_SpawnMissile
    fenter
    mov     x19, x0
    mov     x20, x1
    mov     w21, w2
    ldr     w0, [x19, #MO_X]                // 1
    ldr     w1, [x19, #MO_Y]
    ldr     w2, [x19, #MO_Z]
    add     w2, w2, #(32*FRACUNIT)
    mov     w3, w21
    bl      P_SpawnMobj
    mov     x22, x0
    ldr     x23, [x22, #MO_INFO]
    ldr     w1, [x23, #MI_SEESOUND]         // 2
    cbz     w1, 1f
    bl      S_StartSound
1:  str     x19, [x22, #MO_TARGET]          // 3
    ldr     w0, [x19, #MO_X]                // 4
    ldr     w1, [x19, #MO_Y]
    ldr     w2, [x20, #MO_X]
    ldr     w3, [x20, #MO_Y]
    bl      R_PointToAngle2
    mov     w24, w0
    ldr     w9, [x20, #MO_FLAGS]
    tst     w9, #MF_SHADOWED
    b.eq    2f
    bl      P_Random
    mov     w25, w0
    bl      P_Random
    sub     w9, w25, w0
    add     w24, w24, w9, lsl #20
2:  str     w24, [x22, #MO_ANGLE]
    lsr     w9, w24, #ANGLETOFINESHIFT      // 5
    ldr     w25, [x23, #MI_SPEED]
    adrl    x10, finecosine
    ldr     w11, [x10, w9, uxtw #2]
    fmul    w11, w25, w11
    str     w11, [x22, #MO_MOMX]
    adrl    x10, finesine
    ldr     w11, [x10, w9, uxtw #2]
    fmul    w11, w25, w11
    str     w11, [x22, #MO_MOMY]
    ldr     w0, [x20, #MO_X]                // 6
    ldr     w9, [x19, #MO_X]
    sub     w0, w0, w9
    ldr     w1, [x20, #MO_Y]
    ldr     w9, [x19, #MO_Y]
    sub     w1, w1, w9
    bl      P_AproxDistance
    sdiv    w0, w0, w25
    cmp     w0, #1
    csinc   w0, w0, wzr, ge
    ldr     w9, [x20, #MO_Z]
    ldr     w10, [x19, #MO_Z]
    sub     w9, w9, w10
    sdiv    w9, w9, w0
    str     w9, [x22, #MO_MOMZ]
    mov     x0, x22                         // 7
    bl      P_CheckMissileSpawn
    mov     x0, x22
    fexit

// P_SpawnPlayerMissile(x0 source, w1 type) -> x0
func P_SpawnPlayerMissile
    fenter
    mov     x19, x0
    mov     w20, w1
    ldr     w21, [x19, #MO_ANGLE]           // 1. aim
    mov     x0, x19
    mov     w1, w21
    mov     w2, #(16*64*FRACUNIT)
    bl      P_AimLineAttack
    mov     w22, w0
    ldrw    x9, linetarget
    cbnz    x9, 1f
    mov     w9, #(1<<26)
    add     w21, w21, w9
    mov     x0, x19
    mov     w1, w21
    mov     w2, #(16*64*FRACUNIT)
    bl      P_AimLineAttack
    mov     w22, w0
    ldrw    x9, linetarget
    cbnz    x9, 1f
    mov     w9, #(2<<26)
    sub     w21, w21, w9
    mov     x0, x19
    mov     w1, w21
    mov     w2, #(16*64*FRACUNIT)
    bl      P_AimLineAttack
    mov     w22, w0
    ldrw    x9, linetarget
    cbnz    x9, 1f
    ldr     w21, [x19, #MO_ANGLE]
    mov     w22, #0
1:  ldr     w0, [x19, #MO_X]                // 2
    ldr     w1, [x19, #MO_Y]
    ldr     w2, [x19, #MO_Z]
    add     w2, w2, #(32*FRACUNIT)
    mov     w3, w20
    bl      P_SpawnMobj
    mov     x23, x0
    ldr     x24, [x23, #MO_INFO]
    ldr     w1, [x24, #MI_SEESOUND]         // 3
    cbz     w1, 2f
    bl      S_StartSound
2:  str     x19, [x23, #MO_TARGET]          // 4
    str     w21, [x23, #MO_ANGLE]
    ldr     w25, [x24, #MI_SPEED]           // 5
    lsr     w9, w21, #ANGLETOFINESHIFT
    adrl    x10, finecosine
    ldr     w11, [x10, w9, uxtw #2]
    fmul    w11, w25, w11
    str     w11, [x23, #MO_MOMX]
    adrl    x10, finesine
    ldr     w11, [x10, w9, uxtw #2]
    fmul    w11, w25, w11
    str     w11, [x23, #MO_MOMY]
    fmul    w11, w25, w22
    str     w11, [x23, #MO_MOMZ]
    mov     x0, x23                         // 6
    bl      P_CheckMissileSpawn
    mov     x0, x23
    fexit

// P_SpawnPuff(w0 x, w1 y, w2 z)   (04 §6.3)
func P_SpawnPuff
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    bl      P_Random                        // 1. spread 10
    mov     w22, w0
    bl      P_Random
    sub     w9, w22, w0
    add     w2, w21, w9, lsl #10
    mov     w0, w19                         // 2
    mov     w1, w20
    mov     w3, #MT_BULLET_PUFF
    bl      P_SpawnMobj
    mov     x23, x0
    mov     w9, #FRACUNIT                   // 3
    str     w9, [x23, #MO_MOMZ]
    mov     x0, x23                         // 4
    bl      pmo_Shorten
    ldrw    w9, attackrange                 // 5
    mov     w10, #MELEERANGE
    cmp     w9, w10
    b.ne    1f
    mov     x0, x23
    mov     w1, #S_BULLET_PUFF_3
    bl      P_SetMobjState
1:  fexit

// P_SpawnBlood(w0 x, w1 y, w2 z, w3 damage)   (04 §6.4)
func P_SpawnBlood
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w24, w3
    bl      P_Random                        // 1
    mov     w22, w0
    bl      P_Random
    sub     w9, w22, w0
    add     w2, w21, w9, lsl #10
    mov     w0, w19                         // 2
    mov     w1, w20
    mov     w3, #MT_BLOOD
    bl      P_SpawnMobj
    mov     x23, x0
    mov     w9, #(2*FRACUNIT)               // 3
    str     w9, [x23, #MO_MOMZ]
    mov     x0, x23                         // 4
    bl      pmo_Shorten
    cmp     w24, #12                        // 5
    b.gt    2f
    mov     w1, #S_BLOOD_2
    cmp     w24, #9
    b.ge    1f
    mov     w1, #S_BLOOD_3
1:  mov     x0, x23
    bl      P_SetMobjState
2:  fexit

// ===================================================================== data
    .section .rodata
.Lsms_err:  .asciz "P_SetMobjState: endless chain of 0-duration states"
.Lft_err:   .asciz "P_RespawnSpecials: no type with thing number %d"
.Lsmt_err:  .asciz "P_SpawnMapThing: Unknown type %i at (%i, %i)"

    .bss
    .balign 16
    .global iquehead, iquetail
iquehead:       .skip 4
iquetail:       .skip 4
    .balign 16
pmo_itemtime:   .skip 4*ITEMQUESIZE
pmo_itemque:    .skip MAPTHING_SIZE*ITEMQUESIZE
