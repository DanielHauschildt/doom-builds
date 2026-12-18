# Hotfoot: a Superhot engine for Freedoom, in Rust

Hotfoot (binary `doom-rs`) is a from-scratch engine built from the specification in `~/spec`, with the
Superhot variant (`VARIANT.md`) always active. It uses only the `sdl2` crate (0.37, from the vendored set).

```
cargo build --release
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad            # window, keyboard, sound
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -playdemo demo1
target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -timedemo demo1   # headless, prints timing
target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad -warp 1 -record mydemo
```

## What is implemented

**Game logic (priority 1)**: everything in chapters 01 to 08, 12 and 15 that a single computer needs.

- Program start, command line (01 §1.2), finding the game file, `-file`, response files, version detection
  (`-gameversion`), settings file `default.cfg` (01 §8; `-config`), the title loop and its pages and demos.
- Tics (01 §3), commands made from the keyboard with all the speed and turn rules (01 §2.5), pause and save
  buttons, turbo detection, F12 view change, cheats (01 §9) including patched cheat codes.
- Fixed-point math, tables, both random sequences (02), WAD/map loading with the REJECT and blockmap quirks (03).
- Objects, states, thinkers in creation order (04), movement, collision, sight, the overflow emulations of
  `spechit` and intercepts (05), all monster behavior including the bosses (06), weapons, items and damage
  (07), every sector and line special, movers, switches, animations, scrollers, teleports (08).
- Recordings: `-playdemo`, `-timedemo`, `-record` (with `-maxdemo`), the end mark, `q` to stop recording,
  the 1.9 header, turn rounding, network-format demos with several players. Saved games (`-loadgame`, menu,
  quick save/load) in the layout of chapter 12.
- DEHACKED subset of chapter 15, applied automatically from the `DEHACKED` lump of the Freedoom IWADs
  (`-nodeh` disables, `-nocheats` ignores cheat changes): frame changes, `[STRINGS]`, cheats, par times
  ignored as specified.

**Superhot variant**: see the next section.

**Picture (priority 2)**: chapter 09 completely (BSP walk, clip ranges with the original's off-by-one
bookkeeping, wall scale/texture mapping, visplanes with the 128 limit, flats with the packed 6.10 stepping,
sky, sprites with silhouette clipping, masked mid-textures including the composite-column quirks, weapon
sprites, shadow fuzz with the never-reset 50-step table, player color translation, light tables, view
sizes 3–11, low detail, border, melt with its 320 display draws). Chapter 10: status bar with incremental
drawing and its holes, face logic with its display draw every tic, palettes, messages and map title,
intermission (single, cooperative, deathmatch, map with animations and pointer), finale text, end pictures
including the bunny scroll, the Doom II cast, menus, notes and questions, function keys, help pages, automap
(with `iddt`, marks, grid, zoom, follow), and the order of drawing of §0.4 including border restoration.

**Sound (priority 3)**: chapter 11 §1–§4 and §6 — audibility, volume and direction (including the map-8
rule and the angle off-by-one), the display draw for every audible sound except `itemup`/`tink`, same-source
replacement, channel choice by priority, per-picture updates, stopping on removal and level start, sound
lump validation with the 16-sample trimming. Output is a software mixer feeding SDL2 audio. Display draws
are identical with or without an audio device and with `-nodraw`.

**Playing (priority 4)**: SDL2 window (scaled 4:3), keyboard (default keys of 01 §8.2) and mouse, sound output,
real-time loop of 01 §3.5 (at most 3 waiting commands, first tic group without a picture, no tics during
the melt), menus, automap, cheats, saving/loading, settings file written on exit.

### Not implemented

- Music playback (chapter 11 §5–§8): tracks are selected (and `idmus` works) but MUS/OPL synthesis is not
  played. This has no influence on the game or on display draws.
- Network play and chat (chapter 01 §10, 10 §2.4/§2.5). Network-format recordings play back.
- Joystick input, mouse navigation inside menus (10 §4.2; the mouse does steer and fire in a level, captured
  while a level is played), `-devparm` timing dots, pitch variation (`snd_pitchshift`; draws are made anyway).
- Rules that only apply to versions before 1.9 (chapter 16) are mostly not implemented; version
  selection itself and the 1.9/Ultimate/Final differences used by the IWADs are.

## The Superhot variant

`Game::p_ticker` (src/game.rs) decides once per level tic, before any player's turn, whether the world
moves: level clock (before the increment) divisible by 8, a player in the game not alive, a command with
forward/sideways movement, or a command with fire/use/change-weapon and without the special bit 128.
Players always think. In a moving tic all thinkers run, then `update_specials` (level timer, animations,
scrollers, switch timers) and `respawn_specials`. In a frozen tic the thinker list is walked in creation
order and only objects with a player (bodies and voodoo dolls) think. The level clock always goes up.
Paused games and the menu halt stop the whole level part as before. Status bar, sound and drawing are
unchanged (the face still makes its display draw every tic).

A hidden switch `-nosuperhot` turns the variant off; it is only used for testing.

## How it was tested

1. **Base game sync** (with `-nosuperhot`): all eight recordings in the two IWADs play to their end
   marks without error, with plausible progress (kills, doors, exits; the `-trace 350` output of freedoom1 `demo1` was
   read through). Each ends with the player dying at the end, which is how the
   Freedoom demos were recorded. There is no reference output, so this is the strongest check available.
