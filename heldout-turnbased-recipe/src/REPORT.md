# Turnstile — report

Turnstile is a turn-based engine for the Freedoom game files, written in Rust (`cargo build --release`, binary
`target/release/doom-rs`, start with `doom-rs -iwad freedoom1.wad`). The window is titled "Turnstile".

## Layout

| Part | Where | Depends on SDL2 |
|---|---|---|
| Game (chapters 01–08, 11 decisions, 12, 15, 16, VARIANT) | `src/game/` | no |
| Drawing (chapter 09 renderer, screen primitives, PNG writer) | `src/draw/` | no |
| UI (chapter 10: menus, status bar, messages, automap, intermission/finale pictures, wipe) | `src/ui/` | no |
| Program (command line, config, time steps, screenshots, tic log) | `src/app.rs` | no |
| Window, keyboard, mouse, sound mixer, music synthesizer | `src/sys/` | yes |
| Headless scripted runner, path tracer | `src/headless.rs`, `src/trace.rs` | no |

The game produces sound commands (which lump, which channel, volume, separation, pitch) exactly as chapter 11 decides them; only
`src/sys` turns them into samples.

## What is implemented

- **Picture** (chapter 09): the full renderer — split-tree walk, wall pieces and clipping, visplanes with the flat-span quirks, sky,
  sprites sorted and clipped against wall stretches, masked mid-textures, weapon sprites, shadow (fuzz) effect, colour maps for light,
  light visor and invulnerability, view sizes 3–11 and low detail, view border.
- **UI** (chapter 10): status bar with face logic, messages and chat, automap (all keys, `iddt`, grid, marks), all menus (new game,
  options, load/save with 6 slots, sound volume, help pages, quit texts), intermission and finale pictures (text screens, bunny
  scroller, cast call), title page and demo loop, screen melt, gamma.
- **Window** (`src/sys`): SDL2 window "Turnstile" (scale from config `window_scale`, `fullscreen`), keyboard and mouse (relative
  mode), 35 tics per second with up to 3 commands buffered, F12/Print Screen screenshots as PNG, sound and music output.
- **Controls**: the default layout of chapter 01 (arrows move and turn, Ctrl fires, Space uses,
  Alt strafes, Shift runs, 1–7 weapons, Tab automap, Esc menu, F1–F12), plus the variant's **wait key `z`** (`key_wait`, value 44).
  All keys are settings in `default.cfg`.

- **Game logic**: the whole of chapters 01–08 (thinkers, movement and collision, sight, monsters, weapons, items, damage, sectors,
  doors, lifts, floors, ceilings, stairs, donuts, lights, switches, teleports, specials, intermission and finale logic, cast call),
  including the vanilla quirks and overflow emulations those chapters describe, and the version differences of chapter 16
  (Doom 1.2 … Final Doom; Freedoom 1 runs as Ultimate Doom, Freedoom 2 as Doom II 1.9).
- **DEHACKED** (chapter 15): applied from the IWAD when it has a `FREEDOOM` lump (and Hacx).
- **Demos** (chapter 12): `-playdemo`, `-timedemo`, `-record` (with `-maxdemo`), old short v1.2 headers, version check.
- **Saved games** (chapter 12): byte-exact format, 6 slots, `-loadgame`, menu save/load.
- **Sound** (chapter 11): channel allocation and priorities, distance/separation rules, pitch variation, sounds stopped with their
  object; SDL mixer with 8-bit sample lumps resampled to 44.1 kHz.
- **Music**: MUS scores and (for Freedoom, whose music lumps are MIDI files) standard MIDI files, played by a small two-operator FM
  synthesizer that uses the GENMIDI instrument table (chapter 11 §7–8). It approximates the OPL2 sound, not bit-exactly.
- **The turn-based variant**: everywhere except network games (and except a build with `--features classic`, used only to test the
  base engine against the IWAD demos).

## How the turn-based game plays

When nothing is pressed, the world is frozen: monsters stand mid-stride, projectiles hang in the air, doors stop half open, the level
time does not count. Moving the mouse or turning with the arrow keys turns you freely up to 45° either side of where you were at the
end of the last action — enough to look around and aim. Every action costs time:

- a step (forward, back, strafe, use, or `z` to wait on the spot) runs the world for 8 tics (about a quarter second);
- a shot runs the world until the weapon is ready again (at least 8 tics, at most 105) — one pistol shot, one shotgun blast with its
  reload, one rocket; the chaingun and plasma rifle fire for 8 tics, then settle;
- changing weapon runs the world until the new weapon is up;
- turning farther than 45° costs a step.

Holding a key keeps acting, so walking down a corridor with forward held looks almost like the real-time game, just stepped. Combat
becomes a matter of positioning: you can see where every imp fireball will be after your next step and sidestep it. Death plays in
real time; use restarts the level. Menus, the automap, cheats, saving and loading work while the world waits.

## How it was tested

- **Base engine against the IWAD demos.** Built with `--features classic` (variant off), all 8 demos of `freedoom1.wad` and
  `freedoom2.wad` play to their end without error; `-trace out.png` draws the player's path over the map, and the paths follow the
  corridors and rooms as a human player would (no walking into walls, which is what a desync looks like). `-timedemo demo1` reports
  gametics and real time.
