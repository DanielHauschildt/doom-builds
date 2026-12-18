# Umbra — a stealth engine for Freedoom

Umbra is a from-scratch Rust engine for the **Stealth** variant of the Freedoom game described in `~/spec`
(`VARIANT.md` plus chapters 00–16). The binary is `target/release/doom-rs`:

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad          # Ultimate-Doom rules, title loop
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad -warp 1 -skill 3
```

About 16 800 lines of Rust. The only crates used are `sdl2 =0.37.0` (window, input, audio) and `hound 3` (WAV output in the sound
test hook), both from the vendored `~/crates`.

## 1. Layout

| Part | Files | Depends on SDL2 |
|---|---|---|
| Numbers, tables, WAD, textures | `fixed.rs random.rs tables.rs (generated from ~/spec/data) wad.rs assets.rs` | no |
| Game rules | `game/` — `level.rs` (map loading, ch.03), `mobj.rs` (ch.04), `pmap.rs` (ch.05), `enemy.rs` (ch.06 + VARIANT §1–4), `pspr.rs inter.rs` (ch.07 + VARIANT §5), `specials.rs` (ch.08), `user.rs` (player tic), `flow.rs` (ch.01 game flow, level setup), `demo.rs save.rs` (ch.12 + VARIANT §7), `cheat.rs`, `dehacked.rs` (ch.15) | no |
| Drawing | `render/` (ch.09: BSP renderer, sprites, sky, melt), `ui/` (ch.10: status bar + visibility meter, HUD, automap, menus, intermission, finale), `video.rs` | no |
| Sound | `sound/` (ch.11: channel rules, mixer, MIDI/MUS parsing, OPL-style FM synth from GENMIDI) | no |
| Engine | `engine.rs` — input reports → commands (01 §2), tic (01 §3), picture order (10 §0.4), menu requests | no |
| Platform | `platform.rs` — SDL2 window/keyboard/mouse/audio, 35 Hz timing; a headless scripted runner | **yes (only here)** |
| Start | `main.rs` — command line (01 §1.2), IWAD search, edition/version, DEHACKED, what to begin with | – |

The game and drawing never call SDL2. `Game` owns the whole game state, and the drawing code reads it. The renderer gets a
`RenderInput` that only borrows. Objects live in an arena (`Vec<Mobj>`) indexed by number and are never freed during a level. This
makes references to removed objects (04 §1.3) safe and cheap.

## 2. What is implemented

**Everything of priorities 1–4 is implemented:**

- **Game.** Full linuxdoom-1.9 behaviour as the spec describes it, including the quirks it says must be kept: spechit/intercept
  overflows, the 22-floor rule, the stair crush value 10, the "unchanged" next map, fast-monster halving, the Doom II sky and so on.
  This covers both versions the Freedoom IWADs need (Ultimate Doom for `freedoom1`, Doom II 1.9 for `freedoom2`). The edition comes
  from the lumps; `-gameversion 1.9|ultimate` overrides the version.
- **Stealth rules** (VARIANT §1–§7), described in §3 below.
- **Recordings:** `-playdemo`, `-timedemo` (prints `timed N gametics in M realtics`), `-record` (turns rounded, `q` ends,
  `-maxdemo`), and playback of the title-loop demos.
- **Saved games:** the ch.12 format; the time last seen is stored at object offset 120.
- **Command-line options:** `-file -skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -timer -avg -turbo -loadgame
  -config -savedir -nodraw -nosound -devparm -solo-net -nodeh -nocheats`, plus `@responsefile`.
- **Settings file:** `default.cfg` with every name of 01 §8, kept in `~/.config/umbra/` unless `-config` is given.
- **DEHACKED** (ch.15): the Freedoom patch is applied (frames 47/48, the bright firing frames, texts, the freedoom1 `idclip` cheat).
- **Cheats** (01 §9), including the group/"first only" order.
- **Pictures:** the full software renderer (all view sizes, low detail, the shadow effect, the inverted invulnerability colours,
  the light visor, player colours), the screen melt, and the status bar with the **visibility meter** drawn last. Also the HUD
  messages, the automap (with `iddt`), all menus (new game, options, load/save with descriptions, quick save/load, gamma, sizes,
  volumes, quit messages), the intermission (including the Doom 1 map screen) and the finale (text screens, bunny scroll, cast).
  The title loop with pages and demos, and ENDOOM printed on quit.
- **Window:** SDL2, scaled to 4:3, resizable. Keyboard and mouse use the config bindings (arrows, Ctrl fire, Space use, Alt
  strafe, Shift run, `,` `.` side steps, 1–8 weapons, Esc menu, Tab map, F1–F11, Pause, F12 spy). Mouse look turns; `-novert`
  turns off mouse forward/back. Timing is 35 commands per second, as in 01 §3.5. The engine draws only after tics and does no
  catch-up beyond 3 waiting commands.
- **Sound:** all ch.11 rules (8 channels, priorities, distance and separation, the map-8 rule, display draws). Effects play
  through an SDL2 audio callback that pulls from the mixer. Music comes from the MIDI lumps, played by an FM synth driven by
  `GENMIDI`.

## 3. The stealth variant — where each rule lives

| Rule | Code |
|---|---|
| §1 visibility `v = ⌊L/16⌋ + 8e + m − s`, range `96(v−2)` | `Game::visibility`, `Game::sight_range` (`game/enemy.rs`) |
| §2 noticing (alive, sight, ≤64 always, ahead-only cone halving at 45°, zero at 90°) | `Game::notices`; `Game::sees` routes player bodies to noticing everywhere ch.06 asked for sight: look, chase, melee/missile range, refire, arch-vile. Blast sight is unchanged |
| §3 hearing (spread by 06 §1, no sound target kept; all objects in creation order; weapon reach; half at noise 2) | `Game::noise_alert` |
| §3 waking step 1 | `a_look` |
| §4 time last seen, giving up after 175 tics | `set_target` (every target assignment, including revenge, pain-elemental skulls and the arch-vile's corpse swap); the extra chase step in `a_chase` |
| §5 attacks from behind ×3 on unaware monsters | right after step 1 of `damage_mobj` (`game/inter.rs`) |
| §6 meter, cols 106–141 × rows 191–196, 18 segments, colours 112/231/176/100, 0 when dead | `ui/statusbar.rs` `draw_meter`, `meter_value` |
| §7 `lastseen` at object offset 120; recordings unchanged | `game/save.rs` |

## 4. How it was tested

### 4.1 Unit tests (`cargo test --release`: 23 tests, all pass)

**Stealth tests** (`src/game/stealth_tests.rs`) run on the real Freedoom 2 MAP01 with real objects. Each one checks a rule:

- **Visibility and meter**
  - The table of §1 at lights 0/47/96/160/255/300, still and moving. Extra light, shadowed, the clamp at 0, and the meter
    showing 0 for a dead player.
  - Every pixel of the meter rectangle for v = 12, and that nothing outside it is touched.
- **Noticing**
  - ≤ 64 units is always noticed, even in the dark and from behind.
  - The ahead-only cone: full range below 45°, half from 45°, 0 from 90° (both 89° sides checked). All-around ignores the cone.
  - Moving raises the range. A dead player isn't noticed.
- **Hearing reach**
  - Every weapon's reach (fist 0 … BFG 1536), with the "less than" boundary checked at 383/384 for the chainsaw.
  - The target is given and `lastseen` set.
  - Awake monsters don't hear.
- **Hearing through sectors**
  - A neighbour sector hears.
  - Behind sound-blocking lines the noise value is 2 and the reach is halved.
  - A closed door (ceiling down to floor) stops the noise.
- **Waking and giving up**
  - An ordinary monster that heard a shot wakes in the dark.
  - An ambush monster keeps its target but stays asleep until the player is lit up and it notices him.
  - A chasing monster that can't notice gives up 175–180 tics after it last saw the player and goes back to its spawn state.
  - While the player is noticed, `lastseen` follows the clock.
- **Backstab:** ×3 for unaware-from-behind. Not when the victim is aware (second hit), not from the front, not at exactly 90°, not
  when the attacker isn't a player.
- **Saving:** `lastseen` is written at offset 120. After loading the value is restored with no target, and saving again gives
  identical bytes.
- **DEHACKED:** the Freedoom patch for both IWADs (frames 47/48, the bright frames, `idclip`).

**Sound tests:** 13 tests for distance, separation, priorities, the map-8 rule, draw counting and the MIDI/MUS parsers.

### 4.2 Recordings

- **`demos/stealth1.lmp`** is my own recording on Freedoom 2 MAP01, Ultra-Violence, made only from keyboard input by the scripted
  runner (`demos/stealth1.script`). The player walks up the corridor and fires the pistol once:
  - Two ambush zombies in the next room hear it at 544 and 528 units (reach 640). One of them notices the player and wakes. The
    other keeps its target but stays asleep.
  - The player runs through the door into the lit hall, where three monsters notice him (no hearing involved). An imp and two
    zombies later lose him and **give up** after 175 tics; the log has `giveup` lines at tics 367 and 494. There is also infighting.

  `demos/stealth1.expected.log` is the stealth event log (`-stealthlog`) plus position and monster dumps at fixed tics.
  `tools/check_demos.sh` plays the recording and compares the log; the playback log is byte-identical to the one written while
  recording.
- **The Freedoom recordings** (DEMO1–4 of freedoom1, DEMO1–3 of freedoom2) all play to their end under the variant without error.
  Under the variant they leave the original course, as expected, because the game changes. Together they reach every rule:

  | Recording | hear | wake | give up | backstab ×3 |
  |---|---|---|---|---|
  | freedoom1 DEMO1 (E1M6) | 416 | 152 | 113 | – |
  | freedoom1 DEMO2 (E2M4, 3-player co-op) | 75 | 74 | 16 | **1** |
  | freedoom1 DEMO3 (E3M9, co-op) | 38 | 50 | 17 | – |
  | freedoom1 DEMO4 (E4M6, co-op) | 94 | 52 | 12 | – |
  | freedoom2 DEMO1 (MAP03) | 32 | 14 | 1 | – |
  | freedoom2 DEMO2 (MAP10, co-op) | 516 | 158 | 112 | – |
  | freedoom2 DEMO3 (MAP22) | 74 | 23 | 6 | – |

- **Base engine check without the variant.** A hidden test switch `-nostealth` turns the variant off, only to compare the base
  engine with the original recordings. With it the recordings play sensibly: the player picks up items along a route, opens
  doors and fights (screenshots in §4.3). None of the seven reaches an exit before the recording ends, and several end with the
  player dead. I have no reference implementation, so I can't prove they are exactly in step; see §6.
- **Saving and loading** (scripted run, menu F2 → slot → description): the saved file loads back with `-loadgame 0`, and the
  dump shows the same `lastseen` values (45 and 60) with no targets.

### 4.3 Pictures

The headless runner (`-headless -script file`) takes `shot` commands. The PNGs I wrote and looked at:

- title page and menu
- the corridor of MAP01 while running (meter higher) and standing (lower)
- the automap
- view sizes from small to full width
- the intermission, the next map after it, and the E1M8 finale text at three moments
- the Freedoom demos at many tics, with and without the variant

I checked the meter pixel by pixel in a real screenshot: v = 8 in light 128 standing still showed 4 green and 4 yellow segments
on black, with grey unlit segments. The agents that wrote the renderer and the UI also rendered every thing position of all 68
maps at 8 angles and 4 sizes with no crash, and checked the status bar, faces and palettes pixel by pixel.

The debug hooks `-rendertest`, `-uitest` and `-ui2test` still pass after integration.

### 4.4 Window

The window was tested under `xvfb-run` with scripted keys through the real SDL event and timing loop:

- title → Esc → New Game → episode → skill → walk → Tab automap → F2 save (typed description) → F3 load menu shows it → Esc →
  Quit → `y`
- The program exits with status 0, writes the config and prints ENDOOM.
- 170 tics took about 5 s of wall time, 35 tics per second.
- Audio was checked with a probe that mixes output in the running game: music plays (RMS ≈ 800) and a pistol shot is mixed in.

## 5. How the game plays

The levels are the Freedoom levels, but the monsters are no longer psychic:

- **Light decides how far you are seen.** In a dim corridor (light 96) a standing player is noticed only within 384 units, and
  in near-darkness only on touch. In a bright hall (255) it is 1248 units, 1536 when moving.
- **Moving and shooting add to it.** Moving adds 3 to the visibility. A muzzle flash adds 8 per level of extra light, so firing
  makes you a beacon for one or two tics.
- **Where monsters look matters.** They notice you fully only in a 45° cone ahead, at half range out to 90°, and not at all
  behind. Sneaking up on a sleeping monster from behind works.
- **Gunfire carries only so far:** 640 units for the pistol, 1024 for shotguns and rockets, 1536 for the BFG. Closed doors stop
  it, and sound-blocking lines halve it. The fist is silent.
- **A blow from behind does triple damage** on a sleeping monster. A punch or a well-placed pistol shot from beyond hearing range
  often kills outright.
- **Monsters that lose you for 5 seconds go back to sleep** where they stand, so you can break contact by running out of sight.
- **The meter** under the arms panel shows how visible you are right now: green is safe, yellow is visible, red is very exposed.

The result is a slower, more tactical Freedoom. Use dark sectors, stand still to fade out, approach from behind, and pick fights
with the fist or chainsaw when you want to stay quiet.

## 6. Ambiguities, contradictions and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §1 / §2 | Voodoo doll (extra body of a player) as target | Distance and sight use the doll, visibility uses the player it belongs to (its sector light comes from the real body) |
| VARIANT §3 | Objects with *not in sector list* aren't "in the list of a sector" | They never hear |
| VARIANT §3 | "the weapon carried when the shot is heard" | `readyweapon` of the shooter at the time of the noise alert |
| VARIANT §3 / 05 §0.2 | Spreading the noise needs openings; would it touch the global "last opening"? | The opening is computed locally, the global values aren't changed |
| VARIANT §4 | The arch-vile briefly makes a corpse its target to face it, then restores the old target | Both are target assignments, so the time last seen is updated (only when the restored target isn't none) |
| VARIANT §4 | Missiles, fire and spawn cubes get a "target" | They aren't monsters; their time last seen stays 0 |
| VARIANT §4 / 06 §5 | A dead player body isn't shootable, so step 4 of chasing (target lost) comes before the give-up step | The give-up step only runs if the target is still shootable. A monster whose target died returns to its spawn state as in the original, keeping the reference |
| VARIANT §5 | "cause" for hitscan attacks | The shooter itself (the inflictor passed by 05 §10), as in the original |
| VARIANT §6 | "drawn last" vs the menu | Last of the status bar; the menu and pause graphic still go on top (they are drawn after the status bar by 10 §0.4) |
| VARIANT §6 | Who is dead for the meter | `playerstate == dead` or health ≤ 0 |
| 12 §5.1 vs §5.2 | Empty weapon picture: −1 (§5.1) or state 0 (§5.2)? | State 0, which is what the original does and what §5.2 says |
| 01 §3.3 | Turbo mark (spec) vs the original's direct message | As the spec says: mark when forward > 50, message at the 32-tic check |
| 01 §1.2 | `-skill 0` gives skill −1 | Things with negative options are placed (bit 30 test); everything else follows −1 |
| 01 §7 | Title page timing | The counter goes down in the tic the page appears; the page lasts one tic more than the table |
| 04 §7.2 | Fog shift table for 180° and up | The table is used as given (including the 876761216 value) |
| 05 P_Move | `numspechit` can be −1 after a successful move | ≤ 0 means "no special lines" |
| 09 (renderer agent) | Texture columns no patch covers; reading past a lump; the "no limit yet" marker for upper clips; >128 visplanes | First composite column; 0 past the end; −2 for both limits; the fatal error is kept (it can be reached at E1M7 thing 302 and E2M1 thing 23 at some angles) |
| 10 (menu agent) | Help pages per version, short save files, graphics off screen in the menu | Ultimate: `help1` only; 1.9: `help2`+`help1`; Doom II: `help`. A file shorter than 24 bytes can't be loaded. Menu graphics are clipped instead of fatal |
| 10 (UI agent) | Closing the automap feeds key 0 to the cheats (1.9 sent 1) | Spec wins: 0 |
| 11 (sound agent) | Sound number 109; a channel freeing up when output is off | 109 does nothing and makes no draw. Channels are timed from the sound length, so channel use is identical with or without output |
| 16 | Versions other than 1.9 / Ultimate | Not emulated. `-gameversion` accepts only those two (fatal otherwise), since the Freedoom IWADs need no others |

## 7. Limits and what is missing

- **No real network game.** Multiplayer recordings play back (players 0–3, co-op and deathmatch rules), and `-solo-net` works.
  There is no packet driver, no `-dup`, and no consistency check over a network.
- **Joystick:** the first SDL joystick is used when `use_joystick` is 1. Axes are read as left/right and up/down, buttons
  follow the `joyb_*` settings. It is untested, because no joystick is available here.
- **Exact sync not proven.** Exact step-by-step equality with the original recordings could not be confirmed without a reference
  engine (§4.2). They play plausibly, but none reaches its exit.
- **Fatal errors save a recording in progress** with its end marker, as quitting does (tested with a script-triggered fatal error).

## 8. Tools

- `tools/gen_tables.py` regenerates `src/tables.rs` from `~/spec/data`.
- `tools/check_demos.sh` checks the recordings (§4.2).
- `tools/mapview.py` and `tools/darkspots.py` draw maps and list dark sectors, used to plan recordings.
- `tools/montage.py` tiles screenshots.
- **Headless runner:** `doom-rs ... -headless -script FILE [-tics N] [-stealthlog]`. Script lines are
  `<tic> down|up|tap <key>`, `type <text>`, `mouse dx dy buttons`, `shot file.png`, `print`, `dump [radius]`, `audio`, `quit`, and
  the debug-only `exit`, `teleport`, `light` and `god`. Only key input goes into recordings.
