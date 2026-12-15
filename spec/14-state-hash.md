# 14 — Per-tic state hash (conformance instrumentation)

Every implementation built from this spec **must** be able to emit a hash of the game
state after every tic. Hashes from different implementations (and from the instrumented
reference port, see chapter 13) are compared tic by tic: the first differing tic and the
first differing **section** locate a desync to one subsystem. Hashing never changes game
state and never calls `P_Random`.

The definition uses only 32-bit unsigned arithmetic so it is identical in Rust, WAT,
WGSL, Forth or C.

## Hash function: FNV-1a, 32-bit, over little-endian bytes

```
FNV_OFFSET = 0x811C9DC5, FNV_PRIME = 0x01000193   (all math mod 2^32)

h_new()            -> 0x811C9DC5
h_byte(h, b)       -> (h XOR b) * 0x01000193            (wrapping u32 multiply)
h_i32(h, v)        -> feed the 4 bytes of v as two's-complement little-endian, low byte first
h_bool(h, v)       -> h_i32(h, v ? 1 : 0)
```

Every value below is fed with `h_i32` (sign-extended to 32 bits if narrower), in exactly
the listed order. "idx(p)" of a pointer to an mobj means the 0-based position of that
mobj in the **mobj enumeration** (below), or −1 if the pointer is null or points at a
removed mobj. A state reference is its index in `states.json`; a removed/none psprite
state is −1.

## When a hash is taken

After each complete call of `G_Ticker` **during which `gamestate == GS_LEVEL` held at the
end of the call**. Tics in intermission, finale or demo screens produce no line. The
record is taken after `P_Ticker` has run (so `leveltime` has already been incremented).

## Mobj enumeration

Walk `thinkercap` from `thinkercap.next` to the end. A thinker counts if its function is
`P_MobjThinker` (removed thinkers, whose function is the "−1" marker, are skipped even if
still linked). Index them 0, 1, 2, … in walk order. This order is part of the original's
behavior (chapter 04), so a conforming engine reproduces it exactly.

## Sections

Each section has its own hash, started fresh with `h_new()`.

### R — random state
`h_i32(prndindex)` (0..255). (Also printed raw.)

### P — players
For `i` in 0..3: `h_bool(playeringame[i])`; if in game:
`playerstate, idx(mo), mo.x, mo.y, mo.z, mo.angle (as u32 bits), mo.momx, mo.momy, mo.momz,
viewz, viewheight, deltaviewheight, bob, health, armorpoints, armortype, readyweapon,
pendingweapon, ammo[0..3], maxammo[0..3], weaponowned[0..8], cards[0..5], powers[0..5],
backpack, killcount, itemcount, secretcount, damagecount, bonuscount, extralight,
fixedcolormap, refire, attackdown, usedown, cheats, idx(attacker),
psprites[0].state, psprites[0].tics, psprites[0].sx, psprites[0].sy,
psprites[1].state, psprites[1].tics, psprites[1].sx, psprites[1].sy`.

### M — mobjs
`h_i32(count)` then, for every mobj in enumeration order:
`type, x, y, z, angle, momx, momy, momz, floorz, ceilingz, radius, height, health,
state, tics, sprite, frame, flags, movedir, movecount, reactiontime, threshold,
lastlook, idx(target), idx(tracer), player index (0..3, or −1)`.

### S — sectors
For every sector in map order:
`floorheight, ceilingheight, lightlevel, special, tag, floorpic, ceilingpic,
specialdata != null (as bool), soundtraversed, idx(soundtarget)`.
`floorpic`/`ceilingpic` are flat numbers as defined in chapter 03 (index from `F_START`).

### L — lines and sides
For every line in map order: `special, flags & ~0x100` (the `ML_MAPPED` bit is
cleared before hashing: the renderer sets it when a wall is drawn, so it depends on
whether frames are drawn and must not affect the hash). Then for every side in map order:
`textureoffset, rowoffset, toptexture, bottomtexture, midtexture` (texture numbers per
chapter 03; 0 = none).

### T — special thinkers
Walk the thinker list again, same order, skipping mobjs and removed thinkers. A plat or
ceiling that is in stasis (its thinker function temporarily null, see chapter 08) is
still in the list and **is** hashed. For each, `kind` then its fields in exactly this
order (`sector` = sector index; enums and booleans as their integer value):

