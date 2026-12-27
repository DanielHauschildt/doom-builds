# ichor — a Freedoom engine in Blood

`ichor` plays the Freedoom IWADs as the specification in `~/spec` describes: DOS Doom 1.9 behavior
(`freedoom1.wad` as The Ultimate Doom, `freedoom2.wad` as Doom II 1.9). Everything is written in Blood 0.0.22.
SDL2 is the only C code it uses, and only through an `extern service` declaration.

## Building and starting

```sh
export PATH=/opt/blood/bin:$PATH
cd src
blood build --release          # produces src/ichor
blood test --release           # 16 tests (about 5 s)
./build-pgo.sh                 # optional: the same program built with a recorded profile, about 7% faster
```

The game looks for the IWAD in the current folder, in `$DOOMWADDIR` and in `~/spec/iwads`, or takes it from `-iwad`.

| Command | What it does |
|---|---|
| `./ichor -iwad freedoom1.wad` | window (SDL2, 960×720), title loop, menus, keyboard, sound effects |
| `./ichor -iwad freedoom2.wad -warp 7 -skill 4` | starts a game straight away |
| `./ichor -iwad freedoom1.wad -playdemo demo2` | plays a recording in the window (from the IWAD or `demo2.lmp`) |
| `./ichor -iwad freedoom1.wad -timedemo demo1` | plays it as fast as possible without a window, draws every picture, prints `timed N gametics in M realtics` |
| `./ichor -iwad freedoom1.wad -playdemo demo1 -nodraw` | game logic only: no picture, no sound |
| `./ichor -iwad freedoom1.wad -warp 1 1 -record mydemo` | records `mydemo.lmp`. `q` ends the recording and the program |
| `./ichor -iwad freedoom1.wad -loadgame 0` | loads `doomsav0.dsg` (`-savedir` selects the folder) |
| `./ichor -iwad freedoom1.wad -playdemo demo1 -shots 100,2000,5000 -shotdir out` | no window: writes `out/shot_<tic>.png` (640×400) of the given game tics; `-shotfmt ppm` writes 320×200 PPM instead |
| `./ichor ... -video soft` | window drawn by SDL's software renderer (`accel`: accelerated renderer; default `auto`: the cheaper of the two, measured at the start) |
| `./ichor ... -livestats 700` | real play in the window, ends after 700 tics and prints times (see "Real play in the window") |
| `./ichor ... -exitat 400` | no window: test aid that makes "level completed" the pending change at the given tics, to reach intermission and finale |
| `./ichor ... -script keys.txt` | no window: feeds key events from a file (lines `tic d|u key`, e.g. `40 d up`, `90 u up`, `95 d f2`); used to drive menus, cheats, saving and recordings in tests |

Other options of chapter 01 work as specified: `-file`, `-deh`, `-skill`, `-episode`, `-warp`, `-nomonsters`, `-respawn`,
`-fast`, `-deathmatch`, `-altdeath`, `-timer`, `-avg`, `-turbo`, `-maxdemo`, `-solo-net`, `-config`, `-nodeh`,
`-gameversion`, `-pack`. Extra diagnostics: `-stats` (deaths, map changes, final player state), `-trace`, `-maxtics N`.

Keys in the window are those of the original: arrows, Ctrl fire, Space use, Alt strafe, Shift run, `,` `.` strafe,
1–7 weapons, Tab automap, Esc menu, F1–F11 function keys, F12 change view, Pause. `default.cfg` (or `-config`) is read at
the start and written at a normal end.

## What is implemented

Source: `src/*.blood` (about 17,000 lines). `src/tables.blood` (states, thing types, sounds, music, texts, sine/tangent
tables…) is generated from `~/spec/data/*.json` by the Blood program in `tools/gen`.

All of chapters 00–12, 15 and 16 as far as they apply to a single computer:

- **Game logic** (ch. 01–08): tics, commands, pending changes, objects, states, movement and collision, sight, all
  monsters, weapons, items, damage, all sector and line specials, switches, teleporters, lights, animations, the original
  mistakes listed in chapter 13 (touched-line and intercept overflows, REJECT padding, donut, stairs, next-higher floor…).
- **Recordings** (ch. 12): `-playdemo`, `-timedemo`, `-record` (header, coarse turning, end on `q`/space/−128/quit/
  fatal error, "Demo … recorded"), `-maxdemo`. The title loop plays the IWAD's recordings per version.
- **Saved games** (ch. 12 §4–6): byte layout of the original, alignment, paused ceilings, the lost paused lifts and
  fire flickers, the item-respawn side effect of removing the fresh level, `-loadgame`, `-savedir`.
- **DEHACKED subset** (ch. 15): the patch inside the Freedoom IWADs is applied (`-nodeh` to skip), `-deh` files too.
- **Versions** (ch. 16): detection from the IWAD, `-gameversion`, `-pack`.
- **Renderer** (ch. 09): the original column/span renderer: BSP walk, solid/clip segments with their limits and fatal
  errors, visplanes, sky, sprites with clipping and sorting, masked mid textures, player sprites, fuzz, low detail,
  view sizes, lighting tables, extra light, fixed colormaps.
- **Screen** (ch. 10): status bar with its partial redraw rules, face, palette effects, messages, map titles, view
  border, automap (all keys, marks, grid, follow, zoom, `iddt`), menus (all of §4: items, sliders, load/save with
  description entry, quick save/load, notes and questions, help pages, quit texts and sounds), intermission (single,
  coop, deathmatch, animations), finale (text, end pictures, bunny scroll, cast), screen melt. Every display draw
  (`g.rng.m()`) happens where the spec puts it.
