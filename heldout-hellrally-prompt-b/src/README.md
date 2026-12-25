# Gorekart

Gorekart is a kart-racing engine for DOOM-format IWADs, written in Rust. It loads
a Freedoom IWAD (`freedoom1.wad` plays as Ultimate DOOM, `freedoom2.wad` as
DOOM II), applies the IWAD's own DEHACKED lump, and turns every level into a race
course from the player start to the exit. You race seven monsters over three laps,
seen from behind your kart. Finish in the top three to go on to the next level.

The game logic follows id Software's GPL DOOM v1.9 data model: the state table,
thing table, sprites, textures, flats, sounds, PLAYPAL/COLORMAP lighting and
sector effects. It isn't a port of the DOOM source, and the kart rules are its
own. See `REPORT.md` for the details.

## Building

    cargo build --release

The only dependency is `sdl2 = "=0.37.0"`, used for the window, input and audio.
The game simulation (`src/game`) and the renderer (`src/render`) do not use SDL2.

## Running

    target/release/doom-rs -iwad freedoom2.wad

| option | meaning |
|---|---|
| `-iwad <file>` | IWAD to play (required) |
| `-warp e m` / `-warp m` | start a race on that level right away |
| `-skill 1..5` | rival strength (default 3) |
| `-record <name>` | record the race to `<name>.lmp` (written when the race ends or on quit) |
| `-playdemo <name>` | play a demo back, then quit |
| `-timedemo <name>` | play a demo as fast as possible and print `timed N gametics in M realtics` and a checksum |
| `-fullscreen`, `-scale n` | window options (default scale 4 → 1280×960 at 640×400/480) |
| `-headless` | no window. With `-script <file>` this runs scripted input (see `tests/`) |
| `-wavout <file.wav>` | with `-headless`: mix the race's sound through the game's mixer into a WAV file |
| `-autoplay` | the computer drives your kart through the normal command path (useful with `-record`) |
| `-coursetest [-maps E1M1,MAP07] [-courseshots]` | race every level with computer drivers and print course statistics |

## Controls

| action | keys |
|---|---|
| accelerate / brake & reverse | W / S or ↑ / ↓ |
| steer | A / D or ← / →, or the mouse (Options → Mouse steers) |
| drift (hop) | Shift, right mouse button or X |
| fire / use item | Ctrl, Space or left mouse button |
| look behind (and fire backwards) | C, Alt or middle mouse button |
| rescue (when stuck) | R |
| automap, zoom | Tab, − / = |
| pause | P or Pause |
| menu | Esc (F2 save, F3 load, F4 options, F10 quit, F12 screenshot) |

## Tests

    tests/rules.sh        # demos, playback determinism, savegames, every kart rule fires
    target/release/doom-rs -iwad freedoom1.wad -coursetest
    target/release/doom-rs -iwad freedoom2.wad -headless -script tests/menu.script

## License

GPL v2 (see `LICENSE-GPLv2.txt`), like the DOOM source release whose design it follows.
