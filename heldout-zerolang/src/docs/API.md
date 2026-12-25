# Cross-module API (fixed stub entries)

Entry k of slot n is at VA `0x4000 + (n−1)·0x1000 + 5k` (`HUB` is slot 1 offset 0 = VA 0x4000).
Call with a token (DESIGN §3.1). Arguments rdi, rsi, rdx, rcx, r8, r9; result eax. "noret" functions never return.
Owners implement their entries in this order and may append new ones (document them here). Until implemented, an
entry returns 0 (placeholder). Pointers are 32-bit absolute heap addresses.

## Slot 2 — core system (module 0) — base VA 0x5000
| k | Name | Arguments → result |
|---|---|---|
| 1 | I_Fatal | rdi = NUL-terminated message. Prints `Error: <msg>\n` to stderr, calls G_FatalHook, exit 1. noret |
| 2 | I_Print | rdi = string → stderr |
| 3 | I_PrintHex | edi = value → stderr, 8 hex digits + space |
| 4 | I_PrintDec | edi = signed value → stderr, decimal + space |
| 5 | I_PrintNL | newline → stderr |
| 6 | I_Exit | edi = exit code. noret |
| 7 | I_Open | rdi = path → eax fd or negative errno (read only) |
| 8 | I_Create | rdi = path → eax fd (write, create, truncate, mode 0644) |
| 9 | I_Read | edi = fd, rsi = buf, edx = len → eax bytes read (loops until len or EOF/error) |
| 10 | I_Write | edi = fd, rsi = buf, edx = len → eax (writes everything) |
| 11 | I_Close | edi = fd |
| 12 | I_FileSize | edi = fd → eax size (seeks back to 0) |
| 13 | I_GetTimeMS | → eax milliseconds (monotonic clock) |
| 14 | I_SleepMS | edi = ms |
| 15 | I_Ioctl | edi = fd, esi = request, rdx = arg → eax |
| 16 | I_Fcntl | edi = fd, esi = cmd, edx = arg → eax |
| 17 | I_Socket | edi, esi, edx → eax |
| 18 | I_Connect | edi = fd, rsi = addr, edx = len → eax |
| 19 | I_ReadOnce | edi = fd, rsi = buf, edx = len → eax (one read syscall; −11 = nothing waiting) |
| 20 | I_WriteStr | edi = fd, rsi = string |
| 21 | M_Memset | rdi = dst, esi = byte, edx = len |
| 22 | M_Memcpy | rdi = dst, rsi = src, edx = len (forward copy) |
| 23 | M_LumpNameEq | rdi = a, rsi = b → eax 1 if equal as lump names (≤ 8 chars, NUL ends, case-insensitive) |
| 24 | M_Strlen | rdi → eax |
| 25 | M_CheckParm | rdi = option (lower case, e.g. "-timedemo") → eax index 1..argc−1 or 0 (case-insensitive) |
| 26 | M_Argv | edi = i → eax ptr to argv[i] or 0 |
| 27 | M_ItoA | rdi = buf, esi = signed value → eax length (writes decimal + NUL) |
| 28 | M_HexA | rdi = buf, esi = value → eax length (lower-case hex, no leading zeros, + NUL) |
| 29 | M_StrCpy | rdi = dst, rsi = src → eax = dst + length (points at the NUL written) |
| 30 | I_OpenFlags | rdi = path, esi = flags, edx = mode → eax fd |

## Slot 3 — WAD, data, level loading, thinker pool (module 0) — base VA 0x6000
| k | Name | Arguments → result |
|---|---|---|
| 1 | W_InitFile | rdi = path of the IWAD. Reads it to 0x12000000, builds lumpinfo. Fatal if missing/bad |
| 2 | W_CheckNumForName | rdi = name → eax lump or −1 (last match wins) |
| 3 | W_GetNumForName | rdi = name → eax lump; fatal `W_GetNumForName: <name> not found!` |
| 4 | W_LumpLength | edi = lump → eax |
| 5 | W_CacheLumpNum | edi = lump → eax ptr to the data |
| 6 | W_CacheLumpName | rdi = name → eax ptr (fatal if missing) |
| 7 | W_AddFile | rdi = path → eax 1 ok / 0 missing. Adds a WAD or a single-lump file (e.g. a demo .lmp) |
| 8 | R_InitData | builds texture descriptors (G+0x114/0x118), firstflat/numflats, sprite lump range |
| 9 | R_TextureNumForName | rdi = name → eax (name starting with '-' → 0; fatal if unknown) |
| 10 | R_CheckTextureNumForName | rdi = name → eax or −1 |
| 11 | R_FlatNumForName | rdi = name → eax (fatal if unknown; spec 03 §4.4 rules) |
| 12 | P_LoadLevelData | edi = episode, esi = map. Loads every map lump into the structures of DESIGN §9 (vertexes, sectors, sides, lines, segs, subsectors, nodes, blockmap, blocklinks zeroed, reject, sector line lists, sector box/soundorg/blockbox). No things, no specials. Fatal if the map is missing |
| 13 | Z_Thinker | → eax ptr to a zeroed 256-byte pool slot (fatal when full) |
| 14 | Z_FreeThinker | rdi = slot |
| 15 | Z_ResetThinkers | frees every slot, resets thinkercap to an empty list |
| 16 | Z_LevelAlloc | edi = size → eax zeroed, 16-aligned, from the level area (reset by P_LoadLevelData) |
| 17 | W_FindSpriteRange | → sets G firstspritelump/numspritelumps (also done by R_InitData) |
| 18 | W_Fatal3 | rdi = s1, rsi = s2 (at most edx chars), rcx = s3 → I_Fatal(s1 s2 s3). noret, reach it by `jmp` |

