# f_finale.s - text screens, end pictures and the Doom II cast (spec chapter 10 §6).
.include "defs.inc"

.equ TEXTSPEED, 3
.equ TEXTWAIT, 250
.equ HU_FONTSTART, 33
.equ HU_FONTSIZE, 63
.equ NUMCAST, 17
.equ S_PLAY_ATK1, 154

.macro SND n
    li a0, 0
    li a1, \n
    call S_StartSound
.endm

.section .data
.balign 8
fin_stage: .word 0
fin_count: .word 0
fin_laststage: .word 0
cast_num: .word 0
cast_tics: .word 0
cast_st: .word 0
cast_death: .word 0
cast_frames: .word 0
cast_onmelee: .word 0
cast_attacking: .word 0
.balign 8
fin_text: .dword 0
fin_flat: .dword 0

.section .rodata
.balign 8
fin_flatdefaults:
    .dword s_f1, s_f2, s_f3, s_f4, s_f06, s_f11, s_f20, s_f30, s_f15, s_f31
s_f1:  .asciz "FLOOR4_8"
s_f2:  .asciz "SFLR6_1"
s_f3:  .asciz "MFLR8_4"
s_f4:  .asciz "MFLR8_3"
s_f06: .asciz "SLIME16"
s_f11: .asciz "RROCK14"
s_f20: .asciz "RROCK07"
s_f30: .asciz "RROCK17"
s_f15: .asciz "RROCK13"
s_f31: .asciz "RROCK19"
s_credit: .asciz "CREDIT"
s_help2: .asciz "HELP2"
s_victory2: .asciz "VICTORY2"
s_endpic: .asciz "ENDPIC"
s_pfub1: .asciz "PFUB1"
s_pfub2: .asciz "PFUB2"
s_bossback: .asciz "BOSSBACK"
.balign 4
cast_types:
    .word MT_POSSESSED, MT_SHOTGUY, MT_CHAINGUY, MT_TROOP, MT_SERGEANT, MT_SKULL
    .word MT_HEAD, MT_KNIGHT, MT_BRUISER, MT_BABY, MT_PAIN, MT_UNDEAD
    .word MT_FATSO, MT_VILE, MT_SPIDER, MT_CYBORG, MT_PLAYER
# state number, sound (sounds of the cast when a state is entered)
cast_sounds:
    .word 154, SFX_DSHTGN
    .word 185, SFX_PISTOL
    .word 218, SFX_SHOTGN
    .word 256, SFX_VILATK
    .word 336, SFX_SKESWG
    .word 338, SFX_SKEPCH
    .word 340, SFX_SKEATK
    .word 377, SFX_FIRSHT
    .word 380, SFX_FIRSHT
    .word 383, SFX_FIRSHT
    .word 417, SFX_SHOTGN
    .word 418, SFX_SHOTGN
    .word 419, SFX_SHOTGN
    .word 454, SFX_CLAW
    .word 486, SFX_SGTATK
    .word 505, SFX_FIRSHT
    .word 538, SFX_FIRSHT
    .word 567, SFX_FIRSHT
    .word 590, SFX_SKLATK
    .word 616, SFX_SHOTGN
    .word 617, SFX_SHOTGN
    .word 648, SFX_PLASMA
    .word 685, SFX_RLAUNC
    .word 687, SFX_RLAUNC
    .word 689, SFX_RLAUNC
    .word 710, SFX_SKLATK
    .word -1, 0

.section .bss
fin_namebuf: .space 16

.section .text

# fin_bgname(a0 = index into bgflatnames, a1 = default name) -> a0 = name
fin_bgname:
    li t0, 9
    mul t0, t0, a0
    la t1, bgflatnames
    add t0, t0, t1
    lbu t1, 0(t0)
    beqz t1, 1f
    mv a0, t0
    ret
1:  mv a0, a1
    ret

# ======================================================================== start
.globl F_StartFinale
F_StartFinale:
    FENTER 1
    sw zero, gameaction, t0
    li t0, GS_FINALE
    sw t0, gamestate, t1
    sw zero, viewactive, t0
    sw zero, automapactive, t0
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 10f
    li a0, MUS_READ_M
    li a1, 1
    call S_ChangeMusic
    lw t0, gamemap
    li s0, 4
    li t1, 6
    beq t0, t1, 20f
    li s0, 5
    li t1, 11
    beq t0, t1, 20f
    li s0, 6
    li t1, 20
    beq t0, t1, 20f
    li s0, 7
    li t1, 30
    beq t0, t1, 20f
    li s0, 8
    li t1, 15
    beq t0, t1, 20f
    li s0, 9
    li t1, 31
    beq t0, t1, 20f
    j 30f
10: li a0, MUS_VICTOR
    li a1, 1
    call S_ChangeMusic
    lw t0, gameepisode
    addiw s0, t0, -1
    li t1, 3
    bgtu s0, t1, 30f
