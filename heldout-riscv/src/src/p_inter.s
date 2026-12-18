# p_inter.s - getting things, damage, death (P2)
.include "defs.inc"

.equ BONUSADD, 6
.equ SK_BABY, 0
.equ SK_NIGHTMARE, 4

.macro FINE rd, ang, table
  srliw \rd, \ang, 19
  slli \rd, \rd, 2
  la t6, \table
  add \rd, \rd, t6
  lw \rd, 0(\rd)
.endm

# MSG txt : player (s2) message = textptrs[txt]
.macro MSG txt
  la t0, textptrs
  ld t0, (\txt)*8(t0)
  sd t0, PL_MESSAGE(s2)
.endm

.section .rodata
pi_badammo: .asciz "P_GiveAmmo: bad type %d"
pi_badthing: .asciz "P_SpecialThing: Unknown gettable thing"
.balign 8
pi_jump:
  .dword pi_arm1, pi_arm2, pi_bad, pi_bad, pi_bad, pi_bon1, pi_bon2
  .dword pi_bkey, pi_rkey, pi_ykey, pi_bsku, pi_rsku, pi_ysku
  .dword pi_stim, pi_medi, pi_soul, pi_pinv, pi_pstr, pi_pins, pi_mega
  .dword pi_suit, pi_pmap, pi_pvis, pi_clip, pi_ammo, pi_rock, pi_brok
  .dword pi_cell, pi_celp, pi_shel, pi_sbox, pi_bpak, pi_bfug, pi_mgun
  .dword pi_csaw, pi_laun, pi_plas, pi_shot, pi_sgn2

.section .data
.balign 4
.globl maxammo
maxammo: .word 200, 50, 300, 50
.globl clipammo
clipammo: .word 10, 4, 20, 1

.section .text

# P_GiveAmmo(player, ammo, num) -> bool
.globl P_GiveAmmo
P_GiveAmmo:
  FENTER 3
  mv s0, a0
  mv s1, a1
  mv s2, a2
  li t0, AM_NOAMMO
  beq s1, t0, 80f
  bltz s1, 1f
  li t0, NUMAMMO
  blt s1, t0, 2f
1:
  la a0, pi_badammo
  mv a1, s1
  call I_Error
2:
  slli t1, s1, 2
  add t1, t1, s0
  lw t2, PL_AMMO(t1)
  lw t3, PL_MAXAMMO(t1)
  beq t2, t3, 80f
  la t4, clipammo
  slli t5, s1, 2
  add t4, t4, t5
  lw t5, 0(t4)
  beqz s2, 3f
  mulw s2, s2, t5
  j 4f
3:
  sraiw s2, t5, 1
4:
  lw t6, gameskill
  beqz t6, 5f
  li t0, SK_NIGHTMARE
  bne t6, t0, 6f
5:
  slliw s2, s2, 1
6:
  addw t4, t2, s2
  ble t4, t3, 7f
  mv t4, t3
7:
  sw t4, PL_AMMO(t1)
  bnez t2, 81f
  lw t0, PL_READYWEAPON(s0)
  li t1, AM_CLIP
  bne s1, t1, 10f
  bnez t0, 81f                  # not the fist
  lw t2, PL_WEAPONOWNED+WP_CHAINGUN*4(s0)
  li t3, WP_PISTOL
  beqz t2, 9f
  li t3, WP_CHAINGUN
9:
  sw t3, PL_PENDINGWEAPON(s0)
  j 81f
10:
  li t1, AM_SHELL
  bne s1, t1, 11f
  li t3, WP_SHOTGUN
  j 20f
11:
  li t1, AM_CELL
  bne s1, t1, 12f
  li t3, WP_PLASMA
20:
  li t1, WP_PISTOL              # fist or pistol carried
  bgtu t0, t1, 81f
  j 21f
12:
  bnez t0, 81f                  # rockets: fist only
  li t3, WP_MISSILE
21:
  slli t4, t3, 2
  add t4, t4, s0
  lw t4, PL_WEAPONOWNED(t4)
  beqz t4, 81f
  sw t3, PL_PENDINGWEAPON(s0)
81:
  li a0, 1
  FLEAVE 3
80:
  li a0, 0
  FLEAVE 3

# pi_isconsole(player) -> a0 = 1 if player is the local player
pi_isconsole:
  la t0, players
  lw t1, consoleplayer
  li t2, SIZEOF_PLAYER
  mul t1, t1, t2
  add t0, t0, t1
  sub a0, a0, t0
  seqz a0, a0
  ret

