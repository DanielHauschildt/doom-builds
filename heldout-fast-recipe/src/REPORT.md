# doom-rs — report

A Freedoom engine in Rust built from the specification in `~/spec/spec`. The binary is `target/release/doom-rs`.
`cargo build --release` applies all build options by itself: fat LTO, one codegen unit, `panic = abort`, and
`target-cpu=native` set in `.cargo/config.toml`. The only crate used is `sdl2` (0.37, from the vendored set), for the window.

## What is there

- **Game logic** (chapters 01–08, 12, 15, 16): the tic loop, objects and thinkers, movement, collision and sight, monsters,
  weapons, sector specials, the title cycle, `-playdemo`, `-timedemo`, `-record` (with `-maxdemo`), `-nodraw`, and the
  DEHACKED subset of chapter 15. All 8 demos (DEMO1–4 of freedoom1.wad and freedoom2.wad) play to their end.
  Own recordings made with `-record` play back to the same end state: same tic, health and position.
- **Renderer** (chapter 09): BSP walls, visplanes and spans, sprites, masked walls, the weapon, shadows (fuzz) with the
  persistent 50-step pattern, player colors, border and melt, and all limits with their fatal errors. The memory quirks of
  §7 and §10 are kept: single-patch columns read on into the lump, the tail after the composite block, and composite
  masked columns read as strip heads.
- **UI** (chapter 10): status bar with diff drawing from the empty bar, face logic, messages and map title, automap
  (§3), intermission, finale text, bunny scroll and cast, the menus (main, episode, skill, quit and nightmare questions)
  and the pause picture.
- **Real-time play**: a 35 Hz loop with an SDL2 window (960×720, palette and gamma), keyboard input, command building
  per §2.5, and a settings file read from `-config` or `~/.doom-rs/default.cfg`. Without a display it runs headless.
- **Threads**: `-threads <n>` (default 12) is used for `-timedemo` with drawing (see the step "Parallel timedemo" below).
  `-threads 1` runs everything on one thread.

## Testing method

- **Frame hashes (`tools/compare.py`).** With `DOOM_FRAMEHASH=<file>`, the program writes one line per drawn picture:
  the game tic and an FNV-1a hash over all 64000 screen bytes plus the palette number.
  - `compare.py record <dir>` stores the hashes of all 8 demos.
  - `compare.py check <dir> [args]` compares a new build against them, frame by frame.
  - The reference was recorded once with the first simple version: single-threaded, direct drawing, no optimizations.
  - After every optimization step the check was run with `-threads 1` and with several thread counts (3, 4, 8, 12, 16).
    All 8 demos are identical in every frame at every thread count, including the final build.
- **Game state at the end.** With `DOOM_DEBUG=1`, the end of a playback prints tic, map, health, kills/items/secrets and
  position. These were used while fixing the game logic, and to check that own recordings play back to the same state.
- **Screenshots.** `DOOM_SHOT=<tics>` writes PPM screenshots, which were checked by eye: 3D view, status bar, messages,
  border, automap.
- **Input hooks.**
  - `DOOM_TESTKEYS` presses keys at given tics in a timedemo (e.g. to open the automap).
  - `DOOM_TESTINPUT="step:d|u:scancode,..."` injects key events into the real-time loop. This was used to test `-record`:
    walk, turn, fire, then end the recording with `q` and play the file back with `-timedemo`.
- **Timing (`tools/bench.py [reps] [args]`).** Sums the wall-clock time of the 8 demos, each a separate process, as
  `-timedemo DEMOn -nodraw` and as `-timedemo DEMOn`. It reports median and minimum over the repetitions.
- **Profiling.** `perf` isn't permitted on this machine. `DOOM_SAMPLE=<file>` starts a built-in SIGPROF sampler of the
  instruction pointer, and `tools/prof.sh` turns the samples into a function histogram via `addr2line`.

The machine is shared: the load average was between 7 and 18 during the measurements, so times vary by a few percent.

## Times after each step

Sums over the 8 demos in seconds. "draw" means `-timedemo` with every picture drawn completely; "nodraw" adds `-nodraw`.

