# Crosscut — report

Crosscut is a Rust engine for the Freedoom game files that implements chapters 00–16 of `~/spec/spec` with the
side-scroller variant of `~/spec/VARIANT.md`. The binary is `doom-rs`:

```
cargo build --release
./target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad          # window, title loop
./target/release/doom-rs -iwad freedoom2.wad -warp 3 -skill 3        # straight into MAP03
./target/release/doom-rs -iwad freedoom1.wad -playdemo mydemo        # also -timedemo, -record, -loadgame n
```

Only the crate `sdl2 =0.37.0` from the vendored list is used, and only in `src/window.rs`. Everything else
(game, pictures, status bar, menus, command building, settings) is SDL-free and is also run without a window
(`-headless`).

## 1. What is implemented

| Part | Where | State |
|---|---|---|
| Fixed point, angles, tables, both random sequences | `fixed.rs`, `data/` (tables generated from `~/spec/data/*.json` by `tools/gen_tables.py`) | complete |
| WAD, pictures, textures, flats, sprites, sounds, `-file` | `wad.rs`, `game/res.rs`, `game/level.rs` | complete |
| Objects, thinkers, movement, collision, sight, monsters, weapons, items, damage, sectors and specials, movers, teleports | `game/*.rs` | complete for Doom 1.9 (Freedoom 2) and Ultimate Doom (Freedoom 1) |
| DEHACKED (the subset of chapter 15, `FREEDOOM`/`-file` patches, `-nodeh`) | `game/dehacked.rs` | complete |
| Game flow, title loop, intermission data, finale data, cheats, pause, save buttons | `game/flow.rs`, `game/cheat.rs` | complete |
| Recordings `-record`, `-playdemo`, `-timedemo`, `-maxdemo`, key `q`, version 111 | `game/flow.rs` | complete |
| Saved games with `version 111` and the route block (VARIANT §8) | `game/save.rs` | complete |
| **Variant**: routes (§1), route move, jumping, facing, slowing, pushes, teleports, exits at the route end (§2), using (§3), shooting at the target (§4), keycards, controls (§6), recordings and saves (§8) | `game/route.rs`, `game/user.rs`, `game/weapon.rs`, `game/spec.rs`, `ui/input.rs` | complete |
| The side picture (VARIANT §7): cut, back walls, flats, sky, objects, shadows, player colors, target mark, route bar, camera | `render/mod.rs` | complete |
| Automap marks of chapter 09 §5.1 (tree walk, closed columns, 256 stretches) | `render/seen.rs` | complete |
| Status bar, face, palettes, messages, automap with the route line, menus, notes, questions, help pages, function keys, intermission, finale text, end pictures, bunny scroll, cast, melt | `ui/*.rs` | complete (no chat, see §3) |
| Settings file `default.cfg` (or `-config`) | `ui/settings.rs` | complete |
| Window, keyboard, mouse, 35 tics per second (chapter 01 §3.5), sound effects with volume and stereo separation | `window.rs` | complete; no music, no joystick |
| Map changes for the side view | `game/fixmaps.rs`, `game/route.rs` | 23 maps, see §5 |

Test-only options (they don't change the game unless named): `-headless`, `-maxtics n`, `-autoplay` (a simple
bot), `-testgod`, `-testexit`, `-script file`, `-shots dir -shotevery n` (PPM pictures), `-statehash`,
`-saveat n`, `-resave`, `-selftest`, `-routeinfo`, `-mapimage file`, `-verbose`, `-fixall`/`-fixlifts`/`-fineall` (apply the map changes of §5 to every map) and `-nofix` (play the changed maps unchanged),
`-testfinale`, `-fpsreport`. Scripts are lines `tic down|up key` or `tic mouse buttons dx dy` or `tic quit`.

## 2. How it was tested

* **Rule checks** (`-selftest`, both game files, 16 checks each, all pass): keycards on spawn, route start
  values, speed limit, body always at the point of its route position with x/y momentum 0, facing angle, slowing
  by `0xE800` and stopping, forward/turn ignored, jump (z momentum 9, rise 45.0, no second jump while held),
  backward facing and angle, moving backward, air speed.
* **Recordings** (`tools/demotest.sh`): the bot plays 3000–4000 tics with `-record` (both game files, several
  skills, `-fast`, `-respawn`, `-nomonsters`, changed and unchanged maps, across level ends and intermissions); the
  recording is then played with `-playdemo` and `-timedemo`. A hash over all objects, sectors, route positions and
  the random index is identical in all three runs for all 8 recordings. The header byte is 111; playing `DEMO1`
  (version 109) gives the fatal error "Demo is from a different game version! (read 109, expected 111)";
  `-timedemo` prints "timed N gametics in M realtics"; holding `q` ends a recording.
