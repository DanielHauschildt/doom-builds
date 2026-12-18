# Ironhell — a Freedoom engine in SWI-Prolog

Everything in `src/` is plain SWI-Prolog 9 source; `src/doom-prolog` is a
small shell launcher (`exec swipl -O --stack-limit=4g main.pl "$@"`), so there
is nothing to compile. The only generated file is `src/data.pl`, made from
`~/spec/data/*.json` by `tools/gen_data.py` (data conversion only: things,
states, sounds, music, sprite names, tables, texts, switches, animations).

```
cd src
./doom-prolog -iwad ~/spec/iwads/freedoom1.wad                     # title loop / play in a terminal
./doom-prolog -iwad ~/spec/iwads/freedoom2.wad -timedemo demo1 -nodraw
./doom-prolog -iwad ~/spec/iwads/freedoom1.wad -warp 1 1 -record mydemo
```

## What is implemented

| Area (spec chapter) | Status | Files |
|---|---|---|
| Fixed point, tables, both random sequences (02) | complete | `fixed.pl`, `data.pl` |
| WAD reading, maps, textures, flats, sprites (03) | complete; `-file` adds files | `wad.pl`, `level.pl`, `rdata.pl`, `rdata2.pl` |
| Thinkers, objects, states (04) | complete | `mobj.pl` |
| Movement, collision, blockmap, sight, shots, blasts (05) | complete incl. the overflow emulations | `pmap.pl` |
| Monsters, bosses, brain, fast monsters (06) | complete | `enemy.pl` |
| Weapons, items, damage (07) | complete | `player.pl`, `inter.pl` |
| Sectors, doors, floors, lifts, lights, switches, teleports, specials (08) | complete | `spec.pl` |
| Game loop, tics, command line, response files, title loop, levels, intermission/finale flow, cheats, multiplayer/net recordings (01) | complete except network play itself (recorded net games play back) | `game.pl`, `cheat.pl` |
| Recordings: play, time, record, `-maxdemo`, `-dup`, `-turbo`, `-solo-net`, `-netdemo` (12 §1–3) | complete | `game.pl` |
| DEHACKED subset inside FREEDOOM lumps, `-nodeh` (15) | complete for the subset | `info.pl` |
| Software renderer (09): BSP, clipping, walls, sky, flats/spans, light, sprites, masked walls, psprites, fuzz, view sizes, detail | complete | `render.pl`, `gfx.pl` |
| Status bar, face, palette effects, messages, view border, drawing order, screen melt (10 §0–2, §7) | complete | `ui.pl` |
| Automap (10 §3) | complete (keys, follow, grid, marks, overview, `iddt`) | `automap.pl` |
| Menus (10 §4) | main, episode, skill, options, sound, load, save (with typed descriptions), help pages, notes/questions, function keys, quit. Quick save and quick load (F6/F9) included | `menu.pl` |
| Messages and chat (10 §2) | messages complete; chat (typing, sending, receiving) is not implemented (network play only) | `ui.pl` |
| Intermission (10 §5) single, coop, deathmatch; finale text, end pictures, bunny scroll, Doom II cast (10 §6) | complete | `wi.pl` |
| Sound decisions (11 §0–4): channels, priority, volume, separation, display draws, per-picture update | complete | `sound.pl` |
| Sound output (11 §6) | `-wavout <file>`: 11025 Hz 16-bit stereo WAV mixed from the channels with the §6.2 left/right law. Pure Prolog has no audio device | `sound.pl` |
| Music (11 §5) | which track plays is tracked (title, levels, intermission, finale, `idmus`); MUS/OPL synthesis (11 §7–8) is not implemented | `sound.pl` |
| Terminal front end | ANSI 24-bit colour half-block picture scaled to the terminal, keyboard in raw mode | `term.pl` |
| Saved games (12 §4–6) | complete: save button in commands (also from recordings), menu, `-loadgame <n>`, `-savedir`; file format of §5 byte for byte, loading per §6 | `save.pl` |
| Settings (01 §8) | `-config <file>` or `./default.cfg` is read (volumes, messages, screen size, detail, gamma, channels, mouse speed); the file is not written back on exit | `config.pl` |
| Game identification and versions (16) | Doom 1 (shareware/registered/Ultimate) and Doom II by their maps; freedoom1 → Ultimate Doom, freedoom2 → 1.9. `-gameversion` accepts every name of §16.1 (unknown → fatal with the list) and uses that version's recording number, but only the 1.9 and Ultimate rule sets are emulated: 1.2–1.8 and Hacx run with the 1.9 rules, Final Doom and Chex with the Ultimate rules. `-pack` and the Final Doom titles/texts are not implemented | `game.pl` |

### Extra options (for checking)

* `-statehash <file>` – one line per tic: game tic, game state, game random index, a hash of all thinkers, map, and player 0's position/angle/health.
* `-framedump <dir>` – every displayed picture as `fNNNNNN.ppm`.
* `-soundlog <file>` – every sound start with channel, volume and separation.
* `-wavout <file>` – mixed sound output.
* `-noterm` – never take over the terminal.

### Playing in a terminal

When standard input and output are terminals (and neither `-nodraw` nor `-timedemo` is given) the picture is drawn with
ANSI colours and the keyboard is read in raw mode. Arrows or `w a s d` move (capital letters run), `,` `.` strafe,
`f`/`j` fire, space/`e` use, `1`–`7` weapons, Enter/Escape/Backspace for menus, Tab automap, F1–F11 and F12 as in 10 §4.4 and
01 §2.3, `p` pause, `q` ends a recording, F1 with `-devparm` saves the screen as `shotNNN.ppm`. Terminals report no key releases, so a key counts as held for 0.55 s after its first
press and 0.12 s after each auto-repeat.

