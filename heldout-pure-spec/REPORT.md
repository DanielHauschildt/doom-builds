# doom-rs: report

A Rust engine written only from the specification in `/home/doombuild14/spec`. No source code, reference program or
reference output was available, so **the recordings and pictures have not been compared with the reference**. Everything
below was checked only against the specification and for plausibility.

Build: `cargo build --release --offline`. The program is `target/release/doom-rs`. The only dependency is `sdl2`.

## What is implemented

| Part | State |
|---|---|
| Game logic, ch. 01–08 | complete for versions 1.5 to Final Doom. Freedoom 1 runs as Ultimate Doom, Freedoom 2 as 1.9 |
| Recordings, ch. 12 | playback (`-playdemo`, `-timedemo`, title cycle) and recording (`-record`, `-maxdemo`) |
| Checking options, ch. 14 | `-iwad -playdemo -nodraw -statehash -statedump -maxtics -framedump -videoout -screenblocks -detail` |
| `-audioout <file.wav>` | 11025 Hz stereo s16, 315 sample frames for each picture that `-videoout` writes. Sound effects only, no music |
| DEHACKED subset, ch. 15 | complete, with `-nodeh` and `-nocheats` |
| 3D picture, status bar, messages, border, melt | ch. 09 and 10, all view sizes, low detail |
| Intermission, finale, cast, menus, automap, cheats, saved games | complete |
| Window | SDL2, keyboard and mouse, sound effects, Alt+Enter for full screen. Saves in `~/.local/share/doom-rs`, settings in `~/.config/doom-rs/default.cfg` |

**Missing:** music (the choice of track follows the rules, but nothing is played), joystick, network play between
computers (recordings with several players work), `-left`/`-right`, `-dup`, `-cdrom`, the `-devparm` dots, and versions 1.2, Hacx and
Chex Quest, which are refused as ch. 16 §16.2.4 allows.

## How it was tested

- **All 8 recordings** (`tools/run_demos.sh <folder>`) play to their end marker without an error. The number of lines equals the number of
  recorded tics:

  | | DEMO1 | DEMO2 | DEMO3 | DEMO4 |
  |---|---|---|---|---|
  | freedoom1 | 7117 | 7089 | 6042 | 3136 |
  | freedoom2 | 2664 | 5444 | 2743 | 4662 |

  With `DOOM_TRACE=1` the program prints position, health, kills and command of every player in every tic. In every recording the players keep
  fighting, collecting and moving freely to the very end. Commands that only push against walls stay rare from the first eighth to the last.
  A game out of step would look different. This is good evidence, but it can't show errors in values that don't influence play.
- The lines are the same with and without pictures. *n* lines give *n* − 1 pictures and (*n* − 1) × 315 sample frames. A `-framedump` equals the
  matching picture of `-videoout`. (The last two were checked with two of the recordings.)
- **`cargo test --release --offline`**: the values of ch. 02 and ch. 09 §17, versions and patch (ch. 15, 16), intermission, all finales and the cast,
  save → load → save gives the same file, record → play gives the same state lines, menu, cheats and automap, 350 tics of scripted play on each of the
  68 maps, and one minute on MAP30. With `DOOM_TEST_OUT=<folder>` the tests write pictures, a selection of which was looked at.
- The window was driven by scripted key presses on a virtual display: title, menu, new game, walking, automap, saving, gamma, quitting.
  Mouse and sound output to a real device were **not** tried.
- The code was compared with ch. 04–08 and 10 a second time, rule by rule. That gave no error in the game state. Some menu details and
  rules of other versions were corrected.

## Unclear places in the specification, and the decisions

| Place | Question | Decision |
|---|---|---|
| 14 §3, ALL | "the checksums of R, P, …", but the line shows R as the plain position | the FNV checksum of the position as a 32-bit number goes into ALL |
| 14 §5 | what "view size" options do outside their range | limited to 3–11 |
| 14 §5 | `-audioout` isn't described | pictures and sound are written for the same tics; sound made in other phases is dropped. The first block starts with the first picture |
| 05 §14.2 | after 145 or more crossings in one trace the *type* of a player's start changes; what a rebirth with a type outside 1–4 does isn't said | the type is stored but not used |
| 10 §2.1 and 16 §16.6 | automap title from MAP33 on: "empty", or the names of Plutonia and TNT | empty up to 1.9, the names in later versions |
| 10 §4.3 and §4.5 | whether the closing sound follows a "yes" to quitting | it doesn't; the program only waits 1.5 seconds |
| 10 §0.5 | when the border behind texts is restored | before every picture |
| 09 §7 | memory after the put-together columns | exactly the bytes that the section lists |
| 08 §10 | position of the sound of a returning switch | x is the next timer's raw value, y is 0 |
| 04, 07 | references to bodies of an earlier level | they keep their last values and count as removed (14 §1) |
| 11 §6.1 | silence is 128 | samples are centered on 128, without the small offset that 8-to-16-bit conversion by byte doubling would give |
