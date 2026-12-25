# Paint Recipe — report

Paint Recipe (`doom-rs`) is a Rust engine for the Paint variant of the doom-spec game. It also includes the Views variant and the base game of spec/01–16. It uses one crate, `sdl2` 0.37 (feature `raw-window-handle`), and only in the window layer.

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad            # third person (view 1), the variant default
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -view 2 -warp 1 1
```

## Layout

| Part | Path | Depends on |
|---|---|---|
| Game: rules, thinkers, demos, saves, DEHACKED, paint rules | `src/game/` | nothing (std only) |
| Drawing: views 0–3, paint look, known squares | `src/render/` | `game` |
| Screen UI: status bar, paint HUD, menus, automap, intermission, finale, wipe | `src/ui/` | `game` |
| Engine glue: command building, 35 Hz ticking, scripted input, screenshots, settings | `src/engine.rs`, `src/cmd.rs`, `src/settings.rs` | `game`, `render`, `ui` |
| Window, keyboard/mouse, audio mixer | `src/platform.rs` | SDL2 (the only file that does) |
| Tests and tools | `tests/run_tests.sh`, `tests/input_script.txt`, `tools/make_testwad.py` | |

None of `game`, `render`, `ui` or `engine` uses SDL2. A browser build would only need another `platform.rs`. With `-nowindow`, `-nodraw` or `-timedemo` the program runs headless.

## What is implemented

**Game (spec 01–16, with VARIANT.md on top)**
- Fixed-point math, angles, both random generators and the order of thinkers. All monsters, weapons, items and sector movers (doors, lifts, floors, ceilings, crushers, stairs, donuts, lights, teleports, switches, animations, scrollers).
- Level start, exits, secret exits, intermission, the finale text and cast, and the shareware/registered/commercial identification of ch16.
- Coop and deathmatch logic (`-dup` and the player count in recordings), cheats, `-turbo`, `-skill`, `-episode`, `-warp`, `-loadgame`.
- Recordings: `-record`, `-maxdemo`, `-playdemo`, `-timedemo` (prints `timed N gametics in M realtics`), and the title loop with DEMO1–4.
- Saved games in the ch12 format, plus a `PAINT1` block before the end marker. It holds every square, the counters, meters, countdown and held-use numbers. Wall splats are not saved (§8).
- DEHACKED subset of ch15: the `DEHACKED` lump is applied when the game file has a `FREEDOOM` lump (ch15 §1); `-nodeh` skips it.
- **Paint (VARIANT.md):**
  - squares with the exact inside test, and splats with exact crossing tests
  - every splat of the weapon table, including drips, the roller, the storm rays and barrels
  - the tank and its refills; the empty tank and `noway`
  - the storm meter and points, `STORM READY`, and the BFG ownership rule with the forced switch after firing
  - surrender (pain state with duration −1, flags, credit, drop, boss rules)
  - monsters painting back, and slow steps on your paint
  - moving on paint: push factors 5/4, 7/4 and 1/2, damage on theirs, diving, healing, being hidden, and two-step fast movement to the west and south
  - being covered: protection counter, splats, return to the start, the deathmatch start choice, and the times-covered count
  - extra bodies that can't be hurt
  - winning by countdown or by held use, and giving up
- The option `-novariant` switches the paint rules off, to play the vanilla IWAD recordings. It is a test aid; the variant is always on otherwise.

**Views (VARIANT-views.md, with the paint look of §7)**
- View 0: classic first person at 320×200 (diving lowers the eye to 12 units over 8 tics and hides the weapon).
- View 1: third person.
- View 2: isometric.
- View 3: from above.
- Views 1–3 draw the level at 640×400, with the 320×200 UI doubled on top. They support zoom keys, the pointer cross with mouse aiming, and screen-direction movement in views 2 and 3, as well as known squares and the line memory for the automap.
- `-view N` chooses the start view, and Backspace switches views in play.
- **Paint look:**
  - Floors: lightness follows the flat, the middle of the range lands on 214/198, wavy edges move by up to 6 units in a fixed pattern, wet spots, and paint on liquids too.
  - Wall splats: ragged, as wide as the floor splat but at most 64, with 2–3 drips. They stay on moving parts such as doors, and the newest 512 are kept.
  - Monsters: orange blotches for the share of health that is missing; surrendered monsters are fully orange with a waving white flag 14 px wide.
  - Shots, puffs and blood: orange for yours, blue for theirs. Gore decorations are hidden.
  - Diving: a bulge with a wake.
  - Covered: blue splashes that run off within 35 tics, and the blue palette.
  - Automap: painted squares that the player knows are filled in.
- HUD at the upper right with `PAINT`, `LEFT` and `STORM`. The status bar shows the tank for every weapon. The intermission has a `PAINTED` row. `ALL CLEAR` / `HOLD USE TO LEAVE` is shown during the countdown.

**Window (SDL2)**
- The window is titled "Paint Recipe", is 1280×800, and has a logical size of 640×400.
- Keyboard and mouse use the ch01 command builder. Dive is `c` and the right mouse button, set by `key_dive` and `mouseb_dive`. The default config is saved on quit.
- Menus, automap, save and load (F2/F3 and the menus), quick save and quick load, gamma (F11), help, the melt wipe, and the quit messages all work.
- Steady 35 tics/s with at most 3 commands waiting. No tics run during the melt.

**Sound effects (spec 11)**
- Channels, priorities, distance and separation, origins, and the face/display effects of sounds are modelled in the game. This works without an audio device.
- An SDL audio callback mixes the DMX lumps.
- `slop` and monster death sounds are never played, as §7 requires.
- Music is not played.

## How it was tested

`tests/run_tests.sh [-remake]` makes and checks the recordings:

1. **Own recordings that reach every paint rule.** A built-in bot (`-bot`, with modes for hunting, painting, giving up, diving and not using) plays and records six games:
   - three on a test WAD built by `tools/make_testwad.py` (MAP01: a room to win; MAP02: deaf monsters and the storm; MAP03: a dark room with many monsters and a BFG pickup), plus a nightmare run
   - Freedoom E1M1
   - Freedoom 2 MAP01

   With `-paintstats` the game counts every paint rule it carries out. Each recording is played back and must end with exactly the same counts and state as the recorded run. All six match. Together the recordings reach:
   - splats, squares and the slow monster step
   - yours/diving and theirs pushes
   - damage from theirs, dive healing and dive tics
   - an empty tank with `noway`
   - storm points, storm ready, storm fired, and a BFG pickup
   - surrender
   - covered
   - giving up
   - winning by countdown and winning by held use
   - the all clear

   The one rule no recording reaches is "a new monster stops the countdown". It needs a monster spawned during the countdown; its code path was checked by reading.
2. **IWAD recordings.** The vanilla recordings DEMO1–4 of both Freedoom IWADs are played with `-timedemo … -novariant`. All eight play to their end without error (for example `timed 7117 gametics` for freedoom1 DEMO1). See "Open points" on sync.
3. **Scripted input** (`-script tests/input_script.txt`) drives the real engine and window path. It covers the menu, a new game, firing, diving, every view, mouse aiming, the automap, save with F2, load with F3, and quit with F10. Save/load was also checked by comparing the level clock and the state after loading. The SDL loop was run with `SDL_VIDEODRIVER=dummy`.
4. **Pictures.** Scripts with `shot`, `view`, `hurt` and `splat` actions wrote PNG screenshots (`-shotdir`) of many moments in all four views:
   - near and far painted floors and edges
   - wall and door splats
   - partly covered and surrendered monsters with flags
   - diving, and being covered (blue splashes and palette)
   - your shots and theirs, and dark rooms
   - the HUD texts, `ALL CLEAR`, `STORM READY`, the menus, the automap, and the intermission with `PAINTED`

   I looked at each one. These changes came from the review:
   - more contrast in wall paint, and shorter drips
   - screenshots no longer catch melt frames
   - the pointer cross in views 2 and 3

## Speed of each view

Release build. Each run was 2000 frames of game, drawing, UI and known-square updates, headless (`-drawall`), on one core of this machine.

| View | Freedoom E1M1 | Freedoom 2 MAP04 | Frames/s (E1M1) |
|---|---|---|---|
| 0 first person (320×200) | 8.33 s | 4.48 s | ~240 |
| 1 third person (640×400) | 10.11 s | 6.26 s | ~200 |
| 2 isometric (640×400) | 23.55 s | 18.76 s | ~85 |
| 3 from above (640×400) | 20.59 s | 14.93 s | ~97 |

Every view is well above the 35 frames/s the game needs. On the same machine, drawing alone ran at about 3900 (view 0), 910 (view 1), 280 (view 2) and 365 (view 3) frames/s.

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §4.2 | A lost soul's charge "that hits anything", including a wall: where is the splat? | When the charge is blocked by a wall, the splat is theirs, radius 32, at the soul's place. |
| VARIANT §7 Sound / ch14 cast | Monster death sounds in the cast of the finale. | Not played, because the rule says "never". |
| VARIANT §7 Intermission | "After the secrets": before or after the times? | The `PAINTED` row counts up after secrets and before the times. It is placed below the secrets row. |
| VARIANT §7 Covered | Strength of the blue palette. | Blue palette k uses the same strength as red palette k (k = 1..8), computed by tinting toward blue 192–207 with the same ratio as the red palettes. Damage of 1000 gives a strong blue. |
| VARIANT intro / Views §1 | Default view. | 1 (third person) unless `-view` is given. |
| VARIANT §6 | When is a player "covered"? | When the health after step 4 of ch07 §6.2 is exactly 0. Health is clamped there, so this is "≤ 0". |
| VARIANT §3.3 / ch15 | `idfa` / `idkfa` with the tank. | They fill the tank to its maximum and set the storm meter to 100, since the BFG counts as owned only at 100. |
| ch12 / VARIANT §8 | Where the paint data goes in a saved game. | A `PAINT1` block right before the end marker 0x1D. |
| ch01 §2.5 | The menu's save path. | Saving from the menu is sent as a special command (sendsave), as in the original. |
| ch11 / spec 13 | Music. | Not implemented (MUS/OPL synthesis is out of scope). `change_music` keeps the state, so menus and saved games behave. |
| VARIANT §7 Look | Which decorations "show blood or flesh". | Hidden: the heart column (87), types 101–125 except 115/122/123, and 128–136. |
| VARIANT §7 Look | Who counts as "players" for blue blood. | Blood spawned within radius + 12 of a player body is blue. Other blood is orange. |
| VARIANT §7 Walls | Splats on two-sided lines. | They go on upper and lower parts as hit. They go on the middle part only when it has a masked texture. |
| Views §4 | Known squares after the level clock jumps (loading a game). | The known set is cleared and builds up again. |
| Views §2–6 | Depth order of objects against walls in views 2 and 3. | A small depth bias toward the viewer. Objects in narrow sectors are drawn over the floor. |
| Views §4 | Visibility resolution. | A table of 8192 directions. |
| Views §5/6 | Aiming mark precision. | Computed in floats. It only draws; aiming in the game uses the spec's integer math. |
| ch10 / UI | The status bar in views 1–3. | Redrawn in full every frame. |
| ch01 chat | Multiplayer chat. | Minimal: there is no network play, so chat input is only shown locally. |
| VARIANT §3.3 | A BFG in hand with less than 100 and no next weapon. | Handled before ch07 §2.3 step 3 as written. The forced choice ignores ammo, so the fist always qualifies. |

## Open points

- There is no reference output for the vanilla IWAD recordings, so sync can't be proven. A separate review of the game code against chapters 02–08 and the data tables found no difference. Playback traces also support sync: shots mostly hit, use presses land on doors and switches, and in the single-player demos the recorded input stops for good 12–18 tics after the player dies. That suggests the original player died at that same point too.
- Music is not played.
- Network play is not implemented beyond what recordings with several players need.
