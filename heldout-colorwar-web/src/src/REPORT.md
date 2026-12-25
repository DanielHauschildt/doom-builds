# Paint — report

The DOOM variant *Paint* (spec/VARIANT.md, with the views of spec/VARIANT-views.md) as an engine in WGSL compute shaders, with two
thin hosts: `doom-rs` (Rust + wgpu) and a web page (WebGPU).

## What is where

| | |
|---|---|
| `wgsl/` | all engine logic, hand-written WGSL: simulation (`sim_*.wgsl`), level loading, input/menus/cheats/automap keys (`input`), status bar, face, messages, intermission, finale, cast, sound start (`uitic`, `ui_core`), state check (`hash`), renderer for the four views (`ren`, `vis`, `known`, `prep`, `world`, `lines`, `sprites`, `seen`, `amap`, `hud`, `ui`, `keep`, `final`), sound mixing (`mix`) |
| `tools/build.py` | only concatenates WGSL per pipeline (`tools/pipelines.txt`), numbers named constants and turns `data/*.json` into `gen/tables.bin` |
| `tools/page.py`, `make-page.sh` | put the page together in `dist/` (shaders and tables go into `engine.js`) |
| `native/` | the native host: files, options, dispatches, read-back, writing hash lines, pictures, video and WAV |
| `web/` | the page: `index.html`, `host.js` (WebGPU), `page.js` (files, address options, keys/mouse, 35 Hz clock, sound output, saved games in IndexedDB) |
| `tools/test/` | test tools: `drive.py` (headless Chrome over the DevTools pipe), `page-hash.sh`, `page-play.sh`, `page.sh`, `native-demos.sh`, `raw2png.py` |

Build: `cargo build --release` → `target/release/doom-rs -iwad <file> …`; `./make-page.sh [iwad]` → `dist/` (copy or link
`freedoom2.wad` next to `index.html`, or use `?iwad=<address>`, or the file chooser).

### Design in short

- All state lives in one storage buffer of 1.6 M ints (globals, players, tables, task stack, object pool, level heap); the WAD
  (plus an appended recording) is a read-only buffer. The picture buffer (palette indexes, depth, screen layers, RGBA output, a ring
  of 16 picture slots for the native host, a 64-tic sound ring for the page) and a texture/sprite atlas built on the GPU at start
  are two more storage buffers.
- The simulation is a task machine on a single invocation: each tic pushes tasks (think, move, attack, sector movers, …) on a stack
  in the state buffer, and the three passes `sima`, `simb`, `simc` each run the tasks they hold until one of another pass is on
  top. A round is `input, load, sima, simb, simc, sima, uitic, hash, [gate + drawing passes by indirect dispatch], mix, tail`;
  a tic usually needs one round. Splitting the simulation into three shaders cut Chrome's compile time from about 105 s to about
  20 s (on SwiftShader) and keeps every single dispatch short.
- The hosts only poke a few numbers (options, number of tics to run, input events into a ring), dispatch rounds and read back the
  first 1024 ints, the ring of hash lines and pictures/sound. No game, render or random logic is in a host.

## What is implemented

1. **Game logic** of spec/00–16 plus all of VARIANT.md: paint squares, splats of every weapon and monster attack, drips, tank,
   storm meter and BFG rules, surrenders with flags, the ALL CLEAR countdown and leaving by holding use, diving (fill rate, speed,
   hiding from sight), being covered (protection, re-placement), giving up (use + dive held), section K of the state check.
   DEHACKED subset of spec/15. All options of spec/14: `-iwad -playdemo (lump or file) -timedemo -nodraw -statehash -statedump
   -maxtics -framedump (may be repeated) -videoout -audioout -screenblocks -detail`, plus `-view 0..3`, `-warp -episode -skill
   -nomonsters -respawn -fast -record`, and test aids (`-bot <mode>` plays by itself, `-automap`, `-trace`, `-allpictures`).
