# p_floor.s - P3: moving planes, floors, stairs (spec 08 §5.1, §6)
.include "defs.inc"

.equ FLOORSPEED, FRACUNIT

.section .text

# T_MovePlane(sector, speed, dest, crush, floorOrCeiling, direction)
#   -> 0 moved, 1 blocked (crushed), 2 arrived (pastdest)
.globl T_MovePlane
T_MovePlane:
  FENTER 6
  mv s0, a0
  mv s1, a1
  mv s2, a2
  mv s3, a3
  slli s4, a4, 2
  add s4, s4, s0            # address of the height (floor or ceiling)
  li t0, 1
  beq a5, t0, 20f
  li t0, -1
  bne a5, t0, 90f
  # going down
  lw s5, 0(s4)
  subw t1, s5, s1
  bge t1, s2, 10f
  sw s2, 0(s4)              # last step
  j 30f
10: sw t1, 0(s4)
  mv a0, s0
  mv a1, s3
  call P_ChangeSector
  beqz a0, 90f
  beq s4, s0, 40f           # floor going down: back
  j 35f                     # ceiling going down
20: # going up
  lw s5, 0(s4)
  addw t1, s5, s1
  ble t1, s2, 21f
  sw s2, 0(s4)              # last step
  j 30f
21: sw t1, 0(s4)
  mv a0, s0
  mv a1, s3
  call P_ChangeSector
  beqz a0, 90f
  bne s4, s0, 90f           # ceiling going up: stays, moved
35: li t0, 1
  beq s3, t0, 45f           # crushing exactly 1: the new height stays
40: sw s5, 0(s4)
  mv a0, s0
  mv a1, s3
  call P_ChangeSector
45: li a0, 1
  FLEAVE 6
30: mv a0, s0
  mv a1, s3
  call P_ChangeSector
  beqz a0, 31f
  sw s5, 0(s4)
  mv a0, s0
  mv a1, s3
  call P_ChangeSector
31: li a0, 2
  FLEAVE 6
90: li a0, 0
  FLEAVE 6

# T_MoveFloor(floor)
.globl T_MoveFloor
T_MoveFloor:
  FENTER 3
  mv s0, a0
  ld s1, FL_SECTOR(s0)
  mv a0, s1
  lw a1, FL_SPEED(s0)
  lw a2, FL_FLOORDESTHEIGHT(s0)
  lw a3, FL_CRUSH(s0)
  li a4, 0
  lw a5, FL_DIRECTION(s0)
  call T_MovePlane
  mv s2, a0
  la t0, leveltime
  lw t0, 0(t0)
  andi t0, t0, 7
  bnez t0, 1f
  addi a0, s1, SEC_SOUNDORG
  li a1, SFX_STNMOV
  call S_StartSound
1: li t0, 2
  bne s2, t0, 9f
  sd zero, SEC_SPECIALDATA(s1)
  lw t0, FL_DIRECTION(s0)
  lw t1, FL_TYPE(s0)
  li t2, 1
  bne t0, t2, 2f
  li t2, 11
  beq t1, t2, 3f
  j 4f
2: li t2, -1
  bne t0, t2, 4f
  li t2, 6
  bne t1, t2, 4f
3: lw t0, FL_NEWSPECIAL(s0)
  sh t0, SEC_SPECIAL(s1)
  lw t0, FL_TEXTURE(s0)
  sw t0, SEC_FLOORPIC(s1)
4: mv a0, s0
  call P_RemoveThinker
  addi a0, s1, SEC_SOUNDORG
  li a1, SFX_PSTOP
  call S_StartSound
9: FLEAVE 3

# p3_newfloor(sector) -> new floor mover, attached, thinker T_MoveFloor
p3_newfloor:
  FENTER 2
  mv s0, a0
  li a0, SIZEOF_FLOORMOVE
  call Z_LevelAlloc
  mv s1, a0
  call P_AddThinker
  sd s1, SEC_SPECIALDATA(s0)
  la t0, T_MoveFloor
  sd t0, TH_FUNC(s1)
  sd s0, FL_SECTOR(s1)
  mv a0, s1
  FLEAVE 2

# EV_DoFloor(line, floortype) -> started
.globl EV_DoFloor
EV_DoFloor:
  FENTER 10
  mv s0, a0
  mv s1, a1
  li s2, -1
  li s3, 0
1: mv a0, s0
  mv a1, s2
  call P_FindSectorFromLineTag
  bltz a0, 99f
  mv s2, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s2, 7
  add s4, t0, t1
  ld t0, SEC_SPECIALDATA(s4)
  bnez t0, 1b
  li s3, 1
  mv a0, s4
  call p3_newfloor
  mv s5, a0
  sw s1, FL_TYPE(s5)
  sw zero, FL_CRUSH(s5)
  li t0, FLOORSPEED
  sw t0, FL_SPEED(s5)
  li t0, 1
  sw t0, FL_DIRECTION(s5)
  li t0, 12
  bgtu s1, t0, 1b
  slli t0, s1, 3
  la t1, 2f
  add t0, t0, t1
  ld t0, 0(t0)
  jr t0