# P_GiveWeapon(player, weapon, dropped) -> bool
.globl P_GiveWeapon
P_GiveWeapon:
  FENTER 5
  mv s0, a0
  mv s1, a1
  mv s2, a2
  slli t0, s1, 2
  add t0, t0, s0
  addi s3, t0, PL_WEAPONOWNED     # &weaponowned[weapon]
  li t1, 24
  mul t1, s1, t1
  la t2, weaponinfo
  add t1, t1, t2
  lw s4, WI_AMMO(t1)              # ammo type
  lw t0, netgame
  beqz t0, 10f
  lw t0, deathmatch
  li t2, 2
  beq t0, t2, 10f
  bnez s2, 10f
  lw t0, 0(s3)
  bnez t0, 80f
  lw t0, PL_BONUSCOUNT(s0)
  addiw t0, t0, BONUSADD
  sw t0, PL_BONUSCOUNT(s0)
  li t0, 1
  sw t0, 0(s3)
  li a2, 2
  lw t0, deathmatch
  beqz t0, 1f
  li a2, 5
1:
  mv a0, s0
  mv a1, s4
  call P_GiveAmmo
  sw s1, PL_PENDINGWEAPON(s0)
  mv a0, s0
  call pi_isconsole
  beqz a0, 80f
  li a0, 0
  li a1, SFX_WPNUP
  call S_StartSound
80:
  li a0, 0
  FLEAVE 5
10:
  li t0, AM_NOAMMO
  beq s4, t0, 11f
  mv a0, s0
  mv a1, s4
  li a2, 2
  beqz s2, 12f
  li a2, 1
12:
  call P_GiveAmmo
  mv s4, a0
  j 13f
11:
  li s4, 0
13:
  lw t0, 0(s3)
  bnez t0, 14f
  li t0, 1
  sw t0, 0(s3)
  sw s1, PL_PENDINGWEAPON(s0)
  li a0, 1
  FLEAVE 5
14:
  mv a0, s4
  FLEAVE 5

# P_GiveBody(player, num) -> bool
.globl P_GiveBody
P_GiveBody:
  lw t0, PL_HEALTH(a0)
  li t1, 100
  bge t0, t1, 1f
  addw t0, t0, a1
  ble t0, t1, 2f
  mv t0, t1
2:
  sw t0, PL_HEALTH(a0)
  ld t2, PL_MO(a0)
  sw t0, MO_HEALTH(t2)
  li a0, 1
  ret
1:
  li a0, 0
  ret

# P_GiveArmor(player, armortype) -> bool
.globl P_GiveArmor
P_GiveArmor:
  li t0, 100
  mulw t0, a1, t0
  lw t1, PL_ARMORPOINTS(a0)
  bge t1, t0, 1f
  sw a1, PL_ARMORTYPE(a0)
  sw t0, PL_ARMORPOINTS(a0)
  li a0, 1
  ret
1:
  li a0, 0
  ret

# P_GiveCard(player, card)
.globl P_GiveCard
P_GiveCard:
  slli t0, a1, 2
  add t0, t0, a0
  lw t1, PL_CARDS(t0)
  bnez t1, 1f
  li t1, BONUSADD
  sw t1, PL_BONUSCOUNT(a0)
  li t1, 1
  sw t1, PL_CARDS(t0)
1:
  ret

# P_GivePower(player, power) -> bool
.globl P_GivePower
P_GivePower:
  slli t0, a1, 2
  add t0, t0, a0
  li t1, PW_INVULNERABILITY
  li t2, INVULNTICS
  beq a1, t1, 1f
  li t1, PW_INFRARED
  li t2, INFRATICS
  beq a1, t1, 1f
  li t1, PW_IRONFEET
  li t2, IRONTICS
  beq a1, t1, 1f
  li t1, PW_INVISIBILITY
  bne a1, t1, 2f
  li t2, INVISTICS
  ld t3, PL_MO(a0)
  lw t4, MO_FLAGS(t3)
  li t5, MF_SHADOWED
  or t4, t4, t5
  sw t4, MO_FLAGS(t3)
1:
  sw t2, PL_POWERS(t0)
  li a0, 1
  ret
