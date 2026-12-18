// doom.inc - shared definitions for every module. Read ARCH.md first.
// Include with:  .include "doom.inc"   (the Makefile passes -I for src/ and build/gen/)
// Do NOT add module-private things here; put them in your own .S file.

.include "info.inc"            // generated: MT_*, S_*, SPR_*, sfx_*, mus_*, MF_*, NUMSTATES ...

// ------------------------------------------------------------------ numbers
.equ FRACBITS, 16
.equ FRACUNIT, 65536
.equ ANG45,  0x20000000
.equ ANG90,  0x40000000
.equ ANG180, 0x80000000
.equ ANG270, 0xC0000000
.equ ANGLETOFINESHIFT, 19
.equ FINEANGLES, 8192
.equ FINEMASK, 8191
.equ MAXINT, 0x7fffffff
.equ MININT, 0x80000000

// ------------------------------------------------------------------ screen
.equ SCREENWIDTH, 320
.equ SCREENHEIGHT, 200
.equ SBARHEIGHT, 32

// ------------------------------------------------------------------ game constants
.equ MAXPLAYERS, 4
.equ TICRATE, 35
// gamemode
.equ GM_SHAREWARE, 0
.equ GM_REGISTERED, 1
.equ GM_COMMERCIAL, 2
.equ GM_RETAIL, 3
// gameversion (chapter 16 numbering)
.equ GV_1_9, 6
.equ GV_ULTIMATE, 8
// gamestate
.equ GS_LEVEL, 0
.equ GS_INTERMISSION, 1
.equ GS_FINALE, 2
.equ GS_DEMOSCREEN, 3
// gameaction (pending change)
.equ ga_nothing, 0
.equ ga_loadlevel, 1
.equ ga_newgame, 2
.equ ga_loadgame, 3
.equ ga_savegame, 4
.equ ga_playdemo, 5
.equ ga_completed, 6
.equ ga_victory, 7
.equ ga_worlddone, 8
.equ ga_screenshot, 9
// skill
.equ sk_baby, 0
.equ sk_easy, 1
.equ sk_medium, 2
.equ sk_hard, 3
.equ sk_nightmare, 4
// playerstate
.equ PST_LIVE, 0
.equ PST_DEAD, 1
.equ PST_REBORN, 2
// weapons
.equ wp_fist, 0
.equ wp_pistol, 1
.equ wp_shotgun, 2
.equ wp_chaingun, 3
.equ wp_missile, 4
.equ wp_plasma, 5
.equ wp_bfg, 6
.equ wp_chainsaw, 7
.equ wp_supershotgun, 8
.equ NUMWEAPONS, 9
.equ wp_nochange, 10
// ammo
.equ am_clip, 0
.equ am_shell, 1
.equ am_cell, 2
.equ am_misl, 3
.equ NUMAMMO, 4
.equ am_noammo, 5
// cards
.equ it_bluecard, 0
.equ it_yellowcard, 1
.equ it_redcard, 2
.equ it_blueskull, 3
.equ it_yellowskull, 4
.equ it_redskull, 5
.equ NUMCARDS, 6
// powers
.equ pw_invulnerability, 0
.equ pw_strength, 1
.equ pw_invisibility, 2
.equ pw_ironfeet, 3
.equ pw_allmap, 4
.equ pw_infrared, 5
.equ NUMPOWERS, 6
.equ INVULNTICS, 30*35
.equ INVISTICS, 60*35
.equ INFRATICS, 120*35
.equ IRONTICS, 60*35
// player cheats bits
.equ CF_NOCLIP, 1
.equ CF_GODMODE, 2
.equ CF_NOMOMENTUM, 4
// ticcmd buttons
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
// psprites
.equ ps_weapon, 0
.equ ps_flash, 1
.equ NUMPSPRITES, 2
// map line flags
.equ ML_BLOCKING, 1
.equ ML_BLOCKMONSTERS, 2
.equ ML_TWOSIDED, 4
.equ ML_DONTPEGTOP, 8
.equ ML_DONTPEGBOTTOM, 16
.equ ML_SECRET, 32
.equ ML_SOUNDBLOCK, 64
.equ ML_DONTDRAW, 128
.equ ML_MAPPED, 256
// slope types
.equ ST_HORIZONTAL, 0
.equ ST_VERTICAL, 1
.equ ST_POSITIVE, 2
.equ ST_NEGATIVE, 3
// bbox indices (each 4 bytes)
.equ BOXTOP, 0
.equ BOXBOTTOM, 1
.equ BOXLEFT, 2
.equ BOXRIGHT, 3
// node child flag
.equ NF_SUBSECTOR, 0x8000
// directions (chapter 06)
.equ DI_EAST, 0
.equ DI_NORTHEAST, 1
.equ DI_NORTH, 2
.equ DI_NORTHWEST, 3
.equ DI_WEST, 4
.equ DI_SOUTHWEST, 5
.equ DI_SOUTH, 6
.equ DI_SOUTHEAST, 7
.equ DI_NODIR, 8
// physics
.equ MAXRADIUS, 32*FRACUNIT
.equ MAPBLOCKUNITS, 128
.equ MAPBLOCKSHIFT, FRACBITS+7
.equ VIEWHEIGHT, 41*FRACUNIT
.equ GRAVITY, FRACUNIT
.equ MAXMOVE, 30*FRACUNIT
.equ USERANGE, 64*FRACUNIT
.equ MELEERANGE, 64*FRACUNIT
.equ MISSILERANGE, 32*64*FRACUNIT
.equ ONFLOORZ, MININT
.equ ONCEILINGZ, MAXINT
.equ MF_TRANSSHIFT, 26

