# DOOM in Fortran, standalone recipe

| Input | Value |
|---|---|
| Spec | doom-spec `b8a3e1c075168c74cb0a4cb70d8075a09d73695a` |
| Variant | none, the game as specified |
| Test interface | `checks/state-check.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gfortran 15.2.0, SDL2 2.32.10 |

## Task

Build a complete DOOM engine in modern Fortran (gfortran 15, free-form) from the specification in ~/spec (read-only). Read ~/spec/README.md first. TEST-INTERFACE.md describes output the program must also be able to write, for testing outside this sandbox; it is not part of the game. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: gfortran, make, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Fortran that you write yourself. No C or other languages, no transpiler. iso_c_binding may be used only to call the system SDL2 library for the window of step 4.
- Scripts may only turn data/*.json into Fortran source or binary tables.
- Provide an executable doom-fortran (a launcher script or a binary built by `make`) that takes the command-line options below.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that TEST-INTERFACE.md requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against the original, tic by tic.
2. The software renderer, status bar and HUD per spec/09 and spec/10, with -framedump and -videoout exactly as TEST-INTERFACE.md defines them (frames are compared pixel by pixel outside the sandbox).
3. Sound effects per spec/11 (all M_Random calls in the sound-start path matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).
4. A playable SDL2 window (keyboard), with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
make   # needs SDL2 for the window. The game: ./doom-fortran
```

Start it with `-iwad <file>`.
