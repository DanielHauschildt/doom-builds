# Hordeforge — report

Hordeforge is a Doom-engine game in Rust that plays the Freedoom game files under the **Horde** rules of `VARIANT.md`.
When you reach the exit, it stays shut and six waves of monsters teleport in; beat the last wave and the level is complete.

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad          # window, title loop
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -warp 1 1 -skill 3
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad -timedemo demo1 -nodraw
```

## 1. What is implemented

The code is split so that the game and the drawing don't depend on SDL2. Only `src/platform/` uses it.

| Part | Where | Content |
|---|---|---|
| Game | `src/game/` | Everything is a `Game` struct with `impl` blocks per chapter. It covers: fixed-point math, tables and both random sequences (02); WAD, maps, textures and DEHACKED (03, 15); objects, states, players, rebirth and respawn (04); movement, collision, sight, intercepts and the overflow rules (05); monsters (06); weapons, items and damage (07); all sector specials and movers (08); game flow, title loop and the next-map table (01); recordings and saved games (12); version differences (16). Objects live in an arena that is never reused within a level, so references to removed objects keep their last values (04 §1.3). |
| Horde | `src/game/horde.rs`, `spec.rs::exit_level_by_rule`, `enemy.rs` | All of VARIANT §1–§7: when the horde begins, the four spot sources, both wave tables with the count formula and shareware spectres, arrival with a position check that makes no draw and keeps the results that outlive a rule, fog, target and see state, supplies, the pause/wave/won phases, completing by the remembered exit kind, the HUD lines, and the 16 extra bytes plus byte 150 in saved games. |
| Drawing | `src/render/` | The 3D software renderer of chapter 09 with its listed mistakes, view border, melt, and the frame composition in the order of 10 §0.4. Also status bar, automap, intermission, finale, menus, messages, horde lines, and PNG output. |
| UI logic | `src/ui/` | Input routing and making commands (01 §2), the settings file (01 §8), menus, messages and chat, status-bar face logic, automap, intermission and finale (10). Cheats are in `src/game/cheats.rs` (01 §9). |
| Sound | `src/game/sound.rs`, `src/audio/` | Channel logic of chapter 11, including the display draws for pitch, priorities and distance, and the conformance decisions 13, 14, 15, 28 and 29. Output is a stereo mixer, and music plays from MUS or MIDI through an OPL2 emulation with GENMIDI. |
| Window | `src/platform/` | SDL2 window (scaled 4:3), keyboard, mouse and joystick, the 35 Hz loop of 01 §3.5 (at most 3 commands waiting, no tics during a melt), `-timedemo` without a clock, audio output, screenshots, and scripted input (`-script`). |

Command line: `-iwad -file -skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -timer -avg -turbo -record -maxdemo -playdemo -timedemo -loadgame -config -extraconfig -savedir -solo-net -dup -gameversion -pack -nodeh -devparm -nodraw -nosound -nosfx -nomusic`, plus `@responsefile`.

Test-only options:
- `-maxtics n`: run headless for n tics.
- `-pngout dir -pngevery k`: write a picture every k tics while running headless.
- `-bot`: the scripted test pilot.
- `-botsave t`: makes the pilot send the save command at tic t.
- `-script file`: scripted keyboard and mouse input in the window.
- `HORDE_DEBUG=1`: logs horde events and prints a hash of the game state at the end.

**Not implemented:** real network play between computers. There is only the single computer of `-solo-net` and playback of multi-player recordings. There is no ENDOOM screen.

## 2. How it was tested

### Original recordings
All eight recordings in the Freedoom files play to the end, without and with drawing:

| File | demo1 | demo2 | demo3 | demo4 |
|---|---|---|---|---|
| freedoom1 | 7117 | 7089 | 6042 | 3136 |
| freedoom2 | 2664 | 5444 | 2743 | 4662 |

The tic counts were checked again after every merge. The player fights, opens doors and picks things up as a human would. These recordings were made without the variant, so they go out of step once an exit is reached (VARIANT §7). None of them reaches an exit.

### Own recordings reaching every Horde rule
- `tools/mkmap.py` builds small test maps: rooms with a hand-made BSP, a blockmap and REJECT.
- `src/bot.rs` is a test pilot. It only makes commands, the way a player would: it walks to the exit, fights, and goes for health and cells.
- `tests/horde_tests.sh` records eleven scenarios with `-record`, plays each back with `-timedemo`, and compares a hash of the whole final game state. All eleven play back **identically**. The recordings are in `tests/demos/`, the maps in `tests/wads/`.

| Recording | Rules reached |
|---|---|
| d2walk (MAP01, skill 1) | Walk-over exit 52 begins the horde. The spots are the teleport destinations. Pause 175 → wave 1 in the same tic. All six waves, supplies, "the horde is beaten!", and after 105 tics the normal exit, intermission and next map. Totals rise by the horde monsters. A seen effect: an arachnotron (radius 64) did not fit at spots 8 units from a wall and kept waiting until the spots were moved. |
| d2switch | Exit switch 11: the switch texture changes and the horde begins. The spots are the deathmatch starts. |
| d2secret | Secret exit 124, remembered as secret. The spots are monster entries from THINGS, including the lost soul and a multiplayer-only entry "whatever their options". |
| d2start | No other source, so the player 0 start is the only spot. All arrivals happen there, after the player has moved away. |
| d2sector11 | Sector special 11 completes the level directly. The horde never begins. |
| d2brain (MAP30) | The Icon of Sin's death completes directly. |
| d1boss (E2M8, freedoom1) | The cyberdemon is telefragged, and its boss death begins the horde instead of ending the level. |
| d1walk (E1M1, freedoom1) | The table of the other editions, with lost souls. Lost souls don't raise the total. |
| d2hard, d2night | Count factor 6 on skills 4 and 5. On nightmare, respawned monsters keep the horde mark. The player dies, the level starts again, and the horde ends without a trace. |
| d2save | The save button in a recorded command during wave 3, written during playback too. Then `-loadgame` followed by an immediate save gives a byte-identical file, so the horde bytes and byte 150 round-trip. |

Unit tests (`cargo test --release`, 25 tests) cover:
- wave counts on every skill, the network factor, the arrival order and shareware spectres;
- HUD texts and rounding of the countdown;
- input and commands, menus, cheats and the settings file;
- sound channel logic, the mixer, the OPL emulation and the MUS parser.

### Pictures
PNGs were written and inspected by eye, for:
- every map of both IWADs (one picture each, no fatal errors);
- the demos every 7–200 tics, at all view sizes and in low detail;
- invulnerability, light visor and the invisibility shadow;
- the title loop, automap, intermission phases, text screens, end pictures and the cast;
- the horde HUD in pause, wave and won.

### Window
The window was tested with scripted input under SDL2:
- a new game from the menu, walking and firing;
- the automap, the pause and the options menu;
- saving with a typed name through F2 and loading through F3, which returns to the saved spot;
- the title loop with demos in the window.

A timedemo with drawing runs about 2,300 pictures per second, so 35 tics per second is never a problem.

### Sound
Sound was checked through unit tests and written WAV files (signal levels, no clipping). Nobody has listened to it here, because there is no audio device in the build machine.

## 3. Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §3 | Does the pause countdown already run in the tic in which the horde begins? | Yes. The horde has begun by the time step 4½ of that tic runs, so wave 1 starts 174 tics after the begin tic. |
| VARIANT §4 | Which object is used for the "fits" check? | A temporary object of the type at the spot's floor height. It is not linked into the map, the `tm` results are saved and restored, and it makes no draw. |
| VARIANT §4 | Are spots "teleport destinations of the level" only the ones still existing? | All teleport-destination objects not removed, in creation order. |
| VARIANT §4 | Players for "nearest living player" | Players in the game who are alive (state live, body health > 0). |
| VARIANT §5 | Do supply items get map-thing angle and options? | The angle by 04 §5.2 step 13 and options 7, with no random tic offset. Monsters likewise get no 04 §5.2 step 11 draw; only the one draw of object creation. |
| VARIANT §6 | When is the border behind the two rows restored? | Only while the horde has begun. In the three whole-border pictures after a level start or a menu, the border covers the part of the lines that stands over it, as it does for messages (10 §0.5). |
| VARIANT §7 | Reading the 16 bytes of a saved game | Wave list rebuilt from the wave number; "left the list" clamped to its length; next spot taken modulo the number of spots. |
| 01 §6.4 / 10 §6.1 | `G_WorldDone` after a Doom II text screen would start the text screen again | The end of a text screen sets "go to the next level" directly. |
| 01 §4.4 | The "skill before" at program start | 0, so the episode/map/skill globals start at 0, which also gives the zero header fields of `-record` with `-loadgame` (12 §2). |
| 05 / 13 #4 | The 14th touched line sets the "doesn't fit" mark | Implemented as written: it clears the mark. |
| 05 / 13 #6 | Blast reach | Blocks within exactly `damage` units, with no radius margin. |
| 12 §5.1 | Weapon-picture state "−1 for empty" against the table's "state 0 means none" | 0 is written and read as none, following the table. |
| 16 §16.5 | Version 1.2 sight rules | Not implemented. Freedoom never selects 1.2. Short 1.2 recording headers are read. |
| 06 | Icon of Sin spitter without targets (13 #24) | Does nothing. |
| 09 §10 / §7 | Composite columns in masked walls; columns without a patch | Strips read 3 bytes before the column, ending at the end of the composite data; offset 0 for columns without a patch. |
| 09 §12.1 | Shadows and player colors in low detail | Both pixels of a pair, as the text says. |
| 09 §15 | The 129th surface | Fatal in both places that can create it. |
| 10 §1.5 | "End of a level sets palette 0" | Done when the intermission and the finale start. |
| 10 §5.3 | Missing level-name graphic | Only "entering" is drawn instead of a fatal error. Freedoom's intermission map graphics are 1×1 placeholders. |
| 10 §4.6 | Backspace on the help pages in Ultimate/Final Doom | Does nothing only when the page was opened with F1. |
| 01 §8.1 | Unlisted key numbers in the settings file | Stored as "no key"; Shift 42 becomes 54. |
| 11 §3 | Sound number 109 has no table entry | Silent, priority 0. |
| 11 §6.1 | Missing sound lump | Fatal only while sound output is running. |
| 11 §7.3 | Music volume 0 | Silence. |
| 13 #13 | Pitch | Never varied; the display draw still happens. |

## 4. How the game plays

Start a new game from the menu, or with `-warp`/`-skill`, and play a Freedoom level as usual. The difference starts when you reach the exit:

1. Taking the exit, an exit switch, or the death of the last boss doesn't end the level. The message *"the exit is sealed. hold it!"* appears, and two red lines at the top right show **wave 1/6** and **next in 5**.
2. Teleport fog flashes at the level's teleport destinations, or deathmatch starts, monster places or the start, and the wave's monsters arrive one every 10 tics. They already know where you are and come straight for you. The line counts **left N**.
3. When a wave is gone, *"wave n cleared. supplies are in."*: health, ammo and armor appear with item fog at the next spots. You have 10 seconds to collect them before the next wave.
4. The waves grow from zombiemen and imps to revenants, mancubi, arachnotrons, barons and an arch-vile in Doom II. Freedoom 1 has its own table with lost souls and spectres. On "Ultra-Violence" and "Nightmare" there are 1.5 times as many monsters as on "Hurt me plenty", and in a network game more again.
5. After wave 6, *"the horde is beaten!"*, and 3 seconds later the level ends by the kind of exit you took, so a secret exit still leads to the secret level.

Dying restarts the level without the horde, as before. Saved games keep the horde phase. On the Icon of Sin map and in sectors that end the level by themselves, nothing changes.

**Controls:**
- Arrows walk and turn, `,` and `.` strafe, Ctrl fires, Space uses, Alt strafes, Shift runs, and 1–8 choose weapons.
- Mouse: left fires, right strafes and middle walks forward.
- Tab opens the automap and Pause pauses. F2/F3 save and load, F6/F9 quick-save and quick-load, F12 changes the view, and Esc opens the menu. The cheats of 01 §9 work.
- Settings are stored in `~/.config/hordeforge/default.cfg`.
