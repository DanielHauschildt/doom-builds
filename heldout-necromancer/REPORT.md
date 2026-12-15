# doom-rs: DOOM engine with the NECROMANCER override

Rust, standard library only (no crates). `cargo build --release` produces `target/release/doom-rs`.
SDL2 is loaded at run time, and only when a window is opened; headless use does not need it.

## Implemented

| Area | State |
|---|---|
| Game logic (ch 01-08, 13, 16) | complete for single player and demos |
| Override (ch 17) | complete, always on |
| DEHACKED subset (ch 15) | the IWAD's `DEHACKED` lump, applied unless `-nodeh` |
| CLI of ch 14 | `-iwad -playdemo -nodraw -statehash -statedump -maxtics -framedump -videoout`, plus `-screenblocks -detail` |
| Renderer, status bar, HUD, intermission, finale, melt (ch 09, 10) | complete |
| Sound effects (ch 11) | complete, with `-audioout <file.wav>` (11025 Hz stereo s16, 315 sample frames per video frame) |
| Window, keyboard, mouse, menus, automap, savegames, config file | implemented |
| Other options | `-skill -episode -warp -loadgame -record -timedemo -fast -respawn -nomonsters -turbo -file -config` |

Not implemented: **music playback** (music changes are tracked, nothing is synthesised), network play and chat.

A window opens only if none of `-nodraw -statehash -statedump -framedump -videoout -audioout` is given.
Settings are kept in `~/.doomrc` (or `-config <file>`). Savegames are `doomsav<n>.dsg` in the current directory.

## How it was tested

There was no reference output, so **bit-exact agreement with the reference is not confirmed**. What was checked:

- All 8 demos run to their last tic with exit code 0. Hash line counts equal the demo lengths:
  freedoom1 7117/7089/6042/3136, freedoom2 2664/5444/2743/4662.
- The hash files are byte-identical with `-nodraw` and with rendering and sound on, for all 8 demos.
  Every combination of `-screenblocks` 3-11 and `-detail` 0/1 also leaves the hashes unchanged
  (1500 tics of freedoom1 DEMO3).
- Base game: `cargo build --release --features basegame` switches off rising and the `movecount` reset. With it
  all 8 demos play sensibly: the player collects items, kills, survives and stays on the level. A desync normally
  shows as a player walking into walls, so this is good but indirect evidence. The feature is a test aid; do not
  score with it.
- Chapter 17 was compared with the code line by line twice, and a state dump shows living and dead thralls.
- `-videoout` yields one frame per hash line except the first tic of a level, and the WAV length matches the
  frame count (e.g. freedoom2 DEMO3: 2743 lines, 2 level starts, 2741 frames).
- Frames, menus, automap, intermission and finale screens were inspected by eye, not against a reference.
- `cargo test --release` (8 tests): fixed-point and angle maths, the view and light table values of ch 09, savegame
  round trip, record then replay, intermission/finale flow for 8 exits, menus and automap. The engine tests need the
  IWADs (`DOOM_IWADS`, default the spec's copy) and are skipped without. `DOOM_SHOTS=<dir>` saves their screens.
- The window loop ran only with SDL's **dummy** video and audio drivers, since this machine has no display. It has
  not been tried on a real screen, keyboard or sound card.

`tools/rundemos.sh <iwad dir> <output dir> [options]` runs the 8 demos; `tools/frames.py` makes contact sheets.

## Ambiguities and decisions

### Affecting scored output
- **First tic of a level (ch 14).** "Never displayed" is applied to *every* level start, including restarts after a
  player's death. With the override this happens in freedoom1 DEMO1 and freedoom2 DEMO3, so those have more than one
  frame less than hash lines. Nothing is drawn for that tic, so the melt starts on the next one.
- **Frame during a melt (ch 14).** "The last frame displayed" is taken as the fully revealed new screen. The melt's
  `M_Random` calls are still consumed.
- **`-audioout`.** Tics without a video frame write no samples, but the mixer still advances.
- **`-nodraw`** skips sound as ch 14 says, so `M_Random` (not hashed) differs from a drawing run.
- **Sound setup (ch 11).** 3 channels, default volume 8 of 15, panning as in §11.5.2.

### Contradictions between chapters
- **Switch list:** the retail list of ch 13 (#10) is used over ch 08 §12.1.
- **Ch 10 against ch 13/16** (idmus numbering, episode 4, intermission animations): 13 and 16 win.
- **Savegame version (ch 12 §5):** files are written with `version 109`; `version 109` and `version 110` are both read.

### Undefined behaviour in the original
- A mancubus or boss brain attack with a null target does nothing instead of crashing.
- Patches that would be drawn outside the screen are skipped.
- A player's `attacker` left over from a previous level hashes as -1.
- A donut whose outer line is one-sided is skipped.
