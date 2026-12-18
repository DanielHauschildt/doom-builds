# p_switch.s - P3: switches (texture change, returning buttons) and using lines.
# Spec chapter 08 §1.2, §10.
.include "defs.inc"

# button place layout (32 bytes). The place's sound origin for the return
# sound is the address of its BT_SOUNDORG field: as a pseudo object its x
# (+MO_X = +24) is the next place's BT_TIMER and its y (+28) the next place's
# (always zero) BT_PAD, which emulates the original (spec 08 §10, decision 29).
.equ BT_LINE, 0            # d
.equ BT_WHERE, 8           # w  offset of the texture field in side_t
.equ BT_TEXTURE, 12        # w
.equ BT_TIMER, 16          # w
.equ BT_PAD, 20            # w  always 0
.equ BT_SOUNDORG, 24       # d  sector soundorg of the line's front sector
.equ SIZEOF_BUTTON, 32
.equ MAXBUTTONS, 16
.equ MAXSWITCHES, 64

.section .bss
.balign 8
.globl buttonlist
buttonlist: .space SIZEOF_BUTTON*(MAXBUTTONS+1)   # one extra place that always stays zero
.balign 8
p3_switches: .space 4*(MAXSWITCHES*2+2)
p3_numswitches: .word 0

.section .rodata
.balign 8
# use table: .half special, flags, arg1, arg2; .dword function
# flags: 1 = switch once, 2 = switch again, 4 = always change texture,
#        8 = change texture before the effect, 16 = direct door
.macro UENT sp, fl, a1, a2, fn
  .half \sp, \fl, \a1, \a2
  .dword \fn
.endm
p3_usetab:
  UENT 1, 16, 0, 0, 0
  UENT 26, 16, 0, 0, 0
  UENT 27, 16, 0, 0, 0
  UENT 28, 16, 0, 0, 0
  UENT 31, 16, 0, 0, 0
  UENT 32, 16, 0, 0, 0
  UENT 33, 16, 0, 0, 0
  UENT 34, 16, 0, 0, 0
  UENT 117, 16, 0, 0, 0
  UENT 118, 16, 0, 0, 0
  UENT 7, 1, 0, 0, EV_BuildStairs
  UENT 9, 1, 0, 0, EV_DoDonut
  UENT 11, 1+4+8, 0, 0, G_ExitLevel
  UENT 14, 1, 2, 32, EV_DoPlat
  UENT 15, 1, 2, 24, EV_DoPlat
  UENT 18, 1, 4, 0, EV_DoFloor
  UENT 20, 1, 3, 0, EV_DoPlat
  UENT 21, 1, 1, 0, EV_DoPlat
  UENT 23, 1, 1, 0, EV_DoFloor
  UENT 29, 1, 0, 0, EV_DoDoor
  UENT 41, 1, 0, 0, EV_DoCeiling
  UENT 71, 1, 2, 0, EV_DoFloor
  UENT 49, 1, 3, 0, EV_DoCeiling
  UENT 50, 1, 2, 0, EV_DoDoor
  UENT 51, 1+4+8, 0, 0, G_SecretExitLevel
  UENT 55, 1, 9, 0, EV_DoFloor
  UENT 101, 1, 3, 0, EV_DoFloor
  UENT 102, 1, 0, 0, EV_DoFloor
  UENT 103, 1, 3, 0, EV_DoDoor
  UENT 111, 1, 5, 0, EV_DoDoor
  UENT 112, 1, 6, 0, EV_DoDoor
  UENT 113, 1, 7, 0, EV_DoDoor
  UENT 122, 1, 4, 0, EV_DoPlat
  UENT 127, 1, 1, 0, EV_BuildStairs
  UENT 131, 1, 10, 0, EV_DoFloor
  UENT 133, 1, 6, 0, p3_locked
  UENT 135, 1, 6, 0, p3_locked
  UENT 137, 1, 6, 0, p3_locked
  UENT 140, 1, 12, 0, EV_DoFloor
  UENT 42, 2, 2, 0, EV_DoDoor
  UENT 43, 2, 0, 0, EV_DoCeiling
  UENT 45, 2, 0, 0, EV_DoFloor
  UENT 60, 2, 1, 0, EV_DoFloor
  UENT 61, 2, 3, 0, EV_DoDoor
  UENT 62, 2, 1, 1, EV_DoPlat
  UENT 63, 2, 0, 0, EV_DoDoor
  UENT 64, 2, 3, 0, EV_DoFloor
  UENT 66, 2, 2, 24, EV_DoPlat
  UENT 67, 2, 2, 32, EV_DoPlat
  UENT 65, 2, 9, 0, EV_DoFloor
  UENT 68, 2, 3, 0, EV_DoPlat
  UENT 69, 2, 4, 0, EV_DoFloor
  UENT 70, 2, 2, 0, EV_DoFloor
  UENT 114, 2, 5, 0, EV_DoDoor
  UENT 115, 2, 6, 0, EV_DoDoor
  UENT 116, 2, 7, 0, EV_DoDoor
  UENT 123, 2, 4, 0, EV_DoPlat
  UENT 132, 2, 10, 0, EV_DoFloor
  UENT 99, 2, 6, 0, p3_locked
  UENT 134, 2, 6, 0, p3_locked
  UENT 136, 2, 6, 0, p3_locked
  UENT 138, 2+4, 255, 0, EV_LightTurnOn
  UENT 139, 2+4, 35, 0, EV_LightTurnOn
  UENT 0, 0, 0, 0, 0