| kind | thinker | fields after `kind` |
|---|---|---|
| 1 | vldoor | type, sector, topheight, speed, direction, topwait, topcountdown |
| 2 | floormove | type, crush, sector, direction, newspecial, texture, floordestheight, speed |
| 3 | ceiling | type, sector, bottomheight, topheight, speed, crush, direction, tag, olddirection |
| 4 | plat | sector, speed, low, high, wait, count, status, oldstatus, crush, tag, type |
| 5 | lightflash | sector, count, maxlight, minlight, maxtime, mintime |
| 6 | strobe | sector, count, minlight, maxlight, darktime, brighttime |
| 7 | glow | sector, minlight, maxlight, direction |
| 8 | fireflicker | sector, count, maxlight, minlight |

Plus, at the end: `h_i32(numspechit)`.

### ALL
`h_new()` fed with `leveltime, gametic, gameepisode, gamemap` then the six section hashes
in the order R, P, M, S, L, T.

## Output format

One ASCII line per hashed tic, `\n`-terminated, lower-case hex, 8 digits:

```
<gametic> E<ep>M<map> <leveltime> R=<2 hex digits, raw prndindex> P=<8> M=<8> S=<8> L=<8> T=<8> ALL=<8>
```

`<gametic>` is the value before this tic's increment: the first line of a demo has gametic 0 and
leveltime 1.

Example shape: `1204 E1M1 1205 R=3f P=0a1b2c3d M=... S=... L=... T=... ALL=...`

## Command-line interface every implementation must offer

| Option | Meaning |
|---|---|
| `-iwad <file>` | the IWAD |
| `-playdemo <lump-or-file>` | play a demo, then exit |
| `-nodraw` | skip rendering and audio (headless; must not change game state) |
| `-statehash <file>` | write one line per hashed tic as above |
| `-statedump <tic>` | additionally write, for that gametic, every field above as JSON (`{"P":[...],"M":[...],...}` with field names as listed) to `<file>.<tic>.json`, for field-level diffing |
| `-maxtics <n>` | stop after n tics (benchmark time limits) |

## Scoring (used by the benchmark's scorer)

For a demo with reference hash file `ref` and candidate `cand`:
**sync tics** = number of leading lines identical in both; **synced** = all lines identical
and the same count. A desync is reported as the first differing line plus the first
differing section letter (R, then P, M, S, L, T order), which names the chapter to
inspect: R → 02/all RNG sites, P → 04/07, M → 04/05/06/07, S/T → 08, L → 08.

## Frame output (rendering tests and videos)

| Option | Meaning |
|---|---|
| `-framedump <tic> <file>` | write the frame belonging to hash line `<tic>` (gametic as printed) as 64000 bytes of 320×200 palette indices (row-major) followed by the 768-byte RGB palette in effect for that frame (after gamma level 0 and `& 0xFC` per channel, as the VGA did) |
| `-videoout <file>` | write raw RGB24 frames, 320×200, **exactly one per hashed tic**, in tic order: for each tic, the last frame displayed after that tic ran (during a screen melt several frames are shown per tic; only the last one counts). Encode with `ffmpeg -f rawvideo -pix_fmt rgb24 -s 320x200 -r 35 -i <file> -vf scale=1280:960:flags=neighbor -c:v libx264 -pix_fmt yuv420p out.mp4` |

Frame view size: the reference frames use the built-in defaults `screenblocks 9` and
high detail (`detaillevel 0`). Offer optional overrides `-screenblocks N` and `-detail 0|1`.
Frames are written only while `gamestate == GS_LEVEL` (no frames for intermission, finale
or title screens).

The first tic of a demo (hash line gametic 0) is **never displayed** in the original: the first
frame appears only after the second tic. Write no frame for it, so a demo with N hash lines yields
N−1 frames. A level that restarts later in the demo (the player died and respawns) **does** show its
first tic.

A frame "belongs" to tic T when it is displayed after the tic with hash line gametic T has
run and before the next tic runs. Rendering must never change game state: the hash file
of a run with rendering must be identical to one with `-nodraw`.

The reference implementation used for scoring supports both options.
