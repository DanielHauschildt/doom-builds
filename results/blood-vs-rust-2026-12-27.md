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
- **Why Blood is behind is not measured.** Both compile through LLVM. Blood checks for number overflow by default, Rust normally
  doesn't in release builds; that may be part of it.

**Limits.** These are different programs, each written by an agent, so this compares builds and not the languages alone.
`heldout-blood-fast` also has a known mistake (the face background color in three recordings).
