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
  state: `open` returns the window handle from `SDL_CreateWindow` (0 if there is none), and the caller passes it back to
  `present`. `main` chooses:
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
