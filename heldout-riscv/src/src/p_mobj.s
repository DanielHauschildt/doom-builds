# p_mobj.s - objects: states, creation, movement, map things (spec 04)
.include "defs.inc"

.equ ITEMQUESIZE, 128
.equ STOPSPEED, 0x1000
.equ FRICTION, 0xe800
.equ FLOATSPEED, 4*FRACUNIT

.section .bss
.balign 8
.globl itemrespawnque
itemrespawnque: .space ITEMQUESIZE*SIZEOF_MAPTHING
.balign 8
.globl itemrespawntime
itemrespawntime: .space ITEMQUESIZE*4
.globl iquehead
iquehead: .space 4
.globl iquetail
iquetail: .space 4

.section .rodata
p_msg_unknown: .asciz "P_SpawnMapThing: Unknown type %d at (%d, %d)"
p_msg_respawn: .asciz "P_RespawnSpecials: Unknown type %d"
p_msg_loop: .asciz "P_SetMobjState: endless chain of states"

.section .text

# p_mapangle(a0 = degrees) -> ANG45 * (degrees / 45)
p_mapangle:
    li t0, 45
    divw a0, a0, t0
    li t0, ANG45
    mulw a0, a0, t0
    ret

# p_copything(a0 = dst, a1 = src): copy 5 halves of a mapthing
p_copything:
    lh t0, 0(a1)
    sh t0, 0(a0)
    lh t0, 2(a1)
    sh t0, 2(a0)
    lh t0, 4(a1)
    sh t0, 4(a0)
    lh t0, 6(a1)
    sh t0, 6(a0)
    lh t0, 8(a1)
    sh t0, 8(a0)
    ret

# p_findtype(a0 = doomednum) -> a0 = mobj type or -1
p_findtype:
    la t0, mobjinfo
    li t1, 0
    li t2, NUMMOBJTYPES
1:  lw t3, MI_DOOMEDNUM(t0)
    beq t3, a0, 2f
    addi t0, t0, SIZEOF_MOBJINFO
    addi t1, t1, 1
    blt t1, t2, 1b
    li a0, -1
    ret
2:  mv a0, t1
    ret

# p_shorten(a0 = mobj): tics -= P_Random()&3, at least 1
p_shorten:
    FENTER 1
    mv s0, a0
    call P_Random
    andi a0, a0, 3
    lw t0, MO_TICS(s0)
    subw t0, t0, a0
    li t1, 1
    bge t0, t1, 1f
    li t0, 1
1:  sw t0, MO_TICS(s0)
    FLEAVE 1

# P_SetMobjState(a0 = mobj, a1 = state) -> 0 if removed (spec 04 §2)
.globl P_SetMobjState
P_SetMobjState:
    FENTER 3
    mv s0, a0
    mv s1, a1
    li s2, 0
1:  bnez s1, 2f
    mv a0, s0
    call P_RemoveMobj
    li a0, 0
    j 9f
2:  li t0, SIZEOF_STATE
    mul t0, t0, s1
    la t1, states
    add t0, t0, t1
    sd t0, MO_STATE(s0)
    lw t1, ST_TICS(t0)
    sw t1, MO_TICS(s0)
    lw t1, ST_SPRITE(t0)
    sw t1, MO_SPRITE(s0)
    lw t1, ST_FRAME(t0)
    sw t1, MO_FRAME(s0)
    lw s1, ST_NEXT(t0)
    ld t1, ST_ACTION(t0)
    beqz t1, 3f
    mv a0, s0
    jalr t1
3:  lw t0, MO_TICS(s0)
    li a0, 1
    bnez t0, 9f
    addi s2, s2, 1
    li t0, 1000000
    blt s2, t0, 1b
    la a0, p_msg_loop
    call I_Error
9:  FLEAVE 3

# P_ExplodeMissile(a0 = mobj) (spec 04 §6.1)
.globl P_ExplodeMissile
P_ExplodeMissile:
    FENTER 1
    mv s0, a0
    sw zero, MO_MOMX(s0)
    sw zero, MO_MOMY(s0)
    sw zero, MO_MOMZ(s0)
    lw t0, MO_TYPE(s0)
    li t1, SIZEOF_MOBJINFO
    mul t0, t0, t1
    la t1, mobjinfo
    add t0, t0, t1
    lw a1, MI_DEATHSTATE(t0)
    call P_SetMobjState
    mv a0, s0
    call p_shorten
    lw t0, MO_FLAGS(s0)
    li t1, ~MF_MISSILE
    and t0, t0, t1
    sw t0, MO_FLAGS(s0)
    ld t0, MO_INFO(s0)
    lw a1, MI_DEATHSOUND(t0)
    beqz a1, 9f
    mv a0, s0
    call S_StartSound
9:  FLEAVE 1

