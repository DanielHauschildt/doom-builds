# Necromancer DOOM in Rust, spec v3

| Input | Value |
|---|---|
| Spec | doom-spec `0127882eed4b775bccafecf8faca787f0bb472d4` |
| Variant | `spec/overrides/necromancer.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete engine in Rust for the DOOM variant specified in ~/spec (read-only): the base game in chapters 00-16 plus the override in chapter 17, which wins over the others. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go).

Required, in this priority order:
1. Game logic including the override, and headless demo playback, exactly as specified, with every command-line option that spec/14 requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The override is always on. The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against a reference that implements the same override, tic by tic. The demos were recorded in the base game, so the player may act oddly; only the state matters. Use the spec's verification sections to test yourself.
2. The software renderer, status bar and HUD per spec/09, spec/10 and the override, with -framedump and -videoout exactly as spec/14 defines them (frames are compared pixel by pixel outside the sandbox).
3. Sound effects per spec/11 (all M_Random calls in the sound-start path matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).
4. A playable SDL2 window (keyboard), menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
