# Gorekart: report

Gorekart is a kart racer built on a DOOM v1.9-style engine in Rust (binary `doom-rs`).
It plays `freedoom1.wad` as Ultimate DOOM (E1M1–E4M9) and `freedoom2.wad` as DOOM II
(MAP01–MAP32). Each IWAD's DEHACKED lump is applied at startup.

All the numbers below are in DOOM map units and tics (35 tics per second). The source of
truth for every rule is the constant block at the top of `src/game/mod.rs`.

## 1. What is implemented

**Data and engine (no SDL, `src/wad.rs`, `src/info.rs`, `src/deh.rs`, `src/gfx.rs`, `src/level.rs`)**
- WAD directory; PLAYPAL (14 palettes) and COLORMAP (34 maps).
- Patches, including tall patches. TEXTURE1/TEXTURE2 with PNAMES, flats between F_START/F_END,
  and sprites between S_START/S_END, with rotations and mirrored frames.
- Animated textures and flats (the v1.9 animdefs list, 8 tics per frame). Switch texture pairs.
  The sky (SKY1–SKY4 by episode or map number).
- The full v1.9 state table (967 states) and thing table (137 types). These are parsed from
  `src/states.txt` and `src/mobjs.txt`. Frame numbers were checked against the DEHACKED frame
  numbers that Freedoom patches.
- The DEHACKED/BEX parser handles Thing, Frame, Pointer, Text (sprite and sound renames),
  Misc, `[STRINGS]` with continued lines, `[PARS]`, `[CODEPTR]`, `[SPRITES]` and `[SOUNDS]`.
  At startup it prints what it changed. For both Freedoom IWADs that's 7 frames, 325 strings
  and 27 or 32 par times. The game uses the patched strings: level names, the episode and skill
  menus, the finale text and the quit messages. It uses the patched frames (bright flags,
  durations) and the par times (shown on the results screen).
- Map loading: vertices, linedefs, sidedefs, sectors, segs, subsectors, nodes, things and the
  blockmap.
- Sector light effects: specials 1, 2, 3, 4, 8, 12, 13 and 17 (flicker, strobe, glow, fire
  flicker). Scrolling walls (special 48). Exit switches flip their texture when a kart finishes
  a lap.
- Lifts (specials 10/21/62/88/120–123) work during the race. Teleporters (39/97) work too.
- DMX sound lumps (format 3) go through a 16-channel mixer with distance attenuation, stereo
  separation and pitch. The engine note is a looping, pitch-shifted `DSSAWIDL`.

**Rendering (no SDL, `src/render`)**
- Software renderer at 640×400 (status area included, 640×480 window logical size).
  It walks the BSP front to back with per-column clipping and draws walls with DOOM pegging.
  Floors and ceilings are drawn per pixel with distance lighting. There is a sky. Masked
  middle textures and sprites are depth-sorted against a depth buffer. Light diminishing
  follows DOOM's scheme (light level, extra light for horizontal/vertical walls, distance).
- Third-person chase camera behind the kart. It sits 132 units back and 50 up, and pushes
  back further with speed. It pulls in (and rises, looking down) when a wall is behind the
  kart. It leans into slides and has a look-behind view.
- Karts are small 3D models: 16 boxes drawn with a depth-tested triangle rasterizer, shaded
  through COLORMAP, with each racer's colour. The driver is the monster's DOOM sprite. It is
  animated from the thing's own see, missile and pain states, rotated to the view and cut
  off at the cockpit rim.
- Items appear as DOOM sprites: rockets with smoke trails, plasma balls, gore-slick pools,
  power packs (the megasphere sprite). Explosions and teleport fog play their DOOM state
  sequences. Drift sparks, exhaust and wall-hit debris are small round particles.
- HUD: lap, race time, position (big STTNUM digits with an ordinal suffix), item box with
  count, standings, speed bar, drift-charge bar, countdown, messages and WRONG WAY. The
  automap overlay is rotated with the kart and shows the course route, power packs, missiles
  and kart arrows. Red palette flash when you're hit, bonus palette on a pickup.

