// p_saveg.S - saved game archive / unarchive (chapter 12 §5 format, §6 loading).
// All functions take x0 = save pointer and return x0 = advanced save pointer.
// The save buffer must be 4-aligned so that "offset in file" alignment equals pointer alignment.
.include "doom.inc"

.equ PSG_MAXCEILINGS, 30         // size of agent E's activeceilings array (classic MAXCEILINGS), x entries
.equ PSG_MOBJ_BYTES, 154
.equ PSG_PLAYER_BYTES, 280

// field descriptor types
.equ FD_W, 0                     // 4-byte word
.equ FD_SEC, 1                   // sector pointer stored as sector number (4 bytes)
.equ FD_H, 2                     // 2-byte value (struct holds a word, sign extended on load)
.equ FD_END, 0xff

// ---------------------------------------------------------------- helpers
// pad with zero bytes until x0 is a multiple of 4 (writing)
.macro PADW
1:  tst     x0, #3
    b.eq    2f
    strb    wzr, [x0], #1
    b       1b
2:
.endm
// skip to multiple of 4 (reading)
.macro PADR
    add     x0, x0, #3
    and     x0, x0, #~3
.endm

// check x0 against the savegame limit (writing) - fatal error "Savegame buffer overrun"
psg_checklimit:
    adrl    x9, savebuffer_limit
    ldr     x9, [x9]
    cmp     x0, x9
    b.hi    1f
    ret
1:  adrl    x0, .Lpsg_overrun
    b       I_Error

// ================================================================ players (§5.2)
func P_ArchivePlayers
    fenter
    mov     x19, x0
    mov     w20, #0
