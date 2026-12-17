# Freedoom engine in GPU shaders (WGSL)

| Input | Value |
|---|---|
| Spec | doom-spec `4bc3dff8ab1aa239cc8da0a261343ee9c12c9a53` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in WGSL compute shaders, run by a small native Rust wgpu host, from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions). The GPU is llvmpipe (software Vulkan), so batch tics per submission and keep readbacks few.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic (simulation, renderer, status bar, HUD, sound mixing and sound-start logic, state hash) is WGSL that you write yourself, running in compute shaders with the game state in storage buffers. Do not compile it from another language and do not write a transpiler for it.
- The Rust host may read and write files, parse the command line, load the WAD, DEHACKED and data/*.json bytes into buffers (decoding lumps into flat arrays is allowed), dispatch shaders and read results back. No simulation, rendering or random-number logic in the host.
- Scripts may only concatenate WGSL files, substitute named constants and turn data/*.json into arrays.
- Provide a cargo project with binary name doom-wgpu that takes the command-line options below.

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard) presenting the shader-rendered frame, with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-wgpu
```

Start it with `-iwad <file>`.
