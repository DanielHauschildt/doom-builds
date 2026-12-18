# p_spec.s - P3: line/sector special utilities, crossing/shooting lines,
# sector specials, animations, scrolling walls, level timer, donut.
# Spec chapter 08.
.include "defs.inc"

# NEXTSEC rd, line, sec, tmp : rd = getNextSector(line, sec) (0 if none)
.macro NEXTSEC rd, ln, sec, tmp
  lh \tmp, LN_FLAGS(\ln)
  andi \tmp, \tmp, ML_TWOSIDED
  li \rd, 0
  beqz \tmp, 9001f
  ld \rd, LN_FRONTSECTOR(\ln)
  bne \rd, \sec, 9001f
  ld \rd, LN_BACKSECTOR(\ln)
9001:
.endm

# private anim_t layout
.equ AN_IST, 0
.equ AN_PIC, 4
.equ AN_BASE, 8
.equ AN_NUM, 12
.equ AN_SPEED, 16
.equ SIZEOF_ANIM, 20
.equ MAXANIMS, 32
.equ MAXLINEANIMS, 64

.section .bss
.balign 8
.globl levelTimer
levelTimer: .word 0
.globl levelTimeCount
levelTimeCount: .word 0
.globl p3_side
p3_side: .word 0
.word 0
.globl p3_thing
p3_thing: .dword 0
p3_numanims: .word 0
p3_numlinespecials: .word 0
.balign 8
p3_anims: .space SIZEOF_ANIM*MAXANIMS
.balign 8
p3_linespeciallist: .space 8*MAXLINEANIMS

.section .rodata
p3_str_timer: .asciz "-timer"
p3_str_avg: .asciz "-avg"
p3_str_badanim: .asciz "P_InitPicAnims: bad cycling flat %s - %s"
p3_str_unkspecial: .asciz "P_PlayerInSpecialSector: unknown special %d"
.balign 8
# crossing table: .half special, flags (1 = once, 2 = not for players), arg1, arg2; .dword function
.macro XENT sp, fl, a1, a2, fn
  .half \sp, \fl, \a1, \a2
  .dword \fn
