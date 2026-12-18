# p_doors.s - P3: doors (spec 08 §5.2 - §5.5)
.include "defs.inc"

.equ VDOORSPEED, 2*FRACUNIT
.equ VDOORWAIT, 150

.section .text

# p3_havekey(player, card, skull, textnum) -> 1 if the player has the card or
# the skull; otherwise sets the message, plays `oof` without position, -> 0
.globl p3_havekey
p3_havekey:
  slli t0, a1, 2
  add t0, t0, a0
  lw t0, PL_CARDS(t0)
  bnez t0, 1f
  slli t0, a2, 2
  add t0, t0, a0
  lw t0, PL_CARDS(t0)
  bnez t0, 1f
  la t1, textptrs
  slli t2, a3, 3
  add t1, t1, t2
  ld t1, 0(t1)
  sd t1, PL_MESSAGE(a0)
  addi sp, sp, -16
  sd ra, 0(sp)
  li a0, 0
  li a1, SFX_OOF
  call S_StartSound
  ld ra, 0(sp)
  addi sp, sp, 16
  li a0, 0
  ret
1: li a0, 1
  ret

# p3_soundsec(sector, sfx): sound from the middle of the sector
p3_soundsec:
  addi a0, a0, SEC_SOUNDORG
  tail S_StartSound

# EV_DoLockedDoor(line, type, thing) -> started
.globl EV_DoLockedDoor
EV_DoLockedDoor:
  FENTER 2
  mv s0, a0
  mv s1, a1
  ld a0, MO_PLAYER(a2)
  beqz a0, 90f
  lh t1, LN_SPECIAL(s0)
  li t2, 99
  beq t1, t2, 1f
  li t2, 133
  beq t1, t2, 1f
  li t2, 134
  beq t1, t2, 2f
  li t2, 135
  beq t1, t2, 2f
  li t2, 136
  beq t1, t2, 3f
  li t2, 137
  beq t1, t2, 3f
  j 5f
1: li a1, IT_BLUECARD
  li a2, IT_BLUESKULL
  li a3, TXT_NEED_BLUE_KEY_FOR_SWITCH
  j 4f
2: li a1, IT_REDCARD
  li a2, IT_REDSKULL
  li a3, TXT_NEED_RED_KEY_FOR_SWITCH
  j 4f
3: li a1, IT_YELLOWCARD
  li a2, IT_YELLOWSKULL
  li a3, TXT_NEED_YELLOW_KEY_FOR_SWITCH
4: call p3_havekey
  beqz a0, 90f
5: mv a0, s0
  mv a1, s1
  call EV_DoDoor
  FLEAVE 2
90: li a0, 0
  FLEAVE 2

# EV_DoDoor(line, type) -> 1 if a door started in a tagged sector
.globl EV_DoDoor
EV_DoDoor:
  FENTER 6
  mv s0, a0
  mv s1, a1
  li s2, -1
  li s3, 0
1: mv a0, s0
  mv a1, s2
  call P_FindSectorFromLineTag
  bltz a0, 9f
  mv s2, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s2, 7
  add s4, t0, t1
  ld t0, SEC_SPECIALDATA(s4)
  bnez t0, 1b
  li s3, 1
  li a0, SIZEOF_DOOR
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sd s5, SEC_SPECIALDATA(s4)
  la t0, T_VerticalDoor
  sd t0, TH_FUNC(s5)
  sd s4, DR_SECTOR(s5)
  sw s1, DR_TYPE(s5)
  li t0, VDOORWAIT
  sw t0, DR_TOPWAIT(s5)
  li t0, VDOORSPEED
  sw t0, DR_SPEED(s5)
  li t0, 7
  beq s1, t0, 17f
  li t0, 2
  beq s1, t0, 12f
  li t0, 1
  beq s1, t0, 11f
  li t0, 5
  beq s1, t0, 15f
  li t0, 6
  beq s1, t0, 15f
  li t0, 0
  beq s1, t0, 10f
  li t0, 3
  beq s1, t0, 10f
  j 1b
