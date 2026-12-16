# DOOM in Fortran, spec v3

| Input | Value |
|---|---|
| Spec | doom-spec `0127882eed4b775bccafecf8faca787f0bb472d4` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gfortran 15.2.0, SDL2 2.32.10 |

## Task

Build a complete DOOM engine in modern Fortran (gfortran 15, free-form) from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: gfortran, make, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Fortran that you write yourself. No C or other languages, no transpiler. iso_c_binding may be used only to call the system SDL2 library for the window of step 4.
- Scripts may only turn data/*.json into Fortran source or binary tables.
- Provide an executable doom-fortran (a launcher script or a binary built by `make`) that takes the command-line options below.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that spec/14 requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against the original, tic by tic. Use the spec's own verification sections and self-checks (e.g. every demo must play to its end marker) to test yourself.
2. The software renderer, status bar and HUD per spec/09 and spec/10, with -framedump and -videoout exactly as spec/14 defines them (frames are compared pixel by pixel outside the sandbox).
3. Sound effects per spec/11 (all M_Random calls in the sound-start path matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).
4. A playable SDL2 window (keyboard), with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
make   # needs SDL2 for the window. The game: ./doom-fortran
```

Start it with `-iwad <file>`.
