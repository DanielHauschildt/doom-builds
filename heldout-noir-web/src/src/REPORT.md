# DOOM (Noir variant) in WGSL — report

## What is implemented

All engine logic is hand-written WGSL in `wgsl/` (about 4,400 lines). It runs in 20 compute kernels and keeps its state in storage buffers.
The hosts only move bytes, pass input, dispatch kernels and show or write the results.

| Part | Where | Notes |
|---|---|---|
| Start-up: WAD directory, textures, flats, sprites, sounds, DEHACKED subset (spec/15), editions | `init.wgsl`, `texcols.wgsl` | `-nodeh`, `-nocheats` |
| Game loop, input reports, commands, recordings, title cycle, menus, cheats, intermission, finale logic | `machine.wgsl`, `game.wgsl` | state machine with an explicit stack (`pc`, `stk`) |
| Level loading (spec/03), multi-patch texture columns | `load.wgsl`, `texcomp.wgsl` | |
| Level simulation: things, movement, combat, monsters, weapons, specials, movers (spec/04–08) | `play.wgsl`, `play2.wgsl` | |
| State hash and state dump (spec/14) | `hash.wgsl` | |
| Saving and loading (spec/12 §4–6) | `save.wgsl`, `unsave.wgsl` | byte-exact file format, including the original mistakes listed in §6.2 |
| Renderer (spec/09): BSP, walls, sky, floors, sprites, masked walls, shadow (fuzz), player weapon, all view sizes and low detail | `rend.wgsl`, `front.wgsl`, `cols.wgsl`, `rows.wgsl`, `mask.wgsl`, `fuzz.wgsl` | column and row kernels run in parallel |
| Status bar, messages, automap, menus, intermission, finale, help pages, screen melt, Noir palette conversion (VARIANT.md) | `ui.wgsl`, `uicols.wgsl`, `finish.wgsl`, `drawend.wgsl` | |
| Sound effects: start and update logic (spec/11), 8 channels, mixing to 11025 Hz stereo | `snd.wgsl`, `mix.wgsl` | |

The hosts:

* **Native** (`rust/`, binary `doom-rs`). Shaders and tables are built into the binary. Options: `-iwad -playdemo -timedemo -nodraw -statehash
  -statedump -maxtics -framedump -videoout -audioout -screenblocks -detail -skill -episode -warp -loadgame -savedir -nomonsters -respawn -fast
  -deathmatch -altdeath -solo-net -nocheats -nodeh -turbo -timer -avg`.
  Options for testing only: `-verbose`, `-trace`, `-track n`, `-rawout file` (palette numbers of every picture), `-allframes` (also
  records pictures outside of levels), `-exitlevel tic` (the level ends at that tic, to reach intermission and finale).
* **Page** (`web/`, built by `./make-page.sh` into `dist/`: `index.html`, `page.js`, `engine.js`, `shaders.js`). It loads `?iwad=<address>`,
  or `freedoom2.wad` next to the page. A file chooser and drag and drop also work. Address options: `warp`, `skill`, `demo` (a recording lump), plus
  `screenblocks`, `detail`, `turbo`, `timer`, `nomonsters`, `respawn`, `fast`, `novert`, and `hash` (plays the `demo` without pictures and offers
  the state hash lines for download; `hash=draw` does the same with pictures). Keyboard, mouse with pointer lock (click on the picture; Esc
  frees the mouse and opens the menu), sound through Web Audio, and saved games in IndexedDB, with a fallback to memory. Without WebGPU the
  page shows a clear message. It needs no special server headers and works under any path.
* **Scripts**: `tools/gen.py` joins the WGSL files, puts in named constants, turns `data/*.json` into one table and numbers the labels of the
  state machine. It also cuts the big `step()` switch into functions of at most 24 cases, with the most frequent labels in short loops of their own.
  `make-page.sh` runs it and copies the page.

Not implemented: music (not required); typing chat messages in network games (Enter only shows the last message again); `-left`/`-right`
(multi-screen views); `-devparm` frame dots; `-record` and `-maxdemo`.

## How it was tested

* **Demos** (`tools/demos.sh`): all 8 recordings of freedoom1.wad and freedoom2.wad play to their end marker: 7117, 7089, 6042, 3136 | 2664, 5444,
  2743, 4662 hash lines. The single-player recordings behave as intended: the player survives and kills what the recording expects
  (FD1 DEMO1: 84 kills). In the multiplayer recordings deaths and rebirths look plausible. One early desync turned out to be a Mesa compiler bug
  (see below), not a rule mistake. The hash lines are the same with and without drawing.
* **State hashes in Chrome** (`tools/hash-test.mjs`): the page gives hash files identical to the native program for FD1 DEMO1, FD1 DEMO4,
  FD2 DEMO1, FD2 DEMO3 and FD2 DEMO4.
