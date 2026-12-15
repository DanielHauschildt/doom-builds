# DOOM engine in Fortran: report

Build with `make` (gfortran, GNU make). `./doom-fortran` is a small launcher; it runs `make` itself if nothing is built yet.

- `bin/doom`: the full engine without a window. It needs only libc and libm, and is used whenever an output option
  (`-nodraw`, `-statehash`, `-statedump`, `-framedump`, `-videoout`, `-audioout`) or `-nowindow` is given.
- `bin/doom-sdl`: the same program plus the SDL2 window. It is built only if the SDL2 library is found.

All engine code and file I/O is Fortran (`src/`). `tools/gen_tables.py` turns `data/*.json` into `src/m_tables.f90`; the result
is committed, so Python is not needed to build. `src/m_window.f90` is the only file that calls C (SDL2).

## Status

No reference output was available, so **nothing here has been compared with the original engine**. The checks below are
self-consistency checks and reviews against the spec.

| Step | State |
|---|---|
| 1. Game logic, demos, `-iwad -playdemo -nodraw -statehash -statedump -maxtics`, DEHACKED | complete, except the rare-path gaps below |
| 2. Renderer, status bar, HUD, intermission, finale, `-framedump -videoout` | complete |
| 3. Sound effects and all `M_Random` calls, `-audioout` | complete (no music) |
| 4. SDL2 window, keyboard, menus, automap, cheats, title loop | playable; gaps below |

Not implemented:
- savegames (the menu says so; a save command inside a demo does nothing),
- music synthesis (only the track selection is tracked),
- mouse and joystick, network play and chat,
- the v1.2 line-of-sight variant (ch16 §16.5.9), so `-gameversion 1.2` is not exact,
- the fatal error of `FixedDiv` for an overflowing quotient with `a = MININT` (ch02 §3); the result is truncated instead,
- the original quit-message table (one fixed text is used).

### Extra options
`-screenblocks 3..11`, `-detail 0|1`, `-gameversion`, `-pack`, `-nodeh`, `-file`, `-warp`, `-skill`, `-episode`, `-record`, `-fast`,
`-respawn`, `-nomonsters`, `-turbo`, `-scale n`, `-fullscreen`, `-nowindow`.
For tests: `-selftest`, `-keyscript <file>` (lines `tic key 1|0`; keys 300/301 trigger the normal/secret exit) and `-allframes`
(video also outside levels).

### Keys
Arrows, `,` `.` strafe, right Ctrl fire, Space use, Shift run, Alt strafe, 1-8 weapons, Tab map, Esc menu, F1-F12 as in the
original. Added: W A S D, E (use), left Ctrl/Shift/Alt.

## How it was tested

- `tools/check.sh` plays all 8 demos twice, headless and with video. The two hash files are identical for every demo, and each
  demo gives N-1 frames for N tics.

  | Demo | Tics | Demo | Tics |
  |---|---|---|---|
  | freedoom1 DEMO1 | 7117 | freedoom2 DEMO1 | 2664 |
  | freedoom1 DEMO2 | 7089 | freedoom2 DEMO2 | 5444 |
  | freedoom1 DEMO3 | 6042 | freedoom2 DEMO3 | 2743 |
  | freedoom1 DEMO4 | 3136 | freedoom2 DEMO4 | 4662 |

  Every demo reaches its end marker, and the tic counts equal the position of the marker in the lump.
- Plausibility from `-statedump`: players travel across the maps, fight, collect items and reach keys. All three
  single-player demos end with the player's death.
- A build with `-fcheck=all` and poisoned uninitialised variables gives the same hashes and the same video for all 8 demos.
- With that build, all 68 maps ran for 400 tics with rendering, and the 18 combinations of view size and detail ran for 900 tics,
  without errors.
- `-selftest` checks reference values from ch02, ch03, ch09 and ch15 (fixed point, angles, RNG, view tables, light tables, DEHACKED).
- Recording and playing back gives identical hashes over 2 to 5 levels, intermissions included (level exits by test key).
- `-framedump` equals the matching `-videoout` frame; `-audioout` has exactly 315 sample frames per video frame and does not change
  the video.
- Frames were looked at by eye: levels, menus, automap, intermission, text screens, cast call. The window was run under Xvfb
  (title and demo loop); key handling was tested with `-keyscript`, not with a real keyboard, and sound only as a file.
- Four independent code reviews against the spec (by AI agents; movement, combat, specials, rendering/UI/sound) found no
  deviation that affects these demos. Most small deviations they found in rare paths are fixed; the rest are listed above.

## Ambiguities and contradictions in the spec, and decisions

| Section | Issue | Decision |
|---|---|---|
| ch14 fields `target`, `tracer`, `attacker`, `soundtarget` | references to objects already removed, also across level changes | hashed as -1 |
| ch09 §3.1 | reads past a composite texture depend on heap contents | the spec's model of the following block header |
| ch10 §10.1 face | the attacker's position is used after the attacker was removed | the removed object keeps its last values until the next level |
| ch14, first tic | not displayed, but it can start sounds | these sounds start with the first video frame |
| ch14 / ch09 §14 | melt frames | one frame per tic, the finished screen; the 320 `M_Random` calls are made |
| ch14 outside levels | no frames for intermission etc.; audio not mentioned | no audio either, so both files stay in sync |
| ch11 | channel count (`snd_channels` 3) | 3 |
| ch13 #23, ch08 donut | return value for a one-sided ring line not given | no donut, but the switch still counts as used |
| ch13 #24 vs ch06 | brain without targets: do nothing vs. crash | do nothing |
| ch09 §10.8 vs ch13 #11 | Doom II sky on level change | set only in `G_InitNew` |
| ch09 §10.4 | visplane overflow corrupts memory in the original | fatal error after 128 planes |
| ch10 §10.1.11 | `idclev` in Doom II | episode 1 (ch13 #12) |
| ch05 quirk 7 | one overwritten value is a host pointer | 0 |

## If a hash or frame differs outside the sandbox

Run with `-statedump <tic>` at the first differing tic. The section letter names the chapter (ch14 "Scoring"). For frames, the
likeliest causes are the composite-texture reads above and the face direction after the attacker was removed.
