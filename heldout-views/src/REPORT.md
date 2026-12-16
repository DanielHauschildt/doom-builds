# doom-rs: report

A Rust engine for the game in `spec/` (chapters 00 to 16, with chapter 17 on top).

There was no reference to compare with. Nothing here proves that state lines or pictures equal the reference; "How it was tested"
says what was checked instead.

## Building and starting

    cargo build --offline --release                          # with the SDL2 window (needs the system's SDL2 library)
    cargo build --offline --release --no-default-features    # only the checks of chapter 14, no SDL2
    target/release/doom-rs -iwad freedoom1.wad [-view 0..3]

| Part | Contents |
|---|---|
| `crates/core` | the game: rules, input to commands, recordings, saved games, menus, sound choice and mixing. No window, no files |
| `crates/render` | the drawing of all four views, status bar, menus, automap, pages. Gives color numbers and a palette. No window |
| `src` | the program: command line, files, checks (`check.rs`), window (`window.rs`, the only file that uses SDL2) |
| `tools` | table generator, pictures to PNG, contact sheets of recordings, scripted playing |

Only `sdl2` is used from the vendored crates. Core and render use nothing but Rust's standard library, so they should also build
for a browser. That was not tried.

Options of my own: `-bench` (time per picture), `-zoom 0..2` (start size of views 2 and 3), `-width`, `-height`, `-fullscreen`,
`-nosound`, `-screenblocks`, `-detail`. Alt+Enter switches full screen. Mouse wheel = mouse buttons 5 and 6, bound to nothing at first.

## What is implemented

1. **Game and checks**: all rules of chapters 02 to 08, 12, 14 and 16, the DEHACKED subset of chapter 15, and all options of
   chapter 14.
2. **View 0**: renderer with the original mistakes, bar, automap, menus, intermission, finale with the cast, melt.
3. **Views 1 to 3** with everything in chapter 17.
4. **Window**: keyboard, mouse, controls of views 2 and 3, menus, map, saving, pictures of the screen, ENDOOM text on the terminal.
5. **Sound effects**: in the window and with `-audioout`.

**Not implemented**

- Music isn't played. Which piece should play is tracked.
- Playing over a network. `-solo-net` and recordings with several players work.
- Joystick.

## How it was tested

| Check | Result |
|---|---|
| 8 built-in demos to their end | no errors. The players fight sensibly, and in each one a player lies dead at the last tic, which is a good sign that they stay in step. It is no proof |
| State lines with drawing in views 0, 1, 2, 3, against `-nodraw` | identical, 32 of 32 |
| View 0 at several sizes and both details, all demos | no errors, same state lines |
| Code read against the spec by three separate reviews (AI agents without my notes) | nothing found that changes state, draws or pictures of the demos; smaller findings fixed |
| Recording with random keys and mouse in views 0 to 3, also `-dup 2`, then playing back | the same state lines (`cargo test`) |
| Saving and loading | the loaded game matches the saved one in things, ammunition and health (`cargo test`). Not compared state line by state line |
| Mouse on a monster while walking, views 2 and 3 | the player keeps looking at it (`cargo test`) |
| `-videoout`, `-audioout` | one picture per tic from the second on; exactly 315 sample frames for each |
| Window in Xvfb with scripted keys and mouse | title, menus, new game, shooting, map, all views, zoom, save, load, cheats, pause, help, quit |
| Contact sheets of views 1 to 3 | looked at by me: doors, stairs, outdoors, narrow corridors, fights, dark rooms, deaths, three zoom sizes |

Not tested: a real sound device, a real mouse and screen, full screen, and the feel of playing by hand. Nobody has played it yet.

The tests need the game files in `/home/doombuild16/spec/iwads` or the folder in `DOOM_IWADS`. Without them they pass without testing.

## Speed

Pictures per second, one thread, on the 96-core build machine. Each value is the average over 1500 tics of one demo; lowest and
highest of four demos. Single slow pictures were not measured.

| View | half | normal | one and a half |
|---|---|---|---|
| 0 | | 7900 to 9900 | |
| 1 | | 400 to 430 | |
| 2 | 250 to 280 | 250 to 300 | 230 to 300 |
| 3 | 280 to 510 | 300 to 360 | 300 to 320 |

## Where the spec is open or unclear

| Section | Question | Decision |
|---|---|---|
| 05 §14.2 | overflow at the own start of a player | the changed type of the start is ignored |
| 06 | cube spitter: target with no distance or speed to divide by | the result is 0 |
| 06 | arch-vile's fire without a target of its own | does nothing |
| 03 | numbers of lines and sides above 32767 | read as positive |
| 09 §7 | texture columns after the end | zeros, as the section proposes |
| 12 | a name with `~` after `-file` should be read again at level starts | read once |
| 16 | names of the Chex Quest levels | not in the spec, the usual ones are shown |
| 17 §17.3 | textures lower than 128 show stray colors in chapter 09 | in views 1 to 3 they repeat by their own height |
| 17 §17.3 | mark when the shot ends in the sky | no mark |
| 17 §17.3 | "24 to 48 units from the body's center" | measured on the map, without the height |
| 17 §17.4 | zoom and view keys: is there a sound? | none |
| 17 §17.4 | squares where a thin piece of a sector holds none of the 9 points | known together with the nearest points of the same sector, so no holes appear along slanted walls |
| 17 §17.4 | points exactly on a wall | belong to the side east or north of it |
| 17 §17.4 | "living object that can be shot" | flag shootable and health above 0, so barrels count |
| 17 §17.4 | does the view key end aiming with the mouse? | no, only the fire key does |
| 17 §17.6 | base brightness of the map's lines | light table 0, as their use is orientation |
| 17 §17.6 | which lines are doors with a key | closed lines with one of the key specials (26, 27, 28, 32, 33, 34, 99, 133 to 137) |
