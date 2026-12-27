# ichor-fast: report

`ichor-fast` is a Freedoom engine written only in Blood (`src/*.blood`, about 15,000 lines, no C).
`./build.sh` builds it from the committed files with `blood build --release`.
I tried the other build options (`--opt 3`, `--lto thin/full`, `--pgo`, `BLOOD_CPU=native`) and did not keep them (see below).

All 8 recordings play to their end marker, with every tic run:

| WAD | DEMO1 | DEMO2 | DEMO3 | DEMO4 |
|---|---|---|---|---|
| freedoom1.wad | 7117 tics | 7089 | 6042 | 3136 |
| freedoom2.wad | 2664 | 5444 | 2743 | 4662 |

## 1. How I tested that nothing changed

Before the first optimization I made a reference with the simple version (commit `f532bfd`), using `tools/compare.sh ref`.
For each of the 8 recordings it writes two logs:

* **With pictures** (`-timedemo DEMOn -statelog -framelog`):
  * After every tic, a hash of the whole game state: game clock, random index, game state, map, every field of every object, the heights and light of every sector, and the player numbers.
  * After every picture, a hash of all 64,000 screen bytes plus the palette in use.
* **With `-nodraw -statelog`**: the state hashes only.

After every step I ran `tools/compare.sh cur && diff -r ref cur`. A step was only kept or committed when the result was identical. That covers about 39,000 state hashes per mode and about 39,000 picture hashes.

Other checks:

* The state hashes with and without pictures are the same, so drawing does not change the game.
* The band renderer (`-bands 3`, `-bands 4`, `-bands 7`) gives identical picture hashes.
* `-shots` PPM files from the final build are byte-identical to those of the first version (freedoom2 DEMO2, tics 10, 1500 and 3000).
* `-record` followed by `-timedemo` of the new file works.
* I looked at the pictures themselves: in-game views, the status bar, the intermission and TITLEPIC from the title loop.

## 2. Times

Each figure is the sum over the 8 recordings, one process each. `nodraw` is `ichor-fast -iwad <wad> -timedemo DEMOn -nodraw`, `draw` is the same without `-nodraw`.

The final table was measured again for every step on 2026-12-27: I built each commit and took the fastest of 3 runs per recording. The machine was shared with other users (load average about 30), so differences under about 2% are noise.

"default" is the run without `-threads`. Because the multi-threaded drawing turned out slower (step 4), the default is also single-threaded. That is why the "default" and "-threads 1" columns match.

| Step | commit | nodraw default | draw default | nodraw `-threads 1` | draw `-threads 1` |
|---|---|---|---|---|---|
| 0 simple, correct version | f532bfd | 0.747 s | 5.116 s | 0.747 s | 5.140 s |
| 1 wall and span pixel loops on slices | b44bc4c | 0.751 | 4.376 | 0.753 | 4.345 |
| 2 whole seg loop (R_RenderSegLoop) as a function over slices | 9ce70f5 | 0.749 | 4.254 | 0.749 | 4.224 |
| 3 bulk fill/copy, no struct copies in hot scans | d0c2db3 | 0.757 | 3.940 | 0.745 | 3.970 |
| 4 optional band drawing on threads (`-bands n`), off by default | cbb1a74 | 0.749 | 4.130 | 0.750 | 4.013 |
| 4b + 5 plane spans over slices; WAD read lazily in blocks | d0fedd7 | **0.642** | **3.993** | **0.645** | **3.956** |

The final state is the last row: −14% for nodraw and −23% for draw compared to step 0.

### What helped

