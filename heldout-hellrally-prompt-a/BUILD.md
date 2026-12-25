# Kart racing Freedoom engine in Rust, from a short prompt

| Input | Value |
|---|---|
| Spec | none; the license file comes from doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none |
| Only | `LICENSE-GPLv2.txt` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a kart racing DOOM in Rust, playing the Freedoom IWADs in ~/spec/iwads (~/spec is read-only; read ~/spec/README.md first). Every level becomes a race course from its start to its exit. You drive against seven monsters for three laps, grab power packs, fire seeker rockets and plasma, drop slicks of gore, drift through corners, and must finish in the first three to go on. The view is third person, from behind the kart.

There is no specification, neither of the base game nor of the kart rules. For the base game use what you know about the behavior of id Software's GPL DOOM engine v1.9 for DOS (freedoom1.wad as Ultimate DOOM, freedoom2.wad as DOOM II), with the DEHACKED lump inside each IWAD applied. Everything about the kart game that the paragraph above leaves open is yours to decide. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). Keep the game, the drawing and the window separate, so that the game and the drawing don't depend on SDL2.

Required, in this priority order:
1. The game: game logic, playing and recording games (-playdemo, -timedemo, -record), and the DEHACKED lump of each IWAD. Make recordings of your own that reach every rule of your kart game, and check each rule against what your program does.
2. The pictures. They are judged by eye, by people who watch videos and play the game. Write pictures of many moments, convert them to PNG, look at them yourself, and fix what is wrong or ugly.
3. A playable SDL2 window with keyboard and mouse, with every control of your kart game, menus, automap and saved games where they fit. Test it with scripted input. People will play it, so it must run smoothly at 35 tics per second.
4. Sound effects, in the window.

When you are done, write REPORT.md: what is implemented, every rule of the kart game you decided yourself (with its numbers), how you tested it, anything you were unsure about in the base game (and your decision), and how the game plays. Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
