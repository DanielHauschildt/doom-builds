# defs.inc - shared constants and structure layouts.  Every .s file does
#   .include "defs.inc"
# which also pulls in build/gen.inc (generated: MT_*, S_*, SPR_*, SFX_*, MUS_*,
# TXT_*, MF_*, CHEAT_* and table sizes).
# All 32-bit values live in registers sign-extended (as produced by lw/addw).
.include "gen.inc"

# ---------------------------------------------------------------- numbers
.equ FRACBITS, 16
.equ FRACUNIT, 0x10000
.equ ANG45,  0x20000000
.equ ANG90,  0x40000000
.equ ANG180, 0x80000000
.equ ANG270, 0xC0000000
.equ ANGLETOFINESHIFT, 19
.equ FINEANGLES, 8192
.equ FINEMASK, 8191
.equ MAXINT, 0x7fffffff
.equ MININT, -0x80000000
.equ SCREENWIDTH, 320
.equ SCREENHEIGHT, 200
.equ MAXPLAYERS, 4
.equ TICRATE, 35
.equ MAPBLOCKSHIFT, 23          # FRACBITS+7
.equ MAPBLOCKUNITS, 128
.equ MAXRADIUS, 32*FRACUNIT
.equ MELEERANGE, 64*FRACUNIT
.equ MISSILERANGE, 2048*FRACUNIT
.equ USERANGE, 64*FRACUNIT
.equ VIEWHEIGHT, 41*FRACUNIT
.equ GRAVITY, FRACUNIT
.equ MAXMOVE, 30*FRACUNIT
.equ ONFLOORZ, MININT
.equ ONCEILINGZ, MAXINT

# ---------------------------------------------------------------- enums
# gamemode (edition)
.equ GM_SHAREWARE, 0
.equ GM_REGISTERED, 1
.equ GM_COMMERCIAL, 2
.equ GM_RETAIL, 3
# gameversion
.equ GV_19, 0          # Doom / Doom II 1.9
.equ GV_ULTIMATE, 1    # The Ultimate Doom
# gamestate
.equ GS_LEVEL, 0
.equ GS_INTERMISSION, 1
.equ GS_FINALE, 2
.equ GS_DEMOSCREEN, 3
# gameaction
.equ GA_NOTHING, 0
.equ GA_LOADLEVEL, 1
.equ GA_NEWGAME, 2
.equ GA_LOADGAME, 3
.equ GA_SAVEGAME, 4
.equ GA_PLAYDEMO, 5
.equ GA_COMPLETED, 6
.equ GA_VICTORY, 7
.equ GA_WORLDDONE, 8
.equ GA_SCREENSHOT, 9
# playerstate
.equ PST_LIVE, 0
.equ PST_DEAD, 1
.equ PST_REBORN, 2
# weapons
.equ WP_FIST, 0
.equ WP_PISTOL, 1
.equ WP_SHOTGUN, 2
.equ WP_CHAINGUN, 3
.equ WP_MISSILE, 4
.equ WP_PLASMA, 5
.equ WP_BFG, 6
.equ WP_CHAINSAW, 7
.equ WP_SUPERSHOTGUN, 8
.equ NUMWEAPONS, 9
.equ WP_NOCHANGE, 10
# ammo
.equ AM_CLIP, 0
.equ AM_SHELL, 1
.equ AM_CELL, 2
.equ AM_MISL, 3
.equ NUMAMMO, 4
.equ AM_NOAMMO, 5
# powers
.equ PW_INVULNERABILITY, 0
.equ PW_STRENGTH, 1
.equ PW_INVISIBILITY, 2
.equ PW_IRONFEET, 3
.equ PW_ALLMAP, 4
.equ PW_INFRARED, 5
.equ NUMPOWERS, 6
.equ INVULNTICS, 1050
.equ INVISTICS, 2100
.equ INFRATICS, 4200
.equ IRONTICS, 2100
# cards
.equ IT_BLUECARD, 0
.equ IT_YELLOWCARD, 1
.equ IT_REDCARD, 2
.equ IT_BLUESKULL, 3
.equ IT_YELLOWSKULL, 4
.equ IT_REDSKULL, 5
# player cheats bits
.equ CF_NOCLIP, 1
.equ CF_GODMODE, 2
.equ CF_NOMOMENTUM, 4
# ticcmd buttons
.equ BT_ATTACK, 1
.equ BT_USE, 2
.equ BT_CHANGE, 4
.equ BT_WEAPONMASK, 8+16+32
.equ BT_WEAPONSHIFT, 3
.equ BT_SPECIAL, 128
.equ BT_SPECIALMASK, 3
.equ BTS_PAUSE, 1
.equ BTS_SAVEGAME, 2
.equ BTS_SAVEMASK, 4+8+16
.equ BTS_SAVESHIFT, 2
# line flags
.equ ML_BLOCKING, 1
.equ ML_BLOCKMONSTERS, 2
.equ ML_TWOSIDED, 4
.equ ML_DONTPEGTOP, 8
.equ ML_DONTPEGBOTTOM, 16
.equ ML_SECRET, 32
.equ ML_SOUNDBLOCK, 64
.equ ML_DONTDRAW, 128
.equ ML_MAPPED, 256
# slope types
.equ ST_HORIZONTAL, 0
.equ ST_VERTICAL, 1
.equ ST_POSITIVE, 2
.equ ST_NEGATIVE, 3
# bbox indices (word offsets *4)
.equ BOXTOP, 0
.equ BOXBOTTOM, 4
.equ BOXLEFT, 8
.equ BOXRIGHT, 12
# event types
.equ EV_KEYDOWN, 0
.equ EV_KEYUP, 1
.equ EV_MOUSE, 2
.equ EV_JOYSTICK, 3