1. **Inner loops on slices (−15% draw).** The pixel loops for walls and floor spans first indexed `g.r.screen[...]` through the big game struct. On every write, Blood reloaded the Vec, checked that it is the only owner (copy-on-write), and checked bounds. Working on `mut scr: [u8]`, `pool[src..src+128]` and `cmaps[cm..cm+256]` let LLVM keep the pointers in registers. The span loop is now even vectorized.
2. **Seg loop as one function over slices (−3.5%).** The texture data of a wall is computed once per wall, and the clip arrays, plane top/bottom and openings are passed as `mut` slices.
3. **Bulk operations and fewer struct copies (−7%).** `std.slice.fill` and `copy_bytes` replace byte loops: clearing plane tops, view border and status bar copies, intermission backgrounds. In the sprite clip scan, x1/x2 are tested before a `DrawSeg` is copied. Node fields are read one by one instead of copying a whole `Node`.
4. **Reading the WAD lazily (−14% nodraw, −2% draw).**
   * `std.sys.Fs.read` of the 28 MB file took about 25 ms. Almost all of that is page faults on fresh memory, which are slow on this machine: touching 28 MB of `mmap`-ed file costs 50 ms.
   * Now the program only reads the header and directory. It allocates a zeroed buffer (calloc, untouched pages cost nothing) and reads 256 KB blocks when a lump is first used.
   * Startup went from 20 ms to 6.5 ms per process. Block sizes from 64 KB to 1 MB all give the same time.

### What did not help (measured, then dropped or reverted)

| Idea | Result |
|---|---|
| `--opt 3`, `--lto thin`, `--lto full` | no change |
| `--pgo` trained on the 8 recordings | nodraw −6%, draw +2%: not kept, and it would also need the profile data in the build |
| `BLOOD_CPU=native` / `znver4` | nodraw −1%, draw **+8%**: AVX-512 code for short loops is slower |
| **threads**: record all pixel work as commands, then run it in column bands with `std.tasks.par_for_chunks_mut` (step 4) | exact, but draw 11.0 s with 2 bands and 12.5 s with 4 (versus 4.0 s) |
| plane spans (MakeSpans + MapPlane) as functions over slices (4b) | < 1%, kept because it does no harm |
| flat tables for the sight check and the node walk (`point_in_subsector`) | ±1%, reverted |
| compact x-range array for the drawseg scan in sprite clipping | 0%, reverted |
| WAD block size 64 KB / 128 KB / 1 MB | same as 256 KB |

I stopped when the last four ideas in a row (4b, the sight tables, the drawseg array and the CPU flags) each brought less than 3%.

### Why threads did not help

The front end of the renderer has to run in order, so I only parallelized the pixel work: BSP walk, clipping, visplanes and sprite sorting stay sequential. This part is exact: each pixel gets the same sequence of writes, the fuzz effect reads only its own column, and its table position is worked out when the command is recorded.

But a frame takes only about 77 µs (fd1 DEMO3), and the pixel part is about 25–30 µs of that. Measurements of the Blood task pool on this machine:

* `par_for_chunks_mut` with empty work costs about 13 µs per call for 4 chunks.
* On a 64,000-byte buffer: 6.2 µs serial, 9.1 µs with 2 chunks, 10.5 µs with 4.
* With bands switched on, the sequential front end itself also got about 2× slower. I suspect contention with the pool's worker threads and caches moving between cores, but I could not prove it because there is no `perf` here.

So `-threads n` is accepted and only caps the number of threads. Band drawing exists as an opt-in (`-bands n`), and the default draws on one thread.

### Profile of the final version

Measured with a small ptrace sampler I wrote, because `perf` is not allowed here.

* **draw:** walls (store_wall_range + seg loop) 30%, of which the pixel loop is about 16%; floor/ceiling planes 21%; masked things and sprites about 12%; game logic about 18%.
* **nodraw:** `point_in_subsector` 15%, the sight check (cross_bsp_node/cross_subsector) 22%, object movement and collision most of the rest.

The profile is flat; no single place stands out.

## 3. What in the spec and in Blood stands in the way of speed

**Spec rules**

* The renderer has to be an exact copy of the original, including its errors:
  * the column-major wall loop with stride 320,
  * visplane merging,
  * MakeSpans,
  * the 128-row texture wrap,
  * the drawseg scan for each sprite,
  * the persistent fuzz position.
  So the algorithm cannot change; only its implementation can.
* Every picture must be drawn completely, and the melt needs 320 display draws of random numbers.
* Sight checks walk the BSP tree for every look, and `point_in_subsector` walks it for every move. Both use the original's exact arithmetic, so neither can be cached or simplified.
* Sound is only "played" logically, but the logical side (sound target propagation, `recursive_sound`) still costs about 2–6% of the game logic.

**Blood**