Core data (module 0): lumpinfo at 0x13F80000 (max 32768 lumps; name field holds the upper-case key), texture
descriptors at 0x13F40000 (max 8192), all lump data inside 0x12000000–0x13EFFFFF (IWAD + added files, so
`wadbase + filepos` is valid for every lump; filepos = 0xFFFFFFFF marks a lump that runs past its file end).
Internal entries of slots 4 (0x7000) and 6 (0x9000) are core-private.

Set by R_InitData (call it once, after W_InitFile and every W_AddFile):
| Address | Content |
|---|---|
| 0x10011000 | patchlookup ptr (= 0x13F00000): int32 lump number per PNAMES index, −1 = missing |
| 0x10011004 | number of PNAMES entries |
| G+0x114/0x118 | numtextures / textures (descriptors §9.12; name field = upper-case key, patches → 10-byte records in the lump: originx, originy, PNAMES index) |
| G+0x11C/0x120, 0x124/0x128 | firstflat/numflats, firstspritelump/numspritelumps (last F_START/F_END, S_START/S_END) |
| G+0x138/0x13C | COLORMAP / PLAYPAL lump data pointers |

P_LoadLevelData also sets leveltime = 0, bodyqueslot = 0, deathmatch_p = G+0x200, mapthings/numthings, resets
the level area (Z_LevelAlloc), and fills G+0x0A0–0x100 and 0x140. A two-sided seg without a second side gets the
made-up sector (floor 1675863, ceiling 7341812) that lies right after the last sector (index = numsectors).

## Slot 5 — pure leaves (module 0): `call` directly (e8), not tokens
| VA | Name | Arguments → result |
|---|---|---|
| 0x8000 | (not a leaf) | the hub dispatches slot-5 tokens to the slot base, so a `ret` leaf cannot live here: **FixedDiv moved to 0x8B00** |
| 0x8100 | PointToAngle | edi = dx, esi = dy → eax angle (spec 02 §5, differences already taken) |
| 0x8200 | P_AproxDistance | edi = dx, esi = dy → eax (spec 02 §6) |
| 0x8300 | P_PointOnLineSide | edi = x, esi = y, rdx = line → eax 0 front / 1 back (spec 05) |
| 0x8400 | P_BoxOnLineSide | rdi = box (top,bottom,left,right), rsi = line → eax 0, 1 or −1 |
| 0x8500 | P_PointOnDivlineSide | edi = x, esi = y, rdx = divline {x,y,dx,dy} → eax |
| 0x8600 | R_PointOnSide | edi = x, esi = y, rdx = node → eax 0 / 1 |
| 0x8700 | R_PointInSubsector | edi = x, esi = y → eax subsector ptr |
| 0x8800 | FixedMul | edi, esi → eax (prefer inline) |
| 0x8900 | R_PointToDist | edi = dx, esi = dy → eax (spec 02 §7) |
| 0x8A00 | W_NameKey | rdi = name → rax = 8-byte lump-name key (upper case, stops at NUL or 8 chars, zero padded) |
| 0x8B00 | FixedDiv | edi = a, esi = b → eax (spec 02 §3; a = MININT, b = 0 traps, spec: fatal) |

verify-elf accepts a `ret` only in a range that some direct `call` enters at offset 0; core slot 3 holds one
(never executed) call to every leaf above. New leaves elsewhere need a caller too.

