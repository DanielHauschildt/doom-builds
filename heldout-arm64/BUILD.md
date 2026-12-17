# DOOM on a bare arm64 machine, in assembly

| Input | Value |
|---|---|
| Spec | doom-spec `c0cf825af4897be0d58961e4bd7195829b5ab54e` |
| Variant | none, the game as specified |
| Model | `claude-opus-5-5` |
| Agent | Claude Code 2.1.347, sandbox of doom-spec `tools/sandbox` |
| Tools | GNU as and ld for aarch64 (aarch64-linux-gnu-as, -ld), QEMU (qemu-system-aarch64), python3 only for data conversion |
| Budget | $100 |

## Task

Build DOOM that runs on the arm64 machine `virt` of QEMU with no operating system and no firmware services: the kernel image is the game.

Language rules:
- Everything is AArch64 assembly that you write yourself, assembled and linked with the GNU tools: start code, exception setup, drivers, game logic, drawing, sound. No C, no Rust, no compiler, no operating system, no library.
- Scripts (python3) may only turn data/*.json and the game files into data the image includes.

Required, in this priority order:
1. `make` builds doom.bin, started with `qemu-system-aarch64 -M virt -cpu cortex-a72 -m 256M -kernel doom.bin` plus the devices you choose for screen and keyboard (for example ramfb or virtio-gpu, and virtio-keyboard), written in REPORT.md as one command. The game file is in the image or on a virtio block device. It reaches the title loop with its recordings (chapter 12).
2. The game, exactly as specified, played with the keyboard, pictures on the screen at 4:3, 35 tics per second from the generic timer. Messages go to the PL011 serial port.
3. Sound, if the time allows.
Test it in QEMU headless: send keys through the QEMU monitor, take screenshots (screendump) and look at them.

Read ~/spec/README.md first. You have nothing else: no source code, no reference implementation, no reference outputs, and no internet except the model API. The spec is authoritative: where it differs from what you know about DOOM, follow the spec. Work in the current folder (git init and commit as you go).

When you are done, write REPORT.md: what is implemented, how you tested it, how fast it runs, anything in the spec you found ambiguous or contradictory (section and your decision), and how to play. Stop when everything required is complete and self-checked.

## Artifact

The source code is in `src/`. REPORT.md in it says how to build and start the game.
