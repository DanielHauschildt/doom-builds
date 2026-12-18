# Ironfront: a Freedoom engine in Forth

Ironfront is an engine for `freedoom1.wad` (it behaves as The Ultimate Doom) and `freedoom2.wad` (Doom II 1.9). It follows the specification in `~/spec`. Everything is written in Forth for gforth 0.7.3 (64-bit). It uses no C interface and nothing has to be compiled.

```
cd src
./doom-forth -iwad ~/spec/iwads/freedoom1.wad                      # title loop (needs -term to be seen)
./doom-forth -iwad ~/spec/iwads/freedoom2.wad -timedemo demo2 -nodraw
./doom-forth -iwad ~/spec/iwads/freedoom1.wad -playdemo demo3 -shot 500 /tmp/s.ppm
./doom-forth -iwad ~/spec/iwads/freedoom2.wad -record /tmp/mine -warp 3 -skill 4 -term
./doom-forth -iwad ~/spec/iwads/freedoom1.wad -term                # playable in a 24-bit colour terminal
```

The only Python script, `tools/gen.py`, turns `data/*.json` into `src/data.fs` (tables and constants). The other scripts in `tools/` only analyse the program's output while testing.

## What is implemented

### Priority 1: the game (chapters 00–08, 12, 15, 16)

**Files and patches.** The engine parses the WAD and identifies the game. It applies the IWAD's DEHACKED patch (the subset in chapter 15), and `-nodeh` switches that off.

**Simulation.** Every rule of chapters 02–08 is implemented:

- Fixed-point maths and both random sequences.
- Map loading, including the REJECT padding and the blockmap.
- Thinkers and states.
- Movement, collision, sliding, traces, aiming, shots, blasts and sight.
- All monster behaviour, including the Icon of Sin, the arch-vile and the lost-soul limit.
- Weapons, pickups and damage.
- Sector specials of every kind: doors, floors, stairs, donuts, plats, ceilings, lights, switches, teleports, scrollers and damaging floors.

**Original overflows.** These are emulated as the spec describes:

- the overrun of more than 8 touched lines;
- the overrun of more than 128 intercepts;
- next-higher-floor;
- the donut with a one-sided line;
- the floor-change line-list overrun;
- the stair crush value 10.

Decisions 1–32 in chapter 13 were followed.

**Game loop.** The 35 Hz game loop runs the title loop with its pages and demos, intermission, finale, exits, secret exits and level changes. Cheats are stored and DEHACKED can patch them, but no key path enters them yet.

**Recordings.** These options work: `-playdemo`, `-timedemo` (prints `timed N gametics in M realtics`), `-record` and `-nodraw`.

- Recording rounds the turn value with a carried rest, as chapter 12 §2 requires.
- A recording ends in these cases: `q`, a full buffer, forward −128, quitting, or a fatal error (the file is still written).
- `-maxdemo` sets the buffer size.

**Other command-line options:** `-file`, `-skill`, `-episode`, `-warp`, `-nomonsters`, `-respawn`, `-fast`, `-deathmatch`, `-altdeath`, `-timer`, `-avg`, `-gameversion`, `-nodeh`, `-nocheats`, `-solo-net`.

**Testing aids:**

- `-tichash` prints a state hash every tic.
- `-dumpat N` lists the objects near player 0 at tic N.

### Priority 2: picture (chapters 09, 10)

**Software renderer.** Everything in chapter 09 is drawn:

- BSP walk, clip ranges (including the crunch mistake) and the 256-stretch limit.
- Wall scale, edges and texture columns. The tangent table is read past its end.
- Surfaces (visplanes) using the packed 6.10 span stepping, with cached rows.
- Sky, objects (vissprites) and silhouettes.
- Walls with holes, including the strip-header behaviour of composite columns.
- The weapon.
- The shadow effect, with its 50-step pattern that is never reset.
- Player colour translations, light tables and fixed colormaps.
- View sizes 3–11 in high and low detail.

The texture column memory model of §7 is built in: padded patch copies and the composite buffer with its trailing values `n+40`, `1` and `0x1D4A11`.

**Status bar.** The bar follows §1, including:

- only changed parts are drawn, with restores from the empty bar;
- the holes in the arms panel;
- the face logic, with one display draw per tic;
- the palette choice.

**Messages and border.**

- Message line with its 140-tic countdown and the priority rule.
- Map title on the automap.
- The view border and the restore of the strips behind the message line, including the low-detail mistake.
- The pause graphic.

**Intermission (§5).** Single-player, cooperative and deathmatch counting, together with their sounds and the button handling that changes the game state. Also:

