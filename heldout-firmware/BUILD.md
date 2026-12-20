# DOOM as the firmware of an x86 PC, in assembly

| Input | Value |
|---|---|
| Spec | doom-spec `38c4d49c326b489ccf2906349d7b6ae445e9b2f4` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | nasm, QEMU (qemu-system-x86_64, no KVM), python3 only for data conversion |
| Budget | $100 |

## Task

Build DOOM as the firmware of a PC: the image replaces the BIOS. The processor starts at the reset vector inside your image, with no BIOS, no boot loader and no services below it.

Language rules:
- Everything is x86 assembly that you write yourself, assembled with nasm: the start at the reset vector, the switch to protected or long mode, memory and device setup, drivers, game logic, drawing, sound. No C, no Rust, no compiler, no library.
- Scripts (python3) may only turn data/*.json and the game files into data, and put the images together.

Required, in this priority order:
1. `make` builds doom.rom, started with `qemu-system-x86_64 -bios doom.rom` plus what else you need (for example the game file on a second drive or through QEMU's firmware configuration device), written in REPORT.md as one command. It reaches the title loop with its recordings (chapter 12).
2. The game, exactly as specified, played with the PS/2 keyboard, pictures on the emulated VGA or bochs display at 4:3, 35 tics per second from the PC's timer. Messages go to the serial port.
3. Sound, if the time allows.
Test it in QEMU headless: send keys through the QEMU monitor, take screenshots (screendump) and look at them.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