# p_xymovement(a0 = mobj) (spec 04 §4.1)
p_xymovement:
    FENTER 6
    mv s0, a0
    lw t0, MO_MOMX(s0)
    lw t1, MO_MOMY(s0)
    or t2, t0, t1
    bnez t2, 1f
    lw t0, MO_FLAGS(s0)
    li t1, MF_CHARGING
    and t2, t0, t1
    beqz t2, 99f
    not t1, t1
    and t0, t0, t1
    sw t0, MO_FLAGS(s0)
    sw zero, MO_MOMX(s0)
    sw zero, MO_MOMY(s0)
    sw zero, MO_MOMZ(s0)
    ld t0, MO_INFO(s0)
    lw a1, MI_SPAWNSTATE(t0)
    mv a0, s0
    call P_SetMobjState
    j 99f
1:  ld s1, MO_PLAYER(s0)
    li t2, MAXMOVE
    li t3, -MAXMOVE
    ble t0, t2, 2f
    mv t0, t2
2:  bge t0, t3, 3f
    mv t0, t3
3:  ble t1, t2, 4f
    mv t1, t2
4:  bge t1, t3, 5f
    mv t1, t3
5:  sw t0, MO_MOMX(s0)
    sw t1, MO_MOMY(s0)
    mv s2, t0                  # xmove
    mv s3, t1                  # ymove
10: li t0, MAXMOVE/2
    bgt s2, t0, 11f
    bgt s3, t0, 11f
    lw t1, MO_X(s0)
    addw s4, t1, s2
    lw t1, MO_Y(s0)
    addw s5, t1, s3
    li s2, 0
    li s3, 0
    j 12f
11: srliw t0, s2, 31
    addw t0, t0, s2
    sraiw t0, t0, 1            # xmove/2 toward zero
    lw t1, MO_X(s0)
    addw s4, t1, t0
    srliw t0, s3, 31
    addw t0, t0, s3
    sraiw t0, t0, 1
    lw t1, MO_Y(s0)
    addw s5, t1, t0
    sraiw s2, s2, 1
    sraiw s3, s3, 1
12: mv a0, s0
    mv a1, s4
    mv a2, s5
    call P_TryMove
    bnez a0, 19f
    ld t0, MO_PLAYER(s0)
    beqz t0, 13f
    mv a0, s0
    call P_SlideMove
    j 19f
13: lw t0, MO_FLAGS(s0)
    li t1, MF_MISSILE
    and t0, t0, t1
    beqz t0, 15f
    la t0, ceilingline
    ld t0, 0(t0)
    beqz t0, 14f
    ld t0, LN_BACKSECTOR(t0)
    beqz t0, 14f
    lw t0, SEC_CEILINGPIC(t0)
    la t1, skyflatnum
    lw t1, 0(t1)
    bne t0, t1, 14f
    mv a0, s0
    call P_RemoveMobj
    j 99f
14: mv a0, s0
    call P_ExplodeMissile
    j 19f
15: sw zero, MO_MOMX(s0)
    sw zero, MO_MOMY(s0)
19: or t0, s2, s3
    bnez t0, 10b
    # slowing down
    beqz s1, 20f
    lw t0, PL_CHEATS(s1)
    andi t0, t0, CF_NOMOMENTUM
    beqz t0, 20f
    sw zero, MO_MOMX(s0)
    sw zero, MO_MOMY(s0)
    j 99f
20: lw t0, MO_FLAGS(s0)
    li t1, MF_MISSILE|MF_CHARGING
    and t1, t0, t1
    bnez t1, 99f
    lw t2, MO_Z(s0)
    lw t3, MO_FLOORZ(s0)
    bgt t2, t3, 99f
    li t1, MF_CORPSE
    and t1, t0, t1
    beqz t1, 22f
    lw t4, MO_MOMX(s0)
    lw t5, MO_MOMY(s0)
    li t6, FRACUNIT/4
    bgt t4, t6, 21f
    bgt t5, t6, 21f
    li t6, -FRACUNIT/4
    blt t4, t6, 21f
    blt t5, t6, 21f
    j 22f
21: ld t1, MO_SUBSECTOR(s0)
    ld t1, SS_SECTOR(t1)
    lw t1, SEC_FLOORHEIGHT(t1)
    bne t3, t1, 99f
22: lw t4, MO_MOMX(s0)
    lw t5, MO_MOMY(s0)
    li t6, STOPSPEED
    bge t4, t6, 30f
    bge t5, t6, 30f
    li t6, -STOPSPEED
    ble t4, t6, 30f
    ble t5, t6, 30f
    beqz s1, 25f
    lb t0, PL_CMD_FORWARD(s1)
    bnez t0, 30f
    lb t0, PL_CMD_SIDE(s1)
    bnez t0, 30f
    ld a0, PL_MO(s1)
    ld t0, MO_STATE(a0)
    lw t0, ST_NUM(t0)
    addi t0, t0, -S_PLAYER_CHASE_1
    li t1, 4
    bgeu t0, t1, 25f
    li a1, S_PLAYER
    call P_SetMobjState
25: sw zero, MO_MOMX(s0)
    sw zero, MO_MOMY(s0)
    j 99f
30: li t6, FRICTION
    FIXMUL t4, t4, t6
    FIXMUL t5, t5, t6
    sw t4, MO_MOMX(s0)
    sw t5, MO_MOMY(s0)
