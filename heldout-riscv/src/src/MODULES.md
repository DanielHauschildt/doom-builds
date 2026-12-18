# Module contract

DOOM for bare-metal RISC-V (QEMU `virt`), written entirely in RV64GC assembly.
The specification is `~/spec/spec/*.md` (authoritative) with tables in `~/spec/data/*.json`.
The program is structured like the original program (linuxdoom 1.10 source): same
module split, same function names, same global variable names and the same
meaning of arguments, so that modules written by different people fit together.
Where the spec and the original differ, the spec wins.

## Build

`make` in `src/` (python3 converts JSON + DEHACKED into `build/gen.inc` and `build/tables.s`).
`make dev` links with auto-generated stubs for missing symbols (each stub prints
"stub called: NAME" and stops) - use it to check that your module assembles and links.
Each `.s` file in `src/` is assembled separately: `riscv64-unknown-elf-as -march=rv64gc -mabi=lp64 -I . -I build`.
Every file starts with `.include "defs.inc"`.  Read `defs.inc` (struct layouts, enums,
macros FENTER/FLEAVE/FIXMUL/FATAL) and grep `build/gen.inc` for generated names:
`MT_*` (vanilla mobjtype names, e.g. MT_TROOP, MT_MISC0..; also `MTL_<label>`),
`S_<STATE_LABEL>` (from states.json labels, e.g. `S_PLAYER_CHASE_1`), `SPR_*`, `SFX_*`
(e.g. `SFX_PISTOL`), `MUS_*`, `TXT_<KEY>` (texts.json keys, upper case, non-alnum -> `_`),
`MF_*` flags (e.g. `MF_SHOOTABLE`, `MF_COUNTS_AS_KILL`, `MF_NOT_IN_BLOCKMAP`), `CHEAT_*`.

Tables (in build/tables.s, all writable): `states` (NUMSTATES x 40 bytes, ST_*),
`mobjinfo` (x 96, MI_*), `weaponinfo` (x 24, WI_*), `sfxinfo` (x 32), `musicnames` (8 bytes each),
`sprnames` (4 bytes each), `finesine` (10240 words), `finecosine` (= finesine+2048*4),
`finetangent` (4096 words, directly followed by finesine), `tantoangle` (2049 words),
`rndtable`, `gammatable` (5x256), `switchlist`, `animdefs`, `textptrs` (dword pointer per TXT_*),
`cheatcodes` (17 x 16 bytes, order of CHEAT_*), `bgflatnames`, `wad_filename`, `wad_start`/`wad_end`.
A state's action field is a code pointer (`A_*` symbol, vanilla names) or 0.
Mobj actions are called with a0 = mobj. Weapon actions with a0 = player, a1 = pspdef pointer.

## Conventions

* Standard RISC-V LP64 calling convention: args a0..a7, result a0 (a1), s0-s11 callee saved,
  t*/a* clobbered by calls, sp 16-byte aligned. Booleans are 0/1 in a0.
* **Every 32-bit value in a register is kept sign-extended** (as `lw`, `addw`, `subw`, `mulw`, `sext.w` give).
  Use the `*w` instructions for game arithmetic so it wraps at 32 bits. Angles are 32-bit too: unsigned
  comparisons with `bltu/bgeu/sltu` work correctly on sign-extended values. Table index of an angle:
  `srliw t, a, 19`. Fixed multiply: `FIXMUL rd, ra, rb` or `call FixedMul`.
* Pointers are 64-bit (`ld`/`sd`). Structures: see defs.inc. 16-bit map fields (`LN_FLAGS`, `LN_SPECIAL`,
  `LN_TAG`, `SEC_LIGHTLEVEL`, `SEC_SPECIAL`, `SEC_TAG`) are halves (`lh`/`sh`).
* Global names are the vanilla ones (lower-case data, `P_`/`R_`/... functions). Each global is **defined
  in exactly one module** (the owner below). Define module-private helpers/data with a module prefix or
  as local labels to avoid clashes. Mark exported symbols `.globl`.
* Fatal errors: `FATAL "text"` or `la a0, fmt; (a1.. args); call I_Error` (%s %d %x %c supported).
* Debug output: `I_Print(str)`, `I_PrintHex(v)`, `I_PrintDec(v)`, `I_Printf(fmt, ...)` go to the serial port.
* Memory: `Z_Malloc(size)` permanent, zeroed. `Z_LevelAlloc(size)` zeroed, released by `Z_LevelReset()`
  at each level load (P_SetupLevel). Objects (mobjs) and movers are allocated with Z_LevelAlloc and **never
  freed** during a level, so references to removed objects stay readable (spec 04 §1.3).
* Thinkers: `TH_FUNC` = code pointer called with a0 = thinker; 0 = paused (ceilings/plats in stasis,
  skipped but kept in place); -1 = removed (P_RunThinkers unlinks it when reached).
