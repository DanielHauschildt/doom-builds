# Turn-based Freedoom engine, in Fortran

| Input | Value |
|---|---|
| Spec | doom-spec `4bc3dff8ab1aa239cc8da0a261343ee9c12c9a53` |
| Variant | `variants/turnbased.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gfortran 15.2.0, SDL2 2.32.10 |

## Task

Build a complete engine in modern Fortran (gfortran 15, free-form) for the variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over everything else. It wins over the base game in spec/. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Tools available: gfortran, make, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O is Fortran that you write yourself. No C or other languages, no transpiler. iso_c_binding may be used only to call the system SDL2 library for the window of step 3.
- Scripts may only turn data/*.json into Fortran source or binary tables.
- `make` builds everything. Commit an executable launcher script `doom-fortran` in the project folder that starts the game from any folder and takes the command-line options below.

Required, in this priority order:
1. The game, exactly as specified, with the rules of VARIANT.md: game logic, playing and recording games (-playdemo, -timedemo, -record), and the DEHACKED subset of spec/15. Make recordings of your own that reach every rule of VARIANT.md, and check each rule against what your program does.
2. The pictures with the look of VARIANT.md. They are judged by eye, by people who watch videos and play the game. Write pictures of many moments, convert them to PNG, look at them yourself, compare them with the rules, and fix what is wrong or ugly.
3. A playable SDL2 window with keyboard and mouse, with every control of VARIANT.md, menus, automap and saved games where the variant allows them. Test it with scripted input. People will play it, so it must run smoothly at 35 tics per second.
4. Sound effects per spec/11, in the window.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec or the variant you found ambiguous or contradictory (section and your decision), and how the game plays. Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
make   # needs SDL2 for the window. The game: ./doom-fortran
```

Start it with `-iwad <file>`.
