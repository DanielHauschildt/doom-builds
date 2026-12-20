# Freedoom engine in Rattle

| Input | Value |
|---|---|
| Spec | doom-spec `cec00ad552edafa8f7cd762aa9c8345ffa49a687` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Budget | $100 |
| Tools | Rattle `3237c1496` (anthropics/rattle, research preview; compiler bootstrapped from source) in `/opt/rattle`, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Rattle from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Rattle is a Rust-like language: the compiler is `/opt/rattle/bin/rattle`, its guide is `/opt/rattle/rattle/docs/GUIDE.md`, the standard library is in `/opt/rattle/rattle/library`, and `/opt/rattle/skills` holds its two skills. Proofs are not required: build with `rattle build --unproved` (see `/opt/rattle/rattle/README.md`, "Building without proofs", with the library crates given as source files). Bazel is not available. To call C (SDL2), use `/opt/rattle/bin/rattle-ffi-build NAME src/main.rt $(sdl2-config --libs)`; it says in its first lines what it does. No other libraries are available.

Work in the current folder (git init and commit as you go).

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard), menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1–3 are complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
