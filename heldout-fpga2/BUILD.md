# Freedoom engine as a circuit without a processor, in Verilog

| Input | Value |
|---|---|
| Spec | doom-spec `c8753c2cdc8830ff00b94a87498bb6294b6043fb` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | Verilator 5, Yosys, g++, SDL2, python3 only for data conversion |
| Budget | $100 |

## Context

This build is part of a research project on spec-driven development: can a written behavior description alone, with no source code, be turned into working programs on very different platforms? The spec describes the behavior of id Software's GPL-released DOOM engine (version 1.9); it is derived from that GPL source and is itself under GPLv2. Your design is GPLv2 too. The design gets its own name; don't call it DOOM.

No protected assets are used or shipped. All pictures, sounds, music and levels come from the Freedoom 0.13 game files (BSD license, made by the Freedoom project), and even those stay outside the design: nothing from any game file is baked into the Verilog, into memory initialisation files or into a bitstream. The circuit reads the game file at run time from external memory, which the harness fills from a file chosen when it starts.

## Task

Build an engine for the Freedoom game files as digital hardware: a circuit written in Verilog, with no processor in it. No soft CPU, no microcode engine, no design that fetches and executes instructions. The rules of the game are state machines, arithmetic units and memories.

Language rules:
- The game is synthesizable Verilog that you write yourself. Check with Yosys that it synthesizes (for example `synth -top doom` for a generic target, or for an iCE40 or ECP5 FPGA) and report its size.
- It is simulated with Verilator. The C++ harness around the simulation may only: give the clock, load the game file named on its command line into the memory model at start (as a large external RAM or flash), pass keys in, and show the picture output and play the sound output in an SDL2 window. No game logic in C++.
- Scripts (python3) may only turn data/*.json into memory images. Game files are never converted or embedded: the circuit parses the game file from external memory itself.

Required, in this priority order:
1. The game logic as a circuit, exactly as specified. In simulation it plays the recordings inside the game file (chapter 12), as far as simulation speed allows; aim for at least the first minutes of DEMO1 of freedoom2.wad.
2. The picture as a circuit: a video output of 320 × 200 (shown at 4:3), drawn as the spec says, and the status bar.
3. Playable in the simulator window with the keyboard, even if slowly; report frames per second.
4. Sound, if the time allows.
Describe in REPORT.md what a real FPGA board would need (memory, clock), and the size of the design.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about the original engine, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