// ------------------------------------------------------------------ events (input)
.equ ev_keydown, 0
.equ ev_keyup, 1
.equ ev_mouse, 2
.equ ev_joystick, 3
.equ EV_TYPE, 0
.equ EV_DATA1, 4
.equ EV_DATA2, 8
.equ EV_DATA3, 12
.equ EV_SIZE, 16
// key codes delivered in EV_DATA1 (classic doomkeys.h values; letters are lower-case ASCII)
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
.equ KEY_BACKSPACE, 0x7f
.equ KEY_PAUSE, 0xff
.equ KEY_EQUALS, 0x3d
.equ KEY_MINUS, 0x2d
.equ KEY_RSHIFT, 0x80+0x36
.equ KEY_RCTRL, 0x80+0x1d
.equ KEY_RALT, 0x80+0x38
.equ KEY_LALT, KEY_RALT

// ------------------------------------------------------------------ generated tables (see ARCH.md)
// states[]: STATE_SIZE bytes each
.equ ST_SPRITE, 0        // w
.equ ST_FRAME, 4         // w  (bit 0x8000 = full bright)
.equ ST_TICS, 8          // w
.equ ST_ACTION, 16       // x  function pointer or 0
.equ ST_NEXTSTATE, 24    // w
.equ ST_MISC1, 28        // w  (x offset of weapon pictures)
.equ ST_MISC2, 32        // w
.equ STATE_SIZE, 40
.equ FF_FULLBRIGHT, 0x8000
.equ FF_FRAMEMASK, 0x7fff
// mobjinfo[]: MI_SIZE bytes each, all w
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
.equ MI_SIZE, 96
// weaponinfo[]: all w
.equ WI_AMMO, 0
.equ WI_UPSTATE, 4
.equ WI_DOWNSTATE, 8
.equ WI_READYSTATE, 12
.equ WI_ATKSTATE, 16
.equ WI_FLASHSTATE, 20
.equ WI_SIZE, 24
// S_sfx[]: all w
.equ SFX_PRIORITY, 0
.equ SFX_LINK, 4         // -1 or sfx number that plays instead
.equ SFX_PITCH, 8
.equ SFX_VOLUME, 12
.equ SFX_SIZE, 16

// ------------------------------------------------------------------ thinker (every mobj/mover starts with this)
.equ TH_PREV, 0          // x
.equ TH_NEXT, 8          // x
.equ TH_FUNC, 16         // x  function(x0 = thinker). 0 = paused/no action, -1 = removed
.equ THINKER_SIZE, 24

