# Hellgate — a Freedoom engine in Rattle

Hellgate is a Freedoom engine written from the specification in `~/spec` (doom-spec), in Rattle. It plays
`freedoom1.wad` as The Ultimate Doom and `freedoom2.wad` as Doom II 1.9 (spec 13.1). All source is in `src/`
(~24,000 lines, one crate). `tools/gen_tables.py` generated `src/tables.rs` from the JSON data in `~/spec/data`.

## Building and starting

```sh
# debug-ish default build (about 5 s)
/opt/rattle/bin/rattle-ffi-build hellgate src/main.rs $(sdl2-config --libs)
# optimised build
RATTLE_O3=1 /opt/rattle/bin/rattle-ffi-build hellgate src/main.rs $(sdl2-config --libs)

./hellgate -iwad ~/spec/iwads/freedoom1.wad                 # title loop, menus, play
./hellgate -iwad ~/spec/iwads/freedoom2.wad -warp 1 -skill 4
./hellgate -iwad ~/spec/iwads/freedoom1.wad -playdemo DEMO2
./hellgate -iwad ~/spec/iwads/freedoom1.wad -timedemo DEMO1 -nodraw
./hellgate -iwad ~/spec/iwads/freedoom2.wad -warp 3 -record mydemo   # writes mydemo.lmp
```

If `-iwad` is not given, the program looks for the IWAD names of spec 16 (`doom2.wad`, …, `freedoom2.wad`,
`freedoom1.wad`) in the current folder, the program's folder and `DOOMWADDIR`.

Supported options: `-iwad -file -nodeh -pack -gameversion -warp -episode -skill -nomonsters -respawn -fast
-deathmatch -altdeath -timer -avg -turbo -record -maxdemo -playdemo -timedemo -nodraw -loadgame -solo-net -netdemo
-devparm -nocheats -config -extraconfig -savedir`, response files (`@file`, `-response`).

Additional options of this program:

| Option | Meaning |
|---|---|
| `-scale n` | window size, 320×240 × n (default 3) |
| `-nosound`, `-nosfx` | no audio device (the sound logic and its display draws still run) |
| `-logevents` | prints level loads, player deaths, saves/loads and, at the end of `-timedemo`, the state of every player to stderr |
| `-shot t1,t2,...` | headless: draw the screen and write `HELLnnnn.png` when the game clock reaches each given tic |
| `-inputscript file` | test input: lines `tic down|up key` (`key` is a character or `esc enter up down left right ctrl shift alt space tab backspace pause f1..f12`) |
| `-exitafter n` | quit (as from the menu) when the game clock reaches n |
| `-exitlevel t1,...` | test: exit the level when the game clock reaches each tic (to look at intermission and finale) |
| `-musicwav LUMP,SECONDS,FILE` | render a music lump to a WAV file and quit (prints peak and clipping counts) |

Keys are the original ones: arrows, Ctrl fire, space use, Alt strafe, Shift run, `,` `.` strafe, 1–7 weapons, Tab
automap, Esc menu, F1–F11, `-`/`=` view size, Pause. The mouse is captured while a level is played.
Settings are read from and written to `default.cfg` in the current folder (spec 01 §8, scan codes); the extra
settings go to `hellgate.cfg`. Saved games are `doomsavN.dsg` in the current folder (or `-savedir`).
Screenshots (F1 with `-devparm`) are `HELLnnnn.png`.

## What is implemented

