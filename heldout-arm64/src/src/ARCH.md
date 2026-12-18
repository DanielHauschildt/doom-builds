# Architecture and module contract

DOOM for QEMU `virt` (cortex-a72), bare metal, everything in AArch64 assembly (GNU as). The spec is in
`~/spec` (read-only): `~/spec/spec/*.md` chapters, `~/spec/data/*.json` tables. The spec is authoritative; it follows
the original DOS Doom 1.9 closely, so the classic Doom source structure and function names (which you may know) are
used here as the module skeleton. Where your memory of Doom and the spec differ, **the spec wins**.

## Build

- `make` (in `src/`) runs `tools/gen.py` (JSON + IWAD -> `build/gen/*`), assembles every `src/*.S`, links `build/doom.bin`.
- `make check` assembles everything without linking. `make undef` lists symbols still undefined at link time.
- Every `.S` file starts with `.include "doom.inc"`. Generated: `build/gen/info.inc` (constants), `info.s`, `tables.s`,
  `texts.s`, `anims.s`, `wad.s`. Look at `build/gen/texts_index.txt` for text labels and `build/gen/actions.txt` for the
  action symbols the state table references.
- Run: `make run` (window-less, serial on stdio) – see Makefile.

## Conventions

- AAPCS64. Args in x0..x7 (w0..w7 for 32-bit values), result in w0/x0. x19..x28, x29, x30 callee-saved; x9..x15
  and x16/x17 are scratch (the `adrl`/`ldrw`/`fmul` macros clobber x16/x17). Never use x18. sp stays 16-aligned.
- Game numbers are 32-bit signed and wrap: do arithmetic in **w registers**. Fixed-point multiply: `smull` then
  `asr #16` (macro `fmul`), or call `FixedMul`. Division: `FixedDiv` (exact rule of chapter 02). Remember "halving
  rounds down" = `asr`, "divide cuts toward zero" = `sdiv`.
- Booleans: w0 = 0 or 1. Iterator callbacks get x0 = item and return w0 != 0 to continue.
- Pointers are 64-bit. Structures and offsets are in `doom.inc` – use the symbolic offsets, never raw numbers.
- Only the symbols listed below (and the ones your own module is asked to export) are `.global`. Everything else in
  your file must be local (`.L` labels, or non-global symbols with a unique file prefix) to avoid clashes.
- The whole RAM is identity-mapped, normal cacheable memory: unaligned loads are fine (WAD data is unaligned).
- Memory: `Z_Malloc(x0=size)` -> zeroed, 16-aligned, permanent. `Z_LevelMalloc(x0=size)` -> zeroed, 16-aligned,
  freed all at once by `Z_FreeLevel()` (called at the start of P_SetupLevel and when loading a game). Removed mobjs
  are **never** reused within a level (references to removed objects must keep reading their old values, ch 04 §1.3).
- No floating point anywhere in game logic.
- Thinkers: every mobj and mover starts with a thinker (TH_PREV/TH_NEXT/TH_FUNC). TH_FUNC = function called with
  x0 = thinker; 0 = no turn (paused mover); -1 = removed (unlinked by the runner, memory kept).
- State actions: object actions `A_xxx(x0 = mobj)`; weapon actions `A_xxx(x0 = player, x1 = pspdef)`. Symbol name is
  `A_` + the action label of states.json with non-alphanumerics replaced by `_` (see `build/gen/actions.txt`),
  e.g. "chase with hoof step" -> `A_chase_with_hoof_step`, "look for a target" -> `A_look_for_a_target`.
- Tables: `states` (STATE_SIZE), `mobjinfo` (MI_SIZE), `weaponinfo`, `sprnames` (4 bytes each), `S_sfx`,
  `sfx_lumpnames`/`music_lumpnames` (8 bytes each), `finesine` (10240 w; `finecosine` = finesine+2048*4;
  `finetangent` (4096 w) lies directly before finesine), `tantoangle` (2049 w), `rndtable`, `gammatable` (5x256 b),
  `animdefs`, `switchlist`. `states` is in writable data (fast monsters change durations).
