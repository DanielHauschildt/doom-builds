# p_pspr.s - weapon sprites and weapon actions (P2)
.include "defs.inc"

.equ LOWERSPEED, 6*FRACUNIT
.equ RAISESPEED, 6*FRACUNIT
.equ WEAPONBOTTOM, 128*FRACUNIT
.equ WEAPONTOP, 32*FRACUNIT
.equ BFGCELLS, 40

.macro FINE rd, ang, table
  srliw \rd, \ang, 19
  slli \rd, \rd, 2
  la t6, \table
  add \rd, \rd, t6
  lw \rd, 0(\rd)
.endm

# rd = weaponinfo[player->readyweapon].field   (player in preg; uses t6)
.macro WINFO rd, preg, field
  lw \rd, PL_READYWEAPON(\preg)
  li t6, 24
  mul \rd, \rd, t6
  la t6, weaponinfo
  add \rd, \rd, t6
  lw \rd, \field(\rd)
.endm

.section .bss
.balign 4
.globl bulletslope
bulletslope: .zero 4

.section .text

# P_SetPsprite(player, position, stnum)
.globl P_SetPsprite
P_SetPsprite:
  FENTER 3
  mv s0, a0
  li t0, SIZEOF_PSP
  mul t0, a1, t0
  add s1, s0, t0
  addi s1, s1, PL_PSPRITES
  mv s2, a2
1:
  bnez s2, 2f
  sd zero, PSP_STATE(s1)
  j 9f
2:
  la t0, states
  li t1, 40
  mul t1, s2, t1
  add t0, t0, t1
  sd t0, PSP_STATE(s1)
  lw t1, ST_TICS(t0)
  sw t1, PSP_TICS(s1)
  lw t1, ST_MISC1(t0)
  beqz t1, 3f
  slliw t1, t1, FRACBITS
  sw t1, PSP_SX(s1)
  lw t1, ST_MISC2(t0)
  slliw t1, t1, FRACBITS
  sw t1, PSP_SY(s1)
3:
  ld t2, ST_ACTION(t0)
  beqz t2, 4f
  mv a0, s0
  mv a1, s1
  jalr t2
  ld t0, PSP_STATE(s1)
  beqz t0, 9f
4:
  ld t0, PSP_STATE(s1)
  lw s2, ST_NEXT(t0)
  lw t1, PSP_TICS(s1)
  beqz t1, 1b
9:
  FLEAVE 3

# pp_bringup(player)
pp_bringup:
  FENTER 1
  mv s0, a0
  lw t0, PL_PENDINGWEAPON(s0)
  li t1, WP_NOCHANGE
  bne t0, t1, 1f
  lw t0, PL_READYWEAPON(s0)
  sw t0, PL_PENDINGWEAPON(s0)
1:
  li t1, WP_CHAINSAW
  bne t0, t1, 2f
  ld a0, PL_MO(s0)
  li a1, SFX_SAWUP
  call S_StartSound
2:
  lw t0, PL_PENDINGWEAPON(s0)
  li t1, 24
  mul t0, t0, t1
  la t1, weaponinfo
  add t0, t0, t1
  lw a2, WI_UPSTATE(t0)
  li t1, WP_NOCHANGE
  sw t1, PL_PENDINGWEAPON(s0)
  li t1, WEAPONBOTTOM
  sw t1, PL_PSPRITES+PSP_SY(s0)
  mv a0, s0
  li a1, PS_WEAPON
  call P_SetPsprite
  FLEAVE 1

# pp_checkammo(player) -> bool
pp_checkammo:
  FENTER 1
  mv s0, a0
  lw t0, PL_READYWEAPON(s0)
  WINFO t1, s0, WI_AMMO
  li t2, 1
  li t3, WP_BFG
  bne t0, t3, 1f
  li t2, BFGCELLS
1:
  li t3, WP_SUPERSHOTGUN
  bne t0, t3, 2f
  li t2, 2
2:
  li t3, AM_NOAMMO
  beq t1, t3, 90f
  slli t4, t1, 2
  add t4, t4, s0
  lw t5, PL_AMMO(t4)
  bge t5, t2, 90f
  # choose a new weapon
  lw t6, gamemode
  lw a1, PL_AMMO+AM_CLIP*4(s0)
  lw a2, PL_AMMO+AM_SHELL*4(s0)
  lw a3, PL_AMMO+AM_CELL*4(s0)
  lw a4, PL_AMMO+AM_MISL*4(s0)
  lw t0, PL_WEAPONOWNED+WP_PLASMA*4(s0)
  beqz t0, 10f
  blez a3, 10f
  li t1, GM_SHAREWARE
  beq t6, t1, 10f
  li a0, WP_PLASMA
  j 50f
