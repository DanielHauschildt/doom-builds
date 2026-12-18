# p_saveg.s - saved games in the format of spec 12 §5, kept in RAM per slot;
# saving (§4) and loading (§6).
.include "defs.inc"

.equ SAVEGAMESIZE, 0x2C000
.equ SAVEBUFSIZE, SAVEGAMESIZE + 4096
.equ NUMSLOTS, 8
.equ FILE_PLAYER, 280
.equ FILE_MOBJ, 154
.equ SIZEOF_MOBJINFO_G, 96

# PUT32 v, p : store 32 bits little endian at p (any alignment); uses a7
.macro PUT32 v, p
    sb \v, 0(\p)
    srli a7, \v, 8
    sb a7, 1(\p)
    srli a7, \v, 16
    sb a7, 2(\p)
    srli a7, \v, 24
    sb a7, 3(\p)
.endm
# GET32 rd, p : load 32 bits little endian, sign-extended; uses a7
.macro GET32 rd, p
    lbu \rd, 0(\p)
    lbu a7, 1(\p)
    slli a7, a7, 8
    or \rd, \rd, a7
    lbu a7, 2(\p)
    slli a7, a7, 16
    or \rd, \rd, a7
    lbu a7, 3(\p)
    slli a7, a7, 24
    or \rd, \rd, a7
    sext.w \rd, \rd
.endm
.macro PLAYERPTR rd, idx
    li \rd, SIZEOF_PLAYER
    mul \rd, \rd, \idx
    la t6, players
    add \rd, \rd, t6
.endm

.section .text

# ------------------------------------------------------------------ helpers
# sv_pad(): pads save_p to a multiple of 4 from the start of the buffer
sv_pad:
    ld t0, save_p
    ld t1, sv_base
    sub t2, t0, t1
    neg t2, t2
    andi t2, t2, 3
    add t0, t0, t2
    sd t0, save_p, t1
    ret

# sv_check(): fatal error if the file has grown above its limit
sv_check:
    ld t0, save_p
    ld t1, sv_base
    sub t0, t0, t1
    li t1, SAVEGAMESIZE
    bgt t0, t1, 1f
    ret
1:  FATAL "Savegame buffer overrun"

# sv_pack(a0 = struct, a1 = file data, a2 = field table)
# table entries (4 halves): file offset, struct offset, type, count; 0xffff ends
# types: 0 words, 1 sector ptr, 2 half, 3 state ptr, 4 running flag,
#        5 player ptr (+1), 6 bytes
sv_pack:
1:  lhu t0, 0(a2)
    li t6, 0xffff
    beq t0, t6, 9f
    lhu t1, 2(a2)
    lhu t2, 4(a2)
    lhu t3, 6(a2)
    add t4, a1, t0
    add t5, a0, t1
    bnez t2, 3f
2:  lw a3, 0(t5)
    PUT32 a3, t4
    addi t4, t4, 4
    addi t5, t5, 4
    addi t3, t3, -1
    bnez t3, 2b
    j 8f
3:  li t6, 1
    bne t2, t6, 4f
    ld a3, 0(t5)
    ld a4, sectors
    sub a3, a3, a4
    srai a3, a3, 7
    PUT32 a3, t4
    j 8f
4:  li t6, 2
    bne t2, t6, 5f
    lw a3, 0(t5)
    sb a3, 0(t4)
    srli a3, a3, 8
    sb a3, 1(t4)
    j 8f
5:  li t6, 3
    bne t2, t6, 6f
    ld a3, 0(t5)
    beqz a3, 51f
    lw a3, ST_NUM(a3)
51: PUT32 a3, t4
    j 8f
6:  li t6, 4
    bne t2, t6, 7f
    ld a3, 0(t5)
    snez a3, a3
    PUT32 a3, t4
    j 8f
7:  li t6, 5
    bne t2, t6, 75f
    ld a3, 0(t5)
    beqz a3, 71f
    la a4, players
    sub a3, a3, a4
    li a4, SIZEOF_PLAYER
    divu a3, a3, a4
    addi a3, a3, 1
71: PUT32 a3, t4
    j 8f
75: lbu a3, 0(t5)
    sb a3, 0(t4)
    addi t4, t4, 1
    addi t5, t5, 1
    addi t3, t3, -1
    bnez t3, 75b