* Library: `memset(dst,val,n)`, `memcpy(dst,src,n)`, `memmove`, `strlen`, `strcasecmp`, `M_CheckParm(str)`
  (command line from `qemu -append`, `myargc`/`myargv`).

## Foundation (done)

| File | Contents |
|---|---|
| i_system.s | `_start`, trap handler, `I_Error`, `I_Exit(status)`, `I_Print*`, `I_Printf`, `I_GetTime()` (tics since start, ms*35/1000), `I_GetTimeMS`, `I_GetTimeUS`, `I_WaitUS(us)`, `Z_Malloc`, `Z_LevelAlloc`, `Z_LevelReset`, mem/str functions, `M_CheckParm`, `myargc`, `myargv`, `bswap32` |
| m_math.s | `FixedMul`, `FixedDiv` (spec 02 §3), `SlopeDiv`, `R_PointToAngle2(x1,y1,x2,y2)`, `P_AproxDistance(dx,dy)`, `P_Random()`, `M_Random()` (display sequence), `M_ClearRandom()`, `P_SubRandom()` (= P_Random()-P_Random(), first minus second), globals `prndindex`, `rndindex` |
| w_wad.s | `W_Init`, `W_CheckNumForName(name)` (-1 if missing), `W_GetNumForName` (fatal if missing), `W_CacheLumpNum(n)` -> data pointer, `W_CacheLumpName(name)`, `W_LumpLength(n)`, `W_LumpName(n)` -> 8-byte name, `W_NameKey(name)`, `lumpinfo` (ptr to array of 24-byte entries: name[8] upper case, data ptr, size), `numlumps`. The WAD is in memory: lumps are used in place. |
| i_video.s | `screen0` (the 320x200 picture that is shown), `screen1..screen4` (64000 bytes each, free for: 1 = wipe start, 2 = wipe end, 3 = unused, 4 = status bar background), `I_InitGraphics`, `I_SetPalette(ptr to 768 bytes)` (applies `usegamma` curve and the 6-bit limit), `I_FinishUpdate()` (shows screen0 at 640x480), `usegamma` |
| i_input.s | `I_InitInput`, `I_StartTic()` (posts key events with `D_PostEvent(event*)`; key codes as in defs.inc KEY_*), virtio-mmio helpers `virtio_find(devid)`, `virtio_begin(base)`, `virtio_queue(base,idx,desc,avail,used,num)`, `virtio_ready(base)` |
| v_video.s | `V_DrawPatch(x,y,patch)` / `V_DrawPatchFlipped` (screen0; fatal if off screen), `V_DrawPatchBuf(x,y,patch,buf)`, `V_DrawPatchGeneric(x,y,patch,buf,flip)`, `V_CopyRect(sx,sy,srcbuf,w,h,dx,dy,dstbuf)`, `V_DrawBlock(x,y,w,h,src)` |

## Modules, owners and interfaces

Arguments are listed in order a0, a1, ...; "-> x" is the result in a0.

### G - game flow: d_main.s, g_game.s, p_saveg.s
Owns globals: `gamestate`, `gameaction`, `gameskill`, `gameepisode`, `gamemap`, `gamemode` (GM_*),
`gameversion` (GV_*), `netgame`, `deathmatch`, `playeringame` (4 words), `players` (4 x SIZEOF_PLAYER),
`consoleplayer`, `displayplayer`, `gametic`, `totalkills`, `totalitems`, `totalsecret`, `wminfo` (WB_*),
`paused`, `usergame`, `demoplayback`, `demorecording`, `singledemo`, `viewactive`, `respawnmonsters`,
`respawnparm`, `fastparm`, `nomonsters`, `precache`, `secretexit`, `bodyque` (32 ptrs), `bodyqueslot`,
`playerstarts` (4 x 10-byte mapthing), `deathmatchstarts` (10 x 10 bytes), `deathmatch_p` (ptr),
`wipegamestate`, `gamekeydown`, `savedescription`, `turbodetected`, `consistancy`, `starttime`, `levelstarttic`, key binding settings (`key_right` ...). P1's P_SpawnMapThing writes `playerstarts`/`deathmatchstarts`/`deathmatch_p`.
Functions: `D_DoomMain` (init order, title loop start), `D_DoomLoop`, `D_PostEvent(ev)`, `D_ProcessEvents`,
`D_Display`, `D_PageTicker`, `D_PageDrawer`, `D_AdvanceDemo`, `D_StartTitle`, `G_Ticker`, `G_Responder(ev)`->eaten,
`G_BuildTiccmd`, `G_InitNew(skill,episode,map)`, `G_DeferedInitNew(skill,episode,map)`, `G_DoLoadLevel`,
`G_PlayerReborn(playernum)`, `G_ExitLevel`, `G_SecretExitLevel`, `G_WorldDone`, `G_CheckSpot(playernum, mapthing)`->bool,
`G_DeathMatchSpawnPlayer(playernum)`, `G_DeferedPlayDemo(name)`, `G_CheckDemoStatus`, `G_SaveGame(slot, description)`,
`G_LoadGame(slot)`, `G_ScreenShot`, `G_LoadGameDescriptions`/savegame slot storage (in RAM), screen melt.

