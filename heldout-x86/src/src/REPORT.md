# DOOM on a bare x86 PC, in assembly — report

The PC boots straight into DOOM. Everything that runs on the machine (boot loader, mode switches, drivers, game
logic, renderer, menus, sound) is NASM assembly written for this project. Python is used only at build time to turn
`~/spec/data/*.json` and the IWAD's `DEHACKED` lump into NASM data tables and to put the disk image together.

## How to build and play

```
make                 # -> doom.img with freedoom2.wad (Doom II rules, version 1.9)
make freedoom1       # -> doom.img with freedoom1.wad (The Ultimate Doom rules)
qemu-system-x86_64 -drive format=raw,file=doom.img
```

Needs `nasm`, `python3`, `make`. The spec folder is expected at `~/spec` (override with `make SPEC=/path`). The build
directory is `src/build-<wad>/`; `doom.img` is copied to the top folder.

To hear the PC speaker in QEMU add `-audiodev pa,id=snd0 -machine pcspk-audiodev=snd0` (or `wav,path=out.wav`).
Game messages, startup messages and fatal errors go to the serial port (`-serial stdio`).

**Keys** (chapter 01 defaults): arrows walk/turn, Ctrl fire, Space use, Alt strafe, Shift run, `,` `.` strafe,
1–7 weapons, Tab automap, Esc menu, F1 help, F2 save, F3 load, F4 volume, F5 detail, F6 quicksave, F7 end game,
F8 messages, F9 quickload, F10 quit, F11 gamma, F12 change view (in demos of several players), Pause. Cheats
(`iddqd`, `idkfa`, `idclev`, `iddt`, ...) work as in chapter 01 §9 (with the Freedoom patch: `idclip` in freedoom1).

Saved games (6 slots) and the settings file live in reserved sectors at the end of the disk image, so they
survive a reboot (QEMU writes them into `doom.img`).

## Layout of the program

| Part | Files |
|---|---|
| Boot | `src/boot/mbr.asm` (MBR with a partition entry, loads stage 2 via INT 13h extensions), `src/boot/stage2.asm` (A20, unreal mode, loads the kernel to 1 MB and the whole IWAD to 32 MB in 32 KB chunks, VGA mode 13h, 32-bit protected mode; stays resident as a real-mode BIOS disk thunk used for saving) |
| Core | `src/core/platform.asm` (IDT, PIC, PIT at 1000 Hz → 35 tics/s as ms×35/1000, PS/2 keyboard IRQ, COM1 serial 115200, VGA palette and frame copy, disk I/O), `lib.asm` (fixed-point math, random numbers, angles, sprintf), `zone.asm`, `wad.asm`, `video.asm` |
| Game | `src/game` (d_main, g_game, demos, saves, settings, cheats, sound + PC speaker), `src/play` (map loading, objects, movement, collision, sight, player), `src/combat` (monsters, weapons, items, damage), `src/specials` (doors, floors, lifts, lights, switches, teleports), `src/render` (3D view, sky, sprites, melt), `src/ui` (video primitives, menus, HUD messages, finale), `src/status` (status bar, automap, intermission) |
| Build tools | `src/tools/mkdata.py` (JSON + DEHACKED → `build-*/gen/*.inc`), `src/tools/mkimage.py` (disk image), `src/tools/qemu_run.py` and `sheet.py` (headless test driver, screenshots) |

The whole kernel is one NASM translation unit (`src/main.asm`), cdecl calling convention, names as in the
original C source so the modules link by name. `src/ARCHITECTURE.md` describes the conventions; each module
directory has a `NOTES.md`.

Memory: kernel at 1 MB, IWAD at 32 MB, zone heap 64–127 MB. 128 MB RAM is required (QEMU's default).

## What is implemented

Everything of chapters 01–12 and 15–16 that applies to a single machine:

- Program start with edition/version detection, title loop with pages and the IWAD's recordings (chapter 12
  playback incl. the 109 version check, network-game rules for multi-player recordings, F12 view change).
- The full game: tics and commands, all monsters and their actions, weapons, items, damage, all line and sector
  specials, movers, switches, teleports, saved games in the exact chapter-12 format, cheats, deathmatch rules
  (as far as a single computer can start them — only via recordings).
- 3D renderer with walls, flats, sky, sprites, masked textures, shadows, player colors, light levels, view sizes,
  low detail, view border, screen melt.
- Status bar (changed-parts drawing, face logic with display draws, palette flashes), HUD messages, automap,
  menus (all of them, incl. load/save with descriptions, sound/screen/gamma/detail options), intermission with
  the Doom 1 maps and animations, finale texts, Doom 1 end pictures and bunny scroller, Doom II cast.
- Sound effects through the PC speaker (`DP*` lumps, 140 Hz tone stream from the 1 kHz timer IRQ via PIT
  channel 2) with the chapter-11 channel logic, priorities, distance rule and display draws for pitch.
- Messages and errors on the serial port.

Not implemented / limits:

- No command line exists, so `-record`, `-playdemo`, `-warp`, `-skill`, `-file`, network play etc. are not
  available; the program always starts with the title loop. No demo recording.
- Music is silent (the synthesizer is free per chapter 00; the music logic — which piece, pausing, validation —
  runs).
- Mouse and joystick are not supported (keyboard only).
- Quitting shows no ENDOOM screen (allowed by 01 §7.1); the machine halts after writing the settings.
- A fatal error prints `Error: ...` on the serial port and halts (there is no exit status on bare metal).
- No Sound Blaster driver; PC speaker only.

## How it was tested

