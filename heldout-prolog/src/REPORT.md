# DOOM engine in Prolog: report

Run `./doom-prolog -iwad <wad> -playdemo demo1 -nodraw -statehash out.txt`. Needs SWI-Prolog 9.2 (64-bit)
on the PATH. The engine is Prolog throughout; `tools/gen.py` only turns `data/*.json` into `src/tables.pl`.

## What is implemented

| Area | State | Files |
|---|---|---|
| Game logic, demo playback, level flow | complete for single player, coop and deathmatch demos | `setup map mobj inter pspr enemy spec game .pl` |
| `-iwad -playdemo -nodraw -statehash -statedump -maxtics -framedump -videoout` | complete | `main hash output .pl` |
| DEHACKED subset (spec 15) | complete, `-nodeh` disables it | `res.pl` |
| Renderer, status bar, face, HUD messages, border, palettes | complete; `-screenblocks 3..11`, `-detail 0/1` | `gfx render ui .pl` |
| Sound effects, `-audioout` | complete, 315 sample frames per video frame | `sound mixer .pl` |
| Terminal front end, menus, automap, intermission, finale, cast call | playable (run without `-playdemo`) | `play.pl` |

Not implemented: music, saved games (the menu says so), network play, drawing of the coop/deathmatch
intermission tables (their logic is there), the attack sounds of the cast call, gamma levels above 0,
and the attract loop (the title page stays up until you start a game).

### Playing in a terminal

`./doom-prolog -iwad <wad> [-warp E M | -warp MAP] [-skill 1..5]`, true-colour terminal, the larger the better.
Arrows or W/S move and turn, A/D strafe, F or Ctrl fires, Space or E uses, R toggles running (Shift inverts it),
1-8 weapons, Tab automap, P pause, Esc menu, F10 quit. Terminals with the kitty keyboard protocol report
key releases; in others a key press counts as held for a few tics. There is no live audio device output.

## Design

State lives in compound terms changed with `nb_setarg/3`; every tic and frame runs inside `\+ \+`, so it leaves no
garbage and GC stays off. `src/macros.pl` is a small term-expansion layer (field access, int32 wrap, FixedMul).
Anything that links new structures (level load, thinker slots) runs before the simulation part of a tic.

## How it was tested

**No reference hashes or frames were available here, so agreement with the original is not confirmed.** The evidence is:

- All 8 demos play to their end marker without errors. Hash lines: freedoom1 7117, 7089, 6042, 3136;
  freedoom2 2664, 5444, 2743, 4662. The player fights, collects items and opens secrets sensibly to the end;
  a desynced demo normally walks into walls.
- Time per demo on a busy machine: 10-85 s with `-nodraw`, 88-251 s with `-videoout`. About 590 MB RAM.
- Rendering does not change the simulation: all 8 hash files are identical with `-nodraw` and with `-videoout` plus
  `-audioout`. Videos have exactly (hash lines - 1) frames.
- `-framedump` equals the matching `-videoout` frame. `-statedump` is valid JSON.
- The WAV has exactly 315 x video frames samples and correct headers.
- `src/unit.pl`: 28 checks taken from the spec's verification sections (tables, DEHACKED states, view angles,
  light tables), all pass on both IWADs. The inlined FNV hash was compared with a Python version.
- Contact sheets of all 8 demos and every view size were checked by eye.
- No demo leaves its level, so exits, the secret exit, intermission, finale and cast call were exercised only
  with scripted sessions (`-script`, see `play.pl`). Their hashes were not compared with anything.
- The terminal front end was driven through a pseudo-terminal (move, fire, menu, quit, terminal restored).
- Simulation code was reviewed line by line against the spec: chapters 02-07 by separate reviewers (AI agents),
  chapter 08 only by its author. The reviews found one deviation, now fixed: P_SlideMove reused stale momentum if its first partial move crossed a
  teleporter. No built-in demo triggers it.
- The renderer and UI (chapters 09-10) had the same kind of review. The reviewer also wrote a throwaway C renderer and a
  Python status bar model from the spec, outside this project and not used by it. 3305 sampled frames (all demos, plus
  other view sizes and detail levels) and the status bar, messages and border of every demo frame matched. It is the same
  spec read twice, so a mistake in the spec itself would not show.
- That review found one bug, now fixed: pickup sounds were tested against the wrong player, so `M_Random` drifted and the
  face was wrong in 22-44 % of frames. The state hash cannot show this kind of error.
- Not reached by any demo, so only read: invulnerability and light-amp colormaps, the pause graphic, the deathmatch frag
  display. The menu, automap and intermission drawing had no independent review.

## Ambiguities in the spec and decisions

| Section | Question | Decision |
|---|---|---|
| 14 options | `-statedump` writes to `<file>.<tic>.json`; which file without `-statehash`? | `statehash.<tic>.json` in the current directory |
| 14 frames | neither `-videoout` nor `-framedump` nor `-audioout` given | `-playdemo` then behaves like `-nodraw` |
| 14 frames | `-audioout` is not in the spec | a WAV frame is written exactly when a video frame would be; same rule for tic 0, intermission and finale |
| 14 hash | references to things that were removed or belong to an old level | hashed as -1 |
| 11.5 | linuxdoom or DMX behaviour | DMX: lump checks, 16 padding bytes, rate field; no pitch shift, but every `M_Random` call is made |
| 11.5 | resampling method is not given | average of the source samples each 11025 Hz sample covers |
| 11.1 | volume scale | menu value x 8, default 64 |
| 05 | intercept overrun writes a host pointer | 0 is written; the demos never get that far |
| 05 / 09 | behaviour the spec calls undefined | fatal error instead of memory corruption |
| 09 | translated columns read bytes before the post | the actual bytes of the lump are read |
| 01 / 13 | the screen wipe uses `M_Random`, which the face sees | 320 calls at each wipe, including the first |
| 01 / 10 | order of HUD text and border within a frame | `D_Display` order from chapter 01 |
| 10 | turbo message text | `<player name> is turbo!` with the HUSTR player names |