8:  addi a2, a2, 8
    j 1b
9:  ret

# sv_unpack(a0 = struct, a1 = file data, a2 = field table)
sv_unpack:
1:  lhu t0, 0(a2)
    li t6, 0xffff
    beq t0, t6, 9f
    lhu t1, 2(a2)
    lhu t2, 4(a2)
    lhu t3, 6(a2)
    add t4, a1, t0
    add t5, a0, t1
    bnez t2, 3f
2:  GET32 a3, t4
    sw a3, 0(t5)
    addi t4, t4, 4
    addi t5, t5, 4
    addi t3, t3, -1
    bnez t3, 2b
    j 8f
3:  li t6, 1
    bne t2, t6, 4f
    GET32 a3, t4
    slli a3, a3, 7
    ld a4, sectors
    add a3, a3, a4
    sd a3, 0(t5)
    j 8f
4:  li t6, 2
    bne t2, t6, 5f
    lbu a3, 0(t4)
    lb a4, 1(t4)
    slli a4, a4, 8
    or a3, a3, a4
    sw a3, 0(t5)
    j 8f
5:  li t6, 3
    bne t2, t6, 6f
    GET32 a3, t4
    beqz a3, 51f
    li a4, 40
    mul a3, a3, a4
    la a4, states
    add a3, a3, a4
51: sd a3, 0(t5)
    j 8f
6:  li t6, 4
    beq t2, t6, 8f
    li t6, 5
    bne t2, t6, 75f
    GET32 a3, t4
    beqz a3, 71f
    addi a3, a3, -1
    li a4, SIZEOF_PLAYER
    mul a3, a3, a4
    la a4, players
    add a3, a3, a4
71: sd a3, 0(t5)
    j 8f
75: lbu a3, 0(t4)
    sb a3, 0(t5)
    addi t4, t4, 1
    addi t5, t5, 1
    addi t3, t3, -1
    bnez t3, 75b
8:  addi a2, a2, 8
    j 1b
9:  ret

# ------------------------------------------------------------------ players
.globl P_ArchivePlayers
P_ArchivePlayers:
    FENTER 2
    li s0, 0
1:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 2f
    call sv_pad
    PLAYERPTR a0, s0
    ld a1, save_p
    la a2, tbl_player
    call sv_pack
    ld t0, save_p
    addi t0, t0, FILE_PLAYER
    sd t0, save_p, t1
2:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    FLEAVE 2

.globl P_UnArchivePlayers
P_UnArchivePlayers:
    FENTER 2
    li s0, 0
1:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 2f
    call sv_pad
    PLAYERPTR s1, s0
    mv a0, s1
    ld a1, save_p
    la a2, tbl_player
    call sv_unpack
    sd zero, PL_MO(s1)
    sd zero, PL_MESSAGE(s1)
    sd zero, PL_ATTACKER(s1)
    ld t0, save_p
    addi t0, t0, FILE_PLAYER
    sd t0, save_p, t1
2:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    FLEAVE 2

# ------------------------------------------------------------------ map
.globl P_ArchiveWorld
P_ArchiveWorld:
    FENTER 4
    ld s0, save_p
    ld s1, sectors
    lw s2, numsectors
1:  blez s2, 2f
    lw t0, SEC_FLOORHEIGHT(s1)
    sraiw t0, t0, FRACBITS
    sh t0, 0(s0)
    lw t0, SEC_CEILINGHEIGHT(s1)
    sraiw t0, t0, FRACBITS
    sh t0, 2(s0)
    lw t0, SEC_FLOORPIC(s1)
    sh t0, 4(s0)
    lw t0, SEC_CEILINGPIC(s1)
    sh t0, 6(s0)
    lh t0, SEC_LIGHTLEVEL(s1)
    sh t0, 8(s0)
    lh t0, SEC_SPECIAL(s1)
    sh t0, 10(s0)
    lh t0, SEC_TAG(s1)
    sh t0, 12(s0)
    addi s0, s0, 14
    sd s0, save_p, t0
    call sv_check
    addi s1, s1, SIZEOF_SECTOR
    addi s2, s2, -1
    j 1b
2:  ld s1, lines
    lw s2, numlines