// ------------------------------------------------------------------ mobj_t
.equ MO_X, 24            // w
.equ MO_Y, 28
.equ MO_Z, 32
.equ MO_SNEXT, 40        // x  sector thing list
.equ MO_SPREV, 48        // x
.equ MO_ANGLE, 56        // w
.equ MO_SPRITE, 60       // w
.equ MO_FRAME, 64        // w (incl. FF_FULLBRIGHT)
.equ MO_BNEXT, 72        // x  block list
.equ MO_BPREV, 80        // x
.equ MO_SUBSECTOR, 88    // x
.equ MO_FLOORZ, 96       // w
.equ MO_CEILINGZ, 100
.equ MO_RADIUS, 104
.equ MO_HEIGHT, 108
.equ MO_MOMX, 112
.equ MO_MOMY, 116
.equ MO_MOMZ, 120
.equ MO_VALIDCOUNT, 124
.equ MO_TYPE, 128        // w
.equ MO_INFO, 136        // x  pointer into mobjinfo
.equ MO_TICS, 144        // w
.equ MO_STATE, 152       // x  pointer into states
.equ MO_FLAGS, 160       // w
.equ MO_HEALTH, 164
.equ MO_MOVEDIR, 168
.equ MO_MOVECOUNT, 172
.equ MO_TARGET, 176      // x
.equ MO_REACTIONTIME, 184 // w
.equ MO_THRESHOLD, 188   // w  (loyalty)
.equ MO_PLAYER, 192      // x  player_t* or 0
.equ MO_LASTLOOK, 200    // w  (next player)
.equ MO_SPAWNPOINT, 204  // 10 bytes: x,y,angle,type,options (h each, signed)
.equ MO_SP_X, 204
.equ MO_SP_Y, 206
.equ MO_SP_ANGLE, 208
.equ MO_SP_TYPE, 210
.equ MO_SP_OPTIONS, 212
.equ MO_TRACER, 216      // x  second target
.equ MO_PRIV, 224        // 32 bytes free for module-private use (document in ARCH.md before using)
.equ MOBJ_SIZE, 256

// ------------------------------------------------------------------ player_t  (players[] = 4 x PLAYER_SIZE)
.equ PL_MO, 0            // x
.equ PL_PLAYERSTATE, 8   // w
.equ PL_CMD, 12          // ticcmd, 8 bytes:
.equ PL_CMD_FORWARD, 12  //   sb
.equ PL_CMD_SIDE, 13     //   sb
.equ PL_CMD_ANGLE, 14    //   sh
.equ PL_CMD_CONSIST, 16  //   h
.equ PL_CMD_CHAT, 18     //   b
.equ PL_CMD_BUTTONS, 19  //   b
.equ PL_VIEWZ, 20        // w
.equ PL_VIEWHEIGHT, 24
.equ PL_DELTAVIEWHEIGHT, 28
.equ PL_BOB, 32
.equ PL_HEALTH, 36
.equ PL_ARMORPOINTS, 40
.equ PL_ARMORTYPE, 44
.equ PL_POWERS, 48       // 6 x w
.equ PL_CARDS, 72        // 6 x w (0/1)
.equ PL_BACKPACK, 96
.equ PL_FRAGS, 100       // 4 x w
.equ PL_READYWEAPON, 116
.equ PL_PENDINGWEAPON, 120
.equ PL_WEAPONOWNED, 124 // 9 x w
.equ PL_AMMO, 160        // 4 x w
.equ PL_MAXAMMO, 176     // 4 x w
.equ PL_ATTACKDOWN, 192
.equ PL_USEDOWN, 196
.equ PL_CHEATS, 200
.equ PL_REFIRE, 204
.equ PL_KILLCOUNT, 208
.equ PL_ITEMCOUNT, 212
.equ PL_SECRETCOUNT, 216
.equ PL_MESSAGE, 224     // x  pointer to NUL-terminated text or 0
.equ PL_DAMAGECOUNT, 232
.equ PL_BONUSCOUNT, 236
.equ PL_ATTACKER, 240    // x
.equ PL_EXTRALIGHT, 248
.equ PL_FIXEDCOLORMAP, 252
.equ PL_COLORMAP, 256
.equ PL_PSPRITES, 264    // 2 x PSP_SIZE
.equ PL_DIDSECRET, 312
.equ PL_TURBOMARK, 316   // chapter 01 §3.3 turbo warning mark
.equ PL_PRIV, 320
.equ PLAYER_SIZE, 384
// pspdef_t
.equ PSP_STATE, 0        // x  pointer into states or 0
.equ PSP_TICS, 8         // w
.equ PSP_SX, 12          // w
.equ PSP_SY, 16          // w
.equ PSP_SIZE, 24

