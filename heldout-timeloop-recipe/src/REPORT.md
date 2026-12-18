# Loopwright — report

Loopwright (binary `doom-rs`) is an engine for the **time-loop variant** of Freedoom, written in Rust from `~/spec`
(chapters 00–16 plus `VARIANT.md`, which wins where they differ). It uses only the vendored `sdl2` crate. About 21,500 lines.

```
cargo build --release
./target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad     # or freedoom2.wad
tests/run_checks.sh                                            # headless checks of the variant rules
```

## 1. Layout

| Part | Where | Depends on SDL2 |
|---|---|---|
| Game logic (simulation, flow, time loop, saves, demos, cheats, input → commands, sound channel logic, menu/automap/status/intermission/finale *state*) | `src/game/` | no |
| 3D view (chapter 09) | `src/render/` | no |
| Everything else drawn on screen (status bar, HUD, LOOP text, automap, menus, intermission, finale, melt) | `src/screen/` | no |
| Data: WAD, generated tables, DEHACKED, PNG writer, settings file | `src/wad.rs`, `src/tables.rs` (from `tools/gen_tables.py`), `src/info.rs`, `src/png.rs`, `src/config.rs` | no |
| Window, keyboard/mouse, 35 Hz timing, sound mixing | `src/platform.rs` | **only this file** |
| Startup / command line | `src/app.rs`, `src/main.rs` | no |

The game talks to the platform only through `Event`s going in, and a `SoundEvent` list plus a 320×200 indexed framebuffer going out.

## 2. What is implemented

**Game (priority 1).**
- **Startup:**
  - Finding the IWAD, Doom 1 / Ultimate / Doom II detection (chapter 16), `-file`, response files.
  - `-skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -timer -avg -turbo -dup -maxdemo -shorttics -savedir -config -loadgame -nodraw -nosound -nodeh`.
- **Simulation:**
  - Objects and thinkers, the full state machine, movement and collision, sight.
  - Every monster action, weapons, items, damage.
  - Every line and sector special: doors, floors, stairs, donuts, ceilings, plats, lights, teleports, switches, animations.
  - Respawn and deathmatch rules, version-dependent behaviour.
- **Flow:** the game loop of chapter 01: pending changes, completion, intermission, finale, title loop, par times.
- **Demos:**
  - `-playdemo`, `-timedemo` (prints the timing result), and `-record`, which also works with `-warp`.
  - The `q` key ends playback.
- **Saved games:** chapter 12, plus the variant's loop part.
- **Cheats:** all of chapter 01 §9, including `idmus` and `idclev`.
- **DEHACKED subset (chapter 15):** applied automatically for Freedoom (the `FREEDOOM` lump), unless `-nodeh` is given.
- **Time-loop variant, every rule:**
  - Loop values and entry values.
  - End of a loop by time (kept) or by death (dropped).
  - New-loop restart, with the game sequence reset to the start position.
  - Loop length *L* from par times, including episode 4 using the Doom II pars, and 2100 for MAP33 and later.
  - Ghost bodies at player 0's start, ghost commands replayed from the stored lists, turn rounding.
  - Ghosts never reborn.
  - Players don't hinder each other in walking, teleport, aiming and shots, missiles and damage.
  - Ghost item marks.
  - Ghost exits and secrets ignored; ghost kills credit player 0; the last boss counts whoever kills it.
  - Completion clears the ghosts; the intermission shows the total time of all loops.
  - LOOP text with blink and warning beeps.
  - Ghost arrows on the automap.
  - Recordings hold only player 0.
  - The saved-game loop part, with marks at object offset 120.

**Pictures (priority 2):**
- **3D view:**
  - Walls, floors, ceilings, sky; objects with all rotations; walls with holes; weapon sprites.
  - Shadow (fuzz) drawing, player colors (ghosts gray, brown, red).
  - Light levels, light visor and invulnerability colormaps.
  - View sizes 3–11, high and low detail.
- **Screen:**
  - Border, status bar with face, keys and arms, HUD messages, and the variant's LOOP text.
  - Automap with marks, grid, follow, zoom, `iddt` and ghost arrows.
  - Every menu, including the save-name entry and the quit question.
  - Intermission, finale text, end pictures, cast call.
  - Pause sign and screen melt.

**Window (priority 3):**
- **Display:** an SDL2 window (960×720, resizable) showing the 320×200 picture with PLAYPAL and the gamma table.
- **Controls:** keyboard and mouse (relative mode, grabbed only while a level runs without the menu).
- **Timing:** the 35 Hz time-step loop of chapter 01 §3.5:
  - at most 3 commands wait;
  - the menu ticks once per step;
  - sounds are updated after each group of tics;
  - no tics run during a melt;
  - `-timedemo` runs one tic per picture.