99: FLEAVE 6

# p_zmovement(a0 = mobj) (spec 04 §4.2, 16 §16.5.1)
p_zmovement:
    FENTER 2
    mv s0, a0
    ld t0, MO_PLAYER(s0)
    beqz t0, 1f
    lw t1, MO_Z(s0)
    lw t2, MO_FLOORZ(s0)
    bge t1, t2, 1f
    subw t3, t2, t1
    lw t4, PL_VIEWHEIGHT(t0)
    subw t4, t4, t3
    sw t4, PL_VIEWHEIGHT(t0)
    li t5, VIEWHEIGHT
    subw t5, t5, t4
    sraiw t5, t5, 3
    sw t5, PL_DELTAVIEWHEIGHT(t0)
1:  lw t1, MO_Z(s0)
    lw t2, MO_MOMZ(s0)
    addw t1, t1, t2
    sw t1, MO_Z(s0)
    # floating toward the target
    lw t0, MO_FLAGS(s0)
    li t1, MF_FLOATS
    and t1, t0, t1
    beqz t1, 3f
    ld s1, MO_TARGET(s0)
    beqz s1, 3f
    li t1, MF_CHARGING|MF_ADJUSTING_HEIGHT
    and t1, t0, t1
    bnez t1, 3f
    lw a0, MO_X(s0)
    lw t1, MO_X(s1)
    subw a0, a0, t1
    lw a1, MO_Y(s0)
    lw t1, MO_Y(s1)
    subw a1, a1, t1
    call P_AproxDistance
    lw t0, MO_Z(s1)
    lw t1, MO_HEIGHT(s0)
    sraiw t1, t1, 1
    addw t0, t0, t1
    lw t2, MO_Z(s0)
    subw t0, t0, t2            # delta
    li t3, 3
    mulw t4, t0, t3            # delta*3
    bgez t0, 2f
    negw t4, t4
    bge a0, t4, 3f
    li t5, FLOATSPEED
    subw t2, t2, t5
    sw t2, MO_Z(s0)
    j 3f
2:  beqz t0, 3f
    bge a0, t4, 3f
    li t5, FLOATSPEED
    addw t2, t2, t5
    sw t2, MO_Z(s0)
3:  lw t1, MO_Z(s0)
    lw t2, MO_FLOORZ(s0)
    bgt t1, t2, 20f
    # on or below the floor
    la t0, gameversion
    lw t0, 0(t0)
    li t3, GV_ULTIMATE
    bne t0, t3, 4f
    call p_skullbounce
4:  lw t3, MO_MOMZ(s0)
    bgez t3, 6f
    ld t0, MO_PLAYER(s0)
    beqz t0, 5f
    li t4, -8*FRACUNIT
    bge t3, t4, 5f
    sraiw t3, t3, 3
    sw t3, PL_DELTAVIEWHEIGHT(t0)
    mv a0, s0
    li a1, SFX_OOF
    call S_StartSound
5:  sw zero, MO_MOMZ(s0)
6:  lw t2, MO_FLOORZ(s0)
    sw t2, MO_Z(s0)
    la t0, gameversion
    lw t0, 0(t0)
    li t3, GV_ULTIMATE
    beq t0, t3, 7f
    call p_skullbounce
7:  lw t0, MO_FLAGS(s0)
    li t1, MF_MISSILE
    and t1, t0, t1
    beqz t1, 30f
    li t1, MF_NO_CLIPPING
    and t1, t0, t1
    bnez t1, 30f
    mv a0, s0
    call P_ExplodeMissile
    j 99f
20: lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_NO_GRAVITY
    bnez t1, 30f
    lw t3, MO_MOMZ(s0)
    bnez t3, 21f
    li t3, -2*FRACUNIT
    j 22f
21: li t4, FRACUNIT
    subw t3, t3, t4
22: sw t3, MO_MOMZ(s0)
30: # ceiling
    lw t1, MO_Z(s0)
    lw t2, MO_HEIGHT(s0)
    addw t3, t1, t2
    lw t4, MO_CEILINGZ(s0)
    ble t3, t4, 99f
    lw t5, MO_MOMZ(s0)
    blez t5, 31f
    sw zero, MO_MOMZ(s0)
31: subw t1, t4, t2
    sw t1, MO_Z(s0)
    call p_skullbounce
    lw t0, MO_FLAGS(s0)
    li t1, MF_MISSILE
    and t1, t0, t1
    beqz t1, 99f
    li t1, MF_NO_CLIPPING
    and t1, t0, t1
    bnez t1, 99f
    mv a0, s0
    call P_ExplodeMissile
99: FLEAVE 2

# p_skullbounce (s0 = mobj, leaf; uses t0,t1): if charging, momz = -momz
p_skullbounce:
    lw t0, MO_FLAGS(s0)
    li t1, MF_CHARGING
    and t0, t0, t1
    beqz t0, 1f
    lw t0, MO_MOMZ(s0)
    negw t0, t0
    sw t0, MO_MOMZ(s0)