// ------------------------------------------------------------------ map structures (built by p_setup)
// vertex_t
.equ VX_X, 0
.equ VX_Y, 4
.equ VERTEX_SIZE, 8
// sector_t
.equ SEC_FLOORHEIGHT, 0  // w
.equ SEC_CEILINGHEIGHT, 4
.equ SEC_FLOORPIC, 8     // h (flat number)
.equ SEC_CEILINGPIC, 10  // h
.equ SEC_LIGHTLEVEL, 12  // sh
.equ SEC_SPECIAL, 14     // sh
.equ SEC_TAG, 16         // sh
.equ SEC_SOUNDTRAVERSED, 20 // w
.equ SEC_SOUNDTARGET, 24 // x
.equ SEC_BLOCKBOX, 32    // 4 x w
.equ SEC_SOUNDORG, 48    // fake mobj base for sounds: x at SEC_SOUNDORG+MO_X, y at +MO_Y, z at +MO_Z
.equ SEC_SOUND_X, 48+24
.equ SEC_SOUND_Y, 48+28
.equ SEC_SOUND_Z, 48+32
.equ SEC_VALIDCOUNT, 88  // w
.equ SEC_THINGLIST, 96   // x
.equ SEC_SPECIALDATA, 104 // x  mover attached
.equ SEC_LINECOUNT, 112  // w
.equ SEC_LINES, 120      // x  pointer to its run of line pointers (all runs are contiguous, sector order)
.equ SEC_PRIV, 128
.equ SECTOR_SIZE, 160
// side_t
.equ SD_TEXTUREOFFSET, 0 // w fixed
.equ SD_ROWOFFSET, 4     // w fixed
.equ SD_TOPTEXTURE, 8    // sh
.equ SD_BOTTOMTEXTURE, 10
.equ SD_MIDTEXTURE, 12
.equ SD_SECTOR, 16       // x
.equ SIDE_SIZE, 24
// line_t
.equ LN_V1, 0            // x vertex*
.equ LN_V2, 8            // x
.equ LN_DX, 16           // w
.equ LN_DY, 20           // w
.equ LN_FLAGS, 24        // sh
.equ LN_SPECIAL, 26      // sh
.equ LN_TAG, 28          // sh
.equ LN_SIDENUM0, 32     // w (-1 = none)
.equ LN_SIDENUM1, 36     // w
.equ LN_BBOX, 40         // 4 x w (BOXTOP..BOXRIGHT)
.equ LN_SLOPETYPE, 56    // w
.equ LN_FRONTSECTOR, 64  // x
.equ LN_BACKSECTOR, 72   // x or 0
.equ LN_VALIDCOUNT, 80   // w
.equ LN_SPECIALDATA, 88  // x
.equ LINE_SIZE, 96
// seg_t
.equ SG_V1, 0            // x
.equ SG_V2, 8            // x
.equ SG_OFFSET, 16       // w fixed
.equ SG_ANGLE, 20        // w angle
.equ SG_SIDEDEF, 24      // x
.equ SG_LINEDEF, 32      // x
.equ SG_FRONTSECTOR, 40  // x
.equ SG_BACKSECTOR, 48   // x or 0
.equ SEG_SIZE, 56
// subsector_t
.equ SS_SECTOR, 0        // x
.equ SS_NUMLINES, 8      // w
.equ SS_FIRSTLINE, 12    // w
.equ SUBSECTOR_SIZE, 16
// node_t
.equ ND_X, 0
.equ ND_Y, 4
.equ ND_DX, 8
.equ ND_DY, 12
.equ ND_BBOX, 16         // [2][4] x w : right box at 16, left box at 32
.equ ND_CHILDREN, 48     // 2 x w (unsigned 16-bit values, NF_SUBSECTOR flag)
.equ NODE_SIZE, 56
// mapthing (as stored in the THINGS lump and in player/deathmatch starts): 5 x sh
.equ MT_X_OFS, 0
.equ MT_Y_OFS, 2
.equ MT_ANGLE_OFS, 4
.equ MT_TYPE_OFS, 6
.equ MT_OPTIONS_OFS, 8
.equ MAPTHING_SIZE, 10