2:
  li t1, PW_STRENGTH
  bne a1, t1, 3f
  addi sp, sp, -16
  sd ra, 0(sp)
  sd t0, 8(sp)
  li a1, 100
  call P_GiveBody
  ld t0, 8(sp)
  ld ra, 0(sp)
  addi sp, sp, 16
  li t2, 1
  j 1b
3:
  lw t1, PL_POWERS(t0)
  bnez t1, 4f
  li t2, 1
  j 1b
4:
  li a0, 0
  ret

# P_TouchSpecialThing(special, toucher)
.globl P_TouchSpecialThing
P_TouchSpecialThing:
  FENTER 4
  mv s0, a0
  mv s1, a1
  lw t0, MO_Z(s0)
  lw t1, MO_Z(s1)
  subw t0, t0, t1
  lw t2, MO_HEIGHT(s1)
  bgt t0, t2, pi_ret
  li t2, -8*FRACUNIT
  blt t0, t2, pi_ret
  li s3, SFX_ITEMUP
  ld s2, MO_PLAYER(s1)
  lw t0, MO_HEALTH(s1)
  blez t0, pi_ret
  lw t0, MO_SPRITE(s0)
  addi t0, t0, -SPR_ARM1
  li t1, SPR_SGN2-SPR_ARM1
  bgtu t0, t1, pi_bad
  slli t0, t0, 3
  la t1, pi_jump
  add t1, t1, t0
  ld t1, 0(t1)
  jr t1

pi_bad:
  la a0, pi_badthing
  call I_Error

pi_arm1:
  mv a0, s2
  li a1, 1
  call P_GiveArmor
  beqz a0, pi_ret
  MSG TXT_PICKUP_GREEN_ARMOR
  j pi_done
pi_arm2:
  mv a0, s2
  li a1, 2
  call P_GiveArmor
  beqz a0, pi_ret
  MSG TXT_PICKUP_BLUE_ARMOR
  j pi_done
pi_bon1:
  lw t0, PL_HEALTH(s2)
  addiw t0, t0, 1
  li t1, 200
  ble t0, t1, 1f
  mv t0, t1
1:
  sw t0, PL_HEALTH(s2)
  ld t1, PL_MO(s2)
  sw t0, MO_HEALTH(t1)
  MSG TXT_PICKUP_HEALTH_BONUS
  j pi_done
pi_bon2:
  lw t0, PL_ARMORPOINTS(s2)
  addiw t0, t0, 1
  li t1, 200
  ble t0, t1, 1f
  mv t0, t1
1:
  sw t0, PL_ARMORPOINTS(s2)
  lw t0, PL_ARMORTYPE(s2)
  bnez t0, 2f
  li t0, 1
  sw t0, PL_ARMORTYPE(s2)
2:
  MSG TXT_PICKUP_ARMOR_BONUS
  j pi_done
pi_soul:
  lw t0, PL_HEALTH(s2)
  addiw t0, t0, 100
  li t1, 200
  ble t0, t1, 1f
  mv t0, t1
1:
  sw t0, PL_HEALTH(s2)
  ld t1, PL_MO(s2)
  sw t0, MO_HEALTH(t1)
  MSG TXT_PICKUP_SOULSPHERE
  li s3, SFX_GETPOW
  j pi_done
pi_mega:
  lw t0, gamemode
  li t1, GM_COMMERCIAL
  bne t0, t1, pi_ret
  li t0, 200
  sw t0, PL_HEALTH(s2)
  ld t1, PL_MO(s2)
  sw t0, MO_HEALTH(t1)
  mv a0, s2
  li a1, 2
  call P_GiveArmor
  MSG TXT_PICKUP_MEGASPHERE
  li s3, SFX_GETPOW
  j pi_done

pi_bkey:
  li a1, IT_BLUECARD
  li a2, TXT_PICKUP_BLUE_KEYCARD
  j pi_key
pi_ykey:
  li a1, IT_YELLOWCARD
  li a2, TXT_PICKUP_YELLOW_KEYCARD
  j pi_key
pi_rkey:
  li a1, IT_REDCARD
  li a2, TXT_PICKUP_RED_KEYCARD
  j pi_key
pi_bsku:
  li a1, IT_BLUESKULL
  li a2, TXT_PICKUP_BLUE_SKULL_KEY
  j pi_key
pi_ysku:
  li a1, IT_YELLOWSKULL
  li a2, TXT_PICKUP_YELLOW_SKULL_KEY
  j pi_key
pi_rsku:
  li a1, IT_REDSKULL
  li a2, TXT_PICKUP_RED_SKULL_KEY
