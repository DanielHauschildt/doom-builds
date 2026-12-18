# Cinderdeep — design and code contract

An original first-person action game. You are the last lamplighter of the ember mines under a sleeping volcano. The
heat-spirits of the deep have gone feral and the four great braziers that seal the mine have gone out. Descend through
four levels, find the ember keys, fight your way to each brazier and relight it.

Everything (art, sounds, music, levels, font) is made by the game's own WebAssembly code or hand-written data. No
external assets.

## Technical rules
- All game logic, drawing, art generation and sound synthesis: hand-written WAT in `src/wat/*.wat`, assembled by
  `src/build.sh` (concatenates `wat/NN_*.wat` in name order into one `(module …)`), with `wat2wasm`.
- JavaScript (`src/web/main.js`) is glue only: load wasm, pass keys/touch, put the RGBA frame on a canvas, play PCM
  buffers that the wasm made with Web Audio.
- 35 tics per second, fixed. The simulation is deterministic (f64 arithmetic is allowed: wasm float is IEEE exact; no
  imported math). Same inputs → same game. The title loop replays a built-in recording.
- Screen 320×200, 8-bit palette indices, converted to RGBA by the wasm. Shown at 4:3 (pixels 1.2× taller).

## Memory map (memory: 160 pages = 10 MiB, exported as `memory`)
| Range | Use | Owner |
|---|---|---|
| 0x001000–0x00FFFF | hand-written data: font, strings, level maps | main |
| 0x010000–0x01FFFF | math tables (sine f64 ×4096 at 0x010000 … 0x018000) | core |
| 0x020000 | palette: 256 × (r,g,b) bytes | art |
| 0x020400 | palette as RGBA u32 (alpha 255), 256 entries | art |
| 0x020800 | light tables: 32 × 256 bytes. Table 0 = full bright, 31 = darkest. `light[l][c]` | art |
| 0x022800 | red tint table 256 B (pain), 0x022900 gold tint table (pickup) 256 B | art |
| 0x030000–0x04FFFF | textures: 32 slots × 4096 B, 64×64, **column-major** (`tex[x*64+y]`), y=0 top | art |
| 0x050000–0x0CFFFF | sprites: 128 slots × 4096 B, 64×64 column-major, index 0 = transparent | art |
| 0x0D0000–0x0FFFFF | art scratch | art |
| 0x100000 | frame: 320×200 palette indices | render |
| 0x110000 | RGBA frame 320×200×4 (what JS shows) | render |
| 0x150000–0x15FFFF | renderer scratch | render |
| 0x160000–0x1FFFFF | game state | game |
| 0x200000–0x7FFFFF | audio PCM buffers (int16 mono) | audio |
| 0x800000–0x9FFFFF | spare | |

## Palette (art owner decides colors; these index ranges are fixed so code can pick colors)
16 ramps × 16 shades, index = ramp*16 + shade, shade 0 darkest … 15 brightest. Index 0 is the transparent marker in
sprites (it is also black on screen; art never uses index 0 inside a sprite).
Ramps: 0 gray, 1 warm stone/brown, 2 red, 3 orange, 4 yellow, 5 moss green, 6 teal/water, 7 blue, 8 violet,
9 pink/flesh, 10 dark wood, 11 lava (deep red→white hot), 12 crystal cyan, 13 gold, 14 bone/ivory, 15 shadow (near-black
violet/blue).
`$C(ramp, shade)` = ramp*16+shade.

## Textures (slot → content). Walls 64×64, flats 64×64 (column-major too)
0 rough rock, 1 mine brick, 2 basalt columns, 3 glowing crystal vein, 4 timber door, 5 red gate, 6 blue gate, 7 gold gate,
8 brazier shrine wall (exit switch: unlit), 9 brazier shrine wall lit, 10 timber-shored rock, 11 mossy rock, 12 metal
plate wall, 13 rune wall (secret look-alike = rock with faint runes)
16 stone floor, 17 rock ceiling, 18–20 lava (3 animation frames), 21–23 water (3 frames), 24 metal grate floor,
25 planks floor, 26 dark ceiling with beams, 27 moss floor

