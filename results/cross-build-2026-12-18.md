# Cross-build comparison, DEMO1 (2026-12-18)

Six engines built from the same spec, compared only with each other (no reference output, no reference hashes):
rust, fast, fortran, prolog, forth, fast-relaxed (`~/work/doom-builds/bin/heldout-<b>-recipe`). All runs used
`-timedemo demo1` with no window. Montage: `cross-build-demo1.png` (freedoom2 first, then freedoom1; one row per
tic, one column per build). Work files: `/tmp/claude-1000/s/249095902429/scratchpad/xbuild/`.

## Method

- **Pictures per game tic.**
  - rust (`DOOMRS_SHOTS`), fast (`DOOM_SHOT`, `-threads 1`) and forth (`-shot <tic>`) are keyed by game tic.
  - fortran (`-shotdir -shotevery 1`) and prolog (`-framedump`) number every shown picture from 1. Both show 43
    pictures (first picture plus melt) before tic 3, so picture = tic + 41. The offset is the same in both demos.
  - fast-relaxed (`-dumpframes`) is mapped with its own `-framehash` output (frame → tic), taking the last
    picture of each tic.
  - The alignment was checked at every sampled tic. The chosen picture matches the other builds exactly (fortran:
    0.000 %), and the pictures at ±1 differ by 27–67 %, so there is no off-by-one.
- **Colour.** The builds turn palette indices into RGB differently:
  - fast and fast-relaxed write raw PLAYPAL.
  - rust applies gamma table 0.
  - fortran, prolog and forth apply gamma table 0 and then `& 252` (6-bit DAC).
  - Before comparing, all images were mapped to that last form, the visible 6-bit VGA colour. Without this step,
    every pair looks 7–99 % different.
- **Metric.** The percent of the 64,000 pixels whose canonical colour differs.
- **Game state per tic.** The rust `DOOMRS_HASH` trace (random index, x, y, health per tic) was compared with the
  prolog `-statehash` trace and the forth `-tichash` trace. The fields were compared, not the hashes.

## freedoom2.wad DEMO1 (MAP03, 2664 tics): % differing pixels

| pair | 35 | 500 | 1000 | 1500 | 2000 | 2600 |
|---|---|---|---|---|---|---|
| rust · fast · fortran · forth (all 6 pairs) | 0 | 0 | 0 | 0 | 0 | 0 |
| prolog vs each of those four | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 |
| fast-relaxed vs each of the four | 0.011 | 0.011 | 0.111 | 0.011 | 0.025 | 0.025 |
| prolog vs fast-relaxed | 1.427 | 1.427 | 1.527 | 1.427 | 1.441 | 1.441 |

Over every picture (tics 3–2664, the frame-dumping builds): fortran and prolog differ in 2661 of 2662 pictures,
always by the same 906 pixels. Their first difference is at tic 4. fortran and fast-relaxed differ in every picture:
the median is 16 pixels, and the most is 13.3 % at tic 3, the first picture after the melt.