10:
  lw t0, PL_WEAPONOWNED+WP_SUPERSHOTGUN*4(s0)
  beqz t0, 11f
  li t1, 2
  ble a2, t1, 11f
  li t1, GM_COMMERCIAL
  bne t6, t1, 11f
  li a0, WP_SUPERSHOTGUN
  j 50f
11:
  lw t0, PL_WEAPONOWNED+WP_CHAINGUN*4(s0)
  beqz t0, 12f
  blez a1, 12f
  li a0, WP_CHAINGUN
  j 50f
12:
  lw t0, PL_WEAPONOWNED+WP_SHOTGUN*4(s0)
  beqz t0, 13f
  blez a2, 13f
  li a0, WP_SHOTGUN
  j 50f
13:
  blez a1, 14f
  li a0, WP_PISTOL
  j 50f
14:
  lw t0, PL_WEAPONOWNED+WP_CHAINSAW*4(s0)
  beqz t0, 15f
  li a0, WP_CHAINSAW
  j 50f
15:
  lw t0, PL_WEAPONOWNED+WP_MISSILE*4(s0)
  beqz t0, 16f
  blez a4, 16f
  li a0, WP_MISSILE
  j 50f
16:
  lw t0, PL_WEAPONOWNED+WP_BFG*4(s0)
  beqz t0, 17f
  li t1, BFGCELLS
  ble a3, t1, 17f
  li t1, GM_SHAREWARE
  beq t6, t1, 17f
  li a0, WP_BFG
  j 50f
17:
  li a0, WP_FIST
50:
  sw a0, PL_PENDINGWEAPON(s0)
  WINFO a2, s0, WI_DOWNSTATE
  mv a0, s0
  li a1, PS_WEAPON
  call P_SetPsprite
  li a0, 0
  FLEAVE 1
90:
  li a0, 1
  FLEAVE 1

# P_FireWeapon(player)
.globl P_FireWeapon
P_FireWeapon:
  FENTER 1
  mv s0, a0
  call pp_checkammo
  beqz a0, 9f
  ld a0, PL_MO(s0)
  li a1, S_PLAYER_ATTACK_1
  call P_SetMobjState
  WINFO a2, s0, WI_ATKSTATE
  mv a0, s0
  li a1, PS_WEAPON
  call P_SetPsprite
  ld a0, PL_MO(s0)
  mv a1, a0
  call P_NoiseAlert
9:
  FLEAVE 1

# P_DropWeapon(player)
.globl P_DropWeapon
P_DropWeapon:
  WINFO a2, a0, WI_DOWNSTATE
  li a1, PS_WEAPON
  tail P_SetPsprite

# A_WeaponReady(player, psp)
.globl A_WeaponReady
A_WeaponReady:
  FENTER 2
  mv s0, a0
  mv s1, a1
  ld a0, PL_MO(s0)
  ld t1, MO_STATE(a0)
  la t2, states + S_PLAYER_ATTACK_1*40
  beq t1, t2, 1f
  la t2, states + S_PLAYER_ATTACK_2*40
  bne t1, t2, 2f
1:
  li a1, S_PLAYER
  call P_SetMobjState
2:
  lw t0, PL_READYWEAPON(s0)
  li t1, WP_CHAINSAW
  bne t0, t1, 3f
  ld t0, PSP_STATE(s1)
  la t1, states + S_CHAINSAW_READY*40
  bne t0, t1, 3f
  ld a0, PL_MO(s0)
  li a1, SFX_SAWIDL
  call S_StartSound
3:
  lw t0, PL_PENDINGWEAPON(s0)
  li t1, WP_NOCHANGE
  bne t0, t1, 8f
  lw t0, PL_HEALTH(s0)
  beqz t0, 8f
  lbu t0, PL_CMD_BUTTONS(s0)
  andi t0, t0, BT_ATTACK
  beqz t0, 5f
  lw t1, PL_ATTACKDOWN(s0)
  beqz t1, 4f
  lw t2, PL_READYWEAPON(s0)
  li t3, WP_MISSILE
  beq t2, t3, 6f
  li t3, WP_BFG
  beq t2, t3, 6f