## Sprites (slot → content). Anchor: bottom center of the 64×64 cell stands on the floor
| Slots | Thing |
|---|---|
| 0,1 walk · 2 attack · 3 pain · 4,5,6 dying · 7 corpse | **gloomling** (small hopping shadow blob with ember eyes) |
| 8,9 idle · 10 attack · 11 pain · 12,13,14 dying · 15 corpse | **spitter** (rooted fungus turret, glowing pod) |
| 16,17 fly · 18 attack · 19 pain · 20,21,22 dying · 23 remains | **ash moth** (flying wraith with burning wings) — drawn floating: content in upper part |
| 24,25 walk · 26 attack · 27 pain · 28,29,30 dying · 31 rubble | **slag warden** (big basalt golem with lava cracks) |
| 32,33 spore (green glob) · 34,35 spark (moth shot) · 36,37 lava glob · 38,39 lance bolt (blue-white) | projectiles (small, centered in cell) |
| 40,41,42 explosion · 43,44 hit puff · 45 blood/ash splat | effects |
| 48 moss clump (+10 health) · 49 heart crystal (+40 health) · 50 ember jar (wand ammo) · 51 shard pouch (cannon ammo) · 52 storm core (lance ammo) · 53 red key · 54 blue key · 55 gold key · 56 basalt plate (armor) · 57 scatter cannon pickup · 58 arc lance pickup · 59 lantern oil (map reveal) | pickups |
| 60 hanging lantern · 61 stalagmite · 62 mine cart · 63 lit brazier · 64 dead brazier · 65 bone pile · 66 crystal cluster | decorations |
| 70 pickaxe ready · 71,72 pickaxe swing · 73 wand ready · 74,75 wand fire · 76 cannon ready · 77,78 cannon fire · 79 lance ready · 80,81 lance fire | first-person weapons (drawn 2× scaled at bottom of view, anchor bottom center) |

## Sounds (id → sound). Audio owner synthesizes them
0 wand zap, 1 cannon blast, 2 lance fire, 3 explosion, 4 pickaxe swing, 5 pickaxe hit, 6 item pickup, 7 weapon pickup,
8 door open, 9 door close, 10 gloomling alert, 11 spitter spit, 12 moth screech, 13 warden roar, 14 monster pain,
15 monster death, 16 player hurt, 17 player death, 18 key pickup, 19 locked/denied, 20 menu move, 21 menu select,
22 brazier ignite, 23 lava sizzle, 24 warden stomp, 25 small impact, 26 secret found, 27 gloomling bite.
Music tracks: 0 title, 1 mines (levels 1–2), 2 deep (levels 3–4), 3 victory.

## Interfaces between files
- core (`01_core.wat`): `$sin(a f64)`, `$cos`, `$atan2(y,x)`, `$sqrt` (f64.sqrt), `$rand() -> i32 0..255`, `$rand_seed(i32)`,
  `$frand() -> f64 [0,1)`, `$memfill`, `$log_num(strptr, val)`. Angles are f64 radians.
- art (`04_art.wat`): `$ART_Init` builds palette, light tables, tint tables, all textures and sprites.
  `$ART_Animate(tic)` may rewrite animated flats (lava/water slots 18–23 already hold 3 frames; renderer picks frame).
- audio (`40_audio.wat`): `$AUD_Init` synthesizes everything and registers buffers with JS; `$S_Play(id, vol 0..255, pan -1..1 f64)`;
  `$S_Music(track)` (−1 = stop); `$S_SetVolumes(sfx 0..15, music 0..15)`.
- render (`20_render.wat`), game (`10_game.wat`), ui (`30_ui.wat`), main (`90_main.wat`): main owner (the lead).

## JS ↔ wasm
Exports: `memory`, `init()`, `tic()`, `render() -> ptr to RGBA`, `key_event(down, code)`, `mouse_move(dx)`.
Imports (`env`): `log(ptr,len)`, `snd_register(id, ptr, frames, rate)`, `snd_play(id, vol f64 0..1, pan f64 -1..1)`,
`music_register(track, ptr, frames, rate)`, `music_play(track, vol f64)` (track −1 = stop), `music_volume(vol f64)`,
`store_write(slot, ptr, len)`, `store_read(slot, ptr, max) -> len or -1` (settings; localStorage when available).
Key codes: 1 forward, 2 back, 3 turn left, 4 turn right, 5 strafe left, 6 strafe right, 7 fire, 8 use, 9 run,
10 menu/escape, 11 enter/confirm, 12 map, 13 pause, 21–24 weapon 1–4, 25 next weapon, 26 previous weapon,
27 yes, 28 no, 29 menu up, 30 menu down (arrows also arrive as 1–4).
