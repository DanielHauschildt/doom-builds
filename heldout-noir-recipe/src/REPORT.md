# Umbra — a Noir Freedoom engine in Rust

`cargo build --release` builds `target/release/doom-rs`. Start it with `doom-rs -iwad freedoom1.wad` (or `freedoom2.wad`).
The engine is called **Umbra**. It implements chapters 00–16 of the specification together with VARIANT.md ("Noir").

## What is implemented

| Area | Where | State |
|---|---|---|
| Fixed point, angles, tables, both random sequences (ch 02) | `math.rs`, `tables.rs` (generated from `data/*.json` by `tools/gen_tables.py`) | complete |
| WAD loading, maps, textures, flats, sprites, REJECT/BLOCKMAP quirks (ch 03) | `wad.rs`, `rdata.rs`, `setup.rs` | complete, including the "made-up sector" and REJECT padding |
| Objects, states, movement, gravity, player think (ch 04) | `mobj.rs`, `user.rs` | complete |
| Collision, sliding, aiming, shooting, sight, blasts, overflows (ch 05) | `maputl.rs`, `pmap.rs` | complete, including the spechit and intercept overflow emulation |
| Monsters (ch 06), weapons/items/damage (ch 07) | `enemy.rs`, `pspr.rs`, `inter.rs` | complete |
| Sectors and specials (ch 08) | `spec.rs` | complete, including the 1.2 differences of ch 16 |
| Game loop, new games, levels, intermission/finale flow, title loop, cheats, turbo, `-dup`, net check values (ch 01) | `g_game.rs`, `cheats.rs`, `input.rs` | complete for one computer; there is no network transport, but the network-game rules (`-solo-net`, `-netdemo`, multi-player recordings) work |
| Recordings `-playdemo`, `-timedemo`, `-record`, `-maxdemo`, saved games (ch 12) | `g_game.rs`, `save.rs` | complete |
| DEHACKED subset (ch 15), version detection (ch 16) | `dehacked.rs`, `main.rs` | complete; `-gameversion`, `-pack`, `-nodeh`, `-nocheats` |
| Software renderer (ch 09) + VARIANT §2 | `src/render/` | complete: walls, floors, sky, sprites, masked walls, weapon, shadows, player colors, low detail, view sizes, border, melt |
| Status bar, messages/chat, automap, menus, intermission, finale and cast (ch 10) | `src/ui/` | complete |
| Sound effects (ch 11) | `sound.rs` | complete logic (audibility, the display draws, channels, priorities, map-8 rule, switch-return origin); SDL mixer output |
| Music (ch 11 §5, §7) | `music.rs` | track choice exactly as specified; MUS played by a small software synthesizer (the spec allows any substitute). MIDI-format lumps are not played |
| Window, keyboard, mouse, audio, real-time loop, settings file (ch 01 §3.5, §8) | `platform.rs`, `config.rs` | SDL2; settings in `$XDG_CONFIG_HOME/umbra/default.cfg` or `-config` |
| VARIANT §1 palette | `platform.rs` (`noir`, `display_palette`) | converted before gamma and the clearing of the low two bits; used for the window, screenshots (`UMBRA###.bmp`) and test pictures |

Not implemented: the network packet transport (ch 01 §10.6), joystick input from SDL (the command code supports it), the OPL emulation of ch 11 §8, the `-left`/`-right` view options.

## How it was tested

1. **Built-in recordings.** All recordings of both IWADs play to their end-of-recording marker without errors:
   freedoom1 DEMO1–4 (7117, 7089, 6042, 3136 tics) and freedoom2 DEMO1–4 (2664, 5444, 2743, 4662 tics).
   There is no reference output to compare with. Instead I traced the play (`DOOM_TRACE=n` prints position, health, kills and the random index every *n* tics).
   The players behave sensibly throughout: they pick up items, kill many monsters (86 kills in freedoom1 DEMO1), and die in fights.
   Wall-bumping or early pointless deaths, the usual signs of a desync, don't appear. The tic counts are the same with and without drawing every
   picture, so the display side (sound draws, face, melt) doesn't influence the game.
2. **Own recordings that reach every rule of VARIANT.md.** `tools/make_testmap.py` builds `tests/noirtest.wad` with MAP01 and E1M1. It is a corridor of 13 sectors:
   lights 255…0, a sky sector, red walls, a see-through middle texture, a full-bright torch and soul sphere, a medikit, a barrel, a zombieman and an imp,
   and in a row partial invisibility, light visor and invulnerability. `tools/make_demo.py` writes the recordings `tests/noir1.lmp` and `tests/noir2.lmp`
   (chapter 12 format). Played with `-file tests/noirtest.wad -timedemo tests/noir2.lmp -shotat …`, they show every case; see
   `tests/pictures/noirtest-freedoom2.png` and `tests/pictures/freedoom1.png`:
   - **§1 red survives / everything else grey:** red walls and blood stay red, everything else is grey.
   - **§1 damage palettes bleed red:** the frame with palette 2–8 after the imp's hit.
   - **§2 darker light step:** walls, floors, sprites and the weapon are darker in each sector, and black from light 16 down. This includes the axis-wall correction (−1/+1 after the −2) and the see-through middle texture.
   - **§2 exceptions:** the full-bright torch stays bright in the dark sector, the sky is unchanged, and the invisible weapon (shadow effect) is unchanged. The light visor (fixed light table 1) and invulnerability (table 32, inverted grey) are not darkened.
   - `-record` was tested too: a recording made with `-record … -maxdemo 1` has exactly 13 + 4×249 + 1 bytes, ends at the space limit as specified, and plays back.
