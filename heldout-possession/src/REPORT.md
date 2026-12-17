# Possession DOOM in Rust — report

## What is implemented

The whole engine, built from the texts in `~/spec`, with no outside code:

| Part | Where | Chapters |
|---|---|---|
| Fixed-point math, angle tables, both random sequences | `src/fixed.rs` | 02 |
| WAD files, maps, textures/flats numbering, blockmap, reject padding | `src/wad.rs`, `src/level.rs`, `src/assets.rs` | 03 |
| Data tables (embedded `data/*.json`, own small JSON parser) | `src/info.rs`, `src/json.rs`, generated `src/defs.rs`, `src/action.rs` | 00 §6 |
| Objects, states, physics, player movement, map things, rebirth | `src/game/mobj.rs`, `user.rs` | 04 |
| Collision, sliding, aiming, shots, use, blasts, crushing, sight, both overflows | `src/game/map.rs`, `maputl.rs`, `sight.rs` | 05 |
| Monsters and all attacks, last boss, Icon of Sin | `src/game/enemy.rs`, `actions.rs` | 06 |
| Weapons, items, damage, death | `src/game/pspr.rs`, `inter.rs` | 07 |
| Doors, floors, stairs, donut, ceilings, lifts, lights, switches, teleports, animations, scrolling, exits, timer | `src/game/spec/` | 08 |
| **Possession variant** (§1–§7, §9) | `src/game/possess.rs` + hooks in `user.rs`, `mobj.rs`, `inter.rs`, `map.rs`, `actions.rs` | VARIANT |
| 3D picture: walls, flats, sky, sprites, shadows, weapon, limits, border, melt; VARIANT §8 view | `src/render/` | 09 |
| Status bar (with host health / seconds left), messages, chat, automap (arrow follows host), menus, intermission, finale, picture composition | `src/ui/` | 10 |
| Sound engine (channels, priorities, distance, display draws; listener = host), FM music from GENMIDI (own OPL2-like synth), WAV writer | `src/sound/` | 11 |
| Game loop, commands, pending changes, title loop, level flow, fast monsters, cheats | `src/gameloop.rs`, `src/cheats.rs` | 01 |
| Recordings (`-record`, `-playdemo` lump or file, `-timedemo`, `-maxdemo`), saved games incl. VARIANT §9 fields | `src/demo.rs`, `src/savegame.rs` | 12 |
| DEHACKED subset | `src/dehacked.rs` | 15 |
| Version / edition detection | `src/version.rs` | 16 |
| Settings file `default.cfg` (+ `key_possess`) | `src/config.rs` | 01 §8 |
| Test interface: `-statehash`, `-statedump`, `-maxtics`, `-nodraw`, `-framedump`, `-videoout`, `-audioout`, `-screenblocks`, `-detail` | `src/statehash.rs`, `src/frontend.rs` | TEST-INTERFACE |
| SDL2 window, keyboard, mouse (grabbed while playing), audio | `src/platform.rs` (the only module that uses SDL) | |

The game (`src/game`) and the drawing (`src/render`, `src/ui`, `src/video.rs`) do not depend on SDL2. The game talks to sound
only through a queue of sound requests with position snapshots (`World::sound_events`).

Controls in the window: arrows walk and turn, Ctrl fires, Space uses, Alt strafes, Shift runs, `,` `.` step sideways, 1–8 choose
weapons, **q possesses / leaves the host**, Tab automap, Esc menu, F1–F11 function keys, Pause. Mouse: left fire, right strafe,
middle forward. The settings are kept in `default.cfg` (or `-config <file>`).

## How it was tested

- **Recordings of the IWADs.** All seven Freedoom demos (freedoom1 DEMO1–4, freedoom2 DEMO1–3) play to their end marker. The
  trace (`DOOMRS_TRACEPOS=1`) shows the player rarely pushes against a wall (about 1–2 % of moving tics), opens doors, kills
  30–86 monsters and dies shortly before the recording ends. These signs fit an in-step playback. There is no reference, so
  exactness can't be proven here.
- **Pictures don't change the game.** For every demo the state-hash lines are byte-identical with `-nodraw` and with
  `-videoout`/`-audioout`. *n* lines give *n* − 1 pictures and exactly 315 sample frames per picture.
- **Possession.** `tools/mkmap.py` builds test rooms; for that I wrote a tiny map builder: one sector, no splits. `tools/possess_bot.py` is a
  closed-loop bot. It replays the demo so far with `-statedump` (the JSON includes per player possession time and host
  number), then aims, wounds a monster to half health, walks up and presses the possess button, fights as the host and leaves.
  Recordings for 15 room setups are in `tests/variant/`. The bot took over zombieman, shotgun guy, chaingunner, imp, demon,
  spectre, cacodemon, hell knight, pain elemental, revenant, mancubus and SS soldier. I checked frame by frame:
  - the eye at the host
  - the host itself not drawn and the frozen body drawn
  - no weapon picture
  - host health and the seconds left in the status bar
  - both messages
  - the possession ending when the body is hurt and when the button is pressed again
  - host attacks going where the player looks, including revenant and mancubus missiles
  - the red flash when the host is hurt

  The 1050-tic time limit itself was not observed: in the one run that tried, other monsters killed the body first.

  A recording that saves while possessing (`poss_save.lmp`) writes a game that `-loadgame 0` resumes with the same host and
  possession time.
