# Module play - notes

Files: `p_tick.asm` (thinkers, P_Ticker, leveltime, validcount, M_ClearBox/M_AddToBox), `p_maputl.asm`
(side tests, openings, block lists, iterators, P_PathTraverse, R_PointInSubsector), `p_map.asm` (position
check, P_TryMove, P_TeleportMove, sliding, aiming, shots, use, blasts, P_ChangeSector), `p_mobj.asm`,
`p_user.asm`, `p_sight.asm` (1.9 BSP sight), `p_setup.asm` (map loading, P_SetupLevel, P_Init).

## Implemented

Everything listed for the module: all of p_setup, p_tick, p_mobj, p_map, p_maputl, p_sight, p_user, m_bbox,
R_PointInSubsector. Globals with the C names: `leveltime validcount thinkercap`, map arrays (`vertexes segs
sectors subsectors nodes lines sides` + `num*`), `blockmaplump blockmap bmapwidth bmapheight bmaporgx bmaporgy
blocklinks rejectmatrix totallines deathmatchstarts deathmatch_p playerstarts`, `opentop openbottom openrange
lowfloor trace intercepts intercept_p`, `tmbbox tmthing tmflags tmx tmy floatok tmfloorz tmceilingz
tmdropoffz ceilingline spechit numspechit linetarget shootthing shootz la_damage attackrange aimslope topslope
bottomslope usething bomb* crushchange nofit slidemo bestslide* tmxmove tmymove`, `itemrespawnque
itemrespawntime iquehead iquetail`, `onground`, `sightzstart strace`.

Extra helpers callable by others: `P_ThingHeightClip`, `P_HitSlideLine`, `P_TraverseIntercepts`.
`divline_t` / `intercept_t` strucs are defined at the top of p_maputl.asm (visible to modules included later).

Spec rules handled explicitly:
- 13.2#4 / 05 §14.1 spechit overflow: all touched lines kept (array of 1024); 9th-12th write tmbbox
  top/bottom/left/right, 13th sets `crushchange`, 14th clears `nofit` (spec says "forgotten"), value
  `0x01C09C98 + 62*linenum`.
- 13.2#5 / 05 §14.2 intercept overflow: all kept (8192 entries); 131st -> openbottom, 143rd -> `bulletslope`,
  145th-147th -> `playerstarts` fields per table, 148th-150th -> bmapwidth/bmaporg/bmapheight.
- 13.2#6 blast range without MAXRADIUS. 13.2#22 short REJECT padding (copied into a padded PU_LEVEL buffer).
- 03 §2.5 made-up back sector (static `ps_fakesector`, floor 1675863, ceiling 7341812).
- 03 §2.8 sector line lists contiguous in one buffer; soundorg and blockbox with the "else if" box.
- 04 §1.1 P_Ticker paused/menu/viewz==1 rule; 04 §4.2 / 16 §16.5.1 lost soul bounce by `gameversion >= exe_ultimate`.
- 04 §5.1 non-Doom II thing numbers stop placing; missing player start (non-deathmatch) is `I_Error`.
- 04 §5.2 type <= 0 ignored; `-skill 0` gives bit 30 naturally (shl by -2).
- 05 §8 aim with no shooter uses a zeroed dummy mobj. Two-sided line without back side in aim/shoot: last
  opening and "floors/ceilings differ" (05 §8/§9). Sight: line without back side blocks (05 §13.2).
- 05 §13.3 sight side test incl. the horizontal x==y mistake.

## Decisions / uncertain

- Removed mobjs (04 §1.3): P_RunThinkers unlinks removed thinkers. Non-mobj thinkers are Z_Free'd at once;
  removed mobjs (marked by P_RemoveMobj with magic 'RMOB' in `mobj_t.pad2`) are kept allocated until 4096 more
  mobjs have been removed, so references keep the removal-time values. The ring is reset in P_SetupLevel
  before Z_FreeTags.
- P_SetMobjState: an endless 0-tic chain is detected after 1,000,000 steps -> I_Error.
- PT_EARLYOUT is supported but not used (1.2 sight not implemented; 16 §16.5.9 version 1.2 is not a target).
- R_PrecacheLevel is not called (everything is in memory).
- Blockmap offsets and line numbers read as signed shorts (as the C code); vertex/sector/side/seg indices of
  map records are read unsigned.
- Infighting patch switch (05 §3.2 step 2, chapter 15) not supported (Freedoom patch doesn't need it).
- P_Init calls P_InitSwitchList, P_InitPicAnims, R_InitSprites(sprnames) as the C code; it needs render's
  R_TextureNumForName/R_FlatNumForName to work (currently fails with the stubs).

## Relies on (other modules)

combat: P_DamageMobj, P_TouchSpecialThing, P_MovePsprites, P_SetupPsprites, `bulletslope`.
specials: P_CrossSpecialLine(linenum, side, thing), P_ShootSpecialLine(thing, line), P_UseSpecialLine(thing,
line, side), P_PlayerInSpecialSector, P_SpawnSpecials, P_UpdateSpecials, P_InitSwitchList, P_InitPicAnims.
game: S_StartSound, S_StopSound, S_Start, G_PlayerReborn, G_DeathMatchSpawnPlayer, and globals `players
playeringame consoleplayer paused netgame demoplayback deathmatch gameskill gamemap gamemode gameversion
respawnmonsters nomonsters totalkills totalitems totalsecret wminfo bodyqueslot`.
render: R_InitSprites, R_FlatNumForName, R_TextureNumForName, `skyflatnum`. ui: `menuactive`.
status/ui: ST_Start, HU_Start.

## Testing

Private driver `build-play/ptest.asm` (+ `build-play/main_test.asm`, which renames the game's D_DoomMain):
loads freedoom2 MAP01 on skill 2 (139 thinkers, 18 kills, 32 items), walks/strafes/turns the player with a
fake ticcmd for ~500 tics (moves, steps down, slides along walls), fires 20 hitscan shots and a rocket, and
checks sight. No errors.
