# DOOM on bare RISC-V (QEMU `virt`), in hand-written assembly

## Build and start

Requirements: `riscv64-unknown-elf-as`/`ld` (GNU binutils), `python3`, `qemu-system-riscv64` (tested with 10.2.1).

```
cd src
make                       # builds build/doom.elf from ~/spec/iwads/freedoom1.wad (Ultimate Doom rules)
make WAD=~/spec/iwads/freedoom2.wad   # Doom II build (the WAD is linked into the image)
make run                   # starts it (see the command below)
```

The command `make run` executes (from `src/`):

```
qemu-system-riscv64 -M virt -m 512M -bios none -kernel build/doom.elf \
  -global virtio-mmio.force-legacy=false \
  -device ramfb -device virtio-keyboard-device \
  -audiodev pa,id=snd0 -device virtio-sound-device,audiodev=snd0 \
  -serial stdio
```

* Picture: `ramfb` (640x480, the 320x200 picture is doubled horizontally and stretched to 480 rows → 4:3).
  QEMU's display window shows it (`-display gtk`/`sdl`, default).
* Keyboard: `virtio-keyboard-device` (the QEMU window must have focus).
* Sound: `virtio-sound-device`; `make run AUDIO=none` (or `AUDIO=alsa`, `pipewire`, `sdl`, `wav`) picks another
  audio backend. Without the sound device the game runs silently.
* Messages (startup, `I_Error`, timedemo results) go to the serial port → terminal.
* Command-line arguments of the game are passed with QEMU's `-append`: `make run ARGS="-warp 1 3 -skill 4"`
  or `qemu-system-riscv64 ... -append "-warp 1 3 -skill 4"`. Supported: `-warp`, `-skill`, `-episode`,
  `-nomonsters`, `-respawn`, `-fast`, `-playdemo`, `-timedemo`, `-deathmatch`/`-altdeath` (single node), `-turbo`,
  `-timer`, `-avg`, `-loadgame`, `-nosound`/`-nosfx`/`-nomusic`, `-gameversion`.
* The game exits through the sifive_test device, so QEMU terminates with the game's exit status (Quit in the menu,
  end of `-timedemo`).

## How to play

Default vanilla controls: arrow keys move/turn, **Ctrl** fire, **Space** use/open, **Alt**+arrows strafe,
**,** / **.** strafe, **Shift** run, **1–7** weapons, **Esc** menu, **Tab** automap (F/M/G/0/+/- inside),
**F1** help, **F2** save, **F3** load, **F4** volume, **F5** detail, **F6** quicksave, **F7** end game, **F8** messages,
**F9** quickload, **F10** quit, **F11** gamma, **Pause** pause. Cheats (`iddqd`, `idkfa`, `idclev`, `idbehold`, `iddt`, …) work.

## What is implemented

Everything runs in M-mode without any OS or firmware (`-bios none`); all code is RV64GC assembly in `src/*.s`
(about 40 modules, structured like the original program: `i_*` machine layer, `p_*` play simulation, `r_*` renderer,
`st_/hu_/am_/m_/wi_/f_` UI, `g_game`, `d_main`, `s_sound`, `p_saveg`). Python (`tools/mkdata.py`) only converts the
spec's `data/*.json` tables and the IWAD's DEHACKED lump into assembler data (`build/gen.inc`, `build/tables.s`).

* Machine layer: boot, trap handler (prints cause/pc/value and stops), timer from the CLINT `mtime` (10 MHz) →
  35 tics/s, NS16550 UART output, fw_cfg DMA to set up ramfb, virtio-mmio (modern) keyboard and sound drivers,
  command line from the device tree `/chosen/bootargs`, a memory allocator (permanent heap + per-level arena).
* Game: the complete game as specified for version 1.9 / Ultimate Doom (freedoom1) and Doom II 1.9 (freedoom2):
  title loop with all recordings (Ultimate Doom: 7 steps incl. DEMO4), demo playback, new game from the menu, all
  monsters, weapons, items, sector specials, doors/lifts/floors/ceilings/stairs/donuts/lights/switches/teleports,
  intermission, finales (text, cast, bunny/end pictures), status bar, messages, automap, menus, cheats,
  save/load (layout of chapter 12), the original's overflow behaviours listed in 13.2.
* Renderer: BSP, walls, floors/ceilings (visplanes), sprites with clipping, sky, fuzz, translations, low/high detail,
  screen sizes, wipe.