.section .rodata
.balign 8
2: .dword 10f, 11f, 12f, 13f, 14f, 15f, 16f, 17f, 18f, 13f, 20f, 1b, 22f
.section .text
10: # lower to highest
  li t0, -1
  sw t0, FL_DIRECTION(s5)
  mv a0, s4
  call P_FindHighestFloorSurrounding
  sw a0, FL_FLOORDESTHEIGHT(s5)
  j 1b
11: # lower to lowest
  li t0, -1
  sw t0, FL_DIRECTION(s5)
  mv a0, s4
  call P_FindLowestFloorSurrounding
  sw a0, FL_FLOORDESTHEIGHT(s5)
  j 1b
12: # turbo lower
  li t0, -1
  sw t0, FL_DIRECTION(s5)
  li t0, FLOORSPEED*4
  sw t0, FL_SPEED(s5)
  mv a0, s4
  call P_FindHighestFloorSurrounding
  lw t0, SEC_FLOORHEIGHT(s4)
  beq a0, t0, 121f
  li t0, 8*FRACUNIT
  addw a0, a0, t0
121: sw a0, FL_FLOORDESTHEIGHT(s5)
  j 1b
13: # raise to ceiling (9: crushing, 8 units lower)
  mv a0, s4
  call P_FindLowestCeilingSurrounding
  lw t0, SEC_CEILINGHEIGHT(s4)
  ble a0, t0, 131f
  mv a0, t0
131: li t0, 9
  bne s1, t0, 132f
  li t0, 1
  sw t0, FL_CRUSH(s5)
  li t0, 8*FRACUNIT
  subw a0, a0, t0
132: sw a0, FL_FLOORDESTHEIGHT(s5)
  j 1b
20: # turbo raise to next floor
  li t0, FLOORSPEED*4
  sw t0, FL_SPEED(s5)
14: # raise to next floor
  mv a0, s4
  lw a1, SEC_FLOORHEIGHT(s4)
  call P_FindNextHighestFloor
  sw a0, FL_FLOORDESTHEIGHT(s5)
  j 1b
17: # raise by 24
  li t1, 24*FRACUNIT
  j 171f
22: # raise by 512
  li t1, 512*FRACUNIT
171: lw t0, SEC_FLOORHEIGHT(s4)
  addw t0, t0, t1
  sw t0, FL_FLOORDESTHEIGHT(s5)
  j 1b
18: # raise by 24 and change
  lw t0, SEC_FLOORHEIGHT(s4)
  li t1, 24*FRACUNIT
  addw t0, t0, t1
  sw t0, FL_FLOORDESTHEIGHT(s5)
  ld t1, LN_FRONTSECTOR(s0)
  lw t2, SEC_FLOORPIC(t1)
  sw t2, SEC_FLOORPIC(s4)
  lh t2, SEC_SPECIAL(t1)
  sh t2, SEC_SPECIAL(s4)
  j 1b
15: # raise by shortest lower texture
  li s6, MAXINT
  lw s7, SEC_LINECOUNT(s4)
  ld s8, SEC_LINES(s4)
  la t0, sides
  ld s9, 0(t0)
  la t0, textureheight
  ld t6, 0(t0)
151: blez s7, 159f
  ld t0, 0(s8)
  lh t1, LN_FLAGS(t0)
  andi t1, t1, ML_TWOSIDED
  beqz t1, 158f
  lw t1, LN_SIDENUM0(t0)
  bltz t1, 152f
  slli t1, t1, 5
  add t1, t1, s9
  lw t2, SD_BOTTOMTEXTURE(t1)
  bltz t2, 152f
  slli t2, t2, 2
  add t2, t2, t6
  lw t2, 0(t2)
  bge t2, s6, 152f
  mv s6, t2
152: lw t1, LN_SIDENUM1(t0)
  bltz t1, 158f
  slli t1, t1, 5
  add t1, t1, s9
  lw t2, SD_BOTTOMTEXTURE(t1)
  bltz t2, 158f
  slli t2, t2, 2
  add t2, t2, t6
  lw t2, 0(t2)
  bge t2, s6, 158f
  mv s6, t2
158: addi s8, s8, 8
  addiw s7, s7, -1
  j 151b
159: lw t0, SEC_FLOORHEIGHT(s4)
  addw t0, t0, s6
  sw t0, FL_FLOORDESTHEIGHT(s5)
  j 1b
