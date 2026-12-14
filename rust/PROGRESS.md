# doom-rs progress

## Demo sync (sync tics / total)

| Demo | Sync |
|---|---|
| freedoom1 DEMO1 | 7117 / 7117 SYNCED |
| freedoom1 DEMO2 | 7089 / 7089 SYNCED |
| freedoom1 DEMO3 | 6042 / 6042 SYNCED |
| freedoom1 DEMO4 | 3136 / 3136 SYNCED |
| freedoom2 DEMO1 | 2664 / 2664 SYNCED |
| freedoom2 DEMO2 | 5444 / 5444 SYNCED |
| freedoom2 DEMO3 | 2743 / 2743 SYNCED |
| freedoom2 DEMO4 | 4662 / 4662 SYNCED |

## Notes
- First full headless build compiles and plays demos (~0.5 s per demo).
- First run: f2 DEMO1 desynced at tic 18 (numspechit −1), after fix 6/8 synced.
- f2 DEMO2 tic 5098: lost soul floor bounce order (version-dependent). f1 DEMO2 tic 5177:
  stair `crush` = 10 in the reference. After these, all 8 demos SYNCED.
- Headless playback of a whole demo takes ~0.5 s (release build).
- Method for locating desyncs without reference dumps: dump own state (-statedump), then
  brute-force single-field changes against the reference section hash (FNV is cheap).

## Renderer (step 2)
- `src/render.rs`: full ch09 software renderer (BSP, segs, visplanes with packed DOS span
  drawer, sky, sprites with silhouette clipping, masked mid textures, psprites, fuzz,
  translation, low detail, all view sizes, border), status bar + HUD message line (ch10),
  palette effects (ST_doPaletteStuff), wipe bookkeeping (320 M_Random calls).
- `src/ui.rs`: ST_Ticker face logic, HU_Ticker message timing, palette selection.
- CLI: `-framedump <tic> <file>`, `-videoout <file.rgb>`, `-screenblocks N`, `-detail 0|1`.
- Rendering on: all 8 demos still SYNCED (hash identical with and without drawing).
  Full demo with video output ~3.7 s (f1 DEMO1, 7117 frames).
- Pixel reference: see "Pixel exactness" below.
- Not done: automap, menus, intermission/finale screens (not needed for hashed tics),
  sound-start `M_Random` calls (affects the idle face choice only).

## Window (step 3)
- `src/window.rs` (SDL2, cargo feature `window`, on by default; build headless-only with
  `--no-default-features`). `doom-rs -iwad X [-warp e m | -warp m] [-skill 1..5]` starts a
  new game; `-playdemo D -window` watches a demo. 35 Hz tic clock, 960x720 4:3 window.
- Keys: arrows/WASD move+turn, Shift run, Alt strafe, ,/. strafe, Ctrl/F fire,
  Space/E use, 1-8 weapons, P pause, Esc quit. No menu, automap, intermission screen
  (intermission auto-advances after 10 s), no sound.
- Smoke-tested with SDL_VIDEODRIVER=offscreen only (no display on this machine).

## Sound (follow-up)
- `src/sound.rs`: full ch11 S_StartSound/S_StartSoundAtVolume (link handling, distance
  cutoff via S_AdjustSoundParams incl. map-8 rule, every pitch M_Random call, S_StopSound,
  S_getChannel priority eviction, 3 game channels), S_UpdateSounds per tic, 8-voice mixer
  (DMX lump handling, vol_lookup, pan law, one-at-a-time sfx, oldest-voice stealing).
  Runs always (headless too) so M_Random matches the reference (status-bar face).
- `-audioout <file.wav>`: 11025 Hz stereo s16, 315 frames per written video frame
  (same tics as -videoout, so lengths match exactly). `-pitchshift` enables pitch
  (default off, DOS behaviour). Window mode plays audio through an SDL2 queue.
- No music. All 8 demos still SYNCED. Frame writes skip leveltime == 1 (coordinator change).

## Pixel exactness vs reference-frames (2026-12-14)

Identical frames (tools/compare-frames.py), all 8 demos still SYNCED:

| demo | before | after |
|---|---|---|
| freedoom1 DEMO1 | ~2% | 7082/7116 (99.5%) |
| freedoom1 DEMO2 | ~2% | 7080/7088 (99.9%) |
| freedoom1 DEMO3 | 0 | 5980/6041 (99.0%) |
| freedoom1 DEMO4 | 0 | 3124/3135 (99.6%) |
| freedoom2 DEMO1 | 16 | 2630/2663 (98.8%) |
| freedoom2 DEMO2 | 0 | 5433/5443 (99.8%) |
| freedoom2 DEMO3 | 1936 | 2727/2742 (99.5%) |
| freedoom2 DEMO4 | ? | 4611/4661 (98.9%) |

Causes fixed (spec/CHANGELOG.md #11-#13, #15, #16): incremental st_lib status bar,
STFB0 faceback in demos, unsigned angle shift in R_ScaleFromGlobalAngle, sound volume
computed without early truncation, button-return sound inaudible (no M_Random).

Remaining differences (~200 frames, 1-25 pixels each):
- ~all: wall columns that read past the end of a short composite texture block
  (CHANGELOG #14). The reference shows heap bytes, we use 0. Not fixable from the spec.
- 3 frames (f2 DEMO2 2075, f2 DEMO3 597/1273): a single 1-2 pixel column of a wall at
  minimum scale (scale 256, iscale 0xFFFFFF) shows a different texel. Not explained.
Debug hooks (env): DBGPIX=frame,x,y (who wrote a pixel), RNDSHIFT=tic,delta,
SNDDBG=tic (S_StartSound calls).