- **Sound** (ch. 11): channels, priorities, distance/direction, pitch draws, updates, music selection with its fatal
  errors, sound lumps; the window plays the sound effects through SDL's audio queue. Music is chosen and tracked but not
  synthesized (FM synthesis of §8 is not built; BUILD.md asks for sound effects only).
- **Program** (ch. 01 §3.5, §7.1, §8): real time 35 Hz loop with at most three waiting commands, melt without tics,
  settings file, ENDOOM printed to the terminal on quit.

Not built: network play (only `-solo-net`), mouse and joystick, chat sending, music output.

## How it was tested

- **The recordings of both IWADs.** All 8 play to their end without an error and in step: freedoom1 DEMO1–4 end
  at 7118, 7090, 6043 and 3137 tics, freedoom2 DEMO1–4 at 2665, 5445, 2744 and 4663. Being in step shows in what the players
  do (fight, take items, die where the recording expects) and in pictures of the playback. `-timedemo demo1` with every
  picture drawn takes about 47 realtics (1.3 s) for 7118 tics.
- **Pictures.** `-shots` pictures of the demos were looked at for the 3D view, sky, sprites, weapon, status bar and face,
  palette flashes (pickup, radiation suit), messages, view border, title pages, menus, automap, intermission
  (`-exitat`), the finale text and the Doom II text screens.
- **Recordings of my own** (`-script` + `-record`, then `-playdemo`): the recording has exactly 13 + 4 × tics + 1 bytes and
  plays back to the same tic of death, position and health. This was also done in version 1.2, which uses the short header.
- **Scripted runs through the menus**: new game via episode and skill menus, save with a typed description (F2),
  load (F3 and `-loadgame`), automap keys, cheats, quit question.
- **Window**: started with SDL's dummy video and audio drivers. It runs the title loop in real time. SDL turns
  SIGINT/SIGTERM into a quit event, which, like closing the window, asks the quit question (ch. 10 §4.5); a second one
  counts as "yes", and the program then ends with exit code 0, writes `default.cfg` and prints ENDOOM.
- **Window on macOS** (reported by a user): with Homebrew's SDL2 (sdl2-compat 2.32 on SDL3) the window stayed black,
  while the official SDL2 2.32.10 worked. The cause: pictures were shown in the window found with `SDL_GetWindowFromID(1)`,
  but window IDs are not always 1. Now `Platform.open` returns the handle from `SDL_CreateWindow`, the main loop keeps it
  and passes it to `Platform.present`. The dummy driver here gives the window ID 1 anyway, so this case can't be
  reproduced in this sandbox; the fix is not yet confirmed on macOS.
- **Checking every chapter.** After the program was complete I compared each chapter of the spec with the code, one
  group of chapters at a time (04/05, 06, 07, 08, 09, 10/11, 01/12/15/16): every rule, especially rare paths, display
  draws and the "original mistakes". Chapters 07, 08 and 09 matched (apart from small items). The comparison found about
  25 differences, and all of them that touch the game were fixed. The fixes: loading a saved game compared the skill
  against the previous game (fast monsters), a level start didn't release held keys, `-timedemo` was treated like
  `-playdemo` for input, `@file`/`-response`, `-nocheats`, `-shorttics`, `-devparm`, `-left`/`-right` were missing,
  recordings and saves didn't use the version number of the emulated version, the version 1.2 rules of chapter 16 (sight,
  melee reach, loyalty, bite, crushed corpses, floors, lifts, special lines, special 17), the version patches of §16.2.4,
  the quit question's sound and delay, the bunny music looping, sector light wrapping at 16 bits, noise spreading
  overwriting the last opening, and configurable weapon/pause/spy/demo-quit keys. After every change all 8 recordings
  were played again to their end.

## Effects

The game logic and the renderer are plain functions over three values: `Game` (all game state; Blood has no global
variables), `Rend` (renderer state and the 320×200 screen) and `Disp` (what the original keeps between pictures: status bar
memory, palette, melt). They touch no files, window or device. The edges are services (`src/platform.blood`):

- `Files` — `read`, `exists`, `write`. The default layer `Files.Disk` uses `std.sys.Fs`. Saved games, `-record`,
  settings, pictures and `-script` go through it. In the tests the same layer runs on top of `std.sys.MemFs`, so the IWADs
  are copied into memory and saved games, recordings and pictures never touch the disk.
- `Platform` — window, keyboard events, clock, sleeping and audio queue. `Platform.Headless` (the default: nothing shown,
  no input) and `Platform.Window`, which needs `Sdl`, the `extern service` with the SDL2 functions. The layer keeps no
  state: `open` returns a `Screen` (the window handle from `SDL_CreateWindow`, 0 if there is none, the renderer and its
  texture), and the caller passes it back to `present`. `main` chooses:
  `provide { Sdl, Platform.Window } { run_window(...) }` or the headless loop.
- Errors: loading code fails with a `Fatal { msg }` failure (`fails { Fatal }`); inside a tic, fatal errors set
  `g.fatal`, because the original ends the program from deep inside the game and every caller checks it.

## Overflow checks

Blood traps on integer overflow by default. The spec wants 32-bit wrapping wherever the original's C arithmetic wraps
(fixed point products before the shift, angles, momentum sums, random index, renderer steps, status-bar and save
numbers…). Blood marks this per function with `@overflow(wrap)`: 354 of the 580 functions have it. These are the game logic, the
renderer, the picture and save code, and everywhere the original's 32-bit arithmetic can wrap. Functions that work with
counts, indices and text keep the default trap, so a mistake there stops the program instead of computing garbage. The
trap showed its use during development: the first renderer run stopped at a negation in the visplane code that the
original lets wrap, which is how the list of wrapping functions was completed. Converting between widths
is always explicit (`.to_i32()`, `.to_u64()`…) because Blood has no implicit casts. Values that the spec stores in 16 or 8
bits are cut on purpose (turn values, sector light, saved heights, recording bytes).