| Step (commit) | nodraw, all threads | nodraw, 1 thread | draw, all threads | draw, 1 thread |
|---|---|---|---|---|
| Simple version: direct drawing, nothing parallel (52ac7f2) | 0.61 | 0.61 | 4.46 | 4.46 |
| Drawing recorded as commands, then executed | — | — | 3.85 | 3.85 |
| Commands executed by a thread pool, column partition, 8 threads | — | — | 11.0 (rejected) | — |
| Parallel timedemo with game copies, 8 threads | — | — | 2.59 | — |
| + vectorized composing, adopting complete frames | — | — | 2.08 | — |
| + mmapped WAD, faster lump hash, status bar lump cache (486195d) | 0.52 | 0.52 | 1.73 (8 thr.) | — |
| + lazy textures in stable memory, default 12 threads (bafc2e5) | 0.53 | 0.53 | 1.39 (12 thr.) | 3.53 |
| + composing fast path, subsector lookup with a hint (da6606a) | 0.49 | 0.49 | 1.29 | 3.50 |
| Final build without profiling code | **0.48** | **0.48** | **1.27** | **3.44** |

Thread count at the end, for draw: 8 threads 1.41, 12 threads 1.28, 16 threads 1.25, 24 threads 1.40. 12 is the default:
it is as good as 16 within the noise and leaves room on a loaded machine.

## What helped and what didn't

**Helped**

- **Recording drawing as commands and executing them in a tight loop** (4.46 → 3.85 s single-threaded). The renderer
  writes small `Cmd` records (column, translated column, shadow column, span) and `exec::execute` draws them in a second
  pass. This separates the decision logic from the pixel loops, and it is what made the parallel scheme below possible.
- **Parallel timedemo with whole-game copies ("replicas"),** the biggest gain (3.85 → 2.59 → 1.27 s).
  - Each of n−1 threads runs its own complete game copy: every tic, plus every UI draw, so the status bar's diff drawing
    and the persistent state stay exact. Each copy draws the 3D view only for every (n−1)-th frame.
  - Pixels written by the 3D view are marked in a coverage mask. UI patches drawn after the 3D view (messages, pause,
    menu) are marked in an overlay mask.
  - Everything from the first shadow command on (the "tail") is left to the main thread. The shadow pattern is global and
    sequential (§12.1), so only the main thread knows the right step.
  - The main thread composes the frames in order: a complete frame is adopted by swapping buffers; otherwise it blends
    using the masks, runs the tail with the true shadow step, and reapplies the overlay.
  - Replaying a tic (about 13 µs on average) is cheaper than copying the game state to another thread, so every copy
    simply plays all tics.
- **mmapped WAD shared by all copies, a faster lump name hash, and caching the status bar lumps** (2.08 → 1.73 s). Each
  game copy starts faster, and fewer lookups happen per frame.
- **Lazy texture building in stable memory blocks** (1.73 → 1.56 s at 8 threads). Each copy only builds the composite
  textures it actually draws, which cut its start-up from 16 ms to 5 ms.
- **Composing fast path** (1.39 → 1.29 s). In frames with a shadow tail whose 3D view still covers the whole view window
  (most of them), the main thread now takes the copy's screen from before the tail as it is. It copies only the area
  outside the view, runs the tail, and blends the overlay only if anything was drawn after the 3D view. This halved the
  main thread's work: the old path pulled four full-screen buffers from another core's cache.
- **Subsector lookup with a hint** (nodraw 0.51 → 0.48 s). `check_position` and `set_thing_position` first test whether
  the point is still in the mover's current subsector. Each subsector stores its path of (node, side) pairs from the root,
  and the hint check runs the same side tests the full walk would make, deepest node first. So the result is exactly the
  same, and a mismatch falls back to the full walk.

**Didn't help**

- **Thread pool inside one frame** (columns split between threads): 11 s against 3.85 s. Spinning workers and pinning to
  one L3 group didn't change the outcome. Moving the screen's cache lines between cores cost more than the parallel pixel
  work saved, and the serial parts (BSP, planes, sprites) got slower too. The pool is still in `exec.rs` but runs with one
  thread.
- **Compact 20-byte node array** for the subsector walk: no measurable change. Reverted.
- **Dropping the coverage mask** (measured with a deliberately wrong build): only about 5% of a copy's 3D time. Not worth
  replacing.
- **More than 12–16 threads**: copies compete for cache and memory bandwidth, and each copy's 3D frames get slower
  (117 µs per frame in a copy against 88 µs single-threaded, because the caches are cold when a copy draws only every
  11th frame).
- **Optimizing the pixel loops themselves** wasn't pursued. They take about a third of single-threaded drawing, and I
  estimate they already run at roughly 1.5 cycles per pixel, near the limit of their loads and stores. Gathers (AVX-512)
  would need padded flats and colormaps for little expected gain.

Optimization stopped after the last three ideas (compact nodes, dropping the mask, more threads) each brought less than 3%.

## Spec rules that block speed

- **The screen is never cleared, and old pixels stay visible** (HOM areas, the border drawn only `borderdrawcount` times,
  status bar diff drawing). Frame k depends on frame k−1, so frames can't be drawn independently. This is why the copies
  need coverage masks and why the main thread composes in order.
