# Racewad — report

Racewad (binary `doom-rs`) is a Rust engine for the **Kart** variant: Doom 1.9 game logic (spec chapters 00–16) changed
by `VARIANT-views.md` and `VARIANT.md`. It runs Freedoom Phase 1 (Ultimate) and Phase 2 (Doom II).

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad [-warp 6] [-skill 3] [-rivals 7]
```

## 1. What is implemented

**Structure.** `src/game` (game logic), `src/render` (pictures) and `src/ui` (panel, menus, automap, results page, finale) don't
use SDL2. They produce a 640 × 400 frame of palette indices. Only `src/platform.rs` (window, events, audio queue) and the run loop
in `src/main.rs` touch SDL2. `src/sound.rs` (channels and mixing) is also SDL-free. Crates: sdl2, hound (`-wavout` only).

**Game logic (priority 1).**
- Doom 1.9 basics. Fixed point and tables (generated from the spec into `src/data/tables.rs`), both random sequences, map
  loading, the blockmap, movement and collision, including the "more than 8 touched lines" overflow of chapter 05 §14.1. Also
  sight, thinker order, movers (doors, lifts, floors, ceilings, crushers, stairs, donuts), specials and teleports, items,
  game flow, intermission and finale texts, and cheats. The DEHACKED subset of chapter 15 (Frame, `[STRINGS]` and Cheat blocks)
  is applied when the IWAD has a `FREEDOOM` lump, with `-nodeh` and `-nocheats`.
- Kart rules (VARIANT.md):
  - §2: changed thing placement and power packs; doors opened and exits cleared; course squares, moves, goal, distances, *D* and laps; grid slots and warps.
  - §3: the racer tic (start burst and stall, spin, drift and charge, steering, speed and grip, slow and spinning floors, jumps and landing bursts) and racer-to-racer bumps and punches.
  - §4: laps, slicks, all three rescues, wrong way, positions, race over, qualify or retry.
  - §5: rivals (types and names, steering, drift and use, backing up, fire rules, rubber band).
  - §6: power packs (roll, draw table, resting and returning), all six powers, seeker homing, slick lifetime.
- Recordings (§9): version byte 120 with the 14-byte header. `-record`, `-playdemo`, `-timedemo`, `-maxdemo`. Playing a recording
  with another version is the fatal error. The title loop skips the IWAD's `DEMO1`–`DEMO4` (version 109).
- Saved games don't exist: the save and load menus show the note, and F2/F3/F6/F9 do nothing in a level.
- Options: `-skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -rivals -file -nodeh -nocheats -devparm`,
  response files `@file`.

**Pictures (priority 2).** View 1 only (VARIANT §1): a third-person camera behind the racer, with the close-camera rules and
spin handling. Walls, floors, ceilings, sky, masked middle textures and sprites are drawn with a depth buffer. The local player
is never hidden: where something covers it, the racer is drawn over it in a checkerboard. Racers show the pictures of §7, with
player color translation, the shield's light table 32, shadows, and drift sparks (`puffa0`/`bal1a0`). Also implemented:
- the panel (position, lap, time, best lap, power box and name);
- the banners (3-2-1, GO, LAP n, FINAL LAP, FINISH + position, WRONG WAY);
- the results page of §8;
- menus, messages, questions, the melt, the finale, and gamma.

The automap marks as seen exactly the lines that view 0 would draw at the current view size and detail setting
(`src/render/seen.rs`, chapter 09 §5.1 including the 256-stretch limit). `-shots`, `-shotdir` and the screenshot key F12 write
PNG files (`src/render/png.rs`).

**Window (priority 3).** SDL2 window, 1280 × 960 (logical 640 × 480 with 1.2 aspect), at 35 tics per second with frame pacing.
Keyboard and mouse controls follow the chapter 01 tic-command rules:
- arrows: steer and throttle/brake;
- Ctrl or left mouse button: fire the held power;
- Space: drift and use;
- Shift: run, which doubles the turn size;
- Tab: automap; Esc: menu; F-keys: as in chapter 10.

The view key and `-view` do nothing. Menus, the automap (follow, zoom, grid, marks), pause, the quit question and the end
screens are implemented. `-nograb` leaves the mouse free.

**Sound (priority 4).** Chapter 11 sound effects: 8 channels, priorities, distance and stereo separation, pitch changes,
`sawidl` engine noise, all variant sounds, mixed to 44.1 kHz stereo into an SDL audio queue. Music is chosen and tracked as the
spec says, but not synthesised (no MUS/OPL synthesizer), so it is silent.

## 2. How it was tested

**Determinism and recordings.** `tests/run_tests.sh` makes 18 recordings across both IWADs: full races, every skill, `-fast`,
`-respawn`, `-nomonsters`, `-deathmatch`, 0/3/7 rivals, Ultimate episode 4, and scripted drift and wrong-way runs. It plays each
one back and compares a hash of the game state for every tic. The hash covers the tic counters, the random index, every live
object's position, momentum, angle, state, flags and health, every racer's fields, and all sector heights. All 18 recordings
match on every tic; the suite takes about 8 seconds. Two real bugs showed up this way:
- demo names that equal map names (`e1m5.lmp`) shadow the map lump. This is the original's behavior, so the tests use other names;
- the test driver changed game state.

**Every rule reached.** Each variant rule has a counter (`-stats`). The suite reaches all 44 except "seeker timed out". Examples:
start burst and stall, drift bursts of 18 and 40, landing burst, jumps, spins from floors, slicks and direct hits, the shield
stopping a spin, bump, punch and shield bump, all six powers, a rival firing after 350 tics, packs taken, refused and coming
back, slick expiry, all rescue kinds (outside course, player holding use, slow rival, next square, all points failing), the
wrong-way banner and rescue, laps, finishing, warps at the goal, racer teleports, a grid warp with all slots failing, the race
ending both ways (all players, or 1050 tics after the first), qualifying and retrying.

The seeker timeout (175 tics of flight) never happened in any map of either IWAD: a seeker always hits a wall or a racer first.
That rule is checked only by reading the code (`kart.rs`, `seeker_turn`).

**Test driver.** `-autodrive` feeds the local player the rival steering of §5, plus "hold use when stuck for 3 s" so that the
player rescue is used. Scripts (`-script`, lines `<tic> down|up <key>`, `auto on|off|drift|reverse`, `shot`, `quit`) switch to
drifting (use held while following the course) or to driving against the course. The driver only makes commands; they are
recorded like keyboard input.

**Checking rules against the code.** While doing this I re-read VARIANT.md and fixed three real bugs:
- **Steering factor:** *q* was misread, which made rivals turn far too slowly.
- **Course moves:** they used a strict crossing test. A wall whose end lies exactly on the way between two square centers did
  not block, so the course ran into door jambs and racers piled up there. It now uses the §1.1 side test of chapter 05.
- **Rival fire statistic:** its counter was read after it had been reset.

**Pictures.** PNG screenshots of every state were inspected: countdown, GO, racing, drift sparks, power roll, banners, WRONG WAY,
FINISH, results page with QUALIFIED/TRY AGAIN, the Doom II text screen after MAP06, automap, menus, quit question, title page. Speed: `-timedemo` of a 12000-tic
race draws at about 500 frames per second on one core.

**Window and input.** `tests/menu_script.txt` runs the real SDL window under Xvfb. It opens the menu, starts a new game, races,
opens and closes the automap, presses F10 and answers the quit question, taking screenshots along the way.

**Sound.** `-wavout file.wav` writes the mix of a headless run. Its levels per second were checked: the countdown and GO
sounds, engine noise every 8 tics, and pickups and explosions at the expected times. There was no audio device here to listen.

## 3. Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §2.2 moves | "crosses a line" when an end lies exactly on the other line | Chapter 05 §1.1 sides: a point on a line is on one of its sides, so a wall end touching the way blocks it |
| §2.2 inside test | a line through the square's center itself | It counts as met (distance 0) |
| §2.2 diagonal moves | "both orthogonal moves that make the same corner" | Both moves must start from the start square (i→east and i→north for north-east) |
| §2.2 | *D* below 256 is undefined (Freedoom2 MAP10 has *D* = 199) | Played anyway with the formula (9 laps); racers jam near the goal |
| §2.4 slots | how a slot "fails" | A position test only (no pickups, no line crossings); if all 8 tries fail the racer is put at the slot, even in the void (MAP01's start is near a wall) |
| §3.3 step 5 | "*q* is the size of *f* in 1/8192 units" | Taken literally: raw *f* ÷ 8, at most 64, so *q* reaches 64 at very low speeds |
| §3.3 spin | the upward kick of 6 units | Given only when a spin starts, not while it lasts |
| §3.4 bumps | which pairs of racers overlap | The general rule for any two racer bodies, in racer order |
| §4.1 step 4 | wrong-way count after a rescue whose points all fail | The count is reset either way |
| §4 finished players | commands after finishing | They are driven by the rival rules (§5) without firing, and don't use lines |
| §6.3 seeker | steps 2–3 after the seeker exploded in step 1 | Skipped |
| §8 results | hurrying before the 35th tic | Ignored |
| §8 results | rows below y 200 with 8 racers and tall titles | Rows that don't fit are not drawn |
| §8 / ch. 10 | intermission animations behind the rows | Not drawn; background, titles and rows only |
| §8 / ch. 01 | retrying a map in Doom II | No text screen between the retry and the map; Doom 1 map 8 ends the episode only when qualified |
| Views §1 automap | view-0 view size | The screen-size and detail settings that view 0 would have |
| ch. 05 §14.2 | more than 130 crossings | Not emulated: in Kart only 64-unit use traces remain (no shooting, no monsters), so it can't happen |
| ch. 06 | monster AI | Things that count as kills, lost souls and spawners aren't placed (§2.1), so monster thinking hardly runs. The actions that can still run (barrels, decorations) are implemented, attack actions are not |
| §9 network | network games | No real network. `-solo-net` runs the network-game rules with one player, for testing |
| ch. 11 music | music | Tracked (lump chosen, changes on level change) but not synthesized |

## 4. How it plays

A race starts with a 3-2-1 countdown. Pressing the throttle exactly at GO gives a start burst; pressing it too early stalls the
kart. Rivals drive the course with a rubber band: the leaders slow down a bit and those far behind speed up, so the field stays
together and bumping and punching are common. Holding Space while turning starts a drift. Sparks at the rear show the charge,
and releasing after 35 or 80 tics gives a burst. Power packs (backpacks) give a random power weighted by position: seekers
home on the racer ahead; plasma volleys; slicks (gore) spin whoever drives over them; there is also the shield, a burst, and a
warp along the course.

Freedoom maps were not built as race tracks. The course is the cheapest square path to the exit, and the spec'd rival steering
aims 4 squares ahead. So rivals often clip corners and door jambs, back up and retry, and sometimes need several rescues. Many
maps give complete races (E1M2, E1M3, E1M5, MAP06–08, MAP15, MAP16, MAP26 end with finished racers in the test runs). Others are slow (E1M8's long course) or
degenerate (MAP10's 199-unit course). A human player is usually much faster than the rivals once they know the course; finishing
in the first three to qualify is easy at skills 1–2 and harder on fast courses, where the rubber band keeps rivals close.