All tests ran in QEMU 10.2 without KVM, headless (`src/tools/qemu_run.py`: QEMU monitor `sendkey` for input,
`screendump` for screenshots, serial log), and the screenshots were inspected.

- Boot from the raw image, title page, DEMO1–3 (freedoom2) and DEMO1–4 (freedoom1) play in turn and the loop
  repeats; screenshots during playback show the expected gameplay (pickups, fights, doors, keys).
- A fast-forward build (`make -C src NASMFLAGS=-DFASTTIME`, no drawing, time runs as fast as possible) plays all
  recordings in seconds and prints the end state of each (random index, player health and position, level clock).
  Results are deterministic and repeat identically for demo 1 and 2 in every loop. Demo 3 (MAP22) ends differently
  in each loop: this is expected, because the revenant's homing missile follows the game clock, not the level clock
  (06 §6.4, §10 #6), and the game clock differs at each start.
- Each game-state module was audited section by section against its chapter by a second, independent reviewer
  (movement/collision, monsters, weapons/items, specials, game flow/player/map loading); renderer and UI were
  audited against chapters 09 and 10.
- New game from the menu (both IWADs, Doom 1 episode menu), walking, firing, automap, saving to slot 0 and
  loading it back, intermission (with a test build `NASMFLAGS=-DTESTEXIT` that ends each level after 3 s),
  next level, pause, help screens, options.
- PC speaker output recorded with QEMU's `wav` audio backend.

There is no reference output, so demo sync cannot be proven. 4 of the 7 recordings end with the player dead
(freedoom2 DEMO1 and DEMO3, freedoom1 DEMO1 and DEMO2), which may simply be how they were recorded; the players
fight, pick up keys and open doors purposefully throughout.

Audit results: the movement, monster, weapon, specials and game-flow reviews found no differences. The UI review
fixed the face turning direction (a register clobbered across a call, 10 §1.4). The renderer review fixed
reading past the end of a single-patch texture column (09 §7: must read 0) and case-insensitive sprite names
(03 §4.5). Bugs found during integration and fixed: the 32-bit entry of the boot loader's disk thunk, and loading a
saved game (the load position was lost between the parts).

## Speed

With QEMU without KVM (TCG) on the build machine the game holds the full 35 frames per second at the default
view size (measured with the `NASMFLAGS=-DSHOWFPS` build, which prints frames per second every 10 s: 34–35).
Booting (loading the 28 MB IWAD through the BIOS) takes about 2–3 s in QEMU.

## Real PC (USB stick, legacy/CSM boot)

Write the image with `dd if=doom.img of=/dev/sdX bs=1M`. What I expect:

- The MBR has an active partition entry and a valid signature, and the loader uses only INT 13h extended reads
  (LBA) in 32 KB pieces, which USB-HDD emulation supports. Booting should work on BIOS/CSM machines that boot
  USB sticks as hard disks. Pure UEFI machines without CSM won't boot it.
- Needs ≥ 128 MB RAM (memory isn't probed; any PC from the last 20 years has it). A20 is enabled via BIOS, port
  0x92 and the keyboard controller.
- VGA mode 13h is set through the BIOS: works on any card with VGA compatibility (most, also on modern
  machines in CSM mode; some recent GPUs without legacy VGA support show nothing).
- Keyboard: PS/2 port 0x60 via IRQ 1. USB keyboards work only if the BIOS's "USB legacy" emulation is on (usual).
- Timer: PIT, present on all PCs. PC speaker: works where a speaker/buzzer is wired to the PIT (many laptops
  route it to the speakers, many desktops have none).
- Saving uses the same INT 13h thunk (real-mode switch with PIC remapping) to write to the stick; this should work
  with BIOS USB emulation but is the least certain part.
- Serial output goes to COM1 if present; harmless if not (writes time out).

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| 01 §1.2, §8.1 | No command line or file system on bare metal | The program always starts with the title loop; settings and saved games are stored in reserved disk sectors (free per 01 §8.2 "where settings are kept") |
| 15 §1 | When the patch is applied | Applied at build time by `tools/mkdata.py` to the generated tables (states, fist, texts, cheats, finale backgrounds) because the IWAD is fixed at build time; same result as applying at startup |
| 12 §5.1 vs §5.2 | Empty weapon/flash picture in a saved game: "−1" (§5.1) or "state 0 means none" (§5.2)? | 0, as the original's saved games write it |
| 04 §1.3 | References to removed objects must keep seeing old values, but memory must be reused | Removed objects are kept allocated until 4096 later removals; other movers are freed at once |
| 13.2 #29 | Where exactly the switch-return sound comes from | From a fake origin whose x is the next button slot's countdown and y 0, reproducing the original's layout |
| 10 §3.2 | "Closing the map feeds the cheats" | Closing the automap passes a key 0 to the cheat recognizer; a new game that closes the map without AM_Stop does it at the next opening |
| 10 §2.1 | A waiting message is lost at level start | `HU_Start` clears the local player's message |
| 12 §6.1 | Loading an empty slot ("missing file") | The menu doesn't offer empty slots; G_DoLoadGame of an empty slot is a fatal error |
| 01 §3.5 | Menu animation "per time step" | `M_Ticker` runs once per time step, not per tic |
| 06 §6.5, §8, 07 §3.7 | Volley/cube/BFG with no target read an object that doesn't exist | A zeroed stand-in object is used, as the chapters describe |
| 06 §8 | Icon of Sin target list overflow past 32 entries | Not reproduced; the list holds 1024 |
| mobj info | `things.json` has a pain sound that our generated `mobjinfo_t` lacks | A_Pain uses a table generated from things.json (exact, since the Freedoom patch has no Thing blocks) |