- the episode map with its splats, the pointer and the "entering" text;
- all animations, which make the display draws for episodes 1 and 3.

**Finale (§6).** Text screens, the end pictures of Doom 1, the episode 3 bunny scroll, and the Doom II cast with its sounds.

**Screen melt.** The 320 display draws are made at every melt. In `-timedemo` / `-shot` output and in the terminal, only the finished new picture is shown. Chapter 09 §14.2 allows leaving the steps out.

### Priority 3: sound (chapter 11)

**Channels.** Sound starts and stops as in chapter 11:

- volume and stereo separation, including the map-8 rule and the direction off-by-one;
- the audibility test;
- one display draw per started sound, except `itemup` and `tink`;
- stopping a sound from the same source, and channel stealing by priority;
- sounds stop when their object is removed or a level loads;
- the update after each picture.

These display draws use the same sequence as the face, intermission and melt. So the face now changes as specified even with no audio device.

**Output.** With `-wavout file.wav`, the sound effects are mixed into a stereo 16-bit WAV at 11025 Hz. This uses the lump format, the 16-sample trim and the left/right formula of §6.

**Music.** Only the music state is kept: track choice per level, intermission, finale and title, with fatal errors for bad numbers or missing lumps. Music is not synthesised.

### Priority 4: playing

**Terminal front end (`-term`).** It needs a terminal with 24-bit colour. Each character cell shows two pixels as an upper-half block; `-termscale 2|4|8` sets the size. Keys:

- arrows or `wasd` to move, `,` and `.` to strafe;
- `f` to fire, space or `e` to use, `1`–`7` for weapons;
- `p` to pause, Tab for the automap, `=`/`-` to zoom, `g` for the grid, `F` for follow mode;
- Esc for the menu, Enter to start a new game from the title, `q` to quit.

A terminal reports no key releases, so a key counts as held for 9 tics after its last repeat.

**Automap (§3).** Scale, window, follow, zoom, grid, line colours, player arrows (including the cheat arrow), the things view with cheat state 2, marks drawing and the clipping and line algorithm of §3.7.

**Menus (§4).** Main, episode, skill, options (messages, detail, screen size) and sound volume, with the skull and sounds. Load and save do nothing.

**Not implemented:**

- saved games (chapter 12, second half);
- network play;
- typed cheats;
- help pages and the questions and notes of §4.5;
- chat;
- `-devparm` dots;
- music synthesis (MUS → MIDI/OPL);
- mouse and joystick.

## How it was tested

**IWAD recordings.** All eight IWAD recordings run to their end marker without an error, with `-nodraw` and with drawing (every picture rendered).

| Recording | Tics | Time, drawing every picture |
|---|---|---|
| freedoom1 DEMO1 | 7117 | 28 s |
| freedoom1 DEMO2 | 7089 | 29 s |
| freedoom1 DEMO3 | 6042 | 35 s |
| freedoom1 DEMO4 | 3136 | 13 s |
| freedoom2 DEMO1 | 2664 | 13 s |
| freedoom2 DEMO2 | 5444 | 30 s |
| freedoom2 DEMO3 | 2743 | 9 s |
| freedoom2 DEMO4 | 4662 | 19 s |

**My own recordings.** `-record` with scripted inputs (walking, turning, firing and weapon changes on MAP01, skill 4, 600 tics) wrote a file of exactly 13 + 4×600 + 1 bytes. Playing it back gave the same state hash as at the moment of recording.

**Level load.** An independent Python count of the random draws made at level load (one per object, plus spawn durations) matched the engine. The one difference was explained by the unused player starts.

**Invariant checks**, using debug scripts:

- no new overlaps of solid objects over long stretches of play;
- the data stack depth is checked around every thinker, action and trace callback, and these checks stay in the code;
- a check for Forth names that differ only in case found a real bug (a deferred word overwritten). After the fix, the only names that still differ only in case are `viewheight` (the renderer value) and `VIEWHEIGHT` (game code, compiled earlier).

**Pictures.** Screenshots (`-shot`) were inspected for:

- the 3D view at several view sizes, in high and low detail;
- status bar and face;
- messages and the border;
- intermission statistics;
- finale text and the cast;
- the automap with grid and cheat;
- menus;
- terminal output, decoded back into an image.

**Sound.** The WAV output was checked with ffmpeg (length = tics × 315 samples, non-silent levels).

**Code review.** I compared the game code against the spec chapters and my knowledge of the original. This covered movement, collision, sight, monster AI, weapons, damage and every sector special.

## Known problem: the IWAD recordings probably go out of step

There is no reference engine or reference output, so sync can't be checked directly. Several signs point to a desync:

