# Freedoom engine in Rust

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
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

## Follow-up: speed of drawing

On 2026-12-27 the same session got this one message, and the agent made both changes itself (commits "Drawing: check limits once" and "PGO build script"; $3.42, the session total is
$37.64). `src/build-pgo.sh` makes the faster program; the command above still works. Times: `results/speed-2026-12-27.md`.

> Make the drawing faster, without changing any result. The time that counts is the CPU time of `-timedemo` with every picture drawn (no window). Do two things, and nothing else:
>
> 1. The two inner drawing loops (wall columns: `draw_column`, floor and ceiling rows: `map_plane`, both in `render.rs`) check screen edges and array limits for every pixel. Do these checks once per column and once per row, then run a short inner loop. Unusual cases (for example low detail, or a texture that is too short) can keep the slower loop. Every rule of the spec stays as it is, and so does the behavior in unusual cases. The program stays on one thread, without `unsafe`.
> 2. Build with a recorded profile (PGO). `-Cprofile-generate=DIR` and `-Cprofile-use=FILE` in RUSTFLAGS; `llvm-profdata` that fits this Rust is in `$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/`. Record the profile with freedoom1 DEMO2 and freedoom2 DEMO1 only, so that the other recordings stay independent for measuring. Add one script, `build-pgo.sh`, that does all steps and leaves the finished program in its usual place. The normal build must keep working without it.
>
> Before you change anything, save pictures of many tics of all 8 recordings from the current program. After each of the two steps, compare: every picture must be byte-identical, and the recordings and tests must still pass. Measure the CPU time of all 8 recordings before, after step 1 and after step 2, several runs each, with the variants taking turns (the machine is shared). Add the times and what you did to REPORT.md, and commit each step.
