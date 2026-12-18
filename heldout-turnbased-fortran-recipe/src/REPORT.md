# Fortdoom: turn-based Freedoom engine in Fortran

`make` builds `build/fortdoom`; `./doom-fortran -iwad ~/spec/iwads/freedoom2.wad` starts it from any folder.
All engine logic and file I/O is Fortran (gfortran 15); SDL2 is reached through `iso_c_binding` only in `src/m_sys.f90`.
Python is used only to turn `data/*.json` into `src/gen_tables.f90` and to check test output (`tools/check_variant.py`).
The architecture, module by module, is in `docs/ARCH.md`.

## What is implemented

| Area | Files | Contents |
|---|---|---|
| Data (02, 03, 15, 16) | `m_fixed m_wad m_data m_deh m_argv gen_tables` | fixed point, tables, both random sequences, WAD/maps/textures/sprites, IWAD search, edition and version detection, DEHACKED subset, response files |
| Playsim (04-08) | `m_play` + `p_*.f90` | objects, player, movement and collision, sight, monsters, weapons, items, damage, all sector specials and movers, version rules of 16.5 |
| Renderer (09) | `m_video m_render r_main` | BSP walls, flats, sky, sprites, masked walls, weapon, colormaps, border, melt, screenshots |
| UI (10) | `m_ui st_stuff hu_stuff am_map mn_menu wi_stuff f_finale` | status bar, cheats, messages and chat, automap, menus, intermission, finale and cast |
| Sound (11) | `m_sound s_sound m_synth m_sys` | 8 channels with distance/stereo, priorities, display draws of 11 §3; MIDI/MUS music through a small FM synth |
| Game loop (01) | `m_game g_input g_game g_main main` | startup order and every option of 01 §1.2 (`-iwad -file -playdemo -timedemo -record -maxdemo -loadgame -skill -episode -warp -respawn -fast -nomonsters -deathmatch -altdeath -timer -avg -turbo -dup -shorttics -devparm -nodraw -solo-net -config -extraconfig -savedir -gameversion -pack -nodeh`), input reports and commands (§2, incl. next/previous weapon and double clicks), the tic of §3.1, pending changes, turbo warning, pause/save buttons, time keeping (§3.5) and `-timedemo` (§3.6), new game/level start/rebirth/level completion/next map/par times, the title loop of 16.5.19, the settings file of §8, ENDOOM on quitting |
| Recordings and saves (12) | `g_demo` | record/playback/timedemo with every end rule, version check (decision 1, short 1.2 header), coarse turning while recording, saved games byte for byte as 12 §5 with the loading rules of §6 (decision 21) |
| Variant | `g_game` (`tb_level`), `g_input` | everything of VARIANT.md, below |

### The variant in the tic loop

After the commands of a tic are there and the pause/save buttons were obeyed, a level tic that would run (not paused, not
stopped by the menu, not a network game) is decided as VARIANT §2 says: it runs if player 0 isn't alive, if an action is under
way, or if the delivered command starts one (§3.1, first matching row: fire / change weapon -> weapon action; forward or
sideways / use / wait / a turn taking the body more than 45° from the anchor -> step; special commands never start one).
Otherwise it waits: only the free turn is applied to the body, nothing of the level runs and the level clock stays; status bar,
automap and messages tick as usual and the game clock goes up. The anchor is set at the end of every running tic, at every
level start (incl. rebirth) and after loading. A step lasts 8 tics; a weapon action ends after the first tic from the 8th on
that ends in a `weapon ready` state, at the latest after tic 105. The first tic uses the delivered command, later tics the
repeated command (forward, sideways, buttons of the first tic, turn 0; fire only in tics 2-8 and afterwards while no earlier
tic of the action ended in a state that is neither ready nor `raise weapon`). Death ends an action; while dead every tic runs
with the delivered command. The wait button is bit 64, key setting `key_wait` (default `z`, scan code 44).

## How it was tested

- **IWAD recordings without the variant** (`FORTDOOM_NOVARIANT=1 ./doom-fortran -iwad ... -timedemo demoN -nodraw`): all
  eight DEMO1-DEMO4 lumps of freedoom1 and freedoom2 play to their end marker (2664 to 7117 tics). Five of them are cooperative
  three-player recordings (network games, so the variant never applies to them). A per-tic trace (`FORTDOOM_TBDEBUG=2`) was
  checked for desync symptoms: no stretch of 20+ tics in which a living player pushes forward or sideways without moving,
  health falls gradually, deaths come from fights, and after deaths the players press use and are reborn as in the
  original. None of the recordings reaches an exit, so level-completion events could not be compared; the intermission and
  the next-map logic were exercised with `FORTDOOM_EXITTIC`.
- **Own recordings for the variant** (`tests/variant/*.script`, scripted input made by the game itself with `-record`):
  `rules` (free turns, a turn beyond 45°, steps, single shots, held fire, the `idkfa` cheat while waiting, a weapon change to
  the chaingun and held chaingun fire, the wait key, use, a pause in the middle of a step, the automap and the menu while
  waiting, a long hold of `z`), `nocheat` (the same without the cheat), `death` (freedoom2 MAP04: the player waits until
  killed, presses use, the level restarts, a turn and a step on the new level), `save`/`load` (save from the menu while
  waiting, then `-loadgame`). `tools/check_variant.py` re-implements the rules independently and checks every traced tic:
  running/waiting decision, action kind and length, first-tic and repeated commands incl. the fire rule, free turn, anchor,
  level clock counting only running tics, frozen world in waiting tics, death and rebirth, level start, loading. All runs: 0
  violations. Reached: every start row of §3.1, steps of 8 tics, weapon actions ending at tic 8 and later, fire kept and
  dropped after tic 8, repeated command in tics 2-8 and 9+, delivered commands ignored during actions, pause holding an action,
  death ending an action, every-tic running while dead, level start ending the action, anchor reset at level start and after
  loading, the first tic after loading waiting, `-dup 2`, and `-solo-net` (a network game: no waiting tic at all).