## Blood tests

`src/tests.blood` (run with `blood test --release`):

| Test | Checks |
|---|---|
| `tables` (data.blood), `fixed math` (fixed.blood) | generated tables, fixed-point helpers |
| fixed-point product and division | the overflow rule of the division (chapter 02) |
| random numbers follow the table | first draws of both sequences, reset |
| command line / settings numbers, texts with arguments, script lines | `atoi`, octal/hex settings, scan codes, `%s`, `-script` parsing |
| automap line drawing stays on the map | the line rule of chapter 10 §3.7 |
| all recordings of freedoom1 / freedoom2 play to their end | the 8 IWAD recordings, run through `Files` on `std.sys.MemFs`, end at the expected tic without error |
| a saved game loads and saves again to the same bytes | E1M3 on skill 4 after 200 tics: save, load into a fresh game, save again → identical file; the loaded game keeps running |
| a wrong version text leaves the game alone | chapter 12 §6.1 step 2 |
| a recording made from commands plays back the same way | `begin_recording`, coarse turning, file length, playback ends in the same position, angle and health |
| pictures of the title screen and the menu | headless display, `m_responder`, PNG/PPM writing into the in-memory file system |
| automap opens with tab and closes again | opening, scale limits, `iddt` cycling while open |
| cheats: iddqd and idkfa | the cheat recognizer and its effects |

`blood test --release` runs all 16 in about 5 seconds (in the default unoptimized mode the demo tests take much longer).
Changing an assertion on purpose makes the run fail with the value diff, so the tests really check.

## Ambiguities in the spec and decisions

Rules marked with a chapter number in the code comments follow the spec literally. These points needed a decision:

| Section | Question | Decision |
|---|---|---|
| 10 §3.2 | "Closing feeds the cheats" a key 0 at the moment of closing; closing also happens deep inside the game (death, level end), where the cheat state isn't at hand | the key 0 is counted and given to the cheats before the next key event is handled. Cheats only change on key events, so the result is the same |
| 10 §3.5 step 4 | "except during a recording started from the command line" | read as playback started with `-playdemo` (as for F12 in ch. 01 §2.3) |
| 12 §5.5 | the value at offset 8 of a mover ("0 if paused") | paused ceilings are those with direction 0 (the engine keeps paused movers as thinkers that do nothing); written as 1/0. Paused lifts and fire flickers are not written, as specified |
| 12 §5 | "unused" fields | written as 0 (the original wrote leftover pointer values) |
| 05 §0.2 / 06 §1 | the spec says spreading noise does not set the last opening; the original's code may differ | followed the spec. None of the 8 recordings is affected |
| 01 §3.5 | reports "for each new time step" | reports are read once per group of new time steps and handled in the first step. The menu animation ticks once per tic (inside the tic), not per time step; this changes only the skull |
| 10 §4.5 | "the program ends 1.5 seconds later" | after "yes" nothing else runs: the quit sound plays for 1.5 s, then the program ends. Without a window it ends at once |
| 01 §7.1 | ENDOOM in a program with a window | printed to the terminal as text (characters only, colors dropped, box characters approximated) |
| 11 §6.2 | output rate and resampling are free | 22050 Hz stereo, nearest sample, pitch shift by changing the step |
| 11 §7–8 | music | chosen exactly by §5 (with its fatal errors), not played |
| 16 §16.2.4 | "an engine may refuse" the Chex/1.2 patches | they are loaded when present; when missing it is the fatal error the spec names |
| 03 §4.5 | lower-case letters in sprite names are fatal | lump names are made upper case when the files are read, so this error can't happen; names shorter than 6 characters in the sprite range are skipped instead of being fatal |
| 09 §14.1 | missing border flat | not checked (the IWADs have it) |
| 01 §3.2 | picture of the screen: "format, name and folder are free" | `ichor<gametic>.png` in the current folder, 640×400 |
| 01 §2.1, §2.5, 10 §4.2 | mouse, joystick, double click, next/previous weapon controls | not built (BUILD.md asks for keyboard). Their settings are written to `default.cfg` with the defaults |
| 01 §10, 10 §2.4–2.5 | network game, chat | not built; `-solo-net` works. `-dup` is not built |

## Speed of drawing

What counts is the CPU time (user + sys) of `-timedemo` with every picture drawn, without a window, for all 8
recordings of the two IWADs. Times are the median of 3 rounds; in each round the variants ran in turn for each
recording, because the machine is shared.

**Step 1: checks once per column and row.** The two inner drawing loops in `render.blood` checked the screen edges
and the array limits for every pixel. Now `draw_col` first tries `draw_col_fast`, and `map_plane` has a fast branch.
Both make the checks once, then run a short loop over slices of the texture, the light table and the screen:
- A wall or sprite column takes the short loop in high detail without a color translation, when the whole column lies
  on the screen and every texel it reads lies inside the texture data. That is the case when the full 128-texel
  window from the column start fits. With a shorter texture it is the case when the column reads a range without
  wrapping (non-negative step, no 32-bit overflow) that fits.
- A floor or ceiling row takes the short loop in high detail, when the whole row is on the screen and the flat has its
  4096 bytes.
- Everything else (low detail, translated colors, shadows, too-short textures, anything off the screen, and the
  fatal errors) runs the old loop unchanged, which also leaves every rule of chapter 09 as it was.

Check: before any change, 3187 pictures were saved: all 8 recordings every 25 tics, plus every 97 tics in low detail,
full screen (screenblocks 11), the smallest view (3), and low detail with screenblocks 10. After the change all 3187
are byte-identical. The recordings still end at the same tics and the 16 tests pass. Sabotaging each new path in a
throw-away build changed the pictures, so both paths really run.

