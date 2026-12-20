# Freedoom engine in Rattle, with proofs

| Input | Value |
|---|---|
| Spec | doom-spec `cec00ad552edafa8f7cd762aa9c8345ffa49a687` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Budget | $150 |
| Tools | Rattle `3237c1496` (anthropics/rattle, research preview; compiler bootstrapped from source) in `/opt/rattle` and `/opt/rattle-full`, Bazel 9.3.1 (offline), SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Rattle from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API.

Write it in plain Rattle: every source file is a `.rt` file, and no file uses the Rust dialect (no `.rs` files, no `#![dialect(Rust)]`). Rattle checks no overflow or index at run time; each operator is a proof obligation instead (`/opt/rattle-full/rattle/docs/GUIDE.md`, "Operators need proofs").

The toolchain:
- `/opt/rattle-full/README-SANDBOX.md` says how to prove and build with Bazel without network, from a ready module in `/opt/rattle-full/template`. The guide, the reference and two skills for writing and proving Rattle are in `/opt/rattle-full/rattle/docs` and `/opt/rattle-full/skills`.
- For fast builds without proofs, `rattle build --unproved` (`/opt/rattle/bin/rattle`; see `/opt/rattle/rattle/README.md`, "Building without proofs", with the library crates given as source files). To call C (SDL2) without Bazel, `/opt/rattle/bin/rattle-ffi-build NAME src/main.rt $(sdl2-config --libs)`; its first lines say what it does.
- No other libraries are available.

Work in the current folder (git init and commit as you go).

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10, and a way to write the picture of given game tics to files without a window.
3. Proofs: everything except the platform layer (window, keys, audio device) is one or more crates that build as proved Bazel targets, with no `proved = False`, no `unproved` modules and no axioms. A headless executable (recordings with `-timedemo`, `-nodraw` and the picture files of 2.) is a proved `rattle_binary`. At least the fixed-point arithmetic and the two random sequences (spec/02) have functional contracts that state the spec's rules, and are proved against them.
4. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
5. A playable SDL2 window (keyboard), menus and automap as far as time allows. The platform layer may be unproved.

When you are done, write REPORT.md: what is implemented, what is proved (which crates, which contracts), how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision), and how to build and start it. Stop when 1–4 are complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