- Texts: `txt_<key>` = NUL-terminated text (patch already applied). Cheats: `cheat_<name>` = .word usable, .word len,
  then the bytes. Finale backgrounds `txt_BGFLATE1` etc. hold lump names.
- Constants `GAMEMODE_BUILD`/`GAMEVERSION_BUILD` (from the IWAD) initialise the globals `gamemode`/`gameversion`.
- Printing/debugging: `I_Printf(x0=fmt, x1..x7)` to the serial port. `I_Error(x0=fmt, ...)` prints and halts
  (fatal error). Format: `%d %i %u %x %X %s %c %%`, optional `-`, `0`, width.

## Module ownership and exported interface

Each owner implements exactly these globals (more if needed by others – add them to this file's list in your final
report, not by editing this file). Signatures: registers in order.

### Platform & library – `boot.S platform.S lib.S wad.S video.S` (orchestrator)
- `I_Error(fmt,...)` noreturn, `I_Printf(fmt,...)`, `M_Sprintf(x0 buf, x1 fmt, x2.. args)`->w0 length
- `I_GetTime()`->w0 tics since start (35/s, from the generic timer), `I_GetTimeMS()`->w0
- `I_StartTic()` polls the keyboard and calls `D_PostEvent(x0=event*)` for each key down/up (event_t: EV_TYPE, EV_DATA1 = key code per doom.inc)
- `I_FinishUpdate()` shows `screens[0]` (320x200 palette indices) on the display, 4:3.  `I_SetPalette(x0=768-byte palette)` (applies `usegamma`). `I_ReadScreen(x0=dest)`.
- `I_Quit()` powers off. `I_Sleep()` waits a little (wfe/yield).
- `Z_Malloc`, `Z_LevelMalloc`, `Z_FreeLevel`
- `memcpy(x0,x1,x2)`, `memmove`, `memset(x0,w1,x2)`, `strlen`, `strcpy`, `strncpy`, `strcmp`, `strcasecmp`, `strncasecmp(x0,x1,x2)`, `toupper(w0)`
- `FixedMul(w0,w1)`, `FixedDiv(w0,w1)` (chapter 02 exact), `P_Random()`, `M_Random()`, `M_ClearRandom()`; globals `prndindex`, `rndindex` (w)
- `R_PointToAngle2(w0 x1, w1 y1, w2 x2, w3 y2)`->w0 (chapter 02 §5), `P_AproxDistance(w0 dx, w1 dy)`->w0
- `validcount` (w global, shared counter)
- WAD: `W_CheckNumForName(x0 name)`->w0 or -1 (last match, case-insensitive, 8 chars), `W_GetNumForName` (fatal if missing), `W_CacheLumpNum(w0)`->x0 (pointer into the embedded WAD; never copy), `W_CacheLumpName(x0)`->x0, `W_LumpLength(w0)`->w0, `W_LumpName(w0)`->x0 (8-byte name), `numlumps` (w)
- Video: `screens` (5 x quad pointers, each 320x200 bytes), `V_DrawPatch(w0 x, w1 y, w2 scrn, x3 patch)` (applies the patch offsets, clips to the screen), `V_DrawPatchFlipped`, `V_CopyRect(w0 srcx, w1 srcy, w2 srcscrn, w3 width, w4 height, w5 destx, w6 desty, w7 destscrn)`, `V_DrawBlock(w0 x, w1 y, w2 scrn, w3 width, w4 height, x5 src)`, `V_GetBlock(same, x5 dest)`, `usegamma` (w)
- Settings (no file; defaults of ch 01 §8.2) live where they are used (menu module), see below.