2. **Four views** (`-view`, Backspace in the game): first person (chapter-09 formulas, view sizes, low detail), third person,
   isometric, from above; painted floors with wavy edges and wet spots, wall splats with ragged edges and drips that move with
   doors, monsters orange by missing health in fixed blotches, surrendered monsters orange with a waving white flag, own/their
   shots orange/blue, burst of rockets, diver's bulge and wake and lowered eye, blue covered splats running off the screen and the
   blue flash, the dark-room light tables, known squares and painted squares in the automap, aiming mark, aiming line, mouse cross,
   HUD lines PAINT/LEFT/STORM, tank in the status bar, PAINTED row in the intermission.
3. **Page**: everything in BUILD.md 3: `?iwad=`, `freedoom2.wad` next to the page, file chooser, `warp`, `skill`, `view`, `demo`
   (and `screenblocks`, `detail`, `nomonsters`, `fast`, `respawn`; `hash` writes check lines and runs a recording as fast as
   possible; `canvas=2d`; `nolock`; `novert`), keyboard and mouse with pointer lock, diving (C or the right button), all views, menus,
   automap, sound, six saved-game slots in IndexedDB (compressed snapshots), 35 tics per second by the clock, clear messages if
   WebGPU or an adapter is missing or a file is not a WAD. Works from `file://` and any web server path (no fetch, no workers, no
   special headers). If the WebGPU canvas fails (it does in headless Chrome with SwiftShader), the page switches by itself to a
   2D canvas fed by the read-back picture.
4. **Sound** per spec/11: 8 channels, priorities, distance and stereo, mixed in `mix.wgsl` to 315 stereo s16 sample frames per
   tic at 11025 Hz; `-audioout` writes them in step with `-videoout`; the page plays the same samples through Web Audio. Sounds
   make their draws of the second random number generator even without an audio device.

## How it was tested

- **State lines**: the 8 demos of freedoom1/2.wad (38 897 lines) are identical with `-nodraw`, with pictures in every view, with
  `-screenblocks`/`-detail`, and between versions of the engine after every larger change (`tools/test/native-demos.sh`).
- **Own recordings** (made with `-bot` on IWAD maps and on generated test maps, then played back with `-playdemo`: the replay gives
  exactly the recorded lines in every case): 20 000-tic games on E1M1 (several skills), E1M7, E1M8, MAP07; maps covering level end
  by exit line, by button, by the ALL CLEAR countdown, by holding use, diving over the exit line, MAP06→text→MAP07,
  MAP30→cast, E1M8 finale, E1M9→E1M4; a 2432×1920 arena with all weapon pickups and 17 monster kinds where the bot used all 9
  weapons, fired the storm twice, was covered 51 times and dove for several hundred tics. Every rule of VARIANT.md was
  compared with the simulation code line by line. A secret exit (MAP15→MAP31) was only followed up to the text screen.
- **Pictures**: hundreds of `-framedump` pictures turned into PNG montages (all four views, IWAD demos and own recordings:
  painted floors near and far, paint edges, wall and door splats, partly covered and surrendered monsters, diving, being covered,
  storms, rockets, dark rooms, automap, menus, intermission, texts, cast). Problems found this way and fixed: splats that looked
  like jellyfish, too-white paint, washed-out surrendered monsters, an invisible diver's bulge, HUD lines under long messages.
- **Video/sound**: `-videoout` gives *n − 1* pictures for *n* lines (640×400 in views 1–3, 320×200 in view 0); the WAV has
  exactly 315 frames per picture and is not silent.
