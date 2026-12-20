# Freedoom engine in Rust, as fast as possible on one machine, with relaxed pictures

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | `variants/relaxed-display.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Rust 1.100.1 |
| Hardware | AMD EPYC 9454P (Zen 4, 48 cores, 96 threads, 256 MB L3 cache in 8 parts), Linux, no GPU |

## Task

Build a Freedoom engine in Rust that is as fast as possible on the hardware above, for the variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over the base game in spec/. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Rust crates are available offline only from the vendored set listed in ~/crates/Cargo.toml (use exactly those versions, or none).

The spec says what must come out, not how. Chapter 00 §1.1 says what counts as a result and what is up to you. Every result must stay exactly the same, except where VARIANT.md makes it free. Everything else is free: data layout, order of work where it can't be seen, caches, threads, vector instructions, unsafe code, build options for exactly this processor. You are on this machine, so measure, don't guess.

Work in the current folder (a cargo project, binary name doom-rs; git init and commit as you go). `cargo build --release` must use all build options by itself.

Required, in this priority order:
1. The game, exactly as specified, with the rules of VARIANT.md: game logic, playing and recording games (-playdemo, -timedemo, -record), and the DEHACKED subset of spec/15. Make recordings of your own that reach every rule of VARIANT.md, and check each rule against what your program does.
2. The renderer, status bar and HUD per spec/09 and spec/10.
3. Speed. Two times count, each the sum over the 8 recordings inside the two game files, started one after the other as separate programs, measured from start to end of the program:
   - game only: `doom-rs -iwad <wad> -timedemo DEMO<n> -nodraw`
   - game and pictures: `doom-rs -iwad <wad> -timedemo DEMO<n>`
   Both must do all the work of the spec: every tic is played, and every picture is drawn completely. Don't recognize the recordings or the game files, and don't store results between runs. Both times count equally. Also support `-threads <n>` to limit the threads, because the times are measured with one thread as well.
   First build a correct and simple version and commit it, with its times. Then make it faster step by step. After each step the game must behave exactly as before, and the pictures may only change where VARIANT.md allows it: build your own way to compare. Stop when several ideas in a row bring less than 3%.

When you are done, write REPORT.md: how you tested that nothing changed, the times after every step (all threads and one thread), what helped and what didn't, which rules of the spec stand in the way of more speed, and anything in the spec you found ambiguous or contradictory (section and your decision).

## Artifact

The source code is in `src/`. This command, run there on the hardware above, makes the program:

```
cargo build --release   # target/release/doom-rs
```

Start it with `-iwad <file>`.
