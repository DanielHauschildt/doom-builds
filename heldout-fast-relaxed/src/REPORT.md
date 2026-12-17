# doom-rs — report

DOOM engine in Rust for the *relaxed display* variant (~/spec/VARIANT.md). The build uses no crates. `cargo build --release`
picks up `.cargo/config.toml` (`-C target-cpu=znver4`) and the release profile in `Cargo.toml` (fat LTO, one codegen unit,
`panic = "abort"`).

## Structure

* **Game** (`game.rs`, `ticker.rs`, `user.rs`, `mobj.rs`, `pmap.rs`, `enemy.rs`, `pspr.rs`, `inter.rs`, `spec.rs`, `wi.rs`,
  `stbar.rs`, `dehacked.rs`, `hash.rs`): one thread, run tic by tic exactly as the spec says.
* **Pictures**: after each tic the game thread makes a compact *snapshot* (`frame.rs`, `snap.rs`) that holds everything a
  picture needs. VARIANT §1/§4 allows this, because each picture can be drawn from the state of its own tic. Drawing threads
  (`pipeline.rs`, `ring.rs`) draw the snapshots with the vanilla algorithms (`render.rs`, `screen.rs`), convert them to RGB
  and write them in tic order.
* **Arena** (`mem.rs`, `gfx.rs`): the WAD is memory-mapped into one address range. Every file is followed by 1024 zero
  bytes, and the composite texture blocks come after that, so texture reads past the end of a column (09 §5) behave as in
  the original memory layout.

## How I tested that nothing changed

* **State check.** Before any speed work I kept the `-statehash` output of all 8 demos (freedoom1/2 DEMO1–4) from the first
  correct version (commit `7ca1fb4`, identical to `5205eda`). After every step `tools/verify.sh` runs all 8 demos and
  compares the hash files byte for byte. I ran it with the default thread count and with `-threads 1`; for the threading
  steps I also ran it with `-threads 2` and `-threads 7`. Every demo plays to its end marker. The number of hash lines
  equals the number of tics (7117, 7089, 6042, 3136, 2664, 5444, 2743, 4662). The deaths recorded in the demos happen in
  every one of them (checked with the hidden `-debughealth`), which is strong evidence that the game stays in sync.
* **Pictures.** `tools/verify.sh` also compares the MD5 of the complete `-videoout` stream of all 8 demos with a reference.
  The reference comes from the first renderer version (commit `7ca1fb4`), and I regenerated it only once, deliberately (see
  below). `tools/framediff.py` counts differing frames and pixels between two video files.
  * The only deliberate picture change is in step 2. Pixels that no rule draws (VARIANT §1: free) are now cleared to
    colour 0 before each picture, so the output doesn't depend on which thread drew the picture before. Against the first
    version, 12 of 39,000 frames differ, in 85 pixels in total (the fd1 DEMO4 and fd2 DEMO4 videos are unchanged). I made
    sure these are exactly the undrawn pixels: filling the screen with a marker colour before each picture showed the
    marker at those positions and nowhere else. After that step the reference was regenerated and has stayed identical
    since then, single- and multi-threaded.
  * `-framedump` at tics 0 and 3000 gives identical files for the multi-threaded build, the `-threads 1` build and the
    first version.
  * Non-default views (`-screenblocks 3/10/11`, `-detail 1`, `-screenblocks 7 -detail 1`, first 1500 tics of fd1 DEMO3)
    are identical to the first version.
* A clean clone builds with `cargo build --release` and gives the same hash and video.

## Times

Each number is the sum over the 8 demos, run one after the other as separate programs, measured with `tools/bench.sh`
(wall clock). "All threads" means no `-threads` option (96 hardware threads). Noise between runs is about ±0.02 s for
the short totals and ±0.1 s for the single-thread video total.

