# p_enemy.s - monster behaviour (P2): noise alert, looking, chasing,
# walking, all monster attack actions, boss deaths, Icon of Sin.
.include "defs.inc"

.equ DI_NODIR, 8
.equ SK_EASY, 1
.equ SK_NIGHTMARE, 4
.equ FATSPREAD, 0x08000000
.equ TRACEANGLE, 0x0C000000
.equ SKULLSPEED, 20*FRACUNIT

# rd = table[ang >> 19]  (uses t6 as scratch)
.macro FINE rd, ang, table
  srliw \rd, \ang, 19
  slli \rd, \rd, 2
  la t6, \table
  add \rd, \rd, t6
  lw \rd, 0(\rd)
.endm

# ---------------------------------------------------------------- data
.section .rodata
.balign 4
pe_xspeed: .word FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000
pe_yspeed: .word 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000
pe_opposite: .word 4, 5, 6, 7, 0, 1, 2, 3, 8
pe_diags: .word 3, 1, 5, 7
pe_flythresh: .word 50, 90, 120, 130, 160, 162, 172, 192, 222, 246, 256
pe_flytype: .word MT_TROOP, MT_SERGEANT, MT_SHADOWS, MT_PAIN, MT_HEAD, MT_VILE, MT_UNDEAD, MT_BABY, MT_FATSO, MT_KNIGHT, MT_BRUISER

.section .data
.balign 4
pe_easy: .word 0                # cube spitter switch, never reset

.section .bss
.balign 8
pe_soundtarget: .zero 8
pe_corpsehit: .zero 8
pe_viletryx: .zero 4
pe_viletryy: .zero 4
.globl p2_nullmobj
p2_nullmobj: .zero SIZEOF_MOBJ  # stands for a missing target: x=y=z=0, height 0, no flags
pe_junkline: .zero SIZEOF_LINE  # fake line for boss specials
.globl braintargets
braintargets: .zero 32*8
.globl numbraintargets
numbraintargets: .zero 4
.globl braintargeton
braintargeton: .zero 4

.section .text

# ---------------------------------------------------------------- noise
# pe_recsound(sector, soundblocks)
pe_recsound:
  FENTER 5
  mv s0, a0
  mv s1, a1
  lw t0, validcount
  lw t1, SEC_VALIDCOUNT(s0)
  addiw t2, s1, 1
  bne t1, t0, 1f
  lw t3, SEC_SOUNDTRAVERSED(s0)
  ble t3, t2, 9f
1:
  sw t0, SEC_VALIDCOUNT(s0)
  sw t2, SEC_SOUNDTRAVERSED(s0)
  ld t3, pe_soundtarget
  sd t3, SEC_SOUNDTARGET(s0)
  li s2, 0
2:
  lw t0, SEC_LINECOUNT(s0)
  bge s2, t0, 9f
  ld t1, SEC_LINES(s0)
  slli t2, s2, 3
  add t1, t1, t2
  ld s3, 0(t1)
  addi s2, s2, 1
  lhu t0, LN_FLAGS(s3)
  andi t0, t0, ML_TWOSIDED
  beqz t0, 2b
  mv a0, s3
  call P_LineOpening
  lw t0, openrange
  blez t0, 2b
  ld t0, LN_FRONTSECTOR(s3)
  ld s4, LN_BACKSECTOR(s3)
  bne t0, s0, 3f
  j 4f
3:
  mv s4, t0
4:
  beqz s4, 2b
  lhu t0, LN_FLAGS(s3)
  andi t0, t0, ML_SOUNDBLOCK
  beqz t0, 5f
  bnez s1, 2b
  mv a0, s4
  li a1, 1
  call pe_recsound
  j 2b
5:
  mv a0, s4
  mv a1, s1
  call pe_recsound
  j 2b
9:
  FLEAVE 5

# P_NoiseAlert(target, emitter)
.globl P_NoiseAlert
P_NoiseAlert:
  la t0, pe_soundtarget
  sd a0, 0(t0)
  la t0, validcount
  lw t1, 0(t0)
  addiw t1, t1, 1
  sw t1, 0(t0)
  ld t0, MO_SUBSECTOR(a1)
  ld a0, SS_SECTOR(t0)
  li a1, 0
  tail pe_recsound

# ---------------------------------------------------------------- ranges
.globl P_CheckMeleeRange
P_CheckMeleeRange:
  FENTER 2
  mv s0, a0
  ld s1, MO_TARGET(s0)
  beqz s1, 8f
  lw a0, MO_X(s1)
  lw t0, MO_X(s0)
  subw a0, a0, t0
  lw a1, MO_Y(s1)
  lw t0, MO_Y(s0)
  subw a1, a1, t0
  call P_AproxDistance
  ld t0, MO_INFO(s1)
  lw t0, MI_RADIUS(t0)
  li t1, 44*FRACUNIT
  addw t0, t0, t1
  bge a0, t0, 8f
  mv a0, s0
  mv a1, s1
  call P_CheckSight
  FLEAVE 2
8:
  li a0, 0
  FLEAVE 2

.globl P_CheckMissileRange
P_CheckMissileRange:
  FENTER 2
  mv s0, a0
  ld a1, MO_TARGET(s0)
  call P_CheckSight
  beqz a0, 8f
  lw t0, MO_FLAGS(s0)
  andi t1, t0, MF_JUST_HURT
  beqz t1, 1f
  andi t0, t0, ~MF_JUST_HURT
  sw t0, MO_FLAGS(s0)
  li a0, 1
  FLEAVE 2
1:
  lw t0, MO_REACTIONTIME(s0)
  bnez t0, 8f
  ld t1, MO_TARGET(s0)
  lw a0, MO_X(s0)
  lw t0, MO_X(t1)
  subw a0, a0, t0
  lw a1, MO_Y(s0)
  lw t0, MO_Y(t1)
  subw a1, a1, t0
  call P_AproxDistance
  li t0, 64*FRACUNIT
  subw a0, a0, t0
  ld t1, MO_INFO(s0)
  lw t2, MI_MELEESTATE(t1)
  bnez t2, 2f
  li t0, 128*FRACUNIT
  subw a0, a0, t0
2:
  sraiw s1, a0, 16
  lw t0, MO_TYPE(s0)
  li t1, MT_VILE
  bne t0, t1, 3f
  li t2, 14*64
  bgt s1, t2, 8f
3:
  li t1, MT_UNDEAD
  bne t0, t1, 4f
  li t2, 196
  blt s1, t2, 8f
  sraiw s1, s1, 1
4:
  li t1, MT_CYBORG
  beq t0, t1, 5f
  li t1, MT_SPIDER
  beq t0, t1, 5f
  li t1, MT_SKULL
  bne t0, t1, 6f
5:
  sraiw s1, s1, 1
6:
  li t2, 200
  ble s1, t2, 7f
  mv s1, t2
7:
  li t1, MT_CYBORG
  bne t0, t1, 71f
  li t2, 160
  ble s1, t2, 71f
  mv s1, t2
71:
  call P_Random
  blt a0, s1, 8f
  li a0, 1
  FLEAVE 2
8:
  li a0, 0
  FLEAVE 2

# ---------------------------------------------------------------- walking
.globl P_Move
P_Move:
  FENTER 3
  mv s0, a0
  lw t0, MO_MOVEDIR(s0)
  li t1, DI_NODIR
  beq t0, t1, 8f
  bltu t0, t1, 1f
  FATAL "Weird actor->movedir!"