.Lap_loop:
    adrl    x1, playeringame
    ldr     w1, [x1, w20, uxtw #2]
    cbz     w1, .Lap_next
    mov     x0, x19
    PADW
    mov     x19, x0
    mov     w2, #PLAYER_SIZE
    adrl    x21, players
    umaddl  x21, w20, w2, x21
    str     wzr, [x19, #0]                  // unused (body)
    // offsets 4..215 = player_t PL_PLAYERSTATE..PL_SECRETCOUNT (contiguous)
    mov     x2, #0
1:  add     x3, x21, #PL_PLAYERSTATE
    ldr     w4, [x3, x2]
    add     x3, x19, #4
    str     w4, [x3, x2]
    add     x2, x2, #4
    cmp     x2, #(PL_SECRETCOUNT + 4 - PL_PLAYERSTATE)
    b.lo    1b
    str     wzr, [x19, #216]                // message (unused)
    ldr     w4, [x21, #PL_DAMAGECOUNT]
    str     w4, [x19, #220]
    ldr     w4, [x21, #PL_BONUSCOUNT]
    str     w4, [x19, #224]
    str     wzr, [x19, #228]                // attacker (unused)
    ldr     w4, [x21, #PL_EXTRALIGHT]
    str     w4, [x19, #232]
    ldr     w4, [x21, #PL_FIXEDCOLORMAP]
    str     w4, [x19, #236]
    ldr     w4, [x21, #PL_COLORMAP]
    str     w4, [x19, #240]
    // psprites: state number (0 = none), tics, sx, sy
    mov     x22, #0
2:  mov     x3, #PSP_SIZE
    madd    x3, x22, x3, x21
    add     x3, x3, #PL_PSPRITES
    add     x5, x19, #244
    add     x5, x5, x22, lsl #4
    ldr     x4, [x3, #PSP_STATE]
    cbz     x4, 3f
    adrl    x6, states
    sub     x4, x4, x6
    mov     x6, #STATE_SIZE
    udiv    x4, x4, x6
3:  str     w4, [x5, #0]
    ldr     w4, [x3, #PSP_TICS]
    str     w4, [x5, #4]
    ldr     w4, [x3, #PSP_SX]
    str     w4, [x5, #8]
    ldr     w4, [x3, #PSP_SY]
    str     w4, [x5, #12]
    add     x22, x22, #1
    cmp     x22, #NUMPSPRITES
    b.lo    2b
    ldr     w4, [x21, #PL_DIDSECRET]
    str     w4, [x19, #276]
    add     x19, x19, #PSG_PLAYER_BYTES
.Lap_next:
    add     w20, w20, #1
    cmp     w20, #MAXPLAYERS
    b.lo    .Lap_loop
    mov     x0, x19
    fexit

func P_UnArchivePlayers
    fenter
    mov     x19, x0
    mov     w20, #0
.Lup_loop:
    adrl    x1, playeringame
    ldr     w1, [x1, w20, uxtw #2]
    cbz     w1, .Lup_next
    mov     x0, x19
    PADR
    mov     x19, x0
    mov     w2, #PLAYER_SIZE
    adrl    x21, players
    umaddl  x21, w20, w2, x21
    mov     x2, #0
1:  add     x3, x19, #4
    ldr     w4, [x3, x2]
    add     x3, x21, #PL_PLAYERSTATE
    str     w4, [x3, x2]
    add     x2, x2, #4
    cmp     x2, #(PL_SECRETCOUNT + 4 - PL_PLAYERSTATE)
    b.lo    1b
    ldr     w4, [x19, #220]
    str     w4, [x21, #PL_DAMAGECOUNT]
    ldr     w4, [x19, #224]
    str     w4, [x21, #PL_BONUSCOUNT]
    ldr     w4, [x19, #232]
    str     w4, [x21, #PL_EXTRALIGHT]
    ldr     w4, [x19, #236]
    str     w4, [x21, #PL_FIXEDCOLORMAP]
    ldr     w4, [x19, #240]
    str     w4, [x21, #PL_COLORMAP]
    mov     x22, #0
2:  mov     x3, #PSP_SIZE
    madd    x3, x22, x3, x21
    add     x3, x3, #PL_PSPRITES
    add     x5, x19, #244
    add     x5, x5, x22, lsl #4
    ldr     w4, [x5, #0]
    mov     x6, #0
    cbz     w4, 3f
    adrl    x6, states
    mov     w7, #STATE_SIZE
    umaddl  x6, w4, w7, x6
3:  str     x6, [x3, #PSP_STATE]
    ldr     w4, [x5, #4]
    str     w4, [x3, #PSP_TICS]
    ldr     w4, [x5, #8]
    str     w4, [x3, #PSP_SX]
    ldr     w4, [x5, #12]
    str     w4, [x3, #PSP_SY]
    add     x22, x22, #1
    cmp     x22, #NUMPSPRITES
    b.lo    2b
    ldr     w4, [x19, #276]
    str     w4, [x21, #PL_DIDSECRET]
    // §6.1 step 6: no body for now, no attacker, no message
    str     xzr, [x21, #PL_MO]
    str     xzr, [x21, #PL_MESSAGE]
    str     xzr, [x21, #PL_ATTACKER]
    add     x19, x19, #PSG_PLAYER_BYTES
.Lup_next:
    add     w20, w20, #1
    cmp     w20, #MAXPLAYERS
    b.lo    .Lup_loop
    mov     x0, x19
    fexit

// ================================================================ map (§5.3), 2-byte signed values, no alignment
func P_ArchiveWorld
    ldrw    w1, numsectors
    adrl    x2, sectors
    ldr     x2, [x2]
1:  cbz     w1, 2f
    ldr     w3, [x2, #SEC_FLOORHEIGHT]
    asr     w3, w3, #FRACBITS
    strh    w3, [x0], #2
    ldr     w3, [x2, #SEC_CEILINGHEIGHT]
    asr     w3, w3, #FRACBITS
    strh    w3, [x0], #2
    ldrh    w3, [x2, #SEC_FLOORPIC]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #SEC_CEILINGPIC]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #SEC_LIGHTLEVEL]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #SEC_SPECIAL]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #SEC_TAG]
    strh    w3, [x0], #2
    add     x2, x2, #SECTOR_SIZE
    sub     w1, w1, #1
    b       1b
2:  ldrw    w1, numlines
    adrl    x2, lines
    ldr     x2, [x2]
    adrl    x4, sides
    ldr     x4, [x4]
3:  cbz     w1, 6f
    ldrh    w3, [x2, #LN_FLAGS]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #LN_SPECIAL]
    strh    w3, [x0], #2
    ldrh    w3, [x2, #LN_TAG]
    strh    w3, [x0], #2
    mov     x5, #0
4:  add     x6, x2, #LN_SIDENUM0
    ldr     w6, [x6, x5, lsl #2]
    cmn     w6, #1
    b.eq    5f
    mov     w7, #SIDE_SIZE
    smaddl  x6, w6, w7, x4
    ldr     w3, [x6, #SD_TEXTUREOFFSET]
    asr     w3, w3, #FRACBITS
    strh    w3, [x0], #2
    ldr     w3, [x6, #SD_ROWOFFSET]
    asr     w3, w3, #FRACBITS
    strh    w3, [x0], #2
    ldrh    w3, [x6, #SD_TOPTEXTURE]
    strh    w3, [x0], #2
    ldrh    w3, [x6, #SD_BOTTOMTEXTURE]
    strh    w3, [x0], #2
    ldrh    w3, [x6, #SD_MIDTEXTURE]
    strh    w3, [x0], #2
5:  add     x5, x5, #1
    cmp     x5, #2
    b.lo    4b
    add     x2, x2, #LINE_SIZE
    sub     w1, w1, #1
    b       3b
6:  b       psg_checklimit

func P_UnArchiveWorld
    ldrw    w1, numsectors
    adrl    x2, sectors
    ldr     x2, [x2]
1:  cbz     w1, 2f
    ldrsh   w3, [x0], #2
    lsl     w3, w3, #FRACBITS
    str     w3, [x2, #SEC_FLOORHEIGHT]
    ldrsh   w3, [x0], #2
    lsl     w3, w3, #FRACBITS
    str     w3, [x2, #SEC_CEILINGHEIGHT]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #SEC_FLOORPIC]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #SEC_CEILINGPIC]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #SEC_LIGHTLEVEL]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #SEC_SPECIAL]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #SEC_TAG]
    // §6.1 step 7 / §6.2: no mover attached, no sound target, noise value 0
    str     xzr, [x2, #SEC_SPECIALDATA]
    str     xzr, [x2, #SEC_SOUNDTARGET]
    str     wzr, [x2, #SEC_SOUNDTRAVERSED]
    add     x2, x2, #SECTOR_SIZE
    sub     w1, w1, #1
    b       1b
2:  ldrw    w1, numlines
    adrl    x2, lines
    ldr     x2, [x2]
    adrl    x4, sides
    ldr     x4, [x4]
3:  cbz     w1, 6f
    ldrh    w3, [x0], #2
    strh    w3, [x2, #LN_FLAGS]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #LN_SPECIAL]
    ldrh    w3, [x0], #2
    strh    w3, [x2, #LN_TAG]
    mov     x5, #0
4:  add     x6, x2, #LN_SIDENUM0
    ldr     w6, [x6, x5, lsl #2]
    cmn     w6, #1
    b.eq    5f
    mov     w7, #SIDE_SIZE
    smaddl  x6, w6, w7, x4
    ldrsh   w3, [x0], #2
    lsl     w3, w3, #FRACBITS
    str     w3, [x6, #SD_TEXTUREOFFSET]
    ldrsh   w3, [x0], #2
    lsl     w3, w3, #FRACBITS
    str     w3, [x6, #SD_ROWOFFSET]
    ldrh    w3, [x0], #2
    strh    w3, [x6, #SD_TOPTEXTURE]
    ldrh    w3, [x0], #2
    strh    w3, [x6, #SD_BOTTOMTEXTURE]
    ldrh    w3, [x0], #2
    strh    w3, [x6, #SD_MIDTEXTURE]
5:  add     x5, x5, #1
    cmp     x5, #2
    b.lo    4b
    add     x2, x2, #LINE_SIZE
    sub     w1, w1, #1
    b       3b
6:  ret

// ================================================================ objects (§5.4)
func P_ArchiveThinkers
    fenter
    mov     x19, x0
    adrl    x20, thinkercap
    ldr     x21, [x20, #TH_NEXT]
.Lat_loop:
    cmp     x21, x20
    b.eq    .Lat_done
    ldr     x1, [x21, #TH_FUNC]
    adrl    x2, P_MobjThinker
    cmp     x1, x2
    b.ne    .Lat_next
    mov     w1, #1
    strb    w1, [x19], #1
    mov     x0, x19
    PADW
    mov     x19, x0
    mov     w1, #0
    mov     x2, #PSG_MOBJ_BYTES
    bl      memset
    ldr     w1, [x21, #MO_X]
    str     w1, [x19, #12]
    ldr     w1, [x21, #MO_Y]
    str     w1, [x19, #16]
    ldr     w1, [x21, #MO_Z]
    str     w1, [x19, #20]
    ldr     w1, [x21, #MO_ANGLE]
    str     w1, [x19, #32]
    ldr     w1, [x21, #MO_SPRITE]
    str     w1, [x19, #36]
    ldr     w1, [x21, #MO_FRAME]
    str     w1, [x19, #40]
    ldr     w1, [x21, #MO_RADIUS]
    str     w1, [x19, #64]
    ldr     w1, [x21, #MO_HEIGHT]
    str     w1, [x19, #68]
    ldr     w1, [x21, #MO_MOMX]
    str     w1, [x19, #72]
    ldr     w1, [x21, #MO_MOMY]
    str     w1, [x19, #76]
    ldr     w1, [x21, #MO_MOMZ]
    str     w1, [x19, #80]
    ldr     w1, [x21, #MO_TYPE]
    str     w1, [x19, #88]
    ldr     w1, [x21, #MO_TICS]
    str     w1, [x19, #96]
    ldr     x1, [x21, #MO_STATE]
    adrl    x2, states
    sub     x1, x1, x2
    mov     x2, #STATE_SIZE
    sdiv    x1, x1, x2
    str     w1, [x19, #100]
    ldr     w1, [x21, #MO_FLAGS]
    str     w1, [x19, #104]
    ldr     w1, [x21, #MO_HEALTH]
    str     w1, [x19, #108]
    ldr     w1, [x21, #MO_MOVEDIR]
    str     w1, [x19, #112]
    ldr     w1, [x21, #MO_MOVECOUNT]
    str     w1, [x19, #116]
    ldr     w1, [x21, #MO_REACTIONTIME]
    str     w1, [x19, #124]
    ldr     w1, [x21, #MO_THRESHOLD]
    str     w1, [x19, #128]
    ldr     x1, [x21, #MO_PLAYER]
    cbz     x1, 1f
    adrl    x2, players
    sub     x1, x1, x2
    mov     x2, #PLAYER_SIZE
    udiv    x1, x1, x2
    add     x1, x1, #1
1:  str     w1, [x19, #132]
    ldr     w1, [x21, #MO_LASTLOOK]
    str     w1, [x19, #136]
    ldr     x1, [x21, #MO_SPAWNPOINT]       // 10 bytes: 8 + 2
    str     x1, [x19, #140]
    ldrh    w1, [x21, #MO_SPAWNPOINT+8]
    strh    w1, [x19, #148]
    add     x19, x19, #PSG_MOBJ_BYTES
    mov     x0, x19
    bl      psg_checklimit
.Lat_next:
    ldr     x21, [x21, #TH_NEXT]
    b       .Lat_loop
.Lat_done:
    strb    wzr, [x19], #1                  // end of objects
    mov     x0, x19
    fexit

func P_UnArchiveThinkers
    fenter
    mov     x19, x0
    // §6.1 step 8: remove all objects of the fresh level (ordinary removal); movers are dropped
    adrl    x20, thinkercap
    ldr     x21, [x20, #TH_NEXT]
1:  cmp     x21, x20
    b.eq    2f
    ldr     x22, [x21, #TH_NEXT]
    ldr     x1, [x21, #TH_FUNC]
    adrl    x2, P_MobjThinker
    cmp     x1, x2
    b.ne    3f
    mov     x0, x21
    bl      P_RemoveMobj
3:  mov     x21, x22
    b       1b
2:  bl      P_InitThinkers
.Lut_loop:
    ldrb    w1, [x19], #1
    cbz     w1, .Lut_done
    cmp     w1, #1
    b.ne    .Lut_bad
    mov     x0, x19
    PADR
    mov     x19, x0
    mov     x0, #MOBJ_SIZE
    bl      Z_LevelMalloc
    mov     x21, x0
    ldr     w1, [x19, #12]
    str     w1, [x21, #MO_X]
    ldr     w1, [x19, #16]
    str     w1, [x21, #MO_Y]
    ldr     w1, [x19, #20]
    str     w1, [x21, #MO_Z]
    ldr     w1, [x19, #32]
    str     w1, [x21, #MO_ANGLE]
    ldr     w1, [x19, #36]
    str     w1, [x21, #MO_SPRITE]
    ldr     w1, [x19, #40]
    str     w1, [x21, #MO_FRAME]
    ldr     w1, [x19, #64]
    str     w1, [x21, #MO_RADIUS]
    ldr     w1, [x19, #68]
    str     w1, [x21, #MO_HEIGHT]
    ldr     w1, [x19, #72]
    str     w1, [x21, #MO_MOMX]
    ldr     w1, [x19, #76]
    str     w1, [x21, #MO_MOMY]
    ldr     w1, [x19, #80]
    str     w1, [x21, #MO_MOMZ]
    ldr     w1, [x19, #88]
    str     w1, [x21, #MO_TYPE]
    adrl    x2, mobjinfo
    mov     w3, #MI_SIZE
    smaddl  x2, w1, w3, x2
    str     x2, [x21, #MO_INFO]
    ldr     w1, [x19, #96]
    str     w1, [x21, #MO_TICS]
    ldr     w1, [x19, #100]
    adrl    x2, states
    mov     w3, #STATE_SIZE
    smaddl  x2, w1, w3, x2
    str     x2, [x21, #MO_STATE]
    ldr     w1, [x19, #104]
    str     w1, [x21, #MO_FLAGS]
    ldr     w1, [x19, #108]
    str     w1, [x21, #MO_HEALTH]
    ldr     w1, [x19, #112]
    str     w1, [x21, #MO_MOVEDIR]
    ldr     w1, [x19, #116]
    str     w1, [x21, #MO_MOVECOUNT]
    ldr     w1, [x19, #124]
    str     w1, [x21, #MO_REACTIONTIME]
    ldr     w1, [x19, #128]
    str     w1, [x21, #MO_THRESHOLD]
    ldr     w1, [x19, #136]
    str     w1, [x21, #MO_LASTLOOK]
    ldr     x1, [x19, #140]
    str     x1, [x21, #MO_SPAWNPOINT]
    ldrh    w1, [x19, #148]
    strh    w1, [x21, #MO_SPAWNPOINT+8]
    // no target, no second target (zeroed by Z_LevelMalloc); player's body
    ldr     w1, [x19, #132]
    cbz     w1, 4f
    sub     w1, w1, #1
    adrl    x2, players
    mov     w3, #PLAYER_SIZE
    umaddl  x2, w1, w3, x2
    str     x2, [x21, #MO_PLAYER]
    str     x21, [x2, #PL_MO]
4:  mov     x0, x21
    bl      P_SetThingPosition
    ldr     x1, [x21, #MO_SUBSECTOR]
    ldr     x1, [x1, #SS_SECTOR]
    ldr     w2, [x1, #SEC_FLOORHEIGHT]
    str     w2, [x21, #MO_FLOORZ]
    ldr     w2, [x1, #SEC_CEILINGHEIGHT]
    str     w2, [x21, #MO_CEILINGZ]
    adrl    x1, P_MobjThinker
    str     x1, [x21, #TH_FUNC]
    mov     x0, x21
    bl      P_AddThinker
    add     x19, x19, #PSG_MOBJ_BYTES
    b       .Lut_loop
.Lut_bad:
    adrl    x0, .Lpsg_badclass
    bl      I_Error
.Lut_done:
    mov     x0, x19
    fexit

// ================================================================ movers (§5.5)
// kind table: thinker function, allocation size, descriptor
.section .data.rel.ro, "aw"
.balign 8
.Lpsg_kinds:
    .quad T_MoveCeiling, CEILING_SIZE, .Ld_ceiling
    .quad T_VerticalDoor, DOOR_SIZE, .Ld_door
    .quad T_MoveFloor, FLOOR_SIZE, .Ld_floor
    .quad T_PlatRaise, PLAT_SIZE, .Ld_plat
    .quad T_LightFlash, LIGHTFLASH_SIZE, .Ld_flash
    .quad T_StrobeFlash, STROBE_SIZE, .Ld_strobe
    .quad T_Glow, GLOW_SIZE, .Ld_glow
.Ld_ceiling:
    .byte CL_TYPE, FD_W, CL_SECTOR, FD_SEC, CL_BOTTOMHEIGHT, FD_W, CL_TOPHEIGHT, FD_W, CL_SPEED, FD_W
    .byte CL_CRUSH, FD_W, CL_DIRECTION, FD_W, CL_TAG, FD_W, CL_OLDDIRECTION, FD_W, FD_END
.Ld_door:
    .byte DR_TYPE, FD_W, DR_SECTOR, FD_SEC, DR_TOPHEIGHT, FD_W, DR_SPEED, FD_W, DR_DIRECTION, FD_W
    .byte DR_TOPWAIT, FD_W, DR_TOPCOUNTDOWN, FD_W, FD_END
.Ld_floor:
    .byte FL_TYPE, FD_W, FL_CRUSH, FD_W, FL_SECTOR, FD_SEC, FL_DIRECTION, FD_W, FL_NEWSPECIAL, FD_W
    .byte FL_TEXTURE, FD_H, FL_FLOORDESTHEIGHT, FD_W, FL_SPEED, FD_W, FD_END
.Ld_plat:
    .byte PT_SECTOR, FD_SEC, PT_SPEED, FD_W, PT_LOW, FD_W, PT_HIGH, FD_W, PT_WAIT, FD_W, PT_COUNT, FD_W
    .byte PT_STATUS, FD_W, PT_OLDSTATUS, FD_W, PT_CRUSH, FD_W, PT_TAG, FD_W, PT_TYPE, FD_W, FD_END
.Ld_flash:
    .byte LF_SECTOR, FD_SEC, LF_COUNT, FD_W, LF_MAXLIGHT, FD_W, LF_MINLIGHT, FD_W, LF_MAXTIME, FD_W
    .byte LF_MINTIME, FD_W, FD_END
.Ld_strobe:
    .byte SB_SECTOR, FD_SEC, SB_COUNT, FD_W, SB_MINLIGHT, FD_W, SB_MAXLIGHT, FD_W, SB_DARKTIME, FD_W
    .byte SB_BRIGHTTIME, FD_W, FD_END
.Ld_glow:
    .byte GL_SECTOR, FD_SEC, GL_MINLIGHT, FD_W, GL_MAXLIGHT, FD_W, GL_DIRECTION, FD_W, FD_END
.text

func P_ArchiveSpecials
    fenter
    mov     x19, x0
    adrl    x20, thinkercap
    ldr     x21, [x20, #TH_NEXT]
.Las_loop:
    cmp     x21, x20
    b.eq    .Las_done
    ldr     x1, [x21, #TH_FUNC]
    cbnz    x1, 2f
    // paused: stored only if it is an active (paused) ceiling. Paused lifts are not stored.
    adrl    x2, activeceilings
    mov     x3, #0
1:  ldr     x4, [x2, x3, lsl #3]
    cmp     x4, x21
    b.eq    .Las_pausedceil
    add     x3, x3, #1
    cmp     x3, #PSG_MAXCEILINGS
    b.lo    1b
    b       .Las_next
.Las_pausedceil:
    mov     w22, #0                         // kind 0
    mov     w23, #0                         // paused
    b       .Las_write
2:  adrl    x2, .Lpsg_kinds
    mov     w22, #0
3:  ldr     x4, [x2]
    cmp     x4, x1
    b.eq    4f
    add     x2, x2, #24
    add     w22, w22, #1
    cmp     w22, #7
    b.lo    3b
    b       .Las_next                       // not stored (objects, fire flicker, others)
4:  mov     w23, #1                         // running
.Las_write:
    strb    w22, [x19], #1
    mov     x0, x19
    PADW
    mov     x19, x0
    str     xzr, [x19, #0]
    str     w23, [x19, #8]
    adrl    x2, .Lpsg_kinds
    mov     w3, #24
    umaddl  x2, w22, w3, x2
    ldr     x2, [x2, #16]                   // descriptor
    add     x0, x19, #12
5:  ldrb    w3, [x2], #1                    // struct offset
    cmp     w3, #FD_END
    b.eq    8f
    ldrb    w4, [x2], #1                    // type
    cmp     w4, #FD_SEC
    b.eq    6f
    cmp     w4, #FD_H
    b.eq    7f
    ldr     w5, [x21, x3]
    str     w5, [x0], #4
    b       5b
6:  ldr     x5, [x21, x3]
    adrl    x6, sectors
    ldr     x6, [x6]
    sub     x5, x5, x6
    mov     x6, #SECTOR_SIZE
    sdiv    x5, x5, x6
    str     w5, [x0], #4
    b       5b
7:  ldr     w5, [x21, x3]
    strh    w5, [x0], #2
    b       5b
8:  mov     x19, x0
    bl      psg_checklimit
.Las_next:
    ldr     x21, [x21, #TH_NEXT]
    b       .Las_loop
.Las_done:
    mov     w1, #7
    strb    w1, [x19], #1
    mov     x0, x19
    fexit

func P_UnArchiveSpecials
    fenter
    mov     x19, x0
.Lus_loop:
    ldrb    w22, [x19], #1
    cmp     w22, #7
    b.eq    .Lus_done
    b.hi    .Lus_bad
    mov     x0, x19
    PADR
    mov     x19, x0
    adrl    x23, .Lpsg_kinds
    mov     w3, #24
    umaddl  x23, w22, w3, x23               // x23 = kind entry
    ldr     x0, [x23, #8]
    bl      Z_LevelMalloc
    mov     x21, x0
    ldr     w24, [x19, #8]                  // running flag
    ldr     x2, [x23, #16]
    add     x0, x19, #12
5:  ldrb    w3, [x2], #1
    cmp     w3, #FD_END
    b.eq    8f
    ldrb    w4, [x2], #1
    cmp     w4, #FD_SEC
    b.eq    6f
    cmp     w4, #FD_H
    b.eq    7f
    ldr     w5, [x0], #4
    str     w5, [x21, x3]
    b       5b
6:  ldr     w5, [x0], #4
    adrl    x6, sectors
    ldr     x6, [x6]
    mov     w7, #SECTOR_SIZE
    smaddl  x5, w5, w7, x6
    str     x5, [x21, x3]
    b       5b
7:  ldrsh   w5, [x0], #2
    str     w5, [x21, x3]
    b       5b
8:  mov     x19, x0
    // thinker function: ceilings and lifts keep "paused"; others always run
    ldr     x1, [x23, #0]
    cmp     w22, #0
    b.eq    9f
    cmp     w22, #3
    b.ne    10f
9:  cbnz    w24, 10f
    mov     x1, #0
10: str     x1, [x21, #TH_FUNC]
    // attach ceilings, doors, floors and lifts to their sector
    cmp     w22, #3
    b.hi    11f
    // sector pointer: first descriptor entry of type FD_SEC
    ldr     x2, [x23, #16]
12: ldrb    w3, [x2], #1
    ldrb    w4, [x2], #1
    cmp     w4, #FD_SEC
    b.ne    12b
    ldr     x5, [x21, x3]
    str     x21, [x5, #SEC_SPECIALDATA]
11: mov     x0, x21
    bl      P_AddThinker
    cmp     w22, #0
    b.ne    13f
    mov     x0, x21
    bl      P_AddActiveCeiling
    b       .Lus_loop
13: cmp     w22, #3
    b.ne    .Lus_loop
    mov     x0, x21
    bl      P_AddActivePlat
    b       .Lus_loop
.Lus_bad:
    adrl    x0, .Lpsg_badspecial
    mov     w1, w22
    bl      I_Error
.Lus_done:
    mov     x0, x19
    fexit

// ---------------------------------------------------------------- data
.data
.balign 8
.global savebuffer_limit
savebuffer_limit: .quad 0xffffffffffffffff     // set by g_game before archiving

.section .rodata
.Lpsg_overrun:    .asciz "Savegame buffer overrun"
.Lpsg_badclass:   .asciz "Unknown tclass %i in savegame"
.Lpsg_badspecial: .asciz "P_UnarchiveSpecials:Unknown tclass %i in savegame"
