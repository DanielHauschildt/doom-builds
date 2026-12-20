# Speedrun Freedoom engine (ghost of the best run), in Rust

| Input | Value |
|---|---|
| Spec | doom-spec `a16760773ee52f6bf2fafb43ec6dc86c9da266f9` |
| Variant | `variants/speedrun.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Budget | $100 |
| Tools | Rust 1.100.1, SDL2 2.32.10 |

## Task

Build a complete engine in Rust for the variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over everything else. It wins over the base game in spec/. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). Keep the game, the drawing and the window separate, so that the game and the drawing don't depend on SDL2.

Required, in this priority order:
1. The game, exactly as specified, with the rules of VARIANT.md: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Make recordings of your own that reach every rule of VARIANT.md (runs that count and don't, best run files, ghost, splits, restart), and check each rule against what your program does.
2. The pictures with the look of VARIANT.md. They are judged by eye, by people who watch videos and race their ghost. Write pictures of many moments, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or hard to read.
3. A playable SDL2 window with keyboard and mouse, with every control of VARIANT.md, menus, automap and saved games. Test it with scripted input. People will race in it, so it must run smoothly at 35 tics per second.
4. Sound effects per spec/11, in the window.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec or the variant you found ambiguous or contradictory (section and your decision), and how to race a ghost. Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
cargo build --release   # needs SDL2. The game: target/release/doom-rs
```

Start it with `-iwad <file>`.