1:
  slli t0, t0, 2
  la t1, pe_xspeed
  add t1, t1, t0
  lw t2, 0(t1)
  la t1, pe_yspeed
  add t1, t1, t0
  lw t3, 0(t1)
  ld t4, MO_INFO(s0)
  lw t4, MI_SPEED(t4)
  mulw t2, t2, t4
  mulw t3, t3, t4
  lw a1, MO_X(s0)
  addw a1, a1, t2
  lw a2, MO_Y(s0)
  addw a2, a2, t3
  mv a0, s0
  call P_TryMove
  beqz a0, 3f
  lw t0, MO_FLAGS(s0)
  li t1, ~MF_ADJUSTING_HEIGHT
  and t0, t0, t1
  sw t0, MO_FLAGS(s0)
  li t1, MF_FLOATS
  and t1, t0, t1
  bnez t1, 2f
  lw t2, MO_FLOORZ(s0)
  sw t2, MO_Z(s0)
2:
  li a0, 1
  FLEAVE 3
3:
  lw t0, MO_FLAGS(s0)
  li t1, MF_FLOATS
  and t1, t0, t1
  beqz t1, 5f
  lw t1, floatok
  beqz t1, 5f
  lw t2, MO_Z(s0)
  lw t3, tmfloorz
  li t4, 4*FRACUNIT
  bge t2, t3, 4f
  addw t2, t2, t4
  j 41f
4:
  subw t2, t2, t4
41:
  sw t2, MO_Z(s0)
  li t1, MF_ADJUSTING_HEIGHT
  or t0, t0, t1
  sw t0, MO_FLAGS(s0)
  li a0, 1
  FLEAVE 3
5:
  lw t0, numspechit
  blez t0, 8f
  li t1, DI_NODIR
  sw t1, MO_MOVEDIR(s0)
  li s1, 0
6:
  la t1, numspechit
  lw t0, 0(t1)
  addiw t0, t0, -1
  sw t0, 0(t1)
  bltz t0, 7f
  la t1, spechit
  slli t2, t0, 3
  add t1, t1, t2
  ld a1, 0(t1)
  mv a0, s0
  li a2, 0
  call P_UseSpecialLine
  beqz a0, 6b
  li s1, 1
  j 6b
7:
  mv a0, s1
  FLEAVE 3
8:
  li a0, 0
  FLEAVE 3

.globl P_TryWalk
P_TryWalk:
  FENTER 1
  mv s0, a0
  call P_Move
  beqz a0, 1f
  call P_Random
  andi a0, a0, 15
  sw a0, MO_MOVECOUNT(s0)
  li a0, 1
1:
  FLEAVE 1

# pe_trydir: s0 = actor; a0 = dir.  Sets movedir, tries. -> a0
pe_trydir:
  sw a0, MO_MOVEDIR(s0)
  mv a0, s0
  tail P_TryWalk

.globl P_NewChaseDir
P_NewChaseDir:
  FENTER 8
  mv s0, a0
  ld t0, MO_TARGET(s0)
  bnez t0, 1f
  FATAL "P_NewChaseDir: called with no target"
1:
  lw s1, MO_MOVEDIR(s0)
  la t1, pe_opposite
  slli t2, s1, 2
  add t1, t1, t2
  lw s2, 0(t1)
  lw s5, MO_X(t0)
  lw t3, MO_X(s0)
  subw s5, s5, t3
  lw s6, MO_Y(t0)
  lw t3, MO_Y(s0)
  subw s6, s6, t3
  li t1, 10*FRACUNIT
  li t2, -10*FRACUNIT
  li s3, DI_NODIR
  ble s5, t1, 2f
  li s3, 0
  j 3f
2:
  bge s5, t2, 3f
  li s3, 4
3:
  li s4, DI_NODIR
  bge s6, t2, 4f
  li s4, 6
  j 5f
4:
  ble s6, t1, 5f
  li s4, 2
5:
  li t0, DI_NODIR
  beq s3, t0, 6f
  beq s4, t0, 6f
  slti t1, s6, 0
  slli t1, t1, 1
  slt t2, zero, s5
  add t1, t1, t2
  slli t1, t1, 2
  la t3, pe_diags
  add t3, t3, t1
  lw t3, 0(t3)
  sw t3, MO_MOVEDIR(s0)
  beq t3, s2, 6f
  mv a0, s0
  call P_TryWalk
  bnez a0, 99f
6:
  call P_Random
  li t0, 200
  bgt a0, t0, 7f
  sraiw t3, s6, 31
  xor t1, s6, t3
  subw t1, t1, t3
  sraiw t3, s5, 31
  xor t2, s5, t3
  subw t2, t2, t3
  ble t1, t2, 8f
7:
  mv t0, s3
  mv s3, s4
  mv s4, t0
8:
  bne s3, s2, 81f
  li s3, DI_NODIR
81:
  bne s4, s2, 82f
  li s4, DI_NODIR
82:
  li t0, DI_NODIR
  beq s3, t0, 83f
  mv a0, s3
  call pe_trydir
  bnez a0, 99f
83:
  li t0, DI_NODIR
  beq s4, t0, 84f
  mv a0, s4
  call pe_trydir
  bnez a0, 99f
84:
  li t0, DI_NODIR
  beq s1, t0, 85f
  mv a0, s1
  call pe_trydir
  bnez a0, 99f
85:
  call P_Random
  andi a0, a0, 1
  beqz a0, 87f
  li s7, 0
86:
  li t0, 8
  bge s7, t0, 89f
  beq s7, s2, 861f
  mv a0, s7
  call pe_trydir
  bnez a0, 99f
861:
  addi s7, s7, 1
  j 86b
87:
  li s7, 7
88:
  bltz s7, 89f
  beq s7, s2, 881f
  mv a0, s7
  call pe_trydir
  bnez a0, 99f
881:
  addi s7, s7, -1
  j 88b
89:
  li t0, DI_NODIR
  beq s2, t0, 90f
  mv a0, s2
  call pe_trydir
  bnez a0, 99f
90:
  li t0, DI_NODIR
  sw t0, MO_MOVEDIR(s0)
99:
  FLEAVE 8

# P_LookForPlayers(actor, allaround) -> bool
.globl P_LookForPlayers
P_LookForPlayers:
  FENTER 5
  mv s0, a0
  mv s1, a1
  li s2, 0
  lw t0, MO_LASTLOOK(s0)
  addiw t0, t0, -1
  andi s3, t0, 3
  j 2f
1:
  lw t0, MO_LASTLOOK(s0)
  addiw t0, t0, 1
  andi t0, t0, 3
  sw t0, MO_LASTLOOK(s0)
2:
  lw t0, MO_LASTLOOK(s0)
  la t1, playeringame
  slli t2, t0, 2
  add t1, t1, t2
  lw t1, 0(t1)
  beqz t1, 1b
  mv t3, s2
  addi s2, s2, 1
  li t4, 2
  beq t3, t4, 8f
  beq t0, s3, 8f
  la s4, players
  li t1, SIZEOF_PLAYER
  mul t1, t0, t1
  add s4, s4, t1
  lw t1, PL_HEALTH(s4)
  blez t1, 1b
  mv a0, s0
  ld a1, PL_MO(s4)
  call P_CheckSight
  beqz a0, 1b
  bnez s1, 7f
  lw a0, MO_X(s0)
  lw a1, MO_Y(s0)
  ld t0, PL_MO(s4)
  lw a2, MO_X(t0)
  lw a3, MO_Y(t0)
  call R_PointToAngle2
  lw t0, MO_ANGLE(s0)
  subw a0, a0, t0
  li t1, ANG90
  bleu a0, t1, 7f
  li t1, -0x40000000            # ANG270 sign-extended
  bgeu a0, t1, 7f
  ld t0, PL_MO(s4)
  lw a0, MO_X(t0)
  lw t1, MO_X(s0)
  subw a0, a0, t1
  lw a1, MO_Y(t0)
  lw t1, MO_Y(s0)
  subw a1, a1, t1
  call P_AproxDistance
  li t0, MELEERANGE
  bgt a0, t0, 1b