**End state.** All six agree:
- The player dies at tic 2601 (fast, fortran; forth's report says 2602 in level time).
- At the end: health 0, kills 33/73, items 22/29, secrets 0/3, position (1468, −316), random index 51 (rust, forth,
  prolog).
- prolog = rust and forth = rust in random index, position and health on every one of the 2663 tics.

## freedoom1.wad DEMO1 (E1M6, 7117 tics): % differing pixels

| pair | 35 | 500 | 1000 | 1500 | 2000 | 2600 | 5000 | 7000 |
|---|---|---|---|---|---|---|---|---|
| rust · fast · fortran (all 3 pairs) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| prolog vs rust/fast/fortran | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 | 1.416 |
| fast-relaxed vs rust/fast/fortran | 0.103 | 0.011 | 0.111 | 0.011 | 0.011 | 0.069 | 0.025 | 0.116 |
| forth vs rust/fast/fortran | 1.967 | 1.434 | 0 | 59.6 | 100 | 66.0 | 65.1 | 100 |
| prolog vs forth | 3.383 | 2.850 | 1.416 | 61.1 | 100 | 67.4 | 66.5 | 100 |
| prolog vs fast-relaxed | 1.519 | 1.427 | 1.527 | 1.427 | 1.427 | 1.484 | 1.441 | 1.531 |
| forth vs fast-relaxed | 2.070 | 1.445 | 0.111 | 59.65 | 100 | 65.99 | 65.05 | 100 |

**End state.** Five builds agree:
- rust, fast, fortran, prolog and fast-relaxed: the player dies at tic 7041. At the end: health 0, kills 86/192,
  items 18/60, secrets 0/4, position (−1548, −1503), random index 77.
- prolog = rust on all 7117 tics.
- fast-relaxed prints only health (0) and level time (7117). Its agreement comes from those and from its pictures,
  including the status bar at tic 7000.

forth is different:
- It ends with level time 450, health 43, kills 3, position (70, 170) and random index 5.
- Its player dies at tic 1973 and stays dead until a use press at tic 6668 restarts the level.

## Findings

1. **rust, fast, fortran and forth are pixel-identical** at every sampled tic of freedoom2 DEMO1.
   - rust, fast and fortran are also identical on all of freedoom1 DEMO1.
   - Four languages and two separate Rust code bases agree exactly, including status bar, face, messages and
     palette flashes. This is strong evidence that the spec pins these rules down.
2. **prolog matches the others in game state on every tic of both demos.** Its pictures differ by a constant 906
   pixels (1.416 %) from tic 4 on:
   - The pixels are rows 9–15, x 13–306: the top edge and top corners of the green view-border bevel are missing.
   - Tic 3, the first picture after the melt, is identical.
   - Likely cause: the restore of the border strip behind the message line (10 §0.5 / §2) covers too many rows, or
     restores from a background without the bevel. The bevel is lost after the first full border draw.
3. **forth leaves the others on freedoom1 DEMO1 at tic 1101.**
   - At that tic forth's random index runs 12 numbers ahead (95 vs 83). y differs from tic 1139, x from 1215 and
     health from 1592.
   - A spectre and a demon type are awake near the player (forth `-dumpat 1101`). The rule could not be pinned down
     without more tracing.
   - The other five builds agree, so this is most likely a forth bug, not a spec gap. forth's REPORT.md already
     suspects that this demo goes out of step.
4. **forth also draws the sky differently on E1M6** (freedoom1), from the first tics: 1.97 % at tic 35, 1.43 % at
   tic 500.
   - The others show the light grey Freedoom SKY1 above the windows. forth shows a brown, striped picture there.
   - This happens before the game state splits, so it is a separate rendering difference. Its sky choice code
     (`game.fs:190`) looks right, so the cause is more likely in the sky column lookup.
   - Doom II MAP03 matches exactly.
5. **fast-relaxed differs only where its variant allows.**
   - The differences are 0.01–0.12 % per picture, with a peak of 9.7–13.3 % in the first pictures after the melt.
     These are free "undrawn" pixels at the top left of the view and a band near the floor, and shadow (fuzz)
     pixels.
   - Its game state equals the others: the same deaths and end states.
6. **The number of melt pictures in `-timedemo` is not the same in every build.**
   - fortran and prolog show 43 pictures before tic 3 (the first picture plus the melt). fast-relaxed shows 37.
   - rust, fast and forth finish the melt at once, which 09 §14.2 allows.
   - It is display-only, but 09 §14.2 / 01 §3.6 leave the melt step count in `-timedemo` open. That is a spec gap if
     picture counts should be comparable.

## Addendum 2026-12-19: seventh build, Rattle

The Rattle build (`heldout-rattle`, engine name "Hellgate") was built in a sandbox from `BUILD.md`:
- It took 84 minutes and $41.70 of the $100 budget, and wrote about 24,800 lines in Rattle's Rust dialect (`.rs`
  files).
- It was built with Anthropic's Rattle compiler (`anthropics/rattle` `3237c1496`, bootstrapped from source),
  without proofs. SDL2 goes through `rattle-ffi-build`.
- The transcript shows no use of `rustc` or `cargo`.
- Its `-shot` pictures are keyed by game tic, and the ±1 neighbours differ by 27–60 %, so the alignment is right.
  It writes the same RGB as fortran, forth and prolog (gamma table 0, then `& 252`).

**End state** (`-logevents`): equal to the majority on both demos.
- freedoom2: the player dies at tic 2601; at the end, health 0, kills 33/73, items 22/29, position (1468, −316).
- freedoom1: the player dies at tic 7041; at the end, health 0, armor 23, kills 86/192, items 18/60, position
  (−1548, −1503).

**Pictures:**
- freedoom2: identical (0 %) to rust, fast, fortran and forth at all 6 tics. It differs from prolog by 1.416 % (the
  bevel) and from fast-relaxed by 0.011–0.111 %, like the other four.
- freedoom1: identical to rust, fast and fortran at 7 of 8 tics. At tic 5000 it differs by 5.9 %.
  - Tic by tic, the difference runs from tic 4990 (or earlier) to 5000, is 0 for tics 5001–5008, and is 0.3–0.4 %
    at tics 5009–5010.
  - The pixels are all on the nukage floor, rows 107–155. rust and the others draw the slime with long horizontal
    streaks (small texture steps); Rattle draws it with normal steps.
  - The same source compiled with `rustc` gives pictures identical to the Rattle-compiled binary. So this is the
    engine's rule, not the Rattle compiler.
  - The likely cause is the plane height used for this floor (spec 09, visplanes and spans), for example while a
    floor near the view height moves. It is not pinned down yet.

