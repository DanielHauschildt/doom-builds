# p_plats.s - P3: lifts (spec 08 §8)
.include "defs.inc"

.equ PLATSPEED, FRACUNIT
.equ PLATWAIT, 3
.equ MAXPLATS, 30
# status
.equ PS_UP, 0
.equ PS_DOWN, 1
.equ PS_WAITING, 2
.equ PS_INSTASIS, 3

.section .bss
.balign 8
.globl activeplats
activeplats: .space 8*MAXPLATS

.section .text

# T_PlatRaise(plat)
.globl T_PlatRaise
T_PlatRaise:
  FENTER 3
  mv s0, a0
  ld s1, PT_SECTOR(s0)
  lw t0, PT_STATUS(s0)
  li t1, PS_UP
  beq t0, t1, 10f
  li t1, PS_DOWN
  beq t0, t1, 20f
  li t1, PS_WAITING
  beq t0, t1, 30f
  j 99f
10: # up
  mv a0, s1
  lw a1, PT_SPEED(s0)
  lw a2, PT_HIGH(s0)
  lw a3, PT_CRUSH(s0)
  li a4, 0
  li a5, 1
  call T_MovePlane
  mv s2, a0
  lw t0, PT_TYPE(s0)
  addiw t0, t0, -2
  li t1, 2
  bgeu t0, t1, 11f          # only types 2 and 3
  la t0, leveltime
  lw t0, 0(t0)
  andi t0, t0, 7
  bnez t0, 11f
  addi a0, s1, SEC_SOUNDORG
  li a1, SFX_STNMOV
  call S_StartSound
11: li t0, 1
  bne s2, t0, 12f
  lw t1, PT_CRUSH(s0)
  bnez t1, 12f
  lw t0, PT_WAIT(s0)
  sw t0, PT_COUNT(s0)
  li t0, PS_DOWN
  sw t0, PT_STATUS(s0)
  li a1, SFX_PSTART
  j 98f
12: li t0, 2
  bne s2, t0, 99f
  lw t0, PT_WAIT(s0)
  sw t0, PT_COUNT(s0)
  li t0, PS_WAITING
  sw t0, PT_STATUS(s0)
  addi a0, s1, SEC_SOUNDORG
  li a1, SFX_PSTOP
  call S_StartSound
  lw t0, PT_TYPE(s0)
  beqz t0, 99f              # up and down forever: stays
  mv a0, s0
  call P_RemoveActivePlat
  j 99f
20: # down
  mv a0, s1
  lw a1, PT_SPEED(s0)
  lw a2, PT_LOW(s0)
  li a3, 0
  li a4, 0
  li a5, -1
  call T_MovePlane
  li t0, 2
  bne a0, t0, 99f
  lw t0, PT_WAIT(s0)
  sw t0, PT_COUNT(s0)
  li t0, PS_WAITING
  sw t0, PT_STATUS(s0)
  li a1, SFX_PSTOP
  j 98f
30: # waiting
  lw t0, PT_COUNT(s0)
  addiw t0, t0, -1
  sw t0, PT_COUNT(s0)
  bnez t0, 99f
  lw t0, SEC_FLOORHEIGHT(s1)
  lw t1, PT_LOW(s0)
  li t2, PS_UP
  beq t0, t1, 31f
  li t2, PS_DOWN
31: sw t2, PT_STATUS(s0)
  li a1, SFX_PSTART
98: addi a0, s1, SEC_SOUNDORG
  call S_StartSound
99: FLEAVE 3

# EV_DoPlat(line, type, amount) -> started
.globl EV_DoPlat
EV_DoPlat:
  FENTER 8
  mv s0, a0
  mv s1, a1
  mv s6, a2
  bnez s1, 1f
  lh a0, LN_TAG(s0)
  call P_ActivateInStasis
1: li s2, -1
  li s3, 0
2: mv a0, s0
  mv a1, s2
  call P_FindSectorFromLineTag
  bltz a0, 99f
  mv s2, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s2, 7
  add s4, t0, t1
  ld t0, SEC_SPECIALDATA(s4)
  bnez t0, 2b
  li s3, 1
  li a0, SIZEOF_PLAT
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sw s1, PT_TYPE(s5)
  sd s4, PT_SECTOR(s5)
  sd s5, SEC_SPECIALDATA(s4)
  la t0, T_PlatRaise
  sd t0, TH_FUNC(s5)
  sw zero, PT_CRUSH(s5)
  lh t0, LN_TAG(s0)
  sw t0, PT_TAG(s5)
  beqz s1, 10f
  li t0, 1
  beq s1, t0, 11f
  li t0, 2
  beq s1, t0, 12f
  li t0, 3
  beq s1, t0, 13f
  li t0, 4
  beq s1, t0, 14f
  j 20f