7:
  ld t0, PL_MO(s4)
  sd t0, MO_TARGET(s0)
  li a0, 1
  FLEAVE 5
8:
  li a0, 0
  FLEAVE 5

# pe_otheralive(mo) -> 1 if another mobj of the same type has health > 0
pe_otheralive:
  lw t5, MO_TYPE(a0)
  la t3, thinkercap
  la t4, P_MobjThinker
  ld t0, TH_NEXT(t3)
1:
  beq t0, t3, 8f
  ld t1, TH_FUNC(t0)
  bne t1, t4, 2f
  beq t0, a0, 2f
  lw t1, MO_TYPE(t0)
  bne t1, t5, 2f
  lw t1, MO_HEALTH(t0)
  bgtz t1, 9f
2:
  ld t0, TH_NEXT(t0)
  j 1b
8:
  li a0, 0
  ret
9:
  li a0, 1
  ret

# pe_special(tag a0, kind a1 (0 floor, 1 door), type a2)
pe_special:
  la t0, pe_junkline
  sh a0, LN_TAG(t0)
  mv a0, t0
  mv t1, a1
  mv a1, a2
  bnez t1, 1f
  tail EV_DoFloor
1:
  tail EV_DoDoor

# ---------------------------------------------------------------- sounds with variants
# pe_seesound(actor, sound) / pe_deathsound(actor, sound)
pe_seesound:
  FENTER 2
  mv s0, a0
  mv s1, a1
  li t0, SFX_POSIT1
  blt s1, t0, 3f
  li t0, SFX_POSIT3
  bgt s1, t0, 1f
  call P_Random
  li t0, 3
  remuw a0, a0, t0
  addiw s1, a0, SFX_POSIT1
  j 3f
1:
  li t0, SFX_BGSIT2
  bgt s1, t0, 3f
  call P_Random
  andi a0, a0, 1
  addiw s1, a0, SFX_BGSIT1
  j 3f
pe_deathsound:
  FENTER 2
  mv s0, a0
  mv s1, a1
  li t0, SFX_PODTH1
  blt s1, t0, 3f
  li t0, SFX_PODTH3
  bgt s1, t0, 1f
  call P_Random
  li t0, 3
  remuw a0, a0, t0
  addiw s1, a0, SFX_PODTH1
  j 3f
1:
  li t0, SFX_BGDTH2
  bgt s1, t0, 3f
  call P_Random
  andi a0, a0, 1
  addiw s1, a0, SFX_BGDTH1
3:
  lw t0, MO_TYPE(s0)
  li a0, 0
  li t1, MT_SPIDER
  beq t0, t1, 4f
  li t1, MT_CYBORG
  beq t0, t1, 4f
  mv a0, s0
4:
  mv a1, s1
  call S_StartSound
  FLEAVE 2

# ---------------------------------------------------------------- look / chase
.globl A_KeenDie
A_KeenDie:
  FENTER 1
  mv s0, a0
  call A_Fall
  mv a0, s0
  call pe_otheralive
  bnez a0, 1f
  li a0, 666
  li a1, 1
  li a2, 3                      # open
  call pe_special
1:
  FLEAVE 1

.globl A_Look
A_Look:
  FENTER 2
  mv s0, a0
  sw zero, MO_THRESHOLD(s0)
  ld t0, MO_SUBSECTOR(s0)
  ld t0, SS_SECTOR(t0)
  ld s1, SEC_SOUNDTARGET(t0)
  beqz s1, 1f
  lw t1, MO_FLAGS(s1)
  andi t1, t1, MF_SHOOTABLE
  beqz t1, 1f
  sd s1, MO_TARGET(s0)
  lw t1, MO_FLAGS(s0)
  andi t1, t1, MF_AMBUSH
  beqz t1, 2f
  mv a0, s0
  mv a1, s1
  call P_CheckSight
  bnez a0, 2f
1:
  mv a0, s0
  li a1, 0
  call P_LookForPlayers
  beqz a0, 9f
2:
  ld t0, MO_INFO(s0)
  lw a1, MI_SEESOUND(t0)
  beqz a1, 3f
  mv a0, s0
  call pe_seesound
3:
  ld t0, MO_INFO(s0)
  lw a1, MI_SEESTATE(t0)
  mv a0, s0
  call P_SetMobjState
9:
  FLEAVE 2

.globl A_Chase
A_Chase:
  FENTER 1
  mv s0, a0
  lw t0, MO_REACTIONTIME(s0)
  beqz t0, 1f
  addiw t0, t0, -1
  sw t0, MO_REACTIONTIME(s0)
1:
  lw t0, MO_THRESHOLD(s0)
  beqz t0, 2f
  ld t1, MO_TARGET(s0)
  beqz t1, 11f
  lw t2, MO_HEALTH(t1)
  blez t2, 11f
  addiw t0, t0, -1
  sw t0, MO_THRESHOLD(s0)
  j 2f
11:
  sw zero, MO_THRESHOLD(s0)
2:
  lw t0, MO_MOVEDIR(s0)
  li t1, 8
  bge t0, t1, 3f
  lw t2, MO_ANGLE(s0)
  li t3, -0x20000000
  and t2, t2, t3
  slliw t4, t0, 29
  subw t5, t2, t4
  li t3, ANG45
  blez t5, 21f
  subw t2, t2, t3
  j 22f
21:
  beqz t5, 22f
  addw t2, t2, t3
22:
  sw t2, MO_ANGLE(s0)
3:
  ld t0, MO_TARGET(s0)
  beqz t0, 90f
  lw t1, MO_FLAGS(t0)
  andi t1, t1, MF_SHOOTABLE
  beqz t1, 90f
  lw t1, MO_FLAGS(s0)
  andi t2, t1, MF_JUST_ATTACKED
  beqz t2, 4f
  andi t1, t1, ~MF_JUST_ATTACKED
  sw t1, MO_FLAGS(s0)
  lw t0, gameskill
  li t2, SK_NIGHTMARE
  beq t0, t2, 99f
  lw t0, fastparm
  bnez t0, 99f
  mv a0, s0
  call P_NewChaseDir
  j 99f
4:
  ld t0, MO_INFO(s0)
  lw t1, MI_MELEESTATE(t0)
  beqz t1, 5f
  mv a0, s0
  call P_CheckMeleeRange
  beqz a0, 5f
  ld t0, MO_INFO(s0)
  lw a1, MI_ATTACKSOUND(t0)
  beqz a1, 41f
  mv a0, s0
  call S_StartSound
41:
  ld t0, MO_INFO(s0)
  lw a1, MI_MELEESTATE(t0)
  mv a0, s0
  call P_SetMobjState
  j 99f
5:
  ld t0, MO_INFO(s0)
  lw t1, MI_MISSILESTATE(t0)
  beqz t1, 6f
  lw t0, gameskill
  li t1, SK_NIGHTMARE
  bge t0, t1, 51f
  lw t0, fastparm
  bnez t0, 51f
  lw t0, MO_MOVECOUNT(s0)
  bnez t0, 6f
51:
  mv a0, s0
  call P_CheckMissileRange
  beqz a0, 6f
  ld t0, MO_INFO(s0)
  lw a1, MI_MISSILESTATE(t0)
  mv a0, s0
  call P_SetMobjState
  lw t0, MO_FLAGS(s0)
  ori t0, t0, MF_JUST_ATTACKED
  sw t0, MO_FLAGS(s0)
  j 99f