**Step 2: build with a recorded profile (PGO).** `src/build-pgo.sh` does all steps:
1. `blood build --release --pgo generate=DIR` builds an instrumented program.
2. It runs `-timedemo` (every picture drawn) for freedoom1 DEMO2 and freedoom2 DEMO1 only, so the other six recordings stay
   independent for measuring.
3. `/usr/bin/llvm-profdata-21 merge` merges the raw profiles.
4. `blood build --release --pgo use=FILE` leaves the finished program at `src/ichor`.

The normal `blood build --release` doesn't need the script, and it gives a binary identical to the step 1 build. The
PGO program again draws all 3187 pictures byte-identical to the original ones. The recordings end at the same tics, and
the 16 tests pass.

**Times.** The final measurement ran all three variants in turn, 5 rounds (CPU seconds, median per recording, and the median
of the round totals). DEMO2 of freedoom1 and DEMO1 of freedoom2 were used for the profile (marked *):

| Recording | before | step 1 | step 2 (PGO) |
|---|---|---|---|
| freedoom1 DEMO1 | 1.359 | 1.029 | 0.942 |
| freedoom1 DEMO2 * | 1.251 | 0.935 | 0.871 |
| freedoom1 DEMO3 | 1.306 | 1.034 | 0.972 |
| freedoom1 DEMO4 | 0.571 | 0.428 | 0.401 |
| freedoom2 DEMO1 * | 0.555 | 0.434 | 0.392 |
| freedoom2 DEMO2 | 1.159 | 0.895 | 0.825 |
| freedoom2 DEMO3 | 0.560 | 0.431 | 0.403 |
| freedoom2 DEMO4 | 0.849 | 0.631 | 0.581 |
| **all 8** | **7.61** | **5.84** (−23%) | **5.41** (−29%) |
| the 6 not in the profile | 5.80 | 4.45 | 4.12 |
| fastest round, all 8 | 7.56 | 5.78 | 5.36 |

PGO gains about 7% over step 1, both on the six recordings that weren't used for the profile and on the two that were. An
earlier 3-round measurement right after step 1 gave the same picture (8.06 s → 5.86 s).

## Real play in the window

### Measuring: `-livestats <n>`

`ichor ... -livestats 700` plays in the window in real time as usual (it can be
combined with `-warp`, `-playdemo` and the other options), ends after 700 tics
counted from the first picture and prints:

```
cpu_ms_per_tic 1.319      CPU (user+system, all threads) from the first picture to the end, per tic
ready_ms 2.25 4.08 4.73   median, 99th percentile, worst: tic due -> its picture handed to SDL, call returned
wake_ms 1.04 2.69 3.55    the same for: tic due -> the loop starts work on it
load_ms 5.71              longest level start: from the start of the work that loads the level to the
                          first picture, without the melt and without time spent sleeping
late 0 together 0 dropped 0   pictures later than 1/35 s; tics run together with another; commands dropped
```

By the spec's clock (step number = milliseconds since the start × 35 ÷ 1000, cut),
the command of step k is due at t0 + ⌈k × 1000 ÷ 35⌉ ms: no program may start it earlier. All times use SDL's own clock
(`SDL_GetPerformanceCounter`, through the new `Platform.time_ns`), so that the
loop (which runs on `SDL_GetTicks`) and the measurement agree; with
`std.perf.now_ns` the two clocks drifted apart by a few tenths of a millisecond
within seconds. Process CPU time comes from `std.sys.HostTelemetry`
(`clock_gettime` with the process clock on Linux and macOS). With `-livestats`
the configuration is not saved and ENDOOM is not printed. (Before step 1 the loop
ran on `SDL_GetTicks`; for the measurement then, t0 was put at the start of one of
its milliseconds.)

`out/live.sh` (not in git) runs two scenes, each under the dummy video driver and
under `Xvfb` (x11 driver, 1280x1024x24), always with `SDL_AUDIODRIVER=dummy`
(it still takes sound from the queue in real time): **w** = freedoom1
`-warp 1 1`, standing still; **d** = freedoom2 `-playdemo demo3` (moving,
shooting, sounds). 700 tics (20 s) each, 3 rounds, variants taking turns. The
tables give medians over the runs, the worst values (`max`, late/together/dropped)
over all runs; `ext` is user+system seconds of the whole run measured from
outside (including start, level load and closing).

### Before any change

| scene | cpu ms/tic | ready 50/99/max | wake 50/99/max | load | late/tog/drop | ext s | Xvfb s |
|---|---|---|---|---|---|---|---|
| dummy-w | 1.271 | 1.36 / 3.07 / 11.11 | 0.33 / 1.99 / 4.10 | 5.9 | 0/0/0 | 0.96 | |
| dummy-d | 1.260 | 1.95 / 3.75 / 20.36 | 0.87 / 2.31 / 6.00 | 6.8 | 0/0/0 | 0.96 | |
| x11-w | 9.712 | 3.18 / 5.75 / 14.37 | 0.51 / 2.00 / 3.52 | 123.0 | 0/0/0 | 7.05 | 0.34 |
| x11-d | 9.749 | 4.05 / 7.83 / 21.19 | 0.76 / 2.05 / 7.77 | 155.1 | 0/0/0 | 7.06 | 0.39 |

(`Xvfb s`: CPU seconds of the X server during the run.) Single worst values of
10–20 ms come and go between rounds: the machine is shared (load about 18 on 96
cores), so the worst value is noisy and is compared over all runs.

### Step 1: sleep until the next time step

