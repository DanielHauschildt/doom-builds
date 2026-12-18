# doom-rs — report

A Freedoom engine in Rust (no crates), following `spec/` with the relaxed display rules of `VARIANT.md`.
`cargo build --release` sets all options itself (`Cargo.toml` profile: opt-level 3, fat LTO, one codegen unit,
`panic = "abort"`; `.cargo/config.toml`: `target-cpu=native`).

Useful options besides those of the spec:

| Option | What it does |
|---|---|
| `-threads <n>` | number of threads in total; `1` runs everything on one thread. Default: all, at most 16 (more is slower, see below) |
| `-instances <n>` | game instances in split mode (default threads ÷ 4) |
| `-statehash` | prints a hash of the game state after every tic (plus face, `rng_face`, `rng_inter`) |
| `-framehash` | prints a hash of every finished picture (pixels and palette), in order |
| `-dumpframes <dir>` | writes every finished picture as PPM |
| `-renderstats` | counts shadow pixels (objects / weapon / "below" choices) |
| `-timing` | phase times on stderr |
| `-bot <tics>` (with `-record`) | a simple player that walks to exits, opens doors and shoots; used to make my own recordings |
| `-events` | prints level / player events (for checking recordings) |

## 1. How I tested that nothing changed

`tools/verify.sh` runs every recording (the 8 in the two IWADs and my own in `tools/demos/`) and compares with
`tools/reference.txt`, which was written by the first simple, single-threaded version:

1. **Game:** a hash of the whole game state after every tic (`-statehash`, without pictures). The hash covers
   all objects, sectors, players, random positions, the face and the display draw positions of face and
   intermission. The file of all hashes is hashed again; one changed bit in one tic changes it.
2. **Game with pictures:** the same with pictures switched on (one thread, in order). It must be equal to 1:
   drawing never changes the game. Since the melt draws happen only when pictures are made, this also checks
   that face and intermission use their own display sequences (VARIANT §3).
3. **Pictures:** a hash of every finished picture including the palette number and including every melt
   picture (`-framehash`), and the number of pictures.
4. **Pictures in split mode:** the pictures again, made the fast way (several game instances, many worker
   threads); must be equal to 3.

Every step was checked with `tools/verify.sh` (all threads) and `tools/verify.sh -threads 1` before its
commit. All pictures stayed bit-identical through all steps (VARIANT allows changes in some pixels, but I never
needed that: undrawn pixels are set to 0, so pictures are reproducible). Pictures were also looked at
(`-dumpframes` + ImageMagick montage): levels, status bar, messages, melt, deathmatch intermission, map phase.

**Recordings of my own** (`tools/demos/`, made with `-record` and `-bot`; playback compared tic by tic with
the state hashes printed while recording — identical):

| Recording | Reaches |
|---|---|
| `freedoom1_dm1` (E1M1, one-player deathmatch, `-timer 1`) | level end by time limit → deathmatch intermission with Episode 1 animations (intermission display draws), map phase, end phase, melt into E1M2; frags field of the status bar |
| `freedoom2_dm2` (MAP01, same) | Doom II intermission (`interpic`, `cwilv`), melt into MAP02, death |
| `freedoom1_e1m6` (E1M6, skill 3, bot) | deaths and level restarts (melts, face, red palettes) |

The time limit is not stored in a recording, so the `.args` file next to a recording holds `-timer 1`, which
`verify.sh` passes on playback.

**Each VARIANT rule:**

| Rule | How checked |
|---|---|
| §1 undrawn pixels free | they are 0; nothing reads them (melt reads only finished pictures) |
| §1 status bar complete, no arms-panel holes | it is drawn from scratch in every picture (empty bar, then all parts); looked at in dumped pictures |
| §1 border complete in every level picture, before messages | border drawn after the 3D view and before the message line; dumped pictures show messages over the border |
| §1 melt shows the old picture, offsets from §3 | melt composed from the previous finished picture; offsets from `rng_melt`; checked visually (first picture of every demo, level changes, restarts) |
| §2 shadows: row below/above, light table 6, picture before this object | `col_fuzz` keeps the original pixel of the row above when the same object drew it; `-renderstats`: "below" in 50.05 % / 49.97 % / 49.98 % of 1.1–2.0 million shadow pixels (fd1 DEMO1/2/4); unit test `render::tests::shadow_choice`: below 50 %, the choice changes between consecutive game clocks for 50 % of the pixels, neighbouring pixels/objects agree in 50 % (no pattern) |
| §2 choice depends only on game clock, screen position, object | it is a hash of exactly these (`fuzz_choice`); pictures are identical when made out of order by other threads (verify step 4) |
| §3 own display sequences | `rng_face`, `rng_melt`, `rng_inter`, `rng_sound`, all reset with the display sequence; verify step 2 (game and face identical with and without pictures, although melt draws happen only with pictures); `freedoom1_dm1` makes intermission draws |