pi_key:
  slli t0, a1, 2
  add t0, t0, s2
  lw t1, PL_CARDS(t0)
  bnez t1, 1f
  la t0, textptrs
  slli t1, a2, 3
  add t0, t0, t1
  ld t0, 0(t0)
  sd t0, PL_MESSAGE(s2)
1:
  mv a0, s2
  call P_GiveCard
  lw t0, netgame
  bnez t0, pi_ret
  j pi_done

pi_stim:
  mv a0, s2
  li a1, 10
  call P_GiveBody
  beqz a0, pi_ret
  MSG TXT_PICKUP_STIMPACK
  j pi_done
pi_medi:
  mv a0, s2
  li a1, 25
  call P_GiveBody
  beqz a0, pi_ret
  lw t1, PL_HEALTH(s2)
  li t2, 25
  bge t1, t2, 1f
  MSG TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT
  j pi_done
1:
  MSG TXT_PICKUP_MEDIKIT
  j pi_done

# power items: a1 = power, a2 = text
pi_pinv:
  li a1, PW_INVULNERABILITY
  li a2, TXT_PICKUP_INVULNERABILITY
  j pi_power
pi_pins:
  li a1, PW_INVISIBILITY
  li a2, TXT_PICKUP_PARTIAL_INVISIBILITY
  j pi_power
pi_suit:
  li a1, PW_IRONFEET
  li a2, TXT_PICKUP_RADIATION_SUIT
  j pi_power
pi_pmap:
  li a1, PW_ALLMAP
  li a2, TXT_PICKUP_COMPUTER_MAP
  j pi_power
pi_pvis:
  li a1, PW_INFRARED
  li a2, TXT_PICKUP_LIGHT_VISOR
  j pi_power
pi_pstr:
  li a1, PW_STRENGTH
  li a2, TXT_PICKUP_BERSERK_PACK
pi_power:
  mv a0, s2
  mv s3, a2
  call P_GivePower
  beqz a0, pi_ret
  la t0, textptrs
  slli t1, s3, 3
  add t0, t0, t1
  ld t0, 0(t0)
  sd t0, PL_MESSAGE(s2)
  li t1, TXT_PICKUP_BERSERK_PACK
  bne s3, t1, 1f
  lw t0, PL_READYWEAPON(s2)
  li t1, WP_FIST
  beq t0, t1, 1f
  sw t1, PL_PENDINGWEAPON(s2)
1:
  li s3, SFX_GETPOW
  j pi_done

# ammo items: a1 = ammo, a2 = num, a3 = text
pi_clip:
  li a1, AM_CLIP
  li a2, 1
  lw t0, MO_FLAGS(s0)
  li t1, MF_DROPPED
  and t0, t0, t1
  beqz t0, 1f
  li a2, 0
1:
  li a3, TXT_PICKUP_CLIP
  j pi_giveammo
pi_ammo:
  li a1, AM_CLIP
  li a2, 5
  li a3, TXT_PICKUP_BOX_OF_BULLETS
  j pi_giveammo
pi_rock:
  li a1, AM_MISL
  li a2, 1
  li a3, TXT_PICKUP_ROCKET
  j pi_giveammo
pi_brok:
  li a1, AM_MISL
  li a2, 5
  li a3, TXT_PICKUP_BOX_OF_ROCKETS
  j pi_giveammo
pi_cell:
  li a1, AM_CELL
  li a2, 1
  li a3, TXT_PICKUP_ENERGY_CELL
  j pi_giveammo
pi_celp:
  li a1, AM_CELL
  li a2, 5
  li a3, TXT_PICKUP_CELL_PACK
  j pi_giveammo
pi_shel:
  li a1, AM_SHELL
  li a2, 1
  li a3, TXT_PICKUP_SHELLS
  j pi_giveammo
pi_sbox:
  li a1, AM_SHELL
  li a2, 5
  li a3, TXT_PICKUP_BOX_OF_SHELLS
pi_giveammo:
  mv a0, s2
  mv s3, a3
  call P_GiveAmmo
  beqz a0, pi_ret
pi_msg_s3:
  la t0, textptrs
  slli t1, s3, 3
  add t0, t0, t1
  ld t0, 0(t0)
  sd t0, PL_MESSAGE(s2)
  li s3, SFX_ITEMUP
  j pi_done

pi_bpak:
  lw t0, PL_BACKPACK(s2)
  bnez t0, 2f
  li t1, 0
