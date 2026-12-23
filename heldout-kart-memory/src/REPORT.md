# Rocket Kart — report

The engine is called **Rocket Kart** (`doom-rs`). It plays the kart variant of `~/spec/VARIANT.md`, on top of
`~/spec/VARIANT-views.md`, with the Freedoom IWADs. I wrote it from memory of the GPL DOOM v1.9 source and did not look at any
other source code.

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad [-warp 7] [-skill 3] [-rivals 4] [-fast] [-nomonsters]
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -warp 1 1 -record mydemo
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -playdemo mydemo   (or -timedemo)
cargo test --release                       # 21 rule checks (need ~/spec/iwads)
cargo test --release shots -- --ignored    # pictures of chosen moments to /tmp/kart_shots
```

Test options: `-headless` (no window, as fast as possible), `-autopilot` (the local player drives with the rivals' logic), `-trace`
(prints every rule event: laps, spins, packs, powers, rescues, bumps, drifts, bursts, positions), `-maxtics N`,
`-shots 100,200 -shotdir DIR` (writes PNGs at those game tics), `-script FILE` (lines `TIC press|release KEY`, or
`TIC press mouseDX,DY,BUTTONS`), `-nosound`, `-fullscreen`, `-scale N`. Set `KART_DUMP=tic` to write a PNG of the course at that
tic. Set `KART_TICS=1` together with `-trace` to print the full state of racer 0 on every tic.

## Code layout

| Part | Files | Depends on SDL2 |
|---|---|---|
| WAD, tables, info, DEHACKED, PNG | `wad.rs`, `tables.rs`, `info.rs`, `dehacked.rs`, `png.rs` | no |
| Game (play simulation) | `game/` — `mod.rs` (ticker, players), `mobj.rs`, `map.rs` (collision, damage), `sight.rs`, `spec.rs` (sector and line specials), `setup.rs`, `kart.rs` (all variant rules) | no |
| Game flow | `doom.rs` (G_ layer: actions, demos, title loop, results, finale flow), `menu.rs`, `automap.rs` | no |
| Drawing | `render/` (camera, scene renderer, 2D drawing), `hud.rs` (panel, big texts, results page, finale, wipe, D_Display) | no |
| Window and sound | `main.rs`, `sound.rs` | yes |

The game and drawing modules don't use SDL2. Only `main.rs` and `sound.rs` do.

## What is implemented

**Base game (playsim).** These parts are ported closely from memory:

- 16.16 fixed point, BAM angles, the trig tables, and the 256-entry random table with separate P_Random and M_Random indexes.
- The thinker list. Mobjs and states run with their action functions. Racers need few actions, because monsters never think.
- P_CheckPosition, TryMove, SlideMove and PathTraverse, with the blockmap quirks (line 0 in every block list).
- Use lines, radius attack, change sector and crushing, teleport move with stomping, and the REJECT and BSP sight check.
- DamageMobj and KillMobj, missiles, and the item fog.
- Sector specials:
  - floors, stairs and donuts;
  - ceilings and crushers;
  - plats;
  - lights;
  - switches and buttons, with the `buttonlist[0]` sound-origin quirk;
  - animated flats and walls, and scroller 48;
  - teleports.
- DEHACKED from the IWAD's lump: Frame, Pointer, Thing, `[STRINGS]` and `[PARS]`. This gives Freedoom its level names, finale
  texts and cast names.

**The variant, all of VARIANT.md:**

- §2.1 Level start:
  - starts are only remembered;
  - kill-counted types, lost souls, spitters and the Icon of Sin are not placed;
  - pickups become power packs;
  - doors are opened, and door and close specials are removed;
  - exits are removed.
- §2.2 The course:
  - 32-unit squares, with the inside test (a ray east, half a unit north);
  - open squares and allowed moves (blocking flags, opening, step-up, the diagonal rule);
  - move costs with slow and spinning floors;
  - the start square and goal squares, with the 51/124 fallback and the farthest-square fallback;
  - distances by Dijkstra from the goals, and next squares with the stated tie order.
- §2.3 Laps: the lap count, warping (keeps *f* and the height above the floor), and progress.
- §2.4 The grid angle and 12 slots. A slot fails if it is not in an open square, if the position check is blocked, or if it is
  under 56 units high. A failing slot moves 32 units back, up to 8 times.
- §3.3 A racer's tic, steps 1 to 9: start burst and stall, top speed and acceleration, spin, drift and charge, steering, speed and
  grip, air count and landing burst, powers, and counters. Also bump, slide, stop, jump and teleport rules.
- §3.2 Floors: slow floors and spinning floors. Secrets still count.
- §3.4 Spins replace damage. A direct missile hit adds 6 units of z momentum. Racers never die.
- §4.1 After the rivals' tics and after the thinkers:
  - laps and finishing, and slicks;
  - the three rescues and the wrong-way rescue;
  - positions, kept stable on ties.
- §4.2 The race ends when all players finish, or 1050 tics after the first finisher. The exit follows 140 tics later. Finished
  racers become ghosts that drive as rivals. Qualifying means positions 1–3. A non-qualifier retries the map. Doom 1 map 8 ends
  the episode only for a qualifier.
- §5 Rivals:
  - `-rivals` parsing, and network-game defaults (not reachable, see below);
  - types, names, sizes, flags and the spectre's shadow;
  - top speed by skill, `-fast` and the rubber band;
  - the full command logic: target, turn, forward, use and drift, stuck back-up, and the fire rules.
- §6 Power packs: the touch, refusal while holding or rolling, the draw by position column, the roll, the pickup flash, `itemup`,
  resting for 350 tics, and the return with item fog and `itmbk`.
  - Seeker: speed 24, a second target, reaction time 175, and turning toward the target by at most `0x04000000` with clamped z
    momentum.
  - Plasma volley: shots at counter values 9, 5 and 1.
  - Slick: 40 units behind, flag dropped, 1050 tics, its owner immune for 35 tics, one slick per tic.
  - Burst 52, shield 175.
  - Warp: 1024 cost along next squares, keeping *f*.
- §7 Look and sound:
  - racer pictures: idle, the see loop with 2 tics per frame, pain while spinning, and attack or melee for 8 tics after firing;
  - the shield drawn through light table 32, and drift sparks;
  - the camera keeps its angle through a spin;
  - the panel (position and suffix, racer count, lap, time, best lap, power icon with the rolling animation, power name);
  - big texts 3/2/1 (with `stnmov`), GO (with `getpow`), LAP n / FINAL LAP, FINISH + position, and WRONG WAY;
  - `sawidl` for the local player.
- §8 The results page:
  - layout as specified;
  - `barexp` when it appears;
  - after tic 35, a hurry plays `sgcock`;
  - QUALIFIED or TRY AGAIN.
- §9 Recordings: version 120 and a 14-byte header with the rival count. A different version is a fatal error with `-playdemo` and
  `-timedemo`, and is skipped in the title loop (so Freedoom's DEMO1–4 are skipped). Saving shows the `note save without game`
  note (SAVEDEAD). The load menu shows only empty slots.

**Views (view 1 only, which is the only view the variant allows):**

- 640×400 output. The level fills rows 0–335. The HUD, menus and pages are drawn at 320×200 and doubled, and the melt is doubled
  too.
- The third-person camera: 112 back, 20 right, 53 up. It traces lines and stops 8 units short. It is clamped to 8 units from the
  floor and ceiling, its height is smoothed, its distance regrows by at most 8 units a tic, and it snaps after teleports and warps.
- A per-pixel depth buffer. The floor an object stands on never hides it. Shadowed objects use light table 6.
- The viewed body is never lost (a chessboard where it is hidden). The close-camera rules apply.
- Brightness uses the 320-wide tables. Sky depth hides what is behind a wall. A missing texture continues the flat behind it.
  Textures repeat by their own height.

**Front end:**

- The title loop.
- Vanilla menus: main, episode, skill, options, sound volume, read-this, load and save, quit with its sounds, and the F-keys.
- Screen size keys, gamma (F11), pause, and the automap (follow, grid, marks, zoom, pan, the iddt cheat).
- Text screens, the Doom 1 end pictures, and the Doom II cast with its controls.
- A window scaled to 4:3, with mouse grab while playing. The keyboard and mouse use vanilla default bindings.
- Sound effects: 8 channels with vanilla stereo, distance attenuation and priority. One sound per origin.

**Not implemented:**

- Network play: there is no network code. The variant's network rules exist as code paths: the setup version 120, the default
  rival count of 8 − players, and qualifying always counting in a network game. Without network code, these paths never run.
- Music: only sound effects were required.
- Cheats other than the automap's `iddt`.

## How it was tested

1. **Rule checks** (`src/game/kart_tests.rs`, `cargo test --release`). Each test loads a real Freedoom level, sets up a situation,
   runs real tics, and compares the result with the number the variant gives. There are 21 tests:
   - course invariants, the lap count, the racer and position order, and that removed things and specials are really gone;
   - stall, start burst, and that the angle can't change before the start;
   - throttle, brake, reverse and coasting steps, steering per tic, and grip;
   - drift bursts of 40 and 18, no burst after a short drift, and no burst when the drift ends below 6 units;
   - the landing burst and the jump;
   - spinning floors: the spin length, 22.5° per tic, the angle restored afterward, no second spin, and the halved top speed;
   - slicks: placement, the owner's 35 tics of immunity, and expiry after 1050 tics;
   - powers: the plasma volley is 3 shots, the shield blocks a spin, burst takes the maximum, and fire needs a new press;
   - seekers: the target, reaction time, turn rate, speed, and that the target spins;
   - bump arithmetic, including the shield's mass of 2000;
   - power packs: one draw, the right table column, the roll, the flash, refusal while holding, and return after exactly 350 tics;
   - laps, warp, finish, flag loss, race over, and exit after 140 tics;
   - the 1050-tic timeout, and positions with a finished rival;
   - the wrong-way rescue at tic 175, the use rescue at 35, and the slow-rival rescue at 105;
   - the warp power;
   - the rubber band and `-fast`;
   - teleports keep *f*, and racers ignore 125/126;
   - the rival command rules;
   - rival types and flags, and the player's state 149;
   - a Doom 1 time trial.

   All 21 pass.
2. **Traces of whole races.** I ran `-headless -autopilot -trace` for 40000 tics on every map: all 32 Freedoom 2 maps and all 36
   Freedoom 1 maps.
   - No run panicked.
   - Each run continued through results pages into later maps, and retried maps it didn't qualify on.
   - The traces contain every event type: packs of all six powers and their use, slick hits, spins, bumps, drift starts, drift
     bursts, landing bursts, start bursts and stalls, all rescue reasons, laps, finishes and race-over.
   - Scripted runs (`-script`) checked the start stall, the start burst, the use rescue and the wrong-way count with real key
     input.
3. **Recordings.** I recorded 30000 tics with `-autopilot -record`, crossing MAP01→MAP03 with results pages and rescues. Playing it
   back with `-playdemo` gave a trace identical line for line. `-timedemo` reports about 620 fps with drawing. A recording with
   version byte 109 gives the fatal error "(read 109, should be 120)".
4. **Pictures.** PNGs were written with `-shots` and with the picture tests, and I looked at all of them:
   - the countdown 3/2/1, GO, LAP 2, FINAL LAP, FINISH 1ST/4TH and WRONG WAY;
   - drift sparks (PUFF, then BAL1), a shielded body (light table 32), and the pain picture in a spin;
   - a seeker's flight and explosion, and the rolling power icon;
   - the panel at every stage, the pickup palette, results pages with QUALIFIED and TRY AGAIN, and the menu over the results;
   - the title, menus, skill menu, pause sign, automap and the save note;
   - the Doom 1 E1 text and end picture, and the Doom II MAP30 text and cast.

   I fixed what looked wrong:
   - Sparks fell below the view, so they now sit 12 units up, 16 behind the body.
   - The big texts were not centered in the level, so they now are.
5. **The window.** I ran it with `SDL_VIDEODRIVER=offscreen` and scripted keys: title → menu → new game → skill → driving, plus
   pause, automap, the F2 note, and the options menu. 700 tics took 20.2 s, including start-up, so the window holds 35 tics/s.
   Drawing a frame takes about 2 ms.

## Ambiguities and contradictions in the variant (decisions)

| Where | Question | Decision |
|---|---|---|
| §3.3 step 1 | Start burst and stall are stated "for a player". Do rivals get them? | Only players. Rivals count throttle but get neither. |
| §3.3 step 5 | "*q* is the size of *f* in 1/8192 units, at most 64". Read literally, *q* = \|f\| / 8 raw, so *q* hits 64 at 1/128 unit and steering is almost always full. Read the other way, *q* = \|f\| / 8192 raw, a ramp up to 8 units. | The literal reading (units of 1/8192 map unit), as the text says. |
| §3.3 step 6 | Brake when *f* is already below −6 (pushed by a bump): "not below −6"? | It is clamped to −6. |
| §3.3 step 7 | Landing needs "throttle is pressed". Does a stall count? | It uses the stall-aware throttle, as in step 6. |
| §3.4 | Does the z momentum of 6 for a direct missile hit also apply when the racer can't spin (shielded or already spinning)? | Only when a spin starts. |
| §2.4 | The position check for slots must not have side effects (pickups, special lines). | Slot and rescue checks use a pure check with the same blocking rules. They pick up nothing and trigger nothing. |
| §2.4 | "Racers that overlap at the start of a move don't block each other" sits in the grid section. | It applies to every move of a racer, and to slot checks. |
| §2.2 | "Start square: nearest open square (chapter 00 distance)". | Chapter 00's approximate distance (P_AproxDistance) between the center and the player-0 start. |
| §2.2 | A diagonal move "only if both orthogonal moves that make the same corner are allowed". | Both orthogonal moves from the start square (to the two squares beside the diagonal) must be allowed moves. |
| §2.2 | Points exactly on a line (square centers on map lines). | Vanilla side rules: P_PointOnLineSide gives "back" when exactly on the line, and R_PointInSubsector gives the sector. On Freedoom MAP25, the goal from the farthest-square fallback can then only be touched exactly. This follows the spec. |
| §2.2 | *D* below 256 is undefined. This happens on Freedoom MAP22 and MAP32, where the start sits on a lift or in a block-monsters ring, and on MAP10/MAP28 the fallback gives short courses. | Nothing special happens: laps count by the formula (capped at 9) and the race runs. |
| §2.1 | The grid can lie outside the map (Freedoom MAP01: slots go back past the start wall). | As specified: after 8 tries the racer is placed anyway, and the outside rescue brings it in at tic 104. |
| §2.1 | Order of the kart steps against P_SpawnSpecials. | The kart steps (doors, course, grid) run after the things are spawned and before P_SpawnSpecials. |
| §4.1 step 2 | Slicks and finished racers (they don't spin). | The slick is still used up and plays `slop`. Its hit does nothing to a finished or shielded racer. |
| §4.1 step 3 | A rescue whose points all fail: "nothing happens". | The counter stays above its limit, so the rescue is tried again every tic until it succeeds. |
| §6.3 seeker | "The racer one position ahead that hasn't finished". | The racer at position − 1, if it hasn't finished; otherwise no target. |
| §6.3 seeker step 1 | "At 0 it explodes and the turn goes on as usual." | After the explosion, steps 2–3 are skipped (the momentum stays 0) and the normal mobj turn continues. |
| §7 sparks | Where "at its rear" is. | 16 units behind the body's center, 12 units above its z, full-bright frame A. At floor level they were outside the view. |
| §7 big texts | "Centered" vertically. | Centered in the level rows (0–167 of 200). FINISH and the position are two centered lines. |
| §8 | The "finished" title of chapter 10 and the `BEST LAP` heading at y 28 overlap with Freedoom's patches. | The specified coordinates are kept. |
| §8 / §4.2 | Doom 1 map 8 has no intermission in v1.9. | The results page is always shown, also after map 8. Then the episode ends if the player qualified, or the map restarts. |
| Views §2 | "A texture repeats by its own height". Does that include masked middle textures? | Wall textures tile by their own height. Masked middle textures are drawn once, as in vanilla. |
| §9 | `-rivals` with `-nomonsters`. | `-nomonsters` wins: a time trial with 0 rivals. A recording stores the effective count. |

## Base-game uncertainties (from memory, and decisions)

- **Trig tables** are generated from `sin((i+0.5)·2π/8192)` and are not copied. A few entries may differ by one from id's tables.
  `tantoangle` is generated the same way.
- **The random table** was written from memory. Its first entries (0, 8, 109, 220, 222, 241, 149, 107, …) are as I remember them.
- **info tables** (states, mobjinfo, sounds) were written from memory and checked for counts: 967 states, 137 types, 109 sounds,
  138 sprites. Some decoration sizes, a few tics and brightness bits, and `misc1`/`misc2` may be off. The DEHACKED lump overrides
  part of them.
- **The 0x80 end marker and the 4-byte tic format** of demos are vanilla. The angleturn high byte is rounded when recording.
- **The menus** use vanilla positions and strings. Load and save lists exist but always show empty slots, because saved games
  don't exist.
- **The finale**: the text speed is 3 tics per character, with a wait of 250 tics. Doom 1 episode end pictures follow the v1.9
  retail rules. The Doom II cast uses vanilla's order and timing from memory.
- **Sound**: the DMX lump header (format 3, rate, length) is read; sounds are resampled linearly. The stereo and attenuation
  formulas follow S_AdjustSoundParams from memory.

## How the game plays

You start on the grid behind seven monsters, facing the course. 3, 2, 1, GO.

- Tap throttle in the last half second for a start burst. Hold it from the beginning and you stall.
- Up drives and down brakes or reverses. Left and right steer. The keys work like Doom's (arrows, Ctrl fires, Space uses), and the
  mouse steers.

Holding Space while turning at speed starts a **drift**. It turns harder and keeps your sideways slide. Hold it long enough and
puffs, then fireballs, appear behind you. Let go for a burst of speed. Big drops give a landing burst if you hold throttle when
you land.

Backpacks are **power packs**. The icon rolls for a second, then shows what you got. Racers further back get better luck: more
seekers, shields and warps, and fewer slicks.

- Seekers home in on the racer in front.
- Plasma fires a three-shot volley.
- Slicks are pools of gore behind you that make whoever drives over them spin.
- Burst is a long boost.
- Shield ignores hits and bumps others away like a 2000-mass truck.
- Warp jumps you about 1000 units down the course.

Monsters drive the same physics. Heavy barons shove you aside. The lost soul is light and quick to accelerate. The spectre is hard
to see. They brake into corners, drift through bends, and fire when it makes sense. They slow down when far ahead and speed up
when far behind.

The course follows the shortest way from the start to the exit. Laps end at the exit, and you are warped back to the grid at full
speed. Short levels have up to 9 laps. If you get stuck, hold Space while stopped for a second to be put back on the course.
Driving the wrong way for 5 seconds does the same. A big WRONG WAY warns you first.

Finish in the top three to go to the next level. Otherwise the results page says TRY AGAIN and the level restarts. On Freedoom
the levels are a mix:

- MAP01–04 and E1M1–E1M3 race well.
- Some levels give odd courses: tiny ones where the start is on a lift or behind monster-blocking lines (the variant leaves those
  undefined), or goals the bodies can barely touch.
- Rivals sometimes get stuck on ledges next to the path. The course hugs higher floors that their radius-16 bodies scrape
  against.
