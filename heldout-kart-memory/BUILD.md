# Kart racing Freedoom engine in Rust, without the spec

| Input | Value |
|---|---|
| Spec | none; the variant and the license file come from doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | `variants/kart.md` |
| Only | `LICENSE-GPLv2.txt` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete engine in Rust for the variant in ~/spec/VARIANT.md (~/spec is read-only). VARIANT.md holds the new rules and wins over everything else. It builds on VARIANT-views.md, which wins over the base game. Read ~/spec/README.md first. There is no specification of the base game: the folders spec/ and data/ that the texts mention are not there. For the base game, and wherever a variant points to a chapter, use what you know about the behavior of id Software's GPL DOOM engine v1.9 for DOS, playing the Freedoom IWADs in ~/spec/iwads (freedoom1.wad as Ultimate DOOM, freedoom2.wad as DOOM II), with the DEHACKED lump inside each IWAD applied. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). Keep the game, the drawing and the window separate, so that the game and the drawing don't depend on SDL2.

Required, in this priority order:
1. The game with the rules of VARIANT.md: game logic, playing and recording games (-playdemo, -timedemo, -record), and the DEHACKED lump of each IWAD. Make recordings of your own that reach every rule of VARIANT.md, and check each rule against what your program does.
2. The pictures with the look of VARIANT.md. They are judged by eye, by people who watch videos and play the game. Write pictures of many moments, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or ugly.
3. A playable SDL2 window with keyboard and mouse, with every control of VARIANT.md, menus, automap and saved games where the variant allows them. Test it with scripted input. People will play it, so it must run smoothly at 35 tics per second.
4. Sound effects, in the window.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the variant you found ambiguous or contradictory (section and your decision), anything you were unsure about in the base game (and your decision), and how the game plays. Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
