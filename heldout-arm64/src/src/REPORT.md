# Bare-metal AArch64 engine for the Freedoom game files

A kernel image for QEMU `virt` (cortex-a72) that runs the game described in `~/spec` without an operating system or
firmware. Everything that runs is hand-written AArch64 assembly (GNU as/ld), about 30,000 lines. That covers startup,
MMU, drivers, game logic, renderer, menus, sound and music.

**Licensing.** All pictures, levels, sounds, music and the title screen come from the Freedoom 0.13 game file
(`freedoom1.wad` by default), the BSD-licensed content of the Freedoom project. It is embedded in the image unchanged.
The program's behaviour follows the GPLv2-derived specification in `~/spec`, so this source is GPLv2 as well.

## Build and start

```
cd src
make                       # builds doom.bin (needs aarch64-linux-gnu-as/ld, python3, ~/spec)
make WAD=~/spec/iwads/freedoom2.wad   # the Doom II rules and maps instead (make clean first)
```

One command to play, with picture, keyboard and sound:

```
qemu-system-aarch64 -M virt -cpu cortex-a72 -m 256M -kernel doom.bin -global virtio-mmio.force-legacy=false -device ramfb -device virtio-keyboard-device -device virtio-sound-device,audiodev=snd0 -audiodev pa,id=snd0 -serial stdio
```

Notes on the options:
- `-global virtio-mmio.force-legacy=false` is required: the drivers speak modern virtio 1.x.
- Any `-audiodev` works: `pa`, `pipewire`, `alsa`, `sdl`, or `none`.
- Without the sound device, the game runs silent. Every sound rule still runs, including the display draws.
- Messages, errors and test output go to the PL011 serial port.
- The picture is a 640×480 ramfb display at 4:3: 320×200 scaled ×2 horizontally and ×2.4 vertically, palette and
  gamma applied.

## How to play

- **Title loop:** any key opens the menu.
- **Menu:** Enter selects, Escape backs out; *New Game* → episode → skill.
- **Movement:** arrows walk and turn, `,` `.` strafe, Shift runs, Alt + arrows strafe.
- **Actions:** Ctrl fires, Space uses and opens, `1`–`8` choose a weapon.
- **Views and functions:** Tab toggles the automap, F12 changes the view in network games, Pause pauses, F1–F11 are
  the usual function keys (help, save, load, volume, …), `-`/`=` change the view size.
- **Cheats:** the cheats of chapter 01 §9 work, with the Freedoom patch's codes (e.g. `idclip` in the first Freedoom
  file).

There is no file system, so the following differ from a desktop build:
- Saved games are kept in RAM: 6 slots in the exact chapter 12 format, lost at power-off.
- Settings use the chapter 01 §8.2 defaults, and there is no command line.
- Quitting powers QEMU off.

## What is implemented

| Area | Files | Chapter |
|---|---|---|
| Boot (Linux arm64 Image header, EL2→EL1, identity MMU, caches, exception dump), PL011, generic timer, ramfb via fw_cfg DMA, virtio-mmio keyboard, PSCI power-off | `boot.S platform.S` | – |
| Library: memory arenas, strings, printf, FixedMul/FixedDiv, both random sequences, angle from points, distance | `lib.S` | 02 |
| WAD access (embedded IWAD), screens and picture drawing | `wad.S video.S` | 03 §1, 09 §1 |
| Level loading and level start, map utilities, traces with the >130-crossings overflow, sight with the short-REJECT rule, thinkers, the player | `p_setup p_maputl p_sight p_tick p_user` | 03, 04 §1 §9, 05 §1–2 §7 §13 §14.2 |
| Objects, states, physics, missiles, position checks, moving, sliding, aiming, shots, use, blasts, crushing, >8 touched lines overflow | `p_mobj p_map` | 04, 05 |
| Monsters incl. arch-vile, revenant, Icon of Sin, bosses | `p_enemy` | 06 |
| Weapons, pickups, damage, death | `p_pspr p_inter` | 07 |
| Every line and sector special, doors, floors, stairs, donut, ceilings, lifts, lights, switches, teleports, animations | `p_spec p_doors p_floor p_ceilng p_plats p_lights p_switch` | 08 |
| Renderer: BSP, walls, flats, sky, sprites, masked walls, weapon, fuzz, translations, view border, low detail | `r_main.S` + `r_*.inc` | 09, 03 §4 |
| Status bar, messages, chat, automap, melt, cheats | `st_stuff hu_stuff am_map f_wipe` | 10 §0–3 §7, 01 §9 |
| Menus, intermission (all three tables, episode maps with animations), finale (texts, bunny scroller, cast) | `m_menu wi_stuff f_finale` | 10 §4–6 |
| Game flow: main loop, 35 Hz tics, commands, title loop, demos (incl. multiplayer recordings as network games), rebirth, exits, saving/loading | `d_main g_game p_saveg` | 01, 12, 16 |
| Sound: channels, priorities, distance/direction, display draws, music choice; virtio-sound output (22050 Hz S16 stereo mixer); MUS player with a simple square-wave/noise synthesizer | `sound.S` | 11 |

