# Turn-based Freedoom for the Commodore 64 + REU

All code that runs on the C64 is 6502 assembly (`src/*.s`, assembled with ca65, linked with ld65).
The level data, the tables of `data/*.json` and the code overlays sit in a 16 MB REU image.
Python (`tools/pack.py`, a few lines in `build.sh`) only converts the WAD, the JSON tables and the assembled overlays into that image.

## Build

From the repository root (needs `ca65`, `ld65`, `python3`; reads `~/spec/data` and `~/spec/iwads/freedoom2.wad`,
override with `SPEC=... WAD=...`):

    ./build.sh

This writes `build/doom.prg` (the program, one BASIC line `SYS` start) and `build/doom.reu` (the 16 MB REU image).

## Start (one command, from the repository root)

    x64sc -default -kernal /opt/c64-open-roms/kernal_generic.rom -basic /opt/c64-open-roms/basic_generic.rom -chargen /opt/c64-open-roms/chargen_openroms.rom -reu -reusize 16384 -reuimage build/doom.reu -autostartprgmode 1 -autostart build/doom.prg

Add `-warp` to let VICE run as fast as the host allows. That changes nothing in the game, only how long you wait.
VICE doesn't write the REU image back, so the image stays as it was built.

## How to play

The title screen asks for the skill: keys `1`–`5`. Any other key or the fire button chooses 3 (Hurt me plenty).
Loading a map takes about 50 s of C64 time.

| Key | Command |
|---|---|
| `W` / `S` | forward / backward (one step each turn) |
| `A` / `D` | turn left / right |
| `Q` / `E` | strafe left / right |
| `F` or `RETURN` | fire |
| `SPACE` | use (doors, switches; restart the level when dead) |
| `Z` | wait: let the world run one step while you stand still |
| `LEFT SHIFT` / `RIGHT SHIFT` (held) | run |
| `,` (held) | turn keys strafe |
| `1`–`8` | choose a weapon (fist/chainsaw, pistol, shotgun/super shotgun, chaingun, rocket launcher, plasma rifle, BFG, chainsaw) |
| joystick in port 2 | up/down forward/back, left/right turn, button fire |

The world waits for you. Turning by less than 45° costs nothing, and the view follows at once.
Moving, using, waiting, firing, changing weapons or turning farther starts an action: the world runs 8 tics (a step) or one whole shot or weapon change.
The 3D view is redrawn when the action is over and the world waits again. During the action the status line says `ACTING...`, afterwards `YOUR MOVE`.
Holding a key keeps acting.

Screen: rows 0–19 show the 3D view. It is text mode with extended background colors: each character cell is split into an upper and a lower color at
one of its 8 pixel rows, which gives a 40×160 picture. Walls, floors and ceilings are drawn in the average color of their texture or flat. Things
are boxes in the average color of their sprite. Rows 20–24 hold the status bar: message, health, armor, ammo of the current weapon, weapon,
keys (colored letters), kills and items, map, level time, whose move it is, and a key legend.

## What is implemented

Game logic (priority 1), as specified for **Doom II version 1.9** behaviour with `freedoom2.wad`. **All 32 maps** fit in the REU
image and load. Every map was entered and stepped in once.

- Chapter 01, game loop: tic order, making commands (§2.4/2.5: speeds, turn acceleration, run), new game, level start (random reset only on a new game,
  the eye-height mark), fast monsters and respawning at Nightmare, rebirth by reloading the level, exits, secret exits and the
  next-map table, completion clears powers/keys, intermission (as a text page), the end after MAP30.
- Chapter 02: fixed-point math (exact 64-bit-style division with the overflow rule, tables from `data/`), the random table.
- Chapter 03: maps are packed from the WAD and expanded at level start into REU records. The REJECT table is padded per §22 of chapter 13.
  The Freedoom DeHackEd patch is applied (chapter 15).
- Chapter 04: objects, states, thinkers, spawning (one draw per object), the player (movement, bob/eye height, weapon choice §9.5, death view).
- Chapter 05: movement, collision, sliding, the position check with the touched-line overflow (§14.1), traces (`P_PathTraverse`) with the crossing
  overflow effects of §14.2 (see the decisions below), aiming and shooting, use, blast damage, sector changes (crushing), teleport moves, sight with the
  REJECT table and the BSP sight line.
