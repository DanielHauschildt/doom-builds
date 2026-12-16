# doom-rs: report

A Doom engine in Rust written from the specification in `/home/doombuild15/spec` alone. It uses no crates. SDL2 is
loaded at run time (`dlopen`) and only for the window, so headless runs don't need it.

    cargo build --release
    target/release/doom-rs -iwad freedoom1.wad -playdemo DEMO1 -nodraw -statehash out.txt

## Status

| Priority | Part | State |
|---|---|---|
| 1 | Game logic (ch. 01-08), demos (12), state check and all options of 14 §5, DEHACKED subset (15) | complete |
| 2 | Renderer (09), status bar, messages (10), `-framedump`, `-videoout` | complete |
| 3 | Sound effects (11), display draws with and without sound, `-audioout` | complete |
| 4 | SDL2 window, keyboard, menus, automap, intermission, finale, saved games, cheats | complete, except for the list below |

**No reference output was available.** Nothing here proves that the hashes or pictures equal the reference. The section
"Tests" says what was checked instead.

### Not implemented

- Music is selected by the rules but not played.
- Mouse, joystick, settings file, network play, `-dup`, `-left`, `-right`, the dots of `-devparm`, the ENDOOM page.
- Game versions other than 1.9 and Ultimate Doom: `-gameversion` accepts them and checks the version number of
  recordings, but their different rules (ch. 16) are not emulated; a note is printed. Chex Quest and Hacx are refused.

## Source files

`game` tics, flow, demos; `setup` maps; `mobj` objects; `user` player; `map` movement, shots, sight; `enemy` monsters;
`inter` items, damage; `pspr` weapons; `spec` sectors and lines; `render`, `video`, `display` picture; `st`, `hu`, `am`,
`wi`, `finale`, `menu` the rest of the screen; `sound`; `save`; `hash` state check; `sdl` window; `main` command line;
`checks` tests.

## Tests

1. **Independent check of the logic.** The specification changes a number of constants compared with the original game
   (step height 28, gravity, friction, pellets, damage rolls, ...). The demos were recorded with the original values, so with
   the specified ones the players don't follow the recorded course, which makes
   "does the player act sensibly" useless as a test of the default build. Therefore all changed constants are in one
   place (`pick(spec, original)` in `src/data.rs`), and the feature `vanilla` selects the original ones that I know of:
   `cargo build --release --features vanilla --target-dir /tmp/vt`. With it all 8 recordings play to their end, with
   steady fighting, kills, items and secrets and a death at or near the end. That is strong, but indirect, evidence that
   the logic is in step. **The default build uses the specified values; the feature is only for this test.** It
   doesn't cover the changed constants themselves; these were compared with the text one by one.
2. **Default build:** all 8 recordings run to the end marker without an error. Lines: freedoom1 7117, 7089, 6042, 3136;
   freedoom2 2664, 5444, 2743, 4662. The lines are the same with `-nodraw` and with `-videoout -audioout`, and there
   are always *n* - 1 pictures and as many blocks of 315 sample frames.
3. **Chapters 04 to 11, 14 and 15 were compared with the code** a second time, rule by rule. This found one error (the
   face ignored an attacker that had been removed; 04 §1.3 says that the reference stays).
4. `cargo test --release`: the calculable checks of 02 §10, 13.4, 15 §7 and part of 09 §17; a random player with all weapons for 1500 tics
   in each of the 68 maps at all view sizes; walks through all episodes and through Doom II with secret levels, intermissions and
   finales; save, load and save again (12 §7).
5. By command line: record and play back gives the same lines (one level, without input); `-maxdemo 1` gives 1010
   bytes; `-framedump` equals the picture of `-videoout`; `-gameversion 1.8` refuses the recordings.
6. Looked at: the last picture of 64 maps, title, menus, help, automap, several view sizes and both details, intermission, text screens,
   cast (`cargo test gallery -- --ignored` writes them to `/tmp/doom-rs-test`).
7. The window was only run with SDL's dummy drivers, for some seconds. It was **not** tried on a real screen, with a real
   keyboard or with real sound output.

Two limits of the original can be reached with the Freedoom maps, and are fatal errors as specified: 128 surfaces (seen
once in about 100 000 pictures of the random player, MAP08), and the size of a saved game (MAP15 is too large).

## Contradictions and ambiguities in the specification

Rule texts were preferred to check lists and summaries.

| Section | Problem | Decision |
|---|---|---|
| 04 §4.1 and §11 | friction is `0xE600`, the check values in §11 follow from `0xE800` | `0xE600` |
| 04 §4.2 and §11 | gravity is 1.5 per tic (3 at first), §11 lists speeds of −2, −3, −4 | 1.5 and 3 |
| 04 §4.2 | gravity is changed, the limit of −8 for a hard landing is not | −8, as written |
| 05 §4.1 | step up 28, but drop for monsters 24; 04 §10 also says 24 | both as written |
| 06 §6.2 and §12 | shotgun guy (4 bullets) and spider mastermind (3) share the action `shotgun guy shot` | decided by the type of the object |
| 05 §3.2, 15 §2 | infighting by a patch is mentioned, but the block `Misc` is to be skipped | never switched on |
| 14 §3 | "red card" etc. name values, but the JSON layout of `-statedump` isn't given | one object per player, object, sector..., with numbered keys for lists |
| 05 §0.2, §3.3 | a check within a check can leave the count of touched lines at −1 before a line is added | can't happen, because such a check always ends as "blocked" before any line |