17: # fast close and stay
  mv a0, s4
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s5)
  li t0, -1
  sw t0, DR_DIRECTION(s5)
  li t0, VDOORSPEED*4
  sw t0, DR_SPEED(s5)
  mv a0, s4
  li a1, SFX_BDCLS
  call p3_soundsec
  j 1b
12: # close and stay
  mv a0, s4
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s5)
  li t0, -1
  sw t0, DR_DIRECTION(s5)
  mv a0, s4
  li a1, SFX_DORCLS
  call p3_soundsec
  j 1b
11: # close, wait, open
  lw t0, SEC_CEILINGHEIGHT(s4)
  sw t0, DR_TOPHEIGHT(s5)
  li t0, -1
  sw t0, DR_DIRECTION(s5)
  mv a0, s4
  li a1, SFX_DORCLS
  call p3_soundsec
  j 1b
15: # fast open (and close)
  li t0, 1
  sw t0, DR_DIRECTION(s5)
  li t0, VDOORSPEED*4
  sw t0, DR_SPEED(s5)
  mv a0, s4
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s5)
  lw t0, SEC_CEILINGHEIGHT(s4)
  beq a0, t0, 1b
  mv a0, s4
  li a1, SFX_BDOPN
  call p3_soundsec
  j 1b
10: # open (and close)
  li t0, 1
  sw t0, DR_DIRECTION(s5)
  mv a0, s4
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s5)
  lw t0, SEC_CEILINGHEIGHT(s4)
  beq a0, t0, 1b
  mv a0, s4
  li a1, SFX_DOROPN
  call p3_soundsec
  j 1b
9: mv a0, s3
  FLEAVE 6

# T_VerticalDoor(door)
.globl T_VerticalDoor
T_VerticalDoor:
  FENTER 3
  mv s0, a0
  ld s1, DR_SECTOR(s0)
  lw s2, DR_TYPE(s0)
  lw t0, DR_DIRECTION(s0)
  beqz t0, 20f
  li t1, 2
  beq t0, t1, 30f
  li t1, -1
  beq t0, t1, 40f
  li t1, 1
  beq t0, t1, 50f
  j 99f
20: # waiting
  lw t1, DR_TOPCOUNTDOWN(s0)
  addiw t1, t1, -1
  sw t1, DR_TOPCOUNTDOWN(s0)
  bnez t1, 99f
  li t2, 5
  beq s2, t2, 21f
  beqz s2, 22f
  li t2, 1
  beq s2, t2, 23f
  j 99f
21: li t0, -1
  sw t0, DR_DIRECTION(s0)
  li a1, SFX_BDCLS
  j 98f
22: li t0, -1
  sw t0, DR_DIRECTION(s0)
  li a1, SFX_DORCLS
  j 98f
23: li t0, 1
  sw t0, DR_DIRECTION(s0)
  li a1, SFX_DOROPN
  j 98f
30: # first wait
  lw t1, DR_TOPCOUNTDOWN(s0)
  addiw t1, t1, -1
  sw t1, DR_TOPCOUNTDOWN(s0)
  bnez t1, 99f
  li t2, 4
  bne s2, t2, 99f
  li t0, 1
  sw t0, DR_DIRECTION(s0)
  sw zero, DR_TYPE(s0)
  li a1, SFX_DOROPN
  j 98f
40: # closing
  mv a0, s1
  lw a1, DR_SPEED(s0)
  lw a2, SEC_FLOORHEIGHT(s1)
  li a3, 0
  li a4, 1
  li a5, -1
  call T_MovePlane
  li t0, 2
  beq a0, t0, 41f
  li t0, 1
  bne a0, t0, 99f
  # blocked
  li t0, 7
  beq s2, t0, 99f
  li t0, 2
  beq s2, t0, 99f
  li t0, 1
  sw t0, DR_DIRECTION(s0)
  li a1, SFX_DOROPN
  j 98f
