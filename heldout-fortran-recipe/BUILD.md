# Freedoom engine in Fortran

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gfortran 15.2.0, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in modern Fortran (gfortran 15, free-form) from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: gfortran, make, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Fortran that you write yourself. No C or other languages, no transpiler. iso_c_binding may be used only to call the system SDL2 library for the window of step 4.
- Scripts may only turn data/*.json into Fortran source or binary tables.
- Provide an executable doom-fortran (a launcher script or a binary built by `make`) that takes the command-line options below.

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable SDL2 window (keyboard), with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
make   # needs SDL2 for the window. The game: ./doom-fortran
```

Start it with `-iwad <file>`.
