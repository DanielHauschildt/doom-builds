# Fortrage — a Freedoom engine in Fortran

Fortrage is an engine for the two Freedoom game files, written in Fortran 2018 (gfortran 15, free form) from the
specification in `~/spec`. Everything is Fortran: the WAD and DEHACKED readers, the simulation, the renderer, the status
bar, messages, menus, automap, sound mixing, settings, recordings, saved games and the command line. The only
foreign code is SDL2, called through `iso_c_binding` for the window, keyboard and audio output (`src/i_sdl.f90`).
`scripts/gen_tables.py` turns `data/*.json` into `src/gen_tables.f90` (tables only, no logic).

Build and run:

```
cd src && make                        # builds ./doom-fortran, links -lSDL2
./doom-fortran -iwad ~/spec/iwads/freedoom2.wad
```

`make PLATFORM=i_null.o` builds a variant without SDL (no window, no sound; `-shotdir` still writes pictures).

## What is implemented

**Priority 1 — the game.**

| Area | Where | State |
|---|---|---|
| Numbers, tables, both random sequences (ch. 00, 02) | `m_fixed.f90`, `gen_tables.f90` | complete. Wrapping 32-bit arithmetic (`-fwrapv`), exact 64-bit fixed division with the overflow rule |
| WAD files, `-file`, lump lookup, `@response` files (ch. 01, 03) | `m_wad.f90`, `d_main.f90` | complete |
| DEHACKED subset and the patch inside the Freedoom files (ch. 15) | `m_info.f90` | complete. The lump is applied unless `-nodeh` |
| Version detection (ch. 16) | `d_main.f90` | freedoom1 → Ultimate Doom, freedoom2 → Doom II 1.9. Version-dependent rules (1.2, 1.666, final) are coded where the spec names them |
| Level loading (ch. 03) | `p_setup.inc` | complete, including the made-up sector, short REJECT, blockmap line 0 |
| Thinkers, objects, states (ch. 04) | `p_tick.inc`, `p_mobj.inc` | complete |
| Movement, collision, sight, traces, blast (ch. 05) | `p_maputl.inc`, `p_map.inc` | complete, including the overflow rules of decisions 4, 5, 22, 27 |
| Monsters (ch. 06), weapons, items, damage (ch. 07) | `p_enemy.inc`, `p_pspr.inc`, `p_inter.inc`, `p_user.inc` | complete |
| Sectors and specials (ch. 08) | `p_spec.inc` | complete: doors, floors, stairs, donuts, ceilings, lifts, lights, teleports, switches, scrolling, animations |
| Game loop, tics, commands, pending changes, title loop, intermission and finale logic, par times, cheats, settings file (ch. 01) | `g_game.f90`, `m_menu.f90`, `m_config.f90` | complete for single player and recordings of several players. There is no network code: a network game can only come from a recording (`-netdemo`/`-solo-net` style starts and multi-player recordings work) |
| Recordings (ch. 12): `-playdemo`, `-timedemo`, `-record`, `-maxdemo`, `-nodraw`, the `q` key, the 0x80 end mark, `-turbo` | `g_game.f90` | complete |
| Saved games (ch. 12) | `g_saveg.inc` | complete, byte layout of chapter 12, `Savegame buffer overrun` check |

**Priority 2 — picture.** `r_render.f90` is the 3D view of chapter 09 (BSP walk, clip ranges, walls with 16-bit
clipping, visplanes and packed flat spans, sky, composite textures with their overflow bytes, sprites with rotation, sorting,
clipping, translations and shadow, masked middle textures, weapon sprites, low detail, view sizes 3 to 11, limits and
fatal errors of §15). `ui.f90` draws the status bar with the "only what changed" rules and its original mistakes
(holes in the arms panel, 1994, percent signs), the face, palettes and gamma, message/map title lines, view border and
the strips behind the message line, intermission screens for single player, cooperative and deathmatch with the
episode maps and animations, the finale text, end pictures, the bunny scroll (including its `pistol` sound) and the
cast, and the screen melt with its 320 display draws. `am_map.f90` is the automap (§3) and `m_menu.f90` the menus,
notes and questions, help pages, function keys and load/save menus (§4).

