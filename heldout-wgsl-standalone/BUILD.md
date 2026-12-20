# DOOM in GPU shaders (WGSL), standalone recipe

| Input | Value |
|---|---|
| Spec | doom-spec `218d4b3e140646161ebcb6b44eaaf52cbad3c754` |
| Variant | none, the game as specified |
| Test interface | `checks/state-check.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete DOOM engine in WGSL compute shaders, run by a small native Rust wgpu host, from the specification in ~/spec (read-only). Read ~/spec/README.md first. TEST-INTERFACE.md describes output the program must also be able to write, for testing outside this sandbox; it is not part of the game. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions). The GPU is llvmpipe (software Vulkan), so batch tics per submission and keep readbacks few.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic (simulation, renderer, status bar, HUD, sound mixing and sound-start logic, state hash) is WGSL that you write yourself, running in compute shaders with the game state in storage buffers. Do not compile it from another language and do not write a transpiler for it.
- The Rust host may read and write files, parse the command line, load the WAD, DEHACKED and data/*.json bytes into buffers (decoding lumps into flat arrays is allowed), dispatch shaders and read results back. No simulation, rendering or random-number logic in the host.
- Scripts may only concatenate WGSL files, substitute named constants and turn data/*.json into arrays.
- Provide a cargo project with binary name doom-wgpu that takes the command-line options below.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that TEST-INTERFACE.md requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against the original, tic by tic.
2. The software renderer, status bar and HUD per spec/09 and spec/10, with -framedump and -videoout exactly as TEST-INTERFACE.md defines them (frames are compared pixel by pixel outside the sandbox).
3. Sound effects per spec/11 (all M_Random calls in the sound-start path matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).
4. A playable SDL2 window (keyboard) presenting the shader-rendered frame, with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-wgpu
```

Start it with `-iwad <file>`.