Before, the loop slept 2 ms at a time (`SDL_Delay(2)`) and then looked at the
clock again, so it started a due tic up to 2 ms late (`wake_ms` 99th percentile
2.0 ms). Now it reads the clock in nanoseconds (`Platform.time_ns`, SDL's
performance counter), still counts steps exactly as the spec says (whole
milliseconds × 35 ÷ 1000), computes when the next step begins
(`step_due`: the first whole millisecond of it) and sleeps exactly that long
(`Platform.sleep_ns`, `std.sys.Clock.sleep`, measured 0.06 ms too long on average).
The melt waits the same way. Nothing is ever started earlier than the spec's clock allows.

Old and new taking turns, 3 rounds each (medians; max = worst run):

| scene | variant | cpu ms/tic | ready 50/99/max | wake 50/99/max | late/tog/drop |
|---|---|---|---|---|---|
| dummy-w | before | 1.251 | 1.63 / 3.27 / 4.00 | 0.57 / 2.01 / 2.07 | 0/0/0 |
| dummy-w | step 1 | 1.348 | 1.38 / 2.34 / 2.43 | 0.08 / 0.11 / 0.29 | 0/0/0 |
| dummy-d | before | 1.291 | 1.80 / 3.39 / 4.47 | 0.71 / 2.02 / 2.11 | 0/0/0 |
| dummy-d | step 1 | 1.328 | 1.34 / 2.22 / 5.59 | 0.08 / 0.11 / 3.13 | 0/0/0 |
| x11-w | before | 10.930 | 4.14 / 7.16 / 11.09 | 0.79 / 2.05 / 3.58 | 0/0/0 |
| x11-w | step 1 | 9.983 | 3.19 / 6.04 / 10.52 | 0.08 / 0.11 / 2.45 | 0/0/0 |
| x11-d | before | 13.315 | 4.10 / 7.14 / 12764 | 0.76 / 2.05 / 9117 | 52/31/1141 |
| x11-d | step 1 | 10.231 | 3.20 / 6.40 / 52.86 | 0.08 / 0.84 / 24.86 | 5/0/0 |

The 99th percentile of `ready_ms` falls by 1.0–1.2 ms, the median by 0.3–1.0 ms.
In one x11-d round of the old program the whole process stood still for 12.7 s
(1141 commands dropped), and one of the new program for 50 ms: these are pauses of
the shared machine, which come and go (the X server and Mesa's 32 render threads
then wait for a CPU). CPU per tic did not change measurably: in a separate
series of 4 × 350 tics (dummy-w) it was 1.18 for the new program against
1.32–1.46 for the old; in the table above it is the other way round. The waiting
was never a large cost.

### Step 2: renderer with a 320×200 texture; software renderer when OpenGL runs on the CPU

**Where the time went.** I timed each part of the loop inside the program, and
counted the CPU of each thread in `/proc` (`perf` is not allowed on this machine).
Under the dummy driver the main thread worked about 1.0 ms per tic: 0.27 drawing,
0.16 `screen_xrgb`, 0.06 the tics, 0.02 mixing, 0.5 SDL's scaled blit to
960×720. Under Xvfb the main thread did not do much more (another 2.3 ms in
`SDL_UpdateWindowSurface`), but the process had **32 `llvmpipe` threads**. On
Linux, SDL2's `SDL_GetWindowSurface` keeps the window's picture in a texture of
an OpenGL renderer, and without a graphics card OpenGL is Mesa's llvmpipe, which
draws on the CPU. That was 85–90% of all CPU in the window (10–16 ms per tic) and
also caused the 85–155 ms `load_ms`: creating the OpenGL context at the first
picture.

**What changed.**
- `Platform.Window` draws through an SDL renderer. The 320×200 picture goes into
  a streaming texture (`SDL_UpdateTexture`, 256 KB), `SDL_RenderCopy` scales it to
  the window, `SDL_RenderPresent` shows it. With a graphics card the scaling is
  done there. The 960×720 copy and the surface made for each picture are gone.
- `-video auto` (the default) measures the two renderers when the window opens:
  the CPU of all threads plus the waiting time for 8 black pictures (after 2 not
  counted), first SDL's software renderer, then the accelerated one, and keeps the
  cheaper one. With an accelerated renderer that really is accelerated, it stays;
  with OpenGL on the CPU the software renderer wins. Here: accelerated 65 ms,
  software 8.8 ms for the 8 pictures. The hint `SDL_FRAMEBUFFER_ACCELERATION=0`
  makes the software renderer write into the window's own memory (X11 shared
  memory) instead of into yet another OpenGL texture. `-video soft` and
  `-video accel` choose one without measuring. The measuring makes the start
  about 0.2 s longer here, once, before the first tic. A window has only one
  renderer at a time, so the two are made one after the other.
- **A bug was fixed on the way.** `present` handed SDL a temporary copy of the
  picture (`pixels.to_vec()`) through `SDL_CreateRGBSurfaceFrom`, and the copy
  was freed before the blit read it: the first 8 pixels of the top row (32 bytes,
  where the allocator keeps its list) were garbage in the window.
  `SDL_UpdateTexture` copies during the call, so nothing is read later.

**Checks.** `out/wincheck.sh` takes a picture of the Xvfb screen (ImageMagick
`import`) while the title page is shown and compares it with the headless picture
of the same tic, scaled 3 × 3.6 with nearest neighbour: 0 pixels differ with
`auto`, `soft` and `accel`; the old program had 96 different pixels (the 8 garbage
pixels above, scaled). `-shotfmt sdl` writes the bytes that the window hands to SDL;
for all 3187 tics of the 8 recordings their hashes are the same as before.

