# Freedoom engine in Forth

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gforth 0.7.3, SDL2 2.32.10 |

## Task

Build a complete Freedoom engine in Forth (gforth 0.7.3, 64-bit) from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: gforth, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Forth that you write yourself. No C libraries or C interface for engine logic, and no transpiler from another language.
- Scripts may only turn data/*.json into Forth source or binary tables.
- Provide an executable doom-forth that takes the command-line options below.

Required, in this priority order:
1. The game, exactly as specified: game logic, playing and recording games (-playdemo, -timedemo, -record, -nodraw), the title loop, and the DEHACKED subset of spec/15. Every recording inside the two game files must play to its end. Check the rules of each chapter against what your program does, with recordings of your own where needed.
2. The software renderer, status bar and HUD per spec/09 and spec/10.
3. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device).
4. A playable window or terminal front end, with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
./doom-forth   # nothing to compile
```

Start it with `-iwad <file>`.
