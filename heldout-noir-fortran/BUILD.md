# Noir DOOM, in Fortran

| Input | Value |
|---|---|
| Spec | doom-spec `1936b1c38eb2911215a97a18ffaa16d1515b1976` |
| Variant | `variants/noir.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | gfortran 15.2.0, SDL2 2.32.10 |

## Task

Build a complete engine in modern Fortran (gfortran 15, free-form) for the DOOM variant specified in ~/spec (read-only). VARIANT.md holds the new rules and wins over the base game in spec/00-16. Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Tools available: gfortran, make, python3 (only for data conversion and checking your output), ffmpeg.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic and all file I/O (WAD and DEHACKED parsing, simulation, renderer, status bar, HUD, sound, state hash, command line) is Fortran that you write yourself. No C or other languages, no transpiler. iso_c_binding may be used only to call the system SDL2 library for the window of step 3.
- Scripts may only turn data/*.json into Fortran source or binary tables.
- `make` builds everything. Commit an executable launcher script `doom-fortran` in the project folder that starts the game from any folder and takes the command-line options below.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that spec/14 requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output tic by tic against a reference, for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4), with the variant always on. Use the spec's verification sections to test yourself (e.g. every demo must play to its end marker).
2. The renderer, status bar and HUD per spec/09, spec/10 and VARIANT.md, with -framedump and -videoout exactly as spec/14 defines them (frames are compared pixel by pixel outside the sandbox).
3. A playable SDL2 window with keyboard and mouse, menus, automap and saved games. Test it with scripted input. It must run smoothly at 35 tics per second.
4. Sound effects per spec/11 (the display draws that sounds make matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame), and in the window.

When you are done, write REPORT.md: what is implemented, how you tested it, speed, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-4 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
make   # needs SDL2 for the window. The game: ./doom-fortran
```

Start it with `-iwad <file>`.