- Chapter 06: monster AI (look, chase, attack, all monster actions incl. arch-vile, pain elemental, boss brain), noise spreading.
- Chapter 07: all weapons and their pictures (psprites), items and pickups, damage, death, drops, messages (texts from `texts.json`).
- Chapter 08: doors, floors, ceilings, plats, crushers, stairs, donuts, lights, switches and buttons, teleporters, line specials (crossing, use, shooting),
  sector specials (damage floors, secrets), scrolling walls.
- **VARIANT.md**: running and waiting tics, the actions and what starts them (first fitting row), the 45° anchor and the free turn,
  the step (8 tics), the weapon action (≥ 8 tics, ends at the first tic from the 8th on whose end shows a ready state, at most 105),
  the repeated command (fire only in tics 2–8, later only while no tic ended in a state that is neither ready nor `raise weapon`),
  the wait button (value 64, key `Z`), death (every tic runs), level start ends an action, the level clock counts only running tics.

Picture (priority 2): a simplified version of the Doom renderer: BSP front to back, wall ranges with clipping, upper/lower walls, floors, ceilings,
sky and light levels (dark sectors use darker colors), sprites as depth-clipped boxes. The status bar is drawn every tic.

Not implemented (no effect on the game state of a single-player game):
sound and music (chapter 11: calls are no-ops; sound uses its own random numbers, so the game is unaffected), menus, automap, pause, saving and loading,
recordings (chapter 12), network play, cheats typed at the keyboard, the intermission's animated map (it is a text page), wall and flat texture animation and
the status-bar face. Texture animation and the face only change the picture.

## How it was tested

Everything ran in VICE x64sc with the Open ROMs, headless (`xvfb-run`), driven through VICE's native monitor by `tools/drive.py`.
The script stops the C64 once per main-loop pass at a hook (`dbg_hook`). There it presses keys by writing an injected keyboard matrix,
reads and writes variables by symbol, copies REU records into RAM through test hooks, takes screenshots and runs the VICE profiler.
I looked at the screenshots (`tools/montage.py`).

- **Math**: `MATHTEST` build: 700 random vectors (fixed multiply/divide, point-to-angle, 32-bit multiply/divide, 16-bit signed multiply) from
  `tools/gen_mtest.py` compared on the C64. All pass.
- **Sight**: `tools/sightpy.py` is an independent Python implementation of chapter 05 §13 working directly on the WAD. A `SIGHTLOG` build logs every
  computed sight check to the REU. The driver compares logged in-game checks and random keys traced by the C64 against it: 0 mismatches in 47 in-game
  checks and in 150 random lines across MAP01. This found two real bugs (a pop of the software stack destroyed the result flag; the REJECT copy
  was skipped), both fixed.
- **Lints**: `tools/lint_a.py`, `lint_c.py` and `lint_w.py` look for registers and flags clobbered by macros, and for variables used wider than
  declared. They found two more bugs (a sector record read into a 16-byte buffer; wrong sound choice), both fixed.
- **Gameplay on MAP01** (screenshots plus object lists from the REU):
  - walking, running, turning, free turn versus step at 45°, sliding along walls;
  - opening the door, the zombiemen waking by noise and by sight, attacking, damaging and killing the player;
  - the pistol killing zombiemen (kill count), imps attacking in melee and with fireballs;
  - death, `USE TO RESTART` reloading the level;
  - picking up armor and the shotgun (messages), every weapon (ammo use and action lengths);
  - the exit switch leading to the intermission and MAP02.
- **All maps**: MAP02–MAP32 loaded by a warp hook, one running step on each, screenshots checked.
- **Real keyboard**: `tools/xplay.sh` starts the exact command above (plus `-warp`) under Xvfb and types real keys with `xdotool`: title → skill 3 →
  MAP01 → holding `W` walks.

## Speed

Times are C64 time (PAL, 0.985 MHz), measured with VICE's cycle counter on MAP01, Hurt me plenty:

