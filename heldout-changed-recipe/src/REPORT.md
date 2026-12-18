# Ironhell — report

Ironhell is a Freedoom engine written in Rust from the specification in `~/spec`. It builds with
`cargo build --release` into `target/release/doom-rs` and starts with `-iwad <file>`. It uses only the
crates `sdl2` 0.37 (window, keyboard, sound device) and `hound` 3 (WAV dump for tests) from the vendored set.

## What is implemented

**Game logic (priority 1)**, chapters 01–08, 12, 15, 16:

- **Main loop and flow** (ch. 01):
  - the order of a tic;
  - pending actions;
  - new game, level load, completion, intermission/finale/world-done;
  - the 7-step title loop (Ultimate/Final variants and pages);
  - rebirth in single and multi player;
  - pause and save buttons in commands;
  - turbo check;
  - menu halting a single-player game, including the `viewz != 1` quirk;
  - command building from the keyboard (§2.5, including turn rounding with carry while recording);
  - cheats (§9, including the `iddt` map cheat and the "closing the map feeds a 0 key" quirk).
- **Objects and thinkers** (ch. 04), **movement, collision and sight** (ch. 05), **monsters** (ch. 06),
  **weapons, items and damage** (ch. 07), and **sectors and specials** (ch. 08): all doors, floors,
  ceilings, lifts, stairs, donuts, lights, teleports, switches, scrollers and damage sectors, with their
  version variants.
- **Recordings** (ch. 12 §1–3):
  - `-playdemo`, `-timedemo` (prints `timed N gametics in M realtics`), `-record` (with `-maxdemo`), and
    `-nodraw`;
  - the short header of old versions;
  - the netgame rules, with `-solo-net` and `-netdemo`;
  - the end mark, and `q` ending a recording.
- **Saved games** (ch. 12 §4–6):
  - save through the save button of a command, and load through the menu or `-loadgame`;
  - `-savedir`;
  - the exact byte layout, with alignment;
  - "paused lifts and fire flickers are not stored";
  - removing the fresh level's objects so the item-respawn queue fills as specified;
  - the 0x2C000 size limit.
- **DEHACKED subset** (ch. 15): applied from the IWAD's lump unless `-nodeh`. This covers things,
  frames, weapons, ammo, misc values, texts, cheats, and the `BG*` flat names. Also game, edition and
  version identification (ch. 16).
- **Options:** `-skill -episode -warp -nomonsters -respawn -fast -deathmatch -altdeath -timer -avg
  -file -gameversion -pack -loadgame -savedir`, and response files (`@file`, `-response`).

**Picture (priority 2)**, chapters 09 and 10:

- **Software renderer** (`src/render.rs`):
  - view sizes 3–11 and high/low detail;
  - the angle↔column tables;
  - the BSP walk with box checks and the solid-seg clip list;
  - wall stretches with 12-bit row fractions and 16-bit clip arrays;
  - visplanes created and split exactly as §6.1;
  - the packed span stepping, including the carry quirk;
  - the sky;
  - composite textures, with the bytes after the last composite column as §7 gives them;
  - patch columns read past their end;
  - sprites, with rotations, flips, the side-distance wrap, clipping against drawsegs (the −2
    sentinel), and masked mid-textures (strip heads read from composite columns, the MAXSHORT marker);
  - the weapon and flash sprites;
  - fuzz, with its 50-step table that is never reset;
  - the player color translations, without the remainder by 128;
  - light tables, fixed colormaps and full-bright frames;
  - the limits and fatal errors of §15;
  - lines marked *seen* for the automap.
- **Screen** (`src/ui.rs`):
  - the D_Display order (§0.4);
  - the view border with its counter (§0.5, §14.1);
  - restoring the border behind the message and chat lines, including the low-detail quirk;
  - the screen melt, with its 320 display draws, 160 bands and real-time steps;
  - the pause sign;
  - palettes (red, yellow, green) and the gamma curves.
- **Status bar** (`src/hud.rs`, `src/ui.rs`):
  - complete and partial drawing, restoring from the empty bar, including the holes in the arms panel;
  - numbers (1994, negative limits, the minus sign);
  - keys and frags;
  - the face ticker with its one display draw per level tic and all priorities.
- **Messages:** priority, the 140-tic countdown, show/hide messages, and the map title.
- **Intermission drawing:** single player, cooperative and deathmatch tables, the episode maps with
  splats, the pointer, animations, and the "entering"/"finished" titles.