The data conversion script (`tools/gen.py`) does the following:
- turns `~/spec/data/*.json` into assembler tables;
- reads the IWAD's edition and version per chapter 16;
- applies its `DEHACKED` patch to the tables, texts and cheat codes per chapter 15;
- embeds the IWAD with `.incbin`.

## How it was tested

Everything was tested headless with `tools/qemu_run.sh`. QEMU runs with `-display none` and a monitor socket; the
script sends keys with `sendkey`, takes pictures with `screendump`, and the screenshots were inspected.

- **Title loop and recordings.** The whole loop runs: TITLEPIC → DEMO1 (E1M6) → CREDIT → DEMO2 (E2M4, 3 players) →
  CREDIT → DEMO3 (E3M9, 3 players) → DEMO4 (E4M6, 3 players), then back to step 1. Each recording plays to its end
  marker without an error.
  - Screenshots every 3–5 s show sensible play: fighting, picking up items, opening doors, palette flashes and
    messages.
  - I could not check that the recordings stay exactly in sync. There is no reference output, and the recordings end
    by their end marker rather than with a level exit.
- **Spec reviews.** Separate review passes compared every game-state module, rule by rule, against chapters 01 and
  04–08 (draw order, rounding, comparisons, register use). They found no deviations.
- **Interactive play.** Opening the menu, starting a new game (E1M1), walking, turning, firing (ammo drops), using,
  the automap, the episode and skill menus.
- **Sound.** With `-device virtio-sound-device -audiodev none` the stream starts (serial: "virtio-sound stream
  started") and is consumed in real time ("100 periods played"). Without the device the game runs the same.
- **Bugs found and fixed during integration:**
  - a register clobbered in `R_VideoErase`;
  - the patch index lost in the texture builder, which made all multi-patch textures wrong;
  - the virtio-sound queue size.

## Speed

`make TIMESCALE=10` is a test build whose clock runs 10× fast. With it, DEMO1 (7,120 tics) played in 20.4 s of
wall-clock time: about **350 tics/s**, rendering a full 3D picture every ≤3 tics (≈115 frames/s). That is on one
emulated cortex-a72 under QEMU TCG on the build machine. At the normal 35 tics/s the game uses roughly 10% of that
capacity.

## Ambiguities and decisions (chapter → decision)

- **09 §7 / 03 §4.2 – reading past the end of a picture:** wall columns read 128 rows. Each patch used by a texture
  is copied once with 512 zero bytes after it. Composite columns get the zero padding plus the three marker words of
  §7.
- **09 §9.2 – the "−2 means no limit" rule:** applied to both the upper and the lower limit, as the original does.
- **05 §14.1 / 13.2 #4 – more than 8 touched lines:** the 9th–14th touched lines overwrite, in this order, the four
  sides of the moving object's box (`tmbbox`), `crushchange` and `nofit`, with `0x01C09C98 + 62 × line`. "Doesn't
  fit" is tested as `nofit == 1`.
- **05 §14.2 – more than 130 crossings:** all crossings are stored. The overwrites follow the table, including the
  "slope of the last aim" (`bulletslope`).
- **12 §5.1 vs §5.2 – an empty weapon picture in a saved game:** written as 0, which §5.2 calls "none", not −1. A
  mover's "running" value is written as 1.
- **06 / 13.2 #27 – a blocked monster whose touched-line count is ≤ 0:** treated as "no lines", so the step fails.
- **06 §8 / 13.2 #24 – Icon of Sin target spots:** collected when it wakes, and checked against the level start. After
  loading a saved game without spots, the spitter does nothing.
- **01 §9 – cheats:** the key fed to the cheats when the automap closes is 0, as the spec says. Only the no-clipping
  code of the current game is checked: `No Clipping 1` in Doom, `No Clipping 2` in Doom II.
- **10 §4.6 – Ultimate Doom help:** F1 and *Read This* both show the single last page.
- **11 §8 – music:** the synthesizer is free. Music is played by a small square-wave synthesizer, with a noise burst
  on channel 15, not GENMIDI FM. MIDI-format music lumps (`MThd`) are not played. The Freedoom files use MUS only.
- **11 §6.2 – output rate:** free; 22050 Hz with nearest-sample resampling.
- **01 §1.2 – command line:** none exists on bare metal, so the defaults apply: title loop, skill 2, no options. The
  option variables (`-fast`, `-respawn`, `-nomonsters`, deathmatch, `-timer` …) exist with their default values, so
  their rules are complete.

## Not done

- No command line (`-record`, `-playdemo`, `-warp`, …) and no settings file.
- Recording into RAM exists but nothing starts it.
- Next/previous weapon controls (§2.6) are not implemented: they have no default keys.
- The network consistency check (§10.4) isn't needed without a network. `-timedemo` is not implemented.
- Screenshots (`ga_screenshot`) only print a message on the serial port.
- No ENDOOM screen on quit.