1:
  slli t2, t1, 2
  add t2, t2, s2
  lw t3, PL_MAXAMMO(t2)
  slliw t3, t3, 1
  sw t3, PL_MAXAMMO(t2)
  addi t1, t1, 1
  li t2, NUMAMMO
  blt t1, t2, 1b
  li t0, 1
  sw t0, PL_BACKPACK(s2)
2:
  li s3, 0
3:
  mv a0, s2
  mv a1, s3
  li a2, 1
  call P_GiveAmmo
  addi s3, s3, 1
  li t0, NUMAMMO
  blt s3, t0, 3b
  li s3, TXT_PICKUP_BACKPACK
  j pi_msg_s3

# weapons: a1 = weapon, a2 = dropped, a3 = text
pi_bfug:
  li a1, WP_BFG
  li a2, 0
  li a3, TXT_PICKUP_BFG
  j pi_weapon
pi_mgun:
  li a1, WP_CHAINGUN
  li a3, TXT_PICKUP_CHAINGUN
  j pi_weapondr
pi_csaw:
  li a1, WP_CHAINSAW
  li a2, 0
  li a3, TXT_PICKUP_CHAINSAW
  j pi_weapon
pi_laun:
  li a1, WP_MISSILE
  li a2, 0
  li a3, TXT_PICKUP_ROCKET_LAUNCHER
  j pi_weapon
pi_plas:
  li a1, WP_PLASMA
  li a2, 0
  li a3, TXT_PICKUP_PLASMA_RIFLE
  j pi_weapon
pi_shot:
  li a1, WP_SHOTGUN
  li a3, TXT_PICKUP_SHOTGUN
  j pi_weapondr
pi_sgn2:
  li a1, WP_SUPERSHOTGUN
  li a3, TXT_PICKUP_SUPER_SHOTGUN
pi_weapondr:
  lw t0, MO_FLAGS(s0)
  li t1, MF_DROPPED
  and t0, t0, t1
  snez a2, t0
pi_weapon:
  mv a0, s2
  mv s3, a3
  call P_GiveWeapon
  beqz a0, pi_ret
  la t0, textptrs
  slli t1, s3, 3
  add t0, t0, t1
  ld t0, 0(t0)
  sd t0, PL_MESSAGE(s2)
  li s3, SFX_WPNUP

pi_done:
  lw t0, MO_FLAGS(s0)
  li t1, MF_COUNTS_AS_ITEM
  and t0, t0, t1
  beqz t0, 1f
  lw t0, PL_ITEMCOUNT(s2)
  addiw t0, t0, 1
  sw t0, PL_ITEMCOUNT(s2)
1:
  mv a0, s0
  call P_RemoveMobj
  lw t0, PL_BONUSCOUNT(s2)
  addiw t0, t0, BONUSADD
  sw t0, PL_BONUSCOUNT(s2)
  mv a0, s2
  call pi_isconsole
  beqz a0, pi_ret
  li a0, 0
  mv a1, s3
  call S_StartSound
pi_ret:
  FLEAVE 4

# P_KillMobj(source, target)
.globl P_KillMobj
P_KillMobj:
  FENTER 3
  mv s0, a0
  mv s1, a1
  lw t0, MO_FLAGS(s1)
  li t1, ~(MF_SHOOTABLE|MF_FLOATS|MF_CHARGING)
  and t0, t0, t1
  lw t2, MO_TYPE(s1)
  li t3, MT_SKULL
  beq t2, t3, 1f
  li t1, ~MF_NO_GRAVITY
  and t0, t0, t1
1:
  li t1, MF_CORPSE|MF_CROSSES_LEDGES
  or t0, t0, t1
  sw t0, MO_FLAGS(s1)
  lw t1, MO_HEIGHT(s1)
  sraiw t1, t1, 2
  sw t1, MO_HEIGHT(s1)
  li t3, MF_COUNTS_AS_KILL
  and t3, t0, t3                  # counts as kill
  beqz s0, 3f
  ld t1, MO_PLAYER(s0)
  beqz t1, 3f
  beqz t3, 2f
  lw t2, PL_KILLCOUNT(t1)
  addiw t2, t2, 1
  sw t2, PL_KILLCOUNT(t1)