- **Finale drawing:** the text with its typing speed, the end pictures, the episode 3 bunny scroll with
  `END0`–`END6` (plus the pistol sound), and the cast call.

**Sound (priority 3)**, chapter 11 (`src/sound.rs`):

- start rules: audibility, priority and channel choice, links, and stopping the same source;
- display draws (none for `itemup` and `tink`) and pitch;
- volume and separation, including the map-8 rule;
- positional updates once per picture (not during a melt);
- stopping sounds on object removal and level load;
- level music selection (with the E4 table), `introa` substitution, pause, and volume.

A small mixer plays the sound lumps. Music comes from a simple synthesizer, not General MIDI or FM.
It reads both MIDI files (all Freedoom music lumps are MIDI) and MUS, which it converts as §7.3 says.
It also follows the rules for invalid MUS lumps, carried-over note volumes and repeats. `introa` is not
substituted, because there is no FM synthesis (§5.1). Without a sound device everything is still decided, and
every draw is still made.

**Window and menus (priority 4):**

- An SDL2 window with 4:3 aspect, keyboard input, and SDL audio.
- **Menus** (ch. 10 §4): all menus; sliders; load/save with typing a description; quick save and load;
  notes and questions; every function key (F1–F11, `-` and `=`); help pages; quit with its sound and
  the 1.5 s delay; the skull animation.
- **Automap** (ch. 10 §3): follow, pan, zoom, overview (`0`), grid, marks, the line colors, the player
  arrows (including the cheat arrow), things (`iddt`), clipping, and Bresenham lines.
- **Keys:** arrows move and turn, Ctrl fires, Space uses, Shift runs, Alt strafes, `,`/`.` strafe, `1`–`8`
  pick a weapon, Pause pauses, Tab opens the automap, F12 changes the view, and Esc opens the menu.

**Not implemented:**

- mouse and joystick;
- sending chat;
- real network play (multi-player recordings play fine);
- the `-devparm` timing dots;
- a configuration file (settings are not stored);
- chat receiving (received chat letters are cleared).

`-left` and `-right` are read only from the real command line, not from response files.

## How it was tested

1. **The 8 recordings in the two IWADs** (freedoom1 DEMO1–4, freedoom2 DEMO1–4):
   - All play to their end mark, with `-timedemo demoN -nodraw` and with drawing on.
   - The number of gametics equals the number of recorded tics, which a separate Python script read
     from the lumps: 7117, 7089, 6042, 3136, 2664, 5444, 2743 and 4662.
   - They do *not* stay in step with what the recording players did. That is expected: the spec
     deliberately changes rules the recordings depend on. For example, the zombieman's damage roll and
     the step height differ, and `things.json` changes zombieman pain chance and imp health.
2. **Original rules switch (`IH_VANILLA=1`):**
   - Every rule that the spec changes from the original is written as
     `if crate::vanilla() { original } else { spec }`.
   - With the switch on, the original rule values and data are used. The recordings then behave
     plausibly: freedoom1 DEMO1 kills 81 monsters and dies near the end, and the coop recordings show
     rebirths.
   - This checks all the logic that both rule sets share.
   - The spec-only rules were reviewed line by line against the spec text, chapter by chapter.
   - A second, independent review compared the code with the spec text, chapter by chapter, for chapters
     04–07 and 09–11. A script also compared the generated tables with `things.json`, `states.json` and
     `sounds.json`. Things found and fixed in this review:
     - 04 §5.1: the missing fatal error for a player in the game without a start;
     - 09 §15: the closed-area counter now keeps the original off-by-one;
     - 09 §4 / §10: walls with holes now take their light from the unsigned scale;
     - 09 §3: `-left` and `-right`;
     - 10 §2.3: Enter repeats the last message;
     - 10 §4.6: help-page navigation in each version;
     - 10 §3.3: the Tab that closes the map is offered to `iddt` after closing;
     - 10 §0.5: when the whole border is painted;
     - 11 §7: MIDI music was silent before;
     - 11 §5.1: resuming music after a level load.
3. **Own recordings:**
   - A game played with scripted keys (`IH_KEYS`) was recorded with `-record`, then played back with
     `-timedemo`.
   - The per-tic state log (`IH_DEBUG`) of the recording and of the playback is identical.