| step | change | nodraw, all | video, all | nodraw, 1 thread | video, 1 thread |
|---|---|---|---|---|---|
| 1 | simple, correct, single-threaded version | 0.63 | 7.98 | 0.63 | 7.98 |
| 2 | pictures drawn on worker threads (`-threads`), compact snapshots with deltas, precomputed view border | 0.65 | 1.73 | 0.64 | 8.19 |
| 3 | WAD memory-mapped into the arena instead of read and copied twice | 0.51 | 1.47 | 0.51 | 7.54 |
| 4 | point-in-subsector grid shortcut, compact data for sight checks | 0.46 | 1.45 | 0.46 | 7.25 |
| 5 | faster palette conversion; column drawers specialised (const generics), bounds checked once per column | 0.46 | 1.45 | 0.46 | 5.37 |
| 6 | AVX-512 palette→RGB conversion (byte permutes); status bar background cached | 0.46 | 1.41 | 0.47 | 4.42 |
| 7 | job ring without system calls, game thread pinned to its own core, unbuffered video writes, snapshot copy with non-temporal stores, shared tables without reference counts | 0.47 | 1.11 | 0.47 | 4.26 |
| 8 | graphics set-up on a helper thread while the game already runs; texture set-up on 16 threads | 0.47 | 0.97 | 0.46 | 4.25 |
| 9 | drawing threads kept off the game thread's L3 cache; animation tables versioned instead of compared | 0.47 | 0.87 | 0.46 | 4.20 |
| 10 | at most 20 drawing threads | 0.47 | 0.80 | 0.46 | 4.22 |
| 11 | AVX-512 span (floor/ceiling) drawer; timing code taken out of hot paths | **0.46** | **0.79** | **0.46** | **4.04** |

Overall: game only 0.63 → 0.46 s (−27 %). Game and pictures 7.98 → 0.79 s (10×) with all threads, and 7.98 → 4.04 s with
one thread.

## What helped

* **Drawing pictures in parallel** (VARIANT §1/§4) was by far the biggest gain. The game thread only makes snapshots, and
  up to 20 threads draw them. The pictures are then written in order.
* **Making the game thread's per-tic work cheaper** once it had become the limit. Drawing is ~100 µs per picture,
  the game ~10 µs per tic, and the snapshot ~5 µs.
  * Snapshots copy only what changes. Sides are copied again only when a switch changes a texture; scrolling walls go as
    a short delta list. Sectors are compared against a private copy and only differences are sent. Animation tables are
    versioned.
  * Non-temporal stores for the per-tic thing list. The buffers come back from the drawing threads, and ordinary stores
    first had to fetch the cache lines from another core (this halved the snapshot cost).
  * The game thread gets a core of its own, and the drawing threads stay off its L3 cache. Before this the game's data was
    pushed out of L3 and the tic took up to 5× longer.
  * A ticket ring instead of `mpsc` + mutex: each picture had cost a futex wake-up of a sleeping thread.
  * Writing the video without `BufWriter`. Copying 192 KB into the buffer under the output lock was the bottleneck.
  * Starting the graphics set-up on a helper thread and spreading the texture set-up over 16 threads. Most of that time
    is page faults on the mapped WAD, and those run in parallel.
  * Capping the drawing threads at 20. More threads only add start-up time and memory traffic, because the game thread
    can't feed them.
* **Start-up:** memory-mapping the 28 MB WAD (pages are read only when touched) cut the start of a `-nodraw` run from
  ~16 ms to ~1.5 ms.
* **Game logic:** a 64×64-unit grid that gives, for each map cell, the BSP node where the point-in-subsector descent must
  start, or the subsector directly. It is exact because the side test is monotone in x and in y within a quadrant
  around the node origin, so if the four corners agree, every point in the cell agrees. Also a compact line array for sight
  checks, with the validcount marks kept apart from the line data.
* **Single-thread drawing:** column drawers specialised per case (masked / translated / low detail) with the range check
  done once per column; an AVX-512 RGB conversion that went from 21 µs to 4 µs per picture; an AVX-512 span drawer
  (gathered texels, colormap by byte permutes); a cached status bar background and view border.

## What didn't help (or was dropped)

* Generic iterator callbacks instead of function pointers (so they can be inlined): no change.
* Reordering `Mobj` fields so the collision fields share one cache line: no change.
* Grid cell sizes of 32 or 128 units instead of 64: no change.
* `MAP_POPULATE` for the WAD in drawing runs: slower (+15 ms), because it faults in the whole file, including sounds and
  music.
* One unaligned 4-byte store per pixel for the RGB conversion: slower than 12-byte chunks (6.5 s vs 5.4 s).
* Profile-guided optimisation: the installed `llvm-profdata` (LLVM 21) can't read the profiles of rustc's LLVM 23.
* Freshly allocated snapshot buffers instead of recycled ones: much slower (page faults on the game thread).
* All 95 threads drawing: ~6 % slower than 16–20.