// ------------------------------------------------------------------ movers (chapter 08). All start with a thinker.
// ceiling_t  (thinker T_MoveCeiling)
.equ CL_TYPE, 24
.equ CL_SECTOR, 32       // x
.equ CL_BOTTOMHEIGHT, 40
.equ CL_TOPHEIGHT, 44
.equ CL_SPEED, 48
.equ CL_CRUSH, 52
.equ CL_DIRECTION, 56
.equ CL_TAG, 60
.equ CL_OLDDIRECTION, 64
.equ CEILING_SIZE, 72
// vldoor_t  (T_VerticalDoor)
.equ DR_TYPE, 24
.equ DR_SECTOR, 32       // x
.equ DR_TOPHEIGHT, 40
.equ DR_SPEED, 44
.equ DR_DIRECTION, 48
.equ DR_TOPWAIT, 52
.equ DR_TOPCOUNTDOWN, 56
.equ DOOR_SIZE, 64
// floormove_t  (T_MoveFloor)
.equ FL_TYPE, 24
.equ FL_CRUSH, 28
.equ FL_SECTOR, 32       // x
.equ FL_DIRECTION, 40
.equ FL_NEWSPECIAL, 44
.equ FL_TEXTURE, 48      // w (flat number)
.equ FL_FLOORDESTHEIGHT, 52
.equ FL_SPEED, 56
.equ FLOOR_SIZE, 64
// plat_t  (T_PlatRaise)
.equ PT_SECTOR, 24       // x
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
.equ PLAT_SIZE, 72
// lightflash_t (T_LightFlash)
.equ LF_SECTOR, 24
.equ LF_COUNT, 32
.equ LF_MAXLIGHT, 36
.equ LF_MINLIGHT, 40
.equ LF_MAXTIME, 44
.equ LF_MINTIME, 48
.equ LIGHTFLASH_SIZE, 56
// strobe_t (T_StrobeFlash)
.equ SB_SECTOR, 24
.equ SB_COUNT, 32
.equ SB_MINLIGHT, 36
.equ SB_MAXLIGHT, 40
.equ SB_DARKTIME, 44
.equ SB_BRIGHTTIME, 48
.equ STROBE_SIZE, 56
// glow_t (T_Glow)
.equ GL_SECTOR, 24
.equ GL_MINLIGHT, 32
.equ GL_MAXLIGHT, 36
.equ GL_DIRECTION, 40
.equ GLOW_SIZE, 48
// fireflicker_t (T_FireFlicker)
.equ FF_SECTOR, 24
.equ FF_COUNT, 32
.equ FF_MAXLIGHT, 36
.equ FF_MINLIGHT, 40
.equ FIREFLICKER_SIZE, 48

// ------------------------------------------------------------------ intermission info (wminfo, filled by g_game)
.equ WB_EPSD, 0          // episode - 1
.equ WB_DIDSECRET, 4
.equ WB_LAST, 8          // completed map - 1
.equ WB_NEXT, 12         // next map - 1
.equ WB_MAXKILLS, 16
.equ WB_MAXITEMS, 20
.equ WB_MAXSECRET, 24
.equ WB_MAXFRAGS, 28
.equ WB_PARTIME, 32
.equ WB_PNUM, 36
.equ WB_PLYR, 40         // 4 x WBP_SIZE
.equ WBP_IN, 0
.equ WBP_SKILLS, 4       // kills
.equ WBP_SITEMS, 8
.equ WBP_SSECRET, 12
.equ WBP_STIME, 16
.equ WBP_FRAGS, 20       // 4 x w
.equ WBP_SCORE, 36
.equ WBP_SIZE, 40
.equ WBSTARTSTRUCT_SIZE, 40+4*40

// ------------------------------------------------------------------ helper macros
// load address of a global symbol
.macro adrl reg, sym
    adrp \reg, \sym
    add  \reg, \reg, :lo12:\sym
.endm
// load 32-bit / 64-bit global variable
.macro ldrw reg, sym, tmp=x16
    adrp \tmp, \sym
    ldr  \reg, [\tmp, :lo12:\sym]
.endm
.macro strw reg, sym, tmp=x16
    adrp \tmp, \sym
    str  \reg, [\tmp, :lo12:\sym]
.endm
// standard frame: saves x29,x30 and the listed callee-saved pairs.  Use with  fexit  of the same shape.
.macro fenter
    stp x29, x30, [sp, #-96]!
    mov x29, sp
    stp x19, x20, [sp, #16]
    stp x21, x22, [sp, #32]
    stp x23, x24, [sp, #48]
    stp x25, x26, [sp, #64]
    stp x27, x28, [sp, #80]
.endm
.macro fexit
    ldp x19, x20, [sp, #16]
    ldp x21, x22, [sp, #32]
    ldp x23, x24, [sp, #48]
    ldp x25, x26, [sp, #64]
    ldp x27, x28, [sp, #80]
    ldp x29, x30, [sp], #96
    ret
.endm
// define a global function
.macro func name
    .text
    .balign 4
    .global \name
    .type \name, %function
\name:
.endm
// FixedMul inline:  dst(w) = (a(w) * b(w)) >> 16   (uses x17 as scratch)
.macro fmul dst, a, b
    smull x17, \a, \b
    asr   x17, x17, #16
    mov   \dst, w17
.endm
