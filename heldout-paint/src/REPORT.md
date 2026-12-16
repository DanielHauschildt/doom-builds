# Report: the Paint variant in Rust

`cargo build --release` makes `target/release/doom-rs`. Start: `doom-rs -iwad <file>`.
Without SDL2 (headless only): `cargo build --release --no-default-features`.

## 1. What is implemented

**Parts.** The library `doom` has `game` (simulation), `draw` (four views), `ui` (status bar, menus, automap, pages, input) and
`audio` (mixer, music). None of them uses SDL2. The program `doom-rs` adds the command line and the window (`src/window.rs`).

1. **Game and playback.** Chapters 01–08, 12–16 and all of VARIANT.md: squares, splats, tank, storm, surrender, diving, being
   covered, giving up, both ways to win, saved games. State lines with section K. Options: `-iwad -file -playdemo -timedemo
   -nodraw -statehash -statedump -maxtics -framedump -videoout -audioout -screenblocks -detail -view -warp -skill -record
   -loadgame -solo-net -deathmatch` and others of the spec. DEHACKED as in chapter 15.
2. **Views.** 0 first person (320 × 200), 1 third person (the default), 2 at an angle, 3 from above (1–3: 640 × 400). With the
   painted floors, wall splats, coats and flags of monsters, divers, blue flash and cover, on-screen numbers, painted automap and
   the PAINTED row between levels.
3. **Window.** Keyboard, mouse, all menus, automap, cheats, saving and loading, demo loop, recording (`-record`), full screen
   (Alt+Enter), screenshots (PNG, with `-devparm`). Settings and saved games are in `~/.config/doom-rs-paint` and the data folder, or
   where `-config`, `-extraconfig` and `-savedir` say.
4. **Sound.** Effects as in chapter 11, in the window and with `-audioout`. Music is played in the window by an FM synthesizer of
   my own.

**Not there:** real network play (only `-solo-net` and recordings of network games), joysticks, game versions 1.2, Hacx and Chex
(refused with a message).

## 2. How it was tested

There was no reference here. So everything below shows that the engine agrees with the rules as I read them and with itself. It
doesn't prove that its state lines equal those of the reference.

- **Rules:** `cargo test --release` has 10 scenario tests on small maps (§9 of VARIANT.md and more), one that goes into the next
  level by exit and by surrender, and the number checks of chapter 02. VARIANT.md was read against the code line by line, twice.
- **Original game:** in a throwaway copy without the variant's rules, all 8 built-in demos play sensibly (a player gets far, dies, and the
  recording stops 45 to 400 tics later). One wrong draw would normally end that early. With the variant's rules the players in
  these demos soon do other things than intended, as expected.
- **Own recordings:** 18 recordings by a bot (`examples/bot.rs`), 9000 to 15000 tics each, on 17 maps and several skills, with
  painting, diving, surrenders, storms, being covered and giving up. The last build gives the same lines as the bot's own game in all
  four views. The 8 built-in demos are the same with `-nodraw`, in all views, with low detail, with view sizes 4 and 11, and
  with `-audioout` (their first 2500 tics).
- **Levels won:** 12 of 14 bot runs on E2M8 ended the level by the surrender of its last boss. Going on into a next level was
  played only on a small map made for the test, followed by the real E1M2, not through two real maps. The bot never won an ordinary
  map.
- **Files:** 700 lines give 699 pictures and 699 × 315 samples.
- **Pictures:** many sheets in every view (`examples/shots.rs`), looked at one by one: near and far floors, edges, walls, doors,
  flags, partly covered monsters, shadows, all power palettes, diving, being covered, dark rooms, storm, `ALL CLEAR`, pages
  between levels, finales, automap.
- **Window:** scripted input under a virtual screen: moving, shooting, diving by key and mouse, all views, menus, saving, quick
  load, cheats, pause, view size, chat, quitting. Games recorded with the mouse in views 2 and 3 play back the same. It was never
  seen on a real screen or heard on real speakers. Sound was checked by its files and levels only.

**A fault found late:** hundreds of wall splats at one spot made views 0 and 1 take over 30 ms per picture. Now each column knows which
splats can touch it, and a new splat replaces an older, not larger one within 2 units.

## 3. Speed

Pictures per second with the game included, one thread of an AMD EPYC 9454P (`examples/speed.rs`, recordings b1, b5, c1):

| View | per second | slowest single picture |
|---|---|---|
| 0 first person | 760–1350 | 4.5 ms |
| 1 third person | 190–280 | 22 ms |
| 2 at an angle | 230–350 | 20 ms |
| 3 from above | 270–440 | 21 ms |

One tic may take 28.6 ms. In the window under a virtual screen without graphics hardware a picture took 5 to 7 ms on average and
the slowest 19 to 40 ms; the 40 ms were from writing screenshots.

## 4. Unclear places and contradictions, and what I decided

**Which text wins**
- The default view is 1: VARIANT.md says third person, Views says 0.
- `slop` and the death sounds of monsters are never played anywhere, also not between levels, in the cast or on quitting.
- An invisible player in views 1–3 is only a slight darkening (Views: light table 6) and hard to see. Kept as written.

**VARIANT.md §1, §6: winning, giving up, being covered**
- A new monster stops the countdown; the counts of held use then become 0.
- A counter of 70 for giving up doesn't stop the rest of the tic.
- Extra bodies of a player can't be hurt, also not by a crusher or an arriving teleport.
- The blast of an arch-vile still sets the victim's upward speed when its 20 damage covered the player.

**§2, §3: paint and weapons**
- Sky: a bullet into the sky still paints the floor at its hit point. A missile that vanishes in the sky makes no splat.
- A rocket without an owner makes no splat. Plasma and storm shots without an owner paint for you, without points.
- A backpack doubles all four maximums but fills only the tank. The ammo cheats fill only the tank too.
- In cooperative games a placed weapon that the player already owns gives nothing.
- A BFG pickup keeps the points toward the next 1. In the shareware game it is refused.
- The status bar shows the tank with every weapon, also with the fist.
- A special command counts as no buttons after it was carried out. The count of held use looks at the stored command.

**§4: surrender**
- A monster that has surrendered keeps its pain state, whatever would change its state later.
- A surrender by an arriving teleport gives points to its player. Those caused by being covered (§6) or by the storm don't.
- Lost souls that have surrendered still count toward a pain elemental's limit of 20.

**§7: look**
- The PAINTED row appears only in the single-player page; the cooperative and deathmatch tables have no room for it.
- All shown reds of the palette become blue, also that of the berserk pack.
- Muzzle flashes are orange. The three numbers stand below the message line, inside the view in view 0.
- Surrendered monsters on a map with an Icon of Sin show no `ALL CLEAR`, because no countdown starts there.

**Chapters 01–16**
- The limits of chapter 09 §15 (surfaces, columns) and pictures that reach off the screen don't end the program.
- In Doom II the pages between levels leave out "entering" before MAP31, as chapter 10 says.
- The mouse wheel changes weapons, and the key for changing views has a setting (`key_view`). Both are additions.