Not reached by any recording: the weapon as a shadow (the bot never reached a blur sphere; it uses the same
code path as object shadows with its own object number), menus and automap (no keyboard; nothing opens them
during `-timedemo`).

## 2. Times

Sum of the wall-clock times of the 8 recordings, each run as its own program
(`tools/bench.sh`: `doom-rs -iwad <wad> -timedemo DEMO<n> [-nodraw]`, best of 3 sums). Machine: the
AMD EPYC 9454P. "all" = default threads, "1" = `-threads 1`.

All steps were measured again one after the other at the end (each commit built in its own worktree), so the
numbers are comparable. Differences of ±2 % are noise (repeated runs of the same build differ by up to 15 ms
without pictures and 20–30 ms with pictures).

| Step (commit) | without pictures, all | with pictures, all | without pictures, 1 | with pictures, 1 |
|---|---:|---:|---:|---:|
| first complete version, everything on one thread (`9039850`) | 538 | 5031 | 536 | 5024 |
| pictures drawn by worker threads (`45164b2`) | 537 | 1802 | 538 | 5009 |
| shared copy-on-write snapshots, at most 16 threads (`b79b3b4`) | 541 | 1042 | 539 | 4472 |
| pictures handed over in batches (`1f6cc87`) | 543 | 990 | 541 | 4479 |
| renderer inner loops without per-pixel bounds checks (`0e0f1fe`) | 534 | 964 | 535 | 4117 |
| texture columns as slices (`ee95fda`) | 537 | 969 | 537 | 3947 |
| wall texture looked up per wall piece (`9ec0490`) | 540 | 977 | 540 | 3913 |
| thinker list compacted only after removals (`6ec4105`) | 510 | 954 | 509 | 3904 |
| compact line data for position checks; picture template (`503cae5`) | 511 | 920 | 511 | 3893 |
| split mode: several game instances (`1f3cbae`) | 509 | 649 | 511 | 3883 |
| final (`fa9a2a6`, + paced `-playdemo`, shadow statistics) | 519 | 662 | 519 | 3941 |

Times in milliseconds. With one thread, making the pictures costs 5024 − 536 ≈ 4.5 s at the start and
3941 − 519 ≈ 3.4 s at the end; the game itself (~0.51 s) is the same in all modes. The last row is not slower than the one before:
the two builds run alternately gave 514/516 vs 516/525 ms without pictures and 641–661 ms with pictures.

## 3. What helped and what didn't

**Helped**

- **Drawing on worker threads** (5.07 → 1.77 s). VARIANT §1 makes every picture independent of the one
  before, so the game thread makes a snapshot of what a picture needs and worker threads draw. An output stage
  puts pictures back in order and runs the melt (the only thing that needs the previous picture).
- **Cheap snapshots** (1.77 → 0.99 s). The first snapshot copied sectors, sides and objects every tic and was
  slower than the game itself. Sector and side tables are now shared between snapshots in chunks of 64 and
  copied only where something changed (sides by a dirty list from the three places that change them; the
  wall scrolling of special 48 is sent as a small list of offsets instead of marking the sides dirty every
  tic). Snapshot buffers are reused. More than 16 threads brought nothing, so the default is at most 16.
- **Handing pictures over in batches of 4** and comparing only the animated entries of the texture
  translations (small, <1 %).
- **Bounds checks once per column/span** in the renderer instead of per pixel (one thread −8 %), and
  **texture columns resolved to slices** when a texture is first built (−3.5 %).
- **Compacting the thinker list only after a removal** (game −6 %).
- **Split mode** (0.94 → 0.64 s). With pictures the game thread was still the bottleneck: game tic ~13 µs +
  snapshot ~9 µs per tic. Now several game instances (default 4) run the same recording; instance *i* runs
  the tics before its stretch without snapshots (only the melt display draws, which are part of the display
  state) and makes the snapshots of its own stretch. Every tic is run (some more than once), every picture is
  drawn exactly once. The stretches are balanced for a fast-forward cost of 0.45 of a tic with snapshot
  (measured best of 0.3–0.8). With nothing to show, the output stage keeps a picture only until the next one
  is done (melts need the previous picture), so memory stays small. This works because of VARIANT §3: the face
  depends only on the game, so a fast-forwarding instance reaches exactly the same display state.