4:
  li t0, 1
  sw t0, PL_ATTACKDOWN(s0)
  mv a0, s0
  call P_FireWeapon
  j 9f
5:
  sw zero, PL_ATTACKDOWN(s0)
6:
  lw t0, leveltime
  slliw t0, t0, 7
  li t1, FINEMASK
  and t0, t0, t1
  lw t2, PL_BOB(s0)
  slli t3, t0, 2
  la t4, finecosine
  add t4, t4, t3
  lw t4, 0(t4)
  FIXMUL t4, t2, t4
  li t5, FRACUNIT
  addw t4, t4, t5
  sw t4, PSP_SX(s1)
  li t1, FINEANGLES/2-1
  and t0, t0, t1
  slli t3, t0, 2
  la t4, finesine
  add t4, t4, t3
  lw t4, 0(t4)
  FIXMUL t4, t2, t4
  li t5, WEAPONTOP
  addw t4, t4, t5
  sw t4, PSP_SY(s1)
  j 9f
8:
  WINFO a2, s0, WI_DOWNSTATE
  mv a0, s0
  li a1, PS_WEAPON
  call P_SetPsprite
9:
  FLEAVE 2

# A_ReFire(player, psp)
.globl A_ReFire
A_ReFire:
  lbu t0, PL_CMD_BUTTONS(a0)
  andi t0, t0, BT_ATTACK
  beqz t0, 1f
  lw t0, PL_PENDINGWEAPON(a0)
  li t1, WP_NOCHANGE
  bne t0, t1, 1f
  lw t0, PL_HEALTH(a0)
  beqz t0, 1f
  lw t0, PL_REFIRE(a0)
  addiw t0, t0, 1
  sw t0, PL_REFIRE(a0)
  tail P_FireWeapon
1:
  sw zero, PL_REFIRE(a0)
  tail pp_checkammo

.globl A_CheckReload
A_CheckReload:
  tail pp_checkammo

# A_Lower(player, psp)
.globl A_Lower
A_Lower:
  lw t0, PSP_SY(a1)
  li t1, LOWERSPEED
  addw t0, t0, t1
  sw t0, PSP_SY(a1)
  li t1, WEAPONBOTTOM
  bge t0, t1, 1f
  ret
1:
  lw t2, PL_PLAYERSTATE(a0)
  li t3, PST_DEAD
  bne t2, t3, 2f
  sw t1, PSP_SY(a1)
  ret
2:
  lw t2, PL_HEALTH(a0)
  bnez t2, 3f
  li a1, PS_WEAPON
  li a2, 0
  tail P_SetPsprite
3:
  lw t2, PL_PENDINGWEAPON(a0)
  sw t2, PL_READYWEAPON(a0)
  tail pp_bringup

# A_Raise(player, psp)
.globl A_Raise
A_Raise:
  lw t0, PSP_SY(a1)
  li t1, RAISESPEED
  subw t0, t0, t1
  sw t0, PSP_SY(a1)
  li t1, WEAPONTOP
  ble t0, t1, 1f
  ret
1:
  sw t1, PSP_SY(a1)
  WINFO a2, a0, WI_READYSTATE
  li a1, PS_WEAPON
  tail P_SetPsprite

# A_GunFlash(player, psp)
.globl A_GunFlash
A_GunFlash:
  FENTER 1
  mv s0, a0
  ld a0, PL_MO(s0)
  li a1, S_PLAYER_ATTACK_2
  call P_SetMobjState
  WINFO a2, s0, WI_FLASHSTATE
  mv a0, s0
  li a1, PS_FLASH
  call P_SetPsprite
  FLEAVE 1

# pp_melee(player, range, berserk-flag): fist and chainsaw common part
# returns a0 = linetarget found by the aim (0 if none), s-regs preserved
pp_melee:
  FENTER 5
  mv s0, a0
  mv s1, a1
  mv s4, a2
  call P_Random
  li t0, 10
  remuw a0, a0, t0
  addiw a0, a0, 1
  slliw s2, a0, 1
  beqz s4, 1f
  lw t0, PL_POWERS+PW_STRENGTH*4(s0)
  beqz t0, 1f
  li t0, 10
  mulw s2, s2, t0