| scene | variant | cpu ms/tic | ready 50/99/max | wake 50/99/max | load | ext s | Xvfb s |
|---|---|---|---|---|---|---|---|
| dummy-w | step 1 | 1.398 | 1.38 / 2.23 / 4.60 | 0.08 / 0.19 / 2.89 | 3.2 | 1.03 | |
| dummy-w | step 2 | 1.356 | 1.39 / 2.25 / 7.46 | 0.10 / 0.11 / 6.54 | 2.2 | 1.01 | |
| dummy-d | step 1 | 1.299 | 1.33 / 2.11 / 3.35 | 0.08 / 0.11 / 2.78 | 4.5 | 0.97 | |
| dummy-d | step 2 | 1.359 | 1.32 / 2.25 / 3.18 | 0.08 / 0.11 / 1.87 | 3.1 | 1.01 | |
| x11-w | step 1 | 16.238 | 3.73 / 4.56 / 7.80 | 0.09 / 0.11 / 2.51 | 87.5 | 11.58 | 0.31 |
| x11-w | step 2 | 1.454 | 1.77 / 2.37 / 2.80 | 0.08 / 0.11 / 1.17 | 7.0 | 1.30 | 0.25 |
| x11-d | step 1 | 15.955 | 3.79 / 4.62 / 8.97 | 0.10 / 0.12 / 0.14 | 84.6 | 11.36 | 0.30 |
| x11-d | step 2 | 1.393 | 1.70 / 2.38 / 6.13 | 0.09 / 0.11 / 2.62 | 7.6 | 1.27 | 0.26 |

No late pictures, no tics run together and none dropped in any run. Under Xvfb the
CPU per tic falls by 91%, the 99th percentile of `ready_ms` by 2.2 ms, `load_ms`
from 85 to 7 ms. Under the dummy driver (where SDL has no accelerated renderer, so
it is the software renderer in both) nothing changes beyond the noise; the worst
values there (7.5 ms) are single pauses of the shared machine, whose `wake_ms`
is just as late.

### Step 3: keys

**When a key counts.** The spec (01 §3.5) handles the waiting reports at each new
time step, just before that step's command is made. Since step 1 the loop reads
SDL's events right when a step begins (`wake_ms` 0.08 ms, 99th percentile 0.11):
a key that arrives before that moment is in that step's command, a key that
arrives after it is in the next one, and when several steps are due at once
(after a long level start), the reports go to the first of them. Before step 1
the loop could look up to 2 ms late; that never put a key into a *later* command,
but into an earlier step's command than a punctual loop would.

**Very short presses.** A key that goes down and up between two time steps was
lost: both reports were handled one after the other ("held until it goes up",
01 §2.2), and the command saw nothing. Now `next_batch` holds back a key going
up whose key went down in the same group, together with later reports of the same
key, until the next time step. So the press is held for exactly one command, and
two presses within one tic are held for two commands. Reports of other keys are
not held back, so no key is delayed. Menus and cheats react to keys going down
and see every one of them, in order. The headless `-script` uses the same
function. A Blood test checks it (`reports: a key that goes down and up
between two time steps is held for one command`).

**Measured in the window.** `out/keytest.sh` starts `-warp 1 1 -record ... -livestats 300`
under Xvfb and sends, with `xdotool` (XTEST), 6 times a key-down immediately
followed by a key-up of the up arrow, 0.9 s apart. Then it counts the commands
with forward movement in the recording. The program of step 2 (with only
`-livestats` changed to also finish the recording): 4 of 6 in both runs (the two others
were lost because both reports arrived in the same group). Now: 6 of 6 in all four runs,
each exactly one command. (`-livestats` now ends like quitting: it finishes a
recording, but leaves the settings file alone and prints no ENDOOM.)

The times do not change (2 rounds, old/new taking turns):

| scene | variant | cpu ms/tic | ready 50/99/max | wake 50/99/max |
|---|---|---|---|---|
| dummy-w | step 2 | 1.357 | 1.40 / 2.25 / 2.48 | 0.08 / 0.12 / 0.13 |
| dummy-w | step 3 | 1.316 | 1.38 / 2.31 / 3.65 | 0.08 / 0.11 / 2.96 |
| dummy-d | step 2 | 1.231 | 1.22 / 2.33 / 2.75 | 0.08 / 0.11 / 1.08 |
| dummy-d | step 3 | 1.250 | 1.26 / 2.19 / 3.13 | 0.08 / 0.11 / 1.18 |
| x11-w | step 2 | 1.369 | 1.74 / 2.96 / 5.84 | 0.08 / 0.71 / 3.15 |
| x11-w | step 3 | 1.450 | 1.82 / 2.51 / 2.91 | 0.08 / 0.11 / 0.16 |
| x11-d | step 2 | 1.442 | 1.72 / 2.61 / 4.18 | 0.09 / 0.12 / 1.19 |
| x11-d | step 3 | 1.396 | 1.71 / 2.66 / 8.67 | 0.09 / 0.11 / 1.09 |

### Step 4: colors through a kept table, one 32-bit write per pixel

