# Blood against Rust: what the speed runs say (2026-12-27)

Blood comes close to Rust, but Rust was faster in every comparison. How the measurements were made is in
[speed-2026-12-27.md](speed-2026-12-27.md) and [real-play-2026-12-27.md](real-play-2026-12-27.md).

| Test | Blood | Rust | Blood needs |
|---|---|---|---|
| Real play on Linux, CPU per tic (virtual screen, no PGO) | 1.27 ms | 1.23 ms | 3 % more |
| Real play on a Mac, median time until the picture is ready (no PGO)¹ | 1.63 ms | 1.03 ms | 58 % more |
| All 8 recordings with pictures, tuned with PGO, CPU | 5.29 s | 4.18 s | 27 % more |
| Speed-focused builds, one thread, with pictures, wall | 3.86 s | 3.44 s | 12 % more |
| Speed-focused builds, game only, wall | 0.57 s | 0.45 s | 27 % more |

A tic lasts 28.6 ms, so in real play both have plenty of room.

¹ Apple M3 Max, macOS 27.2.1, sdl2-compat, one short test that was stopped early. Read it as a rough value. Before the real-play work:
Blood 3.17 and 3.63 ms (two runs), Rust 2.17 ms.

- **Design mattered more than language.** Tuned Blood (5.29 s) beats the first Rust version (5.70 s). The same two drawing changes
  gave almost the same gain in both: 29 % and 27 %.
- **Threads.** The speed-focused Rust build takes 1.29 s with 12 threads. The speed-focused Blood build draws on one: its agent
  tried threads and measured them slower. Blood has threads, so this says something about that build, not about a limit of the language.
- **Settings explain little of the gap** (next section). Why Blood is behind beyond that is not measured.

## With matching settings (2026-12-28)

Blood uses AVX2 (x86-64-v3) and checks for number overflow by default; our Rust build did neither. So Rust was built again with
Blood's settings, from the same source (the commit "Faster drawing in Blood and Rust", before the work on real play), each with its own PGO profile.
CPU seconds for all 8 recordings with every picture drawn, one thread, best of 6 runs, the programs taking turns on a shared machine:

| Program | CPU | Blood needs |
|---|---|---|
| Blood, tuned with PGO | 5.41 s | |
| Rust, tuned with PGO, as above | 4.29 s | 26 % more |
| Rust + AVX2 | 4.32 s | 25 % more |
| Rust + overflow checks | 4.38 s | 24 % more |
| Rust + both | 4.37 s | 24 % more |

Differences of about 1 % are noise. All 634 compared pictures are identical in the four Rust versions. Both programs leave the checks out where
numbers are meant to wrap around. Rust was matched to Blood, not the other way round, and real play was not measured again.

### Run it yourself

On Linux x86-64 with Blood 0.0.22, Rust 1.100.1 and the two Freedoom files (we used `freedoom1.wad` with SHA-256 `7323bcc1…` and
`freedoom2.wad` with `a8772e08…`):

```
rustup component add llvm-tools
cd results/blood-vs-rust-2026-12-27
./build.sh <folder with the two files> /tmp/blood-vs-rust
./bench.py <folder with the two files> /tmp/blood-vs-rust 8 9 10 11
```

The last four numbers are the CPUs to measure on; pick idle ones. Compiler settings for Rust: `-Ctarget-cpu=x86-64-v3` for AVX2 and
`-Coverflow-checks=on` for the checks. A second run with these scripts, from a fresh clone, gave Blood 5.40 s, Rust 4.31 s, + AVX2 4.34 s,
+ overflow checks 4.41 s, + both 4.42 s. So Blood needs 22 to 25 % more there; the first run said 24 to 26 %.

**Limits.** These are different programs, each written by an agent, so this compares builds and not the languages alone.
`heldout-blood-fast` also has a known mistake (the face background color in three recordings).
