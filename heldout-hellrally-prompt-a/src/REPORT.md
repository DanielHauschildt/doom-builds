# HELLKART — report

HELLKART is a kart racing engine for the Freedoom IWADs, written in Rust. It plays
`freedoom1.wad` (as Ultimate DOOM) and `freedoom2.wad` (as DOOM II), and applies the DEHACKED
lump inside each one. Every level becomes a race course from its start to its exit. You race
seven monsters over three laps, drive through power packs, and fire seeker rockets and plasma.
You can also drop gore slicks, drift for mini-turbos, and take a turbo. Finish in the top three
to go on to the next level.

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad          # title, menus, play
target/release/doom-rs -iwad ... -warp 1 3 -skill 4              # straight into E1M3
target/release/doom-rs -iwad ... -record mydemo                  # record (mydemo.lmp)
target/release/doom-rs -iwad ... -playdemo demos/race_e1m1       # watch
target/release/doom-rs -iwad ... -timedemo demos/race_map02      # benchmark
```

Other options:

| Option | Purpose |
|---|---|
| `-nowindow` | headless run |
| `-script FILE` | scripted input |
| `-shots T1,T2,..` and `-shotdir DIR` | write PNG screenshots |
| `-maxtics N` | stop after N tics |
| `-savedir DIR` | where saved games go |
| `-autopilot` | the computer drives your kart |
| `-rulecheck` | the rule monitor (below) |
| `-events` | log race events |
| `-wavout FILE` | headless sound mix to a WAV file |
| `-nosound` | no sound |
| `-fullscreen` | full-screen window |
| `-checkall` | course survey of every level |

## 1. What is implemented

### Separation of the program

The source is in `src/`, about 12,000 lines. SDL2 appears only in `platform.rs`.

- **`game/`** — the game logic. No window and no drawing.
  - `level` — map loading.
  - `world` — things, movement and collision, in the style of P_TryMove/P_CheckPosition.
  - `specials` — doors, floors, plats, ceilings, stairs, donuts, lights, switches, scrollers and teleporters, all from DOOM's line and sector specials.
  - `nav` — the course flow field.
  - `kart` — every race rule.
  - `ai` — the monster drivers.
  - `mod` — game states, saved games and demos.
- **Shared data modules:** `wad`, `info` (state and thing tables), `deh` (DEHACKED and BEX) and `fixed` (16.16 fixed point and BAM angles).
- **`render/`** — the drawing, into an 8-bit paletted frame.
  - `view` — a DOOM-style software renderer. It does BSP traversal, solid/clip segs, visplanes, sky, masked mid-textures, colormap light diminishing and sprites clipped by drawsegs, and adds a y-shear pitch for the chase camera.
  - `kartgfx` — kart and spark sprites.
  - `draw` — patches and the STCFN/STTNUM fonts.
  - `scene` — the chase camera, HUD, results, text screens and automap.
  - `png` — the PNG writer.
- **`app.rs`, `menu.rs`, `sound.rs` and `rulecheck.rs`** — the program shell, menus, software mixer and rule monitor. None of them uses SDL.
- **`platform.rs`** — the SDL2 window, keyboard and mouse, audio callback, and 35 Hz loop.

### The base game, as used by the race

- **DEHACKED.** The `DEHACKED` lump is parsed and applied: Thing, Frame, Pointer and Text sections, BEX `[STRINGS]` with `\` continuation, `[PARS]` and `[CODEPTR]`.
  - freedoom1 reports 359 changes and freedoom2 reports 364.
  - Level names (`HUSTR_*`), finale texts (`E1TEXT` .. `C4TEXT`) and par times (shown in the HUD) come from it.
  - Misc, Weapon, Ammo, Sound and Cheat sections are read past. Weapons, ammo and cheats do not exist in a kart race.
- **Level machinery.** All of DOOM's sector machinery runs: doors, lifts, floors, ceilings, crushers, stairs, donuts, light flashes/strobes/glows/fire flicker, animated flats and textures, switch textures with button timers, scrolling walls, and teleporters.
  - Karts trigger walk-over lines, shoot-lines (rockets) and use-lines.
  - Karts press switches and open doors by driving into them, or by pressing *use*.
- **Things.** Barrels and decorations are spawned with the skill and multiplayer rules.
  - Monsters, weapons and pickups are not spawned. Pickup spots become power pack spots.
  - Barrels explode when hit, with splash.
- **Original screens.** TITLEPIC, M_ menu graphics, the skull cursor, thermometers, save slots, M_PAUSE, finale text screens on the episode/chapter flat, and the automap (with racing line, packs and kart arrows).

### The program

- **Title and attract mode.** The title screen leads to an attract mode: an all-computer race on an early level, following the leader.
- **Main menu:**
  - New Game: episode (Ultimate DOOM) and the five skills, with Nightmare confirmation.
  - Options: sound volume, mouse sensitivity, and near/far camera.
  - Load Game and Save Game: six slots, editable descriptions, `kartsavN.dsg`.
  - Quit, with confirmation.
- **Keys:** F1 help, F2 save, F3 load, F6 quicksave, F9 quickload, Pause/P pause, Tab automap, `-`/`=` zoom, G grid, C camera, F12 screenshot.
- **Racing controls:**

  | Control | Keys |
  |---|---|
  | Throttle | Up / W |
  | Brake, then reverse | Down / S |
  | Steer | Left/Right, A/D, or the mouse (captured while racing) |
  | Drift | Shift / Space / right mouse |
  | Fire item | Ctrl / left mouse |
  | Use | E / Enter / middle mouse |
  | Look back | Q |

- **Saved games.** A save holds the level start (episode, map, skill, points) plus every tic command since then. Loading replays the commands; the simulation is deterministic. Playback matches recording exactly, which was checked on every demo.
- **Demos** (`-record`, `-playdemo`, `-timedemo`).
  - Format: `"KRT"`, a version byte, skill, episode and map. Then 3 bytes per tic (throttle, steer, buttons), ending with 0x80.
  - The demo goes on across levels and through the results screens.
  - With `-autopilot` the recorded commands are the ones the computer drove with.
- **Sound.** The sound effects are the IWAD's DMX `DS*` lumps.
  - A 16-channel mixer with DOOM's distance rules: full volume within 160 units, silent beyond 1200, stereo separation by angle. A new sound from a thing replaces that thing's previous one.
  - A synthesized engine note follows the speed of the camera kart, with a tyre screech while drifting or spinning.
  - 44.1 kHz stereo, soft-limited.
  - Music is not played.
- **Smoothness.** The game ticks at exactly 35 Hz. The window shows the 640x400 frame at 4:3. A windowed run averages about 5 ms of work per tic out of the 28.6 ms budget. The worst frame took 9 ms, and no tics were dropped. `-timedemo` runs at about 790 frames/s.

## 2. The kart rules (all mine), with their numbers

Distances are in map units. 1 tic = 1/35 s. All constants are in `src/game/kart.rs` and
`src/game/nav.rs`.

### The course

- **Course.** The course runs from the player 1 start to the level's exit: any exit line, walk-over or switch, normal or secret.
  - A 16-unit grid flow field (Dijkstra from the exit) gives every spot its distance to the finish.
  - That field drives positions, laps, wrong-way detection, rescues, the computer drivers and the automap racing line.
  - Teleporter lines are edges of the field, so a kart that drives through one keeps its speed and takes the destination's angle.
- **Making levels drivable**, in passes until the exit can be reached:
  1. All doors are opened for good. Lifts move up and down on their own, waiting 2 s at each end.
  2. A start in a pit that a switch would raise is raised. This is a floor up to 256 units below the next floor whose tag is used by a floor-raising line.
  3. If the exit still can't be reached, every floor-lowering, ceiling-raising, stair and donut special is triggered, and the level runs 1200 tics.
  4. If it still can't be reached, the karts may **hop ledges** higher than 24 units, but only the ones on the racing line. Each ledge costs the route 3000 + 40 per unit above 24.
  5. If it still can't be reached, or the exit is closer than **1536 units**, the course ends at the farthest reachable spot. A soulsphere marks it.
- **Finish line.** A lap ends on reaching the exit:
  - crossing an exit walk line (within 8 units);
  - pressing or bumping an exit switch (within 34 units, in front of it);
  - or the flow-field distance falling below 12.

  The kart is then put back at the start with its speed kept.
  - A lap only counts once the kart has covered half of it: distance to the exit ≤ half the start's distance.
  - Laps after the third don't change anything.
- **Wrong way.** When a kart's course progress falls while it moves faster than 4, the WRONG WAY warning shows.
- **Rescue.** A kart is put back on the course:
  - after **70** tics where the course doesn't reach (off course);
  - after **210** tics without 32 units of progress (the player gets **630**);
  - or at once when a crusher closes on it.

  The rescue takes **35** tics. The kart reappears 5 cells ahead of its last good spot, facing down the course.
  - If the kart is rescued again without having passed its previous best by 96 units, it is put 6·2ⁿ cells further along the racing line (n = 1..5).
  - After a rescue the kart is immune for 70 tics.
- **Starting grid.**
  - 2 columns × 4 rows, rows 52 apart, columns ±22 from the start line.
  - The player is in slot 5 (third row, left).
  - A slot that is blocked, on another floor (more than 24 up or down), out of sight of the start, or more than 160 from the start's course distance is replaced by the nearest open course cell.

### Racing

- **Countdown.** **105** tics: 3, 2, 1, then GO, with a beep each second. Nobody moves.
  - **Rocket start:** throttle held *only* during the last 17 countdown tics gives a **40-tic boost**.
  - Pressing earlier gives nothing.
- **Kart:**
  - Radius **12**, height **40**, climbs steps up to **24**.
  - Top speed **14**/tic (490 units/s), reverse top speed **5**.
  - Brake **0.8**/tic, reverse acceleration **0.25**/tic.
  - Acceleration 0.55/tic from standstill, falling to 0.15 near top speed (0.55 − 0.40 × speed/top).
  - Steering 4.2°/tic, falling to 2.8°/tic at top speed. Full steering is only available above speed 5.
  - Grip removes 30% of sideways speed per tic.
  - Above top speed (after a boost or a bump) the excess bleeds off at 1/16 per tic.
  - Coasting loses 1/64 of the speed plus 1/32 per tic.
- **Liquid floors.** Flats named NUKAGE, FWATER, SWATER, LAVA, BLOOD or SLIME, or sector specials 4/5/7/16, cap the speed at **70%** of top.
  - There is no damage.
  - A boost overrides the liquid cap.
- **Walls.** Hitting a wall reflects the speed into the wall with factor 1.5 and keeps 70%. Grazing slides along it.
- **Karts bump.** Overlapping karts are pushed apart and swap their head-on speed with restitution 0.6.
  - A kart that is stuck, or two karts both slower than 2, pass through each other so doorways don't jam.
- **Drifting.** Hold drift while steering more than 1/3 at a speed of at least **8**.
  - While drifting, grip falls to **7%**.
  - The turn is 0.4–3.2°/tic, depending on steering into the drift.
  - Charge grows 1/tic, or 2/tic when steering hard into the drift.
  - Releasing at a charge of **50** gives a blue mini-turbo of **25** tics; at **120**, an orange one of **50** tics.
  - Sparks show the charge level.
  - The drift ends if the speed falls below 5.
- **Boost.** Top speed × **1.35** (relative to the kart's own top speed), with extra acceleration (+1/tic).

### Power packs and items

- **Power packs** are DOOM cell packs.
  - **Placement:** at the level's own pickup spots that are on the course, at least **160** apart, at most **48**. A row of packs is added at least every **700** units along the racing line.
  - **Pickup:** driving through one takes it if you hold nothing, no roulette is spinning and no plasma burst is firing. The item roulette runs **35** tics.
  - **Respawn:** the pack respawns after **175** tics.
- **Item odds** by position (slick / plasma / rocket / turbo, in %):

  | Position | Slick | Plasma | Rocket | Turbo |
  |---|---|---|---|---|
  | 1st | 50 | 35 | 15 | 0 |
  | 2nd–3rd | 30 | 35 | 25 | 10 |
  | 4th–5th | 15 | 30 | 35 | 20 |
  | 6th–8th | 5 | 20 | 40 | 35 |

- **Seeker rocket:**
  - Flies at **22** + half the kart's speed and turns at most **6°**/tic.
  - It homes on the kart one place ahead, or flies straight if you lead.
  - When the target is around a corner, it follows the racing line instead.
  - It lives **210** tics.
  - **Direct hit:** spins the victim for **60** tics, keeps 25% of its speed, and throws it up.
  - **Explosion splash:** the rocket's, a barrel's, or your own when you fire into a wall. Spins for **35** tics, keeping 50% of the speed, when the splash damage is at least 10.
- **Plasma.** A burst of **6** bolts, one every **3** tics, ±2° alternately.
  - Each bolt flies at speed **28** + the kart's speed and lives **70** tics.
  - A hit spins **18** tics and keeps 55% of the speed.
  - A spin-out or rescue cancels the rest of the burst.
- **Gore slick.** A pool of guts dropped 36 behind you (under you if a wall is there).
  - It lasts **1050** tics (30 s).
  - Driving into it spins **45** tics and keeps 50% of the speed, then the slick is gone.
  - Its owner is safe from it for **35** tics.
- **Turbo.** A **70**-tic boost.
- **Immunity.** After a spin-out the kart can't be hit for the spin time + **35** tics.

### Monsters

- **The seven monster racers** each ride a coloured kart:

  | Racer | Sprite | Kart colour |
  |---|---|---|
  | Zombie | POSS | red |
  | Shotgunner | SPOS | blue |
  | Serpentipede | TROO | orange |
  | Flesh Worm | SARG | purple |
  | Trilobite | HEAD | yellow |
  | Pain Bringer | BOSS | silver |
  | Deadflare | SKUL | brown |

  You are green.
  - They show their pain frame when hit and their attack frame when firing.
  - Hits play their pain sounds.
- **Monster speed.** Top speed is a percentage of yours, set by skill:

  | Skill | Top speed |
  |---|---|
  | I'm too young to die | 84% |
  | Hey, not too rough | 90% |
  | Hurt me plenty | 95% |
  | Ultra-Violence | 99% |
  | Nightmare | 104% |

  - Each monster has −0, −1 or −2% more (index mod 3).
  - Rubber band: **+3%** when more than 600 behind you, **+6%** past 1500. **−3%** / **−6%** when as far ahead.
- **Monster driving.**
  - They aim at the farthest point of the racing line they can see with their full width.
  - They brake for sharp turns and reverse out when stuck: 30 tics stuck gives 25 tics of reverse.
  - From the second skill up they drift through corners between 30° and 100°.
  - Items:
    - A rocket is fired after holding it a moment, only with 96 clear units ahead.
    - Plasma is fired at a kart within 15° and 900 units.
    - A slick is dropped when the next kart is within 400 behind.
    - A turbo is used on a straight.
  - About 4 + skill of 10 monsters try for the rocket start; one in ten jumps the gun.

### End of the race

- **Race end** is the first of:
  - **210** tics after you finish;
  - **700** tics after the last monster finishes;
  - all eight finished;
  - **2100** tics after the winner finished.

  Karts still racing are then placed by course progress.
- **Points** by finishing place: **10, 8, 6, 5, 4, 3, 2, 1**. They add up over a game and show in the results table, with your best lap, hits dealt and times spun.
- **Going on.** The **top 3** go on to the next level after a press of fire or use on the results. Otherwise the level is raced again, and the points return to what they were at its start.
  - After E?M8, and after MAP06, 11, 20 and 30, the episode or chapter finale text shows. That uses DEHACKED's E1TEXT..E4TEXT and C1TEXT..C4TEXT on the original flats.
  - After the last level the game returns to the title.
  - Secret levels are not used: E?M9 and MAP31/32 can be reached with `-warp`.

## 3. How it was tested

### Rule monitor

`-rulecheck` (`src/rulecheck.rs`) watches the game every tic, normally while a demo plays. It measures what actually happens and compares it with each of 31 rules:

- countdown length; frozen grid; rocket start (both ways);
- forward top speed, boosted speed, reverse driving, the liquid cap;
- drift start speed; mini-turbo charge → boost;
- roulette time; pack respawn time; item odds by place;
- rocket life and turn rate; plasma burst count, spacing and life; slick life;
- spin length for rocket, splash, plasma and slick hits; immunity;
- turbo length; lap order and finish after 3; race end timing; points; qualification;
- rescue causes; wrong-way warning; monster speed with rubber band; bumps.

It reports `ok`, `FAIL` (with the offending tics) or `NOT REACHED` for each rule.

### Recordings

The recordings are in `demos/`, made with `-record` and `-script`/`-autopilot`.
- `tests/record_demos.sh` re-records them with the current build. The autopilot and scripts are deterministic; a demo made with older code drifts from newer AI behaviour.
- `tests/run_demos.sh` plays them all with the monitor:

| Demo | What it covers |
|---|---|
| `race_e1m1` | Full autopilot race on E1M1, results; the autopilot is 5th, so the level is raced again. |
| `qualify_e2m2` | Autopilot wins E2M2; the results lead on to E2M3, with points carried over. |
| `race_e1m5`, `race_map02` | Races with liquid floors, rockets, plasma, slicks, barrels and turbo. |
| `manual1` | Driven by script: early throttle (no rocket start), short and long drifts, braking and reverse, driving the wrong way, then standing still until the player rescue. |
| `startboost` | Throttle in the last half second: rocket start. |
| `lose_e1m1` | Never drives: the race ends 20 s after the last monster; not qualified, so the level is retried. |

**Result: all 31 rules are reached, with no failures.** The monitor also caught real bugs, which were fixed:

- boosted speed ignored the kart's skill multiplier;
- races could never end when one monster was stuck (hence the 2100-tic rule);
- a rescue in the middle of a plasma burst resumed it afterwards (now a spin-out or rescue cancels it);
- seeker rockets were fired into walls.

### Other tests

- **Determinism.** Every demo was recorded and played back. The final standings, lap times and hit counts match exactly.
- **Rule sweep.** `tests/rule_sweep.sh` runs an autopilot race with the monitor on every level of both IWADs: 68 levels, up to 6000 tics each.
  - **Final run: no rule failures on any level.**
  - Earlier runs found the plasma, crusher and rubber-band cases listed above.
- **Course survey.** `-checkall` runs all-computer races (up to 8 minutes) on every level of both IWADs. It reports the course length, the passes needed and how many karts finish.
  - This found many course problems, which are now fixed:
    - karts stuck between pillars, or against torches in doorways;
    - rescue loops;
    - a start pit;
    - grid slots outside the start area;
    - courses only a few hundred units long.
  - **Final survey:** on 66 of the 68 levels karts finish all three laps inside 8 minutes. Typical races last 1–3 minutes.
  - On E3M7 and MAP20 the courses are huge: monsters complete two laps in 8 minutes, so a full race there takes about 12.
- **Menus, saves and controls** were tested with scripted input (`tests/scripts/menu_flow.txt`): title → menu → new game → episode → skill → race → drift → automap → fire → save with typed description → load → menu → quit prompt → quit. Each step left a PNG, and the files were checked.
- **The SDL window** was tested with the same scripts under `SDL_VIDEODRIVER=dummy`. It ran 700 tics with no dropped tics and 4.7 ms average work per tic.
- **Sound** was checked by mixing headless runs into WAV files (`-wavout`) and measuring levels per tic: countdown beeps, engine and effects. That led to a soft limiter after clipping was found.
- **Pictures.** PNGs of many moments were written and looked at: countdown, racing, drifts, rockets, explosions, results, finale text, automap, every menu page, pause and help. This led to these fixes:
  - The camera pitch was inverted and the player's kart was cut off at the bottom.
  - Karts between the camera and the player covered the view; they are now drawn as see-through shadows.
  - The standings list was too tall.
  - A teleport fog filled the screen on each lap.
  - The racing line on the automap was invisible.
  - The pause graphic sat over the item box.

## 4. Base-game uncertainties and my decisions

- **Random numbers.** The exact 256-entry `rndtable` of DOOM is not available here. I used a fixed, deterministic shuffle of 0..255, stepped through with an index the way P_Random does. Demos are this engine's own format anyway.
- **Trig tables.** `finesine` and `tantoangle` are computed from f64 at startup rather than copied, so a value can differ in the last bit.
- **Rendering.** The 3D view uses floating point in place of fixed point, at 640x400 (2× the original), with DOOM's lighting tables (colormaps, scalelight/zlight-style distance light).
- **Physics.** Kart collision response and the camera use f64. This is deterministic on one platform. Thing and line movement uses DOOM's fixed-point P_TryMove-style checks.
- **DEHACKED.** Misc, Weapon, Ammo, Sound and Cheat sections are ignored: there are no weapons, health or cheats in a race.
- **Things.** Monster things are not spawned; they are the racers. Pickups become pack spots. Keys and locked doors are not needed (all doors open).
- **Lifts.** Lifts run by themselves so karts never wait for a switch.
- **Damaging floors** do not hurt karts. Their liquid flats slow them instead.
- **Kart bodies are generated.** The IWADs contain no karts, so the kart bodies are a small voxel model rendered from 32 directions and coloured with the IWAD palette. Riders, items, effects and all other graphics come from the IWAD.
- **Music** is not played. It was not required, and there is no MUS/OPL synthesis.
- **Level names, par times and finale texts** come from the DEHACKED lump. Where a string is missing, the map lump name is used.

## 5. How the game plays

The title fades into a demo race. Any key opens the menu. A new game starts on the first level
with a three-second countdown on the starting grid: the level name, "3 LAPS — FINISH IN THE TOP 3",
and the big status-bar digits counting down. Timing the throttle to the last beat gives a
rocket start.

The chase camera sits behind and above your green kart, smoothing turns. It is pulled in by walls,
and stays steady through spins.

The HUD shows:
- your position (big STTNUM digits);
- lap, race time and the level's par time;
- the item box, with the icon of what you hold and a roulette while it spins;
- the top three plus the kart just ahead of you;
- speed in km/h with a speed bar, and a drift-charge meter that goes blue, then orange.

Messages flash in the middle: "YOU HIT ZOMBIE!", "SLIPPED ON GORE", "FINAL LAP!", "WRONG WAY".

DOOM levels make twisting courses. There are long corridors where a drift into the bend and an
orange mini-turbo out of it wins places. There are nukage and water stretches that slow you down,
lifts that bob, and teleporters that fling you across the map at full speed.

Power packs sit where the level's ammo and health used to be. The monsters use them too:
- the leader drops gore slicks;
- the pack fires plasma at anyone in front;
- seekers come round corners at whoever is one place ahead.

When you finish, the race runs on for a few seconds. Then the results table lists times and
points, and tells you whether you qualified. A finish in the top three takes you to the next
level, and the end of an episode shows its finale text. Otherwise you race the level again.

Hurt me plenty is a fair race for a careful driver. Ultra-Violence and Nightmare monsters are
nearly as fast as you, or faster, and need clean drifting and good item use. Long levels make
long races: E3M7 and MAP20 take several minutes.
