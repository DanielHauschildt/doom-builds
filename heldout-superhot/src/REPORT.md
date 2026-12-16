# doom-rs: report

A complete DOOM engine in Rust written from `/home/doombuild6/spec` (chapters 00-16 plus the
chapter 17 "time moves when you move" override, which is always on). About 8,000 lines of code
plus generated tables. The only crate used is the vendored `sdl2` 0.37, and only for the window.

    cargo build --release                         # with the SDL2 window (needs libSDL2)
    cargo build --release --no-default-features   # headless only, no SDL2 needed
    target/release/doom-rs -iwad freedoom1.wad -playdemo DEMO1 -nodraw -statehash out.txt
    target/release/doom-rs -iwad freedoom1.wad -warp 1 1 -skill 3      # play

## What is implemented

1. **Game logic, override, demo playback.** Everything in chapters 01-08, the DEHACKED subset of
   chapter 15 and the version branches of chapter 16. All options of chapter 14: `-iwad`,
   `-playdemo` (lump or file), `-nodraw`, `-statehash`, `-statedump`, `-maxtics`, `-framedump`,
   `-videoout`, plus `-screenblocks` and `-detail`. Also `-skill -warp -episode -file -fast -respawn
   -nomonsters -turbo -timer -avg -deathmatch -altdeath -loadgame -gameversion -pack`.
2. **Renderer and 2D screens.** Software renderer of chapter 09 (both detail levels, all view
   sizes), status bar, HUD text, palettes, automap, menus, intermission, finales, cast call, title
   loop, melt wipe.
3. **Sound effects** per chapter 11, with `-audioout file.wav`: 11025 Hz stereo s16, 315 sample
   frames per video frame. Every `M_Random` call of the sound path happens with `-nodraw` too.
4. **SDL2 window**: 35 Hz, 4:3 scaling, keyboard, sound effects, menus, automap, savegames.
   Keys: arrows, Ctrl fire, Space use, Shift run, Alt strafe, `,` `.` sidestep, 1-8 weapons, Tab map, Esc menu.

Any of the file-writing options or `-maxtics` selects the headless loop; no window is opened.

### Not implemented

- **Music playback** (MUS/GENMIDI). Music changes are tracked but silent; `-audioout` has effects only.
- **Demo recording**, `-timedemo`, real network play and typed chat. Multiplayer demos play fully.
- **Mouse and joystick**, the configuration file, `@response` files, `-config`, `-devparm`.
- The `doom12.deh` / `chex.deh` / Hacx patches of ch16 §16.5.21, so versions 1.2, Chex and Hacx
  select the right code branches but not the right tables.

## How it was tested

**No reference hashes or frames were available, so a match with the scorer's files is not proven.**
What was checked:

- **All 8 demos run to their end marker** with no fatal error, one hash line per recorded tic:
  7117, 7089, 6042, 3136 (freedoom1) and 2664, 5444, 2743, 4662 (freedoom2).
- **Base game check.** The demos were recorded without the override, so the test-only cargo feature
  `basegame` compiles it out. Played that way the recorded players behave sensibly: 86 kills on
  E1M6, 33 on MAP03, 28 on MAP22, and all three single-player runs end within about 100 tics of
  the player's death. Co-op scores keep rising to the end. A desync would show up as
  players walking into walls. This covers the base logic well, but not the override itself.
- **Override**: engine tests for ch17 §17.3 (an idle player's monsters tick only when `leveltime & 7`
  was 0, turning does not move time, a fired rocket hangs and moves every 8th tic).
- **Rendering does not change state**: hash files with drawing, video and audio are byte-identical
  to `-nodraw` for all 8 demos, in both rule sets. Video and audio have the same frame count,
  one less than the hash lines per level loaded.
- **Renderer**: compared with chapter 09 section by section, the table values of ch09 §17 are unit
  tests, and frames from the demos at several view sizes and detail levels were inspected by eye.
- **Screens**: tests drive title, menus, automap, cheats, pause, save/load, secret exit,
  intermission and the finales through key events; the resulting frames were inspected. All 68
  maps load and run for 70 tics.
- **Window**: run with SDL's dummy video and audio drivers only (a 2664-tic demo took 77 s, as
  expected at 35 Hz). It has not been seen on a real display or heard on a real sound device.

Run the tests with `cargo test --release`. They need the IWADs (path in `DOOM_IWADS`, default is the
spec directory) and pass silently when those are missing.

## Ambiguities and contradictions in the spec, and what I did

| Where | Issue | Decision |
|---|---|---|
| ch12 §1.1/§2.2 vs ch13 #1, ch16 §16.5.18 | Demo version 110 vs 109 | Only the emulated version's byte is accepted; others are fatal |
| ch12 §3.5 vs ch14 | The tic in which the end marker is read still runs in the original | With `-playdemo` the program quits at the marker, before `P_Ticker`; no hash line for that tic |
| ch12 §3.5 | Playback of a recorded save command writes a savegame | The message appears, but no file is written during demo playback |
| ch12 §4.2 | Savegame version 110 or 109 | `version 109` |
| ch12 §4.9 | `tracer` after loading is a dangling pointer | Null (ch13 #21) |
| ch14 vs ch09 §14 | The first tic of a level is never displayed, but a wipe is due | The wipe and its 320 `M_Random` calls happen with the second tic's frame |
| ch14 | `-framedump` for a tic that has no frame (`leveltime == 1`, intermission) | No file is written |
| ch01 §7.2 vs ch13 #11, ch16 N4 | Sky set on each level load or only in `G_InitNew` | Only in `G_InitNew` and after loading a save; Ultimate uses the episode's sky |
| ch01 §12.2 vs ch13 #12 | `idclev` in Doom II | Works (episode 1); a map that is not in the IWAD is ignored |
| ch10 §10.1.11 | `idmus` with out-of-range digits is fatal in linuxdoom | "Impossible selection" message |
| ch10 §10.5.3, §10.5.11, ch13 #18-19 | linuxdoom `french`/`commercial` bugs | English texts, intermission animations drawn |
| ch10 §10.4.3 | Quit messages: linuxdoom table vs 8 per game in DOS | 8 messages, chosen by `gametic % 8` |
| ch10 §10.6.1 | Final DOOM finale texts and map names never selected in linuxdoom | TNT and Plutonia use their own strings |
| ch10 §10.1.2 vs ch13 #31 | Face background per console player | Always `STFB0` |
| ch09 §3.1 | Reads past a composite texture block | The spec's deterministic model |
| ch09 §9.1, §11.4 | Sprite column out of range is an `I_Error` in RANGECHECK builds | The column is skipped |
| ch11 §11.5.3-4 | linuxdoom mixer defects, pitch shifting | DMX-like mixer, no pitch shift, `M_Random` still consumed |
| ch11 §11.1 vs Chocolate Doom | Game sound channels | 3, the spec's `snd_channels` default |
| ch13 #23-24 | Donut on a one-sided line, MAP30 spit without targets | Nothing happens |