# ---------------------------------------------------------------- keys
# Internal key codes (as in the original program): printable keys are their
# lower-case ASCII code; others:
.equ KEY_RIGHTARROW, 0xae
.equ KEY_LEFTARROW, 0xac
.equ KEY_UPARROW, 0xad
.equ KEY_DOWNARROW, 0xaf
.equ KEY_ESCAPE, 27
.equ KEY_ENTER, 13
.equ KEY_TAB, 9
.equ KEY_F1, 0x80+0x3b
.equ KEY_F2, 0x80+0x3c
.equ KEY_F3, 0x80+0x3d
.equ KEY_F4, 0x80+0x3e
.equ KEY_F5, 0x80+0x3f
.equ KEY_F6, 0x80+0x40
.equ KEY_F7, 0x80+0x41
.equ KEY_F8, 0x80+0x42
.equ KEY_F9, 0x80+0x43
.equ KEY_F10, 0x80+0x44
.equ KEY_F11, 0x80+0x57
.equ KEY_F12, 0x80+0x58
.equ KEY_BACKSPACE, 127
.equ KEY_PAUSE, 0xff
.equ KEY_EQUALS, 0x3d
.equ KEY_MINUS, 0x2d
.equ KEY_RSHIFT, 0x80+0x36
.equ KEY_RCTRL, 0x80+0x1d
.equ KEY_RALT, 0x80+0x38

# ---------------------------------------------------------------- tables (generated, see tables.s)
# state_t  (states[NUMSTATES], SIZEOF_STATE = 40)
.equ ST_SPRITE, 0      # w
.equ ST_FRAME, 4       # w  (0x8000 = full bright)
.equ ST_TICS, 8        # w
.equ ST_NUM, 12        # w  own state number
.equ ST_ACTION, 16     # d  code pointer or 0
.equ ST_NEXT, 24       # w  next state number
.equ ST_MISC1, 28      # w
.equ ST_MISC2, 32      # w
# mobjinfo_t (mobjinfo[NUMMOBJTYPES], SIZEOF_MOBJINFO = 96), all words
.equ MI_DOOMEDNUM, 0
.equ MI_SPAWNSTATE, 4
.equ MI_SPAWNHEALTH, 8
.equ MI_SEESTATE, 12
.equ MI_SEESOUND, 16
.equ MI_REACTIONTIME, 20
.equ MI_ATTACKSOUND, 24
.equ MI_PAINSTATE, 28
.equ MI_PAINCHANCE, 32
.equ MI_PAINSOUND, 36
.equ MI_MELEESTATE, 40
.equ MI_MISSILESTATE, 44
.equ MI_DEATHSTATE, 48
.equ MI_XDEATHSTATE, 52
.equ MI_DEATHSOUND, 56
.equ MI_SPEED, 60
.equ MI_RADIUS, 64
.equ MI_HEIGHT, 68
.equ MI_MASS, 72
.equ MI_DAMAGE, 76
.equ MI_ACTIVESOUND, 80
.equ MI_FLAGS, 84
.equ MI_RAISESTATE, 88
# weaponinfo_t (weaponinfo[9], 24 bytes), all words
.equ WI_AMMO, 0
.equ WI_UPSTATE, 4
.equ WI_DOWNSTATE, 8
.equ WI_READYSTATE, 12
.equ WI_ATKSTATE, 16
.equ WI_FLASHSTATE, 20
# sfxinfo_t (sfxinfo[NUMSFX], 32 bytes)
.equ SFX_NAMEPTR, 0    # d
.equ SFX_PRIORITY, 8   # w
.equ SFX_LINK, 12      # w  sfx number played instead, or -1
.equ SFX_PITCH, 16     # w
.equ SFX_VOLUME, 20    # w
.equ SFX_DATA, 24      # d  cached lump pointer (sound module)