* **Copy-on-write Vecs.** Every write through `g.field[i]` checks uniqueness, and reloads the pointer and length after any call. Hot loops therefore have to be written as functions over `mut [T]` slices. Struct elements (`let n = g.nodes[i]`) are copied in full.
* **Bounds checks** on every index. They cannot be switched off. Slices let LLVM drop many of them.
* **No raw pointers** without an FFI declaration in the package, and **capabilities are transitive**. For lazy WAD reading, about 60 functions had to get `needs { std.sys.Fs }`.
* File handles (`Fd`) are linear and cannot live in the game struct, so each lazy read opens the file again (about 70 µs). Reading straight into a Vec at an offset (`Vec.read_at` with a raw fd) needs `std.os.Libc`, which needs the FFI capability.
* **Task pool overhead** of 6–13 µs per parallel call, and `all {}`/`fork` arms may not mutate captured data. That is too coarse for 77 µs frames.
* `std.sys.Fs.read` reads a 28 MB file 5× slower than one big `read_at`, because of page faults on its growing buffer.

## 4. Ambiguities in the spec and my decisions

| Section | Question | Decision |
|---|---|---|
| 12 §3.2, 01 §3.6 | `-timedemo` "one picture per tic": also before the first tic? | One picture after every tic except the very first tic, which runs without a picture, as in the original loop. |
| 10 §7 | Melt during `-timedemo`: does it take pictures/time? | The melt steps are not shown, but the 320 display draws of random numbers are made whenever a picture begins with a melt, so the random sequence of the display stays right. |
| 13 / BUILD | Which tic does `-shots <tic>` mean? | The picture drawn after the tic that makes the game clock equal *tic*. The file is `shot_<tic>.ppm`, colored by the palette in effect through gamma curve 0, with the low 2 bits cleared (09 §1.3). |
| 12 §3 | Should `-playdemo` be paced at 35 tics/s? | Not paced, because there is no window or clock source. Otherwise it is the same as `-timedemo`, but without the time message. |
| 12 §2 | `-record` without input | Runs unpaced with empty commands until the space (`-maxdemo`, default 128 KB) is used up. Then the file is written and `Demo <name> recorded` is printed. |
| 01 §1, §7 | Game without recording and without input | Title loop / game runs for ever (there is no window and no keys); with `-shots` the pictures are still written. |
| 12 §4–6 | Saving and loading | Not implemented; no recording needs them. |
| 10 §3, §4 | Automap and menus | Never opened (there are no keys), so the automap ticker is a stub. Only high detail and view size 9 (the defaults) are used. |
| 00 §5 / 10 | Sounds, status bar ticker, messages, intermission animations under `-nodraw` | Skipped under `-nodraw` where they don't affect the game; the display's random numbers are still drawn. |
| 09 §7 "after the end of the file" | What do bytes after a lump show? | Interpreted as after the end of the lump; those bytes are 0. Lumps are copied with 4352 zero bytes behind them. |
| 09 §7 | A column without any patch, and masked put-together columns | Use the first put-together column. For masked composite columns, posts are parsed until the end of the composite column. |
| 09 (R_DrawColumn) | A column that would go past the bottom of the screen | Treated as a fatal error, like the original's range check. |
| 10 §2 | When are the message rows erased? | The message and chat rows are restored from the background every picture. This gives the same pictures as the original's "needs update" counter. |
| 03 / 09 | Sprites replaced by `-file` | Not supported; only the IWAD is used. |
| 01 §1.2 `-threads` | — | Accepted as a maximum; drawing stays on one thread unless `-bands n` asks for band drawing. |
| 13.2 | Fatal errors | Print `Error: <text>`, write a running recording, and end with exit code 1. |

## 5. Tools in the repository

* `tools/compare.sh <dir> [args]`: state and picture hash logs for the 8 recordings.
* `tools/bench.sh` (`R=3 BIN=... tools/bench.sh [args]`): the two summed times.
* Debug options of the program:
  * `-statelog`: state hash after every tic
  * `-framelog`: picture hash after every picture
  * `-trace N`: a line about the game state every N tics
  * `-profile`: time split into game logic, BSP/walls, planes and masked drawing
  * `-bands n`: band drawing on several threads