20: # text and flat
    li t0, TXT_FINALE_E1
    add t0, t0, s0
    slli t0, t0, 3
    la t1, textptrs
    add t0, t0, t1
    ld t0, 0(t0)
    sd t0, fin_text, t1
    slli t0, s0, 3
    la t1, fin_flatdefaults
    add t0, t0, t1
    ld a1, 0(t0)
    mv a0, s0
    call fin_bgname
    sd a0, fin_flat, t0
30: sw zero, fin_stage, t0
    sw zero, fin_count, t0
    FLEAVE 1

# ======================================================================== cast
# cast_info -> a0 = mobjinfo of the current cast member
cast_info:
    lw t0, cast_num
    slli t0, t0, 2
    la t1, cast_types
    add t0, t0, t1
    lw t0, 0(t0)
    li t1, 96
    mul t0, t0, t1
    la a0, mobjinfo
    add a0, a0, t0
    ret

# cast_state(a0 = state number) -> a0 = pointer
cast_state:
    li t0, 40
    mul a0, a0, t0
    la t0, states
    add a0, a0, t0
    ret

F_StartCast:
    FENTER 0
    li t0, -1
    sw t0, wipegamestate, t1
    sw zero, cast_num, t0
    call cast_info
    lw a0, MI_SEESTATE(a0)
    sw a0, cast_st, t0
    call cast_state
    lw t0, ST_TICS(a0)
    sw t0, cast_tics, t1
    sw zero, cast_death, t0
    li t0, 2
    sw t0, fin_stage, t1
    sw zero, cast_frames, t0
    sw zero, cast_onmelee, t0
    sw zero, cast_attacking, t0
    li a0, MUS_EVIL
    li a1, 1
    call S_ChangeMusic
    FLEAVE 0

F_CastTicker:
    FENTER 2
    lw t0, cast_tics
    addiw t0, t0, -1
    sw t0, cast_tics, t1
    bgtz t0, 99f
    lw a0, cast_st
    call cast_state
    lw t0, ST_TICS(a0)
    li t1, -1
    beq t0, t1, 1f
    lw t0, ST_NEXT(a0)
    bnez t0, 2f
1:  # next cast member
    lw t0, cast_num
    addiw t0, t0, 1
    li t1, NUMCAST
    blt t0, t1, 11f
    li t0, 0
11: sw t0, cast_num, t1
    sw zero, cast_death, t1
    call cast_info
    mv s0, a0
    lw a1, MI_SEESOUND(s0)
    beqz a1, 12f
    li a0, 0
    call S_StartSound
12: lw t0, MI_SEESTATE(s0)
    sw t0, cast_st, t1
    sw zero, cast_frames, t1
    j 5f
2:  lw t1, cast_st
    li t2, S_PLAY_ATK1
    beq t1, t2, 70f         # stop the attack
    lw s1, ST_NEXT(a0)
    sw s1, cast_st, t1
    lw t0, cast_frames
    addiw t0, t0, 1
    sw t0, cast_frames, t1
    la t0, cast_sounds
3:  lw t1, 0(t0)
    bltz t1, 5f
    beq t1, s1, 4f
    addi t0, t0, 8
    j 3b
4:  lw a1, 4(t0)
    li a0, 0
    call S_StartSound
5:  call cast_info
    mv s0, a0
    lw t0, cast_frames
    li t1, 12
    bne t0, t1, 6f
    # go into attack frame
    li t0, 1
    sw t0, cast_attacking, t1
    lw t0, cast_onmelee
    lw t1, MI_MISSILESTATE(s0)
    beqz t0, 51f
    lw t1, MI_MELEESTATE(s0)
51: xori t0, t0, 1
    sw t0, cast_onmelee, t2
    bnez t1, 52f
    lw t1, MI_MISSILESTATE(s0)
    beqz t0, 52f
    lw t1, MI_MELEESTATE(s0)
52: sw t1, cast_st, t2
6:  lw t0, cast_attacking
    beqz t0, 80f
    lw t0, cast_frames
    li t1, 24
    beq t0, t1, 70f
    lw t0, cast_st
    lw t1, MI_SEESTATE(s0)
    bne t0, t1, 80f
70: call cast_info
    sw zero, cast_attacking, t0
    sw zero, cast_frames, t0
    lw t0, MI_SEESTATE(a0)
    sw t0, cast_st, t1
80: lw a0, cast_st
    call cast_state
    lw t0, ST_TICS(a0)
    li t1, -1
    bne t0, t1, 81f
    li t0, 15
81: sw t0, cast_tics, t1
99: FLEAVE 2

F_CastResponder:
    lw t0, EVT_TYPE(a0)
    li t1, EV_KEYDOWN
    beq t0, t1, 1f
    li a0, 0
    ret
