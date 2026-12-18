# Gloam — report

Gloam is an engine for the Freedoom IWADs, written in Rust following `spec/` (chapters 00–16), `spec/data/*.json` and the
"Views" variant (`VARIANT.md`). Build with `cargo build --release`; run with `target/release/doom-rs -iwad <file>`.
The only dependency is the vendored `sdl2` crate, used only by `src/frontend.rs`; the game, the drawing and the sound mixer know nothing about
the window.

## What is implemented

**Game (chapters 01–08, 12, 15, 16)** — `src/game/`
- Main loop, tics, commands (keyboard, mouse, joystick events), `-dup`, `-turbo`, consistency values, pause, game actions, level start/end,
  intermission/finale flow, demo sequence of the title loop. Both random sequences, 16.16 fixed point with wrapping overflow.
- Objects and thinkers, movement and collision, sight, monsters (all actions incl. Icon of Sin, Arch-vile, Pain Elemental quirks),
  weapons, items, damage, sector specials, doors, lifts, floors, ceilings, stairs, donuts, lights, teleports, switches, animated textures, scrolling
  walls, level timer (`-timer`, `-avg`), deathmatch modes incl. item respawn, cheats (`iddqd` … `idclev`, `idmus`, `iddt` in the automap).
- Recordings: `-record`, `-playdemo`, `-timedemo`, `-maxdemo`, `-netdemo` playback of multi-player recordings, quit at the end of a playback,
  timing output.
- Saved games in the vanilla format (`doomsav<n>.dsg`, `-savedir`, `-loadgame`, menu save/load/quick save), including the kept original mistakes
  (paused lifts and fire flickers not stored, item respawn queue filled by the removal on loading, fast-monster halving).
- DEHACKED subset of chapter 15: the IWAD's `DEHACKED` lump is applied (things, frames, weapons, ammo, pointers, sounds, texts, cheats, misc,
  par times); `-nodeh` turns it off. Game versions of chapter 16 via the IWAD and `-gameversion`.
- Not implemented: real network play over several computers (`-solo-net` gives a network game on one computer).

**View 0 (chapters 09, 10)** — `src/render/`, `src/ui/`
- Port of the software renderer of chapter 09 (BSP, clipping, visplanes with the original limits, drawsegs, masked middles, sprites with
  sorting and clipping, fuzz, translations, sky, light tables, low detail, view sizes 3–11), status bar with face logic, heads-up messages, chat,
  automap (all modes, marks, cheats), menus (incl. save/load, options, sound volumes, quit messages with sounds), intermission, finale, cast,
  screen melt with its `m_random` draws, palettes for damage/pickups/powers, gamma, screenshots as PNG.

**Views 1–3 (VARIANT.md)** — `src/views/`, view 1 also reuses `src/render/` in a "variant" configuration
- View switching with Backspace (`key_view`), `-view`, 640×400 screen with doubled 320×200 UI, status bar redrawn every picture, melt doubled.
- View 1: camera of §3 (walls in the way, smoothing, close camera, at-once placement), the chapter 09 renderer at 640×336 with a per-pixel depth
  buffer, no limits, textures repeating by their own height, brightness as for 320 columns, body drawn with chess pattern when hidden, aiming mark.
- Views 2 and 3: own floating-point rasterizer — subsector floor polygons, isometric walls table, fences, foot lines (view 2), map lines table with
  key colors and secret lines (view 3), dark spots, objects with the fixed viewing direction, visible/known layers, chess board rule, aiming
  line, zoom, mouse pointer.
- Lines marked as seen for the automap exactly as view 0 would (a mark-only pass of the view 0 renderer each picture).
- Controls of views 2/3 (§4 "Moving", "Aiming", "Commands"), becoming ordinary commands, so recordings play back the same in every view.

