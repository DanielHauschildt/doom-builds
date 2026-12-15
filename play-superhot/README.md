# DOOM with Superhot rules, playable

Time runs at 1/8 speed while you stand still. Walking, sidestepping, shooting, using and changing weapons run it at full speed; turning does not.

Start: `./play.sh` (needs Rust and SDL2; on a Mac `brew install rust sdl2`). Pick a level: `./play.sh -warp 1 3 -skill 4`.

| Keys | Action |
|---|---|
| WASD or arrows | walk, sidestep (arrows left/right turn) |
| Mouse | turn, left button fires |
| F or Ctrl | fire |
| E or Space | open doors, use switches |
| Shift | run |
| 1-8 | weapons |
| Tab | map |
| Esc | menu, releases the mouse |

There is no music. Not a scored build: a copy of `builds/heldout-superhot` with the two spec v3 fixes, plus mouse and WASD in `src/window.rs`.
Game data: Freedoom, see COPYING.txt.
