# Ironhell — report

Ironhell is a Freedoom engine written in Rust from the specification in `~/spec` (chapters 00–16, the JSON data and the two
Freedoom IWADs). No other source was used. `cargo build --release` produces `target/release/doom-rs`, which is started with
`-iwad <file>`. The only crate used is `sdl2` 0.37 (window, keyboard and mouse, audio queue).

## What is implemented

### Priority 1: game logic and recordings
- **Arithmetic and random numbers (02):** 16.16 fixed point with wrapping i32 math and the FixedDiv overflow rule. Tangent reads past the end of the table continue into the sine table. Separate game (`p_random`) and display (`m_random`) sequences.
- **WAD and map loading (03):** composite textures with the emulated memory behind columns, flats and sprites, blockmap (offsets read as u16), reject, and the dummy sector for one-sided segs. Things are spawned per skill, mode and flags.
- **Objects and thinkers (04):** the state machine, thinker order, player movement and view bob, sector specials, deathmatch item respawning, and the body queue.
- **Map and collision (05):** position checks, sliding, line-of-sight, hitscan traversal with intercepts, radius attacks, crushing and sector height changes, and spechit overflow emulation.
- **Monsters (06):** looking, chasing, every attack and action, the archvile, pain elemental, bosses, boss deaths and the Icon of Sin. Fast monsters and respawning.
- **Weapons, items and damage (07):** weapon sprites, all weapons, ammo, pickups and their messages, damage, death, kills and frags.
- **Sectors and specials (08):** doors, floors, ceilings, lifts, stairs, donuts, lights, teleporters, switches, animated textures and flats, scrolling walls, and full-list fatal errors.
- **Game flow (01):**
  - The tic order and pending changes.
  - Starting games and levels, version-dependent episode corrections, and the Doom II sky.
  - Exits, the intermission, par times (including the MAP33 and episode 4 quirks) and the finale.
  - The title loop (7 steps for Ultimate/Final, otherwise 6).
  - The turbo warning, `-turbo`, `-dup`, `-fast`, `-respawn`, `-nomonsters`, `-skill`, `-episode`, `-warp`, `-deathmatch`/`-altdeath`, `-timer`/`-avg`, `-file`, `-loadgame`, `-savedir`, `-shorttics`, `-nodraw` and `@responsefile`.
- **Recordings (12):**
  - `-record` (with `-maxdemo` and the quit key `q`), `-playdemo` and `-timedemo`. `-timedemo` prints `timed N gametics in M realtics`.
  - Recordings in the 1.2 short header format and the version check.
  - Net recordings play back, including several players and their commands.