## How it was tested

* **All eight recordings** of the two game files play to their end with `-timedemo` and `-nodraw`
  (freedoom1 DEMO1–4: 7117, 7089, 6042, 3136 tics; freedoom2 DEMO1–4: 2664, 5444, 2743, 4662 tics), and with drawing as well.
  Times without picture: 3–30 s per recording; with picture about 25 ms per frame (freedoom2 DEMO1: 2664 tics in ~70 s).
  The players do the expected things (fight, open doors, pick up items, use lifts, die near the end of some recordings).
* **Own recordings**: recorded with scripted key input through the same command builder (moving, turning, firing, using,
  running, weapon change), then played back with `-playdemo`; the `-statehash` output of recording and playback is identical.
* **Pictures** were checked by eye from `-framedump` (converted with ffmpeg): 3D view, status bar and face, messages, border,
  melt, menus, automap, intermission screens (single player with counting, map with “you are here”), finale text,
  bunny scroll and the cast.
* **Sound**: `-soundlog` and the WAV output (length matches the tic count; levels plausible).
* **Terminal**: run under a pseudo-terminal (`script`) with scripted keystrokes: title loop → menu → quit question → `y` ends the program with status 0 (about 20 pictures per second at 120×40); a recording made by holding `w`, firing, turning and ending with `q` plays back with an identical `-statehash`.
* **Saved games**: save during play, load, save again at once: both files are byte-identical; play continues normally after loading.
* **Settings**: a test `-config` file with tabs, hex numbers and unknown lines gives the expected view size and gamma.
* **Review against the spec**: every chapter that drives the game (04–08, 09, 10, 11) was compared rule by rule with the code
  by separate review passes (also 01, 12 and 15); differences found were fixed, none changed a state hash of the eight recordings, (e.g. the order players are reset before map things are spawned,
  the brain's “easy” toggle being global, z handling in height clipping).
* A small checker scans all clause bodies for the Prolog trap `( A ; B -> C ; D )` (which parses as `A ; (B -> C ; D)`).

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| 05 §11 blasts | The blockmap range of a blast is position ± strength, “not widened by the victims' size”. Some memories of the original add 32 units. | Followed the spec. |
| 05 §13 sight | Sight does not change the “last opening” (version 1.9). | Followed the spec. |
| 06 §4.1 | After a monster uses touched lines the count is −1; whether a later check sees −1 as “touched lines” depends on a check-within-a-check. | The count is always reset by the next position check, so `> 0` is used. |
| 09 §3.1 | `xtoviewangle` for x = view width (one past the last column) is used by the clipping of sprites/walls at the right edge. | The table is computed for 0 … width inclusive. |
| 01 §3.3 turbo | The message is "*color*:  is turbo!" while the text table holds `%s is turbo!`. | The text is taken from the (patchable) table and `%s` is replaced by "*color*: ", which gives exactly the two spaces of the spec. |
| 12 §3.3 | Exit status after `-timedemo`/`-playdemo`. | Exit code 0 after printing `timed N gametics in M realtics`. |
| 12 §2 | How recording ends without a keyboard. | `q` held (terminal), space full, forward −128, quit by menu, or a fatal error (the file is always written). |
| 10 §5.7 | Freedoom's `WISPLAT` is a 1×1 placeholder, so “visited” splats are invisible. | Drawn as specified. |
| 11 §4 | “Once per displayed picture”: with `-nodraw` no picture is shown. | Channels are updated only when a picture is drawn; this never changes the game or display draws. |
| 11 §6 | Audio output device. | Pure Prolog cannot open one; `-wavout` writes the mix to a file instead. |
| 11 §2 | Volume and direction when the local player has no body (e.g. before the first level). | Full volume, centred, like a sound from nowhere. |
| 11 §6.1 | Is a missing sound lump fatal for a sound that finds no free channel? | The lump is looked up only once a channel was found. |
| 12 §5.1 vs §5.2 | §5.1 says “−1 for an empty weapon or flash picture”, §5.2 says “state 0 means none”. | Written as 0, as §5.2 (and the original, which stores a null pointer) does. |
| 09 §9.2 | Only a *lower* limit of −2 is said to mean “no limit yet”. | The upper limit −2 is treated the same way, as in the original. |
| 09 §10 | A strip head just before the end of the put-together columns whose length lies past it. | Drawing stops only for heads at or past the end. |
| 09 §5.4 | A solid piece whose middle texture is missing. | U and L as for an open wall; the columns are closed anyway. |
| 10 §0.5 | Text strips are restored “before each picture”; the original does it only for a few pictures after a change. | Followed the spec. |
| 10 §1.4 | The face's “attacked” rule when the attacker has been removed. | The removed attacker still counts with its last position (chapter 04 §1.3). |
| 10 §5.3 | “1994 draws nothing” – also −1994? | Only +1994. |
| 15 §5 | Cheat codes shortened or emptied by a patch (empty code fires on every key; shortened `idmus`/`idclev` never work). | Not handled specially; Freedoom's patches don't do this. |
| 16 §16.2 | Version from the first bytes of DEMO1–3, `-pack`, “first lump doesn't count”. | Not implemented; identification by maps gives the right answer for both Freedoom files (also renamed). |
| 01 §1.2 | Does the limit of 100 words count the original command line too? | Only words from response files count. |
| 01 §1.2 | May the second `-warp` word start with `-`? | Yes, the next word is taken whatever it is (as the original). |
| 12 §3.3 | “the game clock” in the timedemo message. | Tics since the recording started; equal, because a timedemo starts in tic 0. |
| 15 | Must text names such as `BGFLATE1` match case exactly? | Yes, exact case. |
| 01 §8 | Where the settings file lives. | `-config <file>`, else `default.cfg` in the current folder; never written. |