2:
  ld t2, MO_PLAYER(s1)
  beqz t2, 4f
  la t4, players
  sub t2, t2, t4
  li t4, SIZEOF_PLAYER
  divu t2, t2, t4
  slli t2, t2, 2
  add t2, t2, t1
  lw t4, PL_FRAGS(t2)
  addiw t4, t4, 1
  sw t4, PL_FRAGS(t2)
  j 4f
3:
  lw t1, netgame
  bnez t1, 4f
  beqz t3, 4f
  la t1, players
  lw t2, PL_KILLCOUNT(t1)
  addiw t2, t2, 1
  sw t2, PL_KILLCOUNT(t1)
4:
  ld s2, MO_PLAYER(s1)
  beqz s2, 6f
  bnez s0, 5f
  la t4, players
  sub t2, s2, t4
  li t4, SIZEOF_PLAYER
  divu t2, t2, t4
  slli t2, t2, 2
  add t2, t2, s2
  lw t4, PL_FRAGS(t2)
  addiw t4, t4, 1
  sw t4, PL_FRAGS(t2)
5:
  lw t0, MO_FLAGS(s1)
  andi t0, t0, ~MF_SOLID
  sw t0, MO_FLAGS(s1)
  li t0, PST_DEAD
  sw t0, PL_PLAYERSTATE(s2)
  mv a0, s2
  call P_DropWeapon
  mv a0, s2
  call pi_isconsole
  beqz a0, 6f
  lw t0, automapactive
  beqz t0, 6f
  call AM_Stop
6:
  ld t0, MO_INFO(s1)
  lw t1, MI_SPAWNHEALTH(t0)
  negw t1, t1
  lw t2, MO_HEALTH(s1)
  lw a1, MI_XDEATHSTATE(t0)
  bge t2, t1, 7f
  bnez a1, 8f
7:
  lw a1, MI_DEATHSTATE(t0)
8:
  mv a0, s1
  call P_SetMobjState
  call P_Random
  andi a0, a0, 3
  lw t0, MO_TICS(s1)
  subw t0, t0, a0
  li t1, 1
  bge t0, t1, 9f
  mv t0, t1
9:
  sw t0, MO_TICS(s1)
  lw t0, MO_TYPE(s1)
  li a3, MTL_CLIP
  li t1, MT_WOLFSS
  beq t0, t1, 10f
  li t1, MT_POSSESSED
  beq t0, t1, 10f
  li a3, MTL_SHOTGUN_PICKUP
  li t1, MT_SHOTGUY
  beq t0, t1, 10f
  li a3, MTL_CHAINGUN_PICKUP
  li t1, MT_CHAINGUY
  beq t0, t1, 10f
  FLEAVE 3
10:
  lw a0, MO_X(s1)
  lw a1, MO_Y(s1)
  li a2, ONFLOORZ
  call P_SpawnMobj
  lw t0, MO_FLAGS(a0)
  li t1, MF_DROPPED
  or t0, t0, t1
  sw t0, MO_FLAGS(a0)
  FLEAVE 3

# P_DamageMobj(target, inflictor, source, damage)
.globl P_DamageMobj
P_DamageMobj:
  FENTER 7
  mv s0, a0
  mv s1, a1
  mv s2, a2
  mv s3, a3
  lw t0, MO_FLAGS(s0)
  andi t1, t0, MF_SHOOTABLE
  beqz t1, 99f
  lw t1, MO_HEALTH(s0)
  blez t1, 99f
  li t1, MF_CHARGING
  and t1, t0, t1
  beqz t1, 1f
  sw zero, MO_MOMX(s0)
  sw zero, MO_MOMY(s0)
  sw zero, MO_MOMZ(s0)
1:
  ld s4, MO_PLAYER(s0)
  beqz s4, 2f
  lw t1, gameskill
  bnez t1, 2f
  sraiw s3, s3, 1
2:
  # push
  beqz s1, 30f
  lw t0, MO_FLAGS(s0)
  li t1, MF_NO_CLIPPING
  and t0, t0, t1
  bnez t0, 30f
  beqz s2, 21f
  ld t0, MO_PLAYER(s2)
  beqz t0, 21f
  lw t1, PL_READYWEAPON(t0)
  li t2, WP_CHAINSAW
  beq t1, t2, 30f
