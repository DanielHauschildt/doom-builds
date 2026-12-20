# Side-scroller Freedoom engine, in Rust

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | `variants/sidescroller.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete engine in Rust for the variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over everything else. It wins over the base game in spec/. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). Keep the game, the drawing and the window separate, so that the game and the drawing don't depend on SDL2.

Required, in this priority order:
1. The game, exactly as specified, with the rules of VARIANT.md: game logic, playing and recording games (-playdemo, -timedemo, -record), and the DEHACKED subset of spec/15. Make recordings of your own that reach every rule of VARIANT.md, and check each rule against what your program does.
2. The pictures with the look of VARIANT.md. They are judged by eye, by people who watch videos and play the game. Write pictures of many moments, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or ugly.
3. A playable SDL2 window with keyboard and mouse, with every control of VARIANT.md, menus, automap and saved games where the variant allows them. Test it with scripted input. People will play it, so it must run smoothly at 35 tics per second.
4. Sound effects per spec/11, in the window.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec or the variant you found ambiguous or contradictory (section and your decision), and how the game plays. Say in REPORT.md which maps you changed for the side view, and why. Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