# ---------------------------------------------------------------- thinker
.equ TH_PREV, 0        # d
.equ TH_NEXT, 8        # d
.equ TH_FUNC, 16       # d  code pointer called with a0 = thinker; 0 = paused (no turn); -1 = removed (unlinked by P_RunThinkers)
.equ SIZEOF_THINKER, 24

# ---------------------------------------------------------------- mobj_t (224 bytes)
.equ MO_X, 24          # w
.equ MO_Y, 28          # w
.equ MO_Z, 32          # w
.equ MO_SNEXT, 40      # d  sector thing list
.equ MO_SPREV, 48      # d
.equ MO_ANGLE, 56      # w
.equ MO_SPRITE, 60     # w
.equ MO_FRAME, 64      # w  (0x8000 = full bright)
.equ MO_BNEXT, 72      # d  block thing list
.equ MO_BPREV, 80      # d
.equ MO_SUBSECTOR, 88  # d
.equ MO_FLOORZ, 96     # w
.equ MO_CEILINGZ, 100  # w
.equ MO_RADIUS, 104    # w
.equ MO_HEIGHT, 108    # w
.equ MO_MOMX, 112      # w
.equ MO_MOMY, 116      # w
.equ MO_MOMZ, 120      # w
.equ MO_VALIDCOUNT, 124 # w
.equ MO_TYPE, 128      # w
.equ MO_INFO, 136      # d  -> mobjinfo entry
.equ MO_TICS, 144      # w
.equ MO_STATE, 152     # d  -> states entry (never 0 while linked)
.equ MO_FLAGS, 160     # w
.equ MO_HEALTH, 164    # w
.equ MO_MOVEDIR, 168   # w
.equ MO_MOVECOUNT, 172 # w
.equ MO_TARGET, 176    # d
.equ MO_REACTIONTIME, 184 # w
.equ MO_THRESHOLD, 188 # w
.equ MO_PLAYER, 192    # d  -> player_t or 0
.equ MO_LASTLOOK, 200  # w
.equ MO_SPAWNPOINT, 204 # 5 halves: x, y, angle, type, options (mapthing_t)
.equ MO_TRACER, 216    # d
.equ SIZEOF_MOBJ, 224

# mapthing_t (10 bytes, as in the map lump)
.equ MT_XPOS, 0
.equ MT_YPOS, 2
.equ MT_ANGLE, 4
.equ MT_TYPEF, 6
.equ MT_OPTIONS, 8
.equ SIZEOF_MAPTHING, 10