## Slot 10 — module 1 objects/movement (agent A) — base VA 0xD000
| k | Name | Arguments → result |
|---|---|---|
| 1 | P_SetupLevel | edi = episode, esi = map, edx = skill — the whole level start of spec 03 §3 (calls P_LoadLevelData, spawns things, deathmatch starts, P_SpawnSpecials) |
| 2 | P_SpawnMobj | edi = x, esi = y, edx = z (or ONFLOORZ 0x80000000 / ONCEILINGZ 0x7FFFFFFF), ecx = type → eax mobj |
| 3 | P_RemoveMobj | rdi = mobj |
| 4 | P_SetMobjState | rdi = mobj, esi = state number → eax 1 if still exists |
| 5 | P_SpawnPuff | edi = x, esi = y, edx = z |
| 6 | P_SpawnBlood | edi = x, esi = y, edx = z, ecx = damage |
| 7 | P_SpawnMissile | rdi = source, rsi = dest, edx = type → eax mobj |
| 8 | P_SpawnPlayerMissile | rdi = source, esi = type |
| 9 | P_CheckMissileSpawn | rdi = missile |
| 10 | P_ExplodeMissile | rdi = missile |
| 11 | P_TryMove | rdi = thing, esi = x, edx = y → eax |
| 12 | P_CheckPosition | rdi = thing, esi = x, edx = y → eax |
| 13 | P_TeleportMove | rdi = thing, esi = x, edx = y → eax |
| 14 | P_SlideMove | rdi = mobj |
| 15 | P_AimLineAttack | rdi = t1, esi = angle, edx = distance → eax slope (linetarget global, §m1) |
| 16 | P_LineAttack | rdi = t1, esi = angle, edx = distance, ecx = slope, r8d = damage |
| 17 | P_UseLines | rdi = player |
| 18 | P_RadiusAttack | rdi = spot, rsi = source, edx = damage |
| 19 | P_ChangeSector | rdi = sector, esi = crunch → eax nofit |
| 20 | P_CheckSight | rdi = t1, rsi = t2 → eax |
| 21 | P_SetThingPosition | rdi = mobj |
| 22 | P_UnsetThingPosition | rdi = mobj |
| 23 | P_AddThinker | rdi = thinker (appends at the end) |
| 24 | P_RemoveThinker | rdi = thinker (marks removed; freed when P_RunThinkers reaches it) |
| 25 | P_RunThinkers | runs every thinker in order (mobj → P_MobjThinker, ids 2–9 → P_ThinkerSpecial) |
| 26 | P_PlayerThink | rdi = player |
| 27 | P_SpawnPlayer | rdi = mapthing |
| 28 | P_RespawnSpecials | deathmatch mode 2 item return |
| 29 | P_Ticker | the level part of a tic (spec 01 §3.1 "The level does": pause/menu checks, players, thinkers, specials, leveltime) |
| 30 | P_Thrust | rdi = player, esi = angle, edx = move |

Entries 31–60 are module-internal (iterators, PIT_/PTR_ callbacks, movement parts); do not call them. Pure leaves of
module 1 (call with `e8`): P_DivlineSide 0x20100 (edi x, esi y, rdx divline → 0 front / 1 back / 2 on, spec 05 §13.3),
P_InterceptVector 0x20200 (rdi trace divline, rsi other divline → eax fraction, spec 05 §1.4).
**Shared results of module 1** (S = 0x10004000; read them, write only where noted):

| S+ | Value | S+ | Value |
|---|---|---|---|
| 0x00 | tmthing | 0x10/0x14/0x18 | tmfloorz / tmceilingz / tmdropoffz |
| 0x1C | ceilingline | 0x20 | floatok |
| 0x24–0x30 | tmbbox top, bottom, left, right | 0x34 | crushchange (ChangeSector) |
| 0x38 | nofit | 0x3C/0x40/0x44/0x48 | last opening: opentop / openbottom / openrange / lowfloor |
| 0x4C | linetarget (last aimed object) | 0x50 | attackrange (last shot range; puffs read it) |
| 0x54 | shootthing | 0x58 | shootz |
| 0x5C | aimslope (result of the last aim) | 0x60 | **bulletslope: m2 stores its aim slope here** (crossing 143 overwrites it) |
| 0x64 | onground (player on ground, one value) | 0x80–0x8C | trace x, y, dx, dy |
| 0x200 | item respawn queue (128 × 12-byte mapthings) | 0x800 | item respawn times (128 dwords) |
| 0x1000 | spechit[] (line ptrs, up to 1024) | G+0x304 | numspechit |

