# Hellforge — an engine for the Freedoom game files, in hand-written WebAssembly

Hellforge runs the Freedoom 0.13 game (`freedoom2.wad`, which plays as Doom II v1.9) in a web page. It is
built from the behavior description in doom-spec (chapters 00–16) alone. All game logic, data parsing and
drawing is WebAssembly written by hand in the text format (`src/wat/*.wat`, about 14,500 lines), assembled
with `wat2wasm`. JavaScript only loads files, passes input in, puts the picture on a canvas and plays
sounds. License: GPLv2 (see `~/spec/LICENSE-GPLv2.txt`). No game data is in the program: the WAD is read at
run time from `freedoom2.wad` next to the page.

## How to build and start

```sh
./build.sh                 # needs python3 (data generation only) and wat2wasm (WABT)
cp /path/to/freedoom2.wad dist/
# serve dist/ with any static web server and open index.html
```

`build.sh` does three things:
1. `tools/gendata.py` turns `data/*.json` into data sections (`build/data.wat`). This is the only generated
   text, and it is data only.
2. A paren checker (`tools/parencheck.py`) checks the module files.
3. It concatenates `src/wat/00_head.wat`, the module files in name order, the data sections and
   `99_tail.wat` into one module, assembles it with `wat2wasm` into `dist/engine.wasm`, and copies
   `src/web/*` (index.html, main.js, audio.js) into `dist/`.

`dist/` is ready to publish once `freedoom2.wad` is added.

Command-line options of chapter 01 can be given in the page URL, e.g. `index.html?-warp 5 -skill 4`,
`?-playdemo DEMO2`, `?-fast`, `?-nomonsters`.

## How to play

- **Keyboard:**
  - Arrows move and turn. Ctrl fires, Space uses (doors, switches), Shift runs, Alt strafes.
  - 1–7 choose weapons; `[` and `]` give the previous and next weapon.
  - Esc opens the menu; Enter and Y/N answer it. Tab shows the automap. F1–F11 work as in the original.
- **Mouse:** click the picture to capture the mouse (pointer lock).
- **Touch (phones):** a stick at the lower left moves and turns. FIRE, USE and WEAPON are at the lower right;
  MENU, Y and ENTER are at the top. The touch stick sends arrow keys, so it also moves through menus.
- **Cheats** are those of chapter 01 §9, with the codes changed by Freedoom's patch.
- **Saved games and settings** are stored in localStorage. If the sandbox forbids that, they are kept in memory.

## What is implemented

| Area | Chapter | Files |
|---|---|---|
| fixed point, angles, both random sequences, WAD, level loading incl. reject padding, fake sector, sector boxes/centers | 02, 03 | 01–05 |
| objects, states, thinkers, movement, player movement, item/monster respawn, map things, player starts | 04 | 04 |
| position checks, moves, sliding, traces, aiming, shots, use, blasts, crushing, sight, both overflow rules (§14) | 05 | 10 |
| all monster behavior and actions, Icon of Sin, arch-vile, boss deaths | 06 | 20 |
| weapons, psprites, items, damage, death | 07 | 30 |
| doors, floors, stairs, donuts, ceilings, lifts, lights, teleports, switches, animations, scrolling, sector specials, level timer, movers in saved games | 08 | 40–41 |
| 3D renderer (BSP walls, visplanes, sky, sprites, masked walls, shadow pattern, player colors, weapon), textures with their quirks, view border, all view sizes and low detail | 09, 03 §4 | 50–54 |
| status bar (incremental drawing, face with display draws, palettes), messages and chat, automap | 10 §1–3 | 60–62 |
| menus, function keys, save/load menus, help, intermission (single/coop/deathmatch), finale and cast, screen melt | 10 §4–7 | 70–73 |
| sound channels, priorities, distance and direction, display draws for pitch, music selection; MUS and MIDI players in wasm; Web Audio output with a small synthesizer | 11 | 80, web/audio.js |
| game loop, ticcmds, game flow, par times, title loop with DEMO1–3, demo playback (incl. the 2-player DEMO2), saved games in the exact format, DEHACKED patch, cheats, settings file, display order, palette+gamma to RGBA | 01, 12, 15, 16 | 90–93 |

Not done:
- Demo recording, which was optional.
- Real network play. DEMO2's two players are emulated as in playback.
- `-file` PWADs and ENDOOM.
- FM synthesis with GENMIDI; the synthesizer is free per spec.
- Plutonia/TNT texts, which have no game file here.
- `freedoom1.wad` (Ultimate Doom) is only partly considered: the data paths exist, but it was never tested.