16: # lower to lowest and change (decision 32)
  li t0, -1
  sw t0, FL_DIRECTION(s5)
  mv a0, s4
  call P_FindLowestFloorSurrounding
  sw a0, FL_FLOORDESTHEIGHT(s5)
  mv s9, a0
  lw t0, SEC_FLOORPIC(s4)
  sw t0, FL_TEXTURE(s5)
  # end of all line lists = last sector's lines + linecount
  la t0, numsectors
  lw t0, 0(t0)
  addiw t0, t0, -1
  slli t0, t0, 7
  la t1, sectors
  ld t1, 0(t1)
  add t0, t0, t1
  lw t1, SEC_LINECOUNT(t0)
  ld s8, SEC_LINES(t0)
  slli t1, t1, 3
  add s8, s8, t1            # s8 = end pointer
  ld s6, SEC_LINES(s4)      # s6 = current pointer (moving sector's list, index i)
  lw s7, SEC_LINECOUNT(s4)  # s7 = remaining count before the limit
  la t0, sides
  ld t5, 0(t0)
161: blez s7, 1b
  bgeu s6, s8, 1b
  ld t0, 0(s6)
  lh t1, LN_FLAGS(t0)
  andi t1, t1, ML_TWOSIDED
  beqz t1, 168f
  lw t1, LN_SIDENUM0(t0)
  slli t1, t1, 5
  add t1, t1, t5
  ld t2, SD_SECTOR(t1)      # sector of side 0
  bne t2, s4, 162f
  lw t1, LN_SIDENUM1(t0)
  bltz t1, 168f
  slli t1, t1, 5
  add t1, t1, t5
  ld t2, SD_SECTOR(t1)      # sector of side 1
162: # the limit is now this sector's number of lines (counted from the first)
  ld t3, SEC_LINES(s4)
  sub t3, s6, t3
  srai t3, t3, 3            # i
  lw t4, SEC_LINECOUNT(t2)
  subw s7, t4, t3           # remaining = linecount - i
  lw t1, SEC_FLOORHEIGHT(t2)
  bne t1, s9, 168f
  lw t1, SEC_FLOORPIC(t2)
  sw t1, FL_TEXTURE(s5)
  lh t1, SEC_SPECIAL(t2)
  sw t1, FL_NEWSPECIAL(s5)
  j 1b
168: addi s6, s6, 8
  addiw s7, s7, -1
  j 161b
99: mv a0, s3
  FLEAVE 10

# p3_stairstep(sector, speed, dest): new step: type 0, direction 1, crushing 10
p3_stairstep:
  FENTER 2
  mv s0, a1
  mv s1, a2
  call p3_newfloor
  sw zero, FL_TYPE(a0)
  li t0, 10
  sw t0, FL_CRUSH(a0)
  li t0, 1
  sw t0, FL_DIRECTION(a0)
  sw s0, FL_SPEED(a0)
  sw s1, FL_FLOORDESTHEIGHT(a0)
  FLEAVE 2

# EV_BuildStairs(line, type) -> started  (type 0 = slow 8, 1 = fast 16)
.globl EV_BuildStairs
EV_BuildStairs:
  FENTER 10
  mv s0, a0
  li s4, FLOORSPEED/4
  li s5, 8*FRACUNIT
  beqz a1, 1f
  li s4, FLOORSPEED*4
  li s5, 16*FRACUNIT
1: li s1, -1
  li s2, 0
2: mv a0, s0
  mv a1, s1
  call P_FindSectorFromLineTag
  bltz a0, 99f
  mv s1, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s1, 7
  add s3, t0, t1
  ld t0, SEC_SPECIALDATA(s3)
  bnez t0, 2b
  li s2, 1
  lw s6, SEC_FLOORHEIGHT(s3)
  addw s6, s6, s5
  lw s7, SEC_FLOORPIC(s3)
  mv a0, s3
  mv a1, s4
  mv a2, s6
  call p3_stairstep
3: li s8, 0                 # line index in the newest step
4: lw t0, SEC_LINECOUNT(s3)
  bge s8, t0, 2b
  ld t0, SEC_LINES(s3)
  slli t1, s8, 3
  add t0, t0, t1
  ld t0, 0(t0)
  addiw s8, s8, 1
  lh t1, LN_FLAGS(t0)
  andi t1, t1, ML_TWOSIDED
  beqz t1, 4b
  ld t1, LN_FRONTSECTOR(t0)
  bne t1, s3, 4b
  ld s9, LN_BACKSECTOR(t0)
  beqz s9, 4b
  lw t1, SEC_FLOORPIC(s9)
  bne t1, s7, 4b
  addw s6, s6, s5
  ld t1, SEC_SPECIALDATA(s9)
  bnez t1, 4b
  mv s3, s9
  la t0, sectors
  ld t0, 0(t0)
  sub t1, s3, t0
  srai s1, t1, 7            # the search for tagged sectors goes on from here
  mv a0, s3
  mv a1, s4
  mv a2, s6
  call p3_stairstep
  j 3b
99: mv a0, s2
  FLEAVE 10
