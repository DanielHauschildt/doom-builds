# Freedoom engine in Prolog

| Input | Value |
|---|---|
| Spec | doom-spec `4bc3dff8ab1aa239cc8da0a261343ee9c12c9a53` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | SWI-Prolog 9.2.9, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Prolog (SWI-Prolog 9.2, 64-bit) from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: swipl, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Prolog that you write yourself. Everything in the SWI-Prolog distribution may be used, including destructive assignment and global variables. No foreign-language extensions (C or other) and no transpiler from another language.
- Scripts may only turn data/*.json into Prolog source or binary tables.
- Provide an executable doom-prolog that takes the command-line options below.
- Speed matters for testing: the scorer stops a single demo after 60 minutes. Choose your data structures for game state and frame buffer with that in mind.

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable terminal front end, with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
./doom-prolog   # nothing to compile
```

Start it with `-iwad <file>`.