21:
  lw a0, MO_X(s1)
  lw a1, MO_Y(s1)
  lw a2, MO_X(s0)
  lw a3, MO_Y(s0)
  call R_PointToAngle2
  mv s5, a0
  li t0, FRACUNIT>>3
  mulw t1, s3, t0
  li t0, 100
  mulw t1, t1, t0
  ld t2, MO_INFO(s0)
  lw t2, MI_MASS(t2)
  divw s6, t1, t2
  li t0, 40
  bge s3, t0, 22f
  lw t1, MO_HEALTH(s0)
  ble s3, t1, 22f
  lw t2, MO_Z(s0)
  lw t3, MO_Z(s1)
  subw t2, t2, t3
  li t4, 64*FRACUNIT
  ble t2, t4, 22f
  call P_Random
  andi a0, a0, 1
  beqz a0, 22f
  li t0, -0x80000000
  addw s5, s5, t0
  slliw s6, s6, 2
22:
  FINE t1, s5, finecosine
  FIXMUL t1, s6, t1
  lw t2, MO_MOMX(s0)
  addw t2, t2, t1
  sw t2, MO_MOMX(s0)
  FINE t1, s5, finesine
  FIXMUL t1, s6, t1
  lw t2, MO_MOMY(s0)
  addw t2, t2, t1
  sw t2, MO_MOMY(s0)
30:
  beqz s4, 40f
  ld t0, MO_SUBSECTOR(s0)
  ld t0, SS_SECTOR(t0)
  lh t1, SEC_SPECIAL(t0)
  li t2, 11
  bne t1, t2, 31f
  lw t3, MO_HEALTH(s0)
  blt s3, t3, 31f
  addiw s3, t3, -1
31:
  li t0, 1000
  bge s3, t0, 32f
  lw t1, PL_CHEATS(s4)
  andi t1, t1, CF_GODMODE
  bnez t1, 99f
  lw t1, PL_POWERS+PW_INVULNERABILITY*4(s4)
  bnez t1, 99f
32:
  lw t0, PL_ARMORTYPE(s4)
  beqz t0, 35f
  li t1, 1
  li t2, 2
  bne t0, t1, 33f
  li t2, 3
33:
  divw t3, s3, t2
  lw t4, PL_ARMORPOINTS(s4)
  bgt t4, t3, 34f
  mv t3, t4
  sw zero, PL_ARMORTYPE(s4)
34:
  subw t4, t4, t3
  sw t4, PL_ARMORPOINTS(s4)
  subw s3, s3, t3
35:
  lw t0, PL_HEALTH(s4)
  subw t0, t0, s3
  bgez t0, 36f
  li t0, 0
36:
  sw t0, PL_HEALTH(s4)
  sd s2, PL_ATTACKER(s4)
  lw t0, PL_DAMAGECOUNT(s4)
  addw t0, t0, s3
  li t1, 100
  ble t0, t1, 37f
  mv t0, t1
37:
  sw t0, PL_DAMAGECOUNT(s4)
40:
  lw t0, MO_HEALTH(s0)
  subw t0, t0, s3
  sw t0, MO_HEALTH(s0)
  bgtz t0, 41f
  mv a0, s2
  mv a1, s0
  call P_KillMobj
  j 99f
41:
  call P_Random
  ld t0, MO_INFO(s0)
  lw t1, MI_PAINCHANCE(t0)
  bge a0, t1, 42f
  lw t2, MO_FLAGS(s0)
  li t3, MF_CHARGING
  and t3, t2, t3
  bnez t3, 42f
  ori t2, t2, MF_JUST_HURT
  sw t2, MO_FLAGS(s0)
  lw a1, MI_PAINSTATE(t0)
  mv a0, s0
  call P_SetMobjState
42:
  sw zero, MO_REACTIONTIME(s0)
  lw t0, MO_THRESHOLD(s0)
  beqz t0, 43f
  lw t1, MO_TYPE(s0)
  li t2, MT_VILE
  bne t1, t2, 99f
43:
  beqz s2, 99f
  beq s2, s0, 99f
  lw t0, MO_TYPE(s2)
  li t1, MT_VILE
  beq t0, t1, 99f
  sd s2, MO_TARGET(s0)
  li t0, 100
  sw t0, MO_THRESHOLD(s0)
  ld t0, MO_INFO(s0)
  lw t1, MI_SPAWNSTATE(t0)
  li t2, 40
  mul t1, t1, t2
  la t2, states
  add t1, t1, t2
  ld t3, MO_STATE(s0)
  bne t3, t1, 99f
  lw a1, MI_SEESTATE(t0)
  beqz a1, 99f
  mv a0, s0
  call P_SetMobjState
99:
  FLEAVE 7