3:  blez s2, 9f
    lhu t0, LN_FLAGS(s1)
    sh t0, 0(s0)
    lh t0, LN_SPECIAL(s1)
    sh t0, 2(s0)
    lh t0, LN_TAG(s1)
    sh t0, 4(s0)
    addi s0, s0, 6
    li s3, 0
4:  slli t0, s3, 2
    add t0, t0, s1
    lw t0, LN_SIDENUM0(t0)
    li t1, -1
    beq t0, t1, 5f
    slli t0, t0, 5
    ld t1, sides
    add t1, t1, t0
    lw t0, SD_TEXTUREOFFSET(t1)
    sraiw t0, t0, FRACBITS
    sh t0, 0(s0)
    lw t0, SD_ROWOFFSET(t1)
    sraiw t0, t0, FRACBITS
    sh t0, 2(s0)
    lw t0, SD_TOPTEXTURE(t1)
    sh t0, 4(s0)
    lw t0, SD_BOTTOMTEXTURE(t1)
    sh t0, 6(s0)
    lw t0, SD_MIDTEXTURE(t1)
    sh t0, 8(s0)
    addi s0, s0, 10
5:  addi s3, s3, 1
    li t0, 2
    blt s3, t0, 4b
    sd s0, save_p, t0
    call sv_check
    addi s1, s1, SIZEOF_LINE
    addi s2, s2, -1
    j 3b
9:  sd s0, save_p, t0
    FLEAVE 4

.globl P_UnArchiveWorld
P_UnArchiveWorld:
    FENTER 4
    ld s0, save_p
    ld s1, sectors
    lw s2, numsectors
1:  blez s2, 2f
    lh t0, 0(s0)
    slliw t0, t0, FRACBITS
    sw t0, SEC_FLOORHEIGHT(s1)
    lh t0, 2(s0)
    slliw t0, t0, FRACBITS
    sw t0, SEC_CEILINGHEIGHT(s1)
    lh t0, 4(s0)
    sw t0, SEC_FLOORPIC(s1)
    lh t0, 6(s0)
    sw t0, SEC_CEILINGPIC(s1)
    lh t0, 8(s0)
    sh t0, SEC_LIGHTLEVEL(s1)
    lh t0, 10(s0)
    sh t0, SEC_SPECIAL(s1)
    lh t0, 12(s0)
    sh t0, SEC_TAG(s1)
    sd zero, SEC_SPECIALDATA(s1)
    sd zero, SEC_SOUNDTARGET(s1)
    sw zero, SEC_SOUNDTRAVERSED(s1)
    addi s0, s0, 14
    addi s1, s1, SIZEOF_SECTOR
    addi s2, s2, -1
    j 1b
2:  ld s1, lines
    lw s2, numlines
3:  blez s2, 9f
    lh t0, 0(s0)
    sh t0, LN_FLAGS(s1)
    lh t0, 2(s0)
    sh t0, LN_SPECIAL(s1)
    lh t0, 4(s0)
    sh t0, LN_TAG(s1)
    addi s0, s0, 6
    li s3, 0
4:  slli t0, s3, 2
    add t0, t0, s1
    lw t0, LN_SIDENUM0(t0)
    li t1, -1
    beq t0, t1, 5f
    slli t0, t0, 5
    ld t1, sides
    add t1, t1, t0
    lh t0, 0(s0)
    slliw t0, t0, FRACBITS
    sw t0, SD_TEXTUREOFFSET(t1)
    lh t0, 2(s0)
    slliw t0, t0, FRACBITS
    sw t0, SD_ROWOFFSET(t1)
    lh t0, 4(s0)
    sw t0, SD_TOPTEXTURE(t1)
    lh t0, 6(s0)
    sw t0, SD_BOTTOMTEXTURE(t1)
    lh t0, 8(s0)
    sw t0, SD_MIDTEXTURE(t1)
    addi s0, s0, 10
5:  addi s3, s3, 1
    li t0, 2
    blt s3, t0, 4b
    addi s1, s1, SIZEOF_LINE
    addi s2, s2, -1
    j 3b
9:  sd s0, save_p, t0
    FLEAVE 4

# ------------------------------------------------------------------ objects
.globl P_ArchiveThinkers
P_ArchiveThinkers:
    FENTER 2
    la s0, thinkercap
    ld s1, TH_NEXT(s0)
