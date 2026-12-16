# DOOM in hand-written WebAssembly, spec v1

| Input | Value |
|---|---|
| Spec | doom-spec `3e38ce27530fcb467069630e60cabfa5c09602ed` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | wabt 1.0.36, Node 24.12.0, SDL2 2.32.10 |

## Task

Build a complete DOOM engine in hand-written WebAssembly text (WAT) from the specification in ~/spec (read-only). Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. Tools available: wat2wasm, wasm-validate, wasm2wat, wasm-objdump, node, python3.

Work in the current folder (git init and commit as you go).

Language rules:
- All engine logic (simulation, renderer, status bar, HUD, sound, WAD and DEHACKED parsing, state hash) is WAT that you write yourself and assemble with wat2wasm. Do not compile it from another language and do not write a compiler or transpiler for it.
- Scripts may only concatenate WAT files, substitute named constants, and turn data/*.json into data segments.
- The host is a small Node script with no npm packages. It may only read and write files, parse the command line, and pass bytes in and out. No game logic in the host.
- Provide an executable doom-wat that takes the command-line options below. Include the assembled .wasm.

Required, in this priority order:
1. Game logic and headless demo playback, exactly as specified, with every command-line option that spec/14 requires (-iwad, -playdemo, -nodraw, -statehash, -statedump, -maxtics, -framedump, -videoout) and the DEHACKED subset of spec/15. The engine will be scored outside this sandbox by comparing its -statehash output for the 8 built-in demos of iwads/freedoom1.wad and iwads/freedoom2.wad (DEMO1..DEMO4) against the original, tic by tic. Use the spec's own verification sections and self-checks (e.g. every demo must play to its end marker) to test yourself.
2. The software renderer, status bar and HUD per spec/09 and spec/10, with -framedump and -videoout exactly as spec/14 defines them (frames are compared pixel by pixel outside the sandbox).
3. Sound effects per spec/11 (all M_Random calls in the sound-start path matter for the face, even with no audio device), with -audioout <file.wav> writing 11025 Hz stereo s16 audio in sync with -videoout (315 sample frames per video frame).
4. A browser page (canvas, keyboard, WebAudio) that runs the same .wasm, with menus and automap as far as time allows.

When you are done, write REPORT.md: what is implemented, how you tested it, anything in the spec you found ambiguous or contradictory (section and your decision). Stop when 1-3 are complete and self-checked.

## Artifact

The source code is in `src/`. This command, run there, makes the game:

```
DOOM_SPEC_DATA=<doom-spec>/data python3 build.py   # writes doom.wasm. The game: ./doom-wat
```

Start it with `-iwad <file>`.