.section .text

# P_InitSwitchList: texture numbers of the switch pairs for this edition
.globl P_InitSwitchList
P_InitSwitchList:
  FENTER 4
  la t0, gamemode
  lw t0, 0(t0)
  li s3, 1
  li t1, GM_SHAREWARE
  beq t0, t1, 1f
  li s3, 2
  li t1, GM_COMMERCIAL
  bne t0, t1, 1f
  li s3, 3
1: la s0, switchlist
  la s1, p3_switches
  li s2, 0
2: lh t0, 18(s0)
  beqz t0, 9f
  bgt t0, s3, 3f
  li t1, MAXSWITCHES*2
  bge s2, t1, 3f
  mv a0, s0
  call R_TextureNumForName
  sw a0, 0(s1)
  addi a0, s0, 9
  call R_TextureNumForName
  sw a0, 4(s1)
  addi s1, s1, 8
  addiw s2, s2, 2
3: addi s0, s0, 20
  j 2b
9: li t0, -1
  sw t0, 0(s1)
  srliw s2, s2, 1
  la t0, p3_numswitches
  sw s2, 0(t0)
  FLEAVE 4

# P_StartButton(line, where, texture, time)
.globl P_StartButton
P_StartButton:
  la t0, buttonlist
  li t1, MAXBUTTONS
1: lw t2, BT_TIMER(t0)
  beqz t2, 2f
  ld t3, BT_LINE(t0)
  beq t3, a0, 9f
2: addi t0, t0, SIZEOF_BUTTON
  addiw t1, t1, -1
  bnez t1, 1b
  la t0, buttonlist
  li t1, MAXBUTTONS
3: lw t2, BT_TIMER(t0)
  bnez t2, 4f
  sd a0, BT_LINE(t0)
  sw a1, BT_WHERE(t0)
  sw a2, BT_TEXTURE(t0)
  sw a3, BT_TIMER(t0)
  ld t3, LN_FRONTSECTOR(a0)
  addi t3, t3, SEC_SOUNDORG
  sd t3, BT_SOUNDORG(t0)
9: ret
4: addi t0, t0, SIZEOF_BUTTON
  addiw t1, t1, -1
  bnez t1, 3b
  FATAL "P_StartButton: no button slots left!"