.endm
p3_crosstab:
  XENT 2, 1, 3, 0, EV_DoDoor
  XENT 3, 1, 2, 0, EV_DoDoor
  XENT 4, 1, 0, 0, EV_DoDoor
  XENT 5, 1, 3, 0, EV_DoFloor
  XENT 6, 1, 4, 0, EV_DoCeiling
  XENT 8, 1, 0, 0, EV_BuildStairs
  XENT 10, 1, 1, 0, EV_DoPlat
  XENT 12, 1, 0, 0, EV_LightTurnOn
  XENT 13, 1, 255, 0, EV_LightTurnOn
  XENT 16, 1, 1, 0, EV_DoDoor
  XENT 17, 1, 0, 0, EV_StartLightStrobing
  XENT 19, 1, 0, 0, EV_DoFloor
  XENT 22, 1, 3, 0, EV_DoPlat
  XENT 25, 1, 3, 0, EV_DoCeiling
  XENT 30, 1, 5, 0, EV_DoFloor
  XENT 35, 1, 35, 0, EV_LightTurnOn
  XENT 36, 1, 2, 0, EV_DoFloor
  XENT 37, 1, 6, 0, EV_DoFloor
  XENT 38, 1, 1, 0, EV_DoFloor
  XENT 39, 1, 0, 0, p3_tele
  XENT 40, 1, 0, 0, p3_cross40
  XENT 44, 1, 2, 0, EV_DoCeiling
  XENT 52, 0, 0, 0, G_ExitLevel
  XENT 53, 1, 0, 0, EV_DoPlat
  XENT 54, 1, 0, 0, EV_StopPlat
  XENT 56, 1, 9, 0, EV_DoFloor
  XENT 57, 1, 0, 0, EV_CeilingCrushStop
  XENT 58, 1, 7, 0, EV_DoFloor
  XENT 59, 1, 8, 0, EV_DoFloor
  XENT 100, 1, 1, 0, EV_BuildStairs
  XENT 104, 1, 0, 0, EV_TurnTagLightsOff
  XENT 108, 1, 5, 0, EV_DoDoor
  XENT 109, 1, 6, 0, EV_DoDoor
  XENT 110, 1, 7, 0, EV_DoDoor
  XENT 119, 1, 4, 0, EV_DoFloor
  XENT 121, 1, 4, 0, EV_DoPlat
  XENT 124, 0, 0, 0, G_SecretExitLevel
  XENT 125, 3, 0, 0, p3_tele
  XENT 130, 1, 10, 0, EV_DoFloor
  XENT 141, 1, 5, 0, EV_DoCeiling
  XENT 72, 0, 2, 0, EV_DoCeiling
  XENT 73, 0, 3, 0, EV_DoCeiling
  XENT 74, 0, 0, 0, EV_CeilingCrushStop
  XENT 75, 0, 2, 0, EV_DoDoor
  XENT 76, 0, 1, 0, EV_DoDoor
  XENT 77, 0, 4, 0, EV_DoCeiling
  XENT 79, 0, 35, 0, EV_LightTurnOn
  XENT 80, 0, 0, 0, EV_LightTurnOn
  XENT 81, 0, 255, 0, EV_LightTurnOn
  XENT 82, 0, 1, 0, EV_DoFloor
  XENT 83, 0, 0, 0, EV_DoFloor
  XENT 84, 0, 6, 0, EV_DoFloor
  XENT 86, 0, 3, 0, EV_DoDoor
  XENT 87, 0, 0, 0, EV_DoPlat
  XENT 88, 0, 1, 0, EV_DoPlat
  XENT 89, 0, 0, 0, EV_StopPlat
  XENT 90, 0, 0, 0, EV_DoDoor
  XENT 91, 0, 3, 0, EV_DoFloor
  XENT 92, 0, 7, 0, EV_DoFloor
  XENT 93, 0, 8, 0, EV_DoFloor
  XENT 94, 0, 9, 0, EV_DoFloor
  XENT 95, 0, 3, 0, EV_DoPlat
  XENT 96, 0, 5, 0, EV_DoFloor
  XENT 97, 0, 0, 0, p3_tele
  XENT 98, 0, 2, 0, EV_DoFloor
  XENT 105, 0, 5, 0, EV_DoDoor
  XENT 106, 0, 6, 0, EV_DoDoor
  XENT 107, 0, 7, 0, EV_DoDoor
  XENT 120, 0, 4, 0, EV_DoPlat
  XENT 126, 2, 0, 0, p3_tele
  XENT 128, 0, 4, 0, EV_DoFloor
  XENT 129, 0, 10, 0, EV_DoFloor
  XENT 0, 0, 0, 0, 0

.section .text

# ------------------------------------------------------------------ utilities
# getSide(sectornum, linenum, side) -> side pointer
.globl getSide
getSide:
  la t0, sectors
  ld t0, 0(t0)
  slli t1, a0, 7
  add t0, t0, t1
  ld t0, SEC_LINES(t0)
  slli t1, a1, 3
  add t0, t0, t1
  ld t0, 0(t0)
  slli t1, a2, 2
  add t0, t0, t1
  lw t1, LN_SIDENUM0(t0)
  la t2, sides
  ld t2, 0(t2)
  slli t1, t1, 5
  add a0, t2, t1
  ret

# getSector(sectornum, linenum, side) -> sector pointer
.globl getSector
getSector:
  addi sp, sp, -16
  sd ra, 0(sp)
  call getSide
  ld a0, SD_SECTOR(a0)
  ld ra, 0(sp)
  addi sp, sp, 16
  ret

# twoSided(sectornum, linenum) -> flag (nonzero if the line is two-sided)
.globl twoSided
twoSided:
  la t0, sectors
  ld t0, 0(t0)
  slli t1, a0, 7
  add t0, t0, t1
  ld t0, SEC_LINES(t0)
  slli t1, a1, 3
  add t0, t0, t1
  ld t0, 0(t0)
  lh a0, LN_FLAGS(t0)
  andi a0, a0, ML_TWOSIDED
  ret

# getNextSector(line, sec) -> sector or 0
.globl getNextSector
getNextSector:
  NEXTSEC t0, a0, a1, t1
  mv a0, t0
  ret

# P_FindLowestFloorSurrounding(sec) -> height
.globl P_FindLowestFloorSurrounding
P_FindLowestFloorSurrounding:
  lw a1, SEC_FLOORHEIGHT(a0)
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lw t1, SEC_FLOORHEIGHT(t6)
  bge t1, a1, 3f
  mv a1, t1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a1
  ret