# ---------------------------------------------------------------- player_t (320 bytes)
.equ PL_MO, 0              # d
.equ PL_PLAYERSTATE, 8     # w
.equ PL_CMD, 12            # ticcmd_t, 8 bytes
.equ PL_CMD_FORWARD, 12    # b signed
.equ PL_CMD_SIDE, 13       # b signed
.equ PL_CMD_ANGLETURN, 14  # h signed
.equ PL_CMD_CONSIST, 16    # h
.equ PL_CMD_CHATCHAR, 18   # b
.equ PL_CMD_BUTTONS, 19    # b unsigned
.equ PL_VIEWZ, 20
.equ PL_VIEWHEIGHT, 24
.equ PL_DELTAVIEWHEIGHT, 28
.equ PL_BOB, 32
.equ PL_HEALTH, 36
.equ PL_ARMORPOINTS, 40
.equ PL_ARMORTYPE, 44
.equ PL_POWERS, 48         # 6 words
.equ PL_CARDS, 72          # 6 words
.equ PL_BACKPACK, 96
.equ PL_FRAGS, 100         # 4 words
.equ PL_READYWEAPON, 116
.equ PL_PENDINGWEAPON, 120
.equ PL_WEAPONOWNED, 124   # 9 words
.equ PL_AMMO, 160          # 4 words
.equ PL_MAXAMMO, 176       # 4 words
.equ PL_ATTACKDOWN, 192
.equ PL_USEDOWN, 196
.equ PL_CHEATS, 200
.equ PL_REFIRE, 204
.equ PL_KILLCOUNT, 208
.equ PL_ITEMCOUNT, 212
.equ PL_SECRETCOUNT, 216
.equ PL_MESSAGE, 224       # d  pointer to text or 0
.equ PL_DAMAGECOUNT, 232
.equ PL_BONUSCOUNT, 236
.equ PL_ATTACKER, 240      # d
.equ PL_EXTRALIGHT, 248
.equ PL_FIXEDCOLORMAP, 252
.equ PL_COLORMAP, 256      # player color 0..3
.equ PL_PSPRITES, 264      # 2 x pspdef_t (24 bytes each)
.equ PL_DIDSECRET, 312
.equ SIZEOF_PLAYER, 320
# pspdef_t
.equ PSP_STATE, 0          # d  -> states entry, 0 = empty
.equ PSP_TICS, 8           # w
.equ PSP_SX, 12            # w
.equ PSP_SY, 16            # w
.equ SIZEOF_PSP, 24
.equ PS_WEAPON, 0
.equ PS_FLASH, 1

# ticcmd_t as stored standalone (8 bytes)
.equ TC_FORWARD, 0
.equ TC_SIDE, 1
.equ TC_ANGLETURN, 2
.equ TC_CONSIST, 4
.equ TC_CHATCHAR, 6
.equ TC_BUTTONS, 7
.equ SIZEOF_TICCMD, 8

# event_t (16 bytes)
.equ EVT_TYPE, 0
.equ EVT_DATA1, 4
.equ EVT_DATA2, 8
.equ EVT_DATA3, 12
.equ SIZEOF_EVENT, 16

# ---------------------------------------------------------------- map structures
# vertex_t (8)
.equ VX_X, 0
.equ VX_Y, 4
.equ SIZEOF_VERTEX, 8
# sector_t (128)
.equ SEC_FLOORHEIGHT, 0    # w
.equ SEC_CEILINGHEIGHT, 4  # w
.equ SEC_FLOORPIC, 8       # w (flat number, may be out of range)
.equ SEC_CEILINGPIC, 12    # w
.equ SEC_LIGHTLEVEL, 16    # h signed
.equ SEC_SPECIAL, 18       # h signed
.equ SEC_TAG, 20           # h signed
.equ SEC_SOUNDTRAVERSED, 24 # w
.equ SEC_SOUNDTARGET, 32   # d
.equ SEC_BLOCKBOX, 40      # 4 words: top, bottom, left, right (block coords)
.equ SEC_SOUNDORG, 56      # pseudo object: x at SEC_SOUNDORG+MO_X (=80), y at 84, z at 88
.equ SEC_VALIDCOUNT, 92    # w
.equ SEC_THINGLIST, 96     # d
.equ SEC_SPECIALDATA, 104  # d  attached mover or 0
.equ SEC_LINECOUNT, 112    # w
.equ SEC_LINES, 120        # d  -> array of line pointers (8 bytes each)
.equ SIZEOF_SECTOR, 128
# side_t (32)
.equ SD_TEXTUREOFFSET, 0   # w fixed
.equ SD_ROWOFFSET, 4       # w fixed
.equ SD_TOPTEXTURE, 8      # w
.equ SD_BOTTOMTEXTURE, 12  # w
.equ SD_MIDTEXTURE, 16     # w
.equ SD_SECTOR, 24         # d
.equ SIZEOF_SIDE, 32
# line_t (96)
.equ LN_V1, 0              # d
.equ LN_V2, 8              # d
.equ LN_DX, 16             # w
.equ LN_DY, 20             # w
.equ LN_FLAGS, 24          # h
.equ LN_SPECIAL, 26        # h signed
.equ LN_TAG, 28            # h signed
.equ LN_SIDENUM0, 32       # w
.equ LN_SIDENUM1, 36       # w  -1 = none
.equ LN_BBOX, 40           # 4 words top,bottom,left,right
.equ LN_SLOPETYPE, 56      # w
.equ LN_FRONTSECTOR, 64    # d
.equ LN_BACKSECTOR, 72     # d  0 = none
.equ LN_VALIDCOUNT, 80     # w
.equ LN_SPECIALDATA, 88    # d
.equ SIZEOF_LINE, 96
# seg_t (56)
.equ SG_V1, 0
.equ SG_V2, 8
.equ SG_OFFSET, 16         # w fixed
.equ SG_ANGLE, 20          # w angle
.equ SG_SIDEDEF, 24        # d
.equ SG_LINEDEF, 32        # d
.equ SG_FRONTSECTOR, 40    # d
.equ SG_BACKSECTOR, 48     # d  0 = none (made-up sector for two-sided without back side)
.equ SIZEOF_SEG, 56
# subsector_t (16)
.equ SS_SECTOR, 0          # d
.equ SS_NUMLINES, 8        # w
.equ SS_FIRSTLINE, 12      # w
.equ SIZEOF_SUBSECTOR, 16
# node_t (56)
.equ ND_X, 0
.equ ND_Y, 4
.equ ND_DX, 8
.equ ND_DY, 12
.equ ND_BBOX, 16           # [2][4] words: right box then left box
.equ ND_CHILDREN, 48       # 2 words (unsigned 16-bit values, 0x8000 = subsector)
.equ SIZEOF_NODE, 56
.equ NF_SUBSECTOR, 0x8000

