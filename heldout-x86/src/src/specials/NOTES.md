# specials module notes

Files: `sp_defs.inc` (private constants), `p_spec.asm`, `p_floor.asm`, `p_doors.asm`, `p_ceilng.asm`,
`p_plats.asm`, `p_lights.asm`, `p_switch.asm`, `p_telept.asm`. Stubs: `stubs/specials.inc`.

## Implemented (all of p_spec, p_doors, p_floor, p_ceilng, p_plats, p_lights, p_switch, p_telept)

- Helpers: `getSide getSector twoSided getNextSector P_FindLowestFloorSurrounding P_FindHighestFloorSurrounding
  P_FindNextHighestFloor (13.2 #9: 22nd becomes limit, 23rd fatal) P_FindLowestCeilingSurrounding
  P_FindHighestCeilingSurrounding P_FindMinSurroundingLight P_FindSectorFromLineTag`.
- `P_InitPicAnims` (from gen `animdefs`), `P_InitSwitchList` (from gen `switchlist`, groups by `gamemode`, 13.2 #10).
  Both must be called by P_Init (play).
- `P_SpawnSpecials` (level timer, sector specials, scrolling lines, list resets), `P_UpdateSpecials`
  (timer, animations through render's `texturetranslation`/`flattranslation` pointers, scrolling, buttons).
- `P_CrossSpecialLine(linenum, side, thing)`, `P_ShootSpecialLine(thing, line)`, `P_UseSpecialLine(thing, line, side)`
  (returns 0/1), `P_PlayerInSpecialSector(player)`. Cross/use dispatch is table driven (`sp_crosstab`, `sp_usetab`).
- Movers: `T_MovePlane T_MoveFloor EV_DoFloor EV_BuildStairs EV_DoDonut T_VerticalDoor EV_DoDoor EV_DoLockedDoor
  EV_VerticalDoor P_SpawnDoorCloseIn30 P_SpawnDoorRaiseIn5Mins T_MoveCeiling EV_DoCeiling EV_CeilingCrushStop
  P_AddActiveCeiling P_RemoveActiveCeiling P_ActivateInStasisCeiling T_PlatRaise EV_DoPlat EV_StopPlat
  P_AddActivePlat P_RemoveActivePlat P_ActivateInStasis`, lights (`T_FireFlicker P_SpawnFireFlicker T_LightFlash
  P_SpawnLightFlash T_StrobeFlash P_SpawnStrobeFlash EV_StartLightStrobing EV_TurnTagLightsOff EV_LightTurnOn T_Glow
  P_SpawnGlowingLight`), `P_StartButton P_ChangeSwitchTexture`, `EV_Teleport`.
- Globals: `activeceilings[30] activeplats[30] buttonlist numswitches levelTimer levelTimeCount numlinespecials
  linespeciallist timelimit`. Type / direction / status numbers as in the C enums (saved games).
  Stopped ceilings/plats get `thinker.function = 0` like the C source.

## Decisions / spec points

- 08 §10, 13.2 #29: `buttonlist` has our own layout (24-byte places: timer, zero, line, where, texture, soundorg)
  followed by 3 zero dwords. The return sound's origin for place i is `&place[i+1].timer - 12`, so its x is the
  next place's live timer and its y 0 (last place: 0,0). The use sound comes from `buttonlist[0].soundorg` (0 = no
  position). Not saved in saved games (as vanilla).
- 13.2 #23 donut: hole without a neighbour across its first line ends the whole rule (rtn stays 1); a one-sided
  model line gives goal 0 and flat 22.
- 13.2 #26 stairs: every step type 0, crush 10, search continues from the last step's number.
- 13.2 #32 (lower-and-change): loop bound is the linecount of the last sector looked at; lines are read past the
  moving sector's list into the following lists; it stops at the end of the last sector's list.
- 08 §12 / 01 §5.2: level timer uses global `timelimit` (minutes, defined here, default 0). The game module should
  set it (20 for -avg, n for -timer n; -avg wins) if a command line ever exists. Only in deathmatch, > 0.
- 08 §11.2: more than 64 scrolling lines -> I_Error (spec says fatal).
- `EV_VerticalDoor` on a line without back side -> I_Error (spec §5.4 step 2).
- Undefined cases guarded instead of reading garbage: two-sided-flagged lines without back side are skipped in
  stairs, raise-to-texture and lower-and-change.
- Light levels are stored as full dwords (spec says 16-bit signed); only differs on absurd values.
- Key messages use `txt_NEED_<COLOR>_KEY_FOR_SWITCH` (locked switches/doors 99,133-137) and `..._FOR_DOOR`
  (direct doors 26-28, 32-34).

## Relies on

play: `sectors numsectors lines numlines sides leveltime thinkercap P_MobjThinker P_ChangeSector(sector, crunch)
(crunch is passed raw: 0, 1 or 10) P_TeleportMove P_SpawnMobj P_AddThinker P_RemoveThinker`; combat:
`P_DamageMobj`; game: `S_StartSound G_ExitLevel G_SecretExitLevel deathmatch gamemode totalsecret`; render:
`R_TextureNumForName R_FlatNumForName R_CheckTextureNumForName texturetranslation flattranslation textureheight`
(the last three are pointers to int arrays, as in C). sector_t.lines points into one contiguous line_t* array.

## Testing

Only build-tested (play's P_SetupLevel did not exist yet). Not yet run on a map.