`screen_xrgb` made a table of 768 bytes for every picture and pushed 4 bytes per
pixel into a new 256 KB `Vec`. Now `Xrgb` keeps the table of 256 colors (as
`u32` 0x00RRGGBB) and makes it again only when the palette or the gamma level
changes, and it writes one `u32` per pixel into a kept buffer, which goes to
`SDL_UpdateTexture` as it is (the texture format is the same 32-bit value in the
machine's byte order, so this is right on big-endian machines too). `-shotfmt sdl`
uses the same kept converter across all tics (so palette changes are tested) and
writes the 4 bytes of each pixel little-endian, as before: all 3187 hashes are the
same as before step 1.

Timed inside the program (playback freedoom2 demo3, dummy driver, 350 pictures):
the conversion took 0.096 ms per picture before and 0.039 ms after, 0.057 ms
less, about 4–5% of the CPU per tic. In the whole program this is smaller than
the noise between runs on this machine (±7%):

| scene | variant | cpu ms/tic | ready 50/99/max | wake 50/99/max |
|---|---|---|---|---|
| dummy-w | step 3 | 1.231 | 1.23 / 2.17 / 8.23 | 0.08 / 0.11 / 3.21 |
| dummy-w | step 4 | 1.151 | 1.25 / 1.82 / 3.25 | 0.08 / 0.11 / 2.24 |
| dummy-d | step 3 | 1.149 | 1.16 / 2.07 / 3.87 | 0.08 / 0.11 / 2.71 |
| dummy-d | step 4 | 1.198 | 1.20 / 2.00 / 2.34 | 0.08 / 0.11 / 1.38 |
| x11-w | step 3 | 1.474 | 1.80 / 2.49 / 8.76 | 0.08 / 0.11 / 7.73 |
| x11-w | step 4 | 1.281 | 1.65 / 2.54 / 7.42 | 0.08 / 0.26 / 2.27 |
| x11-d | step 3 | 1.311 | 1.65 / 2.99 / 5.83 | 0.07 / 0.12 / 2.83 |
| x11-d | step 4 | 1.324 | 1.53 / 5.02 / 7.14 | 0.07 / 1.89 / 4.43 |

(The x11-d 99th percentile of 5.0 ms in one variant comes with a `wake_ms`
99th percentile of 1.9 ms in the same runs: the machine woke the process late,
before any work of the program.)

### Step 5: level start

Timed inside the program, a level start (`load_ms`) consisted of `setup_level`
(0.75–5.4 ms, it varies a lot from run to run), the first picture (0.6–1.6 ms,
the melt's start included) and, under X11 only, a first `present` of 5.4 ms.
- **The 5.4 ms** were SDL making the window's shared memory at the first picture
  after the renderer was made (the probe of step 2 makes the chosen renderer anew
  at the end). `Platform.open` now shows one black picture with the chosen renderer,
  so this happens when the window opens, not at the start of the first level.
- **`group_lines`** (the lines of each sector, its bounding box and its sound
  origin) looked through all lines for every sector, as the original does, and
  copied each line's whole record: 0.2–0.75 ms on these maps. Now one pass over the
  lines makes a list per sector, in the order of the line numbers. The bounding box
  depends on that order (`M_AddToBox` with its `else if`), so the order stays the
  same, and so do the results: recordings, saves and pictures are unchanged.

| scene | variant | load ms | cpu ms/tic | ready 50/99/max |
|---|---|---|---|---|
| dummy-w | step 4 | 2.31 | 1.175 | 1.25 / 2.14 / 5.22 |
| dummy-w | step 5 | 2.27 | 1.185 | 1.25 / 2.11 / 3.16 |
| dummy-d | step 4 | 2.48 | 1.099 | 1.09 / 2.12 / 2.95 |
| dummy-d | step 5 | 1.79 | 1.097 | 1.11 / 2.27 / 4.20 |
| x11-w | step 4 | 7.37 | 1.137 | 1.54 / 2.60 / 5.45 |
| x11-w | step 5 | 3.82 | 1.170 | 1.60 / 2.51 / 5.11 |
| x11-d | step 4 | 8.80 | 1.158 | 1.49 / 2.66 / 6.83 |
| x11-d | step 5 | 2.57 | 1.236 | 1.51 / 2.38 / 4.86 |

`-timedemo` (all 8 recordings, CPU seconds, medians of 3 rounds taking turns,
normal build): step 4 5.864, step 5 5.866, before step 1 of the drawing work 7.688.

### Step 6, and why I stopped

**Mixing after the picture.** `feed_audio` (0.012–0.020 ms per tic) now runs after
`present` instead of before it; the device holds 1/10 s, and the mixer gets the
same events in the same order, so the sound is the same. Expected gain about 1%
of the median `ready_ms`; measured (2 rounds taking turns) −0.5% to −4%, within
the noise:

| scene | variant | cpu ms/tic | ready 50/99/max |
|---|---|---|---|
| dummy-w | step 5 | 1.214 | 1.27 / 2.17 / 3.93 |
| dummy-w | step 6 | 1.202 | 1.25 / 2.17 / 9.55 |
| dummy-d | step 5 | 1.136 | 1.15 / 2.25 / 4.97 |
| dummy-d | step 6 | 1.147 | 1.14 / 2.18 / 3.92 |
| x11-w | step 5 | 1.240 | 1.58 / 2.50 / 3.66 |
| x11-w | step 6 | 1.210 | 1.52 / 2.61 / 5.25 |
| x11-d | step 5 | 1.232 | 1.54 / 2.66 / 4.63 |
| x11-d | step 6 | 1.240 | 1.49 / 2.53 / 3.10 |

**Where the time goes now** (dummy driver, inside the program, per tic, of about
1.2 ms CPU): SDL's software scaling to 960×720 0.45–0.49 ms (under X11 with the
shared memory 0.9 ms), drawing 0.36–0.46 ms (0.2–0.3 ms of it is the 3D view even
with warm caches; the rest is status bar and cold caches after 27 ms of sleep),
colors 0.04 ms, the tic 0.01–0.09 ms, mixing 0.01–0.02 ms, events 0.005–0.026 ms,
and about 0.2 ms in the kernel (one sleep and one wakeup per tic, measured with
`strace`; no page faults in steady play). The audio thread hardly counts.

The ideas after step 4 each brought less than 3% of the value they aim at: the
kept color table (4–5% of the CPU measured directly, but within the noise of the
whole program), mixing after the picture (about 1%), and what remains has an upper
bound below that: the buffer that `poll` allocates (all of `poll` is 0.005–0.026
ms) and the buffers of the mixer (all of mixing is 0.012–0.020 ms). Drawing my own
960×720 picture instead of letting SDL scale would write 2.7 MB per picture in
Blood with bounds checks, which is slower than SDL's 0.45 ms. Extra threads were not
used: the steps of a picture depend on each other (tic → drawing → colors →
scaling), so a thread could not make a picture ready sooner. It could only take
work that is already small.

### Before and after

The first program with `-livestats` against the last one, 3 rounds taking turns:

| scene | variant | cpu ms/tic | ready 50/99/max | wake 50/99/max | load ms | ext s |
|---|---|---|---|---|---|---|
| dummy-w | before | 1.305 | 1.92 / 3.45 / 4.31 | 0.85 / 2.04 / 3.01 | 3.9 | 0.98 |
| dummy-w | after | 1.216 | 1.24 / 2.18 / 4.32 | 0.08 / 0.11 / 3.28 | 1.8 | 0.91 |
| dummy-d | before | 1.252 | 1.88 / 3.24 / 5.34 | 0.83 / 2.03 / 4.22 | 4.1 | 0.96 |
| dummy-d | after | 1.118 | 1.14 / 2.25 / 5.39 | 0.07 / 0.55 / 3.19 | 2.2 | 0.86 |
| x11-w | before | 14.131 | 3.62 / 5.91 / 8.77 | 0.28 / 1.95 / 2.24 | 88.3 | 10.08 |
| x11-w | after | 1.271 | 1.61 / 2.52 / 2.99 | 0.08 / 0.12 / 0.83 | 2.3 | 1.15 |
| x11-d | before | 14.044 | 3.46 / 5.85 / 8.25 | 0.30 / 2.00 / 2.06 | 91.9 | 10.03 |
| x11-d | after | 1.274 | 1.54 / 2.43 / 6.04 | 0.07 / 0.11 / 3.03 | 2.1 | 1.16 |

No picture was late and no tic was run together or dropped, before or after. The
worst values (3–6 ms) appear together with an equally late `wake_ms`: the
machine woke the process late, before the program did any work. Very short key
presses are no longer lost (6 of 6 instead of 4 of 6). `-timedemo` did not become
slower.

### What I could not test

- **A real graphics card** (Linux or macOS): there is none here. There the
  accelerated renderer should win the measurement at the start (scaling done by
  the card, 256 KB upload per picture). With OpenGL drawn by the CPU (Mesa llvmpipe
  under Xvfb), the measurement chose the software renderer every time.
  `-video accel` and `-video soft` were checked to show the same pixels.
- **macOS** (Cocoa, Metal or OpenGL renderer), **Wayland**, **Windows**, and
  **sdl2-compat on SDL3**: not available here. Only SDL2 2.32.10 ("classic")
  was used. The program uses only SDL2 calls that sdl2-compat also provides
  (`SDL_CreateRenderer`, `SDL_CreateTexture`, `SDL_UpdateTexture`,
  `SDL_RenderCopy`, `SDL_RenderPresent`, `SDL_SetHint`, `SDL_GetPerformanceCounter`).
  It does not depend on window IDs, and it checks every handle for 0.
- **Vertical sync**: no renderer is made with `SDL_RENDERER_PRESENTVSYNC`. A
  system that forces vsync could make `SDL_RenderPresent` wait for the screen;
  `-livestats` would show that in `ready_ms`.
- **A real audio device**: always `SDL_AUDIODRIVER=dummy`, which takes the queue in real time.
- **Real keyboards**: keys came from `xdotool` (XTEST) into Xvfb.
- **Profilers**: `perf` and `ptrace` attach are not allowed on this machine. The
  parts were timed in the program with temporary code (not committed), and the
  threads were counted in `/proc`.

## Where Blood got in the way

Blood 0.0.22 was able to carry the whole program, including SDL2 through `extern service`. These things cost time:

- **No global variables.** All state lives in `Game`, `Rend` and `Disp`, and every function takes `mut g: Game`. Objects
  refer to each other by index, -1 for none. This is clean, but every call site repeats `mut g`, and borrowing two fields at
  once needs care (`f(mut r.screen)` works for disjoint fields).
- **Literal types.** Range literals default to `u64` (`0..48i32` is needed for `i32` loops). Untyped literals in branches
  or arrays need annotations (`let x: i32 = 0`, `[105i32, 100]`). `0..(320 * 32)u64` doesn't parse. Indexing needs `u64`, so the
  code has a small `u(i: i32) -> u64` helper used thousands of times.
- **Ordering rules in signatures**: `needs { … }` must come before `fails { … }`.
- **Services in tests**: a `test` doesn't get `std.sys.Fs` by itself. To read the IWAD from the disk and then work on
  `std.sys.MemFs`, a test needs `provide { std.sys.Host } { … }` first and then `provide { std.sys.MemFs, Files.Disk, … }`. A
  service's `default` layer is only used when `main` itself lists the service in `needs`.
- **Printing**: calling a printing helper from a function without `needs { std.sys.Stdio }` compiled in one earlier
  attempt but printed nothing. Debug output then went through counters in the state.
- **Missing conveniences**: no `.to_string()` on `str` (`.clone()`), no `as` casts (`.to_i32()` etc.), `[x; n]` requires a
  `Copy` element type (so small structs got `@derive(Copy)`), no zlib (the PNG writer uses stored deflate blocks).
- **Moves out of read parameters** are rejected (`Args { words }` needs `words.clone()`), which is correct but often meant
  writing `.clone()` on large strings.
- **Build speed was fine**: a release build of about 17,000 lines takes 2–3 s. Error messages are precise and usually
  say how to fix the problem.

No compiler crash or wrong code generation was found. Every difference from the expected behavior turned out to be my own mistake.