Two ideas in a row gave less than 3 % on the measured totals, and the profile is now flat. The remaining game thread
time is spread over sight checks (~25 %), collision checks (~20 %), the thinker loop (~20 %) and point-in-subsector
(~9 %). So I stopped there.

## Spec rules that stand in the way of more speed

* **The game is strictly serial** (chapters 01–08): one random table position, thinkers in list order, object numbers by
  rank in arena order, and every tic depends on the one before. The game-only time can't be spread over threads, and with
  pictures, the game thread is the limit (~10 µs game + ~5 µs snapshot per tic, against ~100 µs per picture on 20 threads).
* **Every tic must give a picture** (14: "the picture of every tic", 192,000 bytes of RGB each). With one thread, drawing
  is ~90 % of the time.
* **The exact renderer** (09): the vanilla limits (128 visplanes, 256 drawsegs, 128 sprites, sprite order by stable sort)
  and the texture reads past column ends tie the renderer to the original data layout and to drawing a picture as one
  sequential pass. Splitting one picture over threads, or storing textures transposed or padded for SIMD, would change
  results whenever a limit or an overrun is hit.
* **Sight and collision checks are exact** (05). The results of `P_CheckSight` depend on traversal-specific rounding
  (`divline_side` on the >>16 / >>8 products), so faster geometry (floating point, precomputed visibility) isn't allowed
  except through the reject table.
* **The object arena is append-only** (object numbers in the state check are ranks in arena order). Removed objects stay
  in the arena, so long demos with many shots spread the live objects over up to ~2400 slots.

## Ambiguities and decisions

* **VARIANT §1, undrawn pixels.** They may have any colour. I clear the view window to colour 0 before each picture, so the
  video doesn't depend on the thread count. Without this, each thread would leave whatever it drew last.
* **VARIANT §2, shadows.** "Below or above" is chosen by a 32-bit hash of (game clock, screen x rounded down to the
  detail pair, screen y, the object's arena index). The column is copied before the object is drawn, so the object's
  pixels don't affect each other.
* **VARIANT §3, display draws.** The face has its own draw sequence, reset with the display sequence. Sounds aren't
  played, and their draws don't touch the game sequence.
* **09 §14.2 / 14 (melt).** 14 says "during a screen melt, only the last picture of the tic" is written. The melt runs
  completely within the display of one tic, and its last picture is the full new picture, so the melt never shows in
  `-videoout`/`-framedump`. I don't draw it, and its draws (VARIANT §3, its own sequence) don't affect anything else.
* **14, "pictures are written only while a level is played".** Intermission and finale pictures aren't written. None of
  the 8 demos leaves its level.
* **01 §5 table, button bit 128 with "save the game".** In playback, nothing is saved. Only the pause toggle has an
  effect, and the dead-player/intermission quirk is kept as specified.
* **16, game edition.** The game comes from the IWAD file name, then from its lumps. Ultimate is detected by E4M1 (not by
  the first lump). `-gameversion ultimate/final/final2` forces Ultimate behaviour, and other values force 1.9.
* **08 §4.2, strobe** "otherwise it becomes dark": implemented literally (light ≠ dark → dark), which is also vanilla.
* **15, DEHACKED.** `[STRINGS]` is honoured only after `*allow-extended-strings*`. Text replacement matches by the text's
  key or its patch name. BGFLAT replacements are parsed but not used, because no picture that shows them is ever written.
* **`-threads <n>`** isn't in the spec (BUILD.md asks for it). `n` limits the threads that do work: the game thread counts
  as one, and `n − 1` (at most 20) draw. `-threads 1` does everything on one thread. The graphics set-up uses 16 short-lived
  threads only when `n > 1`.

## Tools

* `tools/verify.sh [args]`: state hash and video MD5 of all 8 demos against `~/work/ref`.
* `tools/bench.sh [args]`: the two measured totals. `tools/bench2.sh nodraw|video [args]`: best of 5 per demo.
* `tools/framediff.py a.rgb b.rgb`: differing frames and pixels.
* `DOOMPROF=1`: phase timings on stderr. `DOOMSAMPLE=file`: a built-in SIGALRM sampling profiler (no `perf` in the
  sandbox), read with `tools/symb.py`.
* `tools/gen_tables.py`: generates `src/tables.rs` from the spec data. `tools/topng.py`, `tools/sheet.py`: picture checks.