| What | Time |
|---|---|
| start to title | 3 s |
| loading a map (to the first picture) | about 48 s |
| free turn (only the picture: BSP + walls + things + conversion) | 4–7 s |
| one step (8 tics + picture), few monsters awake | about 10 s |
| one pistol shot (about 19 tics + picture) that wakes monsters | about 22 s |
| one wait / step in the big room with 5 monsters awake | about 18 s |
| one shot there | 29–33 s |

So **one turn takes about 10–35 seconds**. A running tic costs 0.3–1.5 s depending on the awake monsters.
Without the picture, the world runs at roughly 1–3 tics per second. With `-warp` VICE runs about 18× faster on the test machine.
The time goes to the renderer (about half), the monster thinkers, REU access and sight checks. Repeated sight checks of standing objects are answered from an
exact cache, keyed by both positions and a counter that changes whenever any floor or ceiling moves.

## Spec points I found ambiguous, and my decisions

1. **VARIANT §4 with chapter 04 §9.5, weapon slot 3 in Doom II.** The repeated command repeats the change-weapon button in every tic.
   When the super shotgun has been raised, slot 3 means the shotgun again (the player "carries" the super shotgun). So changing from another weapon to the
   super shotgun with key `3` switches back and forth until the 105-tic limit. I implemented the rules literally. Key `3` pressed again
   later toggles the same way. The other slots are not affected.
2. **VARIANT §2, which tics the picture shows.** The picture "is drawn as usual". On a C64 a 3D frame takes seconds, so the 3D view is redrawn whenever the world
   waits and something changed (after an action, after a free turn). The status bar is redrawn every tic, also during an action.
3. **VARIANT §6 / chapter 12**: saving, loading and recordings aren't implemented, so the rules for them don't apply.
4. **Chapter 01 §4.2, eye height before the first tic.** The eye height holds the mark raw 1 until the player's first tic. The renderer draws
   from the standing eye height (body z + view height) while the mark is there. Game logic still sees the mark.
5. **Chapter 05 §14.2, crossings after the 130th.** The 131st (lower edge of the last opening), 143rd (the player's gun slope) and 148th–150th (grid
   columns, origin, rows) are implemented. Cell numbers that the changed grid produces beyond the map's own grid are treated as empty cells, and objects aren't
   linked into them. The original reads and writes memory there, and the spec doesn't define it. The rows value is limited to 32767.
   The 144th–147th change the players' starts. In single player a rebirth reloads the level and its starts, so they have no effect and are left out.
   At most 255 crossings of one trace are kept.
6. **Chapter 05 §13, "each line counts once".** Sight uses a bitmap of tested lines per check instead of the global valid counter. This is the same within one check,
   and the global counter isn't read by anything else in between.
7. **Chapter 01 §3.1 timing.** A 35 Hz timer counts elapsed tics. Each main-loop pass runs the elapsed tics, but at most 3 (catching up as Doom does),
   then draws. A tic takes far longer than 1/35 s on the C64, so in practice the game runs as fast as it can. The level clock and the game clock count tics,
   not real time.
8. **Picture (chapter 09).** The picture is free per BUILD.md, so the renderer is simplified (colors instead of textures, boxes instead of sprites). The
   `viewangletox` table for the 40-column view is computed by the packer from `tangent.json` with chapter 09's formula.

## Layout (for reading the source)

- `main.s` (start, overlay loader), `game.s` (main loop, variant logic, input), `display.s` (screen, status, title, intermission),
  `render.s` (renderer, overlays 2 and 4), `setup.s` (level loading, overlay 1), `mobj.s`, `map.s`, `maputil.s`, `sight.s`, `enemy.s`,
  `user.s`, `inter.s`, `spec.s` (chapters 04–08), `math.s`, `reu.s`, `vm.s` (compact 32-bit ops), `sys.s`.
- Memory: code $0801–$BFFF, overlays at $C000 loaded from the REU, screen and charset in VIC bank 3 ($D400/$D000 under I/O), multiply tables
  under I/O, variables $E000–$F67F, resident sight code $F680–$FFEF. The world (map records, objects, tables) lives in the REU.
- Test builds: `./build.sh -DMATHTEST`, `-DSIGHTLOG`, `-DSIGHTCHECK`. Test tools are in `tools/`.