1:  ret

# P_NightmareRespawn(a0 = mobj) (spec 04 §8.1 steps 5-10)
.globl P_NightmareRespawn
P_NightmareRespawn:
    FENTER 4
    mv s0, a0
    lh s1, MO_SPAWNPOINT+MT_XPOS(s0)
    slliw s1, s1, 16
    lh s2, MO_SPAWNPOINT+MT_YPOS(s0)
    slliw s2, s2, 16
    mv a1, s1
    mv a2, s2
    call P_CheckPosition
    beqz a0, 9f
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    ld t0, MO_SUBSECTOR(s0)
    ld t0, SS_SECTOR(t0)
    lw a2, SEC_FLOORHEIGHT(t0)
    li a3, MT_TFOG
    call P_SpawnMobj
    li a1, SFX_TELEPT
    call S_StartSound
    mv a0, s1
    mv a1, s2
    call R_PointInSubsector
    ld t0, SS_SECTOR(a0)
    lw a2, SEC_FLOORHEIGHT(t0)
    mv a0, s1
    mv a1, s2
    li a3, MT_TFOG
    call P_SpawnMobj
    li a1, SFX_TELEPT
    call S_StartSound
    ld t0, MO_INFO(s0)
    lw t0, MI_FLAGS(t0)
    andi t0, t0, MF_HANGS_FROM_CEILING
    li a2, ONFLOORZ
    beqz t0, 1f
    li a2, ONCEILINGZ
1:  mv a0, s1
    mv a1, s2
    lw a3, MO_TYPE(s0)
    call P_SpawnMobj
    mv s3, a0
    addi a0, s3, MO_SPAWNPOINT
    addi a1, s0, MO_SPAWNPOINT
    call p_copything
    lh a0, MO_SPAWNPOINT+MT_ANGLE(s0)
    call p_mapangle
    sw a0, MO_ANGLE(s3)
    lh t0, MO_SPAWNPOINT+MT_OPTIONS(s0)
    andi t0, t0, 8
    beqz t0, 2f
    lw t0, MO_FLAGS(s3)
    ori t0, t0, MF_AMBUSH
    sw t0, MO_FLAGS(s3)
2:  li t0, 18
    sw t0, MO_REACTIONTIME(s3)
    mv a0, s0
    call P_RemoveMobj
9:  FLEAVE 4

# P_MobjThinker(a0 = mobj) (spec 04 §4)
.globl P_MobjThinker
P_MobjThinker:
    FENTER 1
    mv s0, a0
    lw t0, MO_MOMX(s0)
    lw t1, MO_MOMY(s0)
    or t0, t0, t1
    bnez t0, 1f
    lw t0, MO_FLAGS(s0)
    li t1, MF_CHARGING
    and t0, t0, t1
    beqz t0, 2f
1:  mv a0, s0
    call p_xymovement
    ld t0, TH_FUNC(s0)
    li t1, -1
    beq t0, t1, 9f
2:  lw t0, MO_Z(s0)
    lw t1, MO_FLOORZ(s0)
    bne t0, t1, 3f
    lw t0, MO_MOMZ(s0)
    beqz t0, 4f
3:  mv a0, s0
    call p_zmovement
    ld t0, TH_FUNC(s0)
    li t1, -1
    beq t0, t1, 9f
4:  lw t0, MO_TICS(s0)
    li t1, -1
    beq t0, t1, 5f
    addiw t0, t0, -1
    sw t0, MO_TICS(s0)
    bnez t0, 9f
    ld t0, MO_STATE(s0)
    lw a1, ST_NEXT(t0)
    mv a0, s0
    call P_SetMobjState
    j 9f
5:  lw t0, MO_FLAGS(s0)
    li t1, MF_COUNTS_AS_KILL
    and t0, t0, t1
    beqz t0, 9f
    la t0, respawnmonsters
    lw t0, 0(t0)
    beqz t0, 9f
    lw t0, MO_MOVECOUNT(s0)
    addiw t0, t0, 1
    sw t0, MO_MOVECOUNT(s0)
    li t1, 420
    blt t0, t1, 9f
    la t0, leveltime
    lw t0, 0(t0)
    andi t0, t0, 31
    bnez t0, 9f
    call P_Random
    li t0, 4
    bgt a0, t0, 9f
    mv a0, s0
    call P_NightmareRespawn
9:  FLEAVE 1

# P_SpawnMobj(a0 = x, a1 = y, a2 = z, a3 = type) -> mobj (spec 04 §3.1)
.globl P_SpawnMobj
P_SpawnMobj:
    FENTER 5
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    li a0, SIZEOF_MOBJ
    call Z_LevelAlloc
    mv s4, a0
    li t0, SIZEOF_MOBJINFO
    mul t0, t0, s3
    la t1, mobjinfo
    add t0, t0, t1
    sw s3, MO_TYPE(s4)
    sd t0, MO_INFO(s4)
    sw s0, MO_X(s4)
    sw s1, MO_Y(s4)
    lw t1, MI_RADIUS(t0)
    sw t1, MO_RADIUS(s4)
    lw t1, MI_HEIGHT(t0)
    sw t1, MO_HEIGHT(s4)
    lw t1, MI_FLAGS(t0)
    sw t1, MO_FLAGS(s4)
    lw t1, MI_SPAWNHEALTH(t0)
    sw t1, MO_HEALTH(s4)
    la t2, gameskill
    lw t2, 0(t2)
    li t3, 4
    beq t2, t3, 1f
    lw t1, MI_REACTIONTIME(t0)
    sw t1, MO_REACTIONTIME(s4)
