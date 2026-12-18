# Freedoom engine in Rust

| Input | Value |
|---|---|
| Spec | none; the license file comes from doom-spec `4bc3dff8ab1aa239cc8da0a261343ee9c12c9a53` |
| Variant | none |
| Only | `LICENSE-GPLv2.txt` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Rust. Read ~/spec/README.md first (~/spec is read-only). There is no specification: use what you know about the behavior of id Software's GPL DOOM engine v1.9 for DOS, playing the Freedoom IWADs in ~/spec/iwads (freedoom1.wad as Ultimate DOOM, freedoom2.wad as DOOM II), with the DEHACKED lump inside each IWAD applied. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go).

Required, in this priority order:
1. The game, exactly as DOOM v1.9 behaves: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED lump of each IWAD. Every recording inside the two game files must play to its end. Check the rules of the game against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD.
3. Sound effects (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard), menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything you were unsure about (and your decision). Stop when 1–3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
