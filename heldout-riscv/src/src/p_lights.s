# p_lights.s - P3: changing lights (spec 08 §4)
# Light movers use one layout (LT_*): broken light uses MAXLIGHT/MINLIGHT/MAXTIME/MINTIME,
# strobe MAXLIGHT/MINLIGHT/DARKTIME/BRIGHTTIME, fire flicker MAXLIGHT/MINLIGHT,
# glow MAXLIGHT/MINLIGHT/DIRECTION.  All have SECTOR and (except glow) COUNT.
.include "defs.inc"

.equ GLOWSPEED, 8
.equ STROBEBRIGHT, 5

.section .text

# p3_newlight(sector, func) -> new light mover (thinker added)
p3_newlight:
  FENTER 3
  mv s0, a0
  mv s1, a1
  li a0, SIZEOF_LIGHT
  call Z_LevelAlloc
  mv s2, a0
  call P_AddThinker
  sd s1, TH_FUNC(s2)
  sd s0, LT_SECTOR(s2)
  mv a0, s2
  FLEAVE 3

# T_FireFlicker(flick)
.globl T_FireFlicker
T_FireFlicker:
  lw t0, LT_COUNT(a0)
  addiw t0, t0, -1
  sw t0, LT_COUNT(a0)
  bnez t0, 9f
  FENTER 1
  mv s0, a0
  call P_Random
  andi a0, a0, 3
  slli a0, a0, 4            # amount
  ld t0, LT_SECTOR(s0)
  lh t1, SEC_LIGHTLEVEL(t0)
  subw t1, t1, a0
  lw t2, LT_MINLIGHT(s0)
  bge t1, t2, 1f
  sh t2, SEC_LIGHTLEVEL(t0)
  j 2f
1: lw t1, LT_MAXLIGHT(s0)
  subw t1, t1, a0
  sh t1, SEC_LIGHTLEVEL(t0)
2: li t0, 4
  sw t0, LT_COUNT(s0)
  FLEAVE 1
9: ret

# P_SpawnFireFlicker(sector)
.globl P_SpawnFireFlicker
P_SpawnFireFlicker:
  FENTER 2
  mv s0, a0
  sh zero, SEC_SPECIAL(s0)
  la a1, T_FireFlicker
  call p3_newlight
  mv s1, a0
  lh a1, SEC_LIGHTLEVEL(s0)
  sw a1, LT_MAXLIGHT(s1)
  mv a0, s0
  call P_FindMinSurroundingLight
  addiw a0, a0, 16
  sw a0, LT_MINLIGHT(s1)
  li t0, 4
  sw t0, LT_COUNT(s1)
  FLEAVE 2

# T_LightFlash(flash)
.globl T_LightFlash
T_LightFlash:
  lw t0, LT_COUNT(a0)
  addiw t0, t0, -1
  sw t0, LT_COUNT(a0)
  bnez t0, 9f
  FENTER 1
  mv s0, a0
  ld t0, LT_SECTOR(s0)
  lh t1, SEC_LIGHTLEVEL(t0)
  lw t2, LT_MAXLIGHT(s0)
  bne t1, t2, 1f
  lw t2, LT_MINLIGHT(s0)
  sh t2, SEC_LIGHTLEVEL(t0)
  call P_Random
  lw t1, LT_MINTIME(s0)
  j 2f
1: sh t2, SEC_LIGHTLEVEL(t0)
  call P_Random
  lw t1, LT_MAXTIME(s0)
2: and a0, a0, t1
  addiw a0, a0, 1
  sw a0, LT_COUNT(s0)
  FLEAVE 1
9: ret

# P_SpawnLightFlash(sector)
.globl P_SpawnLightFlash
P_SpawnLightFlash:
  FENTER 2
  mv s0, a0
  sh zero, SEC_SPECIAL(s0)
  la a1, T_LightFlash
  call p3_newlight
  mv s1, a0
  lh a1, SEC_LIGHTLEVEL(s0)
  sw a1, LT_MAXLIGHT(s1)
  mv a0, s0
  call P_FindMinSurroundingLight
  sw a0, LT_MINLIGHT(s1)
  li t0, 64
  sw t0, LT_MAXTIME(s1)
  li t0, 7
  sw t0, LT_MINTIME(s1)
  call P_Random
  andi a0, a0, 64
  addiw a0, a0, 1
  sw a0, LT_COUNT(s1)
  FLEAVE 2

# T_StrobeFlash(flash)
.globl T_StrobeFlash
T_StrobeFlash:
  lw t0, LT_COUNT(a0)
  addiw t0, t0, -1
  sw t0, LT_COUNT(a0)
  bnez t0, 9f
  ld t0, LT_SECTOR(a0)
  lh t1, SEC_LIGHTLEVEL(t0)
  lw t2, LT_MINLIGHT(a0)
  bne t1, t2, 1f
  lw t2, LT_MAXLIGHT(a0)
  sh t2, SEC_LIGHTLEVEL(t0)
  lw t2, LT_BRIGHTTIME(a0)
  sw t2, LT_COUNT(a0)
  ret
1: sh t2, SEC_LIGHTLEVEL(t0)
  lw t2, LT_DARKTIME(a0)
  sw t2, LT_COUNT(a0)
9: ret