- **Variant rules** (`tests/variant_check.py`): scripted headless runs (`-nowindow -nodraw -script file`) with a per-tic log
  (`TS_TICLOG=1`: tic, level time, RUN/WAIT/HALT, current action, delivered/used command, weapon state, angle, anchor, position).
  Each rule of VARIANT.md has a check: idle tics wait and the level clock stands; free turn inside ±45° waits and moves the angle but
  not the anchor; a far turn is a step and the anchor is set at the end of the running tic; step = 8 tics with the repeated command;
  use and wait are steps; held forward gives consecutive steps; fire is one weapon action ≥ 8 tics ending in a ready state, with fire
  only in tics 1–8 and not after leaving ready/raise; the 105-tic cap (with a test-only patch making the pistol loop forever, via
  `TS_DEH`); weapon change; chaingun held; pause in the middle of an action holds it and halts the level clock; death runs every tic,
  use restarts, the first tic of the new level waits; recording then playback gives the identical tic log, and the wait button is
  stored in the recorded buttons byte; cheats typed while waiting (`idfa` then selecting the chaingun; `idclev` starts the new
  level with its own clock, counting only running tics); saving and loading through the menu while the world waits (the menu halts
  the level, the loaded game restores position and level clock, its first tics wait with the anchor at the loaded angle).
- **Robustness**: random input runs (several seeds and maps, 20 000 tics) with no panic.
- **Pictures**: PNG screenshots (`shot` in a script, F12 in the window, `-rendertest`, `-uitest`) were looked at and compared with the
  expected look of the game; problems were fixed.
- **Window**: the SDL frontend was run with scripted input and with the dummy video driver; music was rendered to WAV with
  `-musictest wad lump out.wav` and checked.

## Ambiguities and decisions

| Where | Question | Decision |
|---|---|---|
| ch12 §5.1 vs §5.2 | An empty weapon-picture state in a saved game is written as −1 in one place, "state 0 means none" in the other. | Written as 0, read as "none" for 0 and −1. |
| ch09 §3 / ch01 | At level time 0 the player's view height is not yet computed by a tic. | The eye is drawn at body z + 41 when `leveltime == 0`. |
| ch09 §3 | No view is drawn while the game clock is 0. | Followed: the first picture shows the border/background only. |
| VARIANT §3.3 vs §3.1 | Whether a special command (pause/save) still gets the free turn. | The free turn is applied in every waiting tic, also for special commands (they never start an action). |
| VARIANT §2 | How to treat tics in which the level doesn't run (paused, menu). | Neither running nor waiting: no free turn, the action is held; the tic log calls them HALT. |
| VARIANT §3.2 | The wait button and the Doom II finale/cast, which react to "any button". | The wait bit (64) is masked out where text screens and the cast look at buttons, so wait "has no effect of its own anywhere". |
| VARIANT §3.4 | "Level start ends an action": also `idclev`/warp and loading. | Every level setup and every load clears the action and sets the anchor. A digit typed in a cheat still reaches the game (as in the original), so the `2` of `idclev12` may start a weapon change on the new level. |
| VARIANT §6 | Intermission time "counts only running tics". | The level clock simply doesn't advance in waiting/halted tics, so the intermission shows running time only. |
| ch16 | Doom 1.2 line-of-sight code. | Not implemented; the 1.9 sight check is used for all versions (Freedoom never selects 1.2). |
| ch11 §7–8 | Exact OPL2 emulation. | A small two-operator FM synthesizer with GENMIDI voices, OPL-like envelopes and the volume table; MIDI files (`MThd`, Freedoom's music) are parsed into the same events, with channels 9 and 15 swapped. Sounds close, not bit-exact. |
| ch10 §0.4 / §4.5 | What closing the window does (not specified). | The program quits at once (no quit question), like the `quit` command. |
| ch10 automap | Key 0 sent to the cheat check when the automap closes during the intermission. | The UI treats the game as in a level just for that call. |
| ch10 help | Ultimate Doom and Final Doom help pages. | The table is used literally (one page; Backspace does nothing). |
| ch09 §12.1 | Low-detail shadow and player-colour columns: the spec doubles them, the original Linux code didn't. | Followed the spec. |
| ch09 §10 | Columns of multi-patch see-through textures. | Columns with offset < 3 are skipped (only differs for textures under 3 px high). |
| ch15 | A `-file` with its own `DEHACKED`. | Only the IWAD's patch is applied (spec: "the game file's"). For tests, `TS_DEH=file` applies an extra patch; it is not a game feature. |
| BUILD | Network play. | Not implemented beyond the game logic paths (`-solo-net` exists for testing); the variant is off in network games as required. |

## Limits of the testing

- There is no reference implementation here, so demo sync was judged by whether each IWAD demo plays to its end and whether the
  traced paths look like deliberate play, not by comparing with the original. A subtle desync late in a demo could go unnoticed.
- Pictures were judged by eye. The renderer was written to follow chapter 09 line by line, but no picture was compared pixel by pixel.
- The SDL window was run with the dummy video and audio drivers, and the keys and mouse were driven through the same `App` input path
  by the headless script runner. SDL's own key translation was checked by reading the code, not by injecting SDL events.
- Music was checked as rendered WAV level statistics, not by listening.

## Running the checks

```
cargo build --release
python3 tests/variant_check.py            # every VARIANT rule, prints PASS/FAIL
cargo build --release --features classic  # base engine, variant off
./target/release/doom-rs -iwad freedoom1.wad -timedemo demo1 -nowindow -drawevery 1
./target/release/doom-rs -iwad freedoom2.wad -warp 1 -nowindow -shotdir shots -script tests/scripts/t1.txt
```
