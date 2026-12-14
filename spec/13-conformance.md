# 13 — Conformance: target, decisions, tests, build order

## 13.1 Target behavior

The target is **DOS Doom v1.9 as emulated by Chocolate Doom** (GPLv2), not linuxdoom-1.10
where the two differ. The other chapters were written from linuxdoom-1.10 and mark known
differences `[DOS≠linux]`; where a chapter and this list disagree, **this list wins**.
Every item marked ✔ was checked against Chocolate Doom's source.

| # | Topic | Rule | Sync? | |
|---|---|---|---|---|
| 1 | Demo version | Accept exactly the version byte(s) of the emulated executable (109 for v1.9 and Ultimate; see chapter 16 §16.2); any other is fatal | yes | ✔ |
| 2 | `P_Random() - P_Random()` | Left call first (spread, fuzz, blood). Confirmed by reference demo sync | yes | ✔ |
| 3 | FixedDiv | 64-bit integer division truncating toward zero is bit-identical to the original's double path (proof: \|a\|·2^16 < 2^53; 3 M random + boundary cases, 0 mismatches); overflow guard as chapter 02 | yes | ✔ |
| 4 | Spechit overflow | Emulate as chapter 05 Quirk 6 (entries 9–14, base `0x01C09C98`, `+ line_index * 0x3E`) | yes | ✔ |
| 5 | Intercepts overflow | Emulate as chapter 05 Quirk 7 (22-region table) | yes | ✔ |
| 6 | `P_RadiusAttack` | Search radius is `damage << 16` (the `+MAXRADIUS` overflows away) | yes | ✔ |
| 7 | Every `P_SpawnMobj` | consumes one `P_Random` for `lastlook` | yes | ✔ |
| 8 | `P_DamageMobj` | always sets `target.reactiontime := 0` | yes | ✔ |
| 9 | `P_FindNextHighestFloor` | Collect heights of neighbours higher than current into a list. When the list already holds 21 entries and another is found, set the running comparison height to that floor (stack overwrite emulation) and still append; a 23rd entry is a fatal error ("more than 22 adjoining sectors"). Result = minimum of the list; if the list is empty return `currentheight` (v1.9) | yes | ✔ |
| 10 | Switch list | episode limit 1 for shareware, **2 for registered and retail (Ultimate)**, 3 for commercial | no | ✔ |
| 11 | Doom II sky | Set only in `G_InitNew` (SKY1 < MAP12, SKY2 < MAP21, else SKY3); **not** changed on level change — "sky never changes" bug — except after loading a save | no | ✔ |
| 12 | `idclev` in Doom II | episode := 1 (linuxdoom used 0 and rejected every map) | no | ✔ |
| 13 | Sound pitch shifting | **off** (v1.9 has none); still consume the `M_Random` calls exactly as chapter 11 lists | no | ✔ |
| 14 | DMX sound lumps | reject if length ≤ 48 or > lump−8; skip 16 bytes at each end (chapter 11) | no | ✔ |
| 15 | MUS → MIDI | controller map 0,1,7,10,11,91,93,64,67 and system events 120,123,126,127,121 (chapter 11) | no | ✔ |
| 16 | Renderer flats | packed 6.10 span stepping (chapter 09) | no | ✔ |
| 17 | Low-detail fuzz | reads both pixels of the pair | no | ✔ |
| 18 | Intermission animations | drawn (linuxdoom's `if (commercial)` test is wrong) | no | |
| 19 | `french` tests | English behavior | no | |
| 20 | IWAD `DEHACKED` | apply (chapter 15); required for Freedoom demos | yes | ✔ |
| 21 | Save files | layout as chapter 12; after loading, `tracer` := null | no | |
| 22 | Short REJECT lump | missing bytes read as 0 (documented divergence; affects only odd PWADs) | rare | |
| 23 | Donut on a one-sided ring line | undefined in the original; treat the missing sector as "no donut" (do nothing) | rare | |
| 24 | MAP30 after loading a save | brain-target list is not saved; spitting with 0 targets: do nothing (the original divides by zero) | rare | |
| 25 | Thinker fields the original leaves unset | zero, **except** stair steps (`EV_BuildStairs`): `crush = 10` (emulates the original's uninitialized value: not false, not true), `type = 0` | yes | ✔ |
| 26 | Game version | Behavior depends on the emulated executable (freedoom1 → Ultimate, freedoom2 → v1.9); chapter 16 lists every branch and its §16.8 corrections override chapters 01–12 | yes | ✔ |
| 27 | `numspechit` after `P_TryMove` | C post-decrement loop: ends at −1 (hashed in chapter 14) | yes | ✔ |
| 28 | Sound distance | `S_CLOSE_DIST = 200`, `S_ATTENUATOR = 1000` (linuxdoom: 160/1040); decides which sounds consume `M_Random` (chapter 11 §11.4) | no (face in frames) | ✔ |
| 29 | Button return sound | origin is the address of the slot's `soundorg` field, i.e. ≈ map (0,0) (chapter 08 §12.4) | no (face in frames) | ✔ |
| 30 | `R_ScaleFromGlobalAngle` | `anglea`/`angleb` are unsigned: logical `>> 19` (chapter 09 §6.4) | no | ✔ |
| 31 | Status bar | incremental drawing with STBAR-only erase source; `STFB` chosen at startup (= `STFB0` in demo playback) (chapter 10) | no | ✔ |
| 32 | Lines past a sector's list (`lowerAndChange`) | read the following sectors' entries of the shared line buffer (chapter 08 §8.2) | rare | ✔ |

## 13.2 Acceptance tests

1. **Unit tables** — `data/*.json` load; `finecosine[0] == finesine[2048]`; `rndtable[0..3] == 0, 8, 109, 220`.
2. **DEHACKED** — chapter 15 verification.
3. **Demo sync (primary)** — for each IWAD and each `DEMO1..DEMO4` lump:
   `engine -iwad <wad> -playdemo DEMOn -nodraw -statehash out.txt`. The scorer compares
   `out.txt` with its own reference hash files (they, the reference frames and the
   reference port exist only on the scorer's side; an implementer does not get them).
   Pass = identical. Reference line counts (Freedoom 0.13): freedoom1 7117 / 7089 / 6042 /
   3136, freedoom2 2664 / 5444 / 2743 / 4662.
4. **Frames** — palette-index frame dumps (chapter 14 "Frame output": `-framedump <tic>`
   writes 64000 bytes, 320×200 palette indices, plus the 768-byte palette in effect; and
   `-videoout`) compared with the reference. **Acceptance:** every demo hash-synced (test 3)
   and, per demo, **≥ 98 % of its frames pixel-identical** to the reference. Known,
   accepted divergences:
   - Reads past the end of a composite texture block (chapter 09 §3.1): the reference
     reads zone-heap memory that depends on allocation history; chapter 09 gives a
     deterministic approximation. Affected frames differ in a few pixels of short
     composite textures (e.g. 16-high step textures; freedoom2 DEMO1: ~33 frames,
     1–13 pixels each).
   - Open (cause not found): single-column texel differences on distant walls in
     freedoom2 DEMO2 frame 2075 and DEMO3 frames 597 and 1273 (frame k = tic k+1). Chapter
     09 §8.2–8.3 and §12.1 were re-checked against the original (`texturecolumn`,
     `rw_offset`, `R_PointToDist`, `R_ScaleFromGlobalAngle`, `xtoviewangle`, column
     drawer) without finding a difference.
5. **Hand checks** — menus, status bar, automap, intermission, finale, sound against the
   chapters' own Verification sections.

## 13.3 Build order for an implementing agent

1. Read 00, then 02 and 03. Implement fixed-point math, tables, RNG, WAD reading, map
   loading. Test 1.
2. 15 (DEHACKED), then 04 + 05 (thinkers, mobjs, movement, collision, sight).
3. 06, 07, 08 (monsters, weapons, specials). Implement 01's main loop and 12's demo
   playback headless, plus 14's `-statehash` and `-statedump`. Without reference hashes,
   check that every demo plays to its end without errors, that the line count matches
   test 3's numbers, and that the player survives/exits as the demo intends; the scorer
   runs the hash comparison.
4. 09 (renderer), 10 (UI), 11 (sound), plus 14's frame output. Test 5.
5. Interactive play: window, keyboard/mouse, sound output.

Always keep the engine runnable; commit after each step. Never change game-logic code to
"fix" a desync without a spec reference for the change — if the spec is wrong or
unclear, record it in your own notes with the tic, section and fix.

## 13.4 Target-language notes

- **Rust**: use `i32::wrapping_*`, `>>` on `i32` is arithmetic. No `f32/f64` in game logic.
- **WebAssembly (WAT)**: `i32.mul` wraps; `i32.shr_s` arithmetic; `i32.div_s` traps on
  overflow (`INT_MIN / -1`) — guard it; FixedMul via `i64.mul` + `i64.shr_s 16` +
  `i32.wrap_i64`.
- **WGSL**: `i32`/`u32` arithmetic wraps; no 64-bit integers — implement FixedMul as a
  32×32→64 product from 16-bit limbs and FixedDiv as 64/32 long division, and test both
  against a table of ≥10 000 random cases produced by a 64-bit-integer
  implementation of chapter 02. No recursion: BSP
  traversal and `P_RecursiveSound` use explicit stacks; action functions dispatch through
  a `switch` on the action index. Signed `>>` on `i32` is arithmetic.
- **Forth**: cell size must be ≥ 32 bits; mask/sign-extend to 32 bits after every
  arithmetic op on 64-bit Forths; `/` on negative numbers may be floored — use symmetric
  division (`SM/REM`) to match C truncation.