1:  call P_Random
    andi a0, a0, 3
    sw a0, MO_LASTLOOK(s4)
    ld t0, MO_INFO(s4)
    lw t0, MI_SPAWNSTATE(t0)
    li t1, SIZEOF_STATE
    mul t0, t0, t1
    la t1, states
    add t0, t0, t1
    sd t0, MO_STATE(s4)
    lw t1, ST_TICS(t0)
    sw t1, MO_TICS(s4)
    lw t1, ST_SPRITE(t0)
    sw t1, MO_SPRITE(s4)
    lw t1, ST_FRAME(t0)
    sw t1, MO_FRAME(s4)
    mv a0, s4
    call P_SetThingPosition
    ld t0, MO_SUBSECTOR(s4)
    ld t0, SS_SECTOR(t0)
    lw t1, SEC_FLOORHEIGHT(t0)
    sw t1, MO_FLOORZ(s4)
    lw t2, SEC_CEILINGHEIGHT(t0)
    sw t2, MO_CEILINGZ(s4)
    li t3, ONFLOORZ
    bne s2, t3, 2f
    mv s2, t1
    j 3f
2:  li t3, ONCEILINGZ
    bne s2, t3, 3f
    ld t0, MO_INFO(s4)
    lw t0, MI_HEIGHT(t0)
    subw s2, t2, t0
3:  sw s2, MO_Z(s4)
    la t0, P_MobjThinker
    sd t0, TH_FUNC(s4)
    mv a0, s4
    call P_AddThinker
    mv a0, s4
    FLEAVE 5

# P_RemoveMobj(a0 = mobj) (spec 04 §3.2)
.globl P_RemoveMobj
P_RemoveMobj:
    FENTER 1
    mv s0, a0
    lw t0, MO_FLAGS(s0)
    andi t1, t0, MF_PICKUP
    beqz t1, 2f
    li t1, MF_DROPPED
    and t1, t0, t1
    bnez t1, 2f
    lw t1, MO_TYPE(s0)
    li t2, MTL_INVULNERABILITY
    beq t1, t2, 2f
    li t2, MTL_PARTIAL_INVISIBILITY
    beq t1, t2, 2f
    la t3, iquehead
    lw t4, 0(t3)
    li t5, SIZEOF_MAPTHING
    mul t5, t5, t4
    la a0, itemrespawnque
    add a0, a0, t5
    addi a1, s0, MO_SPAWNPOINT
    call p_copything
    la t3, iquehead
    lw t4, 0(t3)
    la t5, itemrespawntime
    slli t6, t4, 2
    add t5, t5, t6
    la t6, leveltime
    lw t6, 0(t6)
    sw t6, 0(t5)
    addi t4, t4, 1
    andi t4, t4, ITEMQUESIZE-1
    sw t4, 0(t3)
    la t5, iquetail
    lw t6, 0(t5)
    bne t4, t6, 2f
    addi t6, t6, 1
    andi t6, t6, ITEMQUESIZE-1
    sw t6, 0(t5)
2:  mv a0, s0
    call P_UnsetThingPosition
    mv a0, s0
    call S_StopSound
    mv a0, s0
    call P_RemoveThinker
    FLEAVE 1

# P_RespawnSpecials() (spec 04 §8.2)
.globl P_RespawnSpecials
P_RespawnSpecials:
    FENTER 5
    la t0, deathmatch
    lw t0, 0(t0)
    li t1, 2
    bne t0, t1, 9f
    la t0, iquehead
    lw t0, 0(t0)
    la t1, iquetail
    lw t1, 0(t1)
    beq t0, t1, 9f
    la t2, itemrespawntime
    slli t3, t1, 2
    add t2, t2, t3
    lw t2, 0(t2)
    la t3, leveltime
    lw t3, 0(t3)
    subw t3, t3, t2
    li t4, 30*35
    blt t3, t4, 9f
    li t2, SIZEOF_MAPTHING
    mul t2, t2, t1
    la s0, itemrespawnque
    add s0, s0, t2             # mthing
    lh s1, MT_XPOS(s0)
    slliw s1, s1, 16
    lh s2, MT_YPOS(s0)
    slliw s2, s2, 16
    mv a0, s1
    mv a1, s2
    call R_PointInSubsector
    ld t0, SS_SECTOR(a0)
    lw a2, SEC_FLOORHEIGHT(t0)
    mv a0, s1
    mv a1, s2
    li a3, MT_IFOG
    call P_SpawnMobj
    li a1, SFX_ITMBK
    call S_StartSound
    lh a0, MT_TYPEF(s0)
    call p_findtype
    bltz a0, 8f
    mv s3, a0
    li t0, SIZEOF_MOBJINFO
    mul t0, t0, a0
    la t1, mobjinfo
    add t0, t0, t1
    lw t0, MI_FLAGS(t0)
    andi t0, t0, MF_HANGS_FROM_CEILING
    li a2, ONFLOORZ
    beqz t0, 1f
    li a2, ONCEILINGZ