**Window (`src/frontend.rs`)** — SDL2 window "Gloam" (1280×960, logical 640×480, aspect corrected), keyboard by scan code, relative mouse,
35 Hz tics, melt, sound through an SDL audio queue (44.1 kHz stereo), settings in `default.cfg` (`-config`), scripted input (`-script`) and
screenshots (`-shots`) also in the window.

**Sound (chapter 11)** — `src/sound.rs`: 8 channels, priorities, distance attenuation and stereo separation, pitch variation, the sounds that
interrupt one another per object, volume settings, all from the local player's body (also in views 1–3). Music: the song selection and state
(`idmus`, level changes, pause) are kept, but no music is synthesized (no MUS/OPL synthesis) — music is silent.

## How it was tested

- **Own recordings** in `tests/demos/` reach every VARIANT rule that can affect commands (see table below). They were recorded headless with a
  scripted input (`-script tests/views_demo*.script -record`) while in views 2/3, then played with `-timedemo` in views 0, 1, 2 and 3: all four
  reach the same end state as the recording (position, angle, health, kills, random index). `tests/run_tests.sh` checks this, runs all six
  built-in demos of both IWADs to their end, and saves and loads a game.
- **Pictures**: headless runs write PNGs (`-shots t1,t2…`, `-shotevery n`, `-shotdir`, `-shotprefix`); `tools/montage.py` tiles them.
  I inspected many moments of the built-in demos (freedoom1 demo1/demo3, freedoom2 demo1/demo2/demo3) in every view, my own recordings, the title
  loop, menus, the automap, intermission and finale screens, and fixed what looked wrong (e.g. sprite offsets, gaps between floor polygons,
  visible-area edges, line widths, pointer, close camera).
- **Game sync**: the trace output (`-trace`) gives the state at each second and at the end; views were confirmed not to change it (the
  aiming-mark lookup once changed `validcount`; fixed, now all views give identical traces). A playback stops on the end marker without an extra tic.
- **Menus/automap**: `tests/menu.script` (headless) walks through the title, menus, a new game, the automap and the options.
- **Window**: under `xvfb-run` with `SDL_AUDIODRIVER=dummy` and `tests/window.script` (views 0–3, automap, zoom, menu), screenshots from the window
  checked.
- **Saved games**: `tests/save.script` saves via F2 into slot 0 with a description; the file has the layout of chapter 12 §5, and loading it with
  `-loadgame 0` restores ammo, position and the map, in views 0 and 2.
- **Sound**: `-wavout <file>` (headless) writes the mixer output; a playback of freedoom1 demo1 gives non-silent, stereo-separated sound
  throughout.

### VARIANT rules and how each was checked

| Rule | Check |
|---|---|
| §1 Backspace cycles views, also with automap and during playback; not with menu/chat; F12 handling | scripts in views_demo / window.script; playback with `-view` |
| §1 view not in recordings/saves | same recording gives identical end state in all views; save file has no view |
| §1 automap "seen" lines as view 0 | `-trace` prints the number of mapped lines; identical in all views for every recording (also freedoom2 demo1) |
| §2 screen, doubled UI, status bar each picture, pause sign, return to view 0 from black | PNGs in all views incl. pause and view changes |
| §2 own body, no weapon, muzzle flash as attack picture, 8 rotations by camera / fixed direction | PNGs of demos (shooting moments) |
| §2 per-pixel depth, shadow objects through light table 6, chess board for hidden player / visible shootable monsters (view 2) | PNGs |
| §3 camera place, walls in the way, smoothing, close camera, aiming mark | PNGs walking along walls and stairs in view 1 |
| §4 center height, no ceilings, sky floor black, brightness 31 − 2q | PNGs |
| §4 visible / known / unknown, known per player, cleared on level start and loading, computer map, narrow pieces | PNGs; load test |
| §4 aiming line, zoom keys (and their other meaning with automap/menu/chat), no sound | views_demo.script (zoom), window.script |
| §4 movement by screen direction, up 45°/90°, up 90° with automap open | views_demo.script, views_demo2.script; angle 45°→90° measured with the automap open |
| §4 mouse aiming, pointer, 2-second keyboard-fire rule, mouse button fire, strafe keeps direction | views_demo.script / views_demo2.script |
| §4 commands: turn rounding without carry, 25/50, side ≤ 40, turbo | views_demo2 recorded with `-turbo 120`; playback sync |
| §4 controls unchanged in views 0/1 and while watching another player | recordings switch to views 0/1 mid-way |
| §5 isometric projection, walls table, fences, foot lines, objects 3/4 px per unit | PNGs |
| §6 top projection, lines table and colors, key doors, secret lines, order, dark spots | PNGs |