# P_FindHighestFloorSurrounding(sec) -> height (at least -500 units)
.globl P_FindHighestFloorSurrounding
P_FindHighestFloorSurrounding:
  li a1, -500*FRACUNIT
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lw t1, SEC_FLOORHEIGHT(t6)
  ble t1, a1, 3f
  mv a1, t1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a1
  ret

# P_FindNextHighestFloor(sec, currentheight) -> height (spec 08 §0.2, decision 9)
.globl P_FindNextHighestFloor
P_FindNextHighestFloor:
  mv t2, a1                 # limit
  li a2, 0                  # count collected
  mv a3, a1                 # minimum collected (or current height)
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lw t1, SEC_FLOORHEIGHT(t6)
  ble t1, t2, 3f
  li t0, 22
  beq a2, t0, 8f
  li t0, 21
  bne a2, t0, 4f
  mv t2, t1
4: beqz a2, 5f
  bge t1, a3, 6f
5: mv a3, t1
6: addiw a2, a2, 1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a3
  ret
8: FATAL "Sector with more than 22 adjoining sectors"

# P_FindLowestCeilingSurrounding(sec) -> height (MAXINT without neighbor)
.globl P_FindLowestCeilingSurrounding
P_FindLowestCeilingSurrounding:
  li a1, MAXINT
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lw t1, SEC_CEILINGHEIGHT(t6)
  bge t1, a1, 3f
  mv a1, t1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a1
  ret

# P_FindHighestCeilingSurrounding(sec) -> height (at least 0)
.globl P_FindHighestCeilingSurrounding
P_FindHighestCeilingSurrounding:
  li a1, 0
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lw t1, SEC_CEILINGHEIGHT(t6)
  ble t1, a1, 3f
  mv a1, t1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a1
  ret

# P_FindMinSurroundingLight(sector, max) -> light
.globl P_FindMinSurroundingLight
P_FindMinSurroundingLight:
  lw t3, SEC_LINECOUNT(a0)
  ld t4, SEC_LINES(a0)
1: blez t3, 2f
  ld t5, 0(t4)
  NEXTSEC t6, t5, a0, t0
  beqz t6, 3f
  lh t1, SEC_LIGHTLEVEL(t6)
  bge t1, a1, 3f
  mv a1, t1
3: addi t4, t4, 8
  addiw t3, t3, -1
  j 1b
2: mv a0, a1
  ret

# P_FindSectorFromLineTag(line, start) -> next sector number > start with the line's tag, or -1
.globl P_FindSectorFromLineTag
P_FindSectorFromLineTag:
  lh t0, LN_TAG(a0)
  la t1, sectors
  ld t1, 0(t1)
  la t2, numsectors
  lw t2, 0(t2)
  addiw a1, a1, 1
  slli t4, a1, 7
  add t1, t1, t4
1: bge a1, t2, 2f
  lh t5, SEC_TAG(t1)
  beq t5, t0, 3f
  addiw a1, a1, 1
  addi t1, t1, SIZEOF_SECTOR
  j 1b
2: li a0, -1
  ret
3: mv a0, a1
  ret

# ------------------------------------------------------------------ animations
# P_InitPicAnims: build the animation list from `animdefs`
.globl P_InitPicAnims
P_InitPicAnims:
  FENTER 4
  la s0, animdefs
  la s1, p3_anims
  li s2, 0
1: lw t0, 0(s0)
  li t1, -1
  beq t0, t1, 9f
  li t1, MAXANIMS
  bge s2, t1, 9f
  beqz t0, 3f
  addi a0, s0, 13
  call R_CheckTextureNumForName
  li t1, -1
  beq a0, t1, 8f
  addi a0, s0, 4
  call R_TextureNumForName
  sw a0, AN_PIC(s1)
  addi a0, s0, 13
  call R_TextureNumForName
  sw a0, AN_BASE(s1)
  j 4f
3: addi a0, s0, 13
  call W_CheckNumForName
  li t1, -1
  beq a0, t1, 8f
  addi a0, s0, 4
  call R_FlatNumForName
  sw a0, AN_PIC(s1)
  addi a0, s0, 13
  call R_FlatNumForName
  sw a0, AN_BASE(s1)
