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
