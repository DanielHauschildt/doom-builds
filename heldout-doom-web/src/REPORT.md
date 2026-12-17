# DOOM in WGSL compute shaders — report

The source is in `src/`. `./make-page.sh` writes the page to `src/dist/`. `cargo build --release` builds the native check program, `src/target/release/doom-rs`.

## What is implemented

All of the engine is hand-written WGSL: 57 files, about 230 KB, assembled into 25 compute pipelines. The hosts only load files, pass input, dispatch, read back, show pictures and play sound.

- **Game logic** (spec 01–08, 12, 15, 16): the game loop and tics, fixed-point math and random tables, WAD loading, objects/thinkers/states, movement, collision and sight, monsters, weapons, items and damage, sectors, specials and movers, demo playback, saved games (the shader writes and reads the byte format), DEHACKED from the IWAD (the spec 15 subset, including Freedoom's own patch), and game versions/modes.
- **State hash and dumps** (spec 14): `-statehash` and `-statedump`, computed in a shader.
- **Renderer** (spec 09): BSP walk, walls, floors and ceilings, sky, sprites, masked middles, fuzz, light levels and colormaps, view sizes 3–11, low detail, palette flashes and gamma.
- **UI** (spec 10): status bar with face, HUD messages, menus (main, episode, skill, options, sound, load/save with typed names, help, quit and other questions), automap (follow, pan, zoom, marks, grid, overview, cheats), intermission, finale text, Doom II cast, pause, screen melt, and the cheats. The UI is drawn by a sequential shader that emits draw commands; a parallel shader carries them out, one invocation per screen column.
- **Sound** (spec 11): sound start/stop logic, channels, distance and stereo, mixed in a shader into blocks of 315 stereo s16 frames at 11025 Hz.
- **Native program `doom-rs`**: `-iwad -playdemo -timedemo -nodraw -statehash -statedump -maxtics -framedump -videoout -audioout -screenblocks -detail`, plus `-warp -skill -episode -fast -respawn -nomonsters -deathmatch -altdeath -timer -avg -solo-net -gameversion -pack -nodeh -nocheats -loadgame -savedir -turbo`. Development aids: `-script` (scripted keyboard and mouse input with screenshots), `-verbose`, `-budget`, `-rounds`. Shaders and tables are compiled into the binary.
- **Page** (`dist/`: `index.html`, `doom.js`, `engine.js` with all shaders and tables): runs from any web server and any path, with no special headers, and also from `file://`. It loads `?iwad=<address>` or `freedoom2.wad` next to the page, and has a file chooser. The address options `warp`, `skill`, `demo` (a lump name or an `.lmp` address), `fast`, `respawn`, `nomonsters` and `turbo` work like the command-line ones. It supports the keyboard and the mouse with pointer lock (buttons, movement, wheel for weapons), plus WASD / always-run / mouse-only-turns options. Sound plays through Web Audio from the shader's blocks. Saved games live in IndexedDB, and settings (volumes, sensitivity, messages, view size, detail, gamma) in localStorage. The page shows a clear message when WebGPU is missing, the adapter is unusable, the device is lost, or the file is missing. `?hash=<tics>` plays the demo headless and puts the state-hash lines in `window.hashLines`, for comparison with the native program.
- **Not implemented**: music (optional in spec 11; the shader tracks which music is wanted, but nothing plays it), demo recording (`-record`), chat in network games, and network play itself (only single-player and demo playback of multiplayer recordings).

### Architecture in brief
- All state lives in one storage buffer `g: array<i32>` (4.88 M words, 19.5 MB). The WAD is a second, read-only buffer. Tables from `spec/data/*.json` are turned into arrays by `tools/build.py`.
- Sequential game code is a state machine (`seq.wgsl`) with an explicit call stack, run by single-invocation pipelines. Each dispatch does a bounded amount of work (`G_BUDGET`), so no single dispatch runs long. Work that can run in parallel (texture composition, wall and floor columns, sprites, UI drawing, automap lines, sound mixing, colour conversion) runs in parallel pipelines that the sequential code hands off to.
- One submission runs the chain of pipelines many times (12–24 rounds) and then reads back a 4 KB status block. Readbacks are few: status, hash lines, frames and audio blocks.
- In the page, time comes from the host (`G_NOW`). The shader decides how many tics to run, makes commands from the input events, draws, mixes the audio blocks, and finally copies the finished picture with its real colours into `PRES`. The page shows `PRES` with a small render pass, or with a 2D canvas when WebGPU can't present to a canvas (as with SwiftShader in headless Chrome).

## How it was tested

- **Demos (priority 1)**: all 8 demos (DEMO1–4 of freedoom1.wad and freedoom2.wad) play to their end marker. The number of hash lines matches the end of each demo: 7117, 7089, 6042, 3136, 2664, 5444, 2743, 4662. Hashes are identical with and without pictures, and identical across the view sizes 3, 6, 10 and 11 and low detail (spec 14: "the lines must be the same with and without pictures"). `src/tools/test/demos.sh` runs them all.
- **Pictures (priority 2)**: I checked `-videoout` for all 8 demos (frames = lines − 1) and looked at contact sheets for fd1 DEMO1 and fd2 DEMO3. Walls, flats, sky, sprites, weapon, tints, face, messages and border all looked right. I also looked at `-framedump` at each view size. There is no reference picture in the sandbox, so the pixel-exact comparison was not possible here.
- **Sound (priority 4)**: `-audioout` writes 11025 Hz stereo s16 with exactly 315 frames per video frame (fd2 DEMO1 700 tics: 880 784 bytes). The audio is identical across view sizes and has a plausible level (mean −20.6 dB, peak −2.7 dB). Every `snd()` call was audited against spec 04–08.
- **Interactive parts** (native `-script`, and the page in Chrome): title loop, menus, new game, save with a typed name, load, quick save/load, quit question, help, options and sound menus, gamma, view sizes, low detail, automap with marks/grid/overview, cheats (iddqd, idkfa, iddt, idclev), pause, intermission (E1M2 and E3M8 stats, Doom II "entering"), finale text, and the Doom II cast. All screenshots were checked by eye.
- **Chrome** (headless, SwiftShader, driven over the DevTools pipe with `src/tools/test/*.mjs`):
  - All 25 pipelines compile. Chrome's parser is stricter than wgpu's, and needed parentheses in a few expressions.
  - State hashes from the page equal the native program's: the first 400 tics of freedoom2 DEMO1 and freedoom1 DEMO4, and two complete demos: freedoom2 DEMO1 (2664 lines, 159 s) freedoom1 DEMO3 (6042 lines, 556 s) and freedoom1 DEMO4 (3136 lines, 264 s), all lines identical.
  - Scripted play (`play.mjs`): title, menu, new game, walking and firing with the keyboard, mouse look with pointer lock, saving (stored in IndexedDB), reloading the page and loading the save, the automap, the iddqd message and god face, detail and settings persisted, `?demo=demo2&iwad=freedoom1.wad`, `?warp=1&skill=4`, the message shown when `navigator.gpu` is missing, and sound running (AudioContext at 11025 Hz receiving blocks).

## Speed

- Native program on this machine's software GPU (llvmpipe, 96 cores): fd1 DEMO1 (7117 tics) takes about 28 s for hashes only, and 58 s with `-videoout`. All 8 demos with video and audio in parallel take 84 s.
- Per drawn tic, the sequential work needs a median of about 10 chain rounds and at worst about 40 (measured over 1500 tics of three demos). The page runs up to 24 rounds per submission and adapts the count.
- In headless Chrome on SwiftShader (a CPU emulation of a GPU), the first compile takes about 75 s, mostly for the large sequential pipelines. Measured there, playing E1/MAP01 with pictures gives about 8 game tics per second (300 tics in 38 s, 2.7 pictures per second): slower than real time, because every shader runs on the CPU. Hash-only demo playback runs at about 11–17 tics per second. On a laptop GPU the same work is a few short dispatches per frame, but I could not measure that here: no real GPU was available. The design aims for 35 tics/s by batching all work of a frame into one submission with one 4 KB readback.

## Device limits the page needs

Within WebGPU's defaults:
- one storage buffer of 19.5 MB (the state), plus a read-only storage buffer the size of the WAD (freedoom2.wad: 28.8 MB). The defaults allow 128 MiB per binding and 256 MiB per buffer. Only WADs over 128 MiB would need a higher `maxStorageBufferBindingSize`, which the page then requests only if the adapter offers it.
- 2 storage buffers per shader stage, workgroups of 8 or 64 invocations, no optional features.
- the page requests no limits above the defaults for the Freedoom IWADs.

## Ambiguities in the spec, and decisions

1. **spec 10 §5.2, intermission pointer and splats**: in Freedoom, `WIURH0`, `WIURH1` and `WISPLAT` are 1×1 transparent pictures, so nothing visible is drawn. The rule was followed literally.
2. **spec 14 §5, melt in check runs**: "During a melt no tic runs. Its steps are drawn, and only the finished new picture is written." In check mode the melt's draws are made (they matter for later pictures through the random draws), but only the final picture of the tic is written. In the page the melt is shown step by step in real time.
3. **spec 01 §2.2, mouse movement "replaces" unused movement**: if a browser delivered movement events one by one, replacing would lose movement. The page therefore adds up the movement of one display frame and sends it as a single report.
4. **spec 10, Esc and the browser**: browsers use Esc to release pointer lock, and the page never sees that key press. When the lock is lost during play, the page sends Esc itself, which opens the menu as the spec's Esc would.
5. **spec 01 §8.2, settings file**: the native program never reads or writes a settings file, so the check runs always use defaults, as spec 14 demands. The page keeps the settings that the menus change in localStorage.
6. **spec 11, music**: music is described but optional, and the task asks for sound effects. The shader tracks the wanted music (`G_MUSICWANT`), but no MUS synthesis is implemented.
7. **ch05 §0.2 vs ch06 §1, noise and the last opening**: ch05 says that spreading noise doesn't change the last opening, but ch06 sends noise through the shared opening rule. The shared rule is used (`shaders/simlib.wgsl`), so noise does change it.
8. **ch05 §14.1 vs ch13 #4, more than 8 touched lines**: the 13th and 14th lines overwrite the crushing mark and the "doesn't fit" mark. It is decided as crushing = 1 and doesn't fit = 0 (`shaders/m_pos.wgsl`).
9. **ch05 §3.2 vs ch07 §5.1, pickup height**: ch05 says height plays no role, but ch07 refuses items more than the toucher's height above it or more than 8 units below. The ch07 rule is applied.
10. **ch03 §2.2 vs ch09 §5.5, line flag 16**: ch03 says the lower texture starts at the bottom edge, while ch09's table puts the top of a flagged lower texture at the front ceiling. ch09 is followed, since it is the renderer's own definition.
11. **ch10 §0.5 vs ch09 §14.1, redrawing the border**: ch10 says "is set", ch09 says "was set at the previous picture". The two differ when the automap is closed between pictures. ch09 is followed.
12. **ch12 §1.1, skill byte**: `-skill 0` gives skill −1, and the header byte's sign isn't stated. The byte is read unsigned and limited to 4.
13. **ch12 §1.3, a recording cut inside a command**: only a missing end marker is covered. The end of the file is checked only at the start of a command.
14. **ch06 §8, cube spitter with no spots**: it isn't stated whether the easy-skill switch flips before giving up. It flips first. With y momentum 0 ("the original crashes"), the division is skipped.
15. **ch11 §3, sound number 109**: the text accepts 109 although the last sound is 108. 109 is accepted, as written.
16. **ch10 §4.6, help pages, "Skull at"**: this could be read as the item position (with the skull 32 left and 5 up, as in §4.2) or as the skull's own position. Taken as the skull's position: it then lands in the corner, as the text says.
17. **ch11 §6.1, a missing `DS` lump**: this is fatal "unless sound is switched off". Sound counts as off when no sound is produced (no `-audioout`; the page always has sound on). So check runs without audio never stop over a missing lump.
18. **ch15 §2 vs §3, case of patch headings**: §2 allows either case for a heading's first word, but §3 implies that a wrong-case block opens without effect. Headings are compared in exact case.
19. **ch12 §3.1, `-netdemo`**: this option appears only there, not in the option list of ch01/ch14. It isn't implemented; `-solo-net` is.