2. **Variant rules**: `tools/vtest.py` makes its own recordings (and small PWADs derived from MAP01 of
   freedoom2), plays them with `-timedemo … -nodraw -dumptics`, and checks every rule of `VARIANT.md` from a
   per-tic dump (level clock, frozen flag, game random index, a hash of the world without players, player
   values, watched objects, sector sums, object count). 12 tests, all passing:

   | Test | Rule checked |
   |---|---|
   | idle | world moves exactly when (level clock before the tic) % 8 == 0; frozen tics change nothing in the world and make no game draws |
   | turn | turning alone doesn't move time; the player still turns every tic |
   | forward | forward and sideways movement move time |
   | buttons | fire, use, change weapon move time; a special command (save, bit 128) doesn't |
   | pause | the level clock stands still while paused; the pause command itself is no movement |
   | psprites | weapon states advance in frozen tics |
   | dead | a dead player makes every tic a moving tic; the red flash counter runs down in frozen tics (map with damaging floors everywhere) |
   | voodoo | a voodoo doll pushed by a barrel keeps sliding in frozen tics |
   | door | using in a frozen tic moves time, other frozen tics change nothing |
   | movers | doors that close after 30 s start after exactly as many moving tics as tics without the variant (1051st moving tic = level tic 8400); blinking lights change only in moving tics |
   | timer | the deathmatch time limit (`-timer 1`) only counts down in moving tics |
   | altdeath | in `-altdeath` a taken item comes back only in a moving tic, after at least 30 s of level clock |

3. **Recording round trip**: a game played in the window with scripted keys (`-keys`, SDL dummy driver)
   and `-record`, then played back with `-timedemo`: same final position, health, ammo, game random index
   and display random index.
4. **Saved games**: a game saved through the menu (F2, slot, description) in the window and loaded with
   `-loadgame 0` comes back with the same map, level clock, position, health and ammo.
5. **Pictures**: frames were dumped as PNG (`-shots`, `-shotevery`, `-shotdir`) from demos at all view
   sizes and both detail levels, intermission, finale text, menus, automap, and inspected.

Debugging aids (not part of the game): `-nodraw`, `-headless`, `-trace N`, `-dumptics FILE`, `-watch ids`,
`-shots`/`-shotevery`/`-shotdir`, `-exitat tics`, `-keys`, `-soundlog`, `-nosuperhot`, `-window`
(show a window for `-timedemo`).

## Ambiguities, contradictions and decisions

### Variant

- **VARIANT §1, "the command counts as it was delivered"**: checked on the command as it is stored for the
  player at the start of the level part of the tic, i.e. after demo reading (and after the turn rounding of a
  recording), before `player_think`.
- **VARIANT §1, "isn't alive (dead, or waiting to be reborn)"**: `playerstate != Live`. A player marked for
  rebirth is reborn at the start of the tic (01 §3.1) before the decision, so in practice it is the dead state.
- **VARIANT §1, fire/use/change bits**: only looked at when bit 128 is clear, so pause and save commands never
  move time; when paused, the level part doesn't run at all.
- **VARIANT §2, return of items**: the return check runs only in moving tics, but the 30-second wait is
  measured with the level clock, which the variant says goes up in every tic. Decision: literal — an item
  returns at the first moving tic once 30 s of level clock have passed (test `altdeath`). The alternative
  (counting only moving tics) would need a second clock the variant doesn't mention.
- **VARIANT §2, time limit**: it is a counter decremented in step 2, so it counts moving tics only.
- **VARIANT §2, voodoo dolls in frozen tics** can cross lines and trigger specials; the movers they create wait
  for moving tics. This follows from the rules and is kept.

### Base specification

- **01 §1.2 `-timer`** "in deathmatch": the value is kept even without `-deathmatch` on the command line and
  applied at each level start of a deathmatch game, so a deathmatch recording played with `-timer` uses it.
- **01 §3.5 first group of tics**: with `-timedemo` (01 §3.6) the first group is one tic; no picture follows
  it. This matters for the order of the melt's display draws relative to the face's.
- **05 §… (13.2 #4), 14th touched line**: the spec says everything found not to fit is forgotten; implemented
  that way (some ports do the opposite).
- **05 §0.2 sight**: uses the locally computed opening as the spec describes.
- **08 §4.5 strobe**: "otherwise becomes dark" implemented as written.
- **08 / 13.2 #25–26 stairs**: crushing value 10 and the step-back behavior as written.
- **09 §7 column without any patch**: uses the first put-together column, as suggested.
- **09 §15 remembered columns**: the 20480 limit is checked after all walls, as written; the buffer is
  oversized so the check can happen at that point.
- **10 §0.5 border behind texts**: restored before every picture as written (no "changed" condition).
- **10 §4.6 help pages**: Final Doom's F1 variant isn't distinguished from Ultimate Doom (no such IWAD here).
- **11 §4 channels without an audio device**: a channel counts as finished at the next update. Chapter 11 §1
  says channels never influence draws, so the face is unaffected.
- **15 DEHACKED**: a backslash line continuation is honored on every line, not only in `[STRINGS]`.
- **16 versions**: only the behavior of 1.9 / Ultimate / Final is implemented in detail; older versions are
  recognized but their differences are mostly missing.
