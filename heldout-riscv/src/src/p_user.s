# p_user.s - the player's tic: movement, eye height, weapon choice, death (spec 04 §9)
.include "defs.inc"

.equ MAXBOB, 0x100000
.equ ANG5, 0x038E38E3

.section .bss
.balign 8
.globl onground
onground: .space 8

.section .text

# P_Thrust(a0 = player, a1 = angle, a2 = move)
.globl P_Thrust
P_Thrust:
    ld t0, PL_MO(a0)
    srliw a1, a1, ANGLETOFINESHIFT
    slli a1, a1, 2
    la t1, finesine
    add t1, t1, a1
    lw t2, 0(t1)               # sine
    li t3, 2048*4
    add t3, t3, t1
    lw t3, 0(t3)               # cosine
    FIXMUL t3, a2, t3
    lw t4, MO_MOMX(t0)
    addw t4, t4, t3
    sw t4, MO_MOMX(t0)
    FIXMUL t2, a2, t2
    lw t4, MO_MOMY(t0)
    addw t4, t4, t2
    sw t4, MO_MOMY(t0)
    ret

# P_CalcHeight(a0 = player) (spec 04 §9.4)
.globl P_CalcHeight
P_CalcHeight:
    ld t0, PL_MO(a0)
    lw t1, MO_MOMX(t0)
    FIXMUL t1, t1, t1
    lw t2, MO_MOMY(t0)
    FIXMUL t2, t2, t2
    addw t1, t1, t2
    sraiw t1, t1, 2
    li t2, MAXBOB
    ble t1, t2, 1f
    mv t1, t2
1:  sw t1, PL_BOB(a0)
    lw t2, PL_CHEATS(a0)
    andi t2, t2, CF_NOMOMENTUM
    bnez t2, 2f
    la t2, onground
    lw t2, 0(t2)
    bnez t2, 3f
2:  lw t2, MO_Z(t0)
    lw t3, PL_VIEWHEIGHT(a0)
    addw t2, t2, t3
    sw t2, PL_VIEWZ(a0)
    ret
3:  # bob = FixedMul(bob/2, finesine[(409*leveltime) & FINEMASK])
    la t2, leveltime
    lw t2, 0(t2)
    li t3, FINEANGLES/20
    mulw t2, t2, t3
    li t3, FINEMASK
    and t2, t2, t3
    slli t2, t2, 2
    la t3, finesine
    add t3, t3, t2
    lw t3, 0(t3)
    srliw t2, t1, 31
    addw t2, t2, t1
    sraiw t2, t2, 1
    FIXMUL t5, t2, t3          # bob
    lw t2, PL_PLAYERSTATE(a0)
    bnez t2, 8f                # only alive (PST_LIVE = 0)
    lw t2, PL_VIEWHEIGHT(a0)
    lw t3, PL_DELTAVIEWHEIGHT(a0)
    addw t2, t2, t3
    li t4, VIEWHEIGHT
    ble t2, t4, 4f
    mv t2, t4
    li t3, 0
4:  li t4, VIEWHEIGHT/2
    bge t2, t4, 5f
    mv t2, t4
    bgtz t3, 5f
    li t3, 1
5:  beqz t3, 6f
    li t4, FRACUNIT/4
    addw t3, t3, t4
    bnez t3, 6f
    li t3, 1
6:  sw t2, PL_VIEWHEIGHT(a0)
    sw t3, PL_DELTAVIEWHEIGHT(a0)
8:  lw t2, MO_Z(t0)
    lw t3, PL_VIEWHEIGHT(a0)
    addw t2, t2, t3
    addw t2, t2, t5
    lw t3, MO_CEILINGZ(t0)
    li t4, 4*FRACUNIT
    subw t3, t3, t4
    ble t2, t3, 9f
    mv t2, t3
9:  sw t2, PL_VIEWZ(a0)
    ret

# p_moveplayer(a0 = player) (spec 04 §9.3)
p_moveplayer:
    FENTER 2
    mv s0, a0
    ld s1, PL_MO(s0)
    lh t0, PL_CMD_ANGLETURN(s0)
    slliw t0, t0, 16
    lw t1, MO_ANGLE(s1)
    addw t1, t1, t0
    sw t1, MO_ANGLE(s1)
    lw t0, MO_Z(s1)
    lw t1, MO_FLOORZ(s1)
    sgt t2, t0, t1
    xori t2, t2, 1
    la t3, onground
    sw t2, 0(t3)
    beqz t2, 2f
    lb t0, PL_CMD_FORWARD(s0)
    beqz t0, 1f
    slliw a2, t0, 11
    lw a1, MO_ANGLE(s1)
    mv a0, s0
    call P_Thrust