# ---------------------------------------------------------------- movers (thinkers)
# vldoor_t (64)
.equ DR_TYPE, 24
.equ DR_SECTOR, 32         # d
.equ DR_TOPHEIGHT, 40
.equ DR_SPEED, 44
.equ DR_DIRECTION, 48
.equ DR_TOPWAIT, 52
.equ DR_TOPCOUNTDOWN, 56
.equ SIZEOF_DOOR, 64
# floormove_t (64)
.equ FL_TYPE, 24
.equ FL_CRUSH, 28
.equ FL_SECTOR, 32         # d
.equ FL_DIRECTION, 40
.equ FL_NEWSPECIAL, 44
.equ FL_TEXTURE, 48
.equ FL_FLOORDESTHEIGHT, 52
.equ FL_SPEED, 56
.equ SIZEOF_FLOORMOVE, 64
# ceiling_t (72)
.equ CE_TYPE, 24
.equ CE_SECTOR, 32         # d
.equ CE_BOTTOMHEIGHT, 40
.equ CE_TOPHEIGHT, 44
.equ CE_SPEED, 48
.equ CE_CRUSH, 52
.equ CE_DIRECTION, 56
.equ CE_TAG, 60
.equ CE_OLDDIRECTION, 64
.equ SIZEOF_CEILING, 72
# plat_t (72)
.equ PT_SECTOR, 24         # d
.equ PT_SPEED, 32
.equ PT_LOW, 36
.equ PT_HIGH, 40
.equ PT_WAIT, 44
.equ PT_COUNT, 48
.equ PT_STATUS, 52
.equ PT_OLDSTATUS, 56
.equ PT_CRUSH, 60
.equ PT_TAG, 64
.equ PT_TYPE, 68
.equ SIZEOF_PLAT, 72
# light movers (one layout for all kinds, 64)
.equ LT_SECTOR, 24         # d
.equ LT_COUNT, 32
.equ LT_MAXLIGHT, 36
.equ LT_MINLIGHT, 40
.equ LT_MAXTIME, 44
.equ LT_MINTIME, 48
.equ LT_DARKTIME, 52
.equ LT_BRIGHTTIME, 56
.equ LT_DIRECTION, 60
.equ SIZEOF_LIGHT, 64

# ---------------------------------------------------------------- WAD
# lumpinfo entry (24 bytes): name[8] (upper case, zero padded), data ptr (d), size (w)
.equ LI_NAME, 0
.equ LI_DATA, 8
.equ LI_SIZE, 16
.equ SIZEOF_LUMPINFO, 24

# patch_t header
.equ PATCH_WIDTH, 0        # h
.equ PATCH_HEIGHT, 2       # h
.equ PATCH_LEFTOFS, 4      # h
.equ PATCH_TOPOFS, 6       # h
.equ PATCH_COLOFS, 8       # w each

