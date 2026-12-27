# Freedoom engine in Blood, as fast as possible on one machine

| Input | Value |
|---|---|
| Spec | doom-spec `29f9bd487eb945a8693b523e10d1fd7ba03b2439` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Budget | $120 |
| Tools | Blood 0.0.22 (blood-lang.org, anomalyco/blood, early pre-alpha; release archive) in `/opt/blood`, Clang 21.1.8, llvm-profdata 21 |
| Hardware | AMD EPYC 9454P (Zen 4, 48 cores, 96 threads, 256 MB L3 cache in 8 parts), Linux, no GPU |

## Task

Build a Freedoom engine in Blood that is as fast as possible on the hardware above, for the game specified in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec.

Write it in Blood: every source file of the program is a `.blood` file, with no C sources of your own.

The spec says what must come out, not how. Chapter 00 §1.1 says what counts as a result and what is up to you. Every result must stay exactly the same. Everything else is free: data layout, order of work where it can't be seen, caches, threads, vector instructions, unsafe code, build options for exactly this processor. You are on this machine, so measure, don't guess.

The toolchain:
- `export PATH=/opt/blood/bin:$PATH`. `blood new NAME` makes a package; its `AGENTS.md` says how to work with it. The language is new and changes fast, so learn it from the compiler, not from memory: `blood guide list`, then `blood guide overview`, `language`, `std`, `ownership`, `effects`, `bytes`, `perf`, `ffi`, `testing` and `traps`.
- `blood check`, `blood test`, `blood run`, `blood build`. Integer overflow traps by default; where the spec wants 32-bit wrapping arithmetic, say so with `@overflow(wrap)` (`blood guide perf`).
- `/usr/bin/llvm-profdata-21` merges recorded profiles for `blood build --pgo` (`blood guide perf`).
- No other libraries are available, and `blood pkg` cannot download anything.

Work in the current folder (program name `ichor-fast`; git init and commit as you go). One script, `./build.sh`, makes the finished program `./ichor-fast` from the committed files with all build options.

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10, and `-shots <tic,tic,...> -shotdir <folder>`, which writes the pictures of the given game tics as 320×200 PPM files (`shot_<tic>.ppm`) without a window.
3. Speed. Two times count, each the sum over the 8 recordings inside the two game files, started one after the other as separate programs, measured from start to end of the program:
   - game only: `ichor-fast -iwad <wad> -timedemo DEMO<n> -nodraw`
   - game and pictures: `ichor-fast -iwad <wad> -timedemo DEMO<n>`
   Both must do all the work of the spec: every tic is played, and every picture is drawn completely. Don't recognize the recordings or the game files, and don't store results between runs. Both times count equally. Also support `-threads <n>` to limit the threads, because the times are measured with one thread as well.
   First build a correct and simple version and commit it, with its times. Then make it faster step by step. After each step the game must behave exactly as before, pictures included: build your own way to compare. Stop when several ideas in a row bring less than 3%.

No window, sound output or menus are needed. The random draws that sounds and displays make still count (spec/11).

When you are done, write REPORT.md: how you tested that nothing changed, the times after every step (all threads and one thread), what helped and what didn't, which rules of the spec and which parts of Blood stand in the way of more speed, and anything in the spec you found ambiguous or contradictory (section and your decision).

## Artifact

The source code is in `src/`. This command, run there on the hardware above, makes the program:

```
./build.sh   # ichor-fast
```

Start it with `-iwad <file>`.