4: lw t0, 0(s0)
  sw t0, AN_IST(s1)
  lw t1, AN_PIC(s1)
  lw t2, AN_BASE(s1)
  subw t3, t1, t2
  addiw t3, t3, 1
  sw t3, AN_NUM(s1)
  li t4, 2
  blt t3, t4, 7f
  li t0, 8
  sw t0, AN_SPEED(s1)
  addi s1, s1, SIZEOF_ANIM
  addiw s2, s2, 1
8: addi s0, s0, 24
  j 1b
7: la a0, p3_str_badanim
  addi a1, s0, 13
  addi a2, s0, 4
  call I_Error
9: la t0, p3_numanims
  sw s2, 0(t0)
  FLEAVE 4

# ------------------------------------------------------------------ crossing
# wrappers for the crossing table
p3_tele:
  la t0, p3_side
  lw a1, 0(t0)
  la t0, p3_thing
  ld a2, 0(t0)
  tail EV_Teleport

p3_cross40:
  FENTER 1
  mv s0, a0
  li a1, 1
  call EV_DoCeiling
  mv a0, s0
  li a1, 1
  call EV_DoFloor
  FLEAVE 1

# P_CrossSpecialLine(line, side, thing)
.globl P_CrossSpecialLine
P_CrossSpecialLine:
  FENTER 3
  mv s0, a0
  la t0, p3_side
  sw a1, 0(t0)
  la t0, p3_thing
  sd a2, 0(t0)
  lh s1, LN_SPECIAL(s0)
  beqz s1, 9f
  ld t0, MO_PLAYER(a2)
  seqz s2, t0               # s2 = 1 if not a player's body
  bnez t0, 5f
  lw t1, MO_TYPE(a2)
  addiw t2, t1, -MT_TROOPSHOT   # MT_TROOPSHOT..MT_BFG are 31..35
  li t3, MT_BFG - MT_TROOPSHOT + 1
  bltu t2, t3, 9f
  li t2, MT_BRUISERSHOT
  beq t1, t2, 9f
  li t2, 4
  beq s1, t2, 5f
  li t2, 10
  beq s1, t2, 5f
  li t2, 88
  beq s1, t2, 5f
  li t2, 39
  beq s1, t2, 5f
  li t2, 97
  beq s1, t2, 5f
  li t2, 125
  beq s1, t2, 5f
  li t2, 126
  beq s1, t2, 5f
  j 9f
5: la t0, p3_crosstab
1: lh t1, 0(t0)
  beqz t1, 9f
  beq t1, s1, 2f
  addi t0, t0, 16
  j 1b
2: lh t2, 2(t0)
  andi t3, t2, 2
  beqz t3, 3f
  beqz s2, 9f               # monsters only
3: mv s1, t2
  lh a1, 4(t0)
  lh a2, 6(t0)
  ld t3, 8(t0)
  mv a0, s0
  jalr t3
  andi t0, s1, 1
  beqz t0, 9f
  sh zero, LN_SPECIAL(s0)
9: FLEAVE 3

# P_ShootSpecialLine(thing, line)
.globl P_ShootSpecialLine
P_ShootSpecialLine:
  FENTER 2
  mv s0, a1
  lh t1, LN_SPECIAL(s0)
  ld t0, MO_PLAYER(a0)
  bnez t0, 1f
  li t2, 46
  bne t1, t2, 9f
1: li t2, 24
  beq t1, t2, 2f
  li t2, 46
  beq t1, t2, 3f
  li t2, 47
  beq t1, t2, 4f
  j 9f
2: mv a0, s0
  li a1, 3                  # raise floor
  call EV_DoFloor
  mv a0, s0
  li a1, 0
  call P_ChangeSwitchTexture
  j 9f
3: mv a0, s0
  li a1, 3                  # open door
  call EV_DoDoor
  mv a0, s0
  li a1, 1
  call P_ChangeSwitchTexture
  j 9f
4: mv a0, s0
  li a1, 3                  # raise to nearest and change
  li a2, 0
  call EV_DoPlat
  mv a0, s0
  li a1, 0
  call P_ChangeSwitchTexture
9: FLEAVE 2

