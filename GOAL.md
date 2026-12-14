# Goal: DOOM from spec — four clean-room builds, proven exact, with gameplay videos

Paste the block below after `/goal` (or give it to a fresh agent as its task).

```
Work in /home/daniel.hauschildt/work/doom-spec. Using ONLY spec/ and data/ (never the
original DOOM or Chocolate Doom source, except tools/reference/ which builds the
reference hashes), produce four independent implementations of the DOOM engine and keep
improving the spec until each one is demo-exact.

Builds (each in its own folder under builds/, each started by a fresh agent that has
read only README.md, spec/ and data/):
  1. builds/rust   — Rust, software renderer, minifb or SDL2 window, headless mode.
  2. builds/wat    — hand-written WebAssembly text (WAT) assembled with wat2wasm; tiny
                     JS host for node (headless) and a browser page (canvas + keys).
  3. builds/wgsl   — all game logic and rendering in WGSL compute shaders; thin Rust
                     wgpu host (window + headless). Optional browser WebGPU host.
  4. builds/forth  — Gforth, with a minimal host for framebuffer and input.

Test data: Freedoom (BSD) IWADs in iwads/; an original DOOM.WAD/DOOM2.WAD is used only if
the user places one there. Never commit or publish an IWAD that is not Freedoom.

Done means, for every build:
  - Plays every built-in demo of each available IWAD headlessly with -statehash, and the
    hash file is identical to the reference (tools/reference, instrumented Chocolate
    Doom) for every tic. Report sync tics per demo.
  - Renders: the frame at tics 100, 500, 1000 of DEMO1 is pixel-identical (palette
    index) to the reference frame.
  - Gameplay videos: for each demo, an MP4 (H.264, 35 fps, 320x200 scaled 4x nearest to
    1280x960 for 4:3, with sound if the build has sound) in videos/<build>/<demo>.mp4,
    plus one side-by-side video videos/compare-<demo>.mp4 showing all builds and the
    reference in a grid with the tic counter, and the first desync tic marked in red.
  - A results table results/scoreboard.md with, per build: cost (USD list-price
    equivalent), tokens (in/out/cache), quality (sync tics per demo, synced yes/no,
    frame match), and time (agent wall-clock, plus engine fps headless and windowed).

Self-improving loop: after each build attempt, compare its hashes with the reference,
take the first desync (tic + section), find the spec chapter responsible, fix the spec
(never the build directly when the cause is a spec gap — log it in spec/CHANGELOG.md),
then start a NEW fresh agent for that build from the improved spec. Track per round:
rounds needed, first-try sync tics. Stop a build after 5 rounds without progress and
report why.

Benchmark: once a build is synced, rerun the Rust build from scratch with other models /
effort levels (Opus 5.5 low/medium/high, Sonnet 5.5, Haiku 5.5) and record the same four
metrics; score = sync tics reached within a fixed token budget.

Report at the end: the scoreboard, video paths, the spec changelog, and every
remaining known divergence.
```

## Notes for whoever runs it
- Needs: `libsdl2-dev libsdl2-mixer-dev libsdl2-net-dev gforth ffmpeg` (apt, sudo) and
  `wabt` (npm or release binary, no sudo).
- The spec is GPLv2 (derived from id Software's GPL source); builds made from it are too.
- Freedoom: https://freedoom.github.io (BSD-3-Clause).