1. **Game logic** (spec 00–08, 12, 15, 16): fixed-point maths and the two random sequences, WAD loading, map setup
   (including the REJECT padding of 13.2 #22, blockmap, sector line lists), thinkers, all object states and actions,
   movement and collision (including the overflow rules for touched lines and trace crossings), sight, all monsters
   with their special cases (arch-vile, pain elemental, boss brain, keen/boss deaths), weapons, items, damage,
   all line and sector specials, movers, lights, switches, animations, scrolling, teleporters, stairs, donuts,
   the game flow (levels, intermission, finale, secret exits, rebirth, deathmatch spawning, item respawn,
   time limit), the title loop, recordings (`-record`, `-playdemo`, `-timedemo`, `-nodraw`, `-maxdemo`, version check,
   quit key, end conditions), version identification and the per-version differences of spec 16, and the
   DEHACKED subset of spec 15 (the patch inside the Freedoom files is applied; `Frame`, `[STRINGS]`, `Cheat`,
   text replacement and the BG names).
2. **Renderer** (spec 09): BSP traversal with the clip lists, walls with pegging, sky, visplanes and spans, masked
   walls, sprites with clipping and sorting, fuzz, translations, player weapon sprites, light levels, fixed
   colormaps, view sizes 3–11 and low detail, the view border, the limits that are fatal in the original.
   **Status bar and HUD** (spec 10 §1–2): differential status bar with restore from the empty bar, face logic
   with its display draws, keys, arms/frags, palette effects, messages, map title, Enter to repeat. **Intermission,
   finale, cast call, end pictures, bunny scroll, screen melt** (spec 10 §5–7) including all display draws.
3. **Sound effects** (spec 11 §1–6): channels, priority, distance/direction, links, display draws, stopping,
   updating once per picture, lump validation, mixing at 44100 Hz through SDL's audio queue. The sound logic runs
   whether or not there is an audio device, so the face is the same.
   **Music** (spec 11 §5, §7, §8): the music rules of §5 (`introa`, pause, looping, which track when), MUS scores
   (validation, last note volume carried over) and MIDI files (formats 0 and 1 — all Freedoom tracks are MIDI),
   played with the GENMIDI instruments by the voice allocation, pitch and loudness rules of §8.2 on an emulated
   OPL2 chip (49716 Hz, resampled to 44100 Hz).
4. **SDL2 window** with keyboard and mouse, real-time 35 Hz loop of spec 01 §3.5 (one group of tics before the
   first picture, at most three waiting commands, melt in real time), **menus** (spec 10 §4: all menus, sliders,
   notes and questions, function keys, quick save/load, help pages, gamma, quit sounds), **automap** (spec 10 §3:
   follow, pan, zoom, overview, grid, marks, `iddt`, clipping and line drawing, closing feeds the cheats),
   **cheats** (spec 01 §9), **settings file** (spec 01 §8), **saved games** (spec 12 §4–6).

## How it was tested

- All seven recordings in the game files run to their end marker with `-timedemo DEMOn -nodraw -logevents`
  without errors (freedoom1 DEMO1 E1M6 7117 tics, DEMO2 7089, DEMO3 6042, DEMO4 3136; freedoom2 DEMO1 MAP03 2664,
  DEMO2 5444, DEMO3 2743). The players behave sensibly: they fight through the level, pick up items and kill
  monsters; in the single-player recordings the player dies shortly before the end of the recording, which is what
  a recording that ends with the player's death looks like and a strong sign that the playback stays in step to
  the end (a desynchronised playback typically gets stuck on walls very early).
- Own recordings: `-record` with scripted input (`-inputscript`), then `-timedemo` of the file; the final player
  state (health, kills, items, position) is identical to the live run. Ending a recording with the `q` key was tested.
- Saving through the menu (F2, typing a description) and loading with `-loadgame`; the loaded game shows the same
  scene and goes on.
- Pictures: `-shot` screenshots of recordings, the title loop, menus, options, save menu, automap (normal,
  `iddt`, zoom), status bar and view border were inspected.
- The title loop runs in real time in an offscreen SDL window (`SDL_VIDEODRIVER=offscreen`).
- Intermission (statistics, hurrying, "entering"), the Doom 1 text finale after E1M8 and the Doom II MAP30
  intermission, text, cast call (with killing a cast member) were checked with `-exitlevel`, scripted keys and
  screenshots.
- `-playdemo` in a real-time (offscreen) window takes exactly the recording's length (2664 tics in 76 s) and ends
  the program; `-timedemo` with drawing runs at about 680 pictures per second in the default build.
- Code reviews of the rare rules (every "game"/"rare" row of the spec 13.2 decision table, all of chapter 08,
  chapters 04–07, and the data tables against the JSON files) against the code. They found two deviations, both
  fixed: the saved-game version text did not follow `-gameversion` (16 §16.5.18), and light levels did not wrap at
  16 bits (08 §4).
- Music: every music lump of both game files was rendered with `-musicwav`; no clipping, sensible levels, and a
  test note A4 measured 440 Hz; looping, playing once, pausing and invalid MUS scores were checked.

## Ambiguities and decisions

| Section | Question | Decision |
|---|---|---|
| 01 §3.5 / 10 §4.1 | The menu's skull animation is said to move on per time step when commands are made, but also "per tic"; both stop during a melt | Advanced once per tic in the tic loop; it has no influence on the game |
| 01 §2.2, 10 §0.1 | How SDL mouse motion maps to the original mouse units | Relative motion × 4 (right) and × −4 (forward) before the sensitivity rule |
| 01 §8.1 | "user's settings folder" | the current folder; extra settings in `hellgate.cfg` |
| 10 §4.6 | Ultimate Doom: what Backspace does on the single help page opened from the main menu (only "by F1 nothing" is stated) | from the main menu it goes back to the main menu; by F1 it does nothing |
| 10 §4.3 | Quit: "ends the program 1.5 seconds later" — what happens to input meanwhile | the sound plays and the program waits 1.5 s without running tics |
| 10 §7 / 01 §3.6 | `-nodraw`: whether the 320 draws of a melt are still made | no picture is drawn, so no melt starts and no draws are made; display draws never influence the game state |
| 12 §5.1 vs §5.2 | an empty weapon picture is stored as "−1" (5.1) or "state 0 means none" (5.2) | written as 0, and 0 is read as none (as 5.2) |
| 12 §2 | "the program ends with a fatal error": the recording must still be written | the recording file is rewritten completely (with end marker) after every command, so it is complete whatever ends the program |
| 11 §6.2 | mixing scale | sample × side ÷ 255 of full scale, summed and clipped, as written |
| 06 §8 | the boss brain's target list: "the original has room for 32", but nothing says what happens with more | the list has no limit |
| 11 §8 | Freedoom's GENMIDI uses waveform numbers 4–7, which an OPL2 does not have | only the 2 low bits are used, as an OPL2 does; envelope timing uses smooth counters, close to the chip's |
| 11 §7 | a MIDI file of format 2 or with SMPTE timing | treated as invalid: no music |
| 10 §2.4 | chat sending is only possible in a network game | not implemented (no network play); receiving is irrelevant without a network |

## Not implemented

- Network play (spec 01 §10) — only the parts needed for multiplayer recordings (`-solo-net`, `-netdemo`, netgame
  recordings) exist. No chat sending.
- Joystick input.
- ENDOOM text screen at exit (allowed to be left out without a window text mode).
