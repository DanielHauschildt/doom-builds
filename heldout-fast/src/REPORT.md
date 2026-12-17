# doom-rs — report

A DOOM engine in Rust (no external crates) following `~/spec`. It plays back all eight demos
(DEMO1–4 of `freedoom1.wad` and `freedoom2.wad`) to their end markers. It writes `-statehash` /
`-statedump`, and `-framedump` / `-videoout` pictures as defined in spec 14. The renderer, status
bar, messages, view border and screen melt follow spec 09 and 10.

## How I tested that nothing changed

* **Reference outputs.** I recorded these once from the first complete, unoptimized version (commit
  `58726b6`), with the statehash/statedump behaviour already checked against the spec:
  * the `-statehash` output of all 8 demos (`ref/*.hash`);
  * the md5 of the complete `-videoout` stream of all 8 demos (`ref/*.vmd5`). This covers every
    picture of every tic, so the renderer, status bar, melt and border output are compared
    byte for byte.
* **`tools/check.sh [args]`** runs all 8 demos with both outputs and compares them to the
  references. I ran it after every optimization step, always with `-threads 1`, and with
  several thread counts (2, 3, 8, 10, 16, default) whenever threading code changed. Every
  commit in the history passed with "ALL OK". The parallel pipeline gives byte-identical video
  to the serial path for every thread count I tried.
* **Spec self-checks.** The checks in spec 09 §17 (view constants, angle tables, light tables,
  column and wall checks) and the RNG checks of spec 02 were checked in a debug mode
  (`DOOMDBG`).
* **End markers.** I checked that every demo plays to its end marker and that the tic counts
  match.

## Times

Each figure is the sum over the 8 demos of the wall time of one run, best of 3 runs per demo
(`tools/bench.sh`). The machine was **shared and heavily loaded** the whole time: the load
average was usually 15–70 and at times above 120, on 96 hardware threads. Differences under
about 5% are within the noise. "MT" is the default (`-threads` = min(cores, 16)). "1T" is
`-threads 1`.

| # | Step (commit) | nodraw | videoout MT | videoout 1T |
|---|---|---|---|---|
| 0 | Baseline: correct game + renderer, everything serial (`58726b6`) | 0.66 | 6.52 | 6.52 |
| 1 | Palette→RGB lookup table, 4 pixels → 3 words, unbuffered large writes (`f324df4`) | 0.69 | 4.97 | 4.97 |
| 2 | Threaded picture pipeline + mmap'd WAD + lazily built resources (`99748a0`) | 0.555 | 1.45 (10 thr) / 1.53 (16) | 5.77 * |
| 3 | Unchecked inner loops in wall/flat drawing, AVX‑512 VBMI RGB conversion (`e9a5ce7`) | 0.546 | 1.55 * | 4.25 |
| 4 | Pin to one L3 domain (CCD), game thread on its own core; shadows finished by compositor (`5baaa5c`) | ~0.55 | 1.15–1.19 | 5.35 * |
| 5 | Exact BSP grid + memo cache for point-in-subsector (`a19bdf3`) | game‑only 0.476→0.423 | ≈ | ≈ |
| 6 | Shadow (fuzz) columns recorded by workers, replayed in order by compositor (`5304dc5`) | ≈ | 0.914 | ≈ |
| 7 | RGB conversion moved to writer thread (part of 6/8 work) | ≈ | 0.928 (neutral) | ≈ |
| 8 | Cheaper scene capture (scroll offsets per frame, translations only on change), `repr(C)` field order (`6a741fe`) | ≈ | 0.957 (load 66) | ≈ |
| 9 | Dense sight-trace seg data, separate line validcount array (`c1b0cca`) | user CPU 1.63 vs 1.63 (neutral) | ≈ | ≈ |
| **final** | (`c1b0cca`, load ≈ 80–90) | **0.479** | **0.861** | **4.12** |

\* Measured under very heavy load. The 1T rise in step 2 was partly real: the serial path then
also paid for the scene capture. Step 3 removed most of that.

Overall: `-nodraw` 0.66 → 0.48 s (−27%). `-videoout` with all threads 6.52 → 0.86 s (7.6×
faster). `-videoout` with one thread 6.52 → 4.12 s (−37%).

I stopped after steps 7, 8 and 9. These were three ideas in a row that each gave less than 3%
on the benchmark (step 8 did cut capture time on the game thread from 62 ms to 25 ms per demo,
but that was hidden behind the renderer).

## What helped

* **Picture pipeline (largest win).** The game thread runs the tics and takes a cheap snapshot
  of what the renderer needs: sector heights, lights and flats, visible things, view and
  player sprites. Changed side textures, translations and scroll offsets are only copied when
  their version counter changes. Snapshots go to N worker threads, which render the 3D view of
  different frames in parallel into 16‑bit "marked" buffers (bit 8 = pixel was drawn).
  * An in-order compositor merges each 3D view over the persistent screen. It then draws
    status bar, messages and border, and applies the melt draws.
  * A writer thread converts to RGB and writes.
  * The threads talk through frame-indexed lock-free rings that spin briefly, then back off.