### P1 - play simulation core: p_tick.s, p_mobj.s, p_maputl.s, p_map.s, p_sight.s, p_user.s, p_setup.s
Owns globals: `thinkercap` (a 24-byte thinker head), `leveltime`, `validcount`, map data (`numvertexes`,
`vertexes`, `numsegs`, `segs`, `numsectors`, `sectors`, `numsubsectors`, `subsectors`, `numnodes`, `nodes`,
`numlines`, `lines`, `numsides`, `sides`, `blockmaplump`, `blockmap`, `bmapwidth`, `bmapheight`, `bmaporgx`,
`bmaporgy`, `blocklinks`, `rejectmatrix`, `linebuffer`), `tmthing`, `tmflags`, `tmx`, `tmy`, `tmbbox`,
`tmfloorz`, `tmceilingz`, `tmdropoffz`, `ceilingline`, `spechit`, `numspechit`, `floatok`, `opentop`,
`openbottom`, `openrange`, `lowfloor`, `linetarget`, `attackrange`, `aimslope`,
`intercepts`, `trace`, `onground`, `itemrespawnque`, `itemrespawntime`, `iquehead`, `iquetail`.
Functions: `P_InitThinkers`, `P_AddThinker(th)`, `P_RemoveThinker(th)`, `P_RunThinkers`, `P_Ticker`
(players think, thinkers, P_UpdateSpecials, P_RespawnSpecials, leveltime++; pause/menu rules),
`P_SpawnMobj(x,y,z,type)`->mobj, `P_RemoveMobj(mo)`, `P_SetMobjState(mo,statenum)`->bool,
`P_MobjThinker(mo)`, `P_SpawnPuff(x,y,z)`, `P_SpawnBlood(x,y,z,damage)`, `P_CheckMissileSpawn(mo)`,
`P_SpawnMissile(source,dest,type)`->mobj, `P_SpawnPlayerMissile(source,type)`, `P_ExplodeMissile(mo)`,
`P_SpawnPlayer(mapthing)`, `P_SpawnMapThing(mapthing)`, `P_RespawnSpecials`, `P_NightmareRespawn`,
`P_SetupLevel(episode,map)` (also spawns things, calls P_SpawnSpecials), `P_Init` (calls P_InitSwitchList, P_InitPicAnims),
`R_PointInSubsector(x,y)`->subsector, `P_PointOnLineSide(x,y,line)`, `P_BoxOnLineSide(box,line)`,
`P_PointOnDivlineSide(x,y,divline)`, `P_LineOpening(line)`, `P_UnsetThingPosition(mo)`,
`P_SetThingPosition(mo)`, `P_BlockLinesIterator(x,y,func)`, `P_BlockThingsIterator(x,y,func)`,
`P_PathTraverse(x1,y1,x2,y2,flags,func)`, `P_CheckPosition(mo,x,y)`, `P_TryMove(mo,x,y)`,
`P_TeleportMove(mo,x,y)`, `P_SlideMove(mo)`, `P_AimLineAttack(t1,angle,distance)`->slope,
`P_LineAttack(t1,angle,distance,slope,damage)`, `P_UseLines(player)`, `P_RadiusAttack(spot,source,damage)`,
`P_ChangeSector(sector,crunch)`->nofit, `P_CheckSight(t1,t2)`->bool, `P_PlayerThink(player)`,
`P_Thrust(player,angle,move)`, `P_CalcHeight(player)`.

### P2 - combat: p_enemy.s, p_pspr.s, p_inter.s
Owns: all `A_*` actions (monster and weapon; list in build/actions.txt), `P_NoiseAlert(target,emitter)`,
`P_CheckMeleeRange`, `P_CheckMissileRange`, `P_Move`, `P_TryWalk`, `P_NewChaseDir`, `P_LookForPlayers`,
brain target list, `P_SetPsprite(player,position,statenum)`, `P_SetupPsprites(player)`,
`P_MovePsprites(player)`, `P_DropWeapon(player)`, `P_FireWeapon`, `P_BulletSlope`, `P_GiveAmmo`,
`P_GiveWeapon`, `P_GiveBody`, `P_GiveArmor`, `P_GiveCard`, `P_GivePower(player,power)`->bool,
`P_TouchSpecialThing(special,toucher)`, `P_KillMobj(source,target)`, `P_DamageMobj(target,inflictor,source,damage)`,
globals `maxammo` (4 words, 200 50 300 50), `clipammo` (10 4 20 1).