* **Saved games**: save at tic 1200, load, save again: the two files are byte-identical on E1M3, E3M7, MAP07,
  E2M2 (`version 111` header, route block). A too large file gives "Savegame buffer overrun" (MAP11 at skill 3).
* **Maps** (`tools/maptest.sh`): the bot with god mode and full ammunition plays every map of both game files for
  up to 30000 tics; see §5 for the results.
* **Pictures**: written as PPM with `-shots`, converted with `tools/ppm2png.py` and looked at: side view on
  several maps (walls, flats, sky, sprites, route bar, target mark), status bar and face, messages, automap with
  marks and route line, pause sign, main menu, help page, quit question, intermission (Freedoom's `WISPLAT` and
  `WIURH*` are 1 × 1 placeholders, so no marks are seen), finale text, bunny scroll, cast.
* **Menus by script** (headless): new game from the title loop, save with a typed description (stored as
  `AB`), load, quick save without a remembered slot (opens the save menu), help, pause, quit question.
* **Window**: run under Xvfb with SDL's dummy audio and a script (menu → new game → walk → automap → pause →
  help → quit): 690 pictures in 20 s (34.5/s including the melts; one picture per tic otherwise), settings file
  written, `ENDOOM` printed. Drawing takes about 6 ms per picture.

## 3. Ambiguities, contradictions and decisions

| Section | Question | Decision |
|---|---|---|
| VARIANT §4 | "128 units from some point of the route" | exact test against each piece (axis box distance to a segment), no sampling |
| VARIANT §7.4 | nearest route point for drawing | sampling plus refinement; rounding is free in the picture |
| VARIANT §2.3 | which piece a backward part is in | the piece with start < s ≤ end |
| VARIANT §1.5 | route of a single point (0 pieces) | piece angle 0, length 0 |
| VARIANT §7.1 | chapter 10 §0.2 says the picture isn't cleared | the variant wins: every picture starts black with the whole status bar |
| VARIANT §7.1 | view size and detail | they don't change the side picture, but they change the columns of chapter 09 and so the automap marks |
| VARIANT §7.1 / ch09 §15 | fatal limits of the 3D picture (surfaces, closed areas, remembered columns) | not applied, as that picture isn't drawn; only the 256-stretch limit for the marks |
| VARIANT §7.5 | width of the automap route line | 1 pixel of the 320 × 200 picture, so 2 × 2 on the screen |
| VARIANT §7.3 | texture column on the back side of a line | measured from the side's own first end (the line's second vertex for side 1) |
| VARIANT §7 | rounding | all picture math in floating point |
| ch12 §5.1 vs §5.2 | empty weapon sprite state: −1 or 0 | written as 0 ("state 0 means none") |
| ch12 | where messages of `-timedemo` / `-record` go | standard output, exit code 0 |
| VARIANT §8 | title loop with version-109 `DEMO` lumps | each is skipped, the next step follows in the next tic |
| ch16 | other game versions | only Ultimate Doom (Freedoom 1) and Doom II 1.9 (Freedoom 2); `-gameversion` with another value is fatal |
| ch05 §14.2 | overflow of the intercept list | not emulated |
| ch01 §10, VARIANT §8 | network games | no real network; `-solo-net` runs a one-computer network game (cooperative intermission, network rules). Chat (ch10 §2.4) is therefore not implemented |
| ch10 §4.3 | "ends the program 1.5 seconds later" | 53 tics |
| ch01 §8 | settings folder | the current folder, or `-config file` |
| ch11 | music | not played (only sound effects were asked for); music changes are still tracked |
| ch10 §4.2 | joystick | no joystick support |
| VARIANT §6 | extra mouse buttons for strafing | not used for the route; strafe and forward buttons jump as the table says |
| VARIANT §1 | "possible to finish from the start" | checked by the god-mode bot (it shows that the way is open; monsters stay as dangerous as before) |

## 4. How the game plays

Each level is a single strip: the camera follows the marine sideways at 3/4 pixel per unit, the floors and
ceilings of the sectors along the route form the ground and the roof of the cut, and the walls to the left of the
route form the backdrop. Right/`.` runs toward the exit, left/`,` back, up (or the right and middle mouse button)
jumps 45 units, which together with the 24-unit step climbs ledges up to 69 units. Ctrl/left mouse fires at the
nearest monster on the route in front (a white square marks it), space uses the nearest switch or door. Monsters
behave exactly as in the original: they wander the whole map, come to the route, shoot from off-route places and
open doors. The grey bar at the top shows how much of the route is done. The marine owns all three keycards, so
locked doors open. Teleporters make a new route from the destination. The route ends at the exit, which finishes
the level; on maps whose route leads nowhere the level is finished by the normal means (exit lines crossed along
the way, or boss deaths).