1:
  call P_SubRandom
  slliw a0, a0, 18
  ld t0, PL_MO(s0)
  lw s3, MO_ANGLE(t0)
  addw s3, s3, a0
  ld a0, PL_MO(s0)
  mv a1, s3
  mv a2, s1
  call P_AimLineAttack
  ld s4, linetarget
  mv a3, a0
  ld a0, PL_MO(s0)
  mv a1, s3
  mv a2, s1
  mv a4, s2
  call P_LineAttack
  mv a0, s4
  FLEAVE 5

# A_Punch(player, psp)
.globl A_Punch
A_Punch:
  FENTER 2
  mv s0, a0
  li a1, MELEERANGE
  li a2, 1
  call pp_melee
  beqz a0, 9f
  mv s1, a0
  ld a0, PL_MO(s0)
  li a1, SFX_PUNCH
  call S_StartSound
  ld t0, PL_MO(s0)
  lw a0, MO_X(t0)
  lw a1, MO_Y(t0)
  lw a2, MO_X(s1)
  lw a3, MO_Y(s1)
  call R_PointToAngle2
  ld t0, PL_MO(s0)
  sw a0, MO_ANGLE(t0)
9:
  FLEAVE 2

# A_Saw(player, psp)
.globl A_Saw
A_Saw:
  FENTER 2
  mv s0, a0
  li a1, MELEERANGE+1
  li a2, 0
  call pp_melee
  mv s1, a0
  bnez s1, 1f
  ld a0, PL_MO(s0)
  li a1, SFX_SAWFUL
  call S_StartSound
  j 9f
1:
  ld a0, PL_MO(s0)
  li a1, SFX_SAWHIT
  call S_StartSound
  ld t0, PL_MO(s0)
  lw a0, MO_X(t0)
  lw a1, MO_Y(t0)
  lw a2, MO_X(s1)
  lw a3, MO_Y(s1)
  call R_PointToAngle2
  ld t0, PL_MO(s0)
  lw t1, MO_ANGLE(t0)
  subw t2, a0, t1
  li t3, -0x80000000
  bleu t2, t3, 3f
  li t3, -0x33333333            # 0xFCCCCCCD
  bgeu t2, t3, 2f
  li t4, 0x030C30C3
  addw t1, a0, t4
  j 5f
2:
  li t4, 0x03333333
  subw t1, t1, t4
  j 5f
3:
  li t3, 0x03333333
  bleu t2, t3, 4f
  li t4, 0x030C30C3
  subw t1, a0, t4
  j 5f
4:
  addw t1, t1, t3
5:
  sw t1, MO_ANGLE(t0)
  lw t1, MO_FLAGS(t0)
  ori t1, t1, MF_JUST_ATTACKED
  sw t1, MO_FLAGS(t0)
9:
  FLEAVE 2

# pp_useammo(player, n)
pp_useammo:
  WINFO t0, a0, WI_AMMO
  slli t0, t0, 2
  add t0, t0, a0
  lw t1, PL_AMMO(t0)
  subw t1, t1, a1
  sw t1, PL_AMMO(t0)
  ret

# pp_flash(player, extra): flash picture enters weapon flashstate + extra
pp_flash:
  WINFO a2, a0, WI_FLASHSTATE
  addw a2, a2, a1
  li a1, PS_FLASH
  tail P_SetPsprite

.globl A_FireMissile
A_FireMissile:
  FENTER 1
  mv s0, a0
  li a1, 1
  call pp_useammo
  ld a0, PL_MO(s0)
  li a1, MT_ROCKET
  call P_SpawnPlayerMissile
  FLEAVE 1

.globl A_FireBFG
A_FireBFG:
  FENTER 1
  mv s0, a0
  li a1, BFGCELLS
  call pp_useammo
  ld a0, PL_MO(s0)
  li a1, MT_BFG
  call P_SpawnPlayerMissile
  FLEAVE 1

.globl A_FirePlasma
A_FirePlasma:
  FENTER 1
  mv s0, a0
  li a1, 1
  call pp_useammo
  call P_Random
  andi a1, a0, 1
  mv a0, s0
  call pp_flash
  ld a0, PL_MO(s0)
  li a1, MT_PLASMA
  call P_SpawnPlayerMissile
  FLEAVE 1