1:  mv a0, s1
    mv a1, s2
    mv a3, s3
    call P_SpawnMobj
    mv s4, a0
    addi a0, s4, MO_SPAWNPOINT
    mv a1, s0
    call p_copything
    lh a0, MT_ANGLE(s0)
    call p_mapangle
    sw a0, MO_ANGLE(s4)
    la t0, iquetail
    lw t1, 0(t0)
    addi t1, t1, 1
    andi t1, t1, ITEMQUESIZE-1
    sw t1, 0(t0)
9:  FLEAVE 5
8:  la a0, p_msg_respawn
    lh a1, MT_TYPEF(s0)
    call I_Error

# P_SpawnPlayer(a0 = mapthing) (spec 04 §7.1)
.globl P_SpawnPlayer
P_SpawnPlayer:
    FENTER 4
    mv s0, a0
    lh s2, MT_TYPEF(s0)
    addiw s2, s2, -1           # player number
    li t0, MAXPLAYERS
    bgeu s2, t0, 9f
    la t0, playeringame
    slli t1, s2, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 9f
    li t0, SIZEOF_PLAYER
    mul t0, t0, s2
    la s1, players
    add s1, s1, t0
    lw t0, PL_PLAYERSTATE(s1)
    li t1, PST_REBORN
    bne t0, t1, 1f
    mv a0, s2
    call G_PlayerReborn
1:  lh a0, MT_XPOS(s0)
    slliw a0, a0, 16
    lh a1, MT_YPOS(s0)
    slliw a1, a1, 16
    li a2, ONFLOORZ
    li a3, MT_PLAYER
    call P_SpawnMobj
    mv s3, a0
    lw t0, MO_FLAGS(s3)
    slliw t1, s2, 26
    addw t0, t0, t1
    sw t0, MO_FLAGS(s3)
    lh a0, MT_ANGLE(s0)
    call p_mapangle
    sw a0, MO_ANGLE(s3)
    sd s1, MO_PLAYER(s3)
    lw t0, PL_HEALTH(s1)
    sw t0, MO_HEALTH(s3)
    sd s3, PL_MO(s1)
    li t0, PST_LIVE
    sw t0, PL_PLAYERSTATE(s1)
    sw zero, PL_REFIRE(s1)
    sd zero, PL_MESSAGE(s1)
    sw zero, PL_DAMAGECOUNT(s1)
    sw zero, PL_BONUSCOUNT(s1)
    sw zero, PL_EXTRALIGHT(s1)
    sw zero, PL_FIXEDCOLORMAP(s1)
    li t0, VIEWHEIGHT
    sw t0, PL_VIEWHEIGHT(s1)
    mv a0, s1
    call P_SetupPsprites
    la t0, deathmatch
    lw t0, 0(t0)
    beqz t0, 3f
    li t0, 1
    li t1, 0
2:  slli t2, t1, 2
    add t2, t2, s1
    sw t0, PL_CARDS(t2)
    addi t1, t1, 1
    li t2, 6
    blt t1, t2, 2b
3:  la t0, consoleplayer
    lw t0, 0(t0)
    bne t0, s2, 9f
    call ST_Start
    call HU_Start
9:  FLEAVE 4

# P_SpawnMapThing(a0 = mapthing) (spec 04 §5.2)
.globl P_SpawnMapThing
P_SpawnMapThing:
    FENTER 4
    mv s0, a0
    lh s1, MT_TYPEF(s0)
    li t0, 11
    bne s1, t0, 1f
    la t0, deathmatch_p
    ld a0, 0(t0)
    la t1, deathmatchstarts
    addi t1, t1, 10*SIZEOF_MAPTHING
    bgeu a0, t1, 9f
    addi t1, a0, SIZEOF_MAPTHING
    sd t1, 0(t0)
    mv a1, s0
    call p_copything
    j 9f
1:  blez s1, 9f
    li t0, 4
    bgt s1, t0, 2f
    addiw t0, s1, -1
    li t1, SIZEOF_MAPTHING
    mul t0, t0, t1
    la a0, playerstarts
    add a0, a0, t0
    mv a1, s0
    call p_copything
    la t0, deathmatch
    lw t0, 0(t0)
    bnez t0, 9f
    mv a0, s0
    call P_SpawnPlayer
    j 9f
2:  lh t0, MT_OPTIONS(s0)
    andi t1, t0, 16
    beqz t1, 3f
    la t1, netgame
    lw t1, 0(t1)
    beqz t1, 9f