- **The shadow pattern runs on forever** (09 §12.1). It is never reset, and every shadow pixel reads pixels drawn earlier.
  All shadow drawing, and everything drawn after it, has to be done in frame order on one thread.
- **Display-side `m_random` draws** (the melt's 320 draws, chapter 09 §14.2) and the face's one draw per tic tie the
  display state to the game sequence. Copies must run the full UI for every frame, not just their own frames.
- **The status bar is drawn by difference against what is already there** (13 #31). Each copy has to draw the UI of all
  frames.
- **Memory quirks** (09 §7, §10): reading past column ends into the lump, the composite tail block, strip heads in
  composite columns. Textures have to keep their original byte layout. Columns can't be re-laid out (e.g. padded or
  transposed) for faster drawing.
- **Fatal limits** (visplanes, drawsegs, openings, wall rows outside the screen) have to be checked in the original order,
  so the renderer can't skip or reorder that work.
- **One picture per tic** in a timedemo: the number of pictures can't be reduced. The game logic of every tic is
  strictly sequential, so the nodraw time is bounded by single-thread tic speed.

## Ambiguities, contradictions and decisions

| Section | Question | Decision |
|---|---|---|
| 09 §7 | "the bytes that follow in the patch's file" for a single-patch column | The patch lump's bytes, then zeros (§7: "after the end of the file ... use 0"). Implemented as the lump plus 512 zero bytes |
| 09 §7 | Composite tail block | Exactly as listed: at *n* (rounded up to 8) the value *n*+40, at *n*+16 the value 1, at *n*+20 `0x1D4A11`, everything else 0 |
| 09 §10 | Composite masked column: "drawing stops where the put-together columns end" | Parsing of strip heads stops at the end of the composite block (the tail block is not parsed as strips); nothing is drawn for the first composite column |
| 09 §12.1 | Shadows in low detail | One pattern step per row; both screen columns read their own neighbor, as stated |
| 12 §2 | `-playdemo`/`-timedemo` with a file path (e.g. `/tmp/x.lmp`): the file is "loaded as an additional lump", but which lump name is then played? | The lump is named after the file's base name without folder and extension (as when loading single-lump files), and that name is played. Without such a file the argument is a lump name |
| 01 / 12 | Player 0 being "in the game" for a normal game isn't stated explicitly for the non-network start | Player 0 is in the game at start-up (single-computer network setup); demos overwrite it from their header. Without this, `-record` wrote no commands |
| 12 §1 | Ending a recording with `q` | Ends the recording, writes the file and exits with the message "Demo … recorded" (exit code 1, as an error exit of the original) |
| 01 §3.6 / 12 | `-timedemo` without a window | Timedemo draws into an internal 320×200 framebuffer, which counts as drawing every picture completely. No window is opened, so presentation time isn't included. Real-time play and `-playdemo` open the SDL window if a display exists |
| 10 menus | Options, load, save, read-this | Present in the menu but without effect. Savegames aren't implemented (`saveg.rs` is a stub) |
| 10 §3 | Automap cheat (`iddt`) | Not implemented; the rest of the automap is |
| config | Writing settings back on exit | Not done; settings are only read |
| 11 | Sound and music | The sound logic that affects the game (origins, `m_random` use) is kept; there is no audio output |
| Parallel timedemo | Allowed by "every tic must be played and every picture drawn completely"? | Every copy plays every tic, and every picture is drawn completely (by the copy that owns it, with the shadow tail drawn by the main thread). Frame hashes are identical to the single-threaded build. No results are stored between runs, and no recording or game file is recognized |

## Layout

- `src/main.rs`: arguments, timedemo loop, real-time loop
- `src/game.rs`: the game state `G` and tic logic
- `src/map.rs`, `src/mobj.rs`, `src/enemy.rs`, `src/pspr.rs`, `src/specials.rs`, `src/inter.rs`, `src/user.rs`: chapters 04–08
- `src/render.rs`: 3D view, records commands
- `src/exec.rs`: executes drawing commands
- `src/replicas.rs`: parallel timedemo
- `src/draw.rs`, `src/st.rs`, `src/hu.rs`, `src/am.rs`, `src/menu.rs`, `src/wi.rs`, `src/finale.rs`: UI
- `src/deh.rs`: DEHACKED
- `src/wad.rs`, `src/setup.rs`: WAD and level loading
- `src/input.rs`, `src/video.rs`, `src/config.rs`: real-time input and window
- `tools/`: `bench.py`, `compare.py`, `prof.sh`, `gen_data.py` (generated tables)
