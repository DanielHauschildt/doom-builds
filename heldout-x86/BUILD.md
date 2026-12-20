# DOOM on a bare x86 PC, in assembly

| Input | Value |
|---|---|
| Spec | doom-spec `38c4d49c326b489ccf2906349d7b6ae445e9b2f4` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | nasm, QEMU (qemu-system-x86_64, no KVM), python3 only for data conversion |
| Budget | $100 |

## Task

Build DOOM that runs on an x86 PC with no operating system: the computer boots straight into the game.

Language rules:
- Everything is x86 assembly that you write yourself, assembled with nasm: boot loader, mode switches, drivers, game logic, drawing, sound. No C, no Rust, no compiler, no operating system, no library.
- Scripts (python3) may only turn data/*.json and the game files into data that the image includes, and put the image together.

Required, in this priority order:
1. `make` builds doom.img, a disk image with the boot loader, the game and freedoom2.wad (freedoom1.wad as a second build option). It boots in `qemu-system-x86_64 -drive format=raw,file=doom.img` and reaches the title loop with its recordings (chapter 12).
2. The game, exactly as specified, played with the PC keyboard (chapter 01 keys), pictures on the screen (VGA or the emulated VBE framebuffer, 320 × 200 shown at 4:3), 35 tics per second from the PC's timer. The program also writes its messages to the serial port.
3. Sound effects through the emulated PC speaker or Sound Blaster 16, if the time allows.
4. It should also boot from a USB stick on a real PC with legacy boot; say what you expect to work there.
Test it in QEMU headless: send keys through the QEMU monitor, take screenshots (screendump) and look at them.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