- **Other:**
  - Screenshots (F1 with `-devparm`, as chapter 10 says) are saved as `doomNN.png` in the current folder.
  - The settings file `default.cfg` (`~/.config/loopwright/`, or `-config`) is read at start and written at quit.
  - A recording in progress is finished at quit.
  - Closing the window goes through the menu's quit rules.

**Sound (priority 4):**
- **Channel logic (in the game):** priorities, distance, direction, display draws, pitch, and channels freed when a sound ends.
- **Mixer (`platform.rs`):**
  - Decodes the `DS` lumps, skipping the first and last 16 samples; invalid lumps are silent.
  - left = (254−sep)·vol/127 and right = sep·vol/127, played at ÷255 of full scale.
  - Output at 44100 Hz stereo, with resampling by the sound's own rate and the pitch.

**Not implemented:** music. The music *state* is tracked (`S_ChangeMusic` rules, pause), but the `D_` lumps aren't synthesized,
so no music plays. ENDOOM isn't shown, which chapter 01 §7.1 allows.

## 3. How it was tested

There are no reference engines, pictures or recordings, so the checks are self-consistency, the rules of the spec and looking at pictures.

1. **Headless script runner.** `doom-rs -iwad … -nodraw -script file` runs the game without a window. Script lines are `<gametic> <word…>`:
   - Commands: `cmd forward side turn buttons`, `press`, `key`, `type`.
   - Saves: `save`, `load`, `loadnow`.
   - Inspection: `dump`, `find`, `items`, `sector`, `info`, `sounds`.
   - Test hooks: `teleport x y [player]`, `angle`, `use player line`, `cross`, `hurt a b dmg`, `killp`, `ghostkill`, `exit`.
   - Pictures: `shot file.png` draws a full picture exactly as the window would.
2. **`tests/run_checks.sh`.** All 21 checks pass:
   - New loop exactly at L, with ghost 1 in the game; the ghost replays loop 1 to the same position and the same game-sequence index.
   - Players don't damage each other, in either direction.
   - A ghost using the exit switch (line 407 on E1M1) does nothing; a ghost in secret sector 52 leaves it secret and uncounted.
   - A ghost's kill raises player 0's kills and not its own.
   - Death drops the loop: loop 3 still has only slot 1; total time = 2100 + 61.
   - The intermission time is total + level clock (2161 + 39 = 2200), with only player 0 in the game.
   - Ghost item marks:
     - the ghost gets the health bonus (101%);
     - the item stays with mark 1;
     - the ghost touching it again does nothing;
     - player 0 then gets the item and the item count.
   - `swtchn` plays at level clock 1925, 1960, 1995, 2030 and 2065.
   - A 4400-tic **recording** made with `-record` over 3 loops (2 ghosts) plays back with `-playdemo` to an identical state at every check point. Its header has only player 0 in the game.
   - **Saved games:** saving in loop 2 with a ghost, loading and saving again gives a byte-identical file. Loading in loop 2 and continuing into loop 3 gives exactly the same state as never loading.
   - DEHACKED: the Freedoom changes of chapter 15 §6 (states 47/48, bright fire frames, `idclip`, texts) apply, and `-nodeh` removes them.
3. **Robustness.**
   - Every map of freedoom1 (E1–E4 M1–M9) and freedoom2 (MAP01–32) was run for 4500 tics with scripted moving and firing, through several loops, both kinds of loop end and ghost slots wrapping. Nothing crashed.
   - All built-in demos of both IWADs play to the end in `-timedemo -nodraw` and in the renderer test.
4. **Loop lengths printed:** E1M1 2100, E1M9 2870, E4M1/E4M2/E4M9 2100, MAP09 4725, MAP17 7350, MAP30 3150. freedoom2 has no MAP33, so that rule wasn't exercised.
5. **Pictures.** These were looked at:
   - `-rendertest` (every view size and detail level, rotations, player colors, spots on many maps, demo frames).
   - `-screentest` (title, menus, melt, status bar states, messages, automap, LOOP text blinking, intermission, finale, cast).
   - `tests/scripts/variant_pictures.txt` (blink on and off, loop 3 with a gray and a brown ghost in view, automap, intermission showing 2:01 for 3 loops).
   - Freedoom1 DEMO2 every 700 tics, which shows sensible play.
6. **Window, scripted.** `-winscript file` feeds timed key and mouse events into the real SDL loop and saves shots. The test (`tests/scripts/window_menu.txt`, run under `xvfb-run`) covers:
   - title → Esc → New Game → episode → skill → melt → walking and turning → firing → automap (Tab);
   - F2 save with a typed name ("game saved."), Pause, F10 quit question → `y`, then the delayed quit and the settings file written.
   - **Timing:** 487 pictures for 488 tics, with 2 frames over 60 ms (both at startup).