41: li t0, 5
  beq s2, t0, 42f
  li t0, 7
  beq s2, t0, 42f
  beqz s2, 43f
  li t0, 2
  beq s2, t0, 43f
  li t0, 1
  bne s2, t0, 99f
  sw zero, DR_DIRECTION(s0)
  li t0, 35*30
  sw t0, DR_TOPCOUNTDOWN(s0)
  j 99f
42: sd zero, SEC_SPECIALDATA(s1)
  mv a0, s0
  call P_RemoveThinker
  li a1, SFX_BDCLS
  j 98f
43: sd zero, SEC_SPECIALDATA(s1)
  mv a0, s0
  call P_RemoveThinker
  j 99f
50: # opening
  mv a0, s1
  lw a1, DR_SPEED(s0)
  lw a2, DR_TOPHEIGHT(s0)
  li a3, 0
  li a4, 1
  li a5, 1
  call T_MovePlane
  li t0, 2
  bne a0, t0, 99f
  li t0, 5
  beq s2, t0, 51f
  beqz s2, 51f
  li t0, 1
  beq s2, t0, 43b
  li t0, 6
  beq s2, t0, 43b
  li t0, 3
  beq s2, t0, 43b
  j 99f
51: sw zero, DR_DIRECTION(s0)
  lw t0, DR_TOPWAIT(s0)
  sw t0, DR_TOPCOUNTDOWN(s0)
  j 99f
98: mv a0, s1
  call p3_soundsec
99: FLEAVE 3

# p3_dirfield(mover) -> address of the value the original reads as a door's direction
p3_dirfield:
  ld t0, TH_FUNC(a0)
  la t1, T_VerticalDoor
  beq t0, t1, 1f
  la t1, T_MoveFloor
  beq t0, t1, 2f
  la t1, T_MoveCeiling
  beq t0, t1, 3f
  la t1, T_PlatRaise
  beq t0, t1, 4f
  bnez t0, 1f
  # paused: a ceiling if it is in the list of ceilings, otherwise a lift
  la t1, activeceilings
  li t2, 30
5: ld t3, 0(t1)
  beq t3, a0, 3f
  addi t1, t1, 8
  addiw t2, t2, -1
  bnez t2, 5b
4: addi a0, a0, PT_WAIT
  ret
3: addi a0, a0, CE_SPEED
  ret
2: addi a0, a0, FL_NEWSPECIAL
  ret
1: addi a0, a0, DR_DIRECTION
  ret

# EV_VerticalDoor(line, thing): direct doors
.globl EV_VerticalDoor
EV_VerticalDoor:
  FENTER 6
  mv s0, a0
  mv s1, a1
  lh s2, LN_SPECIAL(s0)
  ld s3, MO_PLAYER(s1)
  li t0, 26
  beq s2, t0, 1f
  li t0, 32
  beq s2, t0, 1f
  li t0, 27
  beq s2, t0, 2f
  li t0, 34
  beq s2, t0, 2f
  li t0, 28
  beq s2, t0, 3f
  li t0, 33
  beq s2, t0, 3f
  j 5f
1: li a1, IT_BLUECARD
  li a2, IT_BLUESKULL
  li a3, TXT_NEED_BLUE_KEY_FOR_DOOR
  j 4f
2: li a1, IT_YELLOWCARD
  li a2, IT_YELLOWSKULL
  li a3, TXT_NEED_YELLOW_KEY_FOR_DOOR
  j 4f
3: li a1, IT_REDCARD
  li a2, IT_REDSKULL
  li a3, TXT_NEED_RED_KEY_FOR_DOOR
4: beqz s3, 99f
  mv a0, s3
  call p3_havekey
  beqz a0, 99f
5: lw t0, LN_SIDENUM1(s0)
  li t1, -1
  beq t0, t1, 98f
  la t1, sides
  ld t1, 0(t1)
  slli t0, t0, 5
  add t1, t1, t0
  ld s4, SD_SECTOR(t1)
  ld s5, SEC_SPECIALDATA(s4)
  beqz s5, 10f
  li t0, 1
  beq s2, t0, 6f
  li t0, 26
  beq s2, t0, 6f
  li t0, 27
  beq s2, t0, 6f
  li t0, 28
  beq s2, t0, 6f
  li t0, 117
  beq s2, t0, 6f
  j 10f
