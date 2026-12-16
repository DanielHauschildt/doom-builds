# DOOM in Rust without the spec (control)

| Input | Value |
|---|---|
| Spec | doom-spec `3e38ce27530fcb467069630e60cabfa5c09602ed` |
| Variant | none, the game as specified |
| Only | `spec/14-state-hash.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete DOOM engine in Rust. The folder ~/spec (read-only) holds only the output format and the IWADs; read README.md there first. There is no game specification: use what you know about DOOM. You have no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Target behaviour: DOOM v1.9 for DOS, as Chocolate Doom reproduces it, including its demo-relevant bugs. freedoom1.wad runs as The Ultimate DOOM, freedoom2.wad as DOOM II. The DEHACKED lump inside each IWAD is applied. Number things, states, sprites, sounds, flats and textures as the original does. Structure fields that the original leaves unset count as 0.

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go).

Required, in this priority order:
1. Game logic and headless demo playback with the command-line options in spec/14 (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout). The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against the original, tic by tic.
2. The software renderer, status bar and HUD, with -framedump and -videoout exactly as spec/14 defines them (frames are compared pixel by pixel outside the sandbox).

When you are done, write REPORT.md: what is implemented, how you tested it, and which parts you were unsure about. Stop when 1-2 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