**Front end (`src/app.rs`, no SDL)**
- Title screen with the Freedoom TITLEPIC. After 8 seconds an attract race starts with eight
  computer drivers.
- Main menu with the M_ graphics and skull cursor: New Game → Episode (DOOM only) → Skill,
  Options, Load Game, Save Game, Quit (with a DEHACKED quit message). Options are mouse
  speed, sound volume, engine sound on/off, mouse steering on/off and end race.
- Race → results screen (INTERPIC/WIMAPn background, finishing times, par time) → next level
  if you qualified, otherwise race again with a new seed. After E?M8 or MAP30 you get the
  episode finale text.
- 6 save slots. Saves are replays: the setup plus every tic's commands, so loading recreates
  the race state exactly.

**Window (`src/platform.rs`, the only SDL2 code)**
- Window titled "Gorekart" (default 1280×960, `-fullscreen`, `-scale`). Keyboard and mouse
  (relative mouse mode while racing). The game runs at a fixed 35 tics per second; the loop
  catches up at most 4 tics after a hitch, then resyncs. SDL audio callback at 44.1 kHz
  stereo. F12 saves a PNG screenshot. Losing focus pauses a race, but not demo playback.

**Demos**: `-record`, `-playdemo`, `-timedemo`. Format: "KDEM", version, game, episode, map,
skill, seed, then 4 bytes per tic (throttle, steer, buttons), ending with 0x80×4. The
simulation uses only f64 arithmetic and its own xorshift RNG, so playback is bit-exact. Every
recorded race reproduces the same world checksum.

## 2. The kart rules

### Race format
- **Racers**: 8. You plus 7 monsters. DOOM: Zombie, Shotgunner, Serpentipede (imp), Flesh Worm
  (demon), Trilobite (cacodemon), Pain Bringer (baron), Deadflare (lost soul). DOOM II swaps in
  Minigunner, Pain Lord (hell knight), Combat Slug (mancubus) and Necromancer (arch-vile).
  These are Freedoom's own monster names.
- **Course**: from the player-1 start to the level's exit. The finish is the normal exit line
  (11 or 52). If that can't be reached, the secret exit (51 or 124) is used. If neither can be
  reached, the course goes to the reachable spot nearest to an exit (5 levels). On boss levels
  with no exit it goes to the boss's spawn spot (4 levels). As a last resort it goes to the
  farthest reachable spot (10 levels). If the exit is closer than 1200 units, the farthest
  reachable spot is used instead.
- **A lap** counts when the kart gets within 80 units of the exit line with a clear line of
  sight. For switch exits (11, 51) the kart must also be on the switch's front side. The
  switch flips and the kart is teleported back to the start grid. It keeps 60% of its speed
  and faces down the course.
- **Laps**: 3. **Qualifying**: finish 1st–3rd to go on to the next level. Otherwise you race
  the same level again with a different seed. The race ends 175 tics (5 s) after you finish. If all seven rivals finish
  first, you get 30 more seconds (1050 tics). Karts still racing are ranked by course progress.
- **Grid**: two columns 52 units apart, rows 52 units apart, behind the player start and facing
  down the course. Spots are checked against walls, floor height and decorations. The pole is
  the spot nearest the finish. You always start 6th.
- **Countdown**: 140 tics. Beeps at 35/70/105, then GO at 140.
  - *Rocket start*: press the throttle in the last 18 tics before GO (from tic 122) to get a
    35-tic boost.
  - *Flooded engine*: holding the throttle from before the "1" light (tic 105) stalls the
    engine for 30 tics after GO.

### Driving
- Maximum speed 14 per tic, scaled by the rival's skill factor. Acceleration 0.38 per tic,
  tapering by 35% towards top speed. Braking 0.8 per tic, reverse up to 5. The kart coasts
  down by 0.15 per tic.
- Steering turns up to 3.6° per tic at full lock. Steering is scaled by speed (full effect at
  5 per tic and above). When you're almost stopped and hold the throttle, the kart pivots at
  40%. Keyboard steering starts at 60% for the first 5 tics, so taps make small corrections.
  Mouse steering is proportional.
