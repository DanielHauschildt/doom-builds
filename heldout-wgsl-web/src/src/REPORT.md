# LUMEN — report

LUMEN is an engine for the Freedoom game files that behaves like DOOM 1.9 (`~/spec/spec/*.md`). The whole engine
runs on the graphics card as hand-written WGSL compute shaders (WebGPU). JavaScript only loads files, decodes lumps into
flat arrays, passes input, dispatches the pipelines, shows the picture and plays the mixed samples. License: GPLv2 (`LICENSE`).

## How to build and start

- Build: `cd src && node build.mjs` (Node 18+, no packages). It writes `dist/`: one concatenated `.wgsl` file per pipeline
  (named constants substituted from `src/data/*.json`), `tables.bin`, `glue.json`, `pipelines.json` and the web files.
- Publish: copy `dist/` to any static web server and put `freedoom2.wad` next to `index.html`. All paths are relative.
  Embed it with `<iframe src="…/index.html" width="640" height="480" allow="autoplay"></iframe>` (any size; the picture keeps 4:3).
- Local test: `cd dist && python3 -m http.server` and open `http://localhost:8000/`.
- URL options (also useful for testing): `skill=1..5`, `warp=N`, `playdemo=1..4` (with `timedemo`: as fast as possible), `iwad=file.wad`, `nodeh`, `nomonsters`, `fast`, `respawn`,
  `autostart` (no Play click), `test` (every picture runs exactly 3 tics; deterministic), `nodraw` (test only: no 3D view / UI drawing).

## How to play

Click **Play**. Click the picture so it receives the keys. Arrows move and turn, Ctrl fires, Space opens doors and uses switches,
Shift runs, Alt or `,` `.` step sideways, 1–7 choose weapons, Tab shows the map, Esc opens the menu (Enter selects, Y/N answer).
Without a click on the picture the keys stay with the page; Esc never traps the focus. The game pauses while the tab is hidden.
The title loop (title picture, DEMO1, credits, DEMO2, …) runs until a key opens the menu.

## What is implemented

Everything that is engine logic is WGSL (`src/shaders/*.wgsl`, about 26 compute pipelines). JavaScript (`src/web/main.js`, ~470 lines)
parses the WAD directory, decodes lumps into flat integer tables (textures, flats, patches, sprites, sounds, the DEHACKED patch of
spec 15), uploads them, sends key events, dispatches the fixed schedule (`src/web/schedule.js`), shows the 320×200 picture with
a tiny palette shader and plays the mixed samples. The build script only concatenates WGSL files, substitutes named constants
and turns `src/data/*.json` into tables.

- **Simulation** (spec 01, 04–08, 12, 15, 16): game loop with pending changes, title loop, new game / warp / skill / cheats,
  thinkers, all mobj actions of Doom II (monsters, Icon of Sin, arch-vile, pain elemental, lost souls, boss deaths), player
  movement and weapons, items, damage, blocks/collision/slide/teleport, sight (BSP), line attacks and aiming, blast damage,
  all Doom II line and sector specials (doors, floors, stairs, donut, ceilings and crushers, lifts, lights, switches, exits,
  scrollers), both random sequences, demo playback (single player, cooperative and deathmatch recordings), intermission and
  finale flow, rebirth in single and network games. Fixed-point maths exactly as spec 02 (64-bit products and divisions
  emulated with 32-bit integers).
  WGSL has no recursion, so the mutually recursive part of a tic runs on an explicit stack machine kept in a storage buffer,
  spread over 7 group pipelines `simm0`–`simm6` that hand over to each other (`ARCH.md` explains it).
- **Renderer** (spec 09): BSP walk, walls with clipping and pegging, visplanes with the original span rules, sky, sprites and
  masked middle textures in the original order, weapon sprites, fuzz, light levels / colormaps, view size and detail.
  Several pipelines, the per-column work runs in parallel (`r_walls` 5×256, `r_planes` 4×128 workgroups).
- **Status bar, messages, automap, menus, intermission, finale texts and cast, melt wipe** (spec 10), with the original fonts
  and graphics of the WAD.
- **Sound effects** (spec 11): sound start decisions (distance, separation, priority, channel choice, display draws) in WGSL,
  8 channels mixed in WGSL at 11025 Hz stereo, played through Web Audio. Music is not played.
- **Page**: start screen with Play button and controls (nothing big is fetched and no audio created before the click),
  WebGPU and adapter-limit check with a one-sentence message, compile progress, 4:3 picture letterboxed into any iframe
  size, keys only while the picture has focus (Esc is never captured; the page keeps the focus otherwise), 35 tics/s
  from the wall clock, pause while the tab is hidden.

## How it was tested

Headless Chrome with the required flags (`--headless=new --no-sandbox --enable-unsafe-webgpu --use-webgpu-adapter=swiftshader
--enable-unsafe-swiftshader`) driven over the DevTools protocol by a small Node script (not part of the product):