### P3 - sectors and specials: p_spec.s, p_doors.s, p_floor.s, p_ceilng.s, p_plats.s, p_lights.s, p_switch.s, p_telept.s
Owns: `P_InitPicAnims`, `P_InitSwitchList`, `P_SpawnSpecials`, `P_UpdateSpecials`,
`P_CrossSpecialLine(line,side,thing)` (line = pointer), `P_ShootSpecialLine(thing,line)`,
`P_UseSpecialLine(thing,line,side)`->bool, `P_PlayerInSpecialSector(player)`, `T_MovePlane(sector,speed,dest,crush,floorOrCeiling,direction)`->result,
`EV_DoDoor(line,type)`, `EV_DoFloor(line,floortype)`, `EV_DoCeiling`, `EV_DoPlat`, `EV_BuildStairs`, `EV_DoDonut`,
`EV_Teleport(line,side,thing)`, `EV_VerticalDoor`, light functions, `P_ChangeSwitchTexture(line,useAgain)`,
thinker functions `T_VerticalDoor`, `T_MoveFloor`, `T_MoveCeiling`, `T_PlatRaise`, `T_LightFlash`,
`T_StrobeFlash`, `T_Glow`, `T_FireFlicker`, `activeceilings` (30 ptrs), `activeplats` (30 ptrs),
`buttonlist`, `levelTimer`, `levelTimeCount`, `twoSided`, `getSide`, `getSector`, `getNextSector`,
`P_FindLowestFloorSurrounding` etc., `P_AddActiveCeiling`, `P_AddActivePlat` (for save/load).
Door and floor type numbers are those of spec 08 §5.2 / §6.2 (= vanilla enums).

### R - renderer: r_main.s, r_data.s, r_bsp.s, r_segs.s, r_plane.s, r_things.s, r_draw.s, r_sky.s
Owns: `R_Init` (data, tables, planes, sky, translation tables, sprites), `R_InitSprites`,
`R_FlatNumForName(name)`, `R_CheckTextureNumForName(name)`->-1 if missing, `R_TextureNumForName(name)`,
`R_SetViewSize(blocks,detail)`, `R_ExecuteSetViewSize`, `R_RenderPlayerView(player)`,
`R_FillBackScreen`, `R_DrawViewBorder`, `R_VideoErase(ofs,count)`, globals `numtextures`, `textures`,
`textureheight` (fixed, per texture), `texturetranslation`, `flattranslation`, `firstflat`, `numflats`,
`colormaps`, `skyflatnum`, `skytexture`, `viewwidth`, `viewheight`, `viewwindowx`, `viewwindowy`,
`scaledviewwidth`, `detailshift`, `setsizeneeded`, `R_GetSpritePatch(sprite, frame, rotation 0..7)` -> a0 = patch pointer, a1 = flipped (used by the finale cast).

### UI - st_stuff.s, hu_stuff.s, am_map.s, m_menu.s, wi_stuff.s, f_finale.s
Owns: `ST_Init`, `ST_Start`, `ST_Ticker`, `ST_Drawer(fullscreen,refresh)`, `ST_Responder(ev)` (incl. cheats),
`HU_Init`, `HU_Start`, `HU_Ticker`, `HU_Drawer`, `HU_Erase`, `HU_Responder(ev)`, `AM_Start`, `AM_Stop`,
`AM_Ticker`, `AM_Drawer`, `AM_Responder(ev)`, `M_Init`, `M_Ticker`, `M_Drawer`, `M_Responder(ev)`,
`M_StartControlPanel`, `M_StartMessage`, `WI_Start(wbstartstruct)`, `WI_Ticker`, `WI_Drawer`,
`F_StartFinale`, `F_Ticker`, `F_Drawer`, `F_Responder(ev)`, globals `menuactive`, `automapactive`,
`showMessages`, `mouseSensitivity`, `screenblocks`, `detailLevel`, `inhelpscreens`, `messageNeedsInput`.

### S - sound: s_sound.s, i_sound.s
Owns: `S_Init(sfxvol,musvol)`, `S_Start` (level start: stop sounds, choose music), `S_StartSound(origin,sfx)`
(origin = object/sector soundorg pseudo-object (x at +MO_X, y at +MO_Y) or 0 for "nowhere"),
`S_StopSound(origin)`, `S_UpdateSounds(listener mobj)`, `S_ChangeMusic(musicnum,looping)`, `S_StartMusic(m)`,
`S_StopMusic`, `S_PauseSound`, `S_ResumeSound`, `S_SetSfxVolume(v)`, `S_SetMusicVolume(v)`,
`snd_SfxVolume`, `snd_MusicVolume` (0..15), `I_UpdateSound()` (called often by the main loop to keep audio fed).