- **Level flow.** A deathmatch recording with `-timer 1` ends the level after 2100 tics, runs the intermission (buttons in the
  recording advance it) and continues on MAP02. The title loop cycles through pages and all demos (30000 tics headless).
- **Window.** With `SDL_VIDEODRIVER=offscreen` and the input script `tests/window_script.txt`
  (`DOOMRS_INPUT_SCRIPT=<file>`: `<step> down|up <key>`, `<step> shot <file.ppm>`, `<step> quit`) I drove title → menu →
  new game → walk/fire → automap → menu and looked at the screenshots. A frame renders in about 0.1 ms, so 35 tics per second
  is no problem.
- Pictures from many moments were converted to PNG and inspected (view sizes, low detail, border, sprites, sky, damage/pickup
  palettes, automap, menus, intermission, finale).

## Ambiguities and decisions

**Variant**
- **The q key.** VARIANT §2 gives the possess key `q`, but chapter 12 §2 ends a recording when `key_demo_quit` (also `q`) is held.
  A recording must be able to contain possessions, so while recording the quit key is ignored when it equals `key_possess`.
  To end a recording, quit the program instead.
- **§4 step 4 "when it walked in step 3".** I counted it as walked whenever the host was free and forward or sideways was not 0,
  even if all three moves were blocked. The host still starts its walking animation, like the player's own run state.
- **§4 step 3, floating host fully blocked.** It moves 4 units only if the last attempt says the host would fit at another
  height (ch06 §4.1 case 1).
- **Possession ending inside the player's turn.** Every later step checks the current host, so the rest of the turn runs for the
  body, as §7 says.
- **Host removed while alive.** §7 steps 1 and 3 happen. Step 2 doesn't, because the host is no longer in the level.
- **Host hurt.** The red flash and the attacker are updated after the damage rule, also when the hit kills the host.
- **Body hurt.** Damage to a voodoo doll lowers the player's health too, so it also ends the possession (§6).
- **Host missiles (§5).** When the shooter or the victim is a host, only the "same kind" exemption is dropped. A missile still
  never hits its own shooter; otherwise a host's missile would explode in the host at launch.
- **Chaingunner and mastermind refire.** They read the fire button after a special command has released all buttons.
- **State dump.** Besides the specified sections, the JSON has a `V` list with the possession values. The layout is free.

**Base game**
- **Decision #4 (14th touched line).** As the spec says, the "doesn't fit" mark is cleared.
- **Decision #5.** The table of chapter 05 §14.2 is followed literally.
- **Two-sided flag without a back side.** Where the original reads undefined memory (texture rule, lower-and-change neighbor,
  stairs), that line is skipped.
- **Returning switch sound.** It comes from a fixed point near (0,0), as decision #29 says.
- **Reading past a lump's end** (ch09 §7) gives 0.
- **Sprite replacement by `-file`.** It applies when more than one file is loaded. Version 1.2's sprite rule isn't emulated.
- **Automap closing when the local player dies.** This is detected in the status/automap ticker, not inside the kill rule. The
  automap arrow uses the host only for the local player.
- **Synthesizer.** The music synthesizer is a simplified OPL2 driven by GENMIDI (the synthesizer is free). Sound effects follow
  chapter 11 exactly as far as the start, stop and volume decisions go.
- **Sound with no listener object.** A sound started while the listener has no object plays centered at full volume. Sound
  number 109 is ignored.

**Not implemented**
- **Network play between computers.** The exchange of commands is free, so I left it out. The multiplayer rules themselves
  work: recordings with several players, `-solo-net`, deathmatch.
- **Screenshot.** The pending "picture of the screen" only shows the message; no file is written.
- **`-timedemo`.** It reports 0 realtics.
- **Joystick input.**
- **Menu during the melt.** In the window the melt is shown without the menu drawn over it.

## How the game plays

It plays like DOOM on the Freedoom maps, with one new trick. Wound a monster to half its health (watch it flinch), walk up to it
and press **q**. The view jumps into the monster, the status bar shows its health and a 30-second countdown in the ammo field,
and you walk at its speed and attack with its attacks:

- an imp throws fireballs where you look
- a demon bites
- a revenant fires its rockets
- a mancubus fires volleys

Other monsters ignore you until you hurt them, which starts fights among them. The danger is your own body, left frozen
behind and still shot at by everyone. The first hit on it throws you back, and the abandoned monster comes after you, dazed
for a moment. Possessing a cacodemon or pain elemental lets you float over ledges. The best use is to take over a big monster
near a group, turn the group against itself and return before the timer runs out.