7. **Sound.** Run with SDL's disk audio driver; firing the pistol puts the expected samples into the output (peak ≈ 8200 at volume 64, center).

## 4. Ambiguities and contradictions, and what I decided

| Where | Issue | Decision |
|---|---|---|
| VARIANT §5 | "Last 10 seconds (level clock 1750 or more)" and beeps at 1925…2065 are only right for L = 2100, but L varies from 2100 to 7350. | Taken relative to L: the text blinks from L−350, and beeps play at L−175, L−140, L−105, L−70 and L−35. This is identical to the text for L = 2100. |
| VARIANT §2.4 | Two sections are numbered §2.4 ("A new loop" and "Length of a loop"). | Each reference to §2.4 is read by context: *L* refers to "Length of a loop", and "new loop" to the other. |
| VARIANT §2.3 vs ch01 §5.1 | Death replaces reloading; nothing is said about a ghost waiting to be reborn. | Only player 0 triggers "new loop, dropped". Ghosts never wait to be reborn (§3.3), and use does nothing for them. |
| VARIANT §7 / ch12 | Vanilla recordings (the Freedoom `DEMOn` lumps) don't contain loops, but the variant "always applies". | Playback runs the time loop too. Built-in demos therefore leave the original path after the first loop ends (60 s on E1M1). This is expected, since the variant changes the game state. |
| ch12 §5.1 vs §5.2 | An empty weapon sprite state is described as −1 in one place and written as 0 in the other. | Written as 0; when loading, both 0 and −1 mean "none". |
| ch01 §2.5 / VARIANT §1 | Turn rounding while the loop works also applies with `-shorttics` and while recording. | One rounding path with a carried remainder (`turn_carry`), used whenever the loop is active, a recording is made, or `-shorttics` is given. |
| ch09 §3.1 | Angle of a screen column before or after limiting. | Taken before limiting, so that column 0's angle is the stated `0x20080000`. |
| ch09 §12.1 | Shadow drawing in low detail. | Both screen columns are drawn and share one pattern step, as the spec says. |
| ch09 §7 / §10 | A texture column with no patch; reading past put-together columns. | The first put-together column is used. Reads past the end give 0, and reading stops at the real end. |
| ch09 §15 | Writes outside the screen, and a floor run outside the view. | Skipped (no crash); no fatal error, because none is listed. |
| ch10 §0.5 | Restoring the message rows. | Restored before every level picture; the visible result is the same as only restoring when the line changed. |
| ch10 §3.2 | "A key with code 0" when the automap closes. | Sent on every close. |
| ch10 §4.2 | Mouse and joystick in menus. | Counted only while the menu is open; the 5- and 15-tic waits counted in menu ticks; joystick fire and use taken from the settings. |
| ch10 §4.3 | Quit delay of "about 1.5 s". | 53 time steps. |
| ch10 §4.6 | "Ultimate or later" for the help pages. | Ultimate, Final, Final2, Chex. |
| ch10 patches | A patch that doesn't fit on the screen. | Clipped, not fatal. |
| ch11 §6.2 | "÷255 of full scale". | A sample's offset from 128 × 256 × side ÷ 255; sums clipped to 16 bits. |

Test-only options that aren't in the spec: `-notimeloop` (plain-Doom behaviour, used to compare with vanilla demos), `-trace`, `-script`,
`-winscript`, `-rendertest`, `-screentest`, `-headless`.

## 5. How the game plays

You start a level as usual, but a `LOOP 1  1:00` counter sits in the top right of the view. When it runs out, the screen melts and the
level starts over. Your health, weapons and ammo go back to what you entered with, and so do the monsters and the random numbers.
Beside you now stands a gray marine who repeats exactly what you did last loop. The next loop adds a brown one, then a red one. After
that the oldest recording is replaced.

Because the ghosts replay *commands*, not results, they act out your plan only as long as the world matches. Kill a monster they
were shooting at and they waste their shots. Open a door earlier and they may take another route. Ghosts can't hurt you and you
can't hurt them; you walk through each other. Monsters fight all of you, so a ghost walking ahead draws fire and soaks up damage.
Ghosts collect copies of items without using them up, can't exit or take secrets, and their kills count for you.

Dying doesn't cost a life. The loop simply restarts without recording the failed attempt, so a bad run is simply forgotten. The
practical strategy:
1. Spend early loops clearing paths, killing dangerous monsters or soaking damage.
2. On a later loop, let your three earlier selves do the fighting while you run for the exit.
3. Reach the exit before the last 10 seconds, when the counter blinks and beeps, run out.

The intermission shows the time of all loops together, so fewer loops is the better score. Small maps give 60 s per loop, and big
Doom II maps up to 210 s.
