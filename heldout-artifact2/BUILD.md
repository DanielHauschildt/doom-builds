# Freedoom engine as a Claude artifact, in hand-written WebAssembly

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | wat2wasm (WABT), node 22, Chrome (headless) for testing |
| Budget | $60 |

## Context

This build is part of a research project on spec-driven development: can a written behavior description alone, with no source code, be turned into working programs on very different platforms? The spec describes the behavior of id Software's GPL-released DOOM engine (version 1.9); it is derived from that GPL source and is itself under GPLv2. Your program is GPLv2 too. The engine gets its own name; don't call it DOOM.

No protected assets are used or shipped. All pictures, sounds, music and levels come from the Freedoom 0.13 game files (BSD license, made by the Freedoom project), and even those stay outside your program: nothing from any game file is baked into the .wat, the .wasm or the page. The engine reads the game file at run time, from a file served next to the page.

## Task

Build an engine for the Freedoom game files as a web page that runs as a Claude artifact: a page hosted at claude.ai, shown in a sandboxed frame on computers and in the Claude phone app.

The page's limits: it is served with its own files (index.html, the .wasm, and freedoom2.wad next to it, loaded with fetch by relative path). Scripts may come only from the page's own files. No other network access, no service workers, no downloads, no window.open, no alert. Keyboard and touch both must work: on a phone, draw touch controls over or under the picture (move, turn, fire, use, weapon, menu).

Language rules:
- All game logic, data parsing and drawing is WebAssembly that you write by hand in the text format (.wat) and assemble with wat2wasm. No compiler generates it.
- JavaScript is only glue: load files, pass input in, put pictures on a canvas, play sounds. No game logic in JavaScript.
- Scripts may only turn data/*.json into .wat data sections.

Required, in this priority order:
1. The game, exactly as specified, including the recordings inside the game file (chapter 12) and the title loop.
2. dist/ with index.html, the .wasm and any other files, ready to publish (the game file is added at publishing). The picture scales to the frame with the 4:3 look, at 35 tics per second.
3. Touch controls and sound effects (Web Audio).
Test it in headless Chrome, also at a phone-sized window, and look at pictures you convert to PNG.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
