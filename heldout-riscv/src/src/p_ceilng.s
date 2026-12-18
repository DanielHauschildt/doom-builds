# p_ceilng.s - P3: ceilings and crushers (spec 08 §7)
.include "defs.inc"

.equ CEILSPEED, FRACUNIT
.equ MAXCEILINGS, 30

.section .bss
.balign 8
.globl activeceilings
activeceilings: .space 8*MAXCEILINGS

.section .text

# T_MoveCeiling(ceiling)
.globl T_MoveCeiling
T_MoveCeiling:
  FENTER 4
  mv s0, a0
  ld s1, CE_SECTOR(s0)
  lw s3, CE_TYPE(s0)
  lw t0, CE_DIRECTION(s0)
  li t1, 1
  beq t0, t1, 10f
  li t1, -1
  beq t0, t1, 20f
  j 99f
10: # up
  mv a0, s1
  lw a1, CE_SPEED(s0)
  lw a2, CE_TOPHEIGHT(s0)
  li a3, 0
  li a4, 1
  li a5, 1
  call T_MovePlane
  mv s2, a0
  call p3_ceilsound
  li t0, 2
  bne s2, t0, 99f
  li t0, 1
  beq s3, t0, 11f
  li t0, 5
  beq s3, t0, 12f
  li t0, 3
  beq s3, t0, 13f
  li t0, 4
  beq s3, t0, 13f
  j 99f
11: mv a0, s0
  call P_RemoveActiveCeiling
  j 99f
12: addi a0, s1, SEC_SOUNDORG
  li a1, SFX_PSTOP
  call S_StartSound
13: li t0, -1
  sw t0, CE_DIRECTION(s0)
  j 99f
20: # down
  mv a0, s1
  lw a1, CE_SPEED(s0)
  lw a2, CE_BOTTOMHEIGHT(s0)
  lw a3, CE_CRUSH(s0)
  li a4, 1
  li a5, -1
  call T_MovePlane
  mv s2, a0
  call p3_ceilsound
  li t0, 2
  beq s2, t0, 21f
  li t0, 1
  bne s2, t0, 99f
  # blocked
  li t0, 5
  beq s3, t0, 29f
  li t0, 3
  beq s3, t0, 29f
  li t0, 2
  bne s3, t0, 99f
29: li t0, CEILSPEED/8
  sw t0, CE_SPEED(s0)
  j 99f
21: li t0, 5
  beq s3, t0, 22f
  li t0, 3
  beq s3, t0, 23f
  li t0, 4
  beq s3, t0, 24f
  li t0, 2
  beq s3, t0, 11b
  beqz s3, 11b
  j 99f
22: addi a0, s1, SEC_SOUNDORG
  li a1, SFX_PSTOP
  call S_StartSound
23: li t0, CEILSPEED
  sw t0, CE_SPEED(s0)
24: li t0, 1
  sw t0, CE_DIRECTION(s0)
99: FLEAVE 4

# p3_ceilsound: every 8th tic `stnmov`, except silent crushers (uses s1 = sector, s3 = type of caller)
p3_ceilsound:
  la t0, leveltime
  lw t0, 0(t0)
  andi t0, t0, 7
  bnez t0, 1f
  li t0, 5
  beq s3, t0, 1f
  addi a0, s1, SEC_SOUNDORG
  li a1, SFX_STNMOV
  tail S_StartSound
1: ret