1:  lb t0, PL_CMD_SIDE(s0)
    beqz t0, 2f
    slliw a2, t0, 11
    lw a1, MO_ANGLE(s1)
    li t1, ANG90
    subw a1, a1, t1
    mv a0, s0
    call P_Thrust
2:  lb t0, PL_CMD_FORWARD(s0)
    lb t1, PL_CMD_SIDE(s0)
    or t0, t0, t1
    beqz t0, 9f
    ld t0, MO_STATE(s1)
    lw t0, ST_NUM(t0)
    li t1, S_PLAYER
    bne t0, t1, 9f
    mv a0, s1
    li a1, S_PLAYER_CHASE_1
    call P_SetMobjState
9:  FLEAVE 2

# p_deaththink(a0 = player) (spec 04 §9.6)
p_deaththink:
    FENTER 3
    mv s0, a0
    call P_MovePsprites
    lw t0, PL_VIEWHEIGHT(s0)
    li t1, 6*FRACUNIT
    ble t0, t1, 1f
    li t2, FRACUNIT
    subw t0, t0, t2
1:  bge t0, t1, 2f
    mv t0, t1
2:  sw t0, PL_VIEWHEIGHT(s0)
    sw zero, PL_DELTAVIEWHEIGHT(s0)
    ld t0, PL_MO(s0)
    lw t1, MO_Z(t0)
    lw t2, MO_FLOORZ(t0)
    sgt t3, t1, t2
    xori t3, t3, 1
    la t4, onground
    sw t3, 0(t4)
    mv a0, s0
    call P_CalcHeight
    ld s1, PL_ATTACKER(s0)
    beqz s1, 6f
    ld s2, PL_MO(s0)
    beq s1, s2, 6f
    lw a0, MO_X(s2)
    lw a1, MO_Y(s2)
    lw a2, MO_X(s1)
    lw a3, MO_Y(s1)
    call R_PointToAngle2
    lw t0, MO_ANGLE(s2)
    subw t1, a0, t0            # delta
    slli t1, t1, 32
    srli t1, t1, 32
    li t2, ANG5
    bltu t1, t2, 3f
    li t2, -ANG5
    slli t2, t2, 32
    srli t2, t2, 32
    bgtu t1, t2, 3f
    li t2, ANG5
    li t3, ANG180
    slli t3, t3, 32
    srli t3, t3, 32
    bltu t1, t3, 4f
    subw t0, t0, t2
    sw t0, MO_ANGLE(s2)
    j 7f
4:  addw t0, t0, t2
    sw t0, MO_ANGLE(s2)
    j 7f
3:  sw a0, MO_ANGLE(s2)
6:  lw t0, PL_DAMAGECOUNT(s0)
    beqz t0, 7f
    addiw t0, t0, -1
    sw t0, PL_DAMAGECOUNT(s0)
7:  lbu t0, PL_CMD_BUTTONS(s0)
    andi t0, t0, BT_USE
    beqz t0, 9f
    li t0, PST_REBORN
    sw t0, PL_PLAYERSTATE(s0)
9:  FLEAVE 3

# P_PlayerThink(a0 = player) (spec 04 §9.2)
.globl P_PlayerThink
P_PlayerThink:
    FENTER 2
    mv s0, a0
    ld s1, PL_MO(s0)
    lw t0, MO_FLAGS(s1)
    li t1, MF_NO_CLIPPING
    lw t2, PL_CHEATS(s0)
    andi t2, t2, CF_NOCLIP
    beqz t2, 1f
    or t0, t0, t1
    j 2f
1:  not t1, t1
    and t0, t0, t1
2:  sw t0, MO_FLAGS(s1)
    andi t1, t0, MF_JUST_ATTACKED
    beqz t1, 3f
    sh zero, PL_CMD_ANGLETURN(s0)
    li t1, 0xc800/512
    sb t1, PL_CMD_FORWARD(s0)
    sb zero, PL_CMD_SIDE(s0)
    andi t0, t0, ~MF_JUST_ATTACKED
    sw t0, MO_FLAGS(s1)
3:  lw t0, PL_PLAYERSTATE(s0)
    li t1, PST_DEAD
    bne t0, t1, 4f
    mv a0, s0
    call p_deaththink
    j 99f
4:  lw t0, MO_REACTIONTIME(s1)
    beqz t0, 5f
    addiw t0, t0, -1
    sw t0, MO_REACTIONTIME(s1)
    j 6f
5:  mv a0, s0
    call p_moveplayer
6:  mv a0, s0
    call P_CalcHeight
    ld t0, PL_MO(s0)
    ld t0, MO_SUBSECTOR(t0)
    ld t0, SS_SECTOR(t0)
    lh t0, SEC_SPECIAL(t0)
    beqz t0, 7f
    mv a0, s0
    call P_PlayerInSpecialSector
