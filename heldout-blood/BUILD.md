# Freedoom engine in Blood

| Input | Value |
|---|---|
| Spec | doom-spec `29f9bd487eb945a8693b523e10d1fd7ba03b2439` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.358, sandbox of doom-spec `tools/sandbox` |
| Budget | $120 |
| Tools | Blood 0.0.22 (blood-lang.org, anomalyco/blood, early pre-alpha; release archive) in `/opt/blood`, Clang 21.1.8, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Blood from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API.

Write it in Blood: every source file of the program is a `.blood` file. C is allowed only through `extern service` declarations for SDL2; no C sources of your own.

The toolchain:
- `export PATH=/opt/blood/bin:$PATH`. `blood new NAME` makes a package; its `AGENTS.md` says how to work with it. The language is new and changes fast, so learn it from the compiler, not from memory: `blood guide list`, then `blood guide overview`, `language`, `std`, `ownership`, `effects`, `bytes`, `perf`, `ffi`, `testing` and `traps`.
- `blood check`, `blood test`, `blood run`, `blood build`. Integer overflow traps by default; where the spec wants 32-bit wrapping arithmetic, say so with `@overflow(wrap)` (`blood guide perf`).
- SDL2 through `extern service` and `ffi: Ffi { symbols: ["SDL_*"], linux: Link { libs: ["SDL2"] } }` in `package.blood` (`blood guide ffi`). The entry wires the service with `provide { ... }`.
- No other libraries are available, and `blood pkg` cannot download anything.

Use Blood's effects for the edges of the program: the game logic and the renderer need no window, no audio device and no files of their own; they get them through services, so tests can `provide` in-memory files and a headless display.

Work in the current folder (git init and commit as you go).

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10, and a way to write the picture of given game tics to files without a window.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard), menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, how you used effects, overflow checks and Blood's tests, anything in the spec you found ambiguous or contradictory (section and your decision), where Blood itself got in the way (compiler errors, missing library parts, bugs), and how to build and start it. Stop when 1–3 are complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.

## Follow-up

After the build, the window stayed black on macOS with Homebrew's SDL2 (sdl2-compat on SDL3): the program looked its window
up with `SDL_GetWindowFromID(1)`. On 2026-12-25 the same session got this one message, and the agent fixed it itself
(commit "Window: keep the handle from SDL_CreateWindow", $3.32; the session total is $55.95):

> A user ran the game in a real window on macOS, with Homebrew's SDL2 (sdl2-compat 2.32, which runs on SDL3). The window opens but stays black; with the official SDL2 2.32.10 library it works. Present looks the window up with SDL_GetWindowFromID(1), and window IDs are not always 1. Keep the window that SDL_CreateWindow returns and use it instead. Fix this, check that the recordings and tests still pass, update REPORT.md, and commit.