13: # raise to next floor and change
  li t0, PLATSPEED/2
  sw t0, PT_SPEED(s5)
  ld t0, LN_FRONTSECTOR(s0)
  lw t0, SEC_FLOORPIC(t0)
  sw t0, SEC_FLOORPIC(s4)
  mv a0, s4
  lw a1, SEC_FLOORHEIGHT(s4)
  call P_FindNextHighestFloor
  sw a0, PT_HIGH(s5)
  sw zero, PT_WAIT(s5)
  li t0, PS_UP
  sw t0, PT_STATUS(s5)
  sh zero, SEC_SPECIAL(s4)
  li a1, SFX_STNMOV
  j 19f
12: # raise by amount and change
  li t0, PLATSPEED/2
  sw t0, PT_SPEED(s5)
  ld t0, LN_FRONTSECTOR(s0)
  lw t0, SEC_FLOORPIC(t0)
  sw t0, SEC_FLOORPIC(s4)
  lw t0, SEC_FLOORHEIGHT(s4)
  slliw t1, s6, 16
  addw t0, t0, t1
  sw t0, PT_HIGH(s5)
  sw zero, PT_WAIT(s5)
  li t0, PS_UP
  sw t0, PT_STATUS(s5)
  li a1, SFX_STNMOV
  j 19f
14: # fast down, wait, up
  li t0, PLATSPEED*8
  j 15f
11: # down, wait, up
  li t0, PLATSPEED*4
15: sw t0, PT_SPEED(s5)
  mv a0, s4
  call P_FindLowestFloorSurrounding
  lw t1, SEC_FLOORHEIGHT(s4)
  ble a0, t1, 16f
  mv a0, t1
16: sw a0, PT_LOW(s5)
  sw t1, PT_HIGH(s5)
  li t0, 35*PLATWAIT
  sw t0, PT_WAIT(s5)
  li t0, PS_DOWN
  sw t0, PT_STATUS(s5)
  li a1, SFX_PSTART
  j 19f
10: # up and down forever
  li t0, PLATSPEED
  sw t0, PT_SPEED(s5)
  mv a0, s4
  call P_FindLowestFloorSurrounding
  lw t1, SEC_FLOORHEIGHT(s4)
  ble a0, t1, 17f
  mv a0, t1
17: sw a0, PT_LOW(s5)
  mv a0, s4
  call P_FindHighestFloorSurrounding
  lw t1, SEC_FLOORHEIGHT(s4)
  bge a0, t1, 18f
  mv a0, t1
18: sw a0, PT_HIGH(s5)
  li t0, 35*PLATWAIT
  sw t0, PT_WAIT(s5)
  call P_Random
  andi a0, a0, 1
  sw a0, PT_STATUS(s5)
  li a1, SFX_PSTART
19: addi a0, s4, SEC_SOUNDORG
  call S_StartSound
20: mv a0, s5
  call P_AddActivePlat
  j 2b
99: mv a0, s3
  FLEAVE 8

# P_ActivateInStasis(tag): resume paused lifts with this tag
.globl P_ActivateInStasis
P_ActivateInStasis:
  la t0, activeplats
  li t1, MAXPLATS
  la t5, T_PlatRaise
1: ld t2, 0(t0)
  beqz t2, 2f
  lw t3, PT_TAG(t2)
  bne t3, a0, 2f
  lw t3, PT_STATUS(t2)
  li t4, PS_INSTASIS
  bne t3, t4, 2f
  lw t3, PT_OLDSTATUS(t2)
  sw t3, PT_STATUS(t2)
  sd t5, TH_FUNC(t2)
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  ret

# EV_StopPlat(line): pause lifts with the line's tag
.globl EV_StopPlat
EV_StopPlat:
  lh a1, LN_TAG(a0)
  la t0, activeplats
  li t1, MAXPLATS
1: ld t2, 0(t0)
  beqz t2, 2f
  lw t3, PT_STATUS(t2)
  li t4, PS_INSTASIS
  beq t3, t4, 2f
  lw t4, PT_TAG(t2)
  bne t4, a1, 2f
  sw t3, PT_OLDSTATUS(t2)
  li t4, PS_INSTASIS
  sw t4, PT_STATUS(t2)
  sd zero, TH_FUNC(t2)
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  li a0, 0
  ret

# P_AddActivePlat(plat): fatal error if the list is full
.globl P_AddActivePlat
P_AddActivePlat:
  la t0, activeplats
  li t1, MAXPLATS
1: ld t2, 0(t0)
  bnez t2, 2f
  sd a0, 0(t0)
  ret
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  FATAL "P_AddActivePlat: no more plats!"

# P_RemoveActivePlat(plat)
.globl P_RemoveActivePlat
P_RemoveActivePlat:
  la t0, activeplats
  li t1, MAXPLATS
1: ld t2, 0(t0)
  beq t2, a0, 2f
  addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  FATAL "P_RemoveActivePlat: can't find plat!"
2: sd zero, 0(t0)
  ld t1, PT_SECTOR(a0)
  sd zero, SEC_SPECIALDATA(t1)
  tail P_RemoveThinker