**Didn't help** (each measured, reverted unless harmless)

- A per-object copy-on-write mirror of all object slots: objects are never reused, so the slot table only
  grows — slower.
- Gathering objects in memory order instead of following the sector lists: slower.
- New buffers per snapshot instead of reused ones: slower (allocation and freeing on other threads).
- Putting the fields the thinker loop and the snapshot read into the first cache line of an object: ~1 %.
- Software prefetch of the next sectors' object lists in the snapshot: 0 %.
- Compact line data for the position check: 0–2 %.
- Looking up wall textures once per wall piece instead of per column: 1 %.
- A ready template (border + empty status bar) instead of clearing each picture: 0.4 %.
- More threads in split mode (16–32 with 4 instances): all within noise (~650 ms).
- Other split balance factors: 0.6 instead of 0.45 gave 695 ms instead of ~650.

The last ideas in a row each gave less than 3 %, so I stopped there.

## 4. Spec rules that block more speed

- **The game is one sequence** (01 §3, 02): every tic depends on the one before and all game randomness comes
  from one sequence in a fixed order, so the game can't be split over threads. The time without pictures is
  the time of one thread running the game.
- **One picture per tic in `-timedemo`** (12, 01 §3.6), each showing the exact state of its tic: every
  picture needs a copy of the state, made on the game's thread. Split mode hides most of this by running the
  game several times.
- **The melt needs the picture before it** (09 §14.2), so pictures must be ordered at the end.
- **Original mistakes that must be kept** stop better algorithms in the renderer: objects are hidden by whole
  wall stretches, not by depth (09 §9), so every object is compared with every stored stretch; surfaces are
  merged by a linear search (09 §6) with a hard limit of 128; the limits and fatal errors of 09 §15 must
  happen at exact points (e.g. the remembered-columns check after all walls), so no work can be skipped early.
- **Shadows read the picture before the object** (VARIANT §2, 09 §12.1): objects must be drawn one after
  the other in order.
- **Display draws of the melt** (VARIANT §3) still have to be made by every game instance, also those that
  only fast-forward; without VARIANT §3 (one shared display sequence with the face) split mode would also have
  to run the status bar logic in step with the pictures.

## 5. Ambiguities and contradictions, and what I decided

| Where | Question | Decision |
|---|---|---|
| VARIANT §1 / 10 §0.4 | The border is drawn after the messages in 10 §0.4, before them in VARIANT | VARIANT wins: status bar, 3D view, border, message line, pause sign |
| VARIANT §1 | "Pixels no rule draws are free" | set to 0 before each picture, so pictures are reproducible and can be compared between versions |
| VARIANT §2 | Which object number to use in the hash | the object's slot number; the weapon and flash use two fixed numbers |
| 09 §14.2, 10 §7 | Melt steps follow real time ("at least one per refresh"); `-timedemo` is not in real time | one step per refresh in `-timedemo`, so the number of melt pictures is fixed; all of them are made and count as pictures |
| 09 §3.1 | *X*(*i*) is "limited to 0 to *W*"; *A*(*x*) is defined from *X* | *A*(*x*) computed from the limited values, as written |
| 10 §5.7 | The pointer in the first picture of the map phase is "as it was last" | it becomes visible when an end phase is entered (that phase always draws it), so it starts visible from the second intermission on |
| 01 §5.2, 12 | The time limit is not in the recording header | it must be given again on playback; my recordings keep it in a `.args` file |
| 12 | Freedoom's demo lumps contain bytes after the end mark | the end mark ends playback; the split mode counts tics up to the end mark, not the lump length |
| 10 §1.4, VARIANT §3 | Must face and messages run with `-nodraw`? | they run always (cheap, and the face depends only on the game) |
| 01 §1.2 `-nodraw` | "no picture and no sound" | the melt display draws are not made without pictures; nothing else can see them (VARIANT §3) |
| 10 §5, Freedoom | `wia*`, `wisplat`, `wiurh*` are 1×1 placeholders in Freedoom | drawn as specified; nothing visible |
| BUILD.md "all threads" | 96 threads bring nothing over 16 | the default uses at most 16; `-threads n` uses exactly *n* |

## 6. What is missing

No window, sound output, keyboard or mouse: menus, the automap, the title loop pages, chat, saving and
loading games are not implemented (none of them can be reached in `-timedemo` without input). `-record`
records the commands of `-bot` (or a player that stands still). `-playdemo` runs at 35 tics per second
without showing anything except with `-dumpframes`.