6:
  lw t0, netgame
  beqz t0, 7f
  lw t0, MO_THRESHOLD(s0)
  bnez t0, 7f
  mv a0, s0
  ld a1, MO_TARGET(s0)
  call P_CheckSight
  bnez a0, 7f
  mv a0, s0
  li a1, 1
  call P_LookForPlayers
  bnez a0, 99f
7:
  lw t0, MO_MOVECOUNT(s0)
  addiw t0, t0, -1
  sw t0, MO_MOVECOUNT(s0)
  bltz t0, 71f
  mv a0, s0
  call P_Move
  bnez a0, 72f
71:
  mv a0, s0
  call P_NewChaseDir
72:
  ld t0, MO_INFO(s0)
  lw t1, MI_ACTIVESOUND(t0)
  beqz t1, 99f
  call P_Random
  li t0, 3
  bge a0, t0, 99f
  ld t0, MO_INFO(s0)
  lw a1, MI_ACTIVESOUND(t0)
  mv a0, s0
  call S_StartSound
  j 99f
90:
  mv a0, s0
  li a1, 1
  call P_LookForPlayers
  bnez a0, 99f
  ld t0, MO_INFO(s0)
  lw a1, MI_SPAWNSTATE(t0)
  mv a0, s0
  call P_SetMobjState
99:
  FLEAVE 1

.globl A_FaceTarget
A_FaceTarget:
  FENTER 1
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  lw t1, MO_FLAGS(s0)
  andi t1, t1, ~MF_AMBUSH
  sw t1, MO_FLAGS(s0)
  lw a0, MO_X(s0)
  lw a1, MO_Y(s0)
  lw a2, MO_X(t0)
  lw a3, MO_Y(t0)
  call R_PointToAngle2
  sw a0, MO_ANGLE(s0)
  ld t0, MO_TARGET(s0)
  lw t1, MO_FLAGS(t0)
  li t2, MF_SHADOWED
  and t1, t1, t2
  beqz t1, 9f
  call P_SubRandom
  slliw a0, a0, 21
  lw t0, MO_ANGLE(s0)
  addw t0, t0, a0
  sw t0, MO_ANGLE(s0)
9:
  FLEAVE 1

# ---------------------------------------------------------------- bullets
# pe_monbullet(actor, angle, slope): spread 20, damage roll 5x3, fire
pe_monbullet:
  FENTER 3
  mv s0, a0
  mv s1, a1
  mv s2, a2
  call P_SubRandom
  slliw a0, a0, 20
  addw s1, s1, a0
  call P_Random
  li t0, 5
  remuw a0, a0, t0
  addiw a0, a0, 1
  li t0, 3
  mulw a4, a0, t0
  mv a0, s0
  mv a1, s1
  li a2, MISSILERANGE
  mv a3, s2
  call P_LineAttack
  FLEAVE 3

# pe_aim(actor) -> a0 = slope along own angle over MISSILERANGE
pe_aim:
  lw a1, MO_ANGLE(a0)
  li a2, MISSILERANGE
  tail P_AimLineAttack

.globl A_PosAttack
A_PosAttack:
  FENTER 2
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  call pe_aim
  mv s1, a0
  mv a0, s0
  li a1, SFX_PISTOL
  call S_StartSound
  mv a0, s0
  lw a1, MO_ANGLE(s0)
  mv a2, s1
  call pe_monbullet
9:
  FLEAVE 2

# pe_shotattack(actor, count)
pe_shotattack:
  FENTER 4
  mv s0, a0
  mv s3, a1
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  li a1, SFX_SHOTGN
  call S_StartSound
  mv a0, s0
  call A_FaceTarget
  mv a0, s0
  call pe_aim
  mv s1, a0
  lw s2, MO_ANGLE(s0)
1:
  blez s3, 9f
  mv a0, s0
  mv a1, s2
  mv a2, s1
  call pe_monbullet
  addi s3, s3, -1
  j 1b
9:
  FLEAVE 4

.globl A_SPosAttack
A_SPosAttack:
  li a1, 3
  tail pe_shotattack

.globl A_CPosAttack
A_CPosAttack:
  li a1, 1
  tail pe_shotattack

# pe_refire(actor, chance)
pe_refire:
  FENTER 2
  mv s0, a0
  mv s1, a1
  call A_FaceTarget
  call P_Random
  blt a0, s1, 9f
  ld t0, MO_TARGET(s0)
  beqz t0, 1f
  lw t1, MO_HEALTH(t0)
  blez t1, 1f
  mv a0, s0
  mv a1, t0
  call P_CheckSight
  bnez a0, 9f
1:
  ld t0, MO_INFO(s0)
  lw a1, MI_SEESTATE(t0)
  mv a0, s0
  call P_SetMobjState
9:
  FLEAVE 2

.globl A_CPosRefire
A_CPosRefire:
  li a1, 40
  tail pe_refire

.globl A_SpidRefire
A_SpidRefire:
  li a1, 10
  tail pe_refire

# ---------------------------------------------------------------- melee / missiles
# pe_meleeormissile(actor, face, sound, damage mod s, mult k, missile type (0 = none))
pe_meleeormissile:
  FENTER 7
  mv s0, a0
  mv s1, a1
  mv s2, a2
  mv s3, a3
  mv s4, a4
  mv s5, a5
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  beqz s1, 1f
  call A_FaceTarget
1:
  mv a0, s0
  call P_CheckMeleeRange
  beqz a0, 5f
  beqz s2, 2f
  mv a0, s0
  mv a1, s2
  call S_StartSound
2:
  call P_Random
  remuw a0, a0, s3
  addiw a0, a0, 1
  mulw a3, a0, s4
  ld a0, MO_TARGET(s0)
  mv a1, s0
  mv a2, s0
  call P_DamageMobj
  j 9f
5:
  beqz s5, 9f
  mv a0, s0
  ld a1, MO_TARGET(s0)
  mv a2, s5
  call P_SpawnMissile
9:
  FLEAVE 7

.globl A_TroopAttack
A_TroopAttack:
  li a1, 1
  li a2, SFX_CLAW
  li a3, 8
  li a4, 3
  li a5, MT_TROOPSHOT
  tail pe_meleeormissile

.globl A_SargAttack
A_SargAttack:
  li a1, 1
  li a2, 0
  li a3, 10
  li a4, 4
  li a5, 0
  tail pe_meleeormissile

.globl A_HeadAttack
A_HeadAttack:
  li a1, 1
  li a2, 0
  li a3, 6
  li a4, 10
  li a5, MT_HEADSHOT
  tail pe_meleeormissile

.globl A_BruisAttack
A_BruisAttack:
  li a1, 0
  li a2, SFX_CLAW
  li a3, 8
  li a4, 10
  li a5, MT_BRUISERSHOT
  tail pe_meleeormissile

# pe_facemissile(actor, type)
pe_facemissile:
  FENTER 2
  mv s0, a0
  mv s1, a1
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  ld a1, MO_TARGET(s0)
  mv a2, s1
  call P_SpawnMissile
9:
  FLEAVE 2

.globl A_CyberAttack
A_CyberAttack:
  li a1, MT_ROCKET
  tail pe_facemissile

.globl A_BspiAttack
A_BspiAttack:
  li a1, MT_ARACHPLAZ
  tail pe_facemissile

.globl A_SkelWhoosh
A_SkelWhoosh:
  FENTER 1
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  li a1, SFX_SKESWG
  call S_StartSound
9:
  FLEAVE 1