# ------------------------------------------------------------------ player in special sector
# P_PlayerInSpecialSector(player)
.globl P_PlayerInSpecialSector
P_PlayerInSpecialSector:
  FENTER 3
  mv s0, a0
  ld s2, PL_MO(s0)
  ld t0, MO_SUBSECTOR(s2)
  ld s1, SS_SECTOR(t0)
  lw t0, MO_Z(s2)
  lw t1, SEC_FLOORHEIGHT(s1)
  bne t0, t1, 99f
  lh t0, SEC_SPECIAL(s1)
  beqz t0, 99f
  li t1, 5
  beq t0, t1, 5f
  li t1, 7
  beq t0, t1, 7f
  li t1, 4
  beq t0, t1, 4f
  li t1, 16
  beq t0, t1, 4f
  li t1, 9
  beq t0, t1, 9f
  li t1, 11
  beq t0, t1, 11f
  la a0, p3_str_unkspecial
  mv a1, t0
  call I_Error
5: li a3, 10
  j 6f
7: li a3, 5
6: lw t0, PL_POWERS+PW_IRONFEET*4(s0)
  bnez t0, 99f
  j 20f
4: lw t0, PL_POWERS+PW_IRONFEET*4(s0)
  beqz t0, 41f
  call P_Random
  li t1, 5
  bge a0, t1, 99f
41: li a3, 20
20: la t0, leveltime          # damage when leveltime % 32 == 0
  lw t0, 0(t0)
  andi t0, t0, 31
  bnez t0, 99f
  mv a0, s2
  li a1, 0
  li a2, 0
  call P_DamageMobj
  j 99f
9: lw t0, PL_SECRETCOUNT(s0)
  addiw t0, t0, 1
  sw t0, PL_SECRETCOUNT(s0)
  sh zero, SEC_SPECIAL(s1)
  j 99f
11: lw t0, PL_CHEATS(s0)
  andi t0, t0, ~CF_GODMODE
  sw t0, PL_CHEATS(s0)
  la t0, leveltime
  lw t0, 0(t0)
  andi t0, t0, 31
  bnez t0, 12f
  mv a0, s2
  li a1, 0
  li a2, 0
  li a3, 20
  call P_DamageMobj
12: lw t0, PL_HEALTH(s0)
  li t1, 10
  bgt t0, t1, 99f
  call G_ExitLevel
99: FLEAVE 3

# ------------------------------------------------------------------ per-tic update
# P_UpdateSpecials: level timer, animations, scrolling walls, buttons
.globl P_UpdateSpecials
P_UpdateSpecials:
  FENTER 8
  la t0, levelTimer
  lw t0, 0(t0)
  beqz t0, 1f
  la t1, levelTimeCount
  lw t2, 0(t1)
  addiw t2, t2, -1
  sw t2, 0(t1)
  bnez t2, 1f
  call G_ExitLevel
1:
  # animations
  la s0, p3_anims
  la t0, p3_numanims
  lw s1, 0(t0)
  la t0, leveltime
  lw s2, 0(t0)
2: blez s1, 5f
  lw t1, AN_BASE(s0)        # base
  lw t2, AN_NUM(s0)         # numpics
  lw t3, AN_SPEED(s0)
  divw t3, s2, t3           # leveltime / speed
  lw t4, AN_IST(s0)
  la t5, flattranslation
  beqz t4, 3f
  la t5, texturetranslation
3: ld t5, 0(t5)
  mv t6, t1                 # i
  addw a1, t1, t2           # end
4: bge t6, a1, 41f
  addw a2, t3, t6
  remw a2, a2, t2
  addw a2, a2, t1
  slli a3, t6, 2
  add a3, a3, t5
  sw a2, 0(a3)
  addiw t6, t6, 1
  j 4b
41: addi s0, s0, SIZEOF_ANIM
  addiw s1, s1, -1
  j 2b
5:
  # scrolling walls
  la s0, p3_linespeciallist
  la t0, p3_numlinespecials
  lw s1, 0(t0)
  la t0, sides
  ld s3, 0(t0)
6: blez s1, 7f
  ld t0, 0(s0)
  lh t1, LN_SPECIAL(t0)
  li t2, 48
  bne t1, t2, 61f
  lw t1, LN_SIDENUM0(t0)
  slli t1, t1, 5
  add t1, t1, s3
  lw t2, SD_TEXTUREOFFSET(t1)
  li t3, FRACUNIT
  addw t2, t2, t3
  sw t2, SD_TEXTUREOFFSET(t1)
