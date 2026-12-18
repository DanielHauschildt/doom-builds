# Hellgate — report

Hellgate is a Doom-compatible engine in Rust (about 17,000 lines) with the **Possession** variant (`~/spec/VARIANT.md`).
Build it with `cargo build --release` and start it with `target/release/doom-rs -iwad <file>`. It supports
`freedoom1.wad` (The Ultimate Doom rules) and `freedoom2.wad` (Doom II 1.9 rules).

## 1. What is implemented

| Part | Where | Spec |
|---|---|---|
| Fixed point, tables, two random sequences | `src/fixed.rs`, `src/data/tables.rs` (generated from `~/spec/data` by `tools/gen.py`) | 02 |
| Game files, maps, textures, version detection | `src/wad.rs`, `src/gfx.rs`, `src/game/level.rs`, `src/start.rs` | 03, 16 (Ultimate Doom and Doom II 1.9) |
| Objects, thinkers, movement, collision, sight, both overflows | `src/game/{mobj,map,maputl,sight}.rs` | 04, 05 |
| Monsters, weapons, items, damage | `src/game/{enemy,pspr,inter,user}.rs` | 06, 07 |
| Sector and line specials, movers, switches, animations | `src/game/{spec,doors,floors,ceilings,plats,lights,switches}.rs` | 08 |
| Game loop, pending changes, new game and level flow, title loop, cheats | `src/game/{gflow,setup,cheats}.rs` | 01 |
| Recordings (`-record`, `-playdemo`, `-timedemo`) and saved games | `src/game/{demo,save}.rs` | 12 |
| DEHACKED subset (also the patch inside the Freedoom files) | `src/info.rs` | 15 |
| **Possession variant** | `src/game/possess.rs`, plus hooks in `user.rs`, `inter.rs`, `enemy.rs`, `mobj.rs`, `map.rs`, `save.rs`, the status bar, automap and sound | VARIANT |
| 3D view | `src/render/` | 09 |
| Status bar, messages, chat, automap, menus, intermission, finale, melt, border | `src/ui/` | 10 |
| Deciding which sounds play, and music choice | `src/sound.rs` | 11 §1–5 |
| Sound mixing, MUS/MIDI scores, OPL2 FM synthesis with GENMIDI | `src/audio/` (pure Rust, chip emulation written from scratch) | 11 §6–8 |
| SDL2 window, input, sound output, 35 Hz loop, settings file | `src/platform/` (the only code that uses SDL2) | 01 §2, §3.5, §8 |
| Making commands from keys, mouse and joystick; settings | `src/input.rs` | 01 §2.5, §8 |

The game, drawing and audio code does not depend on SDL2. `src/game` knows nothing about drawing, and drawing writes to a
320×200 buffer (`src/video.rs`). The only crate used is `sdl2` 0.37 (with `raw-window-handle`).

### The variant in the code

- **Possess button (§2):** button 64 in the command, made by key `q` (setting `key_possess`, scan 16). It is handled after step 9
  of the player's turn, only for non-special commands, and the player remembers whether it is held.
- **Taking over (§3):** in `try_possess`.
- **Controlling the host (§4):** in `host_control`, which replaces step 4. Steps 8–10 are skipped and the body's slowing-down
  reads forward and sideways as 0 (`effective_cmd`).
- **Host actions (§5):** in `mobj_action` and the attack helpers:
  - look and chase do nothing; face only clears ambush;
  - refire follows the player's command;
  - missiles use the player-missile rule;
  - missiles from a host do hurt its own kind.
- **Floating host:** keeps itself 32 units above its floor, in `z_movement`.
- **Damage and blame (§6):** no revenge for a host. The red flash and attacker go to the player, and kills are credited to the
  player. Hurting the body ends the possession.
- **End of a possession (§7):** in `end_possession`, called on the button, timeout, body damage, player death, host death or
  removal. At level end every possession is cleared without these steps.
- **View, status bar, automap and sound (§8):** `view_params` gives the host's eye, no bob, extra light 0 and no weapon. The
  status bar shows the host's health and the seconds left. The automap arrow is at the host. The listener is the host.
- **Saved games (§9):** player offsets 216 and 228 and object offset 92, with the consistency fix-ups after loading.

## 2. How it was tested

**Built-in recordings.** DEMO1–4 of both IWADs play to their end markers under `-timedemo`. They are drawn, the player makes
plausible progress (kills, items, map changes), and they show no sign of desync.