## Addendum 2026-12-19: eighth build, plain Rattle with proofs (`heldout-rattle-rt`)

**The build**
- The engine is "Rattlebones", about 31,400 lines of plain Rattle, all `.rt` files: no `.rs` files and no Rust dialect.
- It ran in a sandbox with offline Bazel (`/opt/rattle-full`) from 20:15 to 22:00, about $87 in total ($79.54 for
  the resumed process, $7.69 for the first).
- **Not zero-shot.** At 20:34, at the user's request, the session was resumed with a message to use parallel
  sub-agents. The first process kept running for a while next to the resumed one, then noticed this and stopped
  itself. Its one commit was kept.

**Proofs**
- `bazel --batch build //src/fixed //src/info //src/sound //src/game //src/render //src/ui //src/engine //src/headless`
  passes again on the host (2 min): every crate except the SDL layer is proved, with no `proved = False`, no
  unproved modules and no axioms.
- `//src/fixed` has functional contracts from chapter 02: fixed-point multiply and divide, the partial angle,
  the approximate distance, and the random sequence.
- The pictures below come from the proved binary, `bazel-bin/src/headless/headless`.

**End state** (`-trace`): equal to the majority.
- freedoom2: health 0, kills 33, items 22, position (1468, −316).
- freedoom1: health 0, kills 86, items 18, position (−1548, −1503).

**Pictures:** identical (0 %) to rust, fast and fortran at every sampled tic of both demos.
- That includes freedoom1 tic 5000, where the first Rattle build (`.rs`) differs by 5.9 %.
- It differs from prolog by 1.416 % (the bevel) and from fast-relaxed by 0.01–0.12 %, like the majority.
- The ±1-tic pictures differ by 27–60 %, so the alignment is right.

So a fifth build, written in a different way (proved plain Rattle), agrees exactly with the majority. That is more
evidence that the spec pins these rules down.

### Phase 2 of `heldout-rattle-rt`: more proofs (2026-12-20)

**How it ran**
- The same sandbox session was resumed with a follow-up task to prove more. The first phase's source is kept in
  `heldout-rattle-rt/src-phase1`.
- It ran from 00:02 to 02:06, with one stop when its sign-in expired at 00:57, after which it was resumed with
  "continue".
- The session total went from $79.54 to $172.93, so this phase cost about $93.

**Proofs**
- `bazel --batch build` of all 8 targets passes again on the host, with no `proved = False`, no unproved modules and
  no axioms outside SDL. The agent's REPORT.md, §2a, has the theorem tables.
- **Determinism:** `Engine::tic` makes no system calls.
- **Termination:** all game crates are `#![total]`, so a tic and a picture always end and never panic.
- **Round trips:** recordings, saved games (`decode (encode s) = s`), and the WAD directory checked against
  chapter 03.
- **Geometry of chapters 02 and 05:** functional contracts.
- **Data tables:** state changes, and the pickups and damage dice of chapter 07, as contracts against the tables.
- **Chapter 08:** an AnTT model of the plane step, doors, lifts, floors and ceilings, with proofs that the code
  refines it.
- **Not proved:** functional contracts of monsters, collision and sight; tying each random draw to its contract;
  starting a mover and building stairs.
- **New behaviour in broken cases, outside the spec:** step bounds in place of endless loops or stack overflow.
  None of these cases occurs in the recordings.

**Results**
- DEMO1, both IWADs: the end states are unchanged.
- The pictures are identical (0 %) to rust and to phase 1 at all 14 sampled tics.

## Addendum 2026-12-20: the original DOOM shareware file

`doom1.wad` (DOOM shareware 1.9, sha256 `1d7d43be…c771`, from Ubuntu's `doom-wad-shareware`) has three demos. It is real
id Software data that no build had seen, since all were tested on Freedoom. End states with `-timedemo -nodraw`:

| Demo | rust, fast, fortran, rattle-rt | forth |
|---|---|---|
| DEMO1 (E1M5, 5026 tics) | player dead at (1333, 1287); 61/91 kills, 7 items, 1 secret | out of step: the level restarted after an early death |
| DEMO2 (E1M3, 3836 tics) | player dead at (−143, −1297); 41/74 kills, 14 items | out of step, as in DEMO1 |
| DEMO3 (E1M7, 2134 tics) | player dead at (−1395, −2513); 20/84 kills, 9 items | same as the others |

Four builds agree exactly on the original game data too. The rust row comes from its random index, position and
health; the kills and items are those that fast, fortran and rattle-rt print. Forth's desync isn't specific to
Freedoom. Pictures weren't compared.
