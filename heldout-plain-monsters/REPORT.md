# doom-rs: report

Rust engine written only from `/home/doombuild13/spec`. No reference output was available, so
**sync with the reference is not proven**; what was checked is listed below.

    cargo build --release                         # with SDL2 window
    cargo build --release --no-default-features   # headless only, no dependencies
    target/release/doom-rs -iwad freedoom1.wad -playdemo demo1 -nodraw -statehash out.txt

`-help` lists all options.

## Implemented

1. **Game logic and headless playback**: ch 01-08, 12-16, DEHACKED subset of ch 15 (applied
   automatically for Freedoom IWADs), and `-iwad -playdemo -nodraw -statehash -statedump -maxtics
   -framedump -videoout`. `-gameversion` is accepted; 1.9 and Ultimate are the tested targets.
2. **Renderer, status bar, HUD**: ch 09/10, all view sizes and both detail levels
   (`-screenblocks`, `-detail`), also wipe, intermission, finales, automap and menus.
3. **Sound effects**: ch 11, `-audioout` with 315 sample frames per video frame. The `M_Random`
   calls of the sound-start path also happen with `-nodraw`.
4. **SDL2 window** with keyboard and sound, save/load, demo recording, attract loop.

**Not implemented:** music playback (the current song is only tracked), mouse and joystick, network
play and chat, screenshots.

## How it was tested

| Check | Result |
|---|---|
| 8 built-in demos run to their end marker | yes: 7117, 7089, 6042, 3136 tics (freedoom1), 2664, 5444, 2743, 4662 (freedoom2) |
| Hashes with rendering equal those with `-nodraw` | all 8 (`tools/selfcheck.sh <iwad dir>`) |
| Frames = hash lines - 1, audio = 315 x frames | all 8 |
| Deaths against recorded input | in all 8 demos a player dies here, and that player's recorded commands stop 15-71 tics later. A desynced run would not line up like this. |
| Record, then play back | identical hashes, also across level exit + intermission |
| View sizes 3, 5, 7, 8, 10, 11 in both details | hashes unchanged, one frame of each inspected by eye |
| Spec unit values | `cargo test`: ch 02 verification, ch 09 reference values |
| Data tables | compared with `data/*.json` by script |
| Menus, help, save/load, automap, cheats, pause, intermission, E1/E3/MAP06/MAP30 endings | driven by scripted keys (`-keys`, `tools/keys.py`, `tools/exit_map.py`), screens inspected by eye |
| Window | only run with SDL's dummy video/audio drivers: **never seen or played on a real display** |
| Second reading against the spec | two independent reviews (by AI agents) of game logic and of rendering/UI/sound |

The reviews found two deviations, both fixed: singleton sounds (e.g. `stnmov`) could overlap
themselves (audio only), and the v1.2 sight check was missing (no effect on the Freedoom IWADs).

Checked by reading only: invulnerability and light-amp rendering, which no built-in demo shows.

## Where to look first if a hash differs

Ch 14 hashes a reference to a *removed* mobj as -1, and the engine does so. A C reference that
follows a stale pointer into reused memory could print something else. In the demos such references
exist only here:

| Demo | Field | Tics |
|---|---|---|
| freedoom1 DEMO2 | player 0 attacker (P) | 1306-1840 |
| freedoom1 DEMO4 | player 2 attacker (P) | 2660-3135 |
| freedoom2 DEMO4 | arch-vile tracer (M) | 4271-4661 |

## Ambiguities and contradictions in the spec

| Section | Issue | Decision |
|---|---|---|
| ch 12 §4 / §5 | save version string "109" (DOS) or "110" | 109, like the demo version |
| ch 08 §17 / ch 13 | episode 2 switches in Ultimate left open | ch 13 wins; affects textures and sounds only |
| ch 09 §12.4 | bytes before a translated post "are 0", but Freedoom's pad bytes are not | 0 as specified; no frame of the five multiplayer demos depends on it |
| ch 09 §3.1 | reads past a composite texture depend on the heap | the spec's approximation (ch 13.2 accepts the difference) |
| ch 09 §8.2 | `pixhigh`/`pixlow` can stay stale | modelled as globals; no demo frame changes |
| ch 11 §11.1 | 3 sound channels; Chocolate Doom, as far as I remember, uses 8 | 3; affects audio only |
| ch 14 | not said whether sounds update after the undisplayed first tic | no update, no audio for it |
| ch 10 §10.2.2 | `HU_Erase` counters not given | 4-frame refresh counter |
| ch 10 §10.2 / §10.6 | TNT/Plutonia names and texts exist but are "not selected" | not selected |
| ch 10 | the DOS quit message lists are not in the spec | generic text |
| ch 06 §6.6 | `A_Fire` with a tracer but no target | fire moves without a sight check; only possible after loading a game |
| ch 05 | nested or undefined pointer values in the intercepts overrun | only the line pointer value is modelled; no demo overruns |

## Additions beyond the spec

`-keys <file>` (scripted input), `-allstates` (frames outside levels too), `-headless`; `-maxtics`
ends and saves a headless recording.