1:  beq s1, s0, 9f
    ld t0, TH_FUNC(s1)
    la t1, P_MobjThinker
    bne t0, t1, 2f
    ld t0, save_p
    li t1, 1
    sb t1, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    call sv_pad
    mv a0, s1
    ld a1, save_p
    la a2, tbl_mobj
    call sv_pack
    ld t0, save_p
    addi t0, t0, FILE_MOBJ
    sd t0, save_p, t1
    call sv_check
2:  ld s1, TH_NEXT(s1)
    j 1b
9:  ld t0, save_p
    sb zero, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    FLEAVE 2

.globl P_UnArchiveThinkers
P_UnArchiveThinkers:
    FENTER 3
    # remove the objects of the fresh level; movers are dropped
    la s0, thinkercap
    ld s1, TH_NEXT(s0)
1:  beq s1, s0, 2f
    ld s2, TH_NEXT(s1)
    ld t0, TH_FUNC(s1)
    la t1, P_MobjThinker
    bne t0, t1, 11f
    mv a0, s1
    call P_RemoveMobj
11: mv s1, s2
    j 1b
2:  call P_InitThinkers
3:  ld t0, save_p
    lbu s1, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    beqz s1, 9f
    li t1, 1
    bne s1, t1, 8f
    call sv_pad
    li a0, SIZEOF_MOBJ
    call Z_LevelAlloc
    mv s2, a0
    ld a1, save_p
    la a2, tbl_mobj
    call sv_unpack
    ld t0, save_p
    addi t0, t0, FILE_MOBJ
    sd t0, save_p, t1
    sd zero, MO_TARGET(s2)
    sd zero, MO_TRACER(s2)
    ld t0, MO_PLAYER(s2)
    beqz t0, 4f
    sd s2, PL_MO(t0)
4:  mv a0, s2
    call P_SetThingPosition
    lw t0, MO_TYPE(s2)
    li t1, SIZEOF_MOBJINFO_G
    mul t0, t0, t1
    la t1, mobjinfo
    add t0, t0, t1
    sd t0, MO_INFO(s2)
    ld t0, MO_SUBSECTOR(s2)
    ld t0, SS_SECTOR(t0)
    lw t1, SEC_FLOORHEIGHT(t0)
    sw t1, MO_FLOORZ(s2)
    lw t1, SEC_CEILINGHEIGHT(t0)
    sw t1, MO_CEILINGZ(s2)
    la t0, P_MobjThinker
    sd t0, TH_FUNC(s2)
    mv a0, s2
    call P_AddThinker
    j 3b
8:  mv a1, s1
    la a0, str_tclass
    call I_Error
9:  FLEAVE 3

# ------------------------------------------------------------------ movers
.globl P_ArchiveSpecials
P_ArchiveSpecials:
    FENTER 4
    la s0, thinkercap
    ld s1, TH_NEXT(s0)
1:  beq s1, s0, 9f
    ld t0, TH_FUNC(s1)
    bnez t0, 3f
    # paused: stored only if it is a ceiling
    la t1, activeceilings
    li t2, 30
2:  ld t3, 0(t1)
    beq t3, s1, 21f
    addi t1, t1, 8
    addi t2, t2, -1
    bnez t2, 2b
    j 8f
21: li s2, 0
    j 5f
3:  la t1, sv_kinds
    li s2, 0
4:  ld t2, 0(t1)
    beq t0, t2, 5f
    addi t1, t1, 32
    addi s2, s2, 1
    li t2, 7
    blt s2, t2, 4b
    j 8f
5:  slli t0, s2, 5
    la s3, sv_kinds
    add s3, s3, t0
    ld t0, save_p
    sb s2, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    call sv_pad
    mv a0, s1
    ld a1, save_p
    ld a2, 24(s3)
    call sv_pack
    ld t0, save_p
    lw t1, 8(s3)
    add t0, t0, t1
    sd t0, save_p, t1
    call sv_check
8:  ld s1, TH_NEXT(s1)
    j 1b
9:  ld t0, save_p
    li t1, 7
    sb t1, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    FLEAVE 4

.globl P_UnArchiveSpecials
P_UnArchiveSpecials:
    FENTER 5