## Speed

Measured headless on the development machine with `-timedemo` (every tic drawn; numbers include the game, the per-tic visibility/known-squares
update and drawing) and `-bench` (drawing time only):

| View | freedoom2 demo2, `-timedemo` | freedoom1 demo3, `-timedemo` | drawing only (`-bench`, freedoom2 demo2) |
|---|---|---|---|
| 0 | 187 fps | 237 fps | 2557 pictures/s |
| 1 | 148 fps | 206 fps | 635 pictures/s |
| 2 | 69 fps | 86 fps | 101 pictures/s |
| 3 | 76 fps | 97 fps | 117 pictures/s |

All views are above the required 35 pictures per second. In the window the game runs at 35 tics per second with one picture per tic.

## Ambiguities and decisions

1. **Chapter 12 §5.1 vs §5.2 — empty weapon picture.** §5.1 says a state is stored as −1 for an empty weapon or flash picture, §5.2 says
   "State 0 means none". I write 0 and on loading treat 0 and negative values as none.
2. **Chapter 12 §5.5 — floor mover layout.** The table gives the new flat as 2 bytes at offset 32 and the goal height at 34, size 42, so the
   following values are not 4-aligned. I followed the table literally (goal at 34, speed at 38, 42 bytes).
3. **VARIANT §4 — "narrow piece" of a sector.** I take a piece to be the part of one 16×16 square that belongs to a sector but holds none
   of that square's 9 points of this sector (computed from the floor polygons, pieces under 0.5 square units ignored). It becomes known when the
   nearest of the 9-point samples (from the piece's centroid) of the same sector, searched up to 8 squares away, becomes known.
4. **VARIANT §4 — visibility.** "Visible" is computed with 2048 rays around the body (interpolated between rays, up to 2048 units); squares are
   brought up to date within 1024 units of each player, which covers the whole picture at every zoom. The straight-line test is therefore exact
   only up to the ray spacing.
5. **VARIANT §4 — known squares when nothing is drawn.** With `-nodraw` the known squares are not updated; they don't influence the game.
6. **VARIANT §3/§4 — "after a teleport".** Detected as a jump of the body of more than 64 units in one tic (more than any movement can do).
7. **VARIANT §2/§3 — "every second pixel" / "chess board".** Pixels with (column + row) even are drawn.
8. **VARIANT §2 — "the floor it stands on never hides it".** In view 1 a floor or ceiling pixel only hides an object pixel if it is more than 24
   units nearer than the object's center; walls hide as usual.
9. **VARIANT §6 / §5 / §4 — colors.** The spec names colors, not palette numbers. Chosen (at light table 0): light grey 88, brown 69, middle grey
   96, dark grey 104 (lines), dark grey 100 (foot lines), blue 200, yellow 231, red 176 (key doors), dark red 189 (aiming line). "The brightest
   white" is the palette entry with the largest r + g + b.
10. **VARIANT §6 — key doors.** "A door that needs a key" is decided only by the line special list given there; the line must also be closed.
11. **VARIANT §2 — pause sign "where it does at view size 10".** Placed at the 320×200 position for view size 10 and doubled like the rest of the UI.
12. **Chapter 11 — music.** Selection and state are implemented; synthesis is not (the task's priority 5 asks for sound effects).
13. **`-timedemo` without a window** draws every tic into an off-screen picture so that its fps output means the same as in the window.