# ---------------------------------------------------------------- macros
# Function prologue/epilogue helpers. FENTER n saves ra and s0..s(n-1)
# (n = 0..12) in a 16-byte aligned frame; FLEAVE n restores and returns.
.macro FENTER n
  .if \n <= 1
    addi sp, sp, -16
  .elseif \n <= 3
    addi sp, sp, -32
  .elseif \n <= 5
    addi sp, sp, -48
  .elseif \n <= 7
    addi sp, sp, -64
  .elseif \n <= 9
    addi sp, sp, -80
  .elseif \n <= 11
    addi sp, sp, -96
  .else
    addi sp, sp, -112
  .endif
  sd ra, 0(sp)
  .if \n >= 1
  sd s0, 8(sp)
  .endif
  .if \n >= 2
  sd s1, 16(sp)
  .endif
  .if \n >= 3
  sd s2, 24(sp)
  .endif
  .if \n >= 4
  sd s3, 32(sp)
  .endif
  .if \n >= 5
  sd s4, 40(sp)
  .endif
  .if \n >= 6
  sd s5, 48(sp)
  .endif
  .if \n >= 7
  sd s6, 56(sp)
  .endif
  .if \n >= 8
  sd s7, 64(sp)
  .endif
  .if \n >= 9
  sd s8, 72(sp)
  .endif
  .if \n >= 10
  sd s9, 80(sp)
  .endif
  .if \n >= 11
  sd s10, 88(sp)
  .endif
  .if \n >= 12
  sd s11, 96(sp)
  .endif
.endm

.macro FLEAVE n
  ld ra, 0(sp)
  .if \n >= 1
  ld s0, 8(sp)
  .endif
  .if \n >= 2
  ld s1, 16(sp)
  .endif
  .if \n >= 3
  ld s2, 24(sp)
  .endif
  .if \n >= 4
  ld s3, 32(sp)
  .endif
  .if \n >= 5
  ld s4, 40(sp)
  .endif
  .if \n >= 6
  ld s5, 48(sp)
  .endif
  .if \n >= 7
  ld s6, 56(sp)
  .endif
  .if \n >= 8
  ld s7, 64(sp)
  .endif
  .if \n >= 9
  ld s8, 72(sp)
  .endif
  .if \n >= 10
  ld s9, 80(sp)
  .endif
  .if \n >= 11
  ld s10, 88(sp)
  .endif
  .if \n >= 12
  ld s11, 96(sp)
  .endif
  .if \n <= 1
    addi sp, sp, 16
  .elseif \n <= 3
    addi sp, sp, 32
  .elseif \n <= 5
    addi sp, sp, 48
  .elseif \n <= 7
    addi sp, sp, 64
  .elseif \n <= 9
    addi sp, sp, 80
  .elseif \n <= 11
    addi sp, sp, 96
  .else
    addi sp, sp, 112
  .endif
  ret
.endm

# FIXMUL rd, ra, rb : rd = FixedMul(ra, rb) (inline; rd may equal ra/rb)
.macro FIXMUL rd, ra, rb
  mul \rd, \ra, \rb
  srai \rd, \rd, 16
  sext.w \rd, \rd
.endm

# FATAL "message" : print message on the serial port and stop (exit status 1)
.macro FATAL msg
  .pushsection .rodata
  9000: .asciz "\msg"
  .popsection
  la a0, 9000b
  call I_Error
.endm

# ---------------------------------------------------------------- intermission parameters (wbstartstruct_t, 200 bytes)
.equ WB_EPSD, 0            # episode - 1 (0-based, as in the original)
.equ WB_DIDSECRET, 4
.equ WB_LAST, 8            # completed map - 1
.equ WB_NEXT, 12           # next map - 1
.equ WB_MAXKILLS, 16
.equ WB_MAXITEMS, 20
.equ WB_MAXSECRET, 24
.equ WB_MAXFRAGS, 28
.equ WB_PARTIME, 32        # tics
.equ WB_PNUM, 36
.equ WB_PLYR, 40           # 4 x wbplayerstruct_t (40 bytes)
.equ WBP_IN, 0
.equ WBP_SKILLS, 4
.equ WBP_SITEMS, 8
.equ WBP_SSECRET, 12
.equ WBP_STIME, 16
.equ WBP_FRAGS, 20         # 4 words
.equ WBP_SCORE, 36
.equ SIZEOF_WBPLAYER, 40
.equ SIZEOF_WBSTART, 200
