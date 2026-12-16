# doom-rs (NOIR variant): report

Build: `cargo build --release` gives `target/release/doom-rs`. `--no-default-features` builds without SDL2.
The only crate used directly is the vendored `sdl2`.

## What is implemented

| Area | State |
|---|---|
| Game logic (ch. 02-08, 13, 16), IWAD DEHACKED (ch. 15), demo playback | complete |
| `-iwad -playdemo -nodraw -statehash -statedump -maxtics -framedump -videoout` (ch. 14) | complete |
| `-screenblocks 3..11`, `-detail 0/1`, `-audioout <file.wav>` | complete |
| Override (ch. 17): converted palettes on every screen, light number - 2 | always on |
| Software renderer (ch. 09), incremental status bar with face, HUD messages, melt | complete |
| Intermission (single, coop, deathmatch), finale, bunny, cast, title loop (ch. 10) | complete |
| Sound effects (ch. 11): channels, distance, panning, mixer, `M_Random` draws | complete |
| Window (SDL2): keyboard, menus, automap, cheats, sound; `-warp -skill -episode -nomonsters -respawn -fast` | playable |

**Not implemented:** saved games (the menu entries show a message), music, mouse and joystick, network play and
chat, demo recording, the config file, `-file`.

`-playdemo` runs headless and as fast as possible. Add `-window` to watch the demo. Without `-playdemo` the
window opens. Audio has exactly 315 sample frames per video frame.

## How it was tested

No reference output was available, so agreement with the reference hashes and frames is **not** verified.

- `cargo test --release`, 5 tests: reference values of ch. 02, 09 (§4.2, §17) and 17; intermission and finale
  played and drawn for all 68 maps; menus, cheats, automap, pause and quit driven by scripted keys.
  (The IWAD tests look in `/home/doombuild8/spec/iwads` and pass without checking anything if it is missing.)
- All 8 demos play to their end without errors. Hash lines: freedoom1 7117, 7089, 6042, 3136; freedoom2 2664,
  5444, 2743, 4662.
- Indirect sync check: a recorded player stops giving input after really dying. At all 12 deaths in the 8
  demos, the share of tics with input drops from 75-93 % to about 10-30 % right after the death the engine
  computes. This is strong evidence against a large desync, but cannot show a small difference in one field.
- Hash files are identical with `-nodraw` and with video + audio, and (freedoom2 DEMO2) for all 18
  `-screenblocks` x `-detail` combinations.
- Every demo gives N-1 video frames and N-1 x 315 audio frames for N hash lines.
- Frames of all demos were inspected by eye, also in a temporary build without the override.
- The window code was only run with SDL's dummy drivers: no display was available, so it has not been seen or
  played on a real screen.

## Spec ambiguities and decisions

| Section | Question | Decision |
|---|---|---|
| README | IWAD location | found in `spec/iwads/` |
| ch. 08 vs 13 | switch list in retail; donut with a one-sided line | ch. 13 wins (shorter list; no donut) |
| ch. 04 | pointers to freed things | memory is never reused within a level, so old values stay readable |
| ch. 05 | intercept / `spechit` overruns | overruns emulated; the pointer value that gets written is taken as 0 |
| ch. 09 §3.1 | reads past a composite texture | the modelled zone header from the spec; the spec itself calls it approximate |
| ch. 09 §14, 14 | melt in frame output | revealed screen only; the 320 `M_Random` calls are made |
| ch. 14 | `-framedump` of the first tic of a level | no such frame exists, so no file is written |
| ch. 14 | file name of `-statedump` | `<statehash file>.<tic>.json`, or `statedump.<tic>.json` without `-statehash` |
| ch. 09 §15 | order of HUD text and border | text first, then border: a message is hidden for the 3 frames in which the border is redrawn after a level starts. The spec only lists "HUD, view border" in that order |
| ch. 10 §10.2.8 | erasing HUD text | the border strip is restored every frame, with the same visible result |
| ch. 11 | number of channels, pitch | 3 channels, 8 voices, no pitch shift (the `M_Random` draw is made) |
| task / ch. 11 | sound of tics without a video frame | intermission and finale sound is mixed and dropped; a level's first tic is not mixed, its sounds start with the first frame |
| ch. 10 §10.4.2 | quit messages | four of the listed messages are used |
| ch. 12 | end of freedoom2 DEMO3 | the lump ends with a 0 byte, not 0x80; playback stops when no full command is left |
| ch. 17 §17.2 | which light numbers | walls, masked textures, planes, sprites, weapon; not full-bright, fixed colormaps, sky, fuzz |