1:  ld t0, save_p
    lbu s1, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    li t1, 7
    beq s1, t1, 9f
    bgeu s1, t1, 8f
    slli t0, s1, 5
    la s3, sv_kinds
    add s3, s3, t0
    call sv_pad
    lw a0, 12(s3)
    call Z_LevelAlloc
    mv s2, a0
    ld a1, save_p
    ld a2, 24(s3)
    call sv_unpack
    ld t0, save_p
    lw s4, 8(t0)                # running (offset 8, aligned)
    lw t1, 8(s3)
    add t0, t0, t1
    sd t0, save_p, t1
    lw t2, 20(s3)
    lw t3, 16(s3)
    add t3, t3, s2
    ld t4, 0(t3)
    andi t5, t2, 1
    beqz t5, 2f
    sd s2, SEC_SPECIALDATA(t4)
2:  ld t0, 0(s3)
    andi t5, t2, 2
    beqz t5, 3f
    bnez s4, 3f
    li t0, 0
3:  sd t0, TH_FUNC(s2)
    mv a0, s2
    call P_AddThinker
    lw t2, 20(s3)
    andi t5, t2, 4
    beqz t5, 4f
    mv a0, s2
    call P_AddActiveCeiling
4:  lw t2, 20(s3)
    andi t5, t2, 8
    beqz t5, 1b
    mv a0, s2
    call P_AddActivePlat
    j 1b
8:  mv a1, s1
    la a0, str_tclass2
    call I_Error
9:  FLEAVE 5

# ------------------------------------------------------------------ G_ save / load
# G_SaveGame(a0 = slot, a1 = description): saving waits for the next command
.globl G_SaveGame
G_SaveGame:
    FENTER 2
    sw a0, savegameslot, t0
    mv s0, a1
    la a0, savedescription
    li a1, 0
    li a2, 32
    call memset
    la t0, savedescription
    li t1, 24
1:  beqz s0, 2f
    lbu t2, 0(s0)
    beqz t2, 2f
    sb t2, 0(t0)
    addi t0, t0, 1
    addi s0, s0, 1
    addi t1, t1, -1
    bnez t1, 1b
2:  li t0, 1
    sw t0, sendsave, t1
    FLEAVE 2

# G_LoadGame(a0 = slot): loading becomes the pending change
.globl G_LoadGame
G_LoadGame:
    sw a0, loadslot, t0
    li t0, GA_LOADGAME
    sw t0, gameaction, t1
    ret

# G_GetSaveDescription(a0 = slot) -> pointer to the 24-byte description or 0
.globl G_GetSaveDescription
G_GetSaveDescription:
    li t0, NUMSLOTS
    bgeu a0, t0, 1f
    la t0, slotbuf
    slli a0, a0, 3
    add t0, t0, a0
    ld a0, 0(t0)
    ret
1:  li a0, 0
    ret

# G_LoadGameDescriptions(): the slots live in RAM, nothing to read
.globl G_LoadGameDescriptions
G_LoadGameDescriptions:
    ret

.globl G_DoSaveGame
G_DoSaveGame:
    FENTER 3
    la s0, savebuffer
    sd s0, sv_base, t0
    mv a0, s0
    li a1, 0
    li a2, SAVEBUFSIZE
    call memset
    mv a0, s0
    la a1, savedescription
    li a2, 24
    call memcpy
    addi a0, s0, 24
    la a1, str_version
    li a2, 12
    call memcpy
    lw t0, gameskill
    sb t0, 40(s0)
    lw t0, gameepisode
    sb t0, 41(s0)
    lw t0, gamemap
    sb t0, 42(s0)
    la t0, playeringame
    lw t1, 0(t0)
    sb t1, 43(s0)
    lw t1, 4(t0)
    sb t1, 44(s0)
    lw t1, 8(t0)
    sb t1, 45(s0)
    lw t1, 12(t0)
    sb t1, 46(s0)
    lw t0, leveltime
    srli t1, t0, 16
    sb t1, 47(s0)
    srli t1, t0, 8
    sb t1, 48(s0)
    sb t0, 49(s0)
    addi t0, s0, 50
    sd t0, save_p, t1
    call P_ArchivePlayers
    call P_ArchiveWorld
    call P_ArchiveThinkers
    call P_ArchiveSpecials
    ld t0, save_p
    li t1, 0x1d
    sb t1, 0(t0)
    addi t0, t0, 1
    sd t0, save_p, t1
    call sv_check
    ld t0, save_p
    sub s1, t0, s0
    lw s2, savegameslot
    andi s2, s2, NUMSLOTS-1
    la t0, slotbuf
    slli t1, s2, 3
    add t0, t0, t1
    ld a0, 0(t0)
    bnez a0, 1f
    li a0, SAVEGAMESIZE
    call Z_Malloc
    la t0, slotbuf
    slli t1, s2, 3
    add t0, t0, t1
    sd a0, 0(t0)