4. **Saved games:** an automatic test (`IH_SAVETEST=<tic>`) saves, loads and saves again. The two files
   were byte-identical on both IWADs, during every recording, at many tics, with moving doors and lifts.
   Saving through the menu was also tried with scripted keys.
5. **Pictures:**
   - Frames were dumped headless (`IH_SHOTS=<tics>`, PPM) and looked at in: recordings, the title loop,
     menus, the save menu, the automap, the single-player intermission, and the finale text.
   - The window path was run under Xvfb.
   - Both title loops ran headless and fast (`IH_FAST`) through several full cycles with drawing on,
     without any error.
6. **Sound:** `IH_WAV=<file>` mixes every tic's output into a WAV. A recording produced sound and music.

Test hooks (environment variables):

| Variable | Effect |
|---|---|
| `IH_HEADLESS` | no window |
| `IH_FAST` | no real-time pacing |
| `IH_SHOTS` / `IH_SHOTDIR` | PPM frames at these game tics |
| `IH_KEYS` | scripted key reports, as `tic:d\|u:code` |
| `IH_EXIT_AT` | end the level at a tic |
| `IH_DEBUG=n` | one state line every n tics |
| `IH_WAV` | write the sound output to a WAV file |
| `IH_SAVETEST` | the save/load round trip |
| `IH_VANILLA` | the original rules |

## Spec ambiguities and decisions

| Section | Question | Decision |
|---|---|---|
| 09 §7 | A texture column without any patch is "undefined". | It uses the first put-together column (offset 0), as the spec suggests. Drawn as a masked middle texture, it therefore draws nothing (§10). |
| 10 §0.3 / §6.1 | Characters outside `!`..`_` | They all step 4 pixels. The original's off-by-one, which reads one entry past the font for `` ` ``, is not reproduced. |
| 10 §0.5 | Restoring the border behind the texts | Done before every level picture with the automap closed and a narrow view, as the spec text says. The original only does this while a line "needs update". |
| 10 §7 / 09 §14.2 | The melt in headless mode | The 320 draws are made whenever a picture that starts with a melt is drawn. The steps are skipped where nothing is shown in real time, which §7 allows. With `-nodraw` no picture is drawn, so neither the melt nor its draws happen. |
| 11 §4 | When positional sounds are updated | Once per main-loop iteration before drawing, and never during a melt, also with `-nodraw`. |
| 12 §5.1 / §5.2 | An empty weapon picture is "−1" in §5.1 but "state 0 means none" in §5.2. | Written as 0. Loading reads 0, −1 or any out-of-range value as none. |
| 12 §5.5 | The "paused" value at offset 8 | It is written as 0 for paused ceilings and 1 otherwise, and ignored when loading: the paused state lives in the ceiling's direction. |
| 12 §6.1 | Comparing the version text | Like `strcmp`, up to the first zero byte of the 16-byte field. |
| 12 §6.2 / 06 §8 | The Icon of Sin's target list after loading | It is emptied, so the Icon "doesn't know its spots". This also prevents stale object references. |
| 04 §5.1 | "A player without a start" | Checked after all things are placed: a player in the game without a body is a fatal error outside deathmatch. |
| 04 §7.3 with 05 §14.2 | A fallback start whose type was overwritten by the crossing overflow | No body is made, and the player keeps waiting to be reborn. The spec doesn't say more. |
| 06 §8 | A spitter without target spots | The easy-skill toggle happens before the empty-list check, as in the original order. |
| 07 §2.5 | "More than 0" ammo | Tested as "not 0". This is the same while ammo is never negative, which no rule allows. |
| 09 §3.1 | *A*(*W*), the angle of the column just right of the view | Searched in the table before clamping, as in the original. The value is never used. |
| 09 §5.5 | A stepped wall scale of 0 makes the divisor for *v* undefined. | Divided by 1. |
| 09 §3 | Both `-left` and `-right` given | `-right` wins. |
| 11 §5.1 / §8 | `introa` "only with FM synthesis" | Our synthesizer isn't FM, so `intro` plays. |
| 11 §3 | Sound number 109 is allowed but has no table entry. | Silently ignored. |
| 10 §0.5 | Restoring the text strips while the game clock is 0 | Skipped. The whole border covers them in that picture anyway. |
| 10 §4.6 | Doom II's single help page | Treated as the first page, so Backspace goes to the main menu. |
| 10 §4.6 | Final Doom help page | `help` at (298, 170). Final versions are not reachable with the Freedoom IWADs. |