.globl A_SkelFist
A_SkelFist:
  FENTER 2
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  call P_CheckMeleeRange
  beqz a0, 9f
  call P_Random
  li t0, 10
  remuw a0, a0, t0
  addiw a0, a0, 1
  li t0, 6
  mulw s1, a0, t0
  mv a0, s0
  li a1, SFX_SKEPCH
  call S_StartSound
  ld a0, MO_TARGET(s0)
  mv a1, s0
  mv a2, s0
  mv a3, s1
  call P_DamageMobj
9:
  FLEAVE 2

.globl A_SkelMissile
A_SkelMissile:
  FENTER 2
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  lw t0, MO_Z(s0)
  li t1, 16*FRACUNIT
  addw t0, t0, t1
  sw t0, MO_Z(s0)
  mv a0, s0
  ld a1, MO_TARGET(s0)
  li a2, MT_TRACER
  call P_SpawnMissile
  mv s1, a0
  lw t0, MO_Z(s0)
  li t1, 16*FRACUNIT
  subw t0, t0, t1
  sw t0, MO_Z(s0)
  lw t0, MO_X(s1)
  lw t1, MO_MOMX(s1)
  addw t0, t0, t1
  sw t0, MO_X(s1)
  lw t0, MO_Y(s1)
  lw t1, MO_MOMY(s1)
  addw t0, t0, t1
  sw t0, MO_Y(s1)
  ld t0, MO_TARGET(s0)
  sd t0, MO_TRACER(s1)
9:
  FLEAVE 2

.globl A_Tracer
A_Tracer:
  lw t0, gametic
  andi t0, t0, 3
  beqz t0, 1f
  ret
1:
  FENTER 3
  mv s0, a0
  lw a0, MO_X(s0)
  lw a1, MO_Y(s0)
  lw a2, MO_Z(s0)
  call P_SpawnPuff
  lw a0, MO_X(s0)
  lw t0, MO_MOMX(s0)
  subw a0, a0, t0
  lw a1, MO_Y(s0)
  lw t0, MO_MOMY(s0)
  subw a1, a1, t0
  lw a2, MO_Z(s0)
  li a3, MT_SMOKE
  call P_SpawnMobj
  mv s1, a0
  li t0, FRACUNIT
  sw t0, MO_MOMZ(s1)
  call P_Random
  andi a0, a0, 3
  lw t0, MO_TICS(s1)
  subw t0, t0, a0
  li t1, 1
  bge t0, t1, 2f
  mv t0, t1
2:
  sw t0, MO_TICS(s1)
  ld s1, MO_TRACER(s0)
  beqz s1, 9f
  lw t0, MO_HEALTH(s1)
  blez t0, 9f
  lw a0, MO_X(s0)
  lw a1, MO_Y(s0)
  lw a2, MO_X(s1)
  lw a3, MO_Y(s1)
  call R_PointToAngle2
  lw t0, MO_ANGLE(s0)
  beq a0, t0, 5f
  subw t1, a0, t0
  li t2, -0x80000000
  li t3, TRACEANGLE
  bleu t1, t2, 3f
  subw t0, t0, t3
  subw t1, a0, t0
  bgeu t1, t2, 4f
  mv t0, a0
  j 4f
3:
  addw t0, t0, t3
  subw t1, a0, t0
  bleu t1, t2, 4f
  mv t0, a0
4:
  sw t0, MO_ANGLE(s0)
5:
  lw t0, MO_ANGLE(s0)
  ld t1, MO_INFO(s0)
  lw s2, MI_SPEED(t1)
  FINE t2, t0, finecosine
  FIXMUL t2, s2, t2
  sw t2, MO_MOMX(s0)
  FINE t2, t0, finesine
  FIXMUL t2, s2, t2
  sw t2, MO_MOMY(s0)
  lw a0, MO_X(s1)
  lw t0, MO_X(s0)
  subw a0, a0, t0
  lw a1, MO_Y(s1)
  lw t0, MO_Y(s0)
  subw a1, a1, t0
  call P_AproxDistance
  divw a0, a0, s2
  li t0, 1
  bge a0, t0, 6f
  mv a0, t0
6:
  lw t1, MO_Z(s1)
  li t2, 40*FRACUNIT
  addw t1, t1, t2
  lw t3, MO_Z(s0)
  subw t1, t1, t3
  divw t1, t1, a0
  lw t2, MO_MOMZ(s0)
  li t3, FRACUNIT/8
  bge t1, t2, 7f
  subw t2, t2, t3
  j 8f
7:
  addw t2, t2, t3
8:
  sw t2, MO_MOMZ(s0)
9:
  FLEAVE 3

# ---------------------------------------------------------------- arch-vile
pe_vilecheck:
  FENTER 2
  mv s0, a0
  lw t0, MO_FLAGS(s0)
  li t1, MF_CORPSE
  and t0, t0, t1
  beqz t0, 8f
  lw t0, MO_TICS(s0)
  li t1, -1
  bne t0, t1, 8f
  ld t0, MO_INFO(s0)
  lw t1, MI_RAISESTATE(t0)
  beqz t1, 8f
  lw t2, MI_RADIUS(t0)
  la t3, mobjinfo
  lw t3, MT_VILE*96+MI_RADIUS(t3)
  addw t2, t2, t3
  lw t4, MO_X(s0)
  lw t5, pe_viletryx
  subw t4, t4, t5
  sraiw t5, t4, 31
  xor t4, t4, t5
  subw t4, t4, t5
  bgt t4, t2, 8f
  lw t4, MO_Y(s0)
  lw t5, pe_viletryy
  subw t4, t4, t5
  sraiw t5, t4, 31
  xor t4, t4, t5
  subw t4, t4, t5
  bgt t4, t2, 8f
  la t0, pe_corpsehit
  sd s0, 0(t0)
  sw zero, MO_MOMX(s0)
  sw zero, MO_MOMY(s0)
  lw t0, MO_HEIGHT(s0)
  slliw t0, t0, 2
  sw t0, MO_HEIGHT(s0)
  mv a0, s0
  lw a1, MO_X(s0)
  lw a2, MO_Y(s0)
  call P_CheckPosition
  mv s1, a0
  lw t0, MO_HEIGHT(s0)
  sraiw t0, t0, 2
  sw t0, MO_HEIGHT(s0)
  seqz a0, s1
  FLEAVE 2
8:
  li a0, 1
  FLEAVE 2

.globl A_VileChase
A_VileChase:
  FENTER 7
  mv s0, a0
  lw t0, MO_MOVEDIR(s0)
  li t1, DI_NODIR
  beq t0, t1, 90f
  slli t0, t0, 2
  ld t4, MO_INFO(s0)
  lw t4, MI_SPEED(t4)
  la t1, pe_xspeed
  add t1, t1, t0
  lw t2, 0(t1)
  mulw t2, t2, t4
  lw t3, MO_X(s0)
  addw t2, t2, t3
  la t1, pe_viletryx
  sw t2, 0(t1)
  la t1, pe_yspeed
  add t1, t1, t0
  lw t3, 0(t1)
  mulw t3, t3, t4
  lw t5, MO_Y(s0)
  addw t3, t3, t5
  la t1, pe_viletryy
  sw t3, 0(t1)
  li t5, MAXRADIUS*2
  lw t0, bmaporgx
  subw t1, t2, t0
  subw s1, t1, t5
  sraiw s1, s1, MAPBLOCKSHIFT
  addw s2, t1, t5
  sraiw s2, s2, MAPBLOCKSHIFT
  lw t0, bmaporgy
  subw t1, t3, t0
  subw s3, t1, t5
  sraiw s3, s3, MAPBLOCKSHIFT
  addw s4, t1, t5
  sraiw s4, s4, MAPBLOCKSHIFT
  mv s5, s1