## How it was tested

- **Headless node runners** in `tools/`:
  - `t_demo.mjs`: runs the real tic loop without drawing and prints levels, demo starts and ends, and player state.
  - `t_frame.mjs`: runs the real `frame()` path and writes the picture as a PNG.
  - `t_render.mjs` / `t_render_all.mjs`: render views on all 32 maps at every view size and both detail
    levels, as a stress test.
  - `t_dumpmo.mjs`: dumps every object at a given level tic, to compare two runs.
- **Recordings:** DEMO1 (MAP03), DEMO2 (MAP10, two players) and DEMO3 (MAP22) all play to their recorded
  ends without errors. The players act sensibly the whole way: they fight (33, 15+41 and 21–28 kills), pick up
  items, open doors and move across the maps. The title loop cycled 40,000 tics (all demos several times)
  without errors.
  - There is no reference output, so exact sync could not be proven. In all three demos the player dies near
    the end of the recording.
  - DEMO3 ends differently when played alone (`-playdemo`) than after DEMO2 in the title loop. I traced this to
    the revenant's homing missile, which follows the game clock rather than the level clock (06 §6.4, "easy to
    get wrong" #6). The original behaves the same way, so this is correct.
- **Headless Chrome**, driven over the DevTools pipe (`tools/cdp_shot.mjs`):
  - Title screen, menu, demo playback and starting a new game with the keyboard (moving and firing). The
    pictures were checked as PNGs.
  - A phone-sized portrait window (390×844) with touch emulation: the picture keeps 4:3 and the touch
    controls are drawn under and over it.
  - No script errors were reported.
- **Sound:** checked in node (channel choice, volume, separation, music event timing). In Chrome the audio
  code ran without errors, but nobody listened to it.

## Speed

Measured headless in node on this machine; the browser numbers are similar:
- Rendering a full 3D view: about 0.25–0.45 ms per frame, 1 ms at worst.
- A full frame (tic plus drawing plus palette conversion) on the title/demo loop: about 0.1 ms.
- Running demos without drawing: about 10,000+ tics per second.

The page runs at a steady 35 tics per second and draws on every animation frame.

## Ambiguities and decisions (section — decision)

- **05 §13.2 step 2:** a line flagged two-sided but without a back side blocks sight, as the text says. The
  made-up sector is not used there.
- **05 §14.1, 14th touched line:** the "doesn't fit" mark is cleared to 0, so it is forgotten. The 13th line
  makes the movement crush.
- **06 §4.1 / decision 27:** if the touched-line count is −1 after a blocked move, there are no lines to use,
  and the step fails.
- **06, Icon of Sin:** up to 1024 target spots are kept. A division by 0 in cube timing gives 0.
- **07 §3.7:** a BFG ball without a shooter uses an object at 0,0,0 with height 0; there is no attacker.
- **08 §4.2 strobe:** a light that is neither bright nor dark goes dark ("otherwise").
- **08, two-sided lines without a back side:** for shortest texture, flat change and stairs, such lines are
  skipped. The neighbor search of decision 32 stops at the end of the last sector's list.
- **09 §10:** "where the put-together columns end" is taken as the unrounded data size.
- **09 §7:** a column without patches shows the first put-together column.
- **10 §2.4:** the chat shift table follows the spec ("others no change"), so `^` is not changed.
- **10 §4.2:** the mouse/joystick wait uses the game clock. Joystick buttons use the default settings.
- **10 §5.3:** completing a map above MAP33 is a fatal error, as written.
- **11 §5.1:** `introa` is not used, because the synthesizer isn't the FM one. Freedoom's music lumps are MIDI,
  so a MIDI player was added beside the MUS player.
- **12:** the network check value is stored but never compared, since there is only one computer.
- **15:** settings are written whenever one changes, because a web page never ends normally.
- **01 §7.1, quit:** the quit sequence runs, then the page shows a message and reloads.

## Layout of the source

- `docs/LAYOUT.md`: the internal contract (memory map, struct offsets, module API).
- `docs/lists/`: action, state, sound, thing and text numbers.
- `src/wat/`: the modules (core 01–05, map 10, enemy 20, weapon 30, spec 40–41, render 50–59,
  status bar 60–62, menu 70–73, sound 80, game 90–93, glue 97).
- `src/web/`: the page and its glue scripts.