1:  lw t0, cast_death
    beqz t0, 2f
    li a0, 1
    ret
2:  FENTER 1
    li t0, 1
    sw t0, cast_death, t1
    call cast_info
    mv s0, a0
    lw a0, MI_DEATHSTATE(s0)
    sw a0, cast_st, t0
    call cast_state
    lw t0, ST_TICS(a0)
    sw t0, cast_tics, t1
    sw zero, cast_frames, t0
    sw zero, cast_attacking, t0
    lw a1, MI_DEATHSOUND(s0)
    beqz a1, 3f
    li a0, 0
    call S_StartSound
3:  li a0, 1
    FLEAVE 1

F_CastDrawer:
    FENTER 2
    li a0, 10
    la a1, s_bossback
    call fin_bgname
    call W_CacheLumpName
    mv a2, a0
    li a0, 0
    li a1, 0
    call V_DrawPatch
    # name
    lw t0, cast_num
    addi t0, t0, TXT_CAST_ZOMBIEMAN
    slli t0, t0, 3
    la t1, textptrs
    add t0, t0, t1
    ld s0, 0(t0)
    mv a0, s0
    call M_StringWidth
    li t0, 2
    divw a0, a0, t0
    li t0, 160
    subw a0, t0, a0
    li a1, 180
    mv a2, s0
    call M_WriteText
    # sprite of the current state, rotation 0
    lw a0, cast_st
    call cast_state
    lw t0, ST_FRAME(a0)
    lw a0, ST_SPRITE(a0)
    li t1, 0x7fff
    and a1, t0, t1
    li a2, 0
    call R_GetSpritePatch
    mv a2, a0
    li a0, 160
    li t0, 170
    mv s1, a1
    mv a1, t0
    beqz s1, 1f
    call V_DrawPatchFlipped
    j 9f
1:  call V_DrawPatch
9:  FLEAVE 2

# ======================================================================== text
F_TextWrite:
    FENTER 6
    # tile the flat
    ld a0, fin_flat
    beqz a0, 5f
    call W_CacheLumpName
    mv s0, a0               # flat
    la s1, screen0
    li s2, 0                # y
1:  andi t0, s2, 63
    slli t0, t0, 6
    add s3, s0, t0          # row of the flat
    li s4, 5
2:  mv a0, s1
    mv a1, s3
    li a2, 64
    call memcpy
    addi s1, s1, 64
    addiw s4, s4, -1
    bnez s4, 2b
    addiw s2, s2, 1
    li t0, SCREENHEIGHT
    blt s2, t0, 1b
5:  # text
    ld s0, fin_text
    beqz s0, 9f
    lw t0, fin_count
    addiw t0, t0, -10
    li t1, TEXTSPEED
    divw s1, t0, t1         # count
    li s2, 10               # cx
    li s3, 10               # cy
    la s4, mnu_font
6:  blez s1, 9f
    addiw s1, s1, -1
    lbu t0, 0(s0)
    beqz t0, 9f
    addi s0, s0, 1
    li t1, 10
    bne t0, t1, 7f
    li s2, 10
    addiw s3, s3, 11
    j 6b
7:  li t1, 'a'
    blt t0, t1, 71f
    li t1, 'z'
    bgt t0, t1, 71f
    addi t0, t0, -32
71: addi t0, t0, -HU_FONTSTART
    bltz t0, 8f
    li t1, HU_FONTSIZE
    bge t0, t1, 8f
    slli t0, t0, 3
    add t0, t0, s4
    ld a2, 0(t0)
    lh s5, PATCH_WIDTH(a2)
    addw t0, s2, s5
    li t1, SCREENWIDTH
    bgt t0, t1, 9f
    mv a0, s2
    mv a1, s3
    call V_DrawPatch
    addw s2, s2, s5
    j 6b
8:  addiw s2, s2, 4
    j 6b
9:  FLEAVE 6

# F_DrawPatchCol(a0 = x, a1 = patch, a2 = column): offsets ignored
F_DrawPatchCol:
    slli a2, a2, 2
    add a2, a2, a1
    lwu t0, PATCH_COLOFS(a2)
    add t0, t0, a1          # post
    la t6, screen0
    add t6, t6, a0
1:  lbu t1, 0(t0)           # topdelta
    li t2, 255
    beq t1, t2, 9f
    lbu t2, 1(t0)           # length
    addi t3, t0, 3
    li t4, SCREENWIDTH
    mul t4, t4, t1
    add t4, t4, t6
    mv t5, t2
2:  beqz t5, 3f
    lbu a3, 0(t3)
    sb a3, 0(t4)
    addi t3, t3, 1
    addi t4, t4, SCREENWIDTH
    addi t5, t5, -1
    j 2b
3:  add t0, t0, t2
    addi t0, t0, 4
    j 1b