6: mv a0, s5
  call p3_dirfield
  lw t0, 0(a0)
  li t1, -1
  bne t0, t1, 7f
  li t1, 1
  sw t1, 0(a0)
  j 99f
7: beqz s3, 99f
  li t1, -1
  sw t1, 0(a0)
  j 99f
10: # new door
  li a1, SFX_DOROPN
  li t0, 117
  beq s2, t0, 11f
  li t0, 118
  bne s2, t0, 12f
11: li a1, SFX_BDOPN
12: mv a0, s4
  call p3_soundsec
  li a0, SIZEOF_DOOR
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sd s5, SEC_SPECIALDATA(s4)
  la t0, T_VerticalDoor
  sd t0, TH_FUNC(s5)
  sd s4, DR_SECTOR(s5)
  li t0, 1
  sw t0, DR_DIRECTION(s5)
  li t0, VDOORSPEED
  sw t0, DR_SPEED(s5)
  li t0, VDOORWAIT
  sw t0, DR_TOPWAIT(s5)
  li t0, 117
  beq s2, t0, 13f
  li t0, 118
  beq s2, t0, 14f
  li t0, 31
  blt s2, t0, 15f
  li t0, 34
  bgt s2, t0, 15f
  li t0, 3                  # 31..34: open and stay, once
  sw t0, DR_TYPE(s5)
  sh zero, LN_SPECIAL(s0)
  j 15f
13: li t0, 5
  sw t0, DR_TYPE(s5)
  li t0, VDOORSPEED*4
  sw t0, DR_SPEED(s5)
  j 15f
14: li t0, 6
  sw t0, DR_TYPE(s5)
  li t0, VDOORSPEED*4
  sw t0, DR_SPEED(s5)
  sh zero, LN_SPECIAL(s0)
15: mv a0, s4
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s5)
99: FLEAVE 6
98: FATAL "EV_VerticalDoor: DR special type on 1-sided linedef"

# P_SpawnDoorCloseIn30(sector)
.globl P_SpawnDoorCloseIn30
P_SpawnDoorCloseIn30:
  FENTER 2
  mv s0, a0
  li a0, SIZEOF_DOOR
  call Z_LevelAlloc
  mv s1, a0
  call P_AddThinker
  sd s1, SEC_SPECIALDATA(s0)
  sh zero, SEC_SPECIAL(s0)
  la t0, T_VerticalDoor
  sd t0, TH_FUNC(s1)
  sd s0, DR_SECTOR(s1)
  sw zero, DR_DIRECTION(s1)
  sw zero, DR_TYPE(s1)
  li t0, VDOORSPEED
  sw t0, DR_SPEED(s1)
  li t0, 30*35
  sw t0, DR_TOPCOUNTDOWN(s1)
  FLEAVE 2

# P_SpawnDoorRaiseIn5Mins(sector, secnum)
.globl P_SpawnDoorRaiseIn5Mins
P_SpawnDoorRaiseIn5Mins:
  FENTER 2
  mv s0, a0
  li a0, SIZEOF_DOOR
  call Z_LevelAlloc
  mv s1, a0
  call P_AddThinker
  sd s1, SEC_SPECIALDATA(s0)
  sh zero, SEC_SPECIAL(s0)
  la t0, T_VerticalDoor
  sd t0, TH_FUNC(s1)
  sd s0, DR_SECTOR(s1)
  li t0, 2
  sw t0, DR_DIRECTION(s1)
  li t0, 4
  sw t0, DR_TYPE(s1)
  li t0, VDOORSPEED
  sw t0, DR_SPEED(s1)
  mv a0, s0
  call P_FindLowestCeilingSurrounding
  li t0, 4*FRACUNIT
  subw a0, a0, t0
  sw a0, DR_TOPHEIGHT(s1)
  li t0, VDOORWAIT
  sw t0, DR_TOPWAIT(s1)
  li t0, 5*60*35
  sw t0, DR_TOPCOUNTDOWN(s1)
  FLEAVE 2
