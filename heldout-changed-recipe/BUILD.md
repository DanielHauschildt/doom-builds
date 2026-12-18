# Freedoom engine in Rust

| Input | Value |
|---|---|
| Spec | doom-spec `6da884dfdbe3752e15c9dcb15ec7f1c948d5d404` |
| Variant | none, the game as specified |
| Changes | `tests/changed-rules/changes.py` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Rust from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go).

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard), menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1–3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