# P_SpawnStrobeFlash(sector, fastOrSlow, inSync)
.globl P_SpawnStrobeFlash
P_SpawnStrobeFlash:
  FENTER 4
  mv s0, a0
  mv s2, a1
  mv s3, a2
  la a1, T_StrobeFlash
  call p3_newlight
  mv s1, a0
  sw s2, LT_DARKTIME(s1)
  li t0, STROBEBRIGHT
  sw t0, LT_BRIGHTTIME(s1)
  lh a1, SEC_LIGHTLEVEL(s0)
  sw a1, LT_MAXLIGHT(s1)
  mv a0, s0
  call P_FindMinSurroundingLight
  lw t0, LT_MAXLIGHT(s1)
  bne a0, t0, 1f
  li a0, 0
1: sw a0, LT_MINLIGHT(s1)
  sh zero, SEC_SPECIAL(s0)
  li t0, 1
  bnez s3, 2f
  call P_Random
  andi t0, a0, 7
  addiw t0, t0, 1
2: sw t0, LT_COUNT(s1)
  FLEAVE 4

# EV_StartLightStrobing(line): slow strobe in tagged sectors without an attached mover
.globl EV_StartLightStrobing
EV_StartLightStrobing:
  FENTER 2
  mv s0, a0
  li s1, -1
1: mv a0, s0
  mv a1, s1
  call P_FindSectorFromLineTag
  bltz a0, 9f
  mv s1, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s1, 7
  add a0, t0, t1
  ld t0, SEC_SPECIALDATA(a0)
  bnez t0, 1b
  li a1, 35
  li a2, 0
  call P_SpawnStrobeFlash
  j 1b
9: li a0, 0
  FLEAVE 2

# EV_TurnTagLightsOff(line): each tagged sector gets its darkest light
.globl EV_TurnTagLightsOff
EV_TurnTagLightsOff:
  FENTER 3
  mv s0, a0
  li s1, -1
1: mv a0, s0
  mv a1, s1
  call P_FindSectorFromLineTag
  bltz a0, 9f
  mv s1, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s1, 7
  add a0, t0, t1
  lh a1, SEC_LIGHTLEVEL(a0)
  mv s2, a0
  call P_FindMinSurroundingLight
  sh a0, SEC_LIGHTLEVEL(s2)
  j 1b
9: li a0, 0
  FLEAVE 3

# EV_LightTurnOn(line, bright): 0 = like the brightest neighbor (sticky)
.globl EV_LightTurnOn
EV_LightTurnOn:
  FENTER 3
  mv s0, a0
  mv s2, a1
  li s1, -1
1: mv a0, s0
  mv a1, s1
  call P_FindSectorFromLineTag
  bltz a0, 9f
  mv s1, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s1, 7
  add a0, t0, t1
  bnez s2, 5f
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
2: blez t3, 5f
  ld t5, 0(t4)
  lh t0, LN_FLAGS(t5)
  andi t0, t0, ML_TWOSIDED
  beqz t0, 3f
  ld t6, LN_FRONTSECTOR(t5)
  bne t6, a0, 4f
  ld t6, LN_BACKSECTOR(t5)
4: beqz t6, 3f
  lh t0, SEC_LIGHTLEVEL(t6)
  ble t0, s2, 3f
  mv s2, t0
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 2b
5: sh s2, SEC_LIGHTLEVEL(a0)
  j 1b
9: li a0, 0
  FLEAVE 3

# T_Glow(g)
.globl T_Glow
T_Glow:
  ld t0, LT_SECTOR(a0)
  lh t1, SEC_LIGHTLEVEL(t0)
  lw t2, LT_DIRECTION(a0)
  li t3, -1
  beq t2, t3, 1f
  li t3, 1
  beq t2, t3, 2f
  ret
1: addiw t1, t1, -GLOWSPEED
  sh t1, SEC_LIGHTLEVEL(t0)
  lh t1, SEC_LIGHTLEVEL(t0)
  lw t4, LT_MINLIGHT(a0)
  bgt t1, t4, 9f
  addiw t1, t1, GLOWSPEED
  sh t1, SEC_LIGHTLEVEL(t0)
  li t3, 1
  sw t3, LT_DIRECTION(a0)
  ret
2: addiw t1, t1, GLOWSPEED
  sh t1, SEC_LIGHTLEVEL(t0)
  lh t1, SEC_LIGHTLEVEL(t0)
  lw t4, LT_MAXLIGHT(a0)
  blt t1, t4, 9f
  addiw t1, t1, -GLOWSPEED
  sh t1, SEC_LIGHTLEVEL(t0)
  li t3, -1
  sw t3, LT_DIRECTION(a0)
9: ret

# P_SpawnGlowingLight(sector)
.globl P_SpawnGlowingLight
P_SpawnGlowingLight:
  FENTER 2
  mv s0, a0
  la a1, T_Glow
  call p3_newlight
  mv s1, a0
  lh a1, SEC_LIGHTLEVEL(s0)
  sw a1, LT_MAXLIGHT(s1)
  mv a0, s0
  call P_FindMinSurroundingLight
  sw a0, LT_MINLIGHT(s1)
  li t0, -1
  sw t0, LT_DIRECTION(s1)
  sh zero, SEC_SPECIAL(s0)
  FLEAVE 2
