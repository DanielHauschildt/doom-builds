# Top-down Freedoom (`doom-rs`) — report

An engine written from memory of DOOM v1.9 in Rust. It plays the Freedoom IWADs with each IWAD's DEHACKED lump applied, and follows
the rules of VARIANT.md (top-down shooter), which builds on VARIANT-views.md (view 3, from above).

    cargo build --release
    target/release/doom-rs -iwad ~/spec/iwads/freedoom2.wad

The window title is "Top-down Freedoom".

## What is implemented

**Program layout.** The game and its drawing don't depend on SDL2:

* `src/game/` — the full game logic. This covers:
  * fixed-point maths, random numbers, the state, thing, sound and weapon tables, and the DEHACKED/BEX parser;
  * maps, blockmap, sight checks, movement and collisions, monster AI, weapons and items;
  * sector specials, switches, doors, lifts, floors, ceilings, stairs, donuts, lights and teleports;
  * level setup, deathmatch spawns, level exit and secret exit, the game flow, and saved games in the "version 109" layout.
* `src/render/` — the top-down picture (Views §2, §4, §6 with the scales of VARIANT §5):
  * the knowledge of visible, known and unknown areas, in 16×16 squares per sector;
  * the lighting, upright sprites seen from the south, and the aiming line;
  * the target mark, the warning triangles and the pointer.
* `src/ui/` — menus with all items, save and load with typed names, the status bar, HUD messages and chat, the cheats, the
  automap, the intermission, the finale text and the DOOM II cast, and the screen melt. Everything is drawn at 320×200 and doubled
  to 640×400.
* `src/audio.rs` — the sound effects mixer: DMX lumps, distance attenuation, priorities, and stereo separation as if the
  listener faced 90° (VARIANT §5).
* `src/app.rs` — the program around the game:
  * the title/demo loop;
  * `-record`, `-playdemo` and `-timedemo`, with recordings of version 110, 5 bytes per tic and the 0x80 end mark;
  * how commands are made from keys and the mouse (VARIANT §3);
  * the responders, the tic loop and the display.
* `src/platform/` — the only SDL2 code: a window with 640×400 logical size, keyboard, mouse in relative mode with our own pointer,
  joystick, a fixed 35 tics/s loop, the palette and gamma, and audio output.

**Command line options:** `-iwad -skill -episode -warp -nomonsters -respawn -fast -turbo [n] -deathmatch -altdeath -record
-playdemo -timedemo -nodraw -loadgame -savedir -zoom 0|1|2 -scale -fullscreen -nosound`.

There are also test options:

* `-headless` runs without a window as fast as possible.
* `-script file` gives scripted input: `T down|up key`, `T mouse dx dy buttons`, `T shot file.ppm`, `T exit`, `T secret` and
  `T quit`, where T is the program tic.
* `-maxtics n` stops the run after n program tics.
* `-trace file` writes the game state of every tic: positions, command, random index and a hash of all things.

**Not done:**

* Network play. A single computer plays; `-net` is not implemented.
* Music. The task asks only for sound effects.

## How it was tested

* **Unit tests** (`cargo test`, 15 tests): DEHACKED/BEX parsing, the tables, and the sound mixer and stereo side. There are also
  variant rule tests in `src/game/tests.rs`:
  * body movement: angle = facing<<16, raw north/east × 2048, state 149→150, nothing while reaction time runs;
  * the chainsaw pull: north and east set to 0, the angle kept, a push of 100 × 2048;
  * bullets aim only once: a target 5.6° off the line is not hit;
  * player missiles fly along the body angle;
  * the fist still turns the body to its target;
  * the wanted facing after reborn.
* **Recordings** (`tools/rules_check.sh`, which ends with "all checks passed"). Scripted runs are recorded with `-record`, then
  played back with `-playdemo` and `-timedemo`, and the traces are compared byte for byte. The scripts cover:
  * all 8 move directions walking and running (25/50, 18/35), with the command bytes compared against expected files;
  * the facing table, aim keys, strafe keeping the facing, and `,` and `.` moving;
  * `-turbo` scaling and the "is turbo!" message;
  * mouse aiming: starting to aim after the mouse moves, staying put under 16 units, aiming at the object under the pointer
    (E1M2 barrel), aim keys stopping the mouse aim, and a button making it aim again;
  * the recording size 13 + 5·tics + 1 and the version byte 110;
  * the fatal error for a version-109 recording: "Demo is from a different game version! (version 109, expected 110)";
  * the title loop on both IWADs, where each DEMOn step lasts one tic;
  * saving through the menu (the "version 109" text, the last command at offset 8) and `-loadgame` giving the same state;
  * level exit → intermission → DOOM II text → next map;
  * E1M8 → text;
  * about 2,500 tics of random play with monsters on each IWAD (skill 4 and nightmare), replaying identically.
* **Pictures.** Many moments were rendered headless to PNG on both IWADs and checked by eye:
  * the three scales, the target mark, the warning triangles, the pointer, and visible/known/unknown areas;
  * doors, lifts, sprites, the pain and bonus palettes, the dead player, and pause;
  * the automap, the menus, the melt, the intermission, the finale text and the cast;
  * many maps (E1M1–E4M2, MAP01–MAP30 sampled).

  Scripts are in `tools/shots/`.