1:
  bgt s5, s2, 90f
  mv s6, s3
2:
  bgt s6, s4, 3f
  mv a0, s5
  mv a1, s6
  la a2, pe_vilecheck
  call P_BlockThingsIterator
  beqz a0, 10f
  addi s6, s6, 1
  j 2b
3:
  addi s5, s5, 1
  j 1b
10:
  ld s1, pe_corpsehit
  ld s2, MO_TARGET(s0)
  sd s1, MO_TARGET(s0)
  mv a0, s0
  call A_FaceTarget
  sd s2, MO_TARGET(s0)
  mv a0, s0
  li a1, S_ARCH_VILE_HEAL_1
  call P_SetMobjState
  mv a0, s1
  li a1, SFX_SLOP
  call S_StartSound
  ld s2, MO_INFO(s1)
  lw a1, MI_RAISESTATE(s2)
  mv a0, s1
  call P_SetMobjState
  lw t0, MO_HEIGHT(s1)
  slliw t0, t0, 2
  sw t0, MO_HEIGHT(s1)
  lw t0, MI_FLAGS(s2)
  sw t0, MO_FLAGS(s1)
  lw t0, MI_SPAWNHEALTH(s2)
  sw t0, MO_HEALTH(s1)
  sd zero, MO_TARGET(s1)
  FLEAVE 7
90:
  mv a0, s0
  call A_Chase
  FLEAVE 7

.globl A_VileStart
A_VileStart:
  li a1, SFX_VILATK
  tail S_StartSound

.globl A_StartFire
A_StartFire:
  FENTER 1
  mv s0, a0
  li a1, SFX_FLAMST
  call S_StartSound
  mv a0, s0
  call A_Fire
  FLEAVE 1

.globl A_FireCrackle
A_FireCrackle:
  FENTER 1
  mv s0, a0
  li a1, SFX_FLAME
  call S_StartSound
  mv a0, s0
  call A_Fire
  FLEAVE 1

.globl A_Fire
A_Fire:
  FENTER 2
  mv s0, a0
  ld s1, MO_TRACER(s0)
  beqz s1, 9f
  ld a0, MO_TARGET(s0)
  beqz a0, 9f
  mv a1, s1
  call P_CheckSight
  beqz a0, 9f
  mv a0, s0
  call P_UnsetThingPosition
  lw t0, MO_ANGLE(s1)
  li t5, 24*FRACUNIT
  FINE t1, t0, finecosine
  FIXMUL t1, t5, t1
  lw t2, MO_X(s1)
  addw t1, t1, t2
  sw t1, MO_X(s0)
  FINE t1, t0, finesine
  FIXMUL t1, t5, t1
  lw t2, MO_Y(s1)
  addw t1, t1, t2
  sw t1, MO_Y(s0)
  lw t1, MO_Z(s1)
  sw t1, MO_Z(s0)
  mv a0, s0
  call P_SetThingPosition
9:
  FLEAVE 2

.globl A_VileTarget
A_VileTarget:
  FENTER 2
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  ld t0, MO_TARGET(s0)
  lw a0, MO_X(t0)
  lw a1, MO_X(t0)               # sic: y = target x
  lw a2, MO_Z(t0)
  li a3, MT_FIRE
  call P_SpawnMobj
  mv s1, a0
  sd s1, MO_TRACER(s0)
  sd s0, MO_TARGET(s1)
  ld t0, MO_TARGET(s0)
  sd t0, MO_TRACER(s1)
  mv a0, s1
  call A_Fire
9:
  FLEAVE 2

.globl A_VileAttack
A_VileAttack:
  FENTER 3
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  ld a1, MO_TARGET(s0)
  call P_CheckSight
  beqz a0, 9f
  mv a0, s0
  li a1, SFX_BAREXP
  call S_StartSound
  ld a0, MO_TARGET(s0)
  mv a1, s0
  mv a2, s0
  li a3, 20
  call P_DamageMobj
  ld s1, MO_TARGET(s0)
  ld t0, MO_INFO(s1)
  lw t1, MI_MASS(t0)
  li t2, 1000*FRACUNIT
  divw t2, t2, t1
  sw t2, MO_MOMZ(s1)
  ld s2, MO_TRACER(s0)
  beqz s2, 9f
  lw t0, MO_ANGLE(s0)
  li t5, 24*FRACUNIT
  FINE t1, t0, finecosine
  FIXMUL t1, t5, t1
  lw t2, MO_X(s1)
  subw t2, t2, t1
  sw t2, MO_X(s2)
  FINE t1, t0, finesine
  FIXMUL t1, t5, t1
  lw t2, MO_Y(s1)
  subw t2, t2, t1
  sw t2, MO_Y(s2)
  mv a0, s2
  mv a1, s0
  li a2, 70
  call P_RadiusAttack
9:
  FLEAVE 3

# ---------------------------------------------------------------- mancubus
# pe_fatshot(actor, delta): launch at target; if delta != 0 turn the shot
pe_fatshot:
  FENTER 2
  mv s1, a1
  ld a1, MO_TARGET(a0)
  bnez a1, 1f
  la a1, p2_nullmobj
1:
  li a2, MT_FATSHOT
  call P_SpawnMissile
  beqz s1, 9f
  lw t0, MO_ANGLE(a0)
  addw t0, t0, s1
  sw t0, MO_ANGLE(a0)
  ld t1, MO_INFO(a0)
  lw t2, MI_SPEED(t1)
  FINE t3, t0, finecosine
  FIXMUL t3, t2, t3
  sw t3, MO_MOMX(a0)
  FINE t3, t0, finesine
  FIXMUL t3, t2, t3
  sw t3, MO_MOMY(a0)
9:
  FLEAVE 2

.globl A_FatRaise
A_FatRaise:
  FENTER 1
  mv s0, a0
  call A_FaceTarget
  mv a0, s0
  li a1, SFX_MANATK
  call S_StartSound
  FLEAVE 1

.globl A_FatAttack1
A_FatAttack1:
  FENTER 1
  mv s0, a0
  call A_FaceTarget
  lw t0, MO_ANGLE(s0)
  li t1, FATSPREAD
  addw t0, t0, t1
  sw t0, MO_ANGLE(s0)
  mv a0, s0
  li a1, 0
  call pe_fatshot
  mv a0, s0
  li a1, FATSPREAD
  call pe_fatshot
  FLEAVE 1

.globl A_FatAttack2
A_FatAttack2:
  FENTER 1
  mv s0, a0
  call A_FaceTarget
  lw t0, MO_ANGLE(s0)
  li t1, FATSPREAD
  subw t0, t0, t1
  sw t0, MO_ANGLE(s0)
  mv a0, s0
  li a1, 0
  call pe_fatshot
  mv a0, s0
  li a1, -2*FATSPREAD
  call pe_fatshot
  FLEAVE 1

.globl A_FatAttack3
A_FatAttack3:
  FENTER 1
  mv s0, a0
  call A_FaceTarget
  mv a0, s0
  li a1, -FATSPREAD/2
  call pe_fatshot
  mv a0, s0
  li a1, FATSPREAD/2
  call pe_fatshot
  FLEAVE 1

# ---------------------------------------------------------------- lost soul / pain elemental
.globl A_SkullAttack
A_SkullAttack:
  FENTER 2
  mv s0, a0
  ld s1, MO_TARGET(s0)
  beqz s1, 9f
  lw t0, MO_FLAGS(s0)
  li t1, MF_CHARGING
  or t0, t0, t1
  sw t0, MO_FLAGS(s0)
  ld t0, MO_INFO(s0)
  lw a1, MI_ATTACKSOUND(t0)
  beqz a1, 1f
  call S_StartSound