61: addi s0, s0, 8
  addiw s1, s1, -1
  j 6b
7:
  # buttons
  la s0, buttonlist
  li s1, 16
8: lw t0, 16(s0)            # BT_TIMER
  beqz t0, 81f
  addiw t0, t0, -1
  sw t0, 16(s0)
  bnez t0, 81f
  ld t1, 0(s0)              # line
  lw t2, LN_SIDENUM0(t1)
  la t3, sides
  ld t3, 0(t3)
  slli t2, t2, 5
  add t3, t3, t2
  lw t4, 8(s0)              # where = field offset in side_t
  add t3, t3, t4
  lw t5, 12(s0)             # texture
  sw t5, 0(t3)
  addi a0, s0, 24           # the place's own sound origin (x = next place's timer)
  li a1, SFX_SWTCHN
  call S_StartSound
  sd zero, 0(s0)
  sd zero, 8(s0)
  sd zero, 16(s0)
  sd zero, 24(s0)
81: addi s0, s0, 32
  addiw s1, s1, -1
  bnez s1, 8b
  FLEAVE 8

# p3_atoi(str) -> int
p3_atoi:
  li t0, 0
  li t2, 0
  lbu t1, 0(a0)
  li t3, '-'
  bne t1, t3, 1f
  li t2, 1
  addi a0, a0, 1
1: lbu t1, 0(a0)
  addi t1, t1, -'0'
  li t3, 10
  bgeu t1, t3, 2f
  li t3, 10
  mulw t0, t0, t3
  addw t0, t0, t1
  addi a0, a0, 1
  j 1b
2: beqz t2, 3f
  negw t0, t0
3: mv a0, t0
  ret

# ------------------------------------------------------------------ level start
# P_SpawnSpecials
.globl P_SpawnSpecials
P_SpawnSpecials:
  FENTER 4
  # 1. level timer
  la t0, levelTimer
  sw zero, 0(t0)
  la t0, deathmatch
  lw t0, 0(t0)
  beqz t0, 3f
  li s0, 0
  la a0, p3_str_timer
  call M_CheckParm
  beqz a0, 1f
  addiw t1, a0, 1
  la t2, myargc
  lw t2, 0(t2)
  bge t1, t2, 1f
  la t2, myargv
  slli t1, t1, 3
  add t2, t2, t1
  ld a0, 0(t2)
  call p3_atoi
  mv s0, a0
1: la a0, p3_str_avg
  call M_CheckParm
  beqz a0, 2f
  li s0, 20
2: blez s0, 3f
  li t0, 2100
  mulw t0, s0, t0
  la t1, levelTimeCount
  sw t0, 0(t1)
  li t0, 1
  la t1, levelTimer
  sw t0, 0(t1)
3:
  # 2. sectors
  la t0, sectors
  ld s0, 0(t0)
  li s1, 0
  la t0, numsectors
  lw s2, 0(t0)
10: bge s1, s2, 30f
  lh t0, SEC_SPECIAL(s0)
  mv a0, s0
  li t1, 1
  beq t0, t1, 11f
  li t1, 2
  beq t0, t1, 12f
  li t1, 3
  beq t0, t1, 13f
  li t1, 4
  beq t0, t1, 14f
  li t1, 8
  beq t0, t1, 18f
  li t1, 9
  beq t0, t1, 19f
  li t1, 10
  beq t0, t1, 20f
  li t1, 12
  beq t0, t1, 22f
  li t1, 13
  beq t0, t1, 23f
  li t1, 14
  beq t0, t1, 24f
  li t1, 17
  beq t0, t1, 27f
  j 29f
11: call P_SpawnLightFlash
  j 29f
12: li a1, 15
  li a2, 0
  call P_SpawnStrobeFlash
  j 29f
13: li a1, 35
  li a2, 0
  call P_SpawnStrobeFlash
  j 29f
14: li a1, 15
  li a2, 0
  call P_SpawnStrobeFlash
  li t0, 4
  sh t0, SEC_SPECIAL(s0)
  j 29f
18: call P_SpawnGlowingLight
  j 29f
19: la t0, totalsecret
  lw t1, 0(t0)
  addiw t1, t1, 1
  sw t1, 0(t0)
  j 29f