Playing the maps shows the limits of the side view: many Freedoom maps need far switches, lifts that start up, or
paths through narrow openings that the 16-unit squares don't fit, so the route of §1 often leads into a place that
cannot be left. That is why the variant allows changing maps.

## 5. Changed maps

23 maps are changed. Only maps that could **not** be finished without changes and **can** be finished with them were changed; all other
maps are exactly as in the game files, with routes by VARIANT §1.1–§1.5 (so recordings made on them by other
builds play the same). The changes are made when the level is loaded, before its things are placed
(`game/fixmaps.rs`), and keep all monsters, items, keys, exits and the order of levels:

1. Doors opened from elsewhere start open: every sector tagged by a line with a door-opening special (2, 4, 29,
   46, 61, 63, 86, 90, 99, 103, 105, 106, 108, 109, 111, 112, 114, 115, 133–137) whose opening is below 56 gets
   its ceiling at the door top (lowest neighbor ceiling − 4).
2. Bars lowered from elsewhere start lowered: every sector tagged by a "lower floor" line (19, 23, 36, 37, 38, 45,
   60, 70, 71, 82, 83, 84, 98, 102) whose floor is more than 24 above its target floor gets that floor.
3. On E1M7 only, also lifts (specials 10, 21, 62, 88, 120–123) start lowered at their lowest neighbor floor;
   using them still raises them to their old height.
4. On E2M4, E3M8, E4M3, E4M5, E4M7 and MAP25 the map gets **a route of its own**: VARIANT §1 with squares of 8 × 8
   units instead of 16 × 16 (corners at multiples of 8, the same 32 × 32 test box and 64 × 64 exit box, steps
   cost 8 or 11 plus the same 1024 for a rise above 69, pieces of 8 units or raw 741455 diagonally). The finer
   squares fit through passages of 32 to 47 units, which have no open 16-unit square. Saved games of these maps
   rebuild the pieces with the same size. Making such a route takes up to about 0.5 s.
5. Two-sided lines that can never be passed (neither sector is ever moved by a special and the opening is below
   56) get flag 1, so the route goes around them instead of into a window. Players and monsters couldn't pass
   them before either; missiles and shots ignore the flag.

| Map | Doors opened | Floors lowered | Lines made blocking |
|---|---|---|---|
| E1M7 | 12 | 21 (and 18 lifts lowered) | 126 |
| E1M2 | 8 | 19 | 120 |
| E1M4 | 3 | 2 | 34 |
| E2M2 | 6 | 1 | 37 |
| E2M9 | 28 | 6 | 206 |
| E3M2 | 5 | 7 | 8 |
| E3M5 | 3 | 2 | 61 |
| E3M7 | 7 | 34 | 103 |
| E4M8 | 2 | 23 | 12 |
| MAP03 | 6 | 8 | 58 |
| MAP04 | 7 | 1 | 127 |
| MAP07 | 6 | 11 | 41 |
| MAP08 | 19 | 3 | 90 |
| MAP09 | 5 | 17 | 99 |
| MAP11 | 12 | 39 | 125 |
| MAP19 | 0 | 12 | 28 |
| MAP31 | 11 | 9 | 4 |
| MAP25 (own route) | 7 | 44 | 89 |
| E2M4 (own route) | 8 | 17 | 68 |
| E3M8 (own route) | 2 | 2 | 0 |
| E4M3 (own route) | 12 | 16 | 33 |
| E4M5, E4M7 | only the own route (point 4) | | |

The exact list (sector and line numbers) is printed by `doom-rs -iwad … -routeinfo`.

**Results of the map test** (bot, god mode, 30000 tics): the 23 changed maps are all finished. Unchanged maps
that are finished: E4M2, E4M4, MAP02, MAP15, MAP16, MAP29, MAP32 (and MAP24 with an earlier version of the bot).
The remaining unchanged maps were not finished by the bot: their routes run into ledges higher than a jump, pits
without a way out or raised lifts (pre-lowering lifts helped only on E1M7), or their route leads nowhere (E1M1, E2M8, E3M3, E4M6, MAP10, MAP20–23, MAP26, MAP28, MAP30): on E1M1, for example, the exit room is reached only through a passage that no
open square fits, so the route ends in the far cave. Boss maps (E2M8, MAP30) end by killing the boss. The generic changes above did not help there, and larger rebuilds of those maps (new sectors,
lifts or a route of their own) were not done.