G+0x180 playerstarts and G+0x200 deathmatch starts are 12-byte mapthings; P_SetupLevel sets G+0x110 deathmatch_p.

## Slot 30 — module 2 monsters/weapons/items (agent B) — base VA 0x21000
| k | Name | Arguments → result |
|---|---|---|
| 1 | P_SetupPsprites | rdi = player |
| 2 | P_MovePsprites | rdi = player |
| 3 | P_DropWeapon | rdi = player |
| 4 | P_DamageMobj | rdi = target, rsi = inflictor, rdx = source, ecx = damage |
| 5 | P_TouchSpecialThing | rdi = special, rsi = toucher |
| 6 | P_ActionMobj | rdi = mobj, esi = action id — runs the action of a state the mobj entered |
| 7 | P_NoiseAlert | rdi = target, rsi = emitter |
| 8 | P_GivePower | rdi = player, esi = power → eax |
| 9 | P_SetPsprite | rdi = player, esi = position (0 weapon, 1 flash), edx = state number |
| 10 | P_KillMobj | rdi = source, rsi = target |

## Slot 50 — module 3 specials (agent C) — base VA 0x35000
| k | Name | Arguments → result |
|---|---|---|
| 1 | P_InitPicAnims | startup |
| 2 | P_InitSwitchList | startup (also at each game start in the original; see spec 08) |
| 3 | P_SpawnSpecials | level start step 10 |
| 4 | P_UpdateSpecials | per tic (time limit, animations, scrollers, buttons) |
| 5 | P_CrossSpecialLine | edi = line number, esi = side, rdx = thing |
| 6 | P_ShootSpecialLine | rdi = thing, rsi = line |
| 7 | P_UseSpecialLine | rdi = thing, rsi = line, edx = side → eax |
| 8 | P_PlayerInSpecialSector | rdi = player |
| 9 | P_ThinkerSpecial | rdi = thinker, esi = func id (2–9) |
| 10 | EV_DoFloor | rdi = line, esi = floor type → eax |
| 11 | EV_DoDoor | rdi = line, esi = door type → eax |