1:
  mv a0, s0
  call A_FaceTarget
  lw t0, MO_ANGLE(s0)
  li t5, SKULLSPEED
  FINE t1, t0, finecosine
  FIXMUL t1, t5, t1
  sw t1, MO_MOMX(s0)
  FINE t1, t0, finesine
  FIXMUL t1, t5, t1
  sw t1, MO_MOMY(s0)
  lw a0, MO_X(s1)
  lw t0, MO_X(s0)
  subw a0, a0, t0
  lw a1, MO_Y(s1)
  lw t0, MO_Y(s0)
  subw a1, a1, t0
  call P_AproxDistance
  li t0, SKULLSPEED
  divw a0, a0, t0
  li t0, 1
  bge a0, t0, 2f
  mv a0, t0
2:
  lw t1, MO_HEIGHT(s1)
  sraiw t1, t1, 1
  lw t2, MO_Z(s1)
  addw t1, t1, t2
  lw t2, MO_Z(s0)
  subw t1, t1, t2
  divw t1, t1, a0
  sw t1, MO_MOMZ(s0)
9:
  FLEAVE 2

# pe_painshootskull(actor, angle)
pe_painshootskull:
  FENTER 4
  mv s0, a0
  mv s1, a1
  li s2, 0
  la t3, thinkercap
  la t4, P_MobjThinker
  ld t0, TH_NEXT(t3)
1:
  beq t0, t3, 2f
  ld t1, TH_FUNC(t0)
  bne t1, t4, 11f
  lw t1, MO_TYPE(t0)
  li t2, MT_SKULL
  bne t1, t2, 11f
  addi s2, s2, 1
11:
  ld t0, TH_NEXT(t0)
  j 1b
2:
  li t0, 20
  bgt s2, t0, 9f
  ld t0, MO_INFO(s0)
  lw t1, MI_RADIUS(t0)
  la t2, mobjinfo
  lw t2, MT_SKULL*96+MI_RADIUS(t2)
  addw t1, t1, t2
  li t3, 3
  mulw t1, t1, t3
  li t3, 2
  divw t1, t1, t3
  li t3, 4*FRACUNIT
  addw s2, t1, t3
  FINE t1, s1, finecosine
  FIXMUL t1, s2, t1
  lw a0, MO_X(s0)
  addw a0, a0, t1
  FINE t1, s1, finesine
  FIXMUL t1, s2, t1
  lw a1, MO_Y(s0)
  addw a1, a1, t1
  lw a2, MO_Z(s0)
  li t1, 8*FRACUNIT
  addw a2, a2, t1
  li a3, MT_SKULL
  call P_SpawnMobj
  mv s3, a0
  lw a1, MO_X(s3)
  lw a2, MO_Y(s3)
  call P_TryMove
  bnez a0, 3f
  mv a0, s3
  mv a1, s0
  mv a2, s0
  li a3, 10000
  call P_DamageMobj
  j 9f
3:
  ld t0, MO_TARGET(s0)
  sd t0, MO_TARGET(s3)
  mv a0, s3
  call A_SkullAttack
9:
  FLEAVE 4

.globl A_PainAttack
A_PainAttack:
  FENTER 1
  mv s0, a0
  ld t0, MO_TARGET(s0)
  beqz t0, 9f
  call A_FaceTarget
  mv a0, s0
  lw a1, MO_ANGLE(s0)
  call pe_painshootskull
9:
  FLEAVE 1

.globl A_PainDie
A_PainDie:
  FENTER 1
  mv s0, a0
  call A_Fall
  mv a0, s0
  lw a1, MO_ANGLE(s0)
  li t0, ANG90
  addw a1, a1, t0
  call pe_painshootskull
  mv a0, s0
  lw a1, MO_ANGLE(s0)
  li t0, -0x80000000
  addw a1, a1, t0
  call pe_painshootskull
  mv a0, s0
  lw a1, MO_ANGLE(s0)
  li t0, -0x40000000
  addw a1, a1, t0
  call pe_painshootskull
  FLEAVE 1

# ---------------------------------------------------------------- pain and death
.globl A_Scream
A_Scream:
  ld t0, MO_INFO(a0)
  lw a1, MI_DEATHSOUND(t0)
  beqz a1, 1f
  tail pe_deathsound
1:
  ret

.globl A_XScream
A_XScream:
  li a1, SFX_SLOP
  tail S_StartSound

.globl A_Pain
A_Pain:
  ld t0, MO_INFO(a0)
  lw a1, MI_PAINSOUND(t0)
  beqz a1, 1f
  tail S_StartSound
1:
  ret

.globl A_Fall
A_Fall:
  lw t0, MO_FLAGS(a0)
  andi t0, t0, ~MF_SOLID
  sw t0, MO_FLAGS(a0)
  ret

.globl A_Explode
A_Explode:
  ld a1, MO_TARGET(a0)
  li a2, 128
  tail P_RadiusAttack

.globl A_PlayerScream
A_PlayerScream:
  li a1, SFX_PLDETH
  lw t0, gamemode
  li t1, GM_COMMERCIAL
  bne t0, t1, 1f
  lw t0, MO_HEALTH(a0)
  li t1, -50
  bge t0, t1, 1f
  li a1, SFX_PDIEHI
1:
  tail S_StartSound

.globl A_Hoof
A_Hoof:
  li a1, SFX_HOOF
  j pe_stepchase
.globl A_Metal
A_Metal:
  li a1, SFX_METAL
  j pe_stepchase
.globl A_BabyMetal
A_BabyMetal:
  li a1, SFX_BSPWLK
pe_stepchase:
  FENTER 1
  mv s0, a0
  call S_StartSound
  mv a0, s0
  call A_Chase
  FLEAVE 1

.globl A_BossDeath
A_BossDeath:
  FENTER 1
  mv s0, a0
  lw t0, MO_TYPE(s0)
  lw t1, gamemode
  li t2, GM_COMMERCIAL
  bne t1, t2, 10f
  lw t1, gamemap
  li t2, 7
  bne t1, t2, 99f
  li t2, MT_FATSO
  beq t0, t2, 50f
  li t2, MT_BABY
  beq t0, t2, 50f
  j 99f
10:
  lw t1, gameversion
  li t2, GV_ULTIMATE
  beq t1, t2, 20f
  # before Ultimate Doom: any boss on map 8, a baron only in episode 1
  lw t1, gamemap
  li t2, 8
  bne t1, t2, 99f
  li t2, MT_BRUISER
  bne t0, t2, 50f
  lw t1, gameepisode
  li t2, 1
  bne t1, t2, 99f
  j 50f
20:
  lw t1, gameepisode
  lw t3, gamemap
  li t2, 1
  bne t1, t2, 21f
  li t4, MT_BRUISER
  j 25f
21:
  li t2, 2
  bne t1, t2, 22f
  li t4, MT_CYBORG
  j 25f
22:
  li t2, 3
  bne t1, t2, 23f
  li t4, MT_SPIDER
  j 25f
23:
  li t2, 4
  bne t1, t2, 24f
  li t2, 6
  li t4, MT_CYBORG
  beq t3, t2, 26f
  li t2, 8
  li t4, MT_SPIDER
  beq t3, t2, 26f
  j 99f
24:
  li t2, 8
  bne t3, t2, 99f
  j 50f
25:
  li t2, 8
  bne t3, t2, 99f
26:
  bne t0, t4, 99f
50:
  # a player alive?
  la t0, playeringame
  la t1, players
  li t2, 0
