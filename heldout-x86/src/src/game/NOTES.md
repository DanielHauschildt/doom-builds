# game module - notes

Files: `d_main.asm` (start, main loop, timing, display, title loop, edition/version), `g_game.asm` (commands,
G_Ticker, G_Responder, new game/level/exit/intermission, demos, save/load requests), `p_saveg.asm` (saved games,
G_DoSaveGame/G_DoLoadGame/G_ReadSaveDescription), `m_misc.asm` (settings), `m_cheat.asm` (cheats + effects),
`s_sound.asm` (sound channels, music logic, PC speaker output).

## Implemented
- D_DoomMain: Z_Init, W_Init, edition/version by lumps (16 §16.2: first MAP01/E1M1 lump, E4M1/E3M1 not counting
  lump 0, version from DEMO1..3 first byte, retail -> Ultimate, Ultimate-less retail -> registered), startup
  messages, M_LoadDefaults, V_Init, M_Init, R_Init, P_Init, S_Init, HU_Init, ST_Init, D_StartTitle, D_DoomLoop.
- Timing 01 §3.5: NetUpdate per time step = I_StartTic, D_ProcessEvents, M_Ticker, then G_BuildTiccmd unless 3
  commands wait. TryRunTics waits (I_Sleep) for >= 1 command, runs one tic per waiting command
  (D_DoAdvanceDemo if requested, G_Ticker, gametic++). One group runs before the loop; then loop:
  TryRunTics, S_UpdateSounds(consoleplayer's mo), D_Display.
- D_Display exactly as d_main.c (10 §0.4, 09 §14): wipe_StartScreen/EndScreen/ScreenWipe(1=melt,...,tics),
  HU_Erase, AM_Drawer, ST_Drawer(fullscreen, redrawsbar), WI/F/page drawers, R_RenderPlayerView, HU_Drawer,
  palette on non-level kind change, R_FillBackScreen on entering the level phase, border counter (3) with
  menuactive/menuactivestate/viewactivestate, M_PAUSE, M_Drawer, NetUpdate, melt loop (no tics during it).
- Title loop 6/7 steps (7 for gameversion Ultimate/Final), pages, music, demos.
- G_Ticker, G_Responder (spy F12, title-loop menu, HU -> M_CheatResponder -> ST_Responder -> AM_Responder,
  F_Responder, pause key, gamekeydown), G_BuildTiccmd 01 §2.5 (keyboard only: no mouse/joystick devices;
  joyb_speed >= 20 = always run; recording turn rounding kept), turbo message, consistency (128 slots,
  only network games without playback, never happens here), pause/save buttons.
- G_InitNew (16 §16.5.17 corrections, M_ClearRandom, fast monsters 01 §4.4 on states 477..489 and the 3
  missiles, sky), G_DoLoadLevel, G_DoNewGame, G_DeferedInitNew, G_PlayerReborn, G_PlayerFinishLevel,
  G_CheckSpot (fog offsets with signed index into finetangent as spec 04 §7.2), G_DeathMatchSpawnPlayer,
  G_DoReborn, bodyque, G_ExitLevel, G_SecretExitLevel, G_DoCompleted (wminfo, next map 01 §6.3 incl.
  "unchanged" mistake, par times incl. E4 -> cpars and MAP33 raw), G_WorldDone, G_DoWorldDone.
- Demos: G_DeferedPlayDemo, G_DoPlayDemo (version byte per gameversion: 109 for 1.9/Ultimate; 1.2 short header
  not supported -> fatal error), G_ReadDemoTiccmd (end marker or end of lump), G_CheckDemoStatus.
  Serial lines: "G_DoPlayDemo: demoN started ...", "G_CheckDemoStatus: ... ended ...", "G_DoLoadLevel: ...",
  "G_DoCompleted: ...". No demo recording (no command line).
- Saved games 12 §5-§6 (p_saveg): slot n at I_SaveAreaLBA() + n*352 sectors, written in chunks of <=128 sectors.
  Version text "version %d" with the demo version number. G_LoadGame(slot) also accepts a "doomsav3.dsg"
  style string. G_SaveGame(slot, description). G_ReadSaveDescription(slot, dest) -> 1 if a game is there
  (dest gets max 23 chars + 0; "" if empty). Loading an empty slot = fatal error (missing file).
- Settings 01 §8: text block at I_SaveAreaLBA()+6*352 (128 sectors). Keys stored as scan codes (via core's
  `scan_xlat` table; 69 <-> KEY_PAUSE, KEY_RSHIFT written as 54). M_SaveDefaults() writes it (nobody calls it
  yet). chatmacroN values are stored into `chat_macros[N]` only when present in the block.
- Cheats 01 §9 + 10 §3.3: M_CheatResponder(event_t*) (always returns 0). Groups and "first only" order as spec,
  netgame = none, nightmare = only idclev; idspispopd only outside Doom II, idclip only in Doom II; iddt only
  while automapactive and not deathmatch -> AM_CycleCheat(). Status can feed the "map closed" key 0 by calling
  M_CheatResponder with an ev_keydown event whose data1 = 0.
- Sound 11 §2-§5: S_Init(sfxvol*8, musvol*8), S_Start, S_StartSound, S_StartSoundAtVolume, S_StopSound,
  S_UpdateSounds, S_ChangeMusic, S_StartMusic, S_StopMusic, S_PauseSound, S_ResumeSound, S_SetSfxVolume(0..127),
  S_SetMusicVolume(0..127). Display draw (M_Random) for every audible start except itemup/tink. Channel end time
  from the DS lump (c-32 samples / rate; invalid lump = 0 ms). Output: DP lump of the started sound on the PC
  speaker (if idle or priority number <= current), 140 tones/s through timer_hook, PIT ch2, port 0x61.
  Music: only the logic (validation, lumps must exist, pause flags); silent.

## Interface decisions other modules should know
- `snd_SfxVolume`/`snd_MusicVolume` are the 0..15 menu values; the menu calls S_SetSfxVolume(v*8).
- `gameversion` values = spec 16 §16.1 row numbers, constants `exe_doom_1_9` (6), `exe_ultimate` (8) ... defined
  in game/module.inc (visible to every module included after game).
- `playeringame` is a dword array; `gamekeydown` is 256 dwords; `key_weapon` is 8 dwords.
- `playerstarts`, `deathmatchstarts` (play) are assumed to be arrays of the 10-byte `mapthing_t`, and
  `deathmatch_p` a pointer to the next free deathmatch start.
- Thinker removal on load: P_RemoveMobj for P_MobjThinker thinkers, Z_Free for others, then P_InitThinkers.
- G_LoadGame takes a slot number.

## Uncertain / spec notes
- 12 §5.1 says "-1 for an empty weapon or flash picture" but §5.2 says "State 0 means none": I used 0 (as C).
- Mover "running" value at offset 8 is written as 1.
- Fog shift: relies on `finetangent` being 4096 entries directly before `finesine` (ARCHITECTURE says so).
- M_Ticker is called once per time step in NetUpdate (01 §3.5), not per tic.

## For the coordinator
- boot/stage2.asm: `jmp near pm_disk_io_tramp` at 0x7E04 is assembled with `bits 16` (E9 rel16) but is
  entered from 32-bit code, so every I_DiskIO call jumps into nowhere and hangs. Fix: replace by
  `db 0xE9` / `dd pm_disk_io_tramp - ($+4)` (tested in my build: reads work).
- I_Quit should call M_SaveDefaults() (settings are written when the program ends normally, 01 §7.1).