### Sound – `sound.S` (later; a stub exists meanwhile)
- `S_Init(w0 sfxvol, w1 musvol)`, `S_Start()` (level start: stop sounds, choose level music), `S_StartSound(x0 origin mobj or 0, w1 sfx)`, `S_StopSound(x0 origin)`, `S_StartMusic(w0 mus)`, `S_ChangeMusic(w0 mus, w1 looping)`, `S_StopMusic()`, `S_PauseSound()`, `S_ResumeSound()`, `S_UpdateSounds(x0 listener mobj)`, `S_SetMusicVolume(w0)`, `S_SetSfxVolume(w0)`; globals `snd_SfxVolume`, `snd_MusicVolume`, `numChannels`.
- An origin is any pointer with x at +MO_X and y at +MO_Y (mobjs, and sector sound origins at SEC_SOUNDORG).

### Play 1 – `p_setup.S p_maputl.S p_sight.S p_tick.S p_user.S` (agent B1; chapters 03, 04 §1/§9, 05 §1/§2/§7/§13)
- `P_Init()` (one-time: calls `P_InitSwitchList`, `P_InitPicAnims`, `R_InitSprites` is the renderer's own business)
- `P_SetupLevel(w0 episode, w1 map, w2 unused, w3 skill)` – the whole level start of ch 03 §3 (and `S_Start`, `Z_FreeLevel`, `P_InitThinkers`, things via `P_SpawnMapThing`, deathmatch bodies via `G_DeathMatchSpawnPlayer`, `P_SpawnSpecials`). Level-start bookkeeping that belongs to g_game (totals etc.) – coordinate per spec.
- Map globals (w counts, x pointers): `numvertexes vertexes numsegs segs numsectors sectors numsubsectors subsectors numnodes nodes numlines lines numsides sides`, `bmaporgx bmaporgy bmapwidth bmapheight` (w), `blockmap` (x, pointer to the per-block offset words), `blockmaplump` (x), `blocklinks` (x, mobj* per block), `rejectmatrix` (x), `deathmatchstarts` (10 x MAPTHING_SIZE), `deathmatch_p` (x), `playerstarts` (4 x MAPTHING_SIZE)
- `R_PointInSubsector(w0 x, w1 y)`->x0, `P_PointOnLineSide(w0 x, w1 y, x2 line)`->w0, `P_BoxOnLineSide(x0 box, x1 line)`->w0, `P_PointOnDivlineSide(w0 x, w1 y, x2 divline)`, `P_MakeDivline(x0 line, x1 divline)` (divline: x,y,dx,dy w), `P_InterceptVector(x0 v2, x1 v1)`->w0
- `P_LineOpening(x0 line)` sets `opentop openbottom openrange lowfloor` (w)
- `P_UnsetThingPosition(x0 mo)`, `P_SetThingPosition(x0 mo)`
- `P_BlockLinesIterator(w0 bx, w1 by, x2 func)`->w0, `P_BlockThingsIterator(w0 bx, w1 by, x2 func)`->w0
- `P_PathTraverse(w0 x1, w1 y1, w2 x2, w3 y2, w4 flags (1 = lines, 2 = things, 4 = early out), x5 func(x0 intercept))`->w0; intercept = {w frac @0, w isaline @4, x thing-or-line @8}; global `trace` (divline)
- `P_CheckSight(x0 t1, x1 t2)`->w0
- `thinkercap` (THINKER_SIZE sentinel), `P_InitThinkers()`, `P_AddThinker(x0)`, `P_RemoveThinker(x0)`, `P_Ticker()` (the level part of a tic, ch 04 §1.1 incl. pause/menu rules), `P_RunThinkers()`
- `P_PlayerThink(x0 player)`, `P_Thrust(x0 player, w1 angle, w2 move)`, global `onground` (player on ground)

### Play 2 – `p_mobj.S p_map.S` (agent B2; chapters 04 §2–§8, 05 §3–§12, §14)
- `P_SpawnMobj(w0 x, w1 y, w2 z, w3 type)`->x0, `P_RemoveMobj(x0)`, `P_SetMobjState(x0 mo, w1 state)`->w0 (0 if removed), `P_MobjThinker(x0)`, `P_SpawnPuff(w0 x, w1 y, w2 z)`, `P_SpawnBlood(w0 x, w1 y, w2 z, w3 damage)`, `P_SpawnMissile(x0 source, x1 dest, w2 type)`->x0, `P_SpawnPlayerMissile(x0 source, w1 type)`, `P_SpawnPlayer(x0 mapthing)`, `P_SpawnMapThing(x0 mapthing)`, `P_RespawnSpecials()`, `P_CheckMissileSpawn(x0)`, `P_ExplodeMissile(x0)`, `iquehead iquetail` (item respawn queue)
- `P_CheckPosition(x0 mo, w1 x, w2 y)`->w0, `P_TryMove(x0 mo, w1 x, w2 y)`->w0, `P_TeleportMove(x0 mo, w1 x, w2 y)`->w0, `P_SlideMove(x0 mo)`, `P_AimLineAttack(x0 t1, w1 angle, w2 distance)`->w0 slope, `P_LineAttack(x0 t1, w1 angle, w2 distance, w3 slope, w4 damage)`, `P_UseLines(x0 player)`, `P_RadiusAttack(x0 spot, x1 source, w2 damage)`, `P_ChangeSector(x0 sector, w1 crunch)`->w0 (1 = something doesn't fit)
- globals: `linetarget` (x), `attackrange` (w, last shot range), `tmfloorz tmceilingz tmdropoff` (w), `floatok` (w), `ceilingline` (x), `spechit` (x array) / `numspechit` (w), `tmthing` (x), `tmbbox`, `crushchange`, `nofit` (laid out per the overflow rule 13.2 #4)

### Monsters – `p_enemy.S` (agent C; chapter 06)
- every object action of states.json that chapter 06 owns (A_look_for_a_target, A_chase, A_face_target, the attacks, A_explode, A_pain_sound, A_death_cry, A_become_passable, boss/brain/keen actions …)
- `P_NoiseAlert(x0 target, x1 emitter)`, `A_BossDeath` logic per ch 06 §7.1, Icon of Sin target list (built when needed per ch 06 §8)

### Weapons, items, damage – `p_pspr.S p_inter.S` (agent D; chapter 07)
- weapon actions (A_weapon_ready, A_lower_weapon, A_raise_weapon, A_punch, A_saw, A_fire_*, A_light_*, A_gun_flash, A_check_reload, A_refire, A_BFG_*, super shotgun actions …) and the object action `A_BFG_rays`
- `P_SetupPsprites(x0 player)`, `P_MovePsprites(x0 player)`, `P_DropWeapon(x0 player)`, `P_SetPsprite(x0 player, w1 position, w2 state)`
- `P_TouchSpecialThing(x0 special, x1 toucher)`, `P_DamageMobj(x0 target, x1 inflictor, x2 source, w3 damage)`, `P_GivePower(x0 player, w1 power)`->w0, `P_GiveAmmo`, `P_GiveWeapon`…, `maxammo` (4 w), `clipammo` (4 w)

### Sectors and specials – `p_spec.S p_doors.S p_floor.S p_ceilng.S p_plats.S p_lights.S p_switch.S p_telept.S` (agent E; chapter 08)
- `P_InitPicAnims()`, `P_InitSwitchList()`, `P_SpawnSpecials()`, `P_UpdateSpecials()`, `P_CrossSpecialLine(w0 linenum, w1 side, x2 thing)`, `P_ShootSpecialLine(x0 thing, x1 line)`, `P_UseSpecialLine(x0 thing, x1 line, w2 side)`->w0, `P_PlayerInSpecialSector(x0 player)`, `T_MoveCeiling T_VerticalDoor T_MoveFloor T_PlatRaise T_LightFlash T_StrobeFlash T_Glow T_FireFlicker`, `EV_Teleport`, `activeceilings` / `activeplats` (needed by saves), `P_AddActiveCeiling(x0)`, `P_AddActivePlat(x0)`, `levelTimer`/`levelTimeCount` (deathmatch time limit), `T_MovePlane(x0 sector, w1 speed, w2 dest, w3 crush, w4 floorOrCeiling, w5 direction)`->w0, `getSide/getSector/twoSided` helpers as needed, `buttonlist`
- Writes the renderer's `texturetranslation` / `flattranslation` arrays (w per entry) for animations, switch textures via side texture fields

### Renderer – `r_data.S r_main.S r_bsp.S r_segs.S r_plane.S r_things.S r_draw.S r_sky.S` (agent F; chapter 09, data of ch 03 §4)
- `R_Init()`, `R_SetViewSize(w0 blocks, w1 detail)`, `R_ExecuteSetViewSize()`, `setsizeneeded` (w), `R_RenderPlayerView(x0 player)`, `R_TextureNumForName(x0)`->w0 (fatal if unknown, '-' = 0), `R_CheckTextureNumForName(x0)`->w0 or -1, `R_FlatNumForName(x0)`->w0, `R_PointToAngle(w0 x, w1 y)`, `R_FillBackScreen()`, `R_DrawViewBorder()`, `R_VideoErase(w0 ofs, w1 count)`
- globals: `numtextures`, `textureheight` (x, w per texture), `texturetranslation` (x), `flattranslation` (x), `firstflat`, `numflats`, `skytexture`, `skyflatnum`, `viewwidth viewheight scaledviewwidth viewwindowx viewwindowy detailshift` (w), `colormaps` (x), `viewangleoffset`

### Status bar, messages, automap, melt, cheats – `st_stuff.S hu_stuff.S am_map.S f_wipe.S` (agent G; chapter 10 §0–§3, §7; chapter 01 §9 cheats)
- `ST_Init ST_Start ST_Ticker ST_Drawer(w0 fullscreen, w1 refresh) ST_Responder(x0 ev)->w0` (cheats live here)
- `HU_Init HU_Start HU_Ticker HU_Drawer HU_Erase HU_Responder(x0 ev)->w0`
- `AM_Responder(x0 ev)->w0 AM_Ticker AM_Drawer AM_Stop`, `automapactive` (w)
- `wipe_StartScreen() wipe_EndScreen() wipe_ScreenWipe(w0 ticks)->w0 done`

### Menus, intermission, finale – `m_menu.S wi_stuff.S f_finale.S` (agent H; chapter 10 §4–§6)
- `M_Init M_Responder(x0 ev)->w0 M_Ticker M_Drawer M_StartControlPanel`, `menuactive`, settings globals with defaults: `showMessages screenblocks detailLevel mouseSensitivity` (sfx/music volume are `snd_*`)
- `WI_Start(x0 wbstartstruct) WI_Ticker WI_Drawer`, `F_StartFinale F_Ticker F_Drawer F_Responder(x0 ev)->w0`

### Game flow – `d_main.S g_game.S p_saveg.S` (agent I; chapters 01, 12, 16 runtime bits)
- `D_DoomMain()` (called by boot after platform init; never returns), `D_PostEvent(x0 ev)`, `D_PageTicker D_PageDrawer D_AdvanceDemo D_StartTitle`
- `G_Ticker G_Responder G_BuildTiccmd G_InitNew G_DeferedInitNew(w0 skill, w1 episode, w2 map) G_DoLoadLevel G_PlayerReborn(w0 player) G_DeathMatchSpawnPlayer(w0 player) G_CheckSpot(w0 player, x1 mapthing)->w0 G_ExitLevel G_SecretExitLevel G_WorldDone G_DeferedPlayDemo(x0 name) G_CheckDemoStatus G_SaveGame(w0 slot, x1 description) G_LoadGame(w0 slot) G_ScreenShot`
- save slots are kept in RAM (6 slots); format exactly chapter 12
- globals (w unless noted): `gamemode gameversion gamestate gameaction gameskill gameepisode gamemap respawnmonsters respawnparm fastparm nomonsters netgame deathmatch playeringame` (4 w) `players` (4 x PLAYER_SIZE) `consoleplayer displayplayer leveltime gametic paused usergame demoplayback demorecording singledemo viewactive totalkills totalitems totalsecret wminfo` (WBSTARTSTRUCT_SIZE) `bodyqueslot bodyque` (32 x) `levelstarttic wipegamestate nodrawers`
