# Ironwad

Ironwad is a from-scratch Rust engine that plays the Freedoom IWADs the way
the DOS v1.9 executable plays its game data: same game logic, the same demo
format, and the same software-rendered look.

* `freedoom1.wad` plays as an Ultimate (4-episode) game, `freedoom2.wad` as a
  32-map commercial game. The `DEHACKED` lump inside each IWAD is applied at
  startup.
* Demos (`-playdemo`, `-timedemo`, `-record`) use the v1.9 demo format.

## Building

    cargo build --release        # needs the SDL2 development libraries

## Running

    target/release/doom-rs -iwad freedoom1.wad                 # title loop, menu, play
    target/release/doom-rs -iwad freedoom2.wad -warp 7 -skill 4
    target/release/doom-rs -iwad freedoom1.wad -playdemo demo2  # IWAD lump or file.lmp
    target/release/doom-rs -iwad freedoom1.wad -timedemo demo1 -nodraw
    target/release/doom-rs -iwad freedoom2.wad -record mydemo -warp 1

Other options: `-skill n` (1-5), `-episode n`, `-warp e m` / `-warp m`, `-fast`,
`-respawn`, `-nomonsters`, `-file pwad...`, `-deh file`, `-nosound`,
`-screenblocks n` (3-11, default 10), `-maxdemo kb`.

Testing options: `-shotdir DIR [-shotevery N] [-montage]` (run headless and
write PNG frames, or 4x4 contact sheets, every N tics); `-maxtics N` (stop
after N tics and print the game state); `-quiet`.

## Controls

Arrow keys move and turn (`W`/`S` and `A`/`D` also work); `,` and `.` strafe;
Alt + arrows strafes; Shift runs; Ctrl fires; Space or `E` uses; `1`-`7`
switch weapons; Tab opens the automap (`F` toggles follow, `G` the grid, `M`
adds a mark, `C` clears marks, `+`/`-` zoom); Esc opens the menu; Pause
pauses the game; F10 quits; `+`/`-` change the view size.