3:  la t1, gameskill
    lw t1, 0(t1)
    li t2, 1
    beqz t1, 4f
    li t2, 4
    li t3, 4
    beq t1, t3, 4f
    addiw t1, t1, -1
    andi t1, t1, 31
    li t2, 1
    sllw t2, t2, t1
4:  and t0, t0, t2
    beqz t0, 9f
    mv a0, s1
    call p_findtype
    bltz a0, 8f
    mv s2, a0                  # type
    li t0, SIZEOF_MOBJINFO
    mul t0, t0, s2
    la t1, mobjinfo
    add t0, t0, t1
    lw s3, MI_FLAGS(t0)
    la t0, deathmatch
    lw t0, 0(t0)
    beqz t0, 5f
    li t1, MF_NOT_IN_DEATHMATCH
    and t1, s3, t1
    bnez t1, 9f
5:  la t0, nomonsters
    lw t0, 0(t0)
    beqz t0, 6f
    li t1, MT_SKULL
    beq s2, t1, 9f
    li t1, MF_COUNTS_AS_KILL
    and t1, s3, t1
    bnez t1, 9f
6:  andi t0, s3, MF_HANGS_FROM_CEILING
    li a2, ONFLOORZ
    beqz t0, 7f
    li a2, ONCEILINGZ
7:  lh a0, MT_XPOS(s0)
    slliw a0, a0, 16
    lh a1, MT_YPOS(s0)
    slliw a1, a1, 16
    mv a3, s2
    call P_SpawnMobj
    mv s3, a0
    addi a0, s3, MO_SPAWNPOINT
    mv a1, s0
    call p_copything
    lw t0, MO_TICS(s3)
    blez t0, 71f
    call P_Random
    lw t0, MO_TICS(s3)
    remw a0, a0, t0
    addiw a0, a0, 1
    sw a0, MO_TICS(s3)
71: lw t0, MO_FLAGS(s3)
    li t1, MF_COUNTS_AS_KILL
    and t1, t0, t1
    beqz t1, 72f
    la t2, totalkills
    lw t3, 0(t2)
    addiw t3, t3, 1
    sw t3, 0(t2)
72: li t1, MF_COUNTS_AS_ITEM
    and t1, t0, t1
    beqz t1, 73f
    la t2, totalitems
    lw t3, 0(t2)
    addiw t3, t3, 1
    sw t3, 0(t2)
73: lh a0, MT_ANGLE(s0)
    call p_mapangle
    sw a0, MO_ANGLE(s3)
    lh t0, MT_OPTIONS(s0)
    andi t0, t0, 8
    beqz t0, 9f
    lw t0, MO_FLAGS(s3)
    ori t0, t0, MF_AMBUSH
    sw t0, MO_FLAGS(s3)
9:  FLEAVE 4
8:  la a0, p_msg_unknown
    mv a1, s1
    lh a2, MT_XPOS(s0)
    lh a3, MT_YPOS(s0)
    call I_Error

# P_SpawnPuff(a0 = x, a1 = y, a2 = z) (spec 04 §6.3)
.globl P_SpawnPuff
P_SpawnPuff:
    FENTER 3
    mv s0, a0
    mv s1, a1
    mv s2, a2
    call P_SubRandom
    slliw a0, a0, 10
    addw a2, s2, a0
    mv a0, s0
    mv a1, s1
    li a3, MT_PUFF
    call P_SpawnMobj
    mv s0, a0
    li t0, FRACUNIT
    sw t0, MO_MOMZ(s0)
    call p_shorten
    la t0, attackrange
    lw t0, 0(t0)
    li t1, MELEERANGE
    bne t0, t1, 9f
    mv a0, s0
    li a1, S_BULLET_PUFF_3
    call P_SetMobjState
9:  FLEAVE 3

# P_SpawnBlood(a0 = x, a1 = y, a2 = z, a3 = damage) (spec 04 §6.4)
.globl P_SpawnBlood
P_SpawnBlood:
    FENTER 4
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    call P_SubRandom
    slliw a0, a0, 10
    addw a2, s2, a0
    mv a0, s0
    mv a1, s1
    li a3, MT_BLOOD
    call P_SpawnMobj
    mv s0, a0
    li t0, 2*FRACUNIT
    sw t0, MO_MOMZ(s0)
    call p_shorten
    li t0, 12
    bgt s3, t0, 9f
    li t0, 9
    blt s3, t0, 1f
    mv a0, s0
    li a1, S_BLOOD_2
    call P_SetMobjState
    j 9f
1:  mv a0, s0
    li a1, S_BLOOD_3
    call P_SetMobjState
9:  FLEAVE 4