# P_BulletSlope(mo)
.globl P_BulletSlope
P_BulletSlope:
  FENTER 2
  mv s0, a0
  lw s1, MO_ANGLE(s0)
  mv a1, s1
  li a2, 1024*FRACUNIT
  call P_AimLineAttack
  la t0, bulletslope
  sw a0, 0(t0)
  ld t0, linetarget
  bnez t0, 9f
  li t0, 1<<26
  addw s1, s1, t0
  mv a0, s0
  mv a1, s1
  li a2, 1024*FRACUNIT
  call P_AimLineAttack
  la t0, bulletslope
  sw a0, 0(t0)
  ld t0, linetarget
  bnez t0, 9f
  li t0, 2<<26
  subw s1, s1, t0
  mv a0, s0
  mv a1, s1
  li a2, 1024*FRACUNIT
  call P_AimLineAttack
  la t0, bulletslope
  sw a0, 0(t0)
9:
  FLEAVE 2

# pp_shot(mo, accurate): one player bullet
pp_shot:
  FENTER 4
  mv s0, a0
  mv s3, a1
  call P_Random
  li t0, 3
  remuw a0, a0, t0
  addiw a0, a0, 1
  li t0, 5
  mulw s2, a0, t0
  lw s1, MO_ANGLE(s0)
  bnez s3, 1f
  call P_SubRandom
  slliw a0, a0, 18
  addw s1, s1, a0
1:
  mv a0, s0
  mv a1, s1
  li a2, MISSILERANGE
  lw a3, bulletslope
  mv a4, s2
  call P_LineAttack
  FLEAVE 4

# pp_firestart(player, sound, ammo): sound, attack-2 body state, use ammo,
# flash, bullet slope
pp_firestart:
  FENTER 3
  mv s0, a0
  mv s1, a1
  mv s2, a2
  ld a0, PL_MO(s0)
  call S_StartSound
  ld a0, PL_MO(s0)
  li a1, S_PLAYER_ATTACK_2
  call P_SetMobjState
  mv a0, s0
  mv a1, s2
  call pp_useammo
  mv a0, s0
  li a1, 0
  call pp_flash
  ld a0, PL_MO(s0)
  call P_BulletSlope
  FLEAVE 3

.globl A_FirePistol
A_FirePistol:
  FENTER 1
  mv s0, a0
  li a1, SFX_PISTOL
  li a2, 1
  call pp_firestart
  ld a0, PL_MO(s0)
  lw t0, PL_REFIRE(s0)
  seqz a1, t0
  call pp_shot
  FLEAVE 1

.globl A_FireShotgun
A_FireShotgun:
  FENTER 2
  mv s0, a0
  li a1, SFX_SHOTGN
  li a2, 1
  call pp_firestart
  li s1, 7
1:
  ld a0, PL_MO(s0)
  li a1, 0
  call pp_shot
  addi s1, s1, -1
  bnez s1, 1b
  FLEAVE 2

.globl A_FireShotgun2
A_FireShotgun2:
  FENTER 4
  mv s0, a0
  li a1, SFX_DSHTGN
  li a2, 2
  call pp_firestart
  li s1, 20
1:
  call P_Random
  li t0, 3
  remuw a0, a0, t0
  addiw a0, a0, 1
  li t0, 5
  mulw s2, a0, t0
  call P_SubRandom
  slliw a0, a0, 19
  ld t0, PL_MO(s0)
  lw s3, MO_ANGLE(t0)
  addw s3, s3, a0
  call P_SubRandom
  slliw a0, a0, 5
  lw a3, bulletslope
  addw a3, a3, a0
  ld a0, PL_MO(s0)
  mv a1, s3
  li a2, MISSILERANGE
  mv a4, s2
  call P_LineAttack
  addi s1, s1, -1
  bnez s1, 1b
  FLEAVE 4

.globl A_FireCGun
A_FireCGun:
  FENTER 2
  mv s0, a0
  mv s1, a1
  ld a0, PL_MO(s0)
  li a1, SFX_PISTOL
  call S_StartSound
  WINFO t0, s0, WI_AMMO
  slli t0, t0, 2
  add t0, t0, s0
  lw t1, PL_AMMO(t0)
  beqz t1, 9f
  ld a0, PL_MO(s0)
  li a1, S_PLAYER_ATTACK_2
  call P_SetMobjState
  mv a0, s0
  li a1, 1
  call pp_useammo
  ld t0, PSP_STATE(s1)
  lw a1, ST_NUM(t0)
  addiw a1, a1, -S_CHAINGUN_FIRE_1
  mv a0, s0
  call pp_flash
  ld a0, PL_MO(s0)
  call P_BulletSlope
  ld a0, PL_MO(s0)
  lw t0, PL_REFIRE(s0)
  seqz a1, t0
  call pp_shot