- Momentum and grip: turning rotates the kart, but its momentum keeps going the old way. Grip
  removes 50% of the sideways speed each tic, so a fast kart slides a little in every turn.
- **Drift**: hold drift while steering at speed 8 or more. The kart hops (vertical speed 2) and
  enters a power slide in that direction. While drifting:
  - Turn rate is (0.55 + 0.6 × steering into the drift) × 3.6° × 1.15, limited to 0.2–1.15 of
    that. Steering against the drift opens the line.
  - Grip drops to 20% (a real slide).
  - Charge builds at 1 per tic. Sparks are white, then orange at tier 1, then blue at tier 2.
  - Letting go after 20 tics gives a **25-tic mini-turbo**. After 50 tics it gives a
    **50-tic turbo**.
  - The drift ends without a reward if the kart slows below 4.8.
- **Boost** (turbo, rocket start, mini-turbo): top speed rises to 20 and acceleration to 1.1
  per tic. The exhaust glows and smokes.
- **Hazard floors** (sector specials 4, 5, 7, 11, 16: nukage, lava, slime) cut top speed to 75%.
  They don't do damage.
- **Walls**: karts slide along walls. Hitting one at more than 7 per tic bumps the camera and
  plays DSOOF for the player.
- **Steps**: a kart climbs steps up to 32 units (a DOOM player manages 24) and can drop from
  any height. Gravity is 1 per tic². A kart is 20 units in radius and 40 tall. As in DOOM,
  the floor under a kart is the highest floor its footprint touches, so narrow gaps are
  bridged.
- **Kart contact**: karts push each other apart and exchange 75% of their closing speed.
  A kart that has made no progress for 70 tics becomes a *ghost* and drives through other
  karts until it gets going again. This clears jams in one-kart-wide corridors.
- **Lifts** are at the top when the race starts. A kart touching a lift from outside starts
  it. It lowers at 4 per tic (8 for turbo lifts), waits 105 tics and rises again.
  **Teleporters** keep the kart's speed and turn it to face the destination angle.

### Power packs and items
- **Packs**: rows across the course, one row per 1400 units of route (between 1 and 12 rows),
  each up to 5 packs wide and 44 units apart. Driving through one gives a random item if your
  item box is empty. The pack comes back after 105 tics.
- **Item odds** (rocket / plasma / slick / turbo, by current place):
  1st 8/27/55/10, 2nd 22/32/32/14, 3rd 32/30/20/18, 4th 38/26/12/24, 5th 40/24/8/28,
  6th 40/20/6/34, 7th 38/17/5/40, 8th 34/14/4/48.
- **Seeker rocket** (1 shot): speed 24 plus half the kart's speed. It locks on to the kart one
  place ahead. It turns up to 7° per tic towards that kart while it can see it, and otherwise
  follows the course. It lives 245 tics and explodes on walls, karts or when it times out.
  The blast radius is 96 and spins karts out for 52 tics. Fired while looking behind, it has
  no target and flies straight back (a defence for the leader).
- **Plasma** (6 shots, 5-tic refire, hold fire for a stream): speed 30 plus half the kart's
  speed, lives 70 tics. A direct hit spins the kart for 24 tics. Can be fired backwards.
- **Gore slick** (2 uses): dropped 36 units behind the kart. Fired while looking behind, it
  is lobbed forward at kart speed + 10. A slick lasts 1400 tics (40 s). Any kart that drives
  over it spins for 40 tics, and the slick is used up.
- **Turbo** (1 use): 70 tics of boost.
- **Spin-out**: the kart spins twice and you can't drive. Speed decays to 92% and sideways
  speed to 85% each tic. Drift, boost and item use are cancelled. A red palette flash shows it.