- **Saved games (12 §4–6):** the exact file layout, alignment, which movers are stored (paused lifts and fire flicker are not), the effects of reloading, and the 24-bit level clock.
- **DEHACKED (15):** the Freedoom patch is applied when the IWAD has a `FREEDOOM` lump.
  - Frame and Thing edits, text replacement by matching the English wording, and `[STRINGS]` and `Cheat` blocks.
  - Line joining with `\`, the background flats (`BG*`) and the extended flags.
  - `-nodeh` and `-nocheats`.
- **Versions (16):** `freedoom1.wad` is identified as Ultimate Doom (retail) and `freedoom2.wad` as Doom II 1.9.
- **Cheats (01 §9):** all of them, with the progress rules, groups, skill and network restrictions, `idmus` and `idclev`, and `iddt` in the automap.

### Priority 2: software renderer, status bar and HUD
- **Renderer (09):** a port of the column/span renderer.
  - BSP traversal with solidsegs (fatal above 32), drawsegs, openings, visplanes (fatal limits) and packed spans.
  - Sprites sorted by scale, masked mid textures, player weapon sprites, fuzz with its position table, and translation tables.
  - Light tables, extralight and fixed colormaps, view sizes 3–11, low detail, and the sky.
  - Emulated reads past the end of patch columns and composite columns.
- **Status bar (10 §1):**
  - A complete drawing or a difference drawing against the empty bar, including the "holes" mistakes.
  - The face with the exact priority rules and one display draw per tic.
  - Keys, arms, frags, and the palette rules for damage, pickups, berserk and the radiation suit.
- **Messages and map title (10 §2):** the 4-picture refresh and the border restore behind the message lines, including the low-detail mistake.
- **Display order (10 §0.4):**
  - The view border (`FLOOR7_2`/`GRNROCK` with the `BRDR_*` frame) and its picture counter.
  - The pause graphic, and palette 0 when the phase changes.
  - The melt, with its 320 display draws whenever a picture begins with a melt.
- **Intermission drawing (10 §5):** single player, cooperative and deathmatch screens, the episode maps with animations, splats and pointers, "Entering", and time and par.
- **Finale drawing (10 §6):** the text screen, the end pictures (including the episode 3 bunny scroll with its sound), and the Doom II cast.

### Priority 3: sound effects (11)
- **Starting a sound:** audibility, volume with the map-8 rule, the direction with the off-by-one, and the link (`chgun`) rule.
- **Display draws:** one per audible start, except `itemup` and `tink`. They are made even with no sound device, with `-nodraw` and with `-nosound`.
- **Channels:** each source stops its own previous sound, and channel stealing follows the priority rule.
- **While playing:** sounds are updated once per picture and removed when their object is removed.
- **Mixing:** DMX lumps are mixed (8-bit, with resampling) into a 16-bit stereo SDL audio queue.
- **Music:** bookkeeping only. The track number, looping, pausing and the fatal errors are implemented. MUS/OPL synthesis is not.

### Priority 4: platform, menus and automap
- **SDL2 window (scaled 320×200 view):**
  - Keyboard with the default scan-code controls of 01 §8.
  - Mouse in relative mode, grabbed after a click during play.
  - The real-time loop of 01 §3.5: at most 3 waiting commands, one ungrouped first tic group, and a real-time melt.
  - Audio output.
  - Without a display (no `DISPLAY`), the program keeps the 35 Hz clock and runs without a window. `-nowindow` forces this.
- **Menus (10 §4):** all menus, sliders, load and save with typed descriptions, quick save and load, notes and questions, function keys F1–F11 and `-`/`=`, help pages per version, the quit messages and sounds, and the menu sounds (which are display draws).
- **Automap (10 §3):** scale and window rules, follow, pan, zoom, overview (`0`), grid, marks, the colours of lines, the arrows (including the cheat arrow), things with `iddt`, the clipping and line algorithm, and "closing feeds the cheats".
- **Settings:** `default.cfg` (or `-config`) is read for volumes, `screenblocks`, `detaillevel`, `usegamma`, `mouse_sensitivity`, `show_messages` and `snd_channels`. Key bindings keep their defaults, and the file is not written back.

## How it was tested
- **IWAD recordings:**
  - All 8 recordings inside the IWADs play to their end mark with `-timedemo` and `-nodraw`, and also with drawing. `tools/check_demos.sh` prints the end state of each.
  - In every recording the recording player dies 60–450 tics before the recording ends. That consistency is what you would expect from playback that stays in step with the original game. No reference trace was available to compare against.

  | Recording | Map | Tics |
  |---|---|---|
  | freedoom1 DEMO1 | E1M6 | 7117 |
  | freedoom1 DEMO2 | E2M4 | 7089 |
  | freedoom1 DEMO3 | E3M9 | 6042 |
  | freedoom1 DEMO4 | E4M6 | 3136 |
  | freedoom2 DEMO1 | MAP03 | 2664 |
  | freedoom2 DEMO2 | MAP10 | 5444 |
  | freedoom2 DEMO3 | MAP22 | 2743 |
  | freedoom2 DEMO4 | MAP23 | 4662 |
- **Title loop:** the full title loop was run for about 27000 tics with drawing, for both IWADs, and it cycles correctly. One result differs and is expected:
  - freedoom2 DEMO3 (MAP22), played in the first cycle at game clock 9083, ends with 29 kills. With `-timedemo`, or in the second cycle, it ends with 28.
  - The first difference is at level tic 2322, where revenant smoke is spawned. The homing missile acts on the game clock, not the level clock (06 §3 and §10.6), so the result depends on the clock phase at which the recording starts. The spec requires this.
- **Own recordings:**
  - Scripted input (`DOOMRS_INPUT=tic:d<scancode>,tic:u<scancode>`) was recorded with `-record` (skill 5, running, turning, firing and using, ending in death).
  - The playback with `-timedemo` gives a per-tic state trace (`DOOMRS_HASH`: position, angle, health, random index and object count) identical to the trace of the recording run.
  - The header and command bytes were checked against 12 §1.
- **Saved games:** a game saved at a given tic (`DOOMRS_SAVE_AT`) was loaded with `-loadgame`. The file size, the level clock, the player position and the weapon state were restored.
- **Rendering:** headless screenshots (`DOOMRS_SHOTS=tic,...` and `DOOMRS_SHOTDIR`, written as PNG) of the following were inspected:
  - the title page, all view sizes used in the recordings, the damage and pickup palettes, faces and death views
  - the intermission (Doom 1 and Doom II), the finale text screen
  - the menus, the load menu, the quit question, the automap (grid, iddt, zoom, pan) and cheat messages
  - Freedoom's `WISPLAT` and `WIURH*` are 1×1 placeholder graphics, so the episode map shows no splats or pointer. That is correct behaviour.
- **Sound:** a headless run with `DOOMRS_WAV=file` writes the mixed output. In the 900-tic recording, 538 tics contained audio.
- **Code review:** each spec chapter was reviewed against the code, rule by rule, by independent reviewers. After each fix the IWAD recordings were re-run, and their results did not change. Fixes from that review:
  - **05 §13 / 16.5.9:** sight in version 1.2 goes through the blockmap.
  - **07 §5.2 / 16.6:** in version 1.2, power-up pickups play `itemup`.
  - **08 §8.2 / 16.5.14:** in 1.2 only the "raise to next floor and change" lift never ends.
  - **12 §2:** the recording space limit (16 bytes), and the header written with `-record` together with `-loadgame`.
  - **01 §2.2 / 12 §3.2:** `-timedemo` is not the single-demo mode, so a key opens the menu.
  - **15 §2, §4, §5:** `[STRINGS]` is matched in any case, joined lines are never comments, and raw bytes are kept so that a 255 byte ends a cheat code.
  - **01 §1.2:** number options are read with C `atoi` rules.
  - **09 §15:** the closed-area counter keeps the original off-by-one, and its limit is fatal.
  - **09 §3 and §11:** `-left` and `-right`.
  - **09 §1.3:** the `-devparm` dots.

The test hooks are environment variables (`DOOMRS_SHOTS`, `DOOMRS_SHOTDIR`, `DOOMRS_QUIT_AT`, `DOOMRS_EXIT_AT`, `DOOMRS_INPUT`,
`DOOMRS_HASH`, `DOOMRS_TRACE`, `DOOMRS_WAV`, `DOOMRS_SAVE_AT`). They do not change the game unless they are used.

## Ambiguities, contradictions and decisions

| Where | Issue | Decision |
|---|---|---|
| 05 spechit overflow | The 14th and later crossed lines overwrite memory after the array. Only part of that memory is described | The 14th entry sets `nofit = false` (as described). Later ones are ignored |
| 05 noise | Sound propagation uses a line opening | Computed with a local opening, so the global opening of the movement code is unchanged |
| 05 P_Move | A negative spechit count after overflow | `numspechit ≤ 0` is treated as no lines |
| 06 A_Fire | Archvile fire with no target | Does nothing |
| 03 blockmap | Signed or unsigned offsets | Read as unsigned 16-bit, so large maps work |
| 06 braintargets | The original has no limit check | No cap of 32. All spots are stored |
| 03 textures | A column that no patch covers | Treated as composite column 0 with an emulated tail |
| 12 §5.1 vs §5.2 | §5.1 says an empty weapon or flash picture is stored as −1. The player table in §5.2 says state 0 means none | 0 is written and read as "none" |
| 01 §3.5 / §3.6 | "One group of tics runs before the repeated part, nothing drawn": it is not said whether this holds with `-timedemo` | Applied to both clocks: the first tic is never drawn |
| 11 §1 | Sound distance when there is no listener (title page, intermission) | Treated as audible at full volume |
| 01 §8 | Key bindings in the settings file | Only the default keys are used. Other settings are read |
| 10 §4.2 | Joystick in menus | No joystick support. Mouse in menus follows the wait rules |
| 11 §5–8 | Music synthesis (MUS, OPL) | Bookkeeping only (no audible music). Pitch shifting (off by default) is not implemented |
| 01 §10 | Network play | Not implemented. Network recordings play back, and `-solo-net` sets the network flags |
| 10 §2.4 | Chat | Not implemented (no chat letters are sent) |
| 06 §10.6 / 01 §7 | The homing missile follows the game clock, so a recording can end differently in the title loop than with `-timedemo` | Kept as specified (see the title loop test) |
| 16.5.12 | Sector special 17 in version 1.2 | No flicker. Standing on it is the fatal "unknown special" error, as specified |
| 01 §8.1 | The settings file is written when the program ends | Not written. It is only read |
| 16.2.4 | Hacx DEHACKED | Not applied. Only the Freedoom IWADs were in scope |
| 12 §3.3 | Title-loop recording whose local player isn't 0 | After the end, player 0 keeps the last recorded command until the next step |
| 09 §14.2 | Melt steps in pictures that aren't shown in real time | With `-timedemo` the melt completes at once. Its 320 display draws are still made |

## Drawing speed

The measure is the CPU time (user + sys) of `-timedemo` with every picture drawn and no window, summed over all 8 IWAD
recordings. The variants were run in turns, round by round, because the machine is shared.

**Reference pictures.** Before any change, the program saved a picture of every 29th tic of all 8 recordings in three view
settings: the default size, full screen (`screenblocks 11`), and size 5 with low detail. That is 4035 PNG files, kept as
checksums. After each step the same pictures were taken again and compared byte by byte. The IWAD recordings
(`tools/check_demos.sh`) and an own `-record`/`-timedemo` trace test were also re-run.

### Step 1: checks once per column and once per row

`draw_column` (wall and sky columns) and `map_plane` (floor and ceiling rows) in `render.rs` used to check screen and array
limits for every pixel. Each now has a fast path, chosen once per column or row:

- **`draw_column`:** high detail, the 128 texels behind the column start inside the buffer, the 256 colormap entries exist, and the last row lies on the screen. The inner loop walks the screen rows with a stride of 320, through a `[u8; 128]` texel array and a `[u8; 256]` colormap, so no index can be out of range.
- **`map_plane`:** high detail, a non-empty row that lies on the screen, a flat of 4096 bytes and a full colormap. The inner loop indexes a `[u8; 4096]` flat (the spot is always below 4096) and a `[u8; 256]` colormap.

Low detail, columns whose texels reach past the end or start of their buffer, and every other unusual case keep the old
per-pixel loop unchanged, including its fatal errors and its emulated reads. There is no `unsafe` code and only one thread.

Result: all 4035 pictures are byte-identical, and the recordings and the trace test give the same results.

### Step 2: profile-guided build

`build-pgo.sh` runs four steps:

1. An instrumented build (`RUSTFLAGS=-Cprofile-generate=target/pgo-data`) into its own target directory, `target/pgo-gen`.
2. It deletes any profiles written by build scripts, then records the profile by playing **only** freedoom1 DEMO2 and freedoom2 DEMO1 with `-timedemo` and every picture drawn.
3. It merges the profile with the `llvm-profdata` of the Rust toolchain.
4. It builds with `-Cprofile-use=target/pgo-data/merged.profdata` into the usual `target/release/doom-rs`.

The source is unchanged, and a plain `cargo build --release` still builds normally without the script (checked in a separate
target directory).

Result: all 4035 pictures are byte-identical to the reference, and the IWAD recordings give the same results. An own recording
made with the PGO build is byte-identical to the one made in step 1, and the old program plays it back with the same per-tic
trace.

### Times

CPU seconds (user + sys). Six rounds, with the three variants taking turns within each round. The figures are the median
(minimum–maximum) of the six rounds. Rounds 4 and 5 were disturbed by load on the shared machine.

| Variant | All 8 recordings | The 6 recordings not used for the profile | The 2 profile recordings |
|---|---|---|---|
| Before | 5.79 (5.72–6.72) | 4.43 (4.37–5.01) | 1.36 (1.35–1.71) |
| Step 1: once-per-column and once-per-row checks | 4.58 (4.57–5.57) | 3.52 (3.51–4.42) | 1.06 (1.06–1.15) |
| Step 2: step 1 plus PGO | 4.22 (4.17–5.30) | 3.25 (3.21–4.05) | 0.98 (0.96–1.25) |

On the six independent recordings, step 1 saves about 21% and PGO about another 8%, so 27% in total.

## Real-time play in the window

### Measuring: `-livestats <n>`

`-livestats <n>` plays in the window in real time as usual, ends after tic *n* and prints:

- **`cpu_ms_per_tic`:** CPU time of the whole process, summed over all threads (`/proc/self/task/*/schedstat`, Linux only, otherwise `n/a`), from the first picture to the end, divided by the tics.
- **`ready_ms`:** median, 99th percentile and worst of the time from the moment a tic is due by the 35 Hz clock (the first millisecond at which ms × 35 ÷ 1000 reaches its time step) until `present()` of its picture has returned. For a picture that begins a melt, the first melt picture counts.
- **`wake_ms`:** the same three values for the time from the due moment until the loop starts handling that time step.
- **`load_ms`:** the longest level start: the time spent in loading the level plus drawing the picture after it. Waits and the melt are not counted.
- **`late`:** pictures ready more than 28.6 ms after their tic was due. Then `together`: tics run in the same group as another one. Then `dropped`: time steps in which no command was made because three were already waiting.

It works with `-warp` and with `-playdemo`. Two test hooks go with it:

- `LIVESTATS_PHASES=1` adds a breakdown per phase of the loop.
- `DOOMRS_PRESENT_LOG=file` writes a hash of the colours handed to SDL for every picture that isn't part of a melt.

`tools/bench.sh` runs three scenes in two environments, with the binaries taking turns. `tools/sum.py` prints the medians over the runs.

- **Scenes:** freedoom2 `-warp 1` (standing still), freedoom1 `-playdemo demo2` and freedoom2 `-playdemo demo4`.
- **Environments:**
  - `SDL_VIDEODRIVER=dummy`
  - a virtual X screen (`Xvfb`, 1280×1024×24), where SDL chooses its OpenGL renderer on Mesa's software rasterizer
- `SDL_AUDIODRIVER=dummy` is used in both. Each run is 700 tics (20 s).

The CPU time of the X server itself is not included.

### Before any change

Medians of 3 runs. Times are in ms. "late" is the sum over the runs of late pictures / tics run together / dropped time steps.

| Driver | Scene | CPU per tic | ready median / p99 / worst | wake median / p99 / worst | load | late |
|---|---|---|---|---|---|---|
| dummy | warp 1 | 1.60 | 2.37 / 3.88 / 5.18 | 1.06 / 2.06 / 2.63 | 1.06 | 0/0/0 |
| dummy | demo2 | 1.80 | 2.49 / 4.15 / 5.92 | 1.06 / 2.11 / 3.58 | 2.10 | 0/0/0 |
| dummy | demo4 | 1.60 | 2.32 / 3.62 / 4.42 | 1.05 / 2.05 / 2.06 | 2.64 | 0/0/0 |
| Xvfb | warp 1 | 11.85 | 3.00 / 4.70 / 6.55 | 1.05 / 2.05 / 2.06 | 1.14 | 0/0/0 |
| Xvfb | demo2 | 12.12 | 3.14 / 5.28 / 6.29 | 1.06 / 2.04 / 2.57 | 2.46 | 0/0/0 |
| Xvfb | demo4 | 11.87 | 3.15 / 5.49 / 7.39 | 1.05 / 2.03 / 2.07 | 2.02 | 0/0/0 |

Game logic and drawing take about 0.45 ms per tic. The phase breakdown (dummy driver, demo2, wall time) shows where the rest goes:

- palette conversion to RGB: about 0.37 ms
- `present`, with SDL's software scaling to the 960×600 window: about 0.41 ms
- the texture upload: about 0.07 ms
- about 14 wake-ups per tic, because the loop waits for the next time step with 2 ms sleeps

With Xvfb nearly all the CPU time is in SDL's OpenGL renderer on the software rasterizer.

### Step A: waiting for the exact moment, events stamped with their arrival

The loop used to sleep 2 ms at a time and check the clock after each sleep. So it started on a due tic up to 2 ms late, and woke about 14 times per tic. Now it computes the moment the next time step is due and waits once until then:

- With the x11, wayland, cocoa and windows video drivers it uses `SDL_WaitEventTimeout` for the whole milliseconds left, then `sleep` for the remaining fraction. An event that arrives during the wait wakes the loop at once.
- With other drivers (dummy, offscreen, KMS/DRM) SDL's own wait would poll every millisecond, so it uses a plain `sleep`.

Each event is stored with the moment it was taken from SDL. When several time steps are handled in one go (after a long picture or a level load), each event goes to the first step whose due moment comes after its arrival, not all to the first step. This follows the rule that the input of a time step is what has been reported up to that step. Before this change, a key pressed late in a long frame could land in an earlier tic than allowed, and a short press inside such a group could be lost.

Events that arrive during a melt were thrown away. Now they are kept and handled at the first time step after the melt. Before, a key released during a melt stayed held until it was pressed again.

Medians of 3 runs, old and new taking turns. Times are in ms.

| Driver | Scene | CPU per tic old → new | ready old | ready new | wake new | late old / new |
|---|---|---|---|---|---|---|
| dummy | warp 1 | 1.44 → 1.30 | 2.17 / 3.61 / 4.25 | 1.16 / 2.25 / 2.56 | 0.07 / 0.11 / 0.14 | 0/0/0 / 0/0/0 |
| dummy | demo2 | 1.70 → 1.63 | 2.46 / 3.96 / 4.61 | 1.64 / 2.83 / 3.10 | 0.07 / 0.10 / 0.65 | 0/0/0 / 0/0/0 |
| dummy | demo4 | 1.63 → 1.65 | 2.33 / 3.82 / 4.60 | 1.61 / 2.62 / 2.89 | 0.07 / 0.10 / 0.11 | 0/0/0 / 0/0/0 |
| Xvfb | warp 1 | 11.90 → 10.74 | 2.95 / 5.04 / 7.68 | 1.98 / 3.06 / 6.10 | 0.06 / 0.12 / 0.52 | 47/28/1156 / 0/0/0 |
| Xvfb | demo2 | 8.94 → 10.51 | 3.13 / 6.82 / 10.37 | 2.04 / 3.99 / 7.87 | 0.06 / 0.11 / 2.11 | 0/0/0 / 0/0/0 |
| Xvfb | demo4 | 9.87 → 8.39 | 3.08 / 5.46 / 11.12 | 2.14 / 4.94 / 11.79 | 0.07 / 0.11 / 2.57 | 0/0/0 / 0/0/0 |

- wake falls from about 1 ms to 0.07 ms, and ready falls by the same amount.
- The p99 of ready falls by 1–2.8 ms, except in Xvfb demo4.
- CPU on the dummy driver barely changes. With Xvfb, nearly all the CPU is spent in the OpenGL renderer, and those numbers vary by ±15 % from run to run.
- In one old Xvfb run, the process stalled for several seconds (47 late pictures, 1156 dropped steps). This did not happen in the new runs, but three runs are too few to say that the change fixed it.

**Key presses**, tested with real X key events (`tools/keytest.sh`: xdotool `keydown`/`keyup` on the Xvfb window while recording with `-record`). The table gives the number of tics with the key held, over 8 tries:

| Press | old | new |
|---|---|---|
| 5 ms | 1 1 1 0 0 0 0 1 | 1 0 0 1 1 1 0 0 |
| 15 ms | 1 1 0 1 1 1 1 1 | 1 1 0 1 1 1 1 1 |
| 40 ms | 2 2 2 2 2 2 1 2 | 2 2 2 2 2 2 2 2 |

A press and its release that both fall between two step boundaries is reported to the same time step. By the spec's order (key down, then key up, then the command is built) it is not seen. This is how the original behaves, and it is kept. A 5 ms press lands in such a window about 5/28.6 of the time. The tries that show 0 come from xdotool's own timing, which stretches or shortens the presses by several ms. Any press that crosses a step boundary is seen, from the first step after it starts.

Checks:

- pictures of all 8 recordings: identical to the saved reference (`tools/shots.sh`, 4035 checksums)
- recordings: same end results (`tools/check_demos.sh`)
- colours handed to SDL: same for 398 of 398 pictures, in both environments and both scenes (`tools/colors.sh`)

### Step B: colours through a lookup table, written straight into the texture

Before, each picture was turned into a new RGB24 buffer with three lookups per pixel (palette, gamma), and SDL then copied it into the texture. Now:

- **Lookup table.** A table of 256 ready texture pixels is built when the palette or gamma changes, so each pixel costs one lookup.
- **Direct write.** The pixels go straight into the locked streaming texture.
- **Texture format.** The window's own pixel format is used if the renderer supports it, otherwise a 32-bit format without alpha, otherwise one with alpha, and RGB24 as the last resort. With matching formats, SDL's software renderer scales the texture without converting it.
- **No blending.** The texture is drawn without blending.

The first try used ARGB8888 first. SDL gives textures with alpha the blend mode BLEND by default, so `present` got 0.45 ms slower and ate most of the gain. The first set of measurements showed this.

Phase breakdown, dummy driver, demo2, 2 runs each, wall time per tic:

| | colours | texture update | present |
|---|---|---|---|
| old | 0.60 ms | 0.10 ms | 0.62 ms |
| new | — | 0.08 ms | 0.63 ms |

Medians of 3 runs, old and new taking turns. Times are in ms.

| Driver | Scene | CPU per tic old → new | ready old | ready new | late |
|---|---|---|---|---|---|
| dummy | warp 1 | 1.51 → 0.97 | 1.48 / 2.20 / 2.66 | 1.04 / 1.65 / 1.98 | 0/0/0 |
| dummy | demo2 | 1.56 → 1.13 | 1.55 / 2.45 / 5.54 | 1.14 / 1.49 / 2.23 | 0/0/0 |
| dummy | demo4 | 1.66 → 1.07 | 1.62 / 2.35 / 2.77 | 1.01 / 2.25 / 2.83 | 0/0/0 |
| Xvfb | warp 1 | 11.63 → 8.34 | 2.27 / 3.69 / 8.21 | 1.66 / 6.21 / 8.25 | 0/0/0 |
| Xvfb | demo2 | 10.52 → 9.73 | 2.32 / 3.93 / 7.45 | 1.87 / 4.66 / 7.77 | 0/0/0 |
| Xvfb | demo4 | 13.06 → 8.37 | 2.19 / 3.84 / 5.86 | 1.73 / 4.62 / 7.65 | 0/0/0 |

- **Dummy driver.** CPU per tic falls by 28–36 %. The median of ready falls by about 0.5 ms.
- **Xvfb, CPU and median.** CPU per tic and the median of ready also fall.
- **Xvfb, p99.** The p99 of ready is higher in all three Xvfb scenes, but the change cannot account for it. The work removed from the main thread is the same in every picture. In the same runs, the p99 of wake (which this change does not touch) also rose to 1.8 ms in one scene. So these tails come from the GL rasterizer's 30+ threads competing with other load on the shared machine. Step C deals with that.

Checks:

- pictures of all 8 recordings: identical to the reference
- recordings: same end results
- colours handed to SDL: same for all 398 pictures in both environments and both scenes. The hook is now in the texture write, so it also logs the one picture shown right after a melt ends, which the old hook skipped.

### Step C: SDL's software renderer instead of OpenGL drawn by the processor

Without a GPU, SDL still picks its OpenGL renderer. Mesa then draws it with llvmpipe on the processor: about 30 worker threads plus the GL window framebuffer. For a 320×200 picture scaled to 960×600, that cost 8–12 ms CPU per tic, about ten times the rest of the program.

The engine now checks after creating its renderer:

- Is the renderer OpenGL?
- Does the process have threads named `llvmpipe*` or `softpipe*`? Mesa names them that way, and there is no other way to ask without calling OpenGL directly, which would need `unsafe`.

If both are true, it closes the window and opens a new one before the first picture. The new window uses SDL's software renderer with `SDL_FRAMEBUFFER_ACCELERATION=0`. Without that hint, SDL's software renderer would still put its window framebuffer on OpenGL, and the llvmpipe threads would keep working.

The check is skipped when the user sets `SDL_RENDER_DRIVER`, `SDL_FRAMEBUFFER_ACCELERATION` or `DOOMRS_KEEP_GL`. With a real GPU, on macOS (no `/proc`, Metal renderer) and with any non-GL renderer, nothing changes.

Mesa keeps its idle llvmpipe threads alive after the GL renderer is closed. They use no CPU, as the per-thread figures show.

Xvfb, medians of 3 runs, old and new taking turns. Times are in ms.

| Scene | CPU per tic old → new | ready old | ready new | late |
|---|---|---|---|---|
| warp 1 | 12.51 → 1.08 | 1.66 / 2.86 / 4.54 | 1.35 / 2.10 / 5.31 | 0/0/0 |
| demo2 | 9.00 → 1.23 | 1.83 / 5.80 / 7.21 | 1.47 / 2.02 / 4.55 | 0/0/0 |
| demo4 | 8.30 → 1.03 | 2.10 / 5.72 / 10.51 | 1.31 / 2.50 / 5.52 | 0/0/0 |

- **CPU.** CPU per tic falls by 88–91 %.
- **The X server.** Its own CPU time (from `/proc/<pid>/stat`, 2 runs each) is 0.40–0.45 ms per tic with either renderer.
- **p99 and median of ready.** The p99 falls by 0.8–3.8 ms. The median falls by 0.3–0.8 ms.
- **Worst of ready.** It rose in warp 1. In the same runs, the worst of wake rose to 3.3 ms, so it was the machine.

**What is shown.** Window contents were captured with `import` under Xvfb at the same moments.

- **Default 960×600 window (exact 3× scale):** byte-identical with both renderers.
- **Resized 1037×701 window:** 509 of 727,000 pixels differ. GL and SDL's software scaler round the nearest source pixel differently in one window column (and in one small block). The pictures handed to SDL are the same in both cases. Only SDL's scaling to odd window sizes differs.

**Not covered.**

- `LP_NUM_THREADS=0`: llvmpipe then has no worker threads to recognise (about 5 ms CPU per tic).
- softpipe without threads.
- Software Vulkan (lavapipe) under SDL3 / sdl2-compat.

Checks:

- pictures of all 8 recordings: identical to the reference
- recordings: same end results
- colours handed to SDL: same for 399 of 399 pictures, in both environments and both scenes

### Step D: no clearing when the picture covers the whole window

`present` used to clear the whole window before copying the scaled picture into it. The clear is only needed for the black bars that appear when the window's shape differs from 320:200. Now the window is cleared only in that case, checked by `w·200 = h·320` with integer arithmetic, which is also when SDL's letterboxing leaves no bars. Window captures under Xvfb at 960×600 and resized to 1100×640 (with bars) are byte-identical to before.

Medians of 3 runs, old and new taking turns. Times are in ms.

| Driver | Scene | CPU per tic old → new | ready old | ready new | late |
|---|---|---|---|---|---|
| dummy | warp 1 | 0.99 → 0.89 | 1.02 / 1.62 / 2.53 | 0.93 / 1.61 / 2.32 | 0/0/0 |
| dummy | demo2 | 1.13 → 1.03 | 1.14 / 2.09 / 3.71 | 1.06 / 1.85 / 2.05 | 0/0/0 |
| dummy | demo4 | 1.05 → 0.96 | 1.01 / 1.72 / 2.23 | 0.89 / 1.63 / 2.84 | 0/0/0 |
| Xvfb | warp 1 | 1.08 → 0.99 | 1.30 / 2.02 / 3.61 | 1.19 / 1.96 / 2.38 | 1/0/0 → 0/0/0 |
| Xvfb | demo2 | 1.32 → 1.14 | 1.49 / 2.32 / 2.92 | 1.34 / 2.09 / 2.41 | 0/0/0 |
| Xvfb | demo4 | 1.16 → 1.03 | 1.30 / 2.07 / 2.76 | 1.21 / 2.04 / 2.29 | 0/0/0 |

- **CPU.** CPU per tic falls by 8–14 %.
- **Median of ready.** It falls by 7–12 %.
- **p99 of ready.** It is lower in all six cases.
- **The old late picture.** It was in a run where wake was also late, so it came from the machine.

Checks:

- pictures of all 8 recordings: identical to the reference
- recordings: same end results
- colours handed to SDL: same for 399 of 399 pictures

### Ideas measured and not kept

Each was measured against step D, with the variants taking turns.

- **E: feeding the sound queue after the picture, not before drawing.** The phase timers showed about 0.1 ms less ready time. Without the timers, over 3 runs × 6 scenes, the median of ready changed by 0–4 %, the p99 by −3 to +1 %, and CPU not at all. The gain was smaller than the noise, so it was not kept.
- **F: one plain sleep per tic on X11** instead of an event wait for the whole milliseconds plus a sleep for the remainder. Over 4 runs each on Xvfb, the median CPU per tic was 0.92 against 0.97 ms, but the single runs overlap completely (0.88–1.00 against 0.90–1.01). It would also lose the arrival time of key presses, which step A uses. Not kept.
- **G: writing the texture 8 pixels at a time** through a 32-byte block. The texture update took 0.078 ms per tic both ways (3 runs each). Not kept.

That was three ideas in a row below 3 %, so the work stopped here.

**Where the rest goes.** I listed the 12 slowest pictures of a 700-tic run (demo2 and demo4, dummy driver):

- None of them was a level start, a melt or a group of tics. They are the views with the most to draw (demo2 tics 214–221, for example), 0.5–0.9 ms above the median.
- What is left per tic (dummy driver, wall time):
  - game drawing, about 0.43 ms (made faster in the previous task)
  - SDL's scaled copy in `present`, about 0.5 ms
  - the tics, about 0.1 ms
  - the texture write and the sound mixing, about 0.08 ms each
- The level start (`load_ms`, 1–2.5 ms, loading plus the first picture) is already far below a tic, so priority 4 needed no work.
- Splitting the drawing across threads would only cut the 0.43 ms part. `present` must stay on the thread that owns the window. That was not tried.

### Result

Original version (before step A) against the final version. Medians of 3 runs, the two taking turns. Times are in ms.

| Driver | Scene | CPU per tic | ready median / p99 / worst | wake median / p99 / worst | load |
|---|---|---|---|---|---|
| dummy | warp 1 | 1.40 → 0.88 | 2.17 / 3.45 / 4.62 → 0.93 / 1.52 / 3.78 | 1.03 / 2.06 / 2.88 → 0.08 / 0.36 / 2.45 | 1.38 → 1.31 |
| dummy | demo2 | 1.72 → 1.09 | 2.45 / 4.42 / 8.58 → 1.09 / 1.59 / 1.95 | 1.09 / 2.05 / 4.62 → 0.09 / 0.10 / 0.12 | 1.96 → 2.00 |
| dummy | demo4 | 1.71 → 1.01 | 2.41 / 3.58 / 3.87 → 0.98 / 1.43 / 1.97 | 1.03 / 2.04 / 2.08 → 0.09 / 0.10 / 0.15 | 1.86 → 2.00 |
| Xvfb | warp 1 | 11.63 → 1.02 | 2.91 / 5.57 / 10.12 → 1.23 / 1.93 / 1.98 | 1.03 / 2.04 / 4.20 → 0.07 / 0.09 / 0.11 | 1.09 → 0.96 |
| Xvfb | demo2 | 9.83 → 1.15 | 2.90 / 4.37 / 8.28 → 1.34 / 2.26 / 2.52 | 0.99 / 2.04 / 2.05 → 0.07 / 0.09 / 0.54 | 2.84 → 1.73 |
| Xvfb | demo4 | 8.51 → 0.93 | 2.99 / 4.81 / 12.38 → 1.22 / 1.89 / 4.56 | 1.02 / 2.05 / 2.08 → 0.07 / 0.08 / 2.95 | 1.91 → 2.48 |

- No picture was late, no tics ran together, and no time step was dropped in these runs.
- The p99 of ready fell to about 40 % of what it was. CPU per tic fell by 37–41 % on the dummy driver and by 89–91 % under Xvfb.
- The level start times are the same within the noise.
- The Xvfb server itself used about 0.4 ms per tic, with both versions.

**Keys with the final version** (8 presses each, number of tics the key was held):

| Press | Tics held |
|---|---|
| 5 ms | 0 1 1 1 0 0 1 1 |
| 15 ms | 1 1 1 1 1 1 1 1 |
| 40 ms | 2 2 2 2 2 2 2 2 |

A 5 ms press can still fall entirely between two step boundaries, and then it is not seen, as the spec says (see step A).

**`-timedemo`.** All 8 recordings with drawing, CPU user + sys, 3 rounds, taking turns with the build from before this work:

| Round | before | after |
|---|---|---|
| 1 | 4.64 s | 4.50 s |
| 2 | 4.61 s | 4.56 s |
| 3 | 4.66 s | 4.53 s |

It is not slower. The engine and drawing code are unchanged; the difference is noise.

### What could not be tested

- **macOS.** No Mac was available. The code avoids anything Linux-only on that path:
  - The check for a software rasterizer reads `/proc` and is skipped when it is missing.
  - The event wait is used with `cocoa` as with `x11`.
  - `-livestats` prints `cpu_ms_per_tic n/a` there.
- **A real GPU.** Only Mesa's llvmpipe (under Xvfb) and SDL's dummy driver were available. With a GPU, the GL renderer is kept, and steps A, B and D apply unchanged. The clear-only-with-bars rule of D is also safe for GL, because the picture overwrites every pixel when there are no bars.
- **sdl2-compat.** It is not installed (only classic SDL 2.32.10 and a bare libSDL3). The hints used (`SDL_FRAMEBUFFER_ACCELERATION`, render driver `software`) also exist under SDL3. Two cases are not recognised as software drawing: SDL3 choosing Vulkan on lavapipe, and llvmpipe with `LP_NUM_THREADS=0`.
- **Wayland and real sound output.** Neither is present on this machine. The dummy audio driver was used throughout.
- **Real displays with vsync.** Neither Xvfb nor the dummy driver waits for the screen, so `present` never blocked in these tests.