m3 notes for others: P_InitPicAnims builds `texturetranslation` (int32 per texture) and `flattranslation` (int32 per
flat); their addresses are stored in the shared block: **[0x10008000] = texturetranslation, [0x10008004] =
flattranslation** (renderer: draw `translation[pic]`). Sound origins m3 passes to S_StartSound are never mobjs: a
sector's soundorg (sector+52, x at +0, y at +4) or, for a switch that returns (decision 29), a pointer into m3's button
table (not in the thinker pool; x = the next button slot's timer, y = 0, as decision 29 describes). Internal m3 entries (slots 51–57, 63, 64) are listed in docs/modules/m3.md;
only the slot 50 entries above are for other modules.

## Slot 65 — module 4 game flow (agent D) — base VA 0x44000
| k | Name | Arguments → result |
|---|---|---|
| 1 | D_DoomMain | called by core startup after heap, tables and argv are ready. noret |
| 2 | G_FatalHook | called by I_Fatal: finish a recording being made. Returns if none; otherwise writes it and ends via I_Fatal "Demo NAME.lmp recorded" (noret). Menu quit should call it before exiting |
| 3 | G_ExitLevel | normal exit pending |
| 4 | G_SecretExitLevel | secret exit pending |
| 5 | G_PlayerReborn | edi = player number |
| 6 | G_DeathMatchSpawnPlayer | edi = player number |
| 7 | D_PostEvent | rdi = event {type, data1, data2, data3} (16 bytes, copied) |
| 8 | G_DeferedInitNew | edi = skill, esi = episode, edx = map: a new game starts at the next tic (for the menu) |

Module 4 private globals: 0x10050000–0x10056fff (layout in docs/modules/m4.md); DEHACKED string copies from 0x1A400000.
The cheat codes (after DEHACKED) are at 0x10051C00 + 16·i, i in the order of spec 15 §5 (music, chainsaw, god, kfa, fa, noclip 1, noclip 2, behold v s i r a l, behold, clev, mypos, dt).
The finale backgrounds changed by DEHACKED: 0x10051440 + 4·i (string pointer or 0), i = E1–E4, MAP06, 11, 20, 30, 15, 31, cast.

## Slot 85 — module 5 renderer (agent E) — base VA 0x58000
| k | Name | Arguments → result |
|---|---|---|
| 1 | R_Init | startup, after R_InitData |
| 2 | R_RenderPlayerView | rdi = player |
| 3 | R_SetViewSize | edi = blocks, esi = detail (takes effect at the next frame) |
| 4 | R_FillBackScreen | |
| 5 | R_DrawViewBorder | |
| 6 | R_PrecacheLevel | level start (may do nothing) |
| 7 | R_ExecuteSetViewSize | applies a pending R_SetViewSize now → eax 1 if it did (D_Display: then border count = 3), else 0. R_RenderPlayerView also calls it |
| 8–30 | (module 5 internal: R_DrawColumn, R_DrawSpan, … see docs/modules/m5.md) | not for other modules |

Module 5 exports (shared block 0x1000C000): +0 viewwindowx, +4 viewwindowy, +8 scaledviewwidth (screen pixels),
+0xC viewheight, +0x10 viewwidth (view columns), +0x14 detailshift, +0x18 setsizeneeded, +0x1C setblocks, +0x20 setdetail.
G+0x178 = viewwidth (columns), G+0x17C = viewheight. **texturetranslation** = int32 array at 0x10780000, **flattranslation**
= int32 array at 0x10790000 (identity after R_Init; module 3 animations write them). R_Init sets G skyflatnum (F_SKY1).
The renderer sets line flag 256 (seen, for the automap) and uses **sector+124** as its own validcount (keep it free).

## Slot 110 — module 6 UI, sound, output, input (agent F) — base VA 0x71000
| k | Name | Arguments → result |
|---|---|---|
| 1 | V_Init | |
| 2 | V_DrawPatch | edi = x, esi = y, edx = screen, rcx = patch ptr |
| 3 | V_DrawPatchFlipped | same |
| 4 | V_CopyRect | edi = srcx, esi = srcy, dl = src screen, dh = dest screen, ecx = width, r8d = height, r9d = destx, r10d = desty |
| 5 | V_DrawFullscreenRaw | rdi = 320×200 raw lump data |
| 6 | I_FinishUpdate | shows/writes screen 0 |
| 7 | I_SetPalette | edi = palette 0..13 |
| 8 | S_Init | |
| 9 | S_Start | level start: stop sounds, level music |
| 10 | S_StartSound | rdi = origin mobj (or sector soundorg ptr, or 0), esi = sfx number |
| 11 | S_StopSound | rdi = origin |
| 12 | S_ChangeMusic | edi = music number, esi = looping |
| 13 | S_UpdateSounds | rdi = listener mobj |
| 14 | S_PauseSound | |
| 15 | S_ResumeSound | |
| 16 | ST_Init | |
| 17 | ST_Start | |
| 18 | ST_Ticker | |
| 19 | ST_Drawer | edi = fullscreen, esi = refresh |
| 20 | HU_Init | |
| 21 | HU_Start | |
| 22 | HU_Ticker | |
| 23 | HU_Drawer | |
| 24 | HU_Responder | rdi = event → eax eaten |
| 25 | HU_Erase | |
| 26 | AM_Start | |
| 27 | AM_Stop | |
| 28 | AM_Ticker | |
| 29 | AM_Drawer | |
| 30 | AM_Responder | rdi = event → eax eaten |
| 31 | M_Init | |
| 32 | M_Ticker | |
| 33 | M_Drawer | |
| 34 | M_Responder | rdi = event → eax eaten |
| 35 | M_StartControlPanel | |
| 36 | wipe_StartScreen | |
| 37 | wipe_EndScreen | |
| 38 | wipe_ScreenWipe | edi = tics → eax 1 when done |
| 39 | I_StartTic | reads input, posts events |
| 40 | I_InitGraphics | chooses output (PPM files / terminal / X11) from the command line |
| 41 | I_ShutdownGraphics | |
| 42 | M_WriteText | edi = x, esi = y, rdx = string (hu font, as the menu) |
| 43 | M_StringWidth | rdi = string → eax |
| 44 | I_ScreenShot | writes the screen to a file |
| 45 | S_StartSoundAtVolume / reserved | |
| 46 | V_FillRect | edi = x, esi = y, edx = w, ecx = h, r8b = colour (screen 0) |
| 47 | V_DrawPatchName | edi = x, esi = y, rdx = lump name (8 bytes) → drawn on screen 0 |
| 48 | ST_Stop | |

Module 6 shared globals (block 0x1000E000): 0x1000E000 screenshot directory (zero-terminated, empty = current
directory); 0x1000E010 inhelpscreens (set by the menu while a help/read-this screen is shown); 0x1000E014 end-game
request (menu sets 1 when "end game" is confirmed; module 4 should clear it and call D_StartTitle). New game from the
menu writes skill/episode/map to module 4 0x10050884/88/8C and sets gameaction = 2 (ga_newgame).
