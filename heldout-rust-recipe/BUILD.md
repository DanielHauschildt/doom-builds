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

## Follow-up 2: real play in the window

On 2026-12-27 the same session got this message ($9.50; the session total is $47.14). The sandbox's sign-in ended on the way; the
agent went on after the word "continue". Results: `results/real-play-2026-12-27.md`.

> Now make real play in the window better, not the playback with `-timedemo`. In real play the game runs 35 tics per second and draws one picture for each, so more pictures per second don't help. What counts is how soon each picture is ready, that none comes late, and how little processor time it all takes.
>
> Measured from outside with `SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy`: 30 seconds of real-time play take about 2.0 s of CPU time, but game logic and drawing of that many tics take only about 0.15 s in `-timedemo`. So most of the work is somewhere else: turning the picture into colors, copies of it, SDL's scaling and output, sound mixing, waiting and waking up. Find out where it goes, don't guess.
>
> First add an option `-livestats <n>`: play in the window in real time as usual, end after n tics, and print one line per value. It must work with `-warp` and with `-playdemo`, so that the same scene can be measured again and again. Print:
> - `cpu_ms_per_tic`: CPU time of the whole program (user + system, all threads) from the first picture to the end, divided by the tics
> - `ready_ms`: median, 99th percentile and worst time from the moment a tic is due (by the 35 per second clock) until its picture has been handed to SDL and the call has returned
> - `wake_ms`: the same three values for how late the loop starts working on a due tic
> - `load_ms`: the longest time a level start keeps the player waiting, without the melt
> - `late`: how many pictures were ready later than one tic (28.6 ms), and how many tics were run together or dropped
>
> Commit that with the times before any change. Then improve these values step by step, in this order of importance: worst and 99th percentile of `ready_ms`, `cpu_ms_per_tic`, median of `ready_ms`, `load_ms`. Also look at key presses: a key must reach the first tic that the spec allows, never a later one, and very short presses must not get lost. Stop when several ideas in a row bring less than 3%.
>
> Limits:
> - Every rule of the spec stays: 35 tics per second, one command per tic, at most three waiting commands, the same pictures, the same sounds. No pictures in between tics.
> - The game must still play well on other computers: Linux and macOS, with and without a graphics card, also with sdl2-compat. No busy waiting. Don't tune for the dummy driver only: also measure in a virtual screen (`Xvfb` is installed), and say in the report what you could not test.
> - Extra threads only if they measurably help the values above. Still no new `unsafe`.
> - `-timedemo` must not become slower.
>
> Check after each step that the pictures of all 8 recordings are byte-identical to before (your comparison from last time), that the pictures handed to SDL have the same colors, and that the recordings and tests still pass. Measure with several runs each, old and new taking turns (the machine is shared). Add the times after each step and what helped to REPORT.md, and commit each step.
