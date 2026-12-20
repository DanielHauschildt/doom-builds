# Ghostrun — report

Ghostrun is a Rust engine for the Freedoom game files (`freedoom1.wad`, `freedoom2.wad`), built from the spec in `~/spec/spec` with
the speedrun variant of `~/spec/VARIANT.md`: a timer, best-run files, a ghost of your best run, splits and a restart key.

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad
```

It uses no crates except `sdl2 0.37` from the vendored set. It is about 24 000 lines of Rust.

## 1. What is implemented

### Layout

The game, the drawing and the window are separate, and only `src/platform/sdl.rs` uses SDL.

| Part | Files | Spec |
|---|---|---|
| Game logic, no SDL | `src/game/` | chapters 01–08, 11 (sound logic), 12, 15, 16 and VARIANT.md |
| Drawing, no SDL; writes 320×200 color numbers | `src/draw/` | chapters 09 and 10 |
| Window, keyboard, mouse, audio | `src/platform/sdl.rs` | |
| Sound mixer (plain Rust) | `src/platform/mix.rs` | used by both the SDL audio callback and `-wavout` |
| Frame loop (NetUpdate / TryRunTics), the only part that links the others | `src/window.rs` | chapter 01 §3.5 |
| Loop without a window (`-nodraw`, `-headless`) | `src/engine.rs` | |
| Test tools (scripted input, state log, pictures) | `src/frontend.rs`, `src/shots.rs`, `src/autopilot.rs` | |

### Game logic

- **Loop:** the game loop, the ticker and the responders, in the order of chapter 01 §2.2, with the variant's restart step.
- **Commands:** ticcmd building, including the low-resolution turn when recording or with `-shorttics`.
- **Simulation:** objects and thinkers; movement, collision and sight. Original overflows are emulated: spechit, intercepts and REJECT padding.
- **Actors:** all monster actions, weapons, items, damage and death.
- **Sectors:** all line and sector specials and the movers.
- **Level start:** level setup with the Doom 1 rule that stops loading things, and the start-spot checks.
- **Cheats:** the cheat codes.
- **Saved games:** the byte layout of chapter 12.
- **Versions:** game version detection (chapter 16). freedoom1 is played as The Ultimate Doom and freedoom2 as Doom II 1.9.
- **Recordings:** `-playdemo`, `-timedemo`, `-record` (with `-maxdemo`), `-nodraw` and net demos. The demo loop on the title screen runs too.
- **DEHACKED:** the subset of chapter 15. The game file's patch is applied unless `-nodeh` is given; `-deh <file>` applies extra patches. This covers states (with the state-966 fist quirk), texts with extended strings and line joins, finale backgrounds and cheat codes.

### Drawing

- **Renderer:** BSP, walls, planes, sky, sprites, the shadow (fuzz) effect, low detail, screen sizes, view border, and the screen melt.
- **Screens and overlays:** status bar, messages and chat, automap, menus (including load and save), intermission, finale and cast call.

### Variant (VARIANT.md)

These live in `src/game/speedrun.rs`, with hooks in the ticker, the responder, the level start, the intermission and the drawers.

- **Runs:** runs and their keys, and the rules for whether a run counts.
- **Track:** one track entry per tic and the split time of each sector.
- **Best-run files:** `<settings folder>/ghosts/<key>.ghost` in DGHO format, written to a temporary file and then renamed.
- **Ghost:** chosen at every run start (`-ghost <file>` and `-noghost` are supported). It is drawn as a shadowed object in the 3D view, as an arrow of color 96 on the automap, and is skipped silently if its sprite is unknown.
- **On screen:** the timer, `BEST m:ss.hh` and splits (`+`/`-`, shown for 70 tics) at the right edge of the view, and the `NEW BEST` / `BEST …` line in the intermission.
- **Restart:** Backspace restarts the level.
- **Multiplayer:** everything of the variant is switched off in net games, deathmatch, and when more than one player is present.

### Window and sound

- **Picture:** 4:3 output scaled to the window (setting `window_scale`, default 3; `fullscreen` setting).
- **Mouse:** captured while a level is played without a menu.
- **Sound:** sound effects per chapter 11 (channels, distance and stereo separation, pitch, priority), mixed at 44.1 kHz stereo.
- **Music:** commands are accepted but not played. Only sound effects were required.
- **Options:** `-nosound` turns sound off; `-framestats` prints timing statistics at exit.

## 2. How it was tested

All scripts are in `tests/` and run headless unless stated. `-script`, `-statelog`, `-shotdir`, `-wavout`, `-maxtics` and
`-headless` are test options, described at the top of `src/frontend.rs`.

### Recordings in the game files: `tests/demos.py <doom-rs> <iwad dir>`

The script finds every `DEMOn` lump, counts the tics up to its end marker, and runs `-timedemo -nodraw`. The reported tic count must equal the marker position. All 8 pass:

| File | Lump | Map | Players | Tics |
|---|---|---|---|---|
| freedoom1 | DEMO1 | E1M6 | 1 | 7117 |
| freedoom1 | DEMO2 | E2M4 | 3 | 7089 |
| freedoom1 | DEMO3 | E3M9 | 3 | 6042 |
| freedoom1 | DEMO4 | E4M6 | 3 | 3136 |
| freedoom2 | DEMO1 | MAP03 | 1 | 2664 |
| freedoom2 | DEMO2 | MAP10 | 2 | 5444 |
| freedoom2 | DEMO3 | MAP22 | 1 | 2743 |
| freedoom2 | DEMO4 | MAP23 | 2 | 4662 |

**Sync check.** I have no reference output, so sync was judged by how the recordings end. In every recording the viewed player dies shortly before the end marker. For example, in freedoom1 DEMO1 the player dies at tic 7042 of 7117 after 86 kills, and in freedoom2 DEMO1 at tic 2602 of 2664. A recording that had drifted out of sync would hardly end like that in all eight cases.

freedoom2 DEMO2 and DEMO4 are not in the Doom II title loop. They were played with `-playdemo`/`-timedemo`.

### Variant rules: `tests/variant_test.py <doom-rs> <iwad dir> <work dir>` (63 checks, all pass)

A test-only autopilot (`seq auto` in a script) plays freedoom1 E1M1 to its exit switch, so the runs are real games. Most runs are also
made as `-record` recordings. The checks cover:

- **Best-run files:**
  - the first counted run writes the file;
  - header and size rule; N = time; flags bytes 0/1; entry 0 = start position after tic 1; split values;
  - a slower run keeps the file;
  - a faster run replaces it;
  - an equal time keeps the old file;
  - bad or short files give no ghost and are replaced.
- **On screen:**
  - `NEW BEST` / `BEST time` in the intermission;
  - timer text during the run;
  - BEST line;
  - the ghost is shown only while it has entries;
  - splits shown with the right sign and for at most 70 tics.
- **Runs that don't count:**
  - `-nomonsters`, `-respawn`, `-turbo`, `-skill 0`, `-file`, `-deh`, `-solo-net` (no texts at all), `iddqd`, `idbehold`.
- **Runs that still count:** `idmypos`, `idmus`, `iddt`, `-fast`.
- **Recordings:**
  - `-record` counts, and its playback reaches the same time;
  - playback shows nothing of the variant and writes nothing;
  - playback with `-ghost` shows texts and the ghost but still writes nothing.
- **`-noghost` and `-ghost`:**
  - `-noghost` still writes the file;
  - `-ghost` for another map or skill gives no ghost.
- **Restart (Backspace):**
  - the clock restarts and the new run counts;
  - it is ignored while recording and while paused.
- **Death:** the reload starts the clock again and the ghost returns.
- **Doom 1 map 8:** goes straight to the finale and still writes its file.
- **Saved games:**
  - a run with a save in it counts;
  - a loaded run doesn't count and starts at the saved clock.

### Pictures

Pictures were written as PNGs with `-shotdir`/`-shotat`/`-shotevery` (the window has the same options). I looked at them, using `tools/montage.py` and `tools/zoom.py`. They covered:

- the title, credit and demo loop of both games;
- levels in all demos (sky, light, the red, yellow and green screen tints);
- the ghost as a shadow ahead of the player;
- the timer, BEST and split texts (zoomed in to check the font and placement);
- the automap with player and ghost arrows;
- every menu, low detail, all screen sizes, pause and the quit question;
- the intermission with `NEW BEST` and with `BEST 0:15.57`;
- every Doom 1 episode ending, including the E3 bunny scroll to "to be continued";
- the Doom II text screen and cast call;
- a DEHACKED test patch, where the changed sprite, the new cheat code and the extended text all showed.

The only "wrong" picture turned out to be correct. A second marine in freedoom1 DEMO3 is player 0 of that 3-player co-op recording; the camera follows player 2.

### Window: `tests/window_test.py <doom-rs> <iwad dir> <work dir>` (12 checks, all pass)

This runs the real SDL window with the offscreen video driver and the dummy audio driver. Scripted keys are pushed into SDL's own event queue, so key mapping and polling are tested too. The script:

1. opens the menu on the title screen and starts a new game from it;
2. walks with the arrow key;
3. opens and closes the automap;
4. saves through the save menu and types a name;
5. restarts with Backspace;
6. loads through the load menu;
7. quits with F10 and `y`.

It checks the game state of every tic, and that there were no late tics and no frame gap over 100 ms. A 400-tic run gave `late_tics 0`, with a largest frame gap of 30–52 ms. `-timedemo` in the window ran 6042 tics in 247 realtics. Mouse input goes through the same responder; scripted mouse events are injected directly.

### Sound

`-wavout <file>` mixes the sound commands of every tic, with the same mixer as the window, into a WAV file. The checks:

- **Pistol shots:** each shot appears at the expected tic, centered, and fades out.
- **freedoom1 DEMO1, 1500 tics:** sound in 1450 tics; 276 tics clearly left and 427 clearly right, so stereo separation works; no clipping.
- **Mixer:** unit tests of the mixer and of the SDL key mapping.

## 3. Ambiguities and decisions

### Variant

| Section | Question | Decision |
|---|---|---|
| §1 counts | "`-turbo` was off": what about `-turbo 100`? | Any `-turbo` on the command line spoils the run, whatever its value. |
| §1 counts | Do `idbehold` (just the prompt) and the cheats `idclev`/`idchoppers` "take effect"? | `idbehold` counts as a cheat as soon as its prompt appears. `idclev` counts only when the level exists. The exceptions are only `iddt`, `idmus` and `idmypos`. |
| §1 counts | `-skill 0` gives the internal skill −1 | Such a run never counts and gets no ghost; key and files exist only for skills 0–4 (`-skill 1` to `5`). |
| §1.2 / §6 | A file written to a missing folder | The `ghosts` folder is created when the first file is written. Write errors are silent. |
| §2 | Restart while the menu is open | Like any other key, the menu takes Backspace first. Restart works in a level when not paused. |
| §4 | "shown until the level clock has gone up by 70 more" | Shown while `leveltime < split_time + 70`. A new split replaces it at once. |
| §5 | Texts on a level picture during a melt | They are part of the new picture, so they melt in with it. |
| §5.1 | "every picture of its statistics phase" | Drawn from the first statistics picture until the intermission moves to the next-level phase. |
| §3.1 | The ghost in F12 views | Drawn in every 3D view, as stated. Because of §7 it can only appear in single-player playback with `-ghost`. |

### Base game (chapters 01–16)

| Section | Question | Decision |
|---|---|---|
| 07 (radius damage) | The blast range | Exactly the damage amount in units, without adding MAXRADIUS, as the spec says. |
| 08 / 13 rule 26 | The crush value left in a stair step (the original leaves stale memory there) | 10, as chapter 13 rule 26 gives. |
| 16 | Versions 1.2 and Chex Quest | Detection is implemented. Patching for them is refused with a fatal error; Freedoom never needs it. |
| 05 §14.1 | The 14th touched line | It sets nofit = false, as in the spec ("forgotten" crushing). |
| 06 | No players in the game | Looking for a target returns "not found" instead of looping forever. |
| 06 | Lines touched past the 8th | Read from the stored list; a negative count stops the loop. |
| 06/07 | Division by zero (mass 0, cube reaction time, homing speed) | Skipped (strength 0) instead of crashing. |
| 06 | Arch-vile fire without an owner | Does nothing (the original uses a stand-in at 0,0,0). |
| 06 | Brain targets | Kept without the original limit of 32. |
| 07 | Weapon without an ammo kind | No ammo used; the chaingun doesn't fire. A bad ammo number given to `give_ammo` is fatal. |
| 08 | A two-sided line without a back side | Skipped by "lower and change", the stairs and "raise by shortest texture". A donut with no lines ends the rule. |
| 08 | A direct door whose mover is gone or of another kind | The use does nothing. |
| 08 | "Raise by 24 and change" with no triggering line | The flat and special are not copied. |
| 09 | Reads outside a column's data | They read 0. |
| 09 | Empty or off-view plane spans | Skipped. |
| 09 | More than 20480 openings, 32 solid segments or 128 visplanes | Fatal. The 256-segment and 128-sprite limits silently drop the extra ones. |
| 09 | Low detail and the border | The right-hand border restore repeats the original's halved-width mistake. |
| 10 §0.5 | Message and chat border rows | Restored in every level picture. |
| 10 | Face background `STFB n` | Uses the console player at display start. |
| 10 | Help pages | Chosen by edition. From Ultimate on, F1 goes to the second page. |
| 10 | Closing the window | Counts as "yes" if the quit question is open; otherwise it opens the question. |
| 10 | Quit after "y" | The program ends 1.5 s later. The game keeps running during that time rather than freezing. |
| 15 §4 | Same wording in texts | A patched text replaces every entry with the same original wording. `empty slot` and the CD-ROM text never change. |
| 15 §4 | Quicksave and quickload questions | A value with more than one `%s` or any other `%` is rejected. |
| 15 §3 | `Frame` without digits | Counts as missing, so its lines have no effect. |
| 01 §3.6 | `-timedemo` | Runs in the window, with exactly one command and one tic per frame, drawing each frame. With `-nodraw` it runs headless. |

## 4. How to race a ghost

1. Build with `cargo build --release` and start a game:
   `target/release/doom-rs -iwad freedoom1.wad -warp 1 1 -skill 3` (or use the menu).
2. Play the level to its exit. The timer at the top right of the view shows the level clock as `m:ss.hh`.
3. If the run counted, the intermission says **NEW BEST**. The run is saved as
   `~/.config/ghostrun/ghosts/freedoom1-e1m1-3.ghost`; the folder is next to the settings file, or `$XDG_CONFIG_HOME/ghostrun/`, or next to the file given with `-config`.
4. Play the same level on the same skill again. The **ghost**, a shadowy marine, runs your best route. Under the timer you see `BEST m:ss.hh`. Each time you enter a room (sector) that your best run also reached, a split shows for two seconds:
   - `+0:01.20` means you are 1.2 s behind;
   - `-0:00.50` means you are ahead.
5. Press **Backspace** at any time to restart the level with a clean start. This is also the quickest way to retry after a bad start.
6. Beat the time and the file is replaced; the intermission says NEW BEST again. Otherwise it shows `BEST m:ss.hh`.

Notes:

- **Runs that don't count:**
  - cheats (except `iddt`, `idmus`, `idmypos`);
  - `-nomonsters`, `-respawn`, `-turbo`;
  - added files (`-file`, `-deh`);
  - a run started from a saved game;
  - multiplayer.
- **Allowed:** `-fast`.
- **Racing a friend:** `-ghost <file>` races someone else's `.ghost` file for the same map and skill. That file is never overwritten. `-noghost` hides the ghost.
- **Recordings:** `-record name` records your run as a normal recording. It plays back exactly as specified, without variant texts. Adding `-ghost <file>` to `-playdemo` shows the race in the playback.
- **Default controls:**
  - arrows to move and turn;
  - Ctrl to fire, Space to use, Shift to run, Alt to strafe;
  - Tab for the automap;
  - Esc for the menu, F2/F3 to save/load;
  - mouse to turn and fire.
