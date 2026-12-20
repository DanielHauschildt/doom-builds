# Turn-based DOOM on the Commodore 64, in 6502 assembly

| Input | Value |
|---|---|
| Spec | doom-spec `38c4d49c326b489ccf2906349d7b6ae445e9b2f4` |
| Variant | `variants/turnbased.md` |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | ca65 and ld65 (cc65 suite, assembler only), VICE (x64sc) with the free Open ROMs in /opt/c64-open-roms (start it with -kernal, -basic and -chargen pointing there), python3 only for data conversion |
| Budget | $100 |

## Task

Build the turn-based DOOM variant for the Commodore 64. VARIANT.md holds the new rules and wins over the base game in spec/.

Language rules:
- Everything that runs on the C64 is 6502 assembly that you write yourself, assembled with ca65. No C (no cc65 compiler), no BASIC program beyond a one-line start if needed.
- Use the RAM Expansion Unit of VICE (up to 16 MB) for the game data. Scripts (python3) may only turn data/*.json and the game files into disk, cartridge or REU images; choose what to convert and how to pack it.
- Turn-based means waiting is free: a turn may take as long as the C64 needs. Say how long one turn takes.

Required, in this priority order:
1. The game logic of the variant, exactly as specified, for at least the first map of freedoom2.wad, and as many maps as fit.
2. A picture on the C64 screen (choose the mode, for example multicolor bitmap or characters), with the status bar values, and controls on the keyboard or joystick.
3. One command in REPORT.md that starts it in x64sc with the REU and the images.
Test it in VICE headless or with a virtual display: send keys, take screenshots and look at them.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
