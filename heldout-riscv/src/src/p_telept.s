# p_telept.s - P3: teleport (spec 08 §9)
.include "defs.inc"

.section .text

# EV_Teleport(line, side, thing) -> 1 if teleported
.globl EV_Teleport
EV_Teleport:
  FENTER 11
  mv s0, a0
  mv s2, a2
  lw t0, MO_FLAGS(s2)
  li t1, MF_MISSILE
  and t0, t0, t1
  bnez t0, 90f
  bnez a1, 90f              # only from the front
  lh s3, LN_TAG(s0)
  li s4, 0
  la t0, sectors
  ld s5, 0(t0)
  la t0, numsectors
  lw s6, 0(t0)
1: bge s4, s6, 90f
  lh t0, SEC_TAG(s5)
  bne t0, s3, 5f
  la t3, thinkercap
  ld s7, TH_NEXT(t3)
  la t4, P_MobjThinker
2: beq s7, t3, 5f
  ld t0, TH_FUNC(s7)
  bne t0, t4, 3f
  lw t0, MO_TYPE(s7)
  li t1, MT_TELEPORTMAN
  bne t0, t1, 3f
  ld t0, MO_SUBSECTOR(s7)
  ld t0, SS_SECTOR(t0)
  beq t0, s5, 10f
3: ld s7, TH_NEXT(s7)
  j 2b
5: addi s5, s5, SIZEOF_SECTOR
  addiw s4, s4, 1
  j 1b
10: # destination found
  lw s8, MO_X(s2)
  lw s9, MO_Y(s2)
  lw s10, MO_Z(s2)
  mv a0, s2
  lw a1, MO_X(s7)
  lw a2, MO_Y(s7)
  call P_TeleportMove
  beqz a0, 90f
  lw t0, MO_FLOORZ(s2)
  sw t0, MO_Z(s2)
  ld t1, MO_PLAYER(s2)
  beqz t1, 11f
  lw t2, PL_VIEWHEIGHT(t1)
  addw t2, t2, t0
  sw t2, PL_VIEWZ(t1)
11: mv a0, s8
  mv a1, s9
  mv a2, s10
  li a3, MT_TFOG
  call P_SpawnMobj
  li a1, SFX_TELEPT
  call S_StartSound
  lw t0, MO_ANGLE(s7)
  srliw t0, t0, ANGLETOFINESHIFT
  slli t0, t0, 2
  la t1, finecosine
  add t1, t1, t0
  lw t1, 0(t1)
  la t2, finesine
  add t2, t2, t0
  lw t2, 0(t2)
  li t3, 20
  mulw t1, t1, t3
  mulw t2, t2, t3
  lw a0, MO_X(s7)
  addw a0, a0, t1
  lw a1, MO_Y(s7)
  addw a1, a1, t2
  lw a2, MO_Z(s2)
  li a3, MT_TFOG
  call P_SpawnMobj
  li a1, SFX_TELEPT
  call S_StartSound
  ld t0, MO_PLAYER(s2)
  beqz t0, 12f
  li t0, 18
  sw t0, MO_REACTIONTIME(s2)
12: lw t0, MO_ANGLE(s7)
  sw t0, MO_ANGLE(s2)
  sw zero, MO_MOMX(s2)
  sw zero, MO_MOMY(s2)
  sw zero, MO_MOMZ(s2)
  li a0, 1
  FLEAVE 11
90: li a0, 0
  FLEAVE 11