1:  mv a1, s0
    mv a2, s1
    call memcpy
    la t0, slotlen
    slli t1, s2, 2
    add t0, t0, t1
    sw s1, 0(t0)
    sw zero, gameaction, t0
    la t0, savedescription
    sb zero, 0(t0)
    lw t0, consoleplayer
    PLAYERPTR t1, t0
    la t2, textptrs
    ld t2, TXT_GAME_SAVED*8(t2)
    sd t2, PL_MESSAGE(t1)
    call R_FillBackScreen
    FLEAVE 3

.globl G_DoLoadGame
G_DoLoadGame:
    FENTER 4
    sw zero, gameaction, t0
    lw t0, loadslot
    li t1, NUMSLOTS
    bgeu t0, t1, 8f
    la t1, slotbuf
    slli t0, t0, 3
    add t1, t1, t0
    ld s0, 0(t1)
    beqz s0, 8f
    sd s0, sv_base, t0
    # version text must be exactly "version 109"
    addi t0, s0, 24
    la t1, str_version
    li t2, 12
1:  lbu t3, 0(t0)
    lbu t4, 0(t1)
    bne t3, t4, 9f
    addi t0, t0, 1
    addi t1, t1, 1
    addi t2, t2, -1
    bnez t2, 1b
    lbu s1, 40(s0)
    lbu s2, 41(s0)
    lbu s3, 42(s0)
    la t0, playeringame
    lbu t1, 43(s0)
    sw t1, 0(t0)
    lbu t1, 44(s0)
    sw t1, 4(t0)
    lbu t1, 45(s0)
    sw t1, 8(t0)
    lbu t1, 46(s0)
    sw t1, 12(t0)
    mv a0, s1
    mv a1, s2
    mv a2, s3
    call G_InitNew
    lbu t0, 47(s0)
    slli t0, t0, 16
    lbu t1, 48(s0)
    slli t1, t1, 8
    or t0, t0, t1
    lbu t1, 49(s0)
    or t0, t0, t1
    sw t0, leveltime, t1
    addi t0, s0, 50
    sd t0, save_p, t1
    call P_UnArchivePlayers
    call P_UnArchiveWorld
    call P_UnArchiveThinkers
    call P_UnArchiveSpecials
    ld t0, save_p
    lbu t1, 0(t0)
    li t2, 0x1d
    beq t1, t2, 2f
    FATAL "Bad savegame"
2:  lw t0, setsizeneeded
    beqz t0, 3f
    call R_ExecuteSetViewSize
3:  call R_FillBackScreen
9:  FLEAVE 4
8:  lw a1, loadslot
    la a0, str_nosave
    call I_Error

# ------------------------------------------------------------------ data
.section .rodata
str_version: .asciz "version 109"
str_tclass: .asciz "Unknown tclass %d in savegame"
str_tclass2: .asciz "P_UnarchiveSpecials:Unknown tclass %d in savegame"
str_nosave: .asciz "Saved game %d not found"
.balign 8
# mover kinds: function, file size, struct size, sector offset, flags
# (1 attach to sector, 2 may be paused, 4 active ceiling, 8 active plat), table
sv_kinds:
    .dword T_MoveCeiling
    .word 48, SIZEOF_CEILING, CE_SECTOR, 1|2|4
    .dword tbl_ceiling
    .dword T_VerticalDoor
    .word 40, SIZEOF_DOOR, DR_SECTOR, 1
    .dword tbl_door
    .dword T_MoveFloor
    .word 42, SIZEOF_FLOORMOVE, FL_SECTOR, 1
    .dword tbl_floor
    .dword T_PlatRaise
    .word 56, SIZEOF_PLAT, PT_SECTOR, 1|2|8
    .dword tbl_plat
    .dword T_LightFlash
    .word 36, SIZEOF_LIGHT, LT_SECTOR, 0
    .dword tbl_flash
    .dword T_StrobeFlash
    .word 36, SIZEOF_LIGHT, LT_SECTOR, 0
    .dword tbl_strobe
    .dword T_Glow
    .word 28, SIZEOF_LIGHT, LT_SECTOR, 0
    .dword tbl_glow