9:
  FLEAVE 2

.globl A_Light0
A_Light0:
  sw zero, PL_EXTRALIGHT(a0)
  ret

.globl A_Light1
A_Light1:
  li t0, 1
  sw t0, PL_EXTRALIGHT(a0)
  ret

.globl A_Light2
A_Light2:
  li t0, 2
  sw t0, PL_EXTRALIGHT(a0)
  ret

# A_BFGSpray(mo)  - object action of the BFG shot
.globl A_BFGSpray
A_BFGSpray:
  FENTER 6
  mv s0, a0
  ld s2, MO_TARGET(s0)
  bnez s2, 1f
  la s2, p2_nullmobj
1:
  li s1, 0
2:
  li t0, 40
  bge s1, t0, 9f
  lw a1, MO_ANGLE(s0)
  li t0, ANG45
  subw a1, a1, t0
  li t0, 0x01999999
  mulw t0, t0, s1
  addw a1, a1, t0
  mv a0, s2
  li a2, 1024*FRACUNIT
  call P_AimLineAttack
  ld s3, linetarget
  beqz s3, 8f
  lw a0, MO_X(s3)
  lw a1, MO_Y(s3)
  lw t0, MO_HEIGHT(s3)
  sraiw t0, t0, 2
  lw a2, MO_Z(s3)
  addw a2, a2, t0
  li a3, MT_EXTRABFG
  call P_SpawnMobj
  li s4, 0
  li s5, 15
3:
  call P_Random
  andi a0, a0, 7
  addiw a0, a0, 1
  addw s4, s4, a0
  addi s5, s5, -1
  bnez s5, 3b
  mv a0, s3
  ld a1, MO_TARGET(s0)
  mv a2, a1
  mv a3, s4
  call P_DamageMobj
8:
  addi s1, s1, 1
  j 2b
9:
  FLEAVE 6

.globl A_BFGsound
A_BFGsound:
  ld a0, PL_MO(a0)
  li a1, SFX_BFG
  tail S_StartSound

.globl A_OpenShotgun2
A_OpenShotgun2:
  ld a0, PL_MO(a0)
  li a1, SFX_DBOPN
  tail S_StartSound

.globl A_LoadShotgun2
A_LoadShotgun2:
  ld a0, PL_MO(a0)
  li a1, SFX_DBLOAD
  tail S_StartSound

.globl A_CloseShotgun2
A_CloseShotgun2:
  FENTER 2
  mv s0, a0
  mv s1, a1
  ld a0, PL_MO(s0)
  li a1, SFX_DBCLS
  call S_StartSound
  mv a0, s0
  mv a1, s1
  call A_ReFire
  FLEAVE 2

# P_SetupPsprites(player)
.globl P_SetupPsprites
P_SetupPsprites:
  sd zero, PL_PSPRITES+PSP_STATE(a0)
  sd zero, PL_PSPRITES+SIZEOF_PSP+PSP_STATE(a0)
  lw t0, PL_READYWEAPON(a0)
  sw t0, PL_PENDINGWEAPON(a0)
  tail pp_bringup

# P_MovePsprites(player)
.globl P_MovePsprites
P_MovePsprites:
  FENTER 2
  mv s0, a0
  li s1, 0
1:
  li t0, SIZEOF_PSP
  mul t0, t0, s1
  add t0, t0, s0
  addi t0, t0, PL_PSPRITES
  ld t1, PSP_STATE(t0)
  beqz t1, 2f
  lw t2, PSP_TICS(t0)
  li t3, -1
  beq t2, t3, 2f
  addiw t2, t2, -1
  sw t2, PSP_TICS(t0)
  bnez t2, 2f
  lw a2, ST_NEXT(t1)
  mv a0, s0
  mv a1, s1
  call P_SetPsprite
2:
  addi s1, s1, 1
  li t0, 2
  blt s1, t0, 1b
  lw t0, PL_PSPRITES+PSP_SX(s0)
  sw t0, PL_PSPRITES+SIZEOF_PSP+PSP_SX(s0)
  lw t0, PL_PSPRITES+PSP_SY(s0)
  sw t0, PL_PSPRITES+SIZEOF_PSP+PSP_SY(s0)
  FLEAVE 2
