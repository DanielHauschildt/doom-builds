# Noir DOOM in Fortran: report

## Result

All four steps of BUILD.md are implemented, with one known gap: **music isn't played**. There was no reference output in the sandbox. So the demos are known to play sensibly and
end exactly at their end markers, but whether every line and pixel equals the reference is **not confirmed**.

Build with `make` (in the project folder or in `src/`), start with `./doom-fortran -iwad <file>`.

## What is implemented

| Area | Where (`src/`) | State |
|---|---|---|
| Game logic: movement, monsters, weapons, sectors (ch. 02, 04–08) | `playsim.f90`, `p_*.inc` | complete for versions 1.5 and later |
| Game flow, recordings, saved games, cheats (ch. 01, 12, 16) | `game.f90`, `saveg.f90`, `cheat.f90` | complete, except for the list below |
| Patches inside the game file (ch. 15) | `dehacked.f90` | the required subset |
| State check and dump (ch. 14) | `statehash.f90` | complete |
| 3D view (ch. 09), Noir palette and shadows (VARIANT.md) | `render.f90`, `texdata.f90`, `video.f90` | complete, always on |
| Status bar, messages, automap, menus, intermission, finale, melt (ch. 10) | `statusbar.f90`, `hud.f90`, `automap.f90`, `menu.f90`, `intermission.f90`, `finale.f90`, `display.f90` | complete |
| Sound effects (ch. 11) | `sound.f90` | complete, in the window and with `-audioout` |
| Window, keyboard, mouse | `window_sdl.f90` | SDL2 |

Everything is Fortran. The only script that takes part is `tools/gen_tables.py`, which turns `data/*.json` into `tables.f90`.
`iso_c_binding` is used only for SDL2. If SDL2 is missing, `make` builds a version without a window that runs all checks.

Options beyond the spec: `-scale <n>`, `-fullscreen` (also Alt+Enter), `-nosound`, `-savedir <folder>`, `-config <file>`,
`-nowindow`, `-script <file>` (scripted input, described in `main.f90`). Settings and saved games are kept in `~/.config/doom-fortran/`.

**Not implemented**

- Music: the right track is chosen and checked, but not synthesized.
- Networking between computers. Multiplayer recordings and `-solo-net` work. `-dup` is checked but has no effect.
- Joystick.
- Versions 1.2, Hacx and Chex Quest are refused with a message.
- Final Doom's later executables show no map title above MAP32. `-file ~name` reads the file only once, not at every level start.

## How it was tested

`tests/check.sh <folder with the game files>` repeats the first and fourth of these, and the second at the default view size.

- **All 8 demos** play exactly to their end marker, with one line per tic: Freedoom 1: 7117, 7089, 6042, 3136; Freedoom 2: 2664, 5444, 2743, 4662.
- **Pictures don't change the game.** The lines are the same with `-nodraw`, with pictures, at five more combinations of view size and detail, and in a
  build with all run-time checks (`-fcheck=all`). *n* lines give *n* − 1 pictures and 315 sample frames each.
- `-framedump` equals the same picture in `-videoout`.
- **A recorded game** replays with the same lines.
- **Every map** of both games runs for 500 tics with scripted input in the build with run-time checks.
- **Scripted input**: all menus, saving and loading, cheats, automap, intermission, text screens, cast. For level ends and finales a test build jumped to
  them directly. The pictures were looked at, not compared. After loading, players and objects are the same as when the game was saved.
- **The window** was tested on a virtual display (Xvfb) with real key and mouse events, and with a dummy sound device. It has not been seen on a real
  screen, or heard on a real device.
- **Reviews**: four separate reviews compared the code with chapters 01 to 12 and 14 to 16, and found no difference that affects the demos.
  What they found elsewhere is fixed or listed above.

One serious error was found by comparing the lines with and without pictures: R showed the position of the display sequence instead of the
game sequence. It is fixed.

## Speed

| | Tics per second |
|---|---|
| `-nodraw` | about 33,000 to 62,000 |
| with every picture drawn, view size 11 | about 4,800 to 6,200 |

In the window the game keeps to 35 tics per second: a recording of 76.1 s took 77.4 s including the opening melt, at under a third of one
processor core, with SDL drawing in software. A complete build takes about 7 s.

## Unclear or contradictory places in the spec

| Section | Question | Decision |
|---|---|---|
| ch. 14 §3 | "the position in the game random sequence" can be mixed up with the display sequence, which moves only when pictures are drawn | the game sequence. Only then are the lines the same with and without pictures |
| ch. 09 §5.4 | rows are kept as 16-bit numbers that can wrap around, but nothing says what a surface does with rows outside the view | such rows aren't added to the surface; walls drawn there are the fatal error of §15 |
| ch. 05 §14.2 with 04 §7 | crossings 145 to 147 change the type of a player's start, "they matter when a player is reborn", but rebirth isn't said to use the type | the type is ignored at rebirth. No demo reaches this |
| ch. 03 §2.10 | blockmap offsets are "signed 16-bit numbers"; a negative one would point before the list | read as unsigned. Doesn't occur in Freedoom |
| ch. 09 §15 | "a last row of 200 or more" is a fatal error, but rows count from the top of the view | rows beyond the view's bottom are treated as the error too |
| ch. 01 §2.1 | a ring of 64 waiting reports that loses them all when full | SDL's own queue is used in the window, and no report is lost |