- **Barrels** stay in the course as solid obstacles. Rockets, plasma and explosions set them
  off (after DOOM's barrel death frames), and they set off other barrels. A barrel blast has
  radius 128 and spins karts for 52 tics.

### Getting lost
- **Wrong way**: course progress falling for 35 tics while moving faster than 3 shows
  "WRONG WAY".
- **Off course**: being more than 640 units behind your best progress this lap for 35 tics
  (fallen into a pit, or a long way backwards) puts you back on the course. Shows
  "OFF COURSE!".
- **Rescue**: put back on the course route 64 units behind your best progress this lap, facing
  forward and stopped. Computer karts are rescued after 140 tics without 48 units of progress.
  The player can press R after 70 tics without progress. The player is rescued automatically
  after 280 tics in a spot with no route to the finish.

### Rivals
- Rival top speed is the skill factor (skill 1–5: 0.86, 0.92, 0.97, 1.00, 1.04) ×
  (0.965 + 0.01 × (kart number mod 4)).
- The computer driver produces the same commands a player would (throttle, steer, buttons).
  - It follows a distance-to-finish field over a 16-unit grid. The look-ahead is 72 + 7 × speed
    units, shortened until the kart's whole width has a clear path.
  - It lifts off or brakes for sharp corners and drifts through long ones.
  - It steers around slicks and backs out when stuck.
  - It goes for a rocket start; some rivals jump the start and stall.
  - Items: rockets at the kart ahead (or backwards when leading and chased), plasma when a kart
    is lined up in front, slicks when someone is close behind (or lobbed forward at a kart just
    ahead), turbo on straights.
- Course building (`src/game/nav.rs`):
  - The level is prepared first. Doors are opened (manual, tagged and locked doors alike).
    Ceilings are raised and floors lowered where specials would do it, stairs are built, and
    tag 666 floors are lowered. Raising floors are only applied when the start sits on one, or
    when the exit can't be reached otherwise.
  - A Dijkstra field is computed from the finish over the grid.
  - Edges check each two-sided line: height, steps, the kart footprint, lifts, teleporters,
    and a penalty for being near walls, drop-offs, hazards and lifts.

## 3. How it was tested

- **`tests/rules.sh`**:
  - Records ten demos: seven computer-driven races on E1M1, E1M3, E2M4, E4M1 (skill 5), MAP01,
    MAP07 (skill 1) and MAP10, plus MAP12; a scripted "wrong way" race; and a scripted tier-2
    drift (the script tries corners until one is wide enough).
  - Plays each one back with `-timedemo` and compares the end checksum.
  - Saves a game mid-race in one process, loads it in another, and compares checksums at the
    save point and 400 tics later.
  - Checks that every rule event fired, both overall and for the player's own kart:
    rocket_start, stall, drift, drift_boost1, drift_boost2, pack_pickup, fire_rocket,
    fire_rocket_back, rocket_hit, fire_plasma, plasma_hit, drop_slick, throw_slick, slick_hit,
    use_turbo, barrel_explode, kart_bump, wall_hit, lift, teleport, wrong_way, off_course,
    rescue, lap, finish, plus player.stall, player.rocket_start, player.drift_boost2,
    player.wrong_way, player.rescue and player.finish.
  - The latest run printed `ALL OK`. All demos played back bit-exact at about 400 tics per
    second with rendering.
- **Scripted input** (`-headless -script`) sends the same key and mouse events as the window.
  Scripts can also switch the computer driver on and off for the player (`auto on|off`), take
  screenshots, log the kart state, and save, load or print checksums. `tests/menu.script`
  goes title → menu → episode → skill → race → automap → in-game menu → save slot.
  `tests/wrongway.script` floods the engine, drives backwards and uses the rescue key.
- **Course test** (`-coursetest`) races all 68 levels with eight computer drivers.
  - All 68 races finish with 8 of 8 karts.
  - 49 levels end at the real exit, 5 near the exit, 4 at a boss and 10 at the farthest
    reachable spot.
  - The rescue count across all 68 races is 576, about 8 per race of 8 karts. The worst is
    E3M9 with 44.
  - `-courseshots` draws a top-down picture of each course (field, route, kart trails, rescue
    spots, packs). I used these to find and fix trouble spots: ledges, teleport aiming, start
    pits, door frames and narrow gaps.
- **Pictures**: I wrote PNGs of many moments and looked at them: title, menus, countdown,
  racing on all episodes and DOOM II levels, drifts, items, explosions, teleports, automap,
  results, finale, attract mode. I fixed what looked wrong. The level name overflowed the
  screen. The camera sat inside the kart when a wall was behind it. Rival karts between the
  camera and the player filled the screen. Particles were huge squares. The red hit flash was
  too strong.
- **Window**: run with `SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy`.
  - A 1095-tic demo played in 31.5 s of real time (35 tics per second exactly) at about 26%
    of one CPU core.
  - `-timedemo` in the window runs at about 315 frames per second.
  - Audio runs through the SDL callback mixer. I couldn't listen to it here, so the headless
    runner can mix a race through the same `Mixer` into a WAV file (`-wavout`).
  - A 40-second E1M1 race gave a stereo signal with RMS 2239 and peak 23391 (no clipping).
    Left and right differ when sounds come from the side, and the level follows the action:
    per-4-second RMS ranged from 469 on the grid to 4393 in a pack fight.

## 4. Uncertainties about the base game, and what I decided

- **Exact v1.9 behaviour I couldn't check without the source**:
  - The state and thing tables are from my knowledge of `info.c`. They match the frame numbers
    Freedoom's DEHACKED patches.
  - Light-diminishing constants, sky scaling and texture pegging follow my reading of
    `r_main.c` and `r_segs.c`. The renderer is a re-implementation (f64, per-pixel planes), not
    the fixed-point original, so it can differ from DOOM by a pixel.
  - DOOM's `rndtable` isn't used. There's no combat simulation to stay compatible with, so a
    xorshift generator drives the race.
- **Monsters, weapons, health, armour, keys and ammo are removed** from the levels. The
  monsters race instead. Decorations stay as obstacles, barrels stay as explosive obstacles,
  teleport destinations stay.
- **Doors are opened before the race** and locked doors ignore keys. Opening doors as karts
  arrive would make racing a matter of waiting. Floors that a switch would lower are lowered,
  stairs that a line would build are built, and tag 666 floors are lowered. Raising floors are
  left alone unless needed, because they often close paths.
- **Lifts** keep working because they're part of how DOOM levels join up. **Crushers** are
  left at rest, open. **Hazard floors** slow karts instead of hurting them.
- **Some levels can't be raced from start to exit** because the exit needs something karts
  can't do: a boss death (E2M8, E3M8), a shot switch, a key-gated puzzle, or MAP30's brain.
  Those levels finish near the exit, at the boss, or at the farthest reachable place. The
  course test prints which (`exit`, `near-exit`, `boss`, `farthest`).
- **Music** (MUS) isn't played. The task asks for sound effects, and the engine note is the
  main racing sound.
- **The status bar is replaced** by a racing HUD. The DOOM font, digits and menu graphics
  are still used.
- **Episode and map progression**: E1M1–E1M8 then the finale. DOOM II plays MAP01–MAP30; the
  secret levels can be picked with `-warp`.
- **Demo and save formats** are Gorekart's own, not DOOM's `.lmp`/`.dsg` layouts. The game
  state is different, so compatibility wasn't possible anyway.

## 5. How the game plays

You start sixth on the grid. Time the throttle on the last beep for a rocket start, but press
it too early and the engine floods. DOOM corridors are narrow, so steering and grip matter
more than top speed. Drifts work best in the big rooms and courtyards, where you can hold a
slide for a second and a half and get the long blue turbo.

Power packs sit in rows across the course. Leaders mostly get gore slicks and plasma; the
back of the pack gets seeker rockets and turbos. Seeker rockets curve around corners after
the kart ahead. The leader can fire a rocket backwards or lob a slick forward. Barrels go off
in chains and clear out a pack of karts.

A lap is one run from the start to the exit switch. The switch flips, the kart blinks back to
the start in teleport fog, and the next lap begins. Laps take 5–40 seconds depending on the
level (E1M1 is about 11 s, E1M8 about 40 s). Getting lost in a DOOM level costs you: drive
the wrong way and the screen says so, fall into a pit and you're put back on the course.
Finish in the top three to go on to the next level.
