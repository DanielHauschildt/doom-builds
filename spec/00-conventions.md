# 00 — Conventions used by every chapter

This specification describes the behavior of the DOOM engine as released by id Software
under the GNU GPL v2 (linuxdoom-1.10). It is derived from that source and is itself
distributed under GPLv2 (see `../LICENSE-GPLv2.txt`). It contains **no game assets**:
graphics, sounds, music and levels come from an IWAD the
user supplies (an original `DOOM.WAD`/`DOOM2.WAD`, or the free Freedoom IWADs). The English UI strings (pickup messages, menus, level names,
finale texts) are part of the GPL source (`d_englsh.h`), not the IWAD; chapters 07 and 10
quote them where needed.

## Goal: demo-exact behavior

"Correct" means **demo sync**: feeding the same sequence of tic commands into a
conforming implementation and into the original produces bit-identical game state on
every tic. The IWADs' own `DEMO1`..`DEMO4` lumps are the primary acceptance tests
(chapter 13). Anything that affects game state must be reproduced exactly, including
the original's bugs, overflows, truncations and order of evaluation. Rendering and audio
need to be visually/audibly identical but do not affect sync.

## Notation

- **Integers.** `int32`, `uint32`, `int16`, `uint8` etc. All game-logic arithmetic is on
  32-bit two's-complement integers that **wrap on overflow** (implement with explicit
  wrapping; never let a language trap or promote to 64-bit silently). Integer division
  truncates toward zero; `>>` on signed values is an **arithmetic** shift.
- **fixed_t** — `int32` in 16.16 fixed point. `FRACBITS = 16`, `FRACUNIT = 65536`.
- **angle_t** — `uint32` binary angle; `ANG90 = 0x40000000`, `ANG180 = 0x80000000`,
  `ANG270 = 0xC0000000`, `ANG45 = 0x20000000`. Wraps freely.
- **FINEANGLES = 8192**, `ANGLETOFINESHIFT = 19`; `fineangle = angle >> 19`.
- **tic** — one game-logic step; `TICRATE = 35` per second.
- Map units: 1 unit = 1 pixel at native scale; a map coordinate is a fixed_t.
- `P_Random()` is the **play** RNG (affects sync); `M_Random()` is the **menu/visual** RNG
  (never affects sync). Every chapter marks each `P_Random` call site with **[RNG]**, in
  call order, because the number and order of calls is what keeps demos in sync.
- Pseudocode is C-like. `a := b` assigns. Original function names (e.g. `P_XYMovement`)
  are kept so the reader can cross-reference the GPL source.

## Data files (`../data/*.json`)

Exact tables extracted mechanically by `../tools/extract_tables.py`. Each file is
`{"_license": ..., "data": ...}`. Index order is the original enum order and is
significant (saves, demos and DeHackEd-style patches refer to indices).

| File | Contents |
|---|---|
| `states.json` | 967 state records: sprite, frame (low 15 bits), fullbright (bit 15), tics, action function name or null, nextstate, misc1, misc2 |
| `mobjinfo.json` | 137 object types with all 23 `mobjinfo_t` fields (fixed_t values already multiplied out) |
| `sprnames.json` | 138 four-letter sprite name prefixes |
| `sfx.json`, `music.json` | sound/music lump name stems (`DS`+name, `D_`+name) and sound priority/link data |
| `weaponinfo.json` | 9 weapons: ammo type and state indices |
| `finesine.json` (10240), `finetangent.json` (4096), `tantoangle.json` (2049) | trig tables; `finecosine[i] = finesine[i + 2048]` |
| `rndtable.json` | the 256-byte random table |
| `switches.json`, `animdefs.json` | switch texture pairs and animated flats/textures |
| `mobjflags.json`, `enums.json` | flag bit values and all enum name lists |
| `gammatable.json` | 5 × 256 gamma correction curves (display only) |

Do **not** regenerate trig tables from `sin()`; use the files.

## Chapter map

| File | Subject |
|---|---|
| 01-game-loop.md | startup, main loop, tic timing, ticcmd, game states, input, config, cheats, netgame basics |
| 02-math-and-random.md | fixed-point ops, angles, tables, RNG, bbox, point-to-angle |
| 03-wad-and-data-formats.md | WAD, map lumps, level setup, textures/patches/flats, palettes, colormaps |
| 04-objects-and-thinkers.md | thinker list, mobj lifecycle, states, spawning, map things, player movement |
| 05-movement-collision-sight.md | P_TryMove, blockmap, line/thing iteration, sliding, hitscan, sight |
| 06-monsters.md | monster AI and every monster action function |
| 07-weapons-items-damage.md | player weapons (psprites), pickups, damage, death, items |
| 08-sectors-and-specials.md | linedef/sector specials, doors, floors, ceilings, plats, lights, switches, teleports |
| 09-renderer.md | BSP renderer, walls, planes, sprites, lighting, sky, screen effects |
| 10-ui.md | status bar, HUD messages, automap, menus, intermission, finale, wipes |
| 11-sound-and-music.md | sound channels, priority, distance attenuation, sfx and MUS formats |
| 12-demos-and-saves.md | demo lump format, recording/playback, savegame format |
| 13-conformance.md | acceptance tests, known linuxdoom vs DOS v1.9 differences, build order for an agent |
| 14-state-hash.md | per-tic state hash, CLI options every implementation must offer |
| 15-iwad-dehacked.md | the DEHACKED subset needed for Freedoom IWADs |
| 16-game-versions.md | executable-version profiles (v1.2 … Final Doom) and every version-dependent rule |
