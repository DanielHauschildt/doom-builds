# Overhead — a top-down engine (binary `doom-rs`)

This is a Rust engine for the top-down variant in `~/spec/VARIANT.md`, which builds on `VARIANT-views.md` and the base description in
`~/spec/spec/`. The game is always seen from straight above with north up. You move with one hand and aim with the other, and
the body always shoots where it faces.

```
cargo build --release
./target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad
./target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -warp 1 1 -skill 4
./tests/run_checks.sh            # all automatic checks
```

Crates used: `sdl2` 0.37 (window, input, audio output), and nothing else. wgpu, pollster, bytemuck and hound weren't needed.
All drawing is done by the CPU into a 640×400 picture of palette numbers.

## 1. Layout

| Part | Folder | Depends on SDL2? |
|---|---|---|
| Game logic, chapters 01–08, 10 (state side), 11 (decisions), 12, 15, 16, variant §1–4 and §6 | `src/game/` | no |
| Drawing: top-down level picture (Views §4/§6, variant §5), status bar, menus, automap, intermission, finale, melt, PNG writer | `src/render/` | no |
| Sound mixer and music synthesis (MUS and MIDI through GENMIDI on an FM synth) | `src/audio/` | no |
| Time steps, script runner and headless runs | `src/driver.rs` | no |
| SDL2 window, keyboard/mouse/joystick, 35 Hz timing, audio device | `src/window/` | yes |

The game is one `Game` struct, and its rules are spread over modules by chapter. Objects live in an arena (`Vec<Mobj>`) and
carry a "removed" mark. Thinkers form a creation-ordered list of object or mover ids. That list is compacted after every tic, so
the order of turns is the creation order the spec asks for.

## 2. What is implemented

**Game logic (priority 1)**
- Fixed-point maths, angles and tables, both random sequences.
- Map loading.
- Objects and states, movement and collision including the overflow emulations of decisions 4 and 5, and sight.
- All monster behaviour, including the Arch-vile, the Icon of Sin and the boss deaths.
- Weapons and pickups.
- Damage, including the V1.2 rules.
- All sector movers, switches, teleports and lights, plus the light quirks.
- Specials, level flow, intermission and finale logic.
- The title loop, cheats, and version/edition detection (chapter 16).

**Variant rules**
- §1: command of north / east / facing.
- §2: body movement and the chainsaw pull.
- §3: making commands (keys, running, turbo, aiming keys, mouse pointer aim, strafe hold, joystick moves only).
- §4: a single straight aim for bullets and player missiles.
- §6:
  - Recordings are version 110 with 5-byte commands.
  - A version that isn't 110 is fatal for `-playdemo`/`-timedemo` and skipped in the title loop.
  - Saved games keep `version 109`.

**Recordings:** `-record`, `-playdemo`, `-timedemo`, `-maxdemo`, the quit key while recording, end marker, and chapter 12 end rules.
The program ends at the end mark without running that tic.

**Saved games (chapter 12 §4–6):** the exact byte layout is implemented, including the original mistakes:
- Paused lifts and fire flickers are not stored.
- Loading halves fast-monster durations again.
- The item respawn queue fills when the fresh level is removed.
- Targets are lost.

Saving and loading both work from the menu and with `-loadgame`. `-savedir` is supported.

**DEHACKED subset (chapter 15):** applied for Freedoom (and Hacx) unless `-nodeh` is given. It covers `Frame` (with the state-966 / fist
mistake), `[STRINGS]` with `*allow-extended-strings*`, backslash rules, the same-wording replacement and the `%s` checks for
QSPROMPT/QLPROMPT, `BGFLAT*`/`BGCASTCALL`, and `Cheat` (with `-nocheats`). Other blocks are skipped up to the next empty line.

**Pictures (priority 2):** a 640×400 frame.
- Rows 0–335 are the plan view at scale *k* ∈ {3/8, 1/2, 3/4}. It starts at 1/2 and changes with `-` / `=`.
- Floors are drawn with their flats and light. What is visible (line of sight not crossing one-sided or closed lines) is
  separated from what is known but not visible (12 tables darker). Known squares are 16×16 units per sector per player.
- Map lines are drawn in the Views colours, with key-coloured doors.
- Objects stand upright, sorted north to south, with their rotation, shadows and player colours.
- The aiming line, the target mark (4×4 brightest white) and the red edge warnings (PLAYPAL 176) are drawn. The pointer cross is
  shown while the mouse aims.