* **Pictures**: contact sheets of `-rawout` pictures (`tools/sheet.py`) and Chrome screenshots were inspected. Covered: many maps of
  both games, all view sizes (3 to 11, high and low detail), sky, sprites, transparent walls, shadow monsters, weapon, status bar, messages,
  border, automap, menus, save and load menus, help, quit prompt, melt, intermission (statistics and "entering"), finale text.
  `-framedump` writes 64768 bytes, and `-videoout` writes 192000 bytes per picture.
* **Sound**: `-audioout` writes 315 stereo frames per picture (FD1 DEMO1: 7116 pictures, 2241540 frames), not silent and not clipped
  everywhere. In the page about 370 sound pieces were played in the scripted test.
* **Saved games**: a save command was patched into three recordings (single-player and 4-player). Each saved file was loaded with `-loadgame`
  and saved again at once: the second file is byte-identical. The state dump right after loading differs from the one before saving only as
  §6.2 says it should: targets, sector noise, random position, and what follows from those. Description at 0, `version 109` at 24, the first
  player at 52, last byte `0x1D`.
* **Scripted play in Chrome** (`tools/play-test.mjs`, `tools/misc-test.mjs`): title, menu, new game, melt, walking, firing (keyboard and
  mouse), automap, saving with a typed description, loading, help, quit. Also the no-WebGPU message, `warp=1 3&skill=4`, pointer lock and
  turning with the mouse. No WebGPU errors.

## Speed

* Native, llvmpipe on 96 CPU cores, eight runs in parallel: 500–1400 tics/s headless, and 200–290 tics/s with pictures and sound. The first run
  after a shader change spends about 35 s in Mesa's compiler. After that the shader cache makes start-up about 2.5 s.
* Chrome with SwiftShader (CPU): during play the page holds **35 tics/s** (`tools/speed-test.mjs`: 34.8 tics/s with pictures, about 25
  submissions a second). The play kernel costs about 25 ms per tic there, and a whole picture about 50 ms. Hash mode without pictures runs
  about 70 tics/s. The first start compiles the shaders, which takes about 40 s on SwiftShader (the play kernel is the biggest). A real GPU
  wasn't available for testing. The simulation runs in single-invocation workgroups, so on a GPU its speed depends on single-thread
  performance. There it does only one tic's work per submission during play, which should stay well under driver timeouts.

## Device limits the page needs

Everything fits in WebGPU's **default limits**, so the page asks for none. Storage buffers per stage: 6 (default 8). The biggest binding
is the game state with 26.8 MB (default `maxStorageBufferBindingSize` is 128 MiB). The others: the output with 16.3 MB, the renderer
with 3.7 MB, and the WAD plus 4 MB for a saved game. Workgroup sizes are at most 64. Only a game file bigger than about 120 MB would make the
page ask the adapter for more, and it does so only if the adapter offers it. The picture is read back and drawn on a 2D canvas: drawing
into a WebGPU canvas made headless SwiftShader Chrome destroy the device.

## Notes on the platforms

* **Mesa llvmpipe miscompiles deep control flow**: a `switch` with more than about 70 cases runs wrong cases. That's why `lspec` is a table,
  `step()` is cut into groups and `touch` is split.
* Chrome's WGSL compiler needs extra parentheses for mixed shift and compare expressions (`a < (b >> 2u)`).

## Ambiguities and decisions

* **14 §5, pictures outside levels**: "Pictures are written only while a level is played". So `-videoout`/`-audioout` skip intermission,
  finale and title. During a melt, the original stops the game until the melt is over, so natively only the finished picture of that tic is
  written. The page shows the melt in real time.
* **VARIANT.md and Freedoom's blue menu graphics**: `M_SKILL` and a few other Freedoom patches are pure blue, which the Noir rule turns
  nearly black. I kept the rule and didn't make exceptions.
* **12 §5.1 "color of the player"**: written as the player number. The player's colour is defined by that number.
* **12 §5.5 running value** for movers that can't pause (doors, floors, lights): written as 1, "running".
* **12 §4.2 description in a playback**: the file gets `NET GAME` unless a description was typed in the menu.
* **01 §2.1 mouse**: the page sends accumulated movement once per submission, times 4 (browser pixels are finer than DOS mouse counts),
  and the vertical axis moves forward and back as in the original (`?novert` turns that off).
* **Browser keys**: Esc is kept by the browser while the mouse is captured. Losing pointer lock therefore opens the menu. In full screen,
  keyboard lock is requested so that Ctrl+W and similar keys reach the game.
* **Page sound**: the engine mixes 315 stereo frames per tic (11 §6). The page queues them in an AudioContext at 11025 Hz with about
  60 ms of lead time.
