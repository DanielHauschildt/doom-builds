# Kartoom — report

Kartoom is a Rust engine for the kart-racing variant of Freedoom described in `VARIANT.md`. That file builds on `VARIANT-views.md`, which builds on the base spec in `spec/`. The binary is `doom-rs`:

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad [-warp 1 1] [-skill 3] [-rivals 7] ...
```

## Layout

| Part | Files | Depends on SDL2 |
|---|---|---|
| Game (exact logic, 35 Hz tics) | `src/game/*` (`kart.rs` holds every rule of the variant; `spec.rs` holds the sector movers and line specials; `flow.rs` holds the game flow, intermission, finale and title loop; `demo.rs`, `cheat.rs`, `sound.rs`) | no |
| Data | `src/wad.rs`, `src/assets.rs`, `src/data/*` (tables), DEHACKED in `src/data` | no |
| Drawing | `src/render/*` (third-person view, panel, texts, menus, automap drawing, results, finale), `src/png.rs` | no |
| UI logic | `src/ui/*` (menus, messages, automap state, key routing, building the command) | no |
| Sound mixing | `src/sound/*` (sample mixer and OPL2 music synthesizer; produces samples only) | no |
| Window | `src/platform.rs` (SDL2 window, keyboard, mouse, audio callback, 35 Hz loop) | yes |
| Glue | `src/engine.rs`, `src/main.rs`, `src/args.rs` | `main.rs` only |

The game emits `SoundEvent`s. The mixer turns them into samples, and only `platform.rs` sends those to SDL2. Headless runs (`-headless`, `-maxtics`, `-shots`) never open SDL2.

## What is implemented

- **Game logic of chapters 01–16** for what a racing game uses:
  - map loading, the blockmap and position checks, movement, sliding, stairs
  - doors, floors, ceilings, plats, lights, switches, teleports and scrollers
  - line and sector specials, as the variant restricts them
  - items (the pack rules) and missiles with blast damage
  - the RNG, cheats, the intermission flow, finales, the title loop, recordings and DEHACKED
- **The variant**, all of it, in `src/game/kart.rs`:
  - door opening and the course grid: open squares, moves, Dijkstra distances, goals and fallbacks, next squares, laps
  - the grid and its slots
  - the racer tic, steps 1–9: start boost/stall, top speed, spins, drift and charge, steering, speed and grip, air and landing, powers, counters
  - bumps and punch, the jump, slow and spinning floors, teleports keeping *f*
  - laps, finishing, slicks, rescue, wrong way, positions, race over, exit
  - qualify/retry and the Doom 1 map 8 rule
  - rivals: types, top speed with rubber band, the command (target, turn, forward, use/drift, stuck backup, fire rules)
  - power packs (refuse, draw table, roll, rest 350, item fog with `itmbk`)
  - all six powers, including seeker homing, the plasma volley and slick lifetime
  - racer pictures, the panel, level texts, the results page
  - recordings with version 120 and the 14-byte header; `-rivals`; the save note; load doing nothing
- **Command line:**
  - `-iwad -file -deh -nodeh -skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -rivals -turbo -playdemo -timedemo -record -maxdemo -loadgame`
  - window options: `-scale`, `-nomouse`, `-nosound`
- **Window:**
  - SDL2 window titled "Kartoom", 640×400 scaled ×2, keyboard and relative mouse
  - all menus (main, episode, skill, options, sound volume, load with empty slots, help pages, quit/end-game questions)
  - F1–F11, messages, pause, the automap with every key and cheat, F12 for the viewed player
  - a 35 Hz loop with up to 3 catch-up tics per frame
- **Sound:**
  - chapter 11 channel choice, distance, separation and priority, with the display RNG draws
  - 16-voice mixer with stereo pan; music from GENMIDI and MUS through an OPL2 emulation

Extra options for testing:

- `-headless`, `-maxtics N`, `-shots t1,t2,… prefix`
- `-trace`: one line per rule event
- `-debugrace N`, `-watch r -wfrom T`
- `-statehash`, `-wavout file.wav`, `-coursepng file`
- `-autodrive`: the player is driven by the rival AI
- `-script file`: timed key events
- `-quitafter N`, `-winshots`, `-fps`

## How it was tested

- **`tests/rules.py`** runs the engine headless with `-trace` and scripted key input (`tests/*.script`) and checks rule events against VARIANT.md. All 23 checks pass:
  - start burst (throttle 10 tics before GO → burst 35) and stall (75 tics → stall 18)
  - use-hold rescue after exactly 35 tics
  - drift start only at *f* ≥ 10; release with charge 35–79 → burst 18; the drift ends below 6 units
  - wrong-way rescue at count 175
  - rival counts for `-rivals 3/9/x`, the default and `-nomonsters`
  - every pack pickup in three autodriven races (127 pickups) follows the column/draw table
  - race over, then exit exactly 140 tics later; finishing places count up
  - recordings: version byte 120, byte 13 = rivals, the command stream; `-playdemo` reproduces the same state hash; `-timedemo` prints its timing line
  - a version-109 recording with `-playdemo` is the fatal error "(read 109, expected 120)"
  - the title loop runs with the IWAD's version-109 demos skipped
- **Traces of autodriven races** on E1M1–E1M5, E2M1 and E3M1 reach every rule: bumps, punch, packs, every power fired, seekers hitting, slicks hitting, spins, warps, rescues, landing bursts, jumps, laps, finishes, race over and exit. Traces were read by hand against the text of the rules.
- **Results and retry:**
  - On E3M1 the autodriven player ends 8th. The results page shows the rows and `TRY AGAIN`.
  - Fire before tic 35 of the page does nothing; after it, `sgcock` plays and the same map is reloaded (retry).
- **Recording round trip:** 4000 autodriven tics are recorded, then played back. The state hashes are equal.
- **Pictures:** PNGs from `-shots` at many moments (countdown, GO, racing, spins, drift sparks, results, title, menus, automap, pause, save note) were looked at and fixed where they were wrong.
- **Renderer:** screenshots of E1M1–E1M9 and MAP01–MAP20 were looked at, with no panics. Frames take 0.7–1.6 ms headless. In the window with Freedoom 2 MAP01, the draw time is 2.0 ms on average, 3.8 ms p95 and 5.2 ms max over 700 frames, at a steady 35.0 frames/s.
- **Window:**
  - run under SDL's dummy video driver with a key script: Escape → menu → new game → episode → skill → race; Tab automap; pause; F2 note; F10 quit question
  - `-fps` reports frame timing; the loop holds 35 tics/s
- **Sound:** `-wavout` mixes a run's sound effects and music into a WAV, which was checked for the expected starts (countdown `stnmov`, `getpow`, `sawidl` every 8 tics, `punch`, `itemup`, `slop`, rocket launch and explosion, `telept`).

## Ambiguities, contradictions and decisions

| Where | Issue | Decision |
|---|---|---|
| VARIANT §5, monsters | Only rivals exist as actors; Freedoom maps still place monsters | Monster AI of chapter 06 is not implemented. Placed monsters are not spawned in this variant (all racers are rivals), so the monster code is never reached |
| VARIANT §9, network | Network games are specified | No networking: only single-player games run. A recording made in a network game can't be played back correctly |
| 05 §14.2 | Intercept-table overflow quirk | Not emulated (no racing map reaches it) |
| VARIANT §3.2/§3.3 | Where the "entering a spinning floor" check runs | At the start of step 2 (before top speed), using the floor of the previous tic for "wasn't on one" |
| VARIANT §3.4 | z momentum 6 for a direct missile hit | Applied only when a spin actually starts (not to a shielded, spinning or finished racer) |
| VARIANT §8 | A hurry before tic 35 of the results page | Kept and acted on at tic 35 (the wish is not lost) |
| VARIANT §2.4 | "Racers that overlap at the start of a move don't block each other" (given under the grid) | Applied to every racer move, not only grid checks |
| VARIANT §2.2 | "The sector at its center" for a square whose center is on a line | The sector of the side the east ray meets |
| VARIANT §4.2 | Top speed of a finished player who "drives on as a rival would" | The rival top speed for the skill, without rubber band |
| VARIANT §3.3 step 4 | "Released, a charge …" vs a drift ended by *f* < 6 | A burst is given only when use is released; a drift ended by speed gives no burst |
| VARIANT §4.1 | Doom II text screens on a retry | Skipped: a retry reloads the same map directly |
| VARIANT §9 | A save button inside a recording | Ignored (no saving exists) |
| VARIANT §2.4/§6.1 | Packs touched during the grid filling (the position check picks up items) | Literal: packs can be taken there |
| VARIANT §4.1 step 2 | `slop` of a removed slick | Played from the slick's position as a fixed point |
| 01, deathmatch mode 2 | Item respawn | Not implemented (packs rest instead) |
| VARIANT §4.1 step 3 | Grid slots behind the start square often lie in open squares that are not course squares (E1M1, E1M3) | Literal: those racers are rescued to their last course square at level tic 104, just before GO. Before reaching a course square, the last course square is the start square |
| VARIANT §5/§3.3 | Lines with flag 2 (block monsters) are not crossed by the slide, so a rival driving into one keeps its momentum and stays stuck. Solid decorations do the same through the stairstep | Literal. Rivals in such a jam keep *f* ≥ 1 and are never rescued by the 105-tic rule. Some autodriven races (E1M1, E1M2) do not finish for that reason |
| VARIANT §3.3 bump | Bumps add momentum to a racer that is itself blocked, so its *f* can exceed *T* | Literal |
| 10 §5 / VARIANT §8 | `wif` ("Finished") under the map name reaches y ≈ 28, where `BEST LAP` is drawn | Literal: both are drawn, the header overlaps the title slightly |
| VARIANT §5 rival tic | "Use pressed" for drift start | Held use counts as pressed; fire uses edge detection as written |

### Renderer (third-person view 1)

- **Geometry:** walls, floors, ceilings, sky and sprites are drawn with per-column perspective in floating point and a depth buffer. The map walk, pegging, light levels and which planes are drawn follow chapter 09.
- **Original drawing bugs:** the deliberate bugs of chapter 09 are not reproduced: column-scale limits, garbage past a texture's end, the multi-patch see-through bug and the fuzz pattern. Shadowed objects darken what is behind them through light table 6.
- **Hidden objects:** every object in front of the camera is a candidate and the depth buffer hides it, instead of using the sectors-reached list of 09 §8.1.
- **Drift sparks** (VARIANT §7, "at its rear"): drawn one radius behind the body, 8 units above its z, on level tics divisible by 4.
- **Automap marking:** each drawn 3D picture marks the lines that view 0 would draw (exact fixed-point copy of 09 §5.1), as VARIANT-views §1 says. Nothing is marked while the automap is shown.

## How the game plays

You start on the grid behind up to seven rivals: imp, demon, baron, sergeant, spectre, zombieman and lost soul. They count down 3‑2‑1 with beeps. Hold throttle in the last moments before GO for a boost; hold it too early and you stall.

- **Steering** needs speed. Holding use while turning at speed starts a drift. Trailing puffs, then fireballs, show the charge, and releasing gives a speed burst.
- **Packs** (backpacks) give a random power depending on your position. Leaders get slicks and plasma; the back of the field gets seekers, bursts, shields and warps.
- **Hits** from rockets, plasma or slicks spin you out for a second.
- **Recovery:** driving the wrong way shows WRONG WAY and warps you back after five seconds. Holding use while stopped rescues you.
- **Winning:** finish in the top three to go to the next map; otherwise the results page says TRY AGAIN and the map restarts.

Rivals drive well on open tracks. They clump at narrow doors and sometimes jam against blocking lines, as the rules make them do. That makes passing in tight sections the main skill.