- The status bar, messages, menus, automap (lines seen by view 0's rules, bit 256), intermission, finale and cast are drawn at 2× scale.
- The screen melt runs in the window.
- `-headless -shotevery N -shotdir D` and the script command `shot name` write PNGs.

**Window (priority 3):** SDL2.
- The 640×400 picture is shown at 4:3 in a resizable window, with 35 tics per second and up to 3 waiting commands (chapter 01 §3.5).
- Keyboard input uses DOS scancodes. The mouse is relative and moves the pointer; the wheel changes weapons.
- A joystick works if `use_joystick=1`.
- Menus, saved games, the automap, pause, gamma (F11), quit with confirmation, and a config file (`~/.doom-rs/default.cfg` or `-config`).

**Sound (priority 4):**
- Effects follow chapter 11: channels, priorities, distance and the §5 rule of a listener facing 90°, pitch draws, and display draws
  even when silent.
- Output is mixed in `src/audio`.
- Music plays the Freedoom MIDI and MUS scores through the GENMIDI instruments.
- `-nosound`, `-nosfx` and `-nomusic` are supported.

### Controls (defaults, changeable in the config file)

| Action | Key |
|---|---|
| move north / south / west / east | W S A D (also `,` `.` for west/east) |
| aim north / south / west / east | arrow keys (diagonals by holding two) |
| aim with the mouse | move the mouse or press a button; any arrow key gives aiming back to the keys |
| fire / use | Ctrl or left mouse button / Space |
| run | Shift |
| hold facing (strafe) | Alt or right mouse button |
| weapons | 1–7, mouse wheel |
| zoom | `-` and `=` |
| map, menu, pause | Tab, Esc, Pause |

## 3. How it was tested

`tests/run_checks.sh` runs all of the following.

1. **Unit tests** (`cargo test --release`, 20 tests):
   - **Variant rules (`src/game/variant_tests.rs`):**
     - Walking speeds 25/50 and diagonals 18/35.
     - Turbo scaling and its limit.
     - Every facing-table entry used.
     - Aiming keys beat movement; strafe holds the facing.
     - Mouse aim, the 16-unit dead zone, and an aiming key stopping the mouse.
     - Body angle = facing × 65536; momentum added raw (east × 2048, north × 2048); state 149→150.
     - The chainsaw pull: no turn, a push of 100 × 2048 along the angle, no state change.
     - A monster 4.5° off the facing is not aimed at by the variant but is found by the base ±5.625° rule.
   - **DEHACKED:** the Freedoom patch values (states 47/48, picture 32773, cheats idclip/idspis, texts), and the parsing rules
     (case of `Frame`, number reading, line joining, `%` checks, the state-966 error ending the patch).
   - **Saved games:** saving, loading and saving again gives identical bytes on MAP01 and E1M3, and the game goes on afterwards.
   - **Sound:** stereo and distance numbers, channel and draw rules, music rendering (from the sound work).
   - **UI:** renders 23 PNGs of status bar, menus, automap, intermission, finale and melt, and checks a Doom II intermission → MAP02.
2. **Own recordings:** `tests/scripts/variant_play.txt` is a 3400-tic generated input script covering:
   - every movement direction, running and walking;
   - aiming keys while moving, mouse aiming with button presses, and strafe holding;
   - weapon changes, firing, use, and zoom.

   It is recorded on MAP01 at skill 3, at nightmare (the player dies and is reborn), and at skill 4 with `-turbo 150`. Each
   recording is played back, and the final state (tic, level time, health, kills, items, secrets, random index) must be identical.
   All three play back in sync. The file length matches 13 + 5 × tics + 1.
3. **The game files' own recordings:** DEMO1–4 of both Freedoom files are version 109. They can't be played under the variant
   (a fatal error, as required, which is also checked). To check the unchanged base rules anyway, there is a hidden test option
   `-classic`. It reads 4-byte version-109 commands and uses chapter 04 §9.3 turning and pushing and the base ±5.625° aiming.
   - All 8 recordings play to their end without error.
   - The traces (`-trace N`) show the players moving purposefully and killing steadily (e.g. Freedoom 2 DEMO1: 33 kills on MAP03,
     dying with 9 % health under fire).
   - There are no reference end states to compare against, so this is evidence, not proof, of exact sync.
4. **Pictures:** many PNGs were written and inspected:
   - the title pages and the title loop;
   - walking, firing, aiming right, mouse aim, zoom in and out;
   - the target mark, edge warnings during the Freedoom 2 DEMO1 fight, and Freedoom's "GOT THE MINIGUN!" text from the patch;
   - the save menu while typing, and the screens after saving and after loading;
   - the UI test set.
5. **Window:** with `SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy`, the same scripts run through the real window loop with the melt and
   audio enabled. `tests/scripts/saveload.txt` opens the menu, saves into slot 0 with a typed description, walks away, and loads
   through the menu. The player returns to the saved place and level time, exactly as in the headless run. `-timedemo` with
   drawing runs 900 tics in about 5.6 s (≈160 pictures/s, the floor pass of the level picture is drawn in parallel bands of 16 rows).

## 4. Ambiguities and contradictions, and the decisions taken

| Where | Question | Decision |
|---|---|---|
| Variant §3.4 vs Views §4 | Views lets the mouse aim end by other means; the variant says pressing an aiming key stops it | Variant wins: only an aiming key press stops mouse aim, and mouse motion or a newly pressed mouse button starts it |
| Variant §3.3 step 1 | Aiming keys held but cancelling each other (a = b = 0) | The facing stays. Step 2 (mouse) isn't tried, because "otherwise" refers to "an aiming key is held" |
| Variant §3.4 | Rounding of the pointer angle | Chapter 02 §5 angle ÷ 65536 rounded down, so straight north gives 16383 (allowed: "the rounding is free") |
| Variant §3.4 | Pointer motion vs mouse sensitivity | The pointer moves by raw picture pixels. Sensitivity has no meaning, because the mouse doesn't move the player |
| Ch. 12 §3.3 | Whether the tic that reads the end mark still runs | The program ends at once; that tic doesn't run (matches the recorded state exactly) |
| Ch. 04 | Initial life state of players before any game | "alive", so that a recording or `-playdemo` started before the first level doesn't trigger a reborn → load-level request that cancels the playback start (found by a failing playback test) |
| Ch. 12 §5.5 | "Paused" for ceilings in this implementation | A ceiling is paused exactly when its direction is 0 (that is how crush-stop leaves it); the offset-8 value is written from that |
| Ch. 12 §5.4 | Type numbers | Internal type numbers are the `things.json` order, written unchanged |
| Ch. 15 §4 | Backslash joining "before the line is looked at" | Joining is done for lines inside a text block, so a joined line can't become a comment, empty line or heading |
| Views §4 | Known squares after loading | Empty after loading (they aren't in the file) |
| Variant §5 / Views | Window shape | The 640×400 picture is shown stretched to 4:3, like the original 320×200 screen on a monitor |
| Ch. 01 §10 | Real network play | Not implemented (only `-solo-net`, the netgame rules within one program and multi-player recordings). The spec's network packet rules are thus untested |
| Ch. 11 | Channel end times | The game side works out when a sound ends from the lump length and a clock, because the mixer doesn't report back |
| Ch. 11 | `intro` vs `introa` | `introa` is played where present, because FM music is implemented |
| Ch. 10 (UI work) | Graphics outside the screen | They are clipped rather than causing a fatal error, and missing graphics are skipped |
| Ch. 10 | Arms panel holes | The bar is redrawn completely each picture (Views §2), so the known holes under the weapon numbers show after the first picture |
| Ch. 10 | Menu mouse timing | One wait timer: 5 steps after a movement, 15 after a button |
| Base demos | Cheats typed while recording | Like the original they aren't recorded, so such a recording goes out of step. The test recordings therefore avoid cheats |

## 5. How the game plays

The view is a plan of the level around you. Your marine stands in the middle, the level is lit by its own sector lights, and
everything you have seen but can't see now is darker. Walls are light grey and doors brown, with locked doors in their key colour.
Steps and ledges are thinner grey lines.

WASD moves you on the screen, independent of where you face. The arrow keys or the mouse turn the body, and the body shoots exactly
where it faces. A dotted line shows the aim, and a small white square marks the monster the next bullet will hit. Rockets and plasma
fly straight along the facing and only follow the target's height.

Monsters off screen that are after you show as red triangles on the edge, pointing at them, so you can turn before they arrive.
Running diagonally isn't faster than running straight, and moving doesn't turn you while the mouse or the aiming keys hold the facing.
This allows circle-strafing a Cacodemon while pouring fire into it, or backing away from a Revenant while shooting.

Zoom (`-`/`=`) trades overview for detail, and the automap (Tab) shows only the lines you've seen. Combat feels like a twin-stick
shooter while every monster, door and damage rule is classic Doom.