- **Chrome** (headless, SwiftShader WebGPU, driven over `--remote-debugging-pipe` by `tools/test/drive.py`): all shaders compile
  (Chrome's Tint needed a few extra parentheses); `?demo=DEMO1&iwad=freedoom2.wad&hash` and `?demo=DEMO4&iwad=freedoom1.wad&hash`
  give byte-identical check lines to the native program (2664 and 3136 lines), and so does DEMO1 played at the 35 Hz clock with
  pictures in view 2 (`&draw&view=2`). In live play the AudioContext runs and the mixed tics carry sound. Scripted play (`tools/test/page-play.sh`): walking,
  firing, view changes, mouse aiming with the cross in view 3, diving, automap, menu, saving a game with a typed name ("game
  saved." appears), walking on, loading it again (the position is back), Escape menu; screenshots looked at. Without WebGPU the
  page shows its message.

## Speed

Measured here on CPU-only GPUs (lavapipe for wgpu, SwiftShader for Chrome); a laptop GPU is much faster.

- `doom-rs -nodraw`: 400–1400 tics per second depending on the map (all 8 demos run in parallel in about 25 s).
- `doom-rs` with a picture every tic: 90–350 tics per second.
- Page on SwiftShader: about 22 tics per second while playing with pictures (below 35 only because of the software GPU), the
  hash check about 25 tics per second; compiling the shaders takes about 60 s on SwiftShader, a few seconds on a real GPU.

## Device limits the page needs

Only the WebGPU default limits: 4 storage buffers per stage (default 8), largest binding 50 MB (the atlas; default 128 MiB),
workgroups of at most 64 invocations, at most 4000 workgroups in one dispatch, indirect dispatch, no optional features. About
110 MB of GPU memory plus the WAD. Canvas format: the browser's preferred one (BGRA or RGBA).

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §4 | Monsters never die; what of things that depend on deaths? | Arch-vile raising never finds a corpse (plain chase); pain elementals never die so never spawn souls on death. |
| VARIANT §4 | What counts as a "monster" for LEFT and the countdown? | Objects that count as kills, plus lost souls (also in the limit of 21 souls). |
| VARIANT §1 | Countdown on maps with an Icon of Sin | No countdown if an Icon of Sin was placed. |
| VARIANT §6 | Covered player: which values stay | Checked object, found heights, ceiling line and touched-line count are restored around the teleport as written; the attacker is cleared at level start. |
| VARIANT §6 | Extra bodies of a player | Their damage ends before step 1 (no push, no draw). |
| VARIANT §3.2 | Weapons in co-op | Placed weapons stay in co-op as chapter 07. |
| VARIANT §3.3 | BFG pickup at meter 100, ammo checks of the BFG | Pickup gives no paint; the BFG shot's ammo check always succeeds; the next weapon is chosen without the BFG. |
| VARIANT §2 | Arch-vile blast after a mid-attack surrender | The splat and the 20 damage still happen, nothing after. |
| VARIANT §3.1 | Fist/chainsaw splat timing | Right before the strike, at the place in front before the body turns. |
| VARIANT §5 | Giving up | Sets the player's life state to "reborn"; the level reloads as after a death in chapter 01. |
| VARIANT §7 | PAINTED row in co-op and deathmatch | Shown in co-op (small text), not in deathmatch. |
| VARIANT §7 | Sound `slop` | Never played; the intermission's splat sound is unaffected. |
| VARIANT-views §1 | View 0 exactness | Uses the chapter-09 formulas but is a full redraw per column; walls repeat textures by their own height, no limits, no HOM; the fuzz pattern is hashed. |
| VARIANT-views §4 | Known squares at narrow places | Uses neighbour squares where one square holds several sectors. |
| VARIANT-views §4 | Keys W A S D | Also in views 0 and 1: W/S forward/back, A/D strafe (spec text only mentions views 2 and 3). |
| VARIANT §7 | Decorations that show blood | Hidden by a list of thing numbers (all corpses, gibs, impaled bodies, pools of blood). |
| spec/10 | idfa gives "all ammo" | Gives a full tank only (the other ammo has no use). |
| spec/10 | idclev to a missing map | Ignored rather than a fatal error. |
| spec/16 | Plutonia/TNT texts | Treated like Doom II. |
| spec/12 | Saved games | The page saves a snapshot of the state buffer (not the DOS file format, which a browser can't use anyway); wall splats are not saved, as VARIANT §8 says. The native program has no live play, so it doesn't save. |
| spec/10 | Status bar ammo | Shows the tank always. |
| not implemented | | Music, network play, chat, the turbo warning, joystick; the native program has no window (not required). |