20: call P_SpawnDoorCloseIn30
  j 29f
22: li a1, 35
  li a2, 1
  call P_SpawnStrobeFlash
  j 29f
23: li a1, 15
  li a2, 1
  call P_SpawnStrobeFlash
  j 29f
24: mv a1, s1
  call P_SpawnDoorRaiseIn5Mins
  j 29f
27: call P_SpawnFireFlicker
29: addi s0, s0, SIZEOF_SECTOR
  addiw s1, s1, 1
  j 10b
30:
  # 3. scrolling lines
  la t0, lines
  ld s0, 0(t0)
  la t0, numlines
  lw s1, 0(t0)
  la s2, p3_linespeciallist
  li s3, 0
31: blez s1, 35f
  lh t0, LN_SPECIAL(s0)
  li t1, 48
  bne t0, t1, 32f
  li t1, MAXLINEANIMS
  bge s3, t1, 39f
  slli t1, s3, 3
  add t1, t1, s2
  sd s0, 0(t1)
  addiw s3, s3, 1
32: addi s0, s0, SIZEOF_LINE
  addiw s1, s1, -1
  j 31b
39: FATAL "Too many scrolling wall linedefs"
35: la t0, p3_numlinespecials
  sw s3, 0(t0)
  # 4. clear lists
  la a0, activeceilings
  li a1, 0
  li a2, 30*8
  call memset
  la a0, activeplats
  li a1, 0
  li a2, 30*8
  call memset
  la a0, buttonlist
  li a1, 0
  li a2, 17*32
  call memset
  FLEAVE 4

# ------------------------------------------------------------------ donut
# EV_DoDonut(line) -> started
.globl EV_DoDonut
EV_DoDonut:
  FENTER 8
  mv s0, a0
  li s1, -1
  li s2, 0
1: mv a0, s0
  mv a1, s1
  call P_FindSectorFromLineTag
  bltz a0, 9f
  mv s1, a0
  la t0, sectors
  ld t0, 0(t0)
  slli t1, s1, 7
  add s3, t0, t1            # hole
  ld t0, SEC_SPECIALDATA(s3)
  bnez t0, 1b
  li s2, 1
  ld t0, SEC_LINES(s3)
  ld t0, 0(t0)
  NEXTSEC s4, t0, s3, t1    # ring
  beqz s4, 9f
  lw t3, SEC_LINECOUNT(s4)
  ld t4, SEC_LINES(s4)
2: blez t3, 1b
  ld t5, 0(t4)
  ld t6, LN_BACKSECTOR(t5)
  bne t6, s3, 3f
  addi t4, t4, 8
  addiw t3, t3, -1
  j 2b
3: li s6, 0                 # goal height
  li s7, 22                 # new flat
  beqz t6, 4f
  lw s6, SEC_FLOORHEIGHT(t6)
  lw s7, SEC_FLOORPIC(t6)
4: # ring: rising floor of type 11
  li a0, SIZEOF_FLOORMOVE
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sd s5, SEC_SPECIALDATA(s4)
  la t0, T_MoveFloor
  sd t0, TH_FUNC(s5)
  li t0, 11
  sw t0, FL_TYPE(s5)
  sw zero, FL_CRUSH(s5)
  li t0, 1
  sw t0, FL_DIRECTION(s5)
  sd s4, FL_SECTOR(s5)
  li t0, FRACUNIT/2
  sw t0, FL_SPEED(s5)
  sw s7, FL_TEXTURE(s5)
  sw zero, FL_NEWSPECIAL(s5)
  sw s6, FL_FLOORDESTHEIGHT(s5)
  # hole: lowering floor of type 0
  li a0, SIZEOF_FLOORMOVE
  call Z_LevelAlloc
  mv s5, a0
  call P_AddThinker
  sd s5, SEC_SPECIALDATA(s3)
  la t0, T_MoveFloor
  sd t0, TH_FUNC(s5)
  sw zero, FL_TYPE(s5)
  sw zero, FL_CRUSH(s5)
  li t0, -1
  sw t0, FL_DIRECTION(s5)
  sd s3, FL_SECTOR(s5)
  li t0, FRACUNIT/2
  sw t0, FL_SPEED(s5)
  sw s6, FL_FLOORDESTHEIGHT(s5)
  j 1b
9: mv a0, s2
  FLEAVE 8