.balign 2
tbl_player:
    .half 4, PL_PLAYERSTATE, 0, 53
    .half 220, PL_DAMAGECOUNT, 0, 2
    .half 232, PL_EXTRALIGHT, 0, 3
    .half 244, PL_PSPRITES+PSP_STATE, 3, 1
    .half 248, PL_PSPRITES+PSP_TICS, 0, 3
    .half 260, PL_PSPRITES+SIZEOF_PSP+PSP_STATE, 3, 1
    .half 264, PL_PSPRITES+SIZEOF_PSP+PSP_TICS, 0, 3
    .half 276, PL_DIDSECRET, 0, 1
    .half 0xffff, 0, 0, 0
tbl_mobj:
    .half 12, MO_X, 0, 3
    .half 32, MO_ANGLE, 0, 3
    .half 64, MO_RADIUS, 0, 5
    .half 88, MO_TYPE, 0, 1
    .half 96, MO_TICS, 0, 1
    .half 100, MO_STATE, 3, 1
    .half 104, MO_FLAGS, 0, 4
    .half 124, MO_REACTIONTIME, 0, 2
    .half 132, MO_PLAYER, 5, 1
    .half 136, MO_LASTLOOK, 0, 1
    .half 140, MO_SPAWNPOINT, 6, 10
    .half 0xffff, 0, 0, 0
tbl_ceiling:
    .half 8, TH_FUNC, 4, 1
    .half 12, CE_TYPE, 0, 1
    .half 16, CE_SECTOR, 1, 1
    .half 20, CE_BOTTOMHEIGHT, 0, 7
    .half 0xffff, 0, 0, 0
tbl_door:
    .half 8, TH_FUNC, 4, 1
    .half 12, DR_TYPE, 0, 1
    .half 16, DR_SECTOR, 1, 1
    .half 20, DR_TOPHEIGHT, 0, 5
    .half 0xffff, 0, 0, 0
tbl_floor:
    .half 8, TH_FUNC, 4, 1
    .half 12, FL_TYPE, 0, 2
    .half 20, FL_SECTOR, 1, 1
    .half 24, FL_DIRECTION, 0, 2
    .half 32, FL_TEXTURE, 2, 1
    .half 34, FL_FLOORDESTHEIGHT, 0, 2
    .half 0xffff, 0, 0, 0
tbl_plat:
    .half 8, TH_FUNC, 4, 1
    .half 12, PT_SECTOR, 1, 1
    .half 16, PT_SPEED, 0, 10
    .half 0xffff, 0, 0, 0
tbl_flash:
    .half 8, TH_FUNC, 4, 1
    .half 12, LT_SECTOR, 1, 1
    .half 16, LT_COUNT, 0, 5
    .half 0xffff, 0, 0, 0
tbl_strobe:
    .half 8, TH_FUNC, 4, 1
    .half 12, LT_SECTOR, 1, 1
    .half 16, LT_COUNT, 0, 1
    .half 20, LT_MINLIGHT, 0, 1
    .half 24, LT_MAXLIGHT, 0, 1
    .half 28, LT_DARKTIME, 0, 2
    .half 0xffff, 0, 0, 0
tbl_glow:
    .half 8, TH_FUNC, 4, 1
    .half 12, LT_SECTOR, 1, 1
    .half 16, LT_MINLIGHT, 0, 1
    .half 20, LT_MAXLIGHT, 0, 1
    .half 24, LT_DIRECTION, 0, 1
    .half 0xffff, 0, 0, 0

.section .bss
.balign 16
savebuffer: .space SAVEBUFSIZE
.balign 8
.globl save_p
save_p: .dword 0
sv_base: .dword 0
slotbuf: .space NUMSLOTS*8
slotlen: .space NUMSLOTS*4
loadslot: .word 0