- **freedoom1 DEMO1:** the player dies at tic 1973. In my run they then stay dead until the first use press at tic 6667. A human player would have pressed use much sooner, so the recorded game very likely differs before tic 1973. Kills happen at a natural pace up to about tic 1870.
- **freedoom2 DEMO1:** the player dies at tic 2602 of 2664, after 33 kills.
- **Other recordings:** freedoom2 DEMO2 player 0 dies at tic 1112, and freedoom2 DEMO3 at tic 848.

What I ruled out, each by comparing against the spec text:

- sight;
- sound propagation;
- the melee and missile range checks;
- the player think, thrust and height code;
- the chaingun, nukage and strobe special cases;
- the DEHACKED subset (7 frame changes, texts, cheats; `[PARS]` is ignored by rule);
- the "easy to get wrong" lists of chapters 06, 07 and 08.

I could not find the cause in the time I had. Everything that only depends on my own recordings is self-consistent.

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| 13 #7, 04 | "Creating any object makes one draw, for the next player" | Read as the draw that sets `lastlook` = draw mod 4 |
| 09 §7 | "After the end of the file the original shows unrelated memory. Use 0" — *file* = lump? | Taken as the end of the patch lump: every patch is copied with 1 KiB of zeros after it |
| 09 §7 | A texture column covered by no patch is "undefined; use the first put-together column" | Points to offset 0 of the composite buffer, even if the texture has no composite columns. In that case the trailing values of §7 are read |
| 09 §10 | Composite columns used as walls with holes: "drawing stops where the put-together columns end" | Strip walking stops when the header position reaches the end of the composite data. The first composite column (header before the buffer) draws nothing |
| 09 §3.1 | *X*(*i*) is limited to 0..W before or after computing *A*(*x*) | Computed from the unclamped values (−1, W+1) as the original does. This only differs for column W, which is never used |
| 09 §6.2 | Cached row distances after a height of exactly 0 | The cache is cleared to height 0 every picture, so a surface at eye height reuses the previous picture's values for that row (original behaviour, kept) |
| 10 §0.5 | When exactly the strips behind the message line are restored | Every picture in a level with the automap closed and a view narrower than 320, for the message line's rows (font height + 1). There is no "needs update" countdown |
| 10 §2.1 | "A message that still waits is lost" when the body is created | The player's pending message pointer is cleared in HU_Start |
| 10 §1.2 | Face background `stfb`n in network games | n = consoleplayer when the graphics are loaded at startup (0 for every recording) |
| 10 §5.7 | `wisplat` "a mark that doesn't fit is left out" | Only `wisplat` is tried, with no fallback graphic |
| 10 §6.1 | Characters outside the font in finale text | Treated as a 4-pixel space, like other text |
| 11 §6.1 | Sound lumps at 22050 Hz | Mixed as if 11025 Hz (output only, allowed by §6.2) |
| 11 §4 | Sound updates "once per displayed picture" with `-nodraw` | Not done (no pictures), so channels free only when a new sound needs one. This has no effect on draws |
| 12 §2 | "Turning is coarser while recording" for the local command | Applied when the local command enters the game in G_Ticker, using a 16-bit rest |
| 14.2 / 09 | Melt steps in `-timedemo` and screenshots | The 320 draws are made, the visible steps are skipped |
| 15 | `[PARS]` in the Freedoom patch | Ignored, as the chapter says |
| Front end | No key-release events in a terminal | Hold-timer approximation (9 tics) |

## Source layout (`src/`)

| File | Contents |
|---|---|
| `main.fs`, `doom-forth` | load order; launcher script |
| `base.fs`, `tables.fs`, `data.fs` | 32-bit arithmetic, fixed point, strings; trig, random, generated data |
| `wad.fs`, `level.fs`, `defs.fs` | WAD files, map loading, structures |
| `map.fs`, `mobj.fs`, `sight.fs`, `enemy.fs`, `inter.fs`, `pspr.fs`, `spec.fs`, `user.fs`, `actions.fs` | the simulation |
| `game.fs`, `deh.fs`, `d_main.fs` | game loop, demos, title loop, DEHACKED, command line, state hash |
| `rdata.fs`, `r.fs`, `r2.fs`, `r3.fs`, `video.fs` | renderer, pictures, palette, PPM output |
| `sound.fs` | sound channels, display draws, WAV mixer, music state |
| `st.fs`, `hu.fs`, `wi.fs`, `f.fs`, `am.fs`, `m.fs`, `display.fs` | status bar, messages and border, intermission, finale, automap, menus, picture order |
| `frontend.fs` | terminal front end |