# P_ChangeSwitchTexture(line, useAgain)
.globl P_ChangeSwitchTexture
P_ChangeSwitchTexture:
  FENTER 6
  mv s0, a0
  mv s1, a1
  bnez s1, 1f
  sh zero, LN_SPECIAL(s0)
1: lw t0, LN_SIDENUM0(s0)
  la t1, sides
  ld t1, 0(t1)
  slli t0, t0, 5
  add s2, t1, t0
  lw s3, SD_TOPTEXTURE(s2)
  lw s4, SD_MIDTEXTURE(s2)
  lw s5, SD_BOTTOMTEXTURE(s2)
  la t0, p3_numswitches
  lw t1, 0(t0)
  slliw t1, t1, 1
  la t2, p3_switches
  li t3, 0
2: bge t3, t1, 99f
  slli t4, t3, 2
  add t4, t4, t2
  lw t5, 0(t4)
  li a2, SD_TOPTEXTURE
  beq t5, s3, 5f
  li a2, SD_MIDTEXTURE
  beq t5, s4, 5f
  li a2, SD_BOTTOMTEXTURE
  beq t5, s5, 5f
  addiw t3, t3, 1
  j 2b
5: mv s3, t3                # index
  mv s4, a2                 # where
  mv s5, t5                 # texture it had
  la t0, buttonlist
  ld a0, BT_SOUNDORG(t0)    # sound from the sector stored in the first place
  li a1, SFX_SWTCHN
  call S_StartSound
  xori t0, s3, 1
  slli t0, t0, 2
  la t1, p3_switches
  add t0, t0, t1
  lw t0, 0(t0)
  add t1, s2, s4
  sw t0, 0(t1)
  beqz s1, 99f
  mv a0, s0
  mv a1, s4
  mv a2, s5
  li a3, 35
  call P_StartButton
99: FLEAVE 6

# wrapper: locked tagged door (needs the user)
p3_locked:
  la t0, p3_thing
  ld a2, 0(t0)
  tail EV_DoLockedDoor

# P_UseSpecialLine(thing, line, side) -> 1 if the use succeeded
.globl P_UseSpecialLine
P_UseSpecialLine:
  FENTER 3
  mv s0, a1
  la t0, p3_thing
  sd a0, 0(t0)
  lh s1, LN_SPECIAL(s0)
  beqz a2, 1f
  li t0, 124
  bne s1, t0, 90f
1: ld t0, MO_PLAYER(a0)
  bnez t0, 2f
  lh t1, LN_FLAGS(s0)
  andi t1, t1, ML_SECRET
  bnez t1, 90f
  li t1, 1
  beq s1, t1, 2f
  li t1, 32
  beq s1, t1, 2f
  li t1, 33
  beq s1, t1, 2f
  li t1, 34
  beq s1, t1, 2f
  j 90f
2: la t0, p3_usetab
3: lh t1, 0(t0)
  beqz t1, 91f
  beq t1, s1, 4f
  addi t0, t0, 16
  j 3b
4: lh s2, 2(t0)
  andi t1, s2, 16
  beqz t1, 5f
  mv a0, s0
  la t1, p3_thing
  ld a1, 0(t1)
  call EV_VerticalDoor
  j 91f
5: andi t1, s2, 8
  beqz t1, 6f
  mv s1, t0
  mv a0, s0
  li a1, 0
  call P_ChangeSwitchTexture
  ld t3, 8(s1)
  mv a0, s0
  jalr t3
  j 91f
6: lh a1, 4(t0)
  lh a2, 6(t0)
  ld t3, 8(t0)
  mv a0, s0
  jalr t3
  bnez a0, 7f
  andi t1, s2, 4
  beqz t1, 91f
7: mv a0, s0
  srli a1, s2, 1
  andi a1, a1, 1
  call P_ChangeSwitchTexture
91: li a0, 1
  FLEAVE 3
90: li a0, 0
  FLEAVE 3
