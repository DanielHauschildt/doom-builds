# DOOM as PC firmware — report

`doom.rom` replaces the BIOS of a QEMU PC. The CPU starts at the reset vector inside the image, switches to
long mode, sets up the machine itself (no BIOS, no boot loader) and runs DOOM. Everything is x86-64 assembly
written for this project and assembled with nasm (`src/`, about 34 000 lines). Python only converts
`data/*.json` into nasm data (`tools/gen.py`).

## Build and start

```sh
make            # needs nasm and python3; the spec's data files are read from $HOME/spec/data (SPEC=... to change)
```

Start (one command; the game file is handed over through QEMU's firmware configuration device):

```sh
qemu-system-x86_64 -bios doom.rom -m 512 -serial stdio \
  -fw_cfg name=opt/freedoom2.wad,file=$HOME/spec/iwads/freedoom2.wad \
  -audiodev sdl,id=snd0 -device sb16,audiodev=snd0 -device adlib,audiodev=snd0 \
  -drive file=saves.img,format=raw,if=ide
```

- Use `freedoom1.wad` the same way (`name=opt/freedoom1.wad`). The name after `opt/` is the game file's name
  (chapter 16 uses it). Several `opt/*.wad` files may be given; `-iwad` and `-file` pick them by name.
- Optional command line: `-fw_cfg name=opt/cmdline,string="-warp 1 -skill 4"` (any option of chapter 01,
  e.g. `-playdemo demo2`, `-timedemo demo1`, `-fast`, `-nomonsters`, `-respawn`, `-skill`, `-warp`, `-record x`).
- Sound is optional: without `-device sb16`/`-device adlib` the game runs silently (`-audiodev pa`, `alsa`,
  `pipewire`... work too). The adlib answers at port 0x388.
- `saves.img` is optional (create it with `truncate -s 16M saves.img`): with it, saved games survive a
  restart; without it they are kept in memory until power off.
- Messages (startup, errors, the player's messages, `-timedemo` results) go to the serial port.

## What is implemented

| Part | Files | State |
|---|---|---|
| Reset vector, protected → long mode, paging, IDT, PIC, PIT (140 Hz, 35 tics/s), PS/2 keyboard (scan codes → DOOM keys), serial port, PCI set-up of the std VGA (Bochs VBE, 640×480×32, picture scaled 2×2.4 = 4:3), fw_cfg DMA loading of the game files, ACPI power-off for "quit", IDE PIO for saved games | `boot.asm platform.asm` | done |
| WAD directory, memory, fixed point, random numbers, picture drawing | `wad.asm core.asm video.asm` | done |
| Map loading, objects, movement, collision, traces, sight, player | `play*.asm` | done |
| Monsters | `enemy*.asm` | done |
| Weapons, items, damage | `weapon*.asm` | done |
| Sectors, doors, floors, lifts, lights, switches, teleports | `spec*.asm` | done |
| 3D renderer (walls, flats, sky, sprites, masked walls, fuzz, translations, low detail), view border, melt | `render*.asm` | done |
| Status bar and face, messages/chat, menus (incl. save/load, options, help, quit) | `ui*.asm` | done |
| Automap, intermission, finale text, bunny scroll, Doom II cast | `screen*.asm` | done |
| Game loop, tics, commands, title loop with the recordings, demo playback/recording, `-timedemo`, saved games, cheats, DEHACKED patch, version choice | `game*.asm` | done |
| Sound: chapter 11 channel logic, SB16 mixer (11025 Hz stereo, DMA), music on the OPL2 (GENMIDI instruments; MUS and MIDI lumps — the Freedoom music lumps are MIDI) | `sound*.asm` | done |
| Test aids (`-trace`, `-selftest`, `-exitat N`) | `debug.asm` | development only |

Not done: network games (the network packets of chapter 01 §10; only single player and multi-player
recordings), the settings file (settings keep their defaults; the spec makes storage free), writing
screenshots and recordings to a file (`-record` keeps the recording in memory and reports its size),
versions 1.2 and Chex Quest (they need outside patch files; the spec lets an engine refuse them), version
1.2 sight (§16.5.9), the mouse and joystick.

## How it was tested

QEMU headless (`-display none`), keys sent through the monitor (`sendkey`), pictures taken with
`screendump` and looked at; serial log read back. Scripts in `tools/` (`run.sh`, `mon.py`, `shots.sh`,
`ppm2png.py`).

- Boot to the title page, title loop with the recordings of both Freedoom files (DEMO1–DEMO3 of
  freedoom2, DEMO1–DEMO4 of freedoom1 — three of them are 3-player co-op recordings), all play to their
  end, the loop goes on.
- `-timedemo demoN` for all seven recordings: every one runs to the end without error.
- New game from the menu, walking, firing, automap, `-warp`, save (F2) and load (F3) — also across a
  restart with the IDE disk —, intermission, finale text and the Doom II cast (`-warp 30 -exitat 70`).
- Audio recorded with `-audiodev wav`: title music on the OPL, sound effects with left/right separation.
- `-selftest`: FixedMul, FixedDiv, the approximate distance and the angle between two points compared
  with a Python model of chapter 02 on 3000 random inputs: identical.
- Each game module was reviewed a second time, rule by rule, against its chapter by an independent reader.

**Recording sync.** There is no reference output, so sync can only be judged by plausibility.
freedoom2 DEMO1 looks in sync to its end: the player dies at tic 2601 and the recording stops 63 tics later,
as when a person stops recording after dying. freedoom1 DEMO1 (E1M6) is **not** in sync: from about tic
2000 the recorded player pushes into walls and fires at walls, dies at tic 2357, and the recorded commands go
on as if alive. The cause was not found: four independent reviews of the game modules against the spec, the
math tests, per-tic traces (`-trace`: position, health, damage events, crossed lines, every game random
number with its caller) did not show the faulty rule. This is the most important open point.

## Speed

QEMU 10.2 without KVM (TCG): `-timedemo demo1` of freedoom2 runs 2664 tics in 160 tics of real time
(≈ 4.6 s), i.e. about 580 tics with a full picture per second — 16 times faster than needed. The game
itself without pictures (`-nodraw`) runs about 15 000 tics per second (2664 tics in 6 realtics).

## Ambiguities and decisions

| Chapter | Question | Decision |
|---|---|---|
| 01 §1.3, BUILD.md | No file system: where do game files and the command line come from? | QEMU fw_cfg files `opt/<name>.wad` and `opt/cmdline`; the file name after `opt/` counts as the game file's name |
| 01 §8, 12 §4 | Settings file, saved-game files | No settings file (defaults); saved games in memory, copied to the first IDE disk if one is attached |
| 09 (sprites) | Fatal error for a small letter in a sprite picture name | Lump names are kept in capitals, so this error can't happen |
| 05 §14.1 | The 14th touched line | Sets "doesn't fit" to 0 ("forgotten"), as the text says |
| 05 §14.2 | Crossings 131–150 | Implemented by the crossing numbers of the spec's table |
| 06 §8, 13.2 #24 | Icon of Sin without target spots | Does nothing and doesn't flip the easy-skill toggle |
| 06 | Undefined divisions by 0 (cube reaction time, revenant speed, arch-vile throw with mass 0) | Result 0 |
| 06 | Mancubus or cube without a target | Aims at a zeroed object at 0,0,0 |
| 05 / 13.2 #6 | Blast cell range | `damage << 16` without an extra margin |
| 03 §2.10 | Blockmap offsets, indices read as signed 16-bit | Read unsigned; differs only on maps beyond the original's limits |
| 09 | Masked walls of several patches: where a strip ends | Stops when a strip header is at or past the end of the stored strips |
| 01 §2.5 | Turn rounding while recording | Remainder kept from the last command, as written |
| 10 §5 | Intermission mark that doesn't fit | Left out (the original reads past its array) |
| 07 §3.7 | BFG rays without a shooter | Rays from a zeroed object, damage without a cause |
| 08 §4.2 | Strobe light when the light isn't exactly the dark value | Becomes dark (spec wording; linuxdoom only does this when it equals the bright value) |
| 08 | Lines without a back side where the original would read side −1 | That side is skipped |
| 10 §0.3 | Characters past `_` | Draw nothing, move 4 pixels (spec), not the original's out-of-range read |
| 10 §2.1 | Message waiting when a body is created | Dropped (spec) |
| 10 §2.4 | Chat address | Always 5, as written |
| 10 §4.5 | Notes of several lines | Every line is drawn |
| 11 | Sound number 109 is allowed but lies past the 109-entry sound table | Accepted, plays nothing |
| 11 §7 | Music lumps of Freedoom are MIDI files | Played on the OPL with the GENMIDI instruments, like MUS lumps; SMPTE timing is not supported |
| 12 §5.1 vs §5.2 | Empty weapon picture in saves: −1 or 0 | 0 (as the original) |
| 15 §4 | Backslash rules outside text blocks | Only applied inside text blocks |
| 16 | Versions 1.2 / Chex Quest need outside patch files | Refused with a fatal error |
| 00 §5 "fatal error" | A firmware has no exit status | Message on the serial port, then the machine powers off (ACPI S5) |

## How to play

Arrows: move and turn · Ctrl: fire · Space: use/open · Shift: run · Alt + arrows or `,` `.`: strafe ·
1–7: weapons · Tab: automap · Esc: menu · F2/F3: save/load · F4: volume · F5: detail · F6/F9: quicksave/
quickload · F7: end game · F8: messages · F10: quit · F11: brightness · `-`/`=`: view size · Pause: pause.
Cheats of chapter 01 §9 work (`iddqd`, `idkfa`, `idfa`, `idclev`, `iddt`, `idspispopd`/`idclip`…).