- every pipeline compiles without errors (`ctest.html?f=…` compiles single modules);
- screenshots (read back from the 320×200 picture) of title, menus, levels with warp/skill options, automap, intermission;
- demo playback in the deterministic `test` mode (3 tics per picture), with `nodraw` for speed, while a `stat` pipeline
  writes level clock, kills, health, weapons, position and the random indices to a debug buffer;
- reviews of every simulation file against the spec chapters by separate reviewers (logic and stack-machine plumbing).

### Results of the recordings (freedoom2.wad, Doom II 1.9 rules)

| Recording | Map, skill, players | Result |
|---|---|---|
| DEMO1 | MAP03, skill 3 (Hurt me plenty), 1 | Plays to its end (2664 tics) and stays in step: 33 kills, every shot of the recorded player has a monster in its aim except one (26 of 27), the player dies 60 tics before the end of the recording. Identical result when it runs from the title loop. |
| DEMO2 | MAP10, Ultra-Violence, 2 (cooperative) | Plays to its end without errors, but **goes out of step** before tic ~400: the recorded player fires at empty space and dies at tic 695. |
| DEMO3 | MAP22, Ultra-Violence, 1 | Plays to its end without errors, but **goes out of step** between tic 414 and 542 (the player fires at a wall at 542 and dies at tic 849). |
| title loop | — | Title page (11 s) → DEMO1 → credits → DEMO2 → … with Doom II 1.9's 6 steps (DEMO4 is never played, spec 16 §16.5.19). |

The cause of the DEMO2/DEMO3 drift was not found. What was checked: every simulation file was reviewed against chapters
04–08 and 01/12 by independent reviewers, and every call site of the stack machine was audited for lost locals and
resume points (no finding); experiments ruled out the revenant missile timing (game clock modulo 4), the light
effects of sector specials 1/2/17, the noise spreading and the fixed-point helpers. The two failing maps share
features that MAP03 lacks (floating monsters, lost souls, hell knights, barons, pain elementals, mancubi, the player
teleport special 97, line special 23, sector specials 2 and 17), which is where further search should start. The test
tools (a DevTools driver, an aim probe pipeline and analysis scripts) were kept outside the product.


## Speed

Measured with SwiftShader (the GPU emulated on the CPU — the only adapter available here):

- Compiling all 26 pipelines in parallel: about 70 s with SwiftShader (the slowest single modules take 10–17 s there).
  Real GPUs compile much faster; the target of 15 s could not be measured.
- A picture with 3 tics took 0.1–0.4 s with SwiftShader (≈ 8–30 tics per second), dominated by the single-threaded
  simulation; the renderer pipelines are parallel. No single dispatch is long: every loop is bounded, and the simulation
  machine stops after 20000 steps per dispatch and continues in the next one (a tic may span several pictures; the order
  of the game is never changed by that).

## Limits needed

- WebGPU with default limits: 8 storage buffers per shader stage (exactly 8 bindings are used: 7 storage + 1 uniform),
  storage buffer bindings up to 64 MiB required (24 MiB is the largest buffer), workgroup sizes of at most 128 invocations (default limit 256).
  The page checks `maxStorageBuffersPerShaderStage` and `maxStorageBufferBindingSize` and names the missing limit.
- No optional features. Tested only with Chrome; the code uses only standard WGSL and WebGPU (no extensions),
  so Edge and Safari (with WebGPU) should behave the same.

## Ambiguities and decisions

| Spec | Question | Decision |
|---|---|---|
| 01 §3.1, 09 §13 | The frame loop of the original runs several tics and then one picture. On a slow GPU a tic can take longer than one frame. | The tic order is kept strictly: a tic that isn't finished continues in the next frame (phase counters in the game state); the clock then runs slow instead of skipping. |
| 11 §3 | Sound starts are decided at the moment of the call in the original, which needs the listener position at that time. | Starts are queued with the origin and listener positions taken at the call, and decided in order at the end of the tic. The display draws happen in the same order as in the original. |
| 11 | Music (MUS → MIDI synthesis) | Not implemented; priority 4 asks only for sound effects. |
| 12 §6 | Saved games | Not implemented: the load menu shows empty slots, saving does nothing. |
| 16 §16.2.3 | How to tell The Ultimate Doom | By the edition (retail = has `E4M1`); this is the rule for the Freedoom files. Other `-gameversion` values are not offered. |
| 16 §16.5.1 | Lost soul landing order | Doom II 1.9 (freedoom2.wad) order: land first, then reverse. |
| 13 #13 | Pitch variation | Not varied; the display draws are still made. |
| 10 | Melt while the menu is open | The menu is redrawn over each melt step (the original freezes it). |
| BUILD | "Keyboard only when the picture has focus" vs. Tab for the automap | Tab is captured while the picture has focus (it opens the automap); a click outside the picture gives the keys back to the page. Esc is never captured. |

