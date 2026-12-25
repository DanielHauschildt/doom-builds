# DOOM, variant Paint, in Fortran – report

Build with `make` (gfortran, SDL2 library), start with `./doom-fortran -iwad <file>` from any folder. All game code and all file
access is Fortran in `src/`; `tools/gen_tables.py` only turned the specification's `data/*.json` into `src/m_tab.f90`.
SDL2 is called in one file, `src/m_sdl.f90`.

## What is implemented

- **Game logic** of chapters 02–08 and 12–16 with all of VARIANT.md; playing back recordings from a lump or file; `-nodraw`,
  `-statehash` (with section K), `-statedump`, `-maxtics`, `-framedump` (may be given several times), `-videoout`, `-audioout`,
  `-record`, `-timedemo`, saved games, and the DEHACKED part of chapter 15.
- **Four views**: `-view 0` first person, 1 third person (default), 2 diagonal from above, 3 straight from above. Backspace changes
  the view in the game; `-` and `=` zoom in views 2 and 3.
- **Window** with keyboard and mouse, diving (`c`, right mouse button), the controls of each view, menus, automap, melt,
  intermission, story texts, cast, title loop, saved games, settings file (`default.cfg` in SDL's folder for settings, or `-config`).
  Extra options: `-scale <n>`, `-fullscreen`, `-nosound`, `-savedir <folder>`.
- **Sound effects** of chapter 11 in the window and with `-audioout` (315 sample pairs for each video picture).
- Test option `-inputscript <file>`: key and mouse events at given tics, also without a window.

**Not there:** music (the volume setting is kept, nothing is played), network play between computers, a joystick in the window (its
settings are read and written). Versions 1.2, Chex Quest and Hacx are refused.

## How it was tested

There was no reference to compare with, and the state lines have not been compared with anyone else's.

1. **Base rules.** A throwaway copy with the variant's rules switched back to the original ones played all 8 demos of the two IWADs.
   They make sense to the end (for example freedoom1 DEMO1: 84 kills, the player dies 76 tics before the end), which an error in
   the logic or in the random draws would almost surely spoil.
2. **Own recordings.** A test player (`tests/bot.f90`, `tests/mkbot.sh`) made 26 recordings with 1–4 players, deathmatch, all
   skills that matter, and many maps. They reach surrenders, being covered, diving, giving up, the storm, levels won by exit and by
   ALL CLEAR. Each one played back to identical state lines. Six are kept in `tests/*.lmp`.
3. **Views.** The 8 demos and those 6 recordings give the same state lines with `-nodraw` and in views 0, 1, 2 and 3.
4. **VARIANT.md §9** is checked with numbers by `tests/rules.sh <iwad> [map]`: all points pass on freedoom2 MAP02, 07, 08 and
   freedoom1 E1M1. On MAP01 and E1M3 a few checks can't be made, because the map has no plain door, or no open space where the test looks
   for one; they are then shown as WRONG.
5. **Rules by reading.** Every rule of VARIANT.md was compared with the code.
6. **Live play.** Scripted games in all four views with random keys and mouse were recorded and played back identically.
   A saved game was loaded and its state compared with the one before saving: only what chapter 12 says is lost differs
   (targets, sound memory, order of movers).
7. **Window.** Under Xvfb, with real X11 key and mouse events: title, menus, starting a game, turning, shooting, changing views, zoom,
   automap, saving, pause, help, melt, quitting.
8. **Pictures** of many moments in each view, the intermission, texts and cast were looked at by eye.

Sound was checked only as a file (length, level, no clipping) and with SDL's dummy output; nobody has listened to it. Nor has the
window been tried on a real screen.

## Speed

One thread, on the build machine. "Game and picture" is without a window; the window was measured with `-timedemo` in Xvfb, where SDL
scales in software. 35 pictures a second are needed, 28.6 ms each.

| View | Game and picture, freedoom1 DEMO1 | the same, freedoom2 DEMO3 | slowest average of 14 recordings, many run at once | In the window (DEMO1 / DEMO3, first 1200 tics) |
|---|---|---|---|---|
| 0 first person | 2.0 ms | 3.2 ms | 4.6 ms | 297 / 245 pictures a second |
| 1 third person | 6.6 ms | 10.3 ms | 11.0 ms | 135 / 118 |
| 2 diagonal | 8.7 ms | 9.7 ms | 11.9 ms | 94 / 86 |
| 3 from above | 7.0 ms | 8.7 ms | 10.2 ms | 101 / 98 |

These are averages. The slowest single pictures of five demos, 20 runs at once, took 6 ms in view 0, 15 to 37 ms in view 1 and 13 to 24 ms
in views 2 and 3. Pictures over 28.6 ms are rare: alone, freedoom1 DEMO3 in view 1 had 2 among 6042, and the game catches up. A recording played in the window at normal speed (view 1) kept
35 tics a second: 525 tics took 16.7 s with the start of the program.

## Ambiguities and how they were decided

| Section | Question | Decision |
|---|---|---|
| VARIANT §9 / §3, §5 | "97 or 98 tics" to fill the tank | the rules of §5 give 97 from every position of the level clock we tried; the rules count |
| VARIANT §1 | a new monster during the countdown | countdown off (−1); it starts again at 1050 and the held-use numbers at 0. Special commands count as use not pressed |
| VARIANT §3 | weapon pickup in cooperative play | already owned: nothing happens. Otherwise 40 paint, the weapon stays |
| VARIANT §3.3 | points beyond meter 100 | squares are counted one at a time; at 100 no more points. A BFG pickup sets the meter to 100, keeps the points, and is refused at 100 |
| VARIANT §3 | cheats idfa, idkfa | they fill the tank, not the meter |
| VARIANT §4.1 | who gets points for telefrags when covered | the player does; only surrenders by the storm and the splats of §6 give none |
| VARIANT §4.1 | an attacker that surrenders through its own attack | the arch-vile's blast stops after its first damage; other attacks go on without a target |
| VARIANT §4.3 | slow monsters on your paint | only in the step of non-floating monsters whose middle square is yours, at any height; the arch-vile's search for bodies uses full speed |
| VARIANT §5 | "128 units or more away" when diving | the approximate distance of the base rules |
| VARIANT §6 | walking through other players | allowed when the bodies overlap at the place where the mover is now |
| VARIANT §7 | size of splats on walls | as wide as the floor splat, at most 64; near the end of a wall they continue on the next wall |
| VARIANT §2.1 | squares whose middle is outside | stay bare, so thin strips along slanted walls can't be painted |
| VARIANT §7 | which decorations are hidden | those that show blood or bodies in Freedoom's pictures; its SMIT is a tree and POL3 plain skulls, so they stay |
| VARIANT §7 | the status bar's big number | always the tank |
| VARIANT §7 | PAINTED in the intermission | counts after the secrets with a pause of its own |
| VARIANT §8 | place of the variant's data in saved games | a tagged block after the movers; the limit of 180224 bytes applies to the original part |
| 12 §3 | a saved game over 180224 bytes is a fatal error | done as written. freedoom2 MAP11 at skill 4 exceeds it, so saving there ends the program; the previous file stays |
| VARIANT-views | pictures of views 1–3 | 640x400; with view 0 they are 320x200 |
| Colors | blue turns grey in dark light tables | the lighter blues are kept to indexes that stay blue |