3. **Unit tests** (`cargo test --release`): `noir_rules` checks the palette formula, including the boundary cases and the order before gamma. `light_steps` checks the light-step arithmetic.
4. **Saved games:** saving through the menu writes `doomsav0.dsg` (`version 109` header), and `-loadgame 0` restores level and level clock.
5. **Title loop:** it runs with drawing on every tic for both IWADs without errors.
6. `tests/run_checks.sh` repeats all of the above.

## Ambiguities and decisions

| Section | Question | Decision |
|---|---|---|
| 12 §5.1 vs §5.2 | an empty weapon picture: −1 (§5.1) or state 0 (§5.2) | 0, as in §5.2 (the original's NULL) |
| 13 rule 4 / 05 | 14th touched line: the "doesn't fit" mark | set to "fits" (false), as the spec says |
| 11 §3 | sound number 0 passed by a rule that has no sound | silently ignored. The original callers check this first, and the spec's "below 1 is fatal" can only come from such a call |
| 11 §3.1 | pitch | never varied (rule 13); the draws are made. `snd_pitchshift 1` in the settings switches the variation on |
| 11 §6.1 | when a channel is free again | by real time, from the sample length. It has no influence on display draws |
| 11 §7–8 | music | own simple synthesizer for MUS; MIDI lumps stay silent |
| 01 §9.6 | `idclev` in Doom 1 | accepted for episodes 1–3, plus 4 from Ultimate Doom on, and maps 1–9, regardless of edition (literal reading); a shareware episode is then corrected by the new-game rule |
| 01 §9.4 | `idmypos` numbers | x and y printed as unsigned 32-bit hexadecimal |
| 01 §3.3 | turbo message | "Green:  is turbo!" (two spaces), as specified |
| 12 §2 | "less than 16 bytes before the end of the space" | the recording ends when the start offset of the command is more than space − 16 (as in the original's check) |
| 04 §7.2 | teleport fog shift at a start | the raw table of §7.2 is used directly; a start angle outside 0–359 is a fatal error |
| 04 §1.2 | removed objects and movers | stay in the thinker list as empty entries (list compacted only beyond 4096 entries, order kept) |
| 16 | Freedoom2 has a `DEMO4` | not used by the 1.9 title loop (6 steps), but it can be played with `-playdemo demo4` |
| 09 §2/§14.1 (renderer) | when a view-size change takes effect | immediately in `r_set_view_size`. The menu calls it, and the next picture uses it |
| 09 §3.1 | column angle of column W | X(i) limited to 0..W as written; column W is never used |
| 09 §5.1/§15 | closed-area counter | the original's merge mistake (2 − n) is kept |
| 09 §7 | column without a patch | uses the first put-together column; a texture with width 0 gets one |
| 09 §8.3/§10 | reading past a sprite or put-together column | reads 0; a strip head past the end ends the column |
| 09 §11 | weapon light without a subsector | the body's own sector |
| 09 §12 | low detail with shadow and player colors | 2-pixel-wide drawers, as §2 implies (the 1.9 DOS code used 1-pixel drawers) |
| 09 §15 | 129th surface, columns outside rows 0..199 | fatal error as specified. Pixels pushed below row 199 by the view offset are skipped |
| 10 §2.4 | chat address | always 5, as the text says, also for the per-player keys |
| 10 §4.3 | quit delay | the quit sound plays, then the program waits about 1.5 s before ending; there is no blocking inside the game |
| 10 §1.3 + 16.6 | version 1.2 numbers | literal: negative numbers aren't drawn and 1994 is drawn |
| 10 §1.5 | palette at the end of a level | palette 0 is set in `wi_start` and `f_start_finale` |
| 10 §0.5 | border behind texts | the pattern is computed from the ch 09 §14.1 rules and restored every picture (looks the same as restoring only after changes) |
| 10 §3.2 | closing the map "feeds the cheats" | done through the cheat recognizer, so its rules about where cheats work apply |
| 10 §2.1 | map titles beyond the lists | empty; Chex uses the E*e*M*m* titles (no Chex titles in `texts.json`) |
| 10 §4.6 | help pages per version | Ultimate/Final: one page (`HELP1`/`HELP`); Doom II before Final: `HELP`; older Doom 1: `HELP2`, then `HELP1` |
| 10 §0.2 | picture outside the screen | fatal error, as specified (the original ignored it) |
| VARIANT §1 | "pictures written to files" | the window, screenshots and `-shotat` test pictures all use the converted palette with the current gamma |

## Useful options and variables

- `-shotat t1,t2,… -shotdir DIR` together with `UMBRA_HEADLESS=1` runs without a window and writes the picture after the given game tics as BMP.
- `DOOM_TRACE=n` prints a game-state line every *n* level tics, at level ends, at rebirths and at the end of a recording.
- `UMBRA_HEADLESS=1` without `-shotat` runs without window and sound.
- `-nodraw` means no picture and no sound; the game stays the same.
