# DOOM in hand-written WebAssembly text – report

All engine logic is WAT in `src/*.wat` (about 7,200 lines). `build.py` concatenates the files, substitutes
named constants (`src/const.txt`) and turns `data/*.json` into data segments, then runs `wat2wasm`.
The result, `doom.wasm`, is included. `doom-wat` is the Node host (no packages): files, command line, bytes in and out.

    python3 build.py                                       # rebuild doom.wasm
    ./doom-wat -iwad freedoom1.wad -playdemo DEMO1 -nodraw -statehash out.txt
    ./doom-wat -iwad freedoom2.wad -playdemo DEMO1 -videoout v.rgb -audioout a.wav

**Main limit of the testing:** there are no reference hashes, frames or sounds in this sandbox. The self-checks below
all pass, but I could not confirm a tic-by-tic, pixel or sample match with the original.

## What is implemented

| Priority | State |
|---|---|
| 1. Game logic, demos, state hash, DEHACKED subset | complete |
| 2. Renderer, status bar, HUD, `-framedump`, `-videoout` | complete; also wipe, intermission, finale, cast call |
| 3. Sound effects, `-audioout` | complete (3 channels by default, pitch shift off) |
| 4. Browser page, menus, automap | working, with the gaps below |

Options: `-iwad -file -playdemo -nodraw -statehash -statedump -maxtics -framedump -videoout -audioout -screenblocks
-detail -gameversion -nodeh`, plus `-skill -warp -nomonsters -fast -respawn -deathmatch -altdeath`.

**Not implemented:** saving and loading games (the menu items only play a sound), music (tracks are selected, not
synthesised), multiplayer chat and networking, the `idmypos` cheat, the per-game quit messages (one generic message).

**Browser page:** serve this directory with any static web server (e.g. `python3 -m http.server`) and open `web/index.html`.
Pick an IWAD with the file button, or use `?iwad=<url>`.

## How it was tested

Final build, all run:

- `t.sh`: all 8 demos play to their end marker, with the line counts of spec 13 §13.2
  (7117, 7089, 6042, 3136 / 2664, 5444, 2743, 4662). Each takes 0.7–2.7 s.
- `t_draw.sh`: for all 8, the hash file with rendering and audio on is byte-identical to `-nodraw`; there are exactly N−1
  video frames, and exactly 315 audio sample frames per video frame.
- `node test/tables.js`: renderer tables against the reference values in the spec. `wasm-validate` passes.
- `node test/web.js <iwad> <dir>`: runs the page in headless Chrome and takes screenshots. Title, menu, new game, moving,
  firing and automap worked, the audio context was running, and there were no exceptions. The sandbox refuses
  local TCP connections, so the script answers the page's requests itself; a real web server was **not** tested.

Run earlier in development:

- `test/play.js`: scripted interactive session (menus, automap, cheats, pause, gamma), checked by eye.
- `-statedump` gives valid JSON with the fields of spec 14; `-maxtics 501` gives 501 lines; a demo passed as a file
  hashes the same as the lump; a missing demo is an error with exit code 1.

Sensitivity checks (a deliberate change must alter the hashes, which shows that the demos exercise the rule):

- Lost-soul rule removed: first difference at tic 5098; stair-crush rule removed: 5177. Both as the spec says.
- `numspechit` left at 0 instead of −1: all 8 demos differ within the first 29 lines.
- `-nodeh`: freedoom2 DEMO1–4 differ from gametic 418, 473, 478, 1474 (see the first item below).

By eye only: sample frames from all 8 demos, `screenblocks` 6 and 11, low detail, intermission, finale and cast screens.
Not looked at: netgame and deathmatch intermissions. The WAV files are not silent but I have not listened to them; peaks
reach the 16-bit limits, so loud moments may clip.

## Ambiguities and contradictions in the spec, and decisions

1. **15, Verification:** it says `-nodeh` diverges "at the first super-shotgun shot". It diverges earlier: the lump
   also sets `frame` of state 185 and others to 32773, and `frame` is hashed, so the first difference is a monster
   in its attack frame (in all 4 freedoom2 demos the only differing field is that `frame`, 5 against 32773, while
   the player still holds the shotgun). I follow the rules as written; the chapter's own check
   `states[185].frame == 32773` holds.
2. **14, hash line:** the example line suggests another starting `gametic`. I start at 0, so each line has
   `leveltime = gametic + 1` on a demo's level.
3. **14, first tic of a level:** it is never displayed. I therefore take the screen melt's 320 `M_Random` calls after the
   second tic, when the first frame is drawn. These do not affect `P_Random`.
4. **14, gamma:** `-framedump` and `-videoout` use gamma level 0 masked with `0xFC`, as written.
5. **09 §3.1, reads past a texture column:** modelled on raw bytes. Past the end of a lump reads give 0; after a
   composite they give modelled memory-block header bytes. Those bytes are the least certain pixels.
6. **11 §11.8, mixing:** I follow the spec's mixer and its one-at-a-time sounds, not the behaviour of the DOS
   sound library. Defaults: 3 channels, no pitch shift.
7. **12, demo save-game button:** the action is processed, but no file is written.
8. **Version 1.2 line of sight:** not needed by these IWADs, not implemented.