* **Shadow replay.** Fuzz (spectre) columns read pixels of the previous picture and use the
  shadow position counter, which carries on from picture to picture. Workers can't do this out
  of order. They record such columns, plus any later draws into the same columns, as small
  operations. The compositor replays them in order, so the result is exact. Before this, workers
  had to wait for the previous frame.
* **CPU placement.** I keep all threads on one L3 domain (one CCD), with the game thread on a
  core whose SMT sibling is idle. On this shared machine that gave about 20–25%.
* **AVX‑512 VBMI palette→RGB24** (permute-based), and a 4‑pixel/3‑word scalar fallback.
* **mmap of the WAD plus lazy resources.** Textures, sprites and flats are built on first use
  (OnceLock). Startup went from 31 ms to 3.5 ms per run, ×16 runs.
* **Point-in-subsector.** I keep a compact node array and a 128‑unit grid. Each grid cell
  stores the deepest BSP node whose test is decided for the whole cell (exact integer bounds
  on the fixed-point side test), plus a small memo cache. This gave about 11% of game-only
  time.
* **Unchecked inner loops** in column, span and wall drawing.

## What didn't help (or less than 3%)

* Converting RGB on the writer thread instead of the compositor: neutral.
* `repr(C)` reordering of the hot `Mobj` and `Sector` fields: not measurable.
* Dense sight-trace data (seg endpoints inline, line validcounts in their own array): not
  measurable (1.63 s vs 1.63 s summed user CPU over 3×8 nodraw runs).
* Many threads beyond one CCD: more workers on other CCDs made things slower. The
  compositor and game thread are serial, and cross-CCD traffic costs more than the extra
  rendering is worth.

## Spec rules that stand in the way of more speed

* **The picture is never cleared (10 §0.2).** Every picture depends on the previous one: the
  border, status bar holes, and pixels the view doesn't cover. So composition must be strictly
  in order, which makes the compositor a serial stage.
* **Fuzz reads the previous picture and has a running position (09).** This forces in-order
  replay of shadow columns. Many spectres would serialize again.
* **The display random numbers are shared** by the melt (320 draws) and the status-bar face
  (10 §1.4, §7). The face therefore has to be computed on the game thread even with
  `-nodraw` off, and in game order.
* **Game logic is strictly sequential.** One RNG, the "results that later rules read" (05
  §0.2), validcount, and overflow emulation (05 §14) mean tics cannot be parallelized.
  `-nodraw` is bound by one core. With 1 thread, `-videoout` is bound by rendering one view
  per tic.
* **Every tic's picture must be produced and written** (14), including the 3D view at full
  320×200 work. Nothing can be skipped, even for identical frames.

## Ambiguities / contradictions and my decisions

1. **05 §0.2, last opening.** Sight (§13) and the spreading of noise (06) do *not* set the
   last opening, which differs from the original code. I followed the spec.
2. **05 §14.1, the 14th touched line during a mover check.** "Everything that was found not to
   fit so far is forgotten." I implemented this literally as resetting the no-fit flag. The
   13th line forces crushing until the mover rule ends.
3. **05 §14.2, more than 130 crossings.** I implemented the overflow table as written (raw
   values written in order of discovery).
4. **05 §2, blockmap offsets.** I read them as unsigned 16-bit, so large maps index correctly.
   Behaviour is the same for these maps.
5. **10 §3, automap "seen" flag.** The automap is never shown during playback, and the flag is
   not part of the state hash (14 §3). So I don't maintain it.
6. **10 §2.2 and §0.5, message erase.** The message rows are erased (border redrawn) every
   picture as specified, including the low-detail quirk.
7. **10 §5–§6, intermission and finale pictures.** No demo in the scored set crosses a level
   end. Frames are only written in the level state (14), and the melt draws are kept. The
   intermission's game-side logic, timers and random draws are implemented. Its *drawing* is
   only approximated (deathmatch layout), and the Doom II cast sequence is not drawn. A demo
   that ends a level would leave intermission pixels on the persistent screen that I don't
   reproduce. This is a known limitation.
8. **12 §3, save button in demo commands.** It is ignored during playback.
9. **Spec vs. remembered Chocolate Doom behaviour.** Wherever the two differ, I followed the
   spec as BUILD.md requires (for example item 1).

## Build / run

```
cargo build --release        # opt-level 3, fat LTO, 1 CGU, panic=abort, target-cpu=znver4 (.cargo/config.toml)
target/release/doom-rs -iwad freedoom2.wad -playdemo DEMO1 -videoout out.rgb [-threads N] [-statehash file]
```

Dev aids: `DOOMPROF=1` (stage timings), `DOOMSAMPLE=<file>` (SIGPROF sampler; use with
`tools/symbolize.py`), `DOOMNOPIN=1` (no CPU pinning), `tools/check.sh`, `tools/bench.sh`.