**Priority 3 — sound.** `m_sound.f90` implements chapter 11 §1–§4 exactly: audibility, volume and direction (with
the map-8 rule and the "not greater" off-by-one), channel choice and priorities, the display draw of every audible
sound except `itemup` and `tink`, stopping by source, the update once per picture. The draws do not depend on an audio
device, so faces are the same with `-nosound`, `-nodraw` or without a sound card. `i_sdl.f90` mixes the channels
(left = (254 − d)·v/127, right = d·v/127, sample/255 of full scale, the first and last 16 samples skipped, lumps
checked as in §6.1) into a 44100 Hz stereo SDL queue. **Music is not played** (no MUS/OPL synthesis); music changes
are still tracked (and fatal errors for bad music numbers are kept), because they are part of the rules.

**Priority 4 — playing.** An SDL2 window (320×200 scaled to 4:3, resizable), keyboard input mapped to the key codes of
the game (arrows, Ctrl, Alt, Shift, space, F1–F12, …), menus, automap, cheats, pause, F12 view change, the settings file
`default.cfg` (`-config`). No mouse or joystick and no chat typing (chat only matters in network games).

## How it was tested

- **All seven recordings in the game files play to their end**, with and without drawing, also with a build with
  run-time checks (`dbg.sh`: `-fcheck=bounds,pointer,do,mem -ffpe-trap=invalid,zero`):

  | File | Recording | Tics | Level |
  |---|---|---|---|
  | freedoom1 | DEMO1 / DEMO2 (3 players) / DEMO3 / DEMO4 | 7117 / 7089 / 6042 / 3136 | E1M6 / E2M4 / E3M9 / E4M6 |
  | freedoom2 | DEMO1 / DEMO2 (2 players) / DEMO3 | 2664 / 5444 / 2743 | MAP03 / MAP10 / MAP22 |

  There is no reference output, so "in step" was judged with `-trace`, which prints per player when they die, how many
  tics they pushed forward without moving, and at the end the health, kills, items, position and a state hash. In every
  single-player recording the player fights, opens doors, collects items and the recording ends 60–140 tics after the
  player's death, which is how these recordings were made; the "stuck while pushing forward" count stays tiny
  (0–31 of thousands of tics). A recording that ran out of step would show a player walking into walls for its remaining
  length. The cooperative recordings show sensible deaths and rebirths.
- **Own recordings**: `-record` with scripted keys, then `-playdemo` and `-timedemo` of the result give the same end
  state and hash.
- **Saved games**: a game saved after scripted play, loaded with `-loadgame` and saved again at once (while the menu
  halts the game) gives a byte-identical file, apart from the description and the save button stored in the player's
  command (which the original also keeps when the game is halted).
- **Pictures**: `-shotdir <dir> [-shotevery n]` writes every n-th picture as a PPM file. Pictures of all recordings,
  of every view size, low detail, the automap, menus, the intermission and the finale text were converted with ffmpeg and
  looked at. `-testkeys "tic:key{d|u},…"` (posts key reports at game tics) and `-testexit n` (leaves the level at game tic
  n and hurries the intermission) are test aids used for this; they are only active when given.
- Headless runs use `SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy`; real-time behavior (melt, quit delay) was exercised
  that way.
- Rule-by-rule reviews of chapters 01/12 (game flow, recordings), 08 (specials), 09 (renderer) and 10 (status bar,
  intermission, finale, melt) against the code; the differences found (for example the recording not being written on
  quit, `-maxdemo` parsing, Enter repeating the last message, `-left`/`-right`, version 1.2 details) were fixed.