# EV_DoCeiling(line, type) -> started
.globl EV_DoCeiling
EV_DoCeiling:
  FENTER 6
  mv s0, a0
  mv s1, a1
  li t0, 3
  blt s1, t0, 1f
  li t0, 5
  bgt s1, t0, 1f
  mv a0, s0
  call P_ActivateInStasisCeiling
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
  li a0, SIZEOF_CEILING
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sd s5, SEC_SPECIALDATA(s4)
  la t0, T_MoveCeiling
  sd t0, TH_FUNC(s5)
  sd s4, CE_SECTOR(s5)
  sw zero, CE_CRUSH(s5)
  li t0, CEILSPEED
  sw t0, CE_SPEED(s5)
  li t0, -1
  sw t0, CE_DIRECTION(s5)
  lw t1, SEC_FLOORHEIGHT(s4)
  li t2, 8*FRACUNIT
  addw t2, t1, t2           # floor + 8
  lw t3, SEC_CEILINGHEIGHT(s4)
  beqz s1, 10f
  li t0, 1
  beq s1, t0, 11f
  li t0, 2
  beq s1, t0, 12f
  li t0, 3
  beq s1, t0, 13f
  li t0, 4
  beq s1, t0, 14f
  li t0, 5
  beq s1, t0, 13f
  j 20f
10: sw t1, CE_BOTTOMHEIGHT(s5)
  j 20f
12: sw t2, CE_BOTTOMHEIGHT(s5)
  j 20f
14: li t0, CEILSPEED*2
  sw t0, CE_SPEED(s5)
13: li t0, 1
  sw t0, CE_CRUSH(s5)
  sw t3, CE_TOPHEIGHT(s5)
  sw t2, CE_BOTTOMHEIGHT(s5)
  j 20f
11: li t0, 1
  sw t0, CE_DIRECTION(s5)
  mv a0, s4
  call P_FindHighestCeilingSurrounding
  sw a0, CE_TOPHEIGHT(s5)
20: lh t0, SEC_TAG(s4)
  sw t0, CE_TAG(s5)
  sw s1, CE_TYPE(s5)
  mv a0, s5
  call P_AddActiveCeiling
  j 2b
99: mv a0, s3
  FLEAVE 6

# P_AddActiveCeiling(ceiling): first free place; nothing if the list is full
.globl P_AddActiveCeiling
P_AddActiveCeiling:
  la t0, activeceilings
  li t1, MAXCEILINGS
1: ld t2, 0(t0)
  bnez t2, 2f
  sd a0, 0(t0)
  ret
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  ret

# P_RemoveActiveCeiling(ceiling): only a listed ceiling ends
.globl P_RemoveActiveCeiling
P_RemoveActiveCeiling:
  la t0, activeceilings
  li t1, MAXCEILINGS
1: ld t2, 0(t0)
  beq t2, a0, 2f
  addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  ret
2: sd zero, 0(t0)
  ld t1, CE_SECTOR(a0)
  sd zero, SEC_SPECIALDATA(t1)
  tail P_RemoveThinker

# P_ActivateInStasisCeiling(line): resume paused ceilings with the line's tag
.globl P_ActivateInStasisCeiling
P_ActivateInStasisCeiling:
  lh a1, LN_TAG(a0)
  la t0, activeceilings
  li t1, MAXCEILINGS
  la t5, T_MoveCeiling
1: ld t2, 0(t0)
  beqz t2, 2f
  lw t3, CE_TAG(t2)
  bne t3, a1, 2f
  lw t3, CE_DIRECTION(t2)
  bnez t3, 2f
  lw t3, CE_OLDDIRECTION(t2)
  sw t3, CE_DIRECTION(t2)
  sd t5, TH_FUNC(t2)
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  ret

# EV_CeilingCrushStop(line) -> 1 if any ceiling was paused
.globl EV_CeilingCrushStop
EV_CeilingCrushStop:
  lh a1, LN_TAG(a0)
  li a0, 0
  la t0, activeceilings
  li t1, MAXCEILINGS
1: ld t2, 0(t0)
  beqz t2, 2f
  lw t3, CE_TAG(t2)
  bne t3, a1, 2f
  lw t3, CE_DIRECTION(t2)
  beqz t3, 2f
  sw t3, CE_OLDDIRECTION(t2)
  sd zero, TH_FUNC(t2)
  sw zero, CE_DIRECTION(t2)
  li a0, 1
2: addi t0, t0, 8
  addiw t1, t1, -1
  bnez t1, 1b
  ret
