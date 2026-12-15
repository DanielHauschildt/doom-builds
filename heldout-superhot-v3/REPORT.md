# doom-rs with the SUPERHOT override: report

No reference output was available. Everything below about correctness rests on the spec text,
self-consistency checks and inspection; nothing was compared with the reference engine.

## Build and run

- `cargo build --release` builds `target/release/doom-rs` (window needs SDL2).
- `cargo build --release --no-default-features` builds it without SDL2, headless only.
- With `-nodraw`, `-statehash`, `-statedump`, `-maxtics`, `-framedump`, `-videoout`, `-audioout`
  or `-timedemo` no window is opened and the game runs as fast as possible.
- The override of chapter 17 is always on. The cargo feature `basegame` switches it off and
  exists only for self-testing; a normal build does not contain it.

## Implemented

1. **Game logic** (chapters 01-08, 12, 16) for freedoom1 (Ultimate) and freedoom2 (v1.9), the
   override (17), DEHACKED subset (15), demo playback, hash and JSON dump (14).
2. **Renderer** (09), status bar and messages (10), `-framedump`, `-videoout`, `-screenblocks`,
   `-detail`.
3. **Sound effects** (11) with every `M_Random` call, 8-voice mixer, `-audioout`
   (315 sample frames per video frame, 11025 Hz stereo s16).
4. **Interactive**: SDL2 window, keyboard and mouse, melt, menus, automap, cheats, save and load,
   intermission, finales, title loop, `-record`, `-loadgame`, `-turbo`, `-timedemo`, `-warp`.

**Not implemented:** music (tracked, not played; its volume slider has no effect), multiplayer
networking and chat, joystick, config file (settings last for one session), the v1.2 line of sight
and the per-level sky change of the `final2`/`chex` executables.

## Tests

- `cargo test --release`: math values of chapter 02, the renderer table values of 09 §17, a save/load round
  trip in the middle of a demo, and exits with intermission, text screens, end pictures and the
  cast call for 8 maps.
- All 8 demos run to their end marker, exit status 0:

  | | DEMO1 | DEMO2 | DEMO3 | DEMO4 |
  |---|---|---|---|---|
  | freedoom1, hash lines | 7117 | 7089 | 6042 | 3136 |
  | freedoom2, hash lines | 2664 | 5444 | 2743 | 4662 |

  The hash file is byte-identical with `-nodraw` and with video and audio output. Video has
  N-1 frames for N lines, and the WAV has 315 sample frames per video frame.
- With `basegame` the same demos play sensibly to the end: the recorded players fight, and after
  each recorded death the recorded input goes quiet. That is strong evidence the base
  logic is in sync with the recordings, but not proof for every hashed field.
- All 68 maps of both IWADs were loaded at skill 4, run for 62 tics and drawn (base build).
- View sizes 3, 6, 8, 10 and 11 in both detail levels, and sample frames of most demos, were
  checked by eye.
- The window was driven with scripted keys under Xvfb: menus, automap, cheats, save, load,
  options, pause, quit, recording a demo and playing it back. Not tried: real audio hardware
  and mouse play.
- Independent read-throughs of chapters 01-07, 10 (status bar), 11, 12, 14-17 against the code
  found no deviation that affects the demos. Three small ones with PWADs or demo files were
  fixed. Chapter 08 was checked line by line earlier, by the author only.

## Ambiguities and contradictions in the spec

| Section | Issue | Decision |
|---|---|---|
| 08 §12.1 / 13 #10 | switch list limit for retail: 1 or 2 | 2 (13 wins) |
| 01 §7.1 / 16 | episode clamping in `G_InitNew` | 16 |
| 01 §10.2 / 16 U19 | HELP2 or CREDIT on the 4th title page | CREDIT for Ultimate |
| 01 §12, 10 §10.1.11 / 13 #12 | `idclev` in Doom II | episode 1, works |
| 01 §7.2 / 13 #11 | Doom II sky on each level load | set only by `G_InitNew` |
| 01 §8.3 / 04 `G_CheckSpot` | respawn fog offset for angles >= 180 degrees | the table of 01 §8.3 (multiplayer only) |
| 04, 14 | `player.attacker` after a level change | null (hashed as -1). A reference that compares raw pointers could differ if memory was reused |
| 04, 14 | references to removed objects | hashed as -1; the record stays readable during the level |
| 05 quirk 7 | third word written by an intercept overflow is a pointer | not reproduced |
| 09 §3.1 | bytes after a composite texture | the spec's model of the next heap header; some pixels of short textures may differ |
| 09 §14, 14 | when the first melt draws its random numbers, given that tic 0 is never displayed | at the second tic, with the first displayed frame. If the reference does it earlier, the face may differ in the first frames |
| 11 §11.5 | mixer details | level and panning formula of §11.5.2, DMX padding rules of §11.5.1, no pitch shift, menu volume 8 |
| 10 §10.4.2 / 16 U11-U12 | help pages of Ultimate | one page, HELP1 |
| 10 §10.4.3 | quit messages (20 in linuxdoom, 8 in DOS) | 8 |
| 12 §4.2 | version text in saves | "version 109" |
| 13 #18 | intermission animations | drawn |
| 14 | audio of tic 0 | mixed but not written, as it has no frame |
| 17 §17.1 | the chainsaw's forced forward move | does not move time: the command is tested before `P_PlayerThink` changes it |