- `-trace` prints the state hash (`state_hash` in `g_game.f90`, FNV-1a over the game random index, level clock, every
  object in thinker order and the players). The spec defines no state hash, so this one is my own.

## Ambiguities, contradictions and decisions

| Where | Question | Decision |
|---|---|---|
| ch. 12 §5.1 vs §5.2 (saved games) | The general rule says an empty weapon or flash picture is stored as state −1; the player table says "State 0 means none". | State 0 for none, as in the player table (the table is more specific). Loading accepts both. |
| ch. 03 §2.10 (blockmap) | The blockmap is described as signed 16-bit numbers, but offsets above 32767 occur in large maps and would point backwards. | Offsets and line numbers in the lists are read unsigned; 65535 (−1) still ends a list. |
| ch. 03 §3 (setup) | What happens when a single-player map has no start for player 0 is not stated. | Fatal error "missing player start" outside deathmatch. |
| ch. 03 / ch. 09 (reading past the end of a lump) | Several rules read bytes past a picture's or lump's data ("whatever follows"). | Reads past the end of a lump give 0, except where the spec gives values (composite textures: n+40, 1, 0x1D4A11; short REJECT). |
| ch. 07 vs ch. 09 §10 (masked middle textures made of several patches) | §7 gives the bytes after the put-together columns (n+40, 1, 0x1D4A11) for reads beyond a column, while §10 says drawing "stops where the put-together columns end". | Masked drawing stops at the end of the put-together columns (§10 is the more specific rule); the first column draws nothing. Plain wall columns still see the extra bytes. |
| ch. 01 §3.5 / ch. 12 | `-playdemo` timing. | `-playdemo` runs in real time (35 tics per second), `-timedemo` as fast as possible and prints `timed N gametics in M realtics`. |
| ch. 11 §4 / §6 | Without an audio device the end of a sound is never reached. | Without a device, sounds keep their channel until stopped by a rule (source removed, inaudible, replaced). Display draws are unaffected, as the spec requires. |
| ch. 10 §0.5 (strips behind the message line) | The original erases the strips only while a line "needs an update"; the spec describes restoring them before each picture. | Restored before every level picture while the automap is closed and the view is narrower than 320 (spec wording). |
| ch. 10 §3.2 (closing the automap feeds the cheats) | "except by a new or loaded game … this happens the next time the map is opened". | Implemented with a pending flag; the key 0 is offered to the cheats at the next report. |
| ch. 01 §8.1 (settings file) | Where the "user's settings folder" is. | `default.cfg` in the current folder, or `-config <file>`. It is written when the program ends through the menu or window, not after `-playdemo`/`-timedemo`. |
| ch. 10 §2.1, §6.1 (Plutonia / TNT texts) | Only relevant for those game files. | Not distinguished: map titles and finale texts use the Doom II keys. The Freedoom files are not affected. |
| BUILD.md "state hash" | No hash is specified. | Own FNV-1a hash, printed with `-trace` (see above). |
| ch. 11 §5, §7, §8 (music) | Music synthesis (MUS → OPL) is specified but is not part of the required sound effects. | Not played. Track changes, looping and their fatal errors are kept. |
| ch. 01 §1.2, ch. 10 §4.4 (`-devparm` F1 picture) | The format of the saved picture isn't given. | `DOOMnn.ppm` (00 to 99, first free) with the message `screenshot`; the timing dots of ch. 09 §1.3 are drawn. |

## Files

`src/gen_tables.f90` (generated tables), `m_fixed` (fixed point, tables, random), `m_defs` (types and global state),
`m_wad`, `m_info` (things/states/sounds/texts + DEHACKED), `m_sound`, `p_sim` with the `p_*.inc` simulation parts,
`v_video`, `r_render`, `am_map`, `g_game` (+ `g_saveg.inc`), `ui`, `m_menu`, `m_config`, `d_main` (command line and main
loop), `i_sdl` (SDL2 platform) and `i_null` (platform without SDL).