- **Playback = recording**: the trace of each recording equals the trace of its `-playdemo`, except where chapter 12 says it
  must differ: cheats aren't recorded (`rules`), and the menu stops the level while recording but not in playback
  (`nocheat`, the 10 menu tics are extra waiting tics in the playback, everything else is identical).
- **Pictures** were written with `FORTDOOM_FRAMEDIR` in headless runs and looked at: title page and the melt into the first
  recording, a level, the automap and the main menu opened while the world waits, the pause graphic, the intermission
  showing the time of running tics only (196 running tics = 0:05), screenshots (F12 / Print Screen -> `fortdoomNNN.bmp`).
- **Review against the spec's checklists** ("easy to get wrong" lists of 04-08, draw lists 05 §0.3 / 06 §0.4,
  decisions 2-9 and 23-27): two random draws sat inside `.or.`/`.and.` conditions, where Fortran may skip evaluating them;
  they were moved into their own statements (06 §4.3, 07 damage pain chance). No expression holds two draws.
- The window path was run with `SDL_VIDEODRIVER=dummy` at 35 tics per second (200 tics in about 5.7 s); quitting through
  the menu prints ENDOOM. Other areas have their own tests (`make test`).

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| VARIANT §3.1 | "fire pressed" / "change weapon pressed" | the bit is set in the delivered command (held counts, so holding fire acts again and again, as §3.4 says) |
| VARIANT §4 | fire in the repeated command | only if the first command had fire; then tics 2-8 always, later only while no earlier tic ended outside ready / raise |
| VARIANT §3.4 | "ready state" | a weapon state whose action is `weapon ready` (07 §2.3), checked at the end of the tic |
| VARIANT §2/§5 | "player 0 isn't alive" | player state not "alive" (dead or waiting to be reborn) |
| VARIANT §4 | chat letters of delivered commands during an action | kept (chat works as usual, §6); forward, sideways, turn and buttons come from the repeated command |
| VARIANT §2 vs 01 §4.2 | the eye height is the mark raw 1/0 until the first tic of a level runs; in the variant that tic may be far away, so the view would be at foot level | game state untouched; the picture alone is drawn with the eye at body z + 41 until the first running tic. The weapon stays lowered until the first action raises it (nothing moves before) |
| VARIANT §2 | where the decision is taken | after 01 §3.1 step 6, only if the level would run (pause/menu stop it first) |
| 12 §5.2 / 12 §5 | empty weapon picture: "−1" (overview) or "state 0 means none" (player table) | written as 0 (the original), both read as none |
| 12 §2 | recording while the menu is open | kept as specified: the recording freezes, the playback doesn't |
| 01 §2.3 vs task | F12 changes the viewed player, the task wanted F12 screenshots | Print Screen always saves; F12 saves only when no other player is in the game (then changing the view would do nothing) |
| 01 §8.1 | "user's settings folder" | `$HOME/.config/fortdoom/default.cfg` (or `-config`); extra controls in the same file unless `-extraconfig` |
| 01 §1.2 | `-dup <n>` | read as a whole number (not only the first digit) |
| 01 §7.1 | ENDOOM with a window | printed as plain text on the terminal after the window closes (colors dropped) |
| 01 §3.5 | ring of 64 reports | the system queue holds 512; nothing in the game depends on overflow |
| 03 §1.2 | `~file` re-read at each level start | not implemented |
| 04 | starting values of a DEHACKED Misc patch | not supported (Freedoom has none); 100 health / 50 bullets fixed |
| 05 §3.2 | missile-infighting patch | not supported (vanilla behaviour) |
| 05/08 decisions 4, 22, 27, 29, 32 | overflow emulations | implemented as the decisions say (see ARCH chapters 04/05 and 08) |
| 11 | Freedoom music lumps are MIDI | both MIDI and MUS are played through the built-in synth |

## How the game plays

Nothing moves until you act. Look around and aim freely with the mouse or the arrow keys: up to 45° either side of where
your last action ended costs nothing. Walking (arrows / mouse), strafing (`,` `.` or Alt), use (space) and turning further
than 45° are steps: the world runs 8 tics (about a quarter second) and freezes again. Fire (Ctrl / left mouse) and changing
weapons (1-8, or next/previous weapon controls) are weapon actions: the world runs until the shot and its reload, or the
change, is complete (at least 8 tics). Holding a key repeats the action, so holding forward walks continuously and the world
keeps running; `z` (wait) lets the world run 8 tics while you stand still. When you die the death plays out in real time and
use restarts the level. Menus (Esc), automap (Tab), chat, cheats, saving and loading all work while the world waits, and the
level clock (shown in the intermission) counts only the time the world ran. Recordings (`-record name`) contain every tic,
waiting or running, and play back identically in this program.

## Known remaining problems

- The IWAD recordings could only be checked by plausibility (no reference); none reaches an exit.
- With the variant on, the IWAD recordings in the title loop that are single-player (DEMO1 and DEMO3 of freedoom2, DEMO1 of
  freedoom1) do not play as recorded, as VARIANT §7 says they can't; the cooperative ones are network games and play normally.
- The window and audio were exercised only with SDL's dummy drivers in this environment.