9:  ret

F_BunnyScroll:
    FENTER 5
    la a0, s_pfub2
    call W_CacheLumpName
    mv s0, a0               # left picture
    la a0, s_pfub1
    call W_CacheLumpName
    mv s1, a0               # right picture
    lw t0, fin_count
    addiw t0, t0, -230
    li t1, 2
    divw t0, t0, t1
    li t1, 320
    subw s2, t1, t0         # scrolled
    ble s2, t1, 1f
    mv s2, t1
1:  bgez s2, 2f
    li s2, 0
2:  li s3, 0                # x
3:  addw t0, s3, s2
    li t1, 320
    mv a0, s3
    bge t0, t1, 4f
    mv a1, s0
    mv a2, t0
    j 5f
4:  mv a1, s1
    addiw a2, t0, -320
5:  call F_DrawPatchCol
    addiw s3, s3, 1
    li t0, SCREENWIDTH
    blt s3, t0, 3b
    lw t0, fin_count
    li t1, 1130
    blt t0, t1, 9f
    li t1, 1180
    bge t0, t1, 6f
    li s4, 0
    sw zero, fin_laststage, t0
    j 8f
6:  addiw t0, t0, -1180
    li t1, 5
    divw s4, t0, t1
    li t1, 6
    ble s4, t1, 7f
    mv s4, t1
7:  lw t0, fin_laststage
    ble s4, t0, 8f
    SND SFX_PISTOL
    sw s4, fin_laststage, t0
8:  la a0, fin_namebuf
    li t0, 'E'
    sb t0, 0(a0)
    li t0, 'N'
    sb t0, 1(a0)
    li t0, 'D'
    sb t0, 2(a0)
    addi t0, s4, '0'
    sb t0, 3(a0)
    sb zero, 4(a0)
    call W_CacheLumpName
    mv a2, a0
    li a0, (SCREENWIDTH-13*8)/2
    li a1, (SCREENHEIGHT-8*8)/2
    call V_DrawPatch
9:  FLEAVE 5

# ======================================================================== interface
.globl F_Responder
F_Responder:
    lw t0, fin_stage
    li t1, 2
    beq t0, t1, F_CastResponder
    li a0, 0
    ret

.globl F_Ticker
F_Ticker:
    FENTER 0
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 3f
    lw t0, fin_count
    li t1, 50
    ble t0, t1, 3f
    la t0, players
    li t1, 0
1:  lbu t2, PL_CMD_BUTTONS(t0)
    bnez t2, 2f
    addi t0, t0, SIZEOF_PLAYER
    addi t1, t1, 1
    li t2, MAXPLAYERS
    blt t1, t2, 1b
    j 3f
2:  lw t0, gamemap
    li t1, 30
    bne t0, t1, 21f
    call F_StartCast
    j 3f
21: li t0, GA_WORLDDONE
    sw t0, gameaction, t1
3:  lw t0, fin_count
    addiw t0, t0, 1
    sw t0, fin_count, t1
    lw t1, fin_stage
    li t2, 2
    bne t1, t2, 4f
    call F_CastTicker
    j 9f
4:  lw t2, gamemode
    li t3, GM_COMMERCIAL
    beq t2, t3, 9f
    bnez t1, 9f
    ld a0, fin_text
    li t0, 0
    beqz a0, 5f
    call strlen
    mv t0, a0
5:  li t1, TEXTSPEED
    mulw t0, t0, t1
    addiw t0, t0, TEXTWAIT
    lw t1, fin_count
    ble t1, t0, 9f
    sw zero, fin_count, t0
    li t0, 1
    sw t0, fin_stage, t1
    li t0, -1
    sw t0, wipegamestate, t1
    lw t0, gameepisode
    li t1, 3
    bne t0, t1, 9f
    li a0, MUS_BUNNY
    call S_StartMusic
9:  FLEAVE 0

.globl F_Drawer
F_Drawer:
    FENTER 0
    lw t0, fin_stage
    li t1, 2
    bne t0, t1, 1f
    call F_CastDrawer
    j 9f
1:  bnez t0, 2f
    call F_TextWrite
    j 9f
2:  lw t0, gameepisode
    li t1, 1
    bne t0, t1, 3f
    lw t0, gamemode
    li t1, GM_RETAIL
    la a2, s_credit
    beq t0, t1, 8f
    la a2, s_help2
    j 8f
3:  li t1, 2
    la a2, s_victory2
    beq t0, t1, 8f
    li t1, 4
    la a2, s_endpic
    beq t0, t1, 8f
    li t1, 3
    bne t0, t1, 9f
    call F_BunnyScroll
    j 9f
8:  mv a0, a2
    call W_CacheLumpName
    mv a2, a0
    li a0, 0
    li a1, 0
    call V_DrawPatch
9:  FLEAVE 0