**Variant recordings.** `tests/make_recordings.sh` uses a built-in test player (`-bot`, `src/bot.rs`) to make normal `-record`
recordings, and writes an event log (`-eventlog`) while recording. `tests/check_recordings.sh` plays each recording back and
checks that the possession events (take-overs, failures, ends with reason, host hurt, host kills, host deaths, level-end clears)
are identical. All **22 recordings pass**:
- `expire` (time runs out), `cancel` (button pressed again), `fight`, `walk`/`use`, `ud_e1m1`, `ud_e1m3` (Ultimate Doom
  nightmare), and `timer` (deathmatch time limit ends the level during a possession: the "cleared" event).
- `pos01`–`pos15` use the test file `tests/possession.wad`, made by `tools/testmap.py`. It has one room per map, each with
  one possessable type. All 15 possessable types are taken over and fight as hosts:
  - zombieman, shotgun guy, arch-vile, revenant, mancubus, chaingunner, imp, demon, spectre, cacodemon, baron, hell knight,
    arachnotron, pain elemental, SS.
  - The logs also show bodies hurt ending a possession, hosts killed by monsters, host kills credited to the player, failed
    attempts (`noway`), and pain elementals spitting lost souls.

To replay one recording:

```
cd tests/demos && ../../target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad -file ../possession.wad -playdemo pos10
```

**Saved games.** `tests/check_saves.sh` saves through the recorded save button while a monster is possessed, loads the slot
with `-loadgame`, and compares level clock, possession time and host position/health. They are identical.

**Pictures.** The headless runner writes PNGs at given tics. Add `-shots t1,t2 -shotdir dir` and run with
`HELLGATE_HEADLESS=1`; with `-nodraw` nothing is drawn. Screens I looked at include:
- demo moments in both IWADs: walls, flats, sky, sprites, weapon, status bar and messages;
- the view from a possessed cacodemon: eye at the host's height, no weapon, health 150% = the host's health, the ammo field
  showing seconds left, "YOU TAKE OVER THE BODY";
- the automap following the host;
- menus, intermission, finale, melt frames and the view border (checked by the UI work).

The title loop of each IWAD was drawn for 30,000 tics without a fatal error.

**Window and input.** The SDL loop was run with SDL's dummy video and audio drivers (no display is available here) and a key
script that goes through the full UI chain. It opened the menu, started a new game from it, moved, pressed `q`, and reopened
the menu. It runs at 35 tics per second (175 tics in 5.07 s) and its game state matches the headless runner tic for tic.

**Audio.** 13 unit tests cover MUS/MIDI parsing, GENMIDI, the chip, the music path and sound-effect panning
(`cargo test --release`). Rendered music (`-musicwav D_E1M1 out.wav 60`) was checked numerically: no clipping, plausible
timing and pitch. I have not listened to it.

**Not checked:**
- There is no reference engine or reference pictures here, so "exactly per spec" is established by following the spec rule by
  rule and by these consistency checks, not by comparison against the original.
- No real display or speakers were available. The window, mouse grab and sound output were only run with dummy drivers.
- Network play over a real network is not implemented. `-solo-net`, `-netdemo` and recordings with several players work.

## 3. Ambiguities and decisions

**Variant**

| Where | Question | Decision |
|---|---|---|
| VARIANT §2 vs 01 §8.2 / 12 §2 | `q` is both the possess key and the "end recording" key | The possess key wins. `key_demo_quit` defaults to no key; a recording ends by quitting or by `-maxdemo`. |
| VARIANT §2 | Possess button in a special (pause/save) command | Ignored entirely; the held state doesn't change. |
| VARIANT §3 | Wide monsters | The 64-unit aim meets an object's diagonal through its center (05 §8), so an arachnotron (radius 64) can only be taken over when aiming near its edge. Kept as specified. The test player aims beside the center. |
| VARIANT §4.3 | "Walked" for the walking picture | Only a successful move in step 3 counts; floating up or down when blocked does not. |
| VARIANT §5 | Host attacks without a target | Done literally: those needing a target do nothing. |
| VARIANT §5 | Refire with a special command | A special command counts as fire not pressed. |
| VARIANT §6 | Red flash when the hit kills the host | The flash and attacker are still applied to the player, after the death rule. |
| VARIANT §8 (status bar) | Face pain level | Uses the player's own health; only the health field shows the host's. The ammo field shows seconds even with fist or chainsaw. |
| VARIANT §8 (automap, network) | Other players' arrows | Only the local player's arrow moves to the host. |
| VARIANT §9 | Several objects marked for one player | Undefined by the spec; the last one in the file wins. |