# P_CheckMissileSpawn(a0 = missile) (spec 04 §6.2 launch check)
.globl P_CheckMissileSpawn
P_CheckMissileSpawn:
    FENTER 1
    mv s0, a0
    call p_shorten
    lw t0, MO_MOMX(s0)
    sraiw t0, t0, 1
    lw t1, MO_X(s0)
    addw a1, t1, t0
    sw a1, MO_X(s0)
    lw t0, MO_MOMY(s0)
    sraiw t0, t0, 1
    lw t1, MO_Y(s0)
    addw a2, t1, t0
    sw a2, MO_Y(s0)
    lw t0, MO_MOMZ(s0)
    sraiw t0, t0, 1
    lw t1, MO_Z(s0)
    addw t1, t1, t0
    sw t1, MO_Z(s0)
    mv a0, s0
    call P_TryMove
    bnez a0, 9f
    mv a0, s0
    call P_ExplodeMissile
9:  FLEAVE 1

# P_SpawnMissile(a0 = source, a1 = dest, a2 = type) -> missile (spec 04 §6.2)
.globl P_SpawnMissile
P_SpawnMissile:
    FENTER 5
    mv s0, a0
    mv s1, a1
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    mv a3, a2
    lw a2, MO_Z(s0)
    li t0, 32*FRACUNIT
    addw a2, a2, t0
    call P_SpawnMobj
    mv s2, a0
    ld t0, MO_INFO(s2)
    lw a1, MI_SEESOUND(t0)
    beqz a1, 1f
    call S_StartSound
1:  sd s0, MO_TARGET(s2)
    lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    lw a2, MO_X(s1)
    lw a3, MO_Y(s1)
    call R_PointToAngle2
    mv s3, a0
    lw t0, MO_FLAGS(s1)
    li t1, MF_SHADOWED
    and t0, t0, t1
    beqz t0, 2f
    call P_SubRandom
    slliw a0, a0, 20
    addw s3, s3, a0
2:  sw s3, MO_ANGLE(s2)
    srliw t0, s3, ANGLETOFINESHIFT
    slli t0, t0, 2
    la t1, finesine
    add t1, t1, t0
    ld t2, MO_INFO(s2)
    lw s4, MI_SPEED(t2)
    li t3, 2048*4
    add t3, t3, t1
    lw t3, 0(t3)
    FIXMUL t3, s4, t3
    sw t3, MO_MOMX(s2)
    lw t3, 0(t1)
    FIXMUL t3, s4, t3
    sw t3, MO_MOMY(s2)
    lw a0, MO_X(s1)
    lw t0, MO_X(s0)
    subw a0, a0, t0
    lw a1, MO_Y(s1)
    lw t0, MO_Y(s0)
    subw a1, a1, t0
    call P_AproxDistance
    divw a0, a0, s4
    li t0, 1
    bge a0, t0, 3f
    li a0, 1
3:  lw t0, MO_Z(s1)
    lw t1, MO_Z(s0)
    subw t0, t0, t1
    divw t0, t0, a0
    sw t0, MO_MOMZ(s2)
    mv a0, s2
    call P_CheckMissileSpawn
    mv a0, s2
    FLEAVE 5

# P_SpawnPlayerMissile(a0 = source, a1 = type) -> missile (spec 04 §6.2)
.globl P_SpawnPlayerMissile
P_SpawnPlayerMissile:
    FENTER 5
    mv s0, a0
    mv s1, a1
    lw s2, MO_ANGLE(s0)
    mv a0, s0
    mv a1, s2
    li a2, 1024*FRACUNIT
    call P_AimLineAttack
    mv s3, a0
    la t0, linetarget
    ld t0, 0(t0)
    bnez t0, 1f
    li t0, 1<<26
    addw s2, s2, t0
    mv a0, s0
    mv a1, s2
    li a2, 1024*FRACUNIT
    call P_AimLineAttack
    mv s3, a0
    la t0, linetarget
    ld t0, 0(t0)
    bnez t0, 1f
    li t0, 2<<26
    subw s2, s2, t0
    mv a0, s0
    mv a1, s2
    li a2, 1024*FRACUNIT
    call P_AimLineAttack
    mv s3, a0
    la t0, linetarget
    ld t0, 0(t0)
    bnez t0, 1f
    lw s2, MO_ANGLE(s0)
    li s3, 0
1:  lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    lw a2, MO_Z(s0)
    li t0, 32*FRACUNIT
    addw a2, a2, t0
    mv a3, s1
    call P_SpawnMobj
    mv s4, a0
    ld t0, MO_INFO(s4)
    lw a1, MI_SEESOUND(t0)
    beqz a1, 2f
    call S_StartSound
2:  sd s0, MO_TARGET(s4)
    sw s2, MO_ANGLE(s4)
    ld t0, MO_INFO(s4)
    lw t5, MI_SPEED(t0)
    srliw t0, s2, ANGLETOFINESHIFT
    slli t0, t0, 2
    la t1, finesine
    add t1, t1, t0
    li t3, 2048*4
    add t3, t3, t1
    lw t3, 0(t3)
    FIXMUL t3, t5, t3
    sw t3, MO_MOMX(s4)
    lw t3, 0(t1)
    FIXMUL t3, t5, t3
    sw t3, MO_MOMY(s4)
    FIXMUL t3, t5, s3
    sw t3, MO_MOMZ(s4)
    mv a0, s4
    call P_CheckMissileSpawn
    mv a0, s4
    FLEAVE 5
