# Engine "Hellforge" — internal contract (memory layout, structs, module API)

Everything is ONE wasm module assembled from `src/wat/*.wat` (concatenated in file-name order between
`00_head.wat` and `99_tail.wat`) plus `build/data.wat` (generated data sections). Build: `./build.sh`.
Hand-written WAT only. Each module owns one or more files and a static memory range; it must not write
outside its range except through the shared structures below.

Conventions
- Fixed point 16.16 (`FRACUNIT` 65536). Angles u32 (ANG45 0x20000000, ANG90 0x40000000, ANG180 0x80000000).
- Booleans are i32 0/1. "none" pointers are 0. All struct fields are i32 unless stated.
- Function names follow the original engine's names (P_TryMove, A_Chase, ...). Module-private helpers and
  globals get a prefix of the module (e.g. `$r_`, `$am_`, `$st_`, `$m_`, `$wi_`, `$f_`, `$s_`, `$g_`).
- Shared globals are declared ONLY in `src/wat/02_globals.wat`. Module-private globals in the module's file.
- Enum values (mobjtype MT_*, states S_*, sfx_*, weapons wp_*, ammo am_*, powers pw_*, cards it_*,
  gamestate GS_*, gameaction ga_*) are those of the original engine == the index orders in
  `docs/lists/{things,states,sounds}.txt` (generated from data/*.json). Text indices: `docs/lists/texts.txt`.

## Memory map

| Address | Size | Contents | Owner |
|---|---|---|---|
| 0x1000 | 256 B | rndtable (u8) | data |
| 0x2000 | 4096×i32 | finetangent; finesine follows directly at 0x6000 (10240×i32); finecosine = 0x8000 | data |
| 0x10000 | 2049×i32 | tantoangle | data |
| 0x13000 | 5×256 u8 | gamma curves | data |
| 0x14000 | 967×32 B | STATES: +0 sprite, +4 frame (bit 0x8000 = full bright), +8 tics, +12 action id, +16 nextstate, +20 misc1 (x off), +24 misc2 (y off) | data (dehacked patches it) |
| 0x1C000 | 137×96 B | MOBJINFO: +0 doomednum(-1 none) +4 spawnstate +8 spawnhealth +12 seestate +16 seesound +20 reactiontime +24 attacksound +28 painstate +32 painchance +36 painsound +40 meleestate +44 missilestate +48 deathstate +52 xdeathstate(gib) +56 deathsound +60 speed +64 radius +68 height +72 mass +76 damage +80 activesound +84 flags +88 raisestate | data |
| 0x20000 | 9×24 B | WEAPONINFO: +0 ammo +4 upstate +8 downstate +12 readystate +16 atkstate +20 flashstate | data |
| 0x20400 | 138×4 B | sprite names (4 chars each) | data |
| 0x20800 | 109×24 B | SFX: +0 name[8] (lower case, no "ds") +8 priority +12 link (sound number, 0 none) +16 pitch +20 volume | data |
| 0x21400 | 68×8 B | music names (no "d_") | data |
| 0x21800 | 24 B each | ANIMDEFS: +0 istexture (-1 ends list) +4 endname[8] +12 startname[8] +20 speed | data |
| 0x21C00 | 20 B each | SWITCHES: +0 off name[8] +8 on name[8] +16 game (0 ends) | data |
| 0x22000 | 298×12 B | TEXTS: +0 ptr current text (zero-terminated, latin-1, '\n' line breaks) +4 ptr patch name or 0 +8 ptr original English text. Index = line in docs/lists/texts.txt | data / dehacked |
| 0x23000–0x2FFFF | | text strings pool | data |
| 0x30000–0x3FFFF | | core: players, starts, queues, core strings | core |
| 0x40000–0x4FFFF | | 05 map/collision | map |
| 0x50000–0x5FFFF | | 06 monsters | enemy |
| 0x60000–0x6FFFF | | 07 weapons/items/damage | weapon |
| 0x70000–0x7FFFF | | 08 specials | spec |
| 0x80000–0x8FFFF | | 10a status bar, HUD/messages, automap | stbar |
| 0x90000–0x9FFFF | | 10b menus, intermission, finale, wipe | menu |
| 0xA0000–0xAFFFF | | 11 sound+music | sound |
| 0xB0000–0xCFFFF | | 01/12/15/16 game loop, demos, saves, dehacked, cheats, settings | game |
| 0xD0000–0xFFFFF | | spare | |
| 0x100000–0x3FFFFF | | 09 renderer static arrays | render |
| 0x400000 | 5×0x10000 | screens[0..4], 320×200 bytes each, screen n at 0x400000+n×0x10000. 0 = visible picture | shared |
| 0x460000 | 320×200×4 | RGBA output picture for JS (filled by `I_FinishUpdate`) | game |
| 0x4B0000 | 64 KB | sound command queue to JS | sound |
| 0x4C0000 | 64 KB | music event queue to JS | sound |
| 0x500000–0xFFFFFF | | static heap: `$Z_Static(size)->ptr` (zeroed, 16-aligned, never freed) | core |
| 0x1000000 | wad size | the WAD file, copied in by JS (`$WADBASE`) | core |
| after WAD (1 MB aligned) | grows | level heap: `$Z_Level(size)->ptr` (zeroed, 16-aligned), reset at each `P_SetupLevel`. Map structures, objects (never reused within a level, so removed objects keep their values), movers | core |

## Shared structures (allocated on the level heap unless noted)

Thinker header (objects and movers): +0 prev, +4 next, +8 func. func codes: 0 = removed (unlinked lazily
by P_RunThinkers), 1 = object (P_MobjThinker), 2 T_MoveCeiling, 3 T_VerticalDoor, 4 T_MoveFloor,
5 T_PlatRaise, 6 T_FireFlicker, 7 T_LightFlash, 8 T_StrobeFlash, 9 T_Glow, 10 = no function (paused
ceiling/lift: keeps place, takes no turn). Sentinel `$thinkercap` (static, 16 B at 0x30F00).
`$P_AddThinker(th)` appends; `$P_RemoveThinker(th)` sets func 0. Movers dispatch: `$T_Dispatch(func, th)` (spec module).

MOBJ (object), 192 bytes:
+0 prev +4 next +8 func | +12 x +16 y +20 z | +24 snext +28 sprev (sector list) | +32 angle | +36 sprite
+40 frame (0x8000 bright) | +44 bnext +48 bprev (block list) | +52 subsector | +56 floorz +60 ceilingz
| +64 radius +68 height | +72 momx +76 momy +80 momz | +84 validcount | +88 type +92 info (ptr into MOBJINFO)
| +96 tics +100 state (number) +104 flags +108 health | +112 movedir +116 movecount +120 target
+124 reactiontime +128 threshold (loyalty) +132 player (ptr or 0) +136 lastlook (next player)
| +140 spawnpoint: 5×i16: +140 x +142 y +144 angle +146 type +148 options | +152 tracer (second target)
| +156 save id (game module, free use) | +160..191 free for renderer/sound use (+160 sound: reserved for sound module)

PLAYER, 512 bytes each, `$players` = 0x30000 + 512×i:
+0 mo +4 playerstate (0 LIVE, 1 DEAD, 2 REBORN) | cmd: +8 forwardmove +12 sidemove +16 angleturn
+20 consistancy +24 buttons +28 chatchar (all sign-extended i32) | +32 viewz +36 viewheight
+40 deltaviewheight +44 bob +48 health +52 armorpoints +56 armortype | +60 powers[6] (pw_invulnerability,
strength, invisibility, ironfeet, allmap, infrared) | +84 cards[6] (bluecard, yellowcard, redcard,
blueskull, yellowskull, redskull) | +108 backpack | +112 frags[4] | +128 readyweapon +132 pendingweapon
(wp_nochange = 10) | +136 weaponowned[9] | +172 ammo[4] (clip, shell, cell, misl) | +188 maxammo[4]
| +204 attackdown +208 usedown +212 cheats (1 NOCLIP, 2 GODMODE, 4 NOMOMENTUM) +216 refire
+220 killcount +224 itemcount +228 secretcount +232 message (ptr to zero-terminated text or 0)
+236 damagecount +240 bonuscount +244 attacker +248 extralight +252 fixedcolormap +256 colormap
| psprites: +260 [0]=weapon {+0 state (0 = none) +4 tics +8 sx +12 sy}, +276 [1]=flash {same}
| +292 didsecret | +296..511 free (game module may use +296..+383; others ask)

`$playeringame` = 0x30800 (4×i32). `$playerstarts` = 0x30820 (4×12 B: 5×i16 mapthing + pad).
`$deathmatchstarts` = 0x30860 (10×12 B), count in `$deathmatch_p` (number, not pointer).
Mapthing (map entry) layout everywhere: 5 × i16: x, y, angle, type, options (10 bytes; stored in 12).

VERTEX 8 B: +0 x +4 y (fixed).
SECTOR 128 B: +0 floorheight +4 ceilingheight +8 floorpic +12 ceilingpic +16 lightlevel +20 special +24 tag
+28 soundtraversed +32 soundtarget +36 blockbox[4] (TOP,BOTTOM,LEFT,RIGHT; cell units) +52 soundorg x
+56 y +60 z +64 validcount +68 thinglist +72 specialdata +76 linecount +80 lines (ptr to array of line
pointers; all sectors' arrays are consecutive) +84 index +88..127 free for renderer/spec (+88 spec, +100 render)
SIDE 32 B: +0 textureoffset +4 rowoffset +8 toptexture +12 bottomtexture +16 midtexture +20 sector
+24 index
LINE 96 B: +0 v1 +4 v2 (ptr) +8 dx +12 dy +16 flags +20 special +24 tag +28 sidenum[0] +32 sidenum[1]
(-1 none) +36 bbox[4] (TOP,BOTTOM,LEFT,RIGHT fixed) +52 slopetype (0 HORIZONTAL,1 VERTICAL,2 POSITIVE,
3 NEGATIVE) +56 frontsector +60 backsector (0 none) +64 validcount +68 specialdata +72 index
+76..95 free (+76 render)
SEG 48 B: +0 v1 +4 v2 +8 offset +12 angle +16 sidedef +20 linedef +24 frontsector +28 backsector
(0 none; the made-up sector `$fake_sector` when two-sided w/o back side) +32..47 free (render)
SUBSECTOR 16 B: +0 sector +4 numlines +8 firstline
NODE 56 B: +0 x +4 y +8 dx +12 dy +16 bbox[0][4] +32 bbox[1][4] +48 children[0] (right/front) +52 children[1]
Map arrays (globals): `$vertexes $numvertexes $sectors $numsectors $sides $numsides $lines $numlines
$segs $numsegs $subsectors $numsubsectors $nodes $numnodes $rejectmatrix` (reject is always full size,
padded as chapter 03 says) `$blockmaplump` (ptr to the lump's i16 array, read with load16_s)
`$blockmap` (= blockmaplump + 8 bytes) `$bmapwidth $bmapheight $bmaporgx $bmaporgy $blocklinks`
(i32 per cell, sized at load). Element i of an array: base + i×size.

## Module API (who provides what). Signature notation: (params) -> result

core (00_head, 01_core_math, 02_globals, 03_core_wad, 04_core_mobj, 05_core_setup) — written first
- $I_Error(msgptr) fatal; $I_ErrorNum(msgptr, num); $dbg(msgptr) / $dbgn(msgptr, num) log
- $FixedMul(a,b)->i32 $FixedDiv(a,b)->i32 $P_Random->i32 $M_Random->i32 (`$prndindex`, `$rndindex`)
- $R_PointToAngle2(x1,y1,x2,y2)->angle $PointToAngle(dx,dy)->angle $P_AproxDistance(dx,dy)->i32
- $strlen(p) $memcpy(d,s,n) $memset(d,v,n) $Z_Static(n)->p $Z_Level(n)->p
- $W_CheckNumForName(nameptr)->lump|-1 (8 chars max, case-insensitive) $W_GetNumForName(nameptr)
  $W_CheckNumForName64(i64 name, little-endian 8 bytes, upper case)->lump $W_LumpPtr(lump)->p
  $W_LumpLength(lump)->n $W_LumpName(lump)->p(8 bytes) `$numlumps`
- $P_SpawnMobj(x,y,z,type)->mo (z: ONFLOORZ = 0x80000000, ONCEILINGZ = 0x7FFFFFFF)
- $P_RemoveMobj(mo) $P_SetMobjState(mo,state)->bool $P_MobjThinker(mo) $P_ExplodeMissile(mo)
- $P_SpawnPuff(x,y,z) $P_SpawnBlood(x,y,z,damage) $P_SpawnMissile(source,dest,type)->mo
  $P_SpawnPlayerMissile(source,type) $P_CheckMissileSpawn(mo)
- $P_SetThingPosition(mo) $P_UnsetThingPosition(mo) $R_PointInSubsector(x,y)->ss
- $P_SpawnPlayer(mthingptr) $P_SpawnMapThing(mthingptr) $G_PlayerReborn(playernum)
  $G_CheckSpot(playernum, mthingptr)->bool $G_DeathMatchSpawnPlayer(playernum)
- $P_AddThinker(th) $P_RemoveThinker(th) $P_InitThinkers $P_RunThinkers
- $P_PlayerThink(player) $P_Ticker $P_SetupLevel(episode,map,playermask(unused),skill)
- $P_CallMobjAction(action,mo) $P_CallPspAction(action,player,psp) — dispatch by action id
  (docs/lists/actions.txt) to the A_ functions below.

map (10_map.wat) — chapter 05
- $P_CheckPosition(mo,x,y)->bool $P_TryMove(mo,x,y)->bool $P_TeleportMove(mo,x,y)->bool $P_SlideMove(mo)
- $P_AimLineAttack(t1,angle,distance)->slope $P_LineAttack(t1,angle,distance,slope,damage)
- $P_UseLines(player) $P_RadiusAttack(spot,source,damage) $P_ChangeSector(sector,crunch)->nofit
- $P_CheckSight(t1,t2)->bool $P_PointOnLineSide(x,y,line)->0/1 $P_BoxOnLineSide(boxptr,line)->0/1/-1
  $P_LineOpening(line) $P_BlockLinesIterator / $P_BlockThingsIterator / $P_PathTraverse as needed
- shared result globals (in 02_globals): $tmthing $tmfloorz $tmceilingz $tmdropoffz $ceilingline
  $numspechit $floatok $opentop $openbottom $openrange $lowfloor $linetarget $attackrange
  $onground (player on ground) $crushchange $nofit

enemy (20_enemy.wat) — chapter 06: $P_NoiseAlert(target,emitter), all monster actions A_Look A_Chase
  A_FaceTarget A_PosAttack ... A_Explode A_Fall A_Scream A_XScream A_Pain A_PlayerScream A_BossDeath
  A_KeenDie A_Brain* A_Spawn* A_Vile* A_Fire* A_Fat* A_Skel* A_Tracer A_Skull* A_Pain* (all (mo)), and
  $P_CheckMeleeRange etc. privately. $P_SpawnBrainTargets is not needed (A_BrainAwake collects).

weapon (30_weapon.wat) — chapter 07: $P_SetupPsprites(player) $P_MovePsprites(player) $P_DropWeapon(player)
  $P_SetPsprite(player,position,state) weapon actions A_WeaponReady A_Lower A_Raise A_ReFire A_CheckReload
  A_GunFlash A_Punch A_Saw A_FirePistol A_FireShotgun A_FireShotgun2 A_OpenShotgun2 A_LoadShotgun2
  A_CloseShotgun2 A_FireCGun A_FireMissile A_FirePlasma A_FireBFG A_BFGsound A_Light0 A_Light1 A_Light2
  (all (player, psp)), A_BFGSpray(mo); $P_TouchSpecialThing(special,toucher) $P_DamageMobj(target,
  inflictor,source,damage) $P_KillMobj(source,target) $P_GiveAmmo/... privately.

spec (40_spec.wat) — chapter 08: $P_CrossSpecialLine(linenum,side,thing) $P_UseSpecialLine(thing,line,side)->bool
  $P_ShootSpecialLine(thing,line) $P_PlayerInSpecialSector(player) $P_UpdateSpecials $P_SpawnSpecials
  $P_InitPicAnims $P_InitSwitchList $T_Dispatch(func,th) $T_MovePlane(...) EV_* and helpers.
  `$levelTimer`, `$levelTimeCount` if needed. Mover structs are defined in that file (documented there).

render (50_render*.wat) — chapter 09: $R_Init $R_InitData (textures, flats, sprites, colormaps; called at
  startup) $R_TextureNumForName(nameptr)->num (fatal if unknown, '-' → 0) $R_CheckTextureNumForName(nameptr)->num|-1
  $R_FlatNumForName(nameptr)->num $R_RenderPlayerView(player) $R_SetViewSize(blocks,detail)
  $R_ExecuteSetViewSize; `$skyflatnum $skytexture $numtextures $texturetranslation(ptr) $flattranslation(ptr)`
  (translation arrays are i32 per texture/flat, owned by render, written by spec animations).
  $V_DrawPatch(x,y,scrn,patchptr) $V_DrawPatchDirect $V_DrawPatchFlipped $V_DrawBlock $V_CopyRect etc.
  (video helpers live in render module, file 50_video.wat)

stbar (60_stbar.wat) — chapter 10 §1–3: $ST_Init $ST_Start $ST_Ticker $ST_Drawer(fullscreen,refresh)
  $ST_Responder(evptr)->bool $HU_Init $HU_Start $HU_Ticker $HU_Drawer $HU_Erase $HU_Responder(ev)->bool
  $AM_Responder(ev)->bool $AM_Ticker $AM_Drawer $AM_Stop $AM_Start; `$automapactive`

menu (70_menu.wat) — chapter 10 §4–7: $M_Init $M_Responder(ev)->bool $M_Ticker $M_Drawer $M_StartControlPanel
  $WI_Start(wbsptr) $WI_Ticker $WI_Drawer $F_StartFinale $F_Ticker $F_Drawer $F_Responder(ev)->bool
  $wipe_StartScreen $wipe_EndScreen $wipe_ScreenWipe(ticks)->done; `$menuactive`

sound (80_sound.wat) — chapter 11: $S_Init(sfxvol,musvol) $S_Start $S_StartSound(origin,sfx) $S_StopSound(origin)
  $S_StartMusic(m) $S_ChangeMusic(m,looping) $S_StopMusic $S_PauseSound $S_ResumeSound
  $S_UpdateSounds(listener mo) $S_SetMusicVolume $S_SetSfxVolume; output queues for JS.

game (90_game*.wat) — chapters 01, 12, 15, 16: D_DoomMain / exports to JS, G_Ticker, G_BuildTiccmd,
  G_Responder, demos, saves, title loop, dehacked, cheats, settings, I_FinishUpdate (palette → RGBA),
  G_DoReborn, G_ExitLevel, G_SecretExitLevel, G_InitNew/G_DeferedInitNew etc.

Event struct (passed as pointer `ev`): +0 type (0 keydown, 1 keyup, 2 mouse, 3 joystick) +4 data1 (key
code, original engine key codes: KEY_RIGHTARROW 0xae, LEFT 0xac, UP 0xad, DOWN 0xaf, ESCAPE 27, ENTER 13,
TAB 9, F1..F12 0xbb..0xc4/0xd7/0xd8, BACKSPACE 127, PAUSE 0xff, EQUALS 0x3d, MINUS 0x2d, RSHIFT 0x80+0x36,
RCTRL 0x80+0x1d, RALT 0x80+0x38, printable ASCII lower case) +8 data2 +12 data3.

## JS interface (exports of the module; written by game module)
- `wad_buffer(len)->ptr`: grows memory, returns 0x1000000. JS copies the WAD there.
- `start(len, argsptr)`: D_DoomMain. `args_buffer()->ptr`: 256 bytes for a command line string.
- `frame(ms)->i32`: run the tics due at time ms (35 per second), draw; returns 1 when a new picture is in RGBA.
- `post_event(type,d1,d2,d3)`; `rgba()->ptr`.
- Sound/music queues: see 80_sound.wat header.
Imports (`env`): log(ptr,len), fatal(ptr,len), file_read(nameptr,dst,max)->len|-1,
file_write(nameptr,src,len)->ok, and sound/music functions declared by the sound module in 00_head.

## Additions (cross-module details)

- Text helper: `$txt(index)->ptr` (index from docs/lists/texts.txt).
- Sound origins: an origin is any address p where p+12, p+16, p+20 are x, y, z — an object, or
  `sector + 40` for a sector's sound origin (its soundorg x,y,z at +52,+56,+60). The sound module may only
  read x,y(,z) of an origin and compare origins by address. Origin 0 = no position (full volume, center).
- Settings / view globals in 02_globals.wat: $usegamma $screenblocks $detailLevel $showMessages
  $mouseSensitivity $snd_SfxVolume $snd_MusicVolume $inhelpscreens $setsizeneeded $viewwindowx
  $viewwindowy $viewwidth $viewheight $scaledviewwidth $wipegamestate $nodrawers.
- Video (render module, 51_video.wat): $V_DrawPatch(x,y,scrn,patch) $V_DrawPatchDirect(same)
  $V_DrawPatchFlipped(x,y,scrn,patch) $V_CopyRect(srcx,srcy,srcscrn,w,h,dstx,dsty,dstscrn)
  $V_DrawBlock(x,y,scrn,w,h,src) $V_GetBlock(x,y,scrn,w,h,dst) $R_FillBackScreen $R_DrawViewBorder.
  Patches are pointers to the lump data in the WAD (`$W_CacheLumpName(nameptr)`).
- HUD font: `HU_Init` (stbar) stores 63 patch pointers for chars 33..95 (STCFN033..STCFN095) at 0x8F000;
  menu/finale/intermission may read them (HU_FONTSTART '!' = 33, HU_FONTSIZE 63).
- Game module provides: $I_SetPalette(n 0..13) $G_ExitLevel $G_SecretExitLevel $G_WorldDone
  $G_DeferedInitNew(skill,episode,map) $G_LoadGame(slot) $G_SaveGame(slot,descptr) $D_StartTitle $I_Quit
  $G_DeferedPlayDemo(nameptr). Cheats (chapter 01 §9) are implemented by the game module; the automap
  cheat calls `$AM_CheatToggle` (stbar).
- Spec module provides $P_ArchiveSpecials(ptr)->endptr and $P_UnArchiveSpecials(ptr)->endptr writing /
  reading the movers part of a saved game (chapter 12 §5.5), used by the game module.
- Intermission start struct (game fills, menu module reads) at 0xB0000: +0 epsd (0-based) +4 didsecret
  +8 last (0-based map) +12 next +16 maxkills +20 maxitems +24 maxsecret +28 maxfrags +32 partime (tics)
  +36 pnum, then per player i at +40+i×40: in, skills, sitems, ssecret, stime, frags[4], score.
- gameaction: 0 nothing 1 loadlevel 2 newgame 3 loadgame 4 savegame 5 playdemo 6 completed 7 victory
  8 worlddone 9 screenshot. gamestate: 0 LEVEL 1 INTERMISSION 2 FINALE 3 DEMOSCREEN.
- If you need a function of another module that is not in its stub, call it anyway and add a stub for it
  to `src/wat/98_stubs_<yourmodule>.wat` (and list it in your report); it is reconciled when merging.
  Module-private helpers must carry your prefix so names never collide.
