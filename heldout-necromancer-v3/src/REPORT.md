# doom-rs: report

DOOM engine in Rust for the spec in `/home/doombuild12/spec`: chapters 00-16 plus the chapter 17 override, which is always on.
Build with `cargo build --release`. The only dependency is the vendored `sdl2` 0.37; `--no-default-features` builds a headless binary without SDL.

**No reference hashes or frames were available.** The results below are self-checks. They do not prove that the hashes
or pixels match the reference.

## Implemented

| Priority | State |
|---|---|
| 1. Game logic, override, demos | Complete: all of ch01-08, 12, 13, 16, 17; DEHACKED subset (ch15); `-iwad -playdemo -nodraw -statehash -statedump -maxtics` |
| 2. Renderer, status bar, HUD | Complete: `-framedump -videoout`, `-screenblocks N`, `-detail 0/1` |
| 3. Sound effects | Complete: 3 game channels with the M_Random calls in the sound-start path, mixed in software; `-audioout` with 315 sample frames per video frame |
| 4. Playable game | SDL2 window with keyboard and optional mouse, sound effects, menus, save/load, automap, cheats, intermission, finale, cast call, melt |

Extra options: `-warp`, `-skill`, `-fast`, `-respawn`, `-nomonsters`, `-gameversion`, `-nodeh`, `-scale N`, `-mouse`.
With `-nodraw`, `-statehash`, `-statedump`, `-framedump`, `-videoout` or `-audioout` the engine runs headless.
`-statedump T` writes `<hashfile>.<T>.json`.

### Not implemented or limited
- **Music is not synthesised.** The current track is tracked, but nothing is played and `-audioout` has effects only.
- No network play or chat. Multi-player demo logic is present but was not tested (all 8 demos are single-player).
- The window was run only under SDL's dummy video and audio drivers, never on a real display. Expect possible rough edges there.
- Quit confirmation uses 7 neutral messages instead of the full list.

## Testing

Final build, all 8 demos (`tools/rundemos.sh`), no errors:

| Demo | Hash lines | ALL on last line | | Demo | Hash lines | ALL on last line |
|---|---|---|---|---|---|---|
| f1 DEMO1 | 7117 | 790e608f | | f2 DEMO1 | 2664 | c370f79e |
| f1 DEMO2 | 7089 | 28699190 | | f2 DEMO2 | 5444 | e22f0726 |
| f1 DEMO3 | 6042 | d3aaa85b | | f2 DEMO3 | 2743 | 62acbfc7 |
| f1 DEMO4 | 3136 | 21eb3a67 | | f2 DEMO4 | 4662 | 998fa0bc |

- **Base game sync (strongest evidence).** `--features base-game` compiles the override out. In that build all 8 recordings
  play sensibly to the end, and the recorded input goes quiet when the simulated player is dead. This is indirect:
  small errors that do not affect the player would not show. It is a test aid only; never score that build.
- **Override.** Checked against section 17.7 with state dumps: thralls appear, no corpse rises before movecount 175, dead thralls stay down.
- **Rendering does not change state.** Hash files are identical with `-nodraw` and with video/audio output. Also identical for
  all 9 view sizes x 2 detail levels on DEMO3 of both IWADs (first 2600 tics).
- **Output formats.** Video frames = hash lines - 1 (14: first tic is never displayed). WAV length = 315 x frames.
  `-framedump` equals the matching video frame at the two tics compared (500 and 1200).
- **Pictures** were checked by eye only, on contact sheets (`tools/sheet.py`).
- **Robustness.** Every map of both IWADs ran 3000 tics on high skill without a panic.
- **Unit and scripted tests.** `cargo test --release`: 7 pass (FNV, ch02 maths values, view tables, ch15 DEHACKED values, and scripted
  menu/automap/cheat/intermission/finale/cast/save-load runs).
- **Re-reading.** Code compared again with the spec text for ch04 (physics, spawning), 05, 06, 07, 08, 09, 10 (status bar, HUD), 11,
  16.4-16.5 and 17. The last pass (04, 05, 07) found nothing to change.

## Ambiguities and contradictions, with the decision taken

Rule used: ch17 over ch13/ch16 over ch01-12.

| Section | Issue | Decision |
|---|---|---|
| 13 #10 / 08 12.1 | Switch list episode limit for the retail version differs | 2, per ch13 |
| 13 #11 / 01 7.2 | When the Doom II sky texture is chosen | Only in G_InitNew, per ch13 |
| 13 #23 / 08 | Donut special on a one-sided ring | No-op |
| 13 #24 / 06 | Brain spit with no targets | No-op |
| 08 16.14 | Manual door used on a sector whose active thinker is not a door | Field aliasing reproduced as described |
| 05 | Intercept overrun writes a pointer whose value depends on the original memory layout | Constant fake address 0x01C09C98 |
| 05 | Path traversal started inside another traversal | Inner one uses its own intercept list |
| 04 | Map things with type <= 0 | Ignored |
| 04 / 07 | Stale `player.attacker` across levels | Cleared on level load |
| 17 | Which flags decide "is a thrall" at death | The flags at the moment of death |
| 17 | Kill credit when a thrall kills a monster | Counted for player 1 in single player, as for other monster-on-monster kills |
| 09 3.1 | Reads past a composite texture's column | Modelled as described; bytes from neighbouring memory are an approximation |
| 09 | Patches that go outside the screen | Skipped |
| 11 5.2 | Mixer details | Spec pan law, 3 audible channels, menu volume 8 x 8 = 64, no pitch shift |
| 11 / 14 | Audio during intermission and finale | None, so the WAV stays in sync with the video |
| 12 | freedoom2 DEMO3 has data after its end marker | Stops at the 0x80 marker (record 2743); the rest is a source-port footer |

The intercept-overrun address, the composite-texture overread and the thrall rules are the places where a reference could
most plausibly differ from this engine.