* **Window.** SDL2 under Xvfb, with keys and mouse sent by xdotool (`tools/shots/window_test.sh`):
  * moving, aiming with the mouse, firing, zoom, the automap and the menus;
  * typing a save name and saving, loading through F3, pause, and quitting with F10 then y.

  A 280-tic run took 8.0 s, which is 35 tics/s. `-timedemo` with drawing runs at about 300 frames/s on one core and about 500 with
  threads.

## Ambiguities in the variant and my decisions

* **VARIANT §1 / §6, north = −128.** A first byte of 0x80 is the end mark. When recording, north = −128 is written as −127. This
  can't happen from the keyboard, since the most is ±50 times turbo/100, with turbo up to 255.
* **VARIANT §3.3, arrow keys.** The arrows are the aim keys and also move the menu cursor. An arrow stops mouse aiming only when
  the menu or chat doesn't take the key.
* **VARIANT §3.4, angles.** A pointer straight north gives facing 16383, not 16384, because the angle comes from the base game's
  point-to-angle function. The section leaves rounding open.
* **VARIANT §3.4, mouse speed.** One window pixel of movement moves the pointer (sensitivity+5)/10 pixels of the 640×400 screen.
  A press and release inside one tic is lost, as button state is sampled per tic in the original.
* **VARIANT §5, Backspace, `key_view` and `-view`.** All do nothing.
* **VARIANT §5 / Views §2, screen size and detail.** Screen size and low detail are kept as settings, but they don't change the
  picture. The level always fills rows 0–335, and the status bar is always drawn.
* **VARIANT §5, target mark.** The aim is found with a copy of the base game's aim. All globals it changes (line target, aim
  slope, etc.) are saved and restored, so no game result changes. The mark is drawn at the found object's center, at the scaled
  position.
* **VARIANT §5, warnings.** The visibility test uses the same object-visibility test as the drawing. The triangle sits on the
  edge of the 640×336 level area where the line from (320,168) leaves it.
* **VARIANT §6, wanted facing.** It is not saved. After a level start, a load or a new body, it is set from the body's angle, so
  the first command doesn't turn the player.
* **Views §6, walls.** A wall line counts as known if either side's square is known.

## Base-game points I was unsure of, and my decisions

* **Built-in demos.** Freedoom's DEMO lumps are version 109, so they are always skipped (VARIANT §6). Without them there was no
  original recording to compare against. Engine correctness rests on reconstruction from memory plus determinism checks, not on
  syncing reference demos.
* **Saved games.** As in vanilla, they don't store the random index, so play after loading drifts from uninterrupted play.
  Lifts in stasis (stopped by a stop-lift line) are not written, as in vanilla, where only active lifts are found by their think function.
* **Radius attack.** It keeps the vanilla distance computation, including integer overflow behaviour.
* **EV_VerticalDoor.** Used on a sector whose special data isn't a door, it does nothing.
* **Finale.** A key press during the DOOM II text goes to the next map (`ga_worlddone`), as in vanilla.
* **E1M8 and similar endings.** They go straight to the text with no intermission. Freedoom's intermission animations are 1×1
  placeholder patches and are drawn as such.
* **Quitting.** It waits briefly for the quit sound, as vanilla does.
* **Gamma.** It is done with a table applied to the palette, the five usual levels.
* **The turbo warning** uses Freedoom's DEHACKED player names. Freedoom's name text is "g:", so the message reads "g: is turbo!".
* **Freedoom1 cheats.** Its DEHACKED swaps the idclip and idspispopd texts. Cheats are keyed by vanilla slots, so whatever text
  DEHACKED puts in a slot triggers that slot's effect.

## How the game plays

You see the level from straight above with north up. Your marine stands upright in the middle and turns to show where it aims.

* **Moving and aiming.**
  * W/A/S/D (or `,` and `.` to strafe) move in the compass directions, whatever you face. Shift runs.
  * The arrow keys aim in eight directions. Without them, you face the way you walk, and Alt keeps the facing while you strafe.
  * Moving the mouse brings up a pointer and you aim at it. Pointing at a monster aims at its center.
  * Ctrl or the left mouse button fires, and Space uses.
* **Hitting things.** Shots go exactly where the body faces; there is no vertical or sideways auto-aim. You aim properly, and
  the white target mark shows when a hitscan shot would land.
* **What you can see.** Areas you can see are lit, areas you have seen are dim, and the rest is black. Red triangles at the edge
  of the screen warn of off-screen monsters that are after you.
* **Zoom.** `-` and `=` change it.
* **Everything else** is the classic game: the automap (Tab), menus (Esc), saving (F2/F6), loading (F3/F9), and the cheats.

Combat feels like a twin-stick shooter: the absolute movement and free aim make strafing around monsters natural. The loss of
auto-aim makes the pistol and chaingun harder at range, while the shotgun's spread stays forgiving.