**Base spec**

| Where | Question | Decision |
|---|---|---|
| 01 §1.2 `-timer` | In the original, `-timer` only counts if deathmatch is on the command line, so a deathmatch recording loses it | `-timer`/`-avg` are always stored. The limit counts only in deathmatch, checked at level start, so playback with the same options matches. |
| 12 §3.1 | A recording named like a map lump (e.g. `e1m1.lmp`) replaces the map | Kept as in the original; test recordings avoid such names. |
| 16 | Other versions (1.2–1.8, Final Doom, Chex, Hacx) | Not emulated. Their rules are not implemented, and they are detected as 1.9 / Doom II. |
| 01 §8.1 | Key mapping | By physical key position (SDL scancodes). Gray and keypad keys share codes 71–83. |
| 01 §7.1 | ENDOOM | Printed in color to the terminal, not drawn in the window. |
| 09 §7, §10 | Texture columns no patch covers; masked composite columns | Use the start of the texture's composed data; stop reading at the real end of the data. |
| 09 §15 | Rows past the bottom because of the view offset | Silently dropped, after the fatal-error check. |
| 10 §0.5 | Erasing message/chat strips | Restored every picture. |
| 10 §2.4 | Chat codes for Enter/Backspace | 13 and 127, as in the original. |
| 10 §4.5 | Height of a note | (line breaks + 1) × font height. |
| 10 §6.1 | Plutonia/TNT texts | Not used; the Doom II texts are. |
| 11 §6.2 | Output level and resampling | Free: linear interpolation, 44.1 kHz. |
| 11 §8.2 | Percussion channel on a volume change | MIDI channel 9. |
| 11 §8.2 | Music pause | Melodic notes get a key-off. |
| 11 §6.1 | Missing sound lump | Silent instead of a fatal error. |

## 4. How it plays

Start the game with `target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad` (or `freedoom1.wad`):
- the title loop runs the IWAD's demos and any key opens the menu;
- arrows move and turn, Ctrl fires, Space uses, Alt strafes, Shift runs, 1–8 choose weapons and the mouse aims;
- Tab opens the automap, Esc the menu, F1–F11 are the usual function keys;
- settings are kept in `~/.config/hellgate/default.cfg`.

**Possession:**
- Wound a possessable monster to half its health or less, walk up to it and press **`q`**.
- "YOU TAKE OVER THE BODY" appears, and for 30 seconds you see from the monster's eyes. Its health is in the health field and
  the seconds left in the ammo field.
- You walk at the monster's speed, turn freely, and fire with its own attack (imps throw fireballs, demons bite, mancubi fire
  volleys, arch-viles burn what you aim at, pain elementals spit lost souls). Use opens plain doors.
- Your own body stands frozen and other monsters keep hunting it. If the body is hurt, the possession ends at once. It also
  ends when the time runs out, when you press `q` again, or when the host dies.
- Afterwards the monster is dazed in its pain state and then hunts you. Kills made with a host count as yours.

It plays smoothly at 35 tics per second. With view drawing it takes about 0.13 ms per tic: a 5,444-tic demo plays in 0.7 s.

## 5. Useful options for testing

| Option | Effect |
|---|---|
| `-nodraw` / `HELLGATE_HEADLESS=1` | headless runner; `-nodraw` also draws nothing |
| `-shots t1,t2 -shotdir d`, `-shotall n` | PNG pictures of the screen at the given tics, or every n tics |
| `-statelog n`, `-monlog`, `-eventlog` | state, nearby monsters, possession events |
| `-script file` | timed key presses (`<tic> down/up <key>`, `type <text>`, `save <slot>`, `load <slot>`, `quit`, `exit`) |
| `-bot plan` | the test player (`hunt`, `fight`, `walk`, `use`, `wait`, `cancel@N`, `save@N`, `again`, `kinds=a/b`) |
| `-maxtics n` | stop after n tics |
| `-musicwav D_NAME out.wav secs`, `-sfxwav DSNAME out.wav` | render music or a sound effect to a WAV file |
| `HELLGATE_DUMMY=1` | SDL dummy drivers |