* Sound: sound effects mixed from the DS lumps (8 channels, distance/stereo rules of chapter 11) and music (MUS
  parser driving a simple software synthesizer), streamed to virtio-sound as 44100 Hz stereo S16.

### Known gaps

* Recording demos (`-record`) is not implemented (only playback). No network game.
* Saved games are kept in RAM (8 slots) – there is no disk device, so they are lost when QEMU exits. No config file;
  settings start with the defaults every time. Screenshot key only shows the message.
* Music uses a simple synthesizer (square/triangle/saw per instrument group, noise percussion), not the GENMIDI OPL
  synthesis of chapter 11 §8.
* Chat (multiplayer only) is not wired.
* `-file` PWADs are not supported (the WAD is linked into the image).

## How it was tested

All tests ran headless: QEMU with `-display none`, the monitor on a UNIX socket (`notes/tools/run.sh`,
`notes/tools/mon.py`), keys sent with `sendkey`, pictures taken with `screendump` and inspected.

* Boot → TITLEPIC → title loop plays DEMO1…DEMO4 with 3D view, status bar and messages (freedoom1);
  freedoom2 build shows its title (11 s) and plays its 3 recordings.
* `-timedemo demoN` for all recordings of both WADs runs to the end and exits with status 0. Recordings end
  in plausible situations (e.g. the player dies shortly before the end of DEMO1/2/4, as in the recordings;
  the freedoom2 DEMO1 ends with the player at 13% under attack) – no desynchronisation visible (no reference
  output was available to compare exactly).
* Menu: Esc → New Game → episode → skill starts E1M1; walking, turning, firing (ammo drops), use, automap,
  cheats (`idclip`, `iddt`, `idmypos`).
* Level end → intermission (counting, time/par) → next level (E1M2); E1M8 end → episode finale text
  (tested by temporarily making a cheat call `G_ExitLevel`; that change is not in the source).
* `-warp e m` direct start.
* Sound: recorded with `-audiodev wav`: 44100 Hz stereo stream at real-time length with music and effects present.
* Real-time pace checked against the wall clock (35 tics/s).

## Speed

`-timedemo` (QEMU TCG on the test host, one emulated hart):

| Recording | tics | real tics (1/35 s) | ≈ frames/s |
|---|---|---|---|
| freedoom1 DEMO1 | 7117 | 348 | 715 |
| freedoom1 DEMO2 | 7089 | 346 | 717 |
| freedoom1 DEMO3 | 6042 | 362 | 584 |
| freedoom1 DEMO4 | 3136 | 173 | 634 |
| freedoom2 DEMO1 | 2664 | 154 | 605 |
| freedoom2 DEMO2 | 5444 | 304 | 627 |
| freedoom2 DEMO3 | 2743 | 167 | 575 |

So normal play at 35 tics/s uses well under 10 % of the emulated CPU.

## Ambiguities and decisions

* **BUILD.md vs. 11 (music):** the Freedoom music lumps are MUS; the spec describes OPL/GENMIDI synthesis but
  allows any synthesizer. Decision: own simple synthesizer; therefore the `intro`/`introa` swap (which depends
  on the OPL device) never happens.
* **15 (DEHACKED):** the patch inside the Freedoom files is applied at build time by `tools/mkdata.py` (texts,
  things, frames, weapons, cheats, …), producing the same tables the running game would build. Only the WAD
  that is linked in is patched, which is the only one the game can load.
* **12 (saved games):** there is no storage device; decision: saves are stored in RAM in the layout of chapter 12,
  8 slots, lost when QEMU stops.
* **12 (recording):** not implemented (low priority; not needed for the title loop).
* **01 (command line):** an OS-less machine has no argv; decision: QEMU's `-append` string (device tree
  `/chosen/bootargs`) is split at spaces into the argument list.
* **01/16 (initial `gamestate`):** started as the demo screen state so that a key pressed before the first tic
  doesn't go to the level responders.
* **05 §14.2 / decision 5:** after the crossing overflow enlarges the block grid, cells beyond the originally loaded
  blockmap are read as empty instead of reading beyond the lump (contents undefined there).
* **10 (map titles):** no Plutonia/TNT title sets (only the two Freedoom files are targets).
* **Picture shape:** 320x200 → 640x480: each pixel 2 wide, rows chosen as `y*5/12`, giving the 4:3 picture.
* Decisions 1–32 of chapter 13.2 were followed as written (e.g. decision 12: `idclev` in Doom II passes episode 0,
  turned into 1 by `G_InitNew`; decision 9: 22nd/23rd neighbour rule; decision 26: stair crushing value 10).