51:
  li t3, MAXPLAYERS
  bge t2, t3, 99f
  lw t3, 0(t0)
  beqz t3, 52f
  lw t3, PL_HEALTH(t1)
  bgtz t3, 53f
52:
  addi t0, t0, 4
  addi t1, t1, SIZEOF_PLAYER
  addi t2, t2, 1
  j 51b
53:
  mv a0, s0
  call pe_otheralive
  bnez a0, 99f
  lw t0, MO_TYPE(s0)
  lw t1, gamemode
  li t2, GM_COMMERCIAL
  bne t1, t2, 60f
  lw t1, gamemap
  li t2, 7
  bne t1, t2, 70f
  li t2, MT_FATSO
  bne t0, t2, 54f
  li a0, 666
  li a1, 0
  li a2, 1                      # lowerFloorToLowest
  call pe_special
  j 99f
54:
  li t2, MT_BABY
  bne t0, t2, 70f
  li a0, 667
  li a1, 0
  li a2, 5                      # raiseToTexture
  call pe_special
  j 99f
60:
  lw t1, gameepisode
  li t2, 1
  bne t1, t2, 61f
  li a0, 666
  li a1, 0
  li a2, 1
  call pe_special
  j 99f
61:
  li t2, 4
  bne t1, t2, 70f
  lw t3, gamemap
  li t2, 6
  bne t3, t2, 62f
  li a0, 666
  li a1, 1
  li a2, 6                      # blazeOpen
  call pe_special
  j 99f
62:
  li t2, 8
  bne t3, t2, 70f
  li a0, 666
  li a1, 0
  li a2, 1
  call pe_special
  j 99f
70:
  call G_ExitLevel
99:
  FLEAVE 1

# ---------------------------------------------------------------- Icon of Sin
.globl A_BrainAwake
A_BrainAwake:
  la t0, numbraintargets
  sw zero, 0(t0)
  la t0, braintargeton
  sw zero, 0(t0)
  la t3, thinkercap
  la t4, P_MobjThinker
  la t5, braintargets
  li a2, 0
  ld t0, TH_NEXT(t3)
1:
  beq t0, t3, 2f
  ld t1, TH_FUNC(t0)
  bne t1, t4, 11f
  lw t1, MO_TYPE(t0)
  li t2, MT_BOSSTARGET
  bne t1, t2, 11f
  li t2, 32
  bge a2, t2, 11f
  slli t2, a2, 3
  add t2, t2, t5
  sd t0, 0(t2)
  addi a2, a2, 1
11:
  ld t0, TH_NEXT(t0)
  j 1b
2:
  la t0, numbraintargets
  sw a2, 0(t0)
  li a0, 0
  li a1, SFX_BOSSIT
  tail S_StartSound

.globl A_BrainPain
A_BrainPain:
  li a0, 0
  li a1, SFX_BOSPN
  tail S_StartSound

# pe_brainrocket(x, y): one explosion
pe_brainrocket:
  FENTER 2
  mv s0, a0
  mv s1, a1
  call P_Random
  slliw a2, a0, 17
  addiw a2, a2, 128
  mv a0, s0
  mv a1, s1
  li a3, MT_ROCKET
  call P_SpawnMobj
  mv s0, a0
  call P_Random
  slliw a0, a0, 9
  sw a0, MO_MOMZ(s0)
  mv a0, s0
  li a1, S_ICON_EXPLOSION_1
  call P_SetMobjState
  call P_Random
  andi a0, a0, 7
  lw t0, MO_TICS(s0)
  subw t0, t0, a0
  li t1, 1
  bge t0, t1, 1f
  mv t0, t1
1:
  sw t0, MO_TICS(s0)
  FLEAVE 2

.globl A_BrainScream
A_BrainScream:
  FENTER 2
  mv s0, a0
  li s1, -196*FRACUNIT
1:
  li t0, 320*FRACUNIT
  bge s1, t0, 2f
  lw a0, MO_X(s0)
  addw a0, a0, s1
  lw a1, MO_Y(s0)
  li t0, 320*FRACUNIT
  subw a1, a1, t0
  call pe_brainrocket
  li t0, 8*FRACUNIT
  addw s1, s1, t0
  j 1b
2:
  li a0, 0
  li a1, SFX_BOSDTH
  call S_StartSound
  FLEAVE 2

.globl A_BrainExplode
A_BrainExplode:
  FENTER 1
  mv s0, a0
  call P_SubRandom
  slliw a0, a0, 11
  lw t0, MO_X(s0)
  addw a0, a0, t0
  lw a1, MO_Y(s0)
  call pe_brainrocket
  FLEAVE 1

.globl A_BrainDie
A_BrainDie:
  tail G_ExitLevel

.globl A_BrainSpit
A_BrainSpit:
  FENTER 3
  mv s0, a0
  la t0, pe_easy
  lw t1, 0(t0)
  xori t1, t1, 1
  sw t1, 0(t0)
  lw t2, gameskill
  li t3, SK_EASY
  bgt t2, t3, 1f
  beqz t1, 9f
1:
  lw t0, numbraintargets
  blez t0, 9f
  la t1, braintargeton
  lw t2, 0(t1)
  la t3, braintargets
  slli t4, t2, 3
  add t3, t3, t4
  ld s1, 0(t3)
  addiw t2, t2, 1
  remw t2, t2, t0
  sw t2, 0(t1)
  mv a0, s0
  mv a1, s1
  li a2, MT_SPAWNSHOT
  call P_SpawnMissile
  sd s1, MO_TARGET(a0)
  lw t0, MO_Y(s1)
  lw t1, MO_Y(s0)
  subw t0, t0, t1
  lw t2, MO_MOMY(a0)
  divw t0, t0, t2
  ld t3, MO_STATE(a0)
  lw t3, ST_TICS(t3)
  divw t0, t0, t3
  sw t0, MO_REACTIONTIME(a0)
  li a0, 0
  li a1, SFX_BOSPIT
  call S_StartSound
9:
  FLEAVE 3

.globl A_SpawnSound
A_SpawnSound:
  FENTER 1
  mv s0, a0
  li a1, SFX_BOSCUB
  call S_StartSound
  mv a0, s0
  call A_SpawnFly
  FLEAVE 1

.globl A_SpawnFly
A_SpawnFly:
  lw t0, MO_REACTIONTIME(a0)
  addiw t0, t0, -1
  sw t0, MO_REACTIONTIME(a0)
  beqz t0, 1f
  ret
1:
  FENTER 3
  mv s0, a0
  ld s1, MO_TARGET(s0)
  bnez s1, 2f
  la s1, p2_nullmobj
2:
  lw a0, MO_X(s1)
  lw a1, MO_Y(s1)
  lw a2, MO_Z(s1)
  li a3, MT_SPAWNFIRE
  call P_SpawnMobj
  li a1, SFX_TELEPT
  call S_StartSound
  call P_Random
  la t0, pe_flythresh
  la t1, pe_flytype
3:
  lw t2, 0(t0)
  blt a0, t2, 4f
  addi t0, t0, 4
  addi t1, t1, 4
  j 3b
4:
  lw a3, 0(t1)
  lw a0, MO_X(s1)
  lw a1, MO_Y(s1)
  lw a2, MO_Z(s1)
  call P_SpawnMobj
  mv s2, a0
  li a1, 1
  call P_LookForPlayers
  beqz a0, 5f
  ld t0, MO_INFO(s2)
  lw a1, MI_SEESTATE(t0)
  mv a0, s2
  call P_SetMobjState
5:
  mv a0, s2
  lw a1, MO_X(s2)
  lw a2, MO_Y(s2)
  call P_TeleportMove
  mv a0, s0
  call P_RemoveMobj
  FLEAVE 3