7:  lbu t0, PL_CMD_BUTTONS(s0)
    andi t1, t0, BT_SPECIAL
    beqz t1, 8f
    sb zero, PL_CMD_BUTTONS(s0)
    li t0, 0
8:  # choosing a weapon (spec 04 §9.5)
    andi t1, t0, BT_CHANGE
    beqz t1, 20f
    andi t1, t0, BT_WEAPONMASK
    srli t1, t1, BT_WEAPONSHIFT   # newweapon
    lw t2, PL_READYWEAPON(s0)
    bnez t1, 11f
    lw t3, PL_WEAPONOWNED+WP_CHAINSAW*4(s0)
    beqz t3, 11f
    li t4, WP_CHAINSAW
    bne t2, t4, 10f
    lw t3, PL_POWERS+PW_STRENGTH*4(s0)
    bnez t3, 11f
10: li t1, WP_CHAINSAW
11: la t3, gamemode
    lw t3, 0(t3)
    li t4, GM_COMMERCIAL
    bne t3, t4, 12f
    li t4, WP_SHOTGUN
    bne t1, t4, 12f
    lw t4, PL_WEAPONOWNED+WP_SUPERSHOTGUN*4(s0)
    beqz t4, 12f
    li t4, WP_SUPERSHOTGUN
    beq t2, t4, 12f
    mv t1, t4
12: slli t4, t1, 2
    add t4, t4, s0
    lw t4, PL_WEAPONOWNED(t4)
    beqz t4, 20f
    beq t1, t2, 20f
    li t4, GM_SHAREWARE
    bne t3, t4, 13f
    li t4, WP_PLASMA
    beq t1, t4, 20f
    li t4, WP_BFG
    beq t1, t4, 20f
13: sw t1, PL_PENDINGWEAPON(s0)
20: # use
    lbu t0, PL_CMD_BUTTONS(s0)
    andi t0, t0, BT_USE
    beqz t0, 21f
    lw t1, PL_USEDOWN(s0)
    bnez t1, 22f
    mv a0, s0
    call P_UseLines
    li t1, 1
    sw t1, PL_USEDOWN(s0)
    j 22f
21: sw zero, PL_USEDOWN(s0)
22: mv a0, s0
    call P_MovePsprites
    # powers and flashes (spec 04 §9.7)
    lw t0, PL_POWERS+PW_STRENGTH*4(s0)
    beqz t0, 30f
    addiw t0, t0, 1
    sw t0, PL_POWERS+PW_STRENGTH*4(s0)
30: lw t0, PL_POWERS+PW_INVULNERABILITY*4(s0)
    beqz t0, 31f
    addiw t0, t0, -1
    sw t0, PL_POWERS+PW_INVULNERABILITY*4(s0)
31: lw t0, PL_POWERS+PW_INVISIBILITY*4(s0)
    beqz t0, 32f
    addiw t0, t0, -1
    sw t0, PL_POWERS+PW_INVISIBILITY*4(s0)
    bnez t0, 32f
    ld t1, PL_MO(s0)
    lw t2, MO_FLAGS(t1)
    li t3, ~MF_SHADOWED
    and t2, t2, t3
    sw t2, MO_FLAGS(t1)
32: lw t0, PL_POWERS+PW_INFRARED*4(s0)
    beqz t0, 33f
    addiw t0, t0, -1
    sw t0, PL_POWERS+PW_INFRARED*4(s0)
33: lw t0, PL_POWERS+PW_IRONFEET*4(s0)
    beqz t0, 34f
    addiw t0, t0, -1
    sw t0, PL_POWERS+PW_IRONFEET*4(s0)
34: lw t0, PL_DAMAGECOUNT(s0)
    beqz t0, 35f
    addiw t0, t0, -1
    sw t0, PL_DAMAGECOUNT(s0)
35: lw t0, PL_BONUSCOUNT(s0)
    beqz t0, 36f
    addiw t0, t0, -1
    sw t0, PL_BONUSCOUNT(s0)
36: li t2, 0
    lw t0, PL_POWERS+PW_INVULNERABILITY*4(s0)
    beqz t0, 37f
    li t1, 4*32
    bgt t0, t1, 361f
    andi t1, t0, 8
    beqz t1, 39f
361: li t2, 32
    j 39f
37: lw t0, PL_POWERS+PW_INFRARED*4(s0)
    beqz t0, 39f
    li t1, 4*32
    bgt t0, t1, 371f
    andi t1, t0, 8
    beqz t1, 39f
371: li t2, 1
39: sw t2, PL_FIXEDCOLORMAP(s0)
99: FLEAVE 2
