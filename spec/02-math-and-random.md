# 02 — Fixed-point math, angles, tables, random numbers

Sources: `m_fixed.c/h`, `tables.c/h`, `r_main.c` (point-to-angle helpers), `p_maputl.c`
(`P_AproxDistance`), `m_random.c/h`, `m_bbox.c/h`, `m_swap.c/h`, `doomtype.h`.

Everything in this chapter is used by the game simulation, so every bit counts toward
demo sync. Notation follows chapter 00: `int32` arithmetic wraps, `/` truncates toward
zero, `>>` on signed values is arithmetic, `>>` on `uint32` is logical.

## 1. Basic constants

| Name | Value | Notes |
|---|---|---|
| `FRACBITS` | 16 | |
| `FRACUNIT` | 65536 (`1<<16`) | 1.0 in fixed_t |
| `MAXINT` | `0x7FFFFFFF` (2147483647) | `doomtype.h` / `<values.h>` |
| `MININT` | `0x80000000` (−2147483648) | |
| `MAXSHORT` / `MINSHORT` | 32767 / −32768 | |
| `FINEANGLES` | 8192 | |
| `FINEMASK` | 8191 | |
| `ANGLETOFINESHIFT` | 19 | `0x100000000 >> 19 == 8192` |
| `ANG45` | `0x20000000` | |
| `ANG90` | `0x40000000` | |
| `ANG180` | `0x80000000` | |
| `ANG270` | `0xC0000000` | |
| `SLOPERANGE` | 2048 | |
| `SLOPEBITS` | 11 | |
| `DBITS` | `FRACBITS - SLOPEBITS` = 5 | |

`fixed_t` is `int32`. `angle_t` is `uint32` (full circle = 2^32, counter-clockwise,
0 = east / +x, `ANG90` = north / +y). All angle arithmetic is modulo 2^32. Where the
original mixes signed integers into angle expressions (e.g. `angle += (P_Random() -
P_Random()) << 20`), compute the signed `int32` value with wrapping and then reinterpret
its bit pattern as `uint32` before the modular addition.

`ANG45 * k` with a C `int` constant overflows signed arithmetic for k ≥ 4; the original
relies on two's-complement wrap. Implement as `uint32(0x20000000 * k mod 2^32)`. For
negative `k` (e.g. `mthing->angle / 45` of a negative thing angle; the division
truncates toward zero) the same wrap rule applies.

## 2. FixedMul

```
fixed_t FixedMul(fixed_t a, fixed_t b):
    return int32( (int64(a) * int64(b)) >> 16 )      // arithmetic shift, keep low 32 bits
```

- The full 64-bit product is computed, shifted **arithmetically** right by 16 (this
  rounds toward −∞, not toward zero: `FixedMul(-1, 1) == -1`), then truncated to the
  low 32 bits (wraps silently on overflow; no saturation, no error).
- The DOS original used `imul`/`shrd`, which gives the identical result.

## 3. FixedDiv and FixedDiv2

```
fixed_t FixedDiv(fixed_t a, fixed_t b):
    if ( (abs32(a) >> 14) >= abs32(b) )             // signed compare, arithmetic shift
        return ((a ^ b) < 0) ? MININT : MAXINT
    return FixedDiv2(a, b)
```

`abs32(x)` is the C `abs()` on `int32`: `abs32(MININT) == MININT` (it stays negative).
Consequences that must be reproduced:

- `b == 0` and `a != MININT`: `abs32(a)>>14 >= 0` is true, so the result is `MAXINT` if
  `a >= 0` (including `a == 0`) and `MININT` if `a < 0`. No error.
- `b == MININT`: `abs32(b) == MININT`, the comparison is always true → saturates:
  `(a ^ MININT) < 0` ⇔ `a >= 0`, so the result is `MININT` for `a >= 0` and `MAXINT`
  for `a < 0`.
- `a == MININT` (and `b != MININT`): `abs32(a)>>14 == -131072`, never `>=` a non-negative
  `abs32(b)`, so it falls through to `FixedDiv2` (see below; may be fatal).
- The saturated sign comes from the **sign bit of `a ^ b`** (a zero operand counts as
  positive): `FixedDiv(0, 0) = MAXINT`, `FixedDiv(0, -5)` does not saturate (guard
  `0 >= 5` false) and returns 0.

```
fixed_t FixedDiv2(fixed_t a, fixed_t b):
    // linuxdoom: c = (double)a / (double)b * FRACUNIT
    //            if (c >= 2147483648.0 || c < -2147483648.0) I_Error("FixedDiv: divide by zero")
    //            return (fixed_t)c          // C cast: truncation toward zero
```

**Exact integer emulation.** For all `int32` inputs, the double computation above yields
exactly the same integer as truncated integer division (a correctly rounded double
quotient cannot cross an integer boundary for |a| < 2^31; proof sketch: the distance of
`a/b` from the nearest multiple of 2^−16 is ≥ 1/(|b|·2^16) while the rounding error is
≤ |a|/|b|·2^−53, which is smaller whenever |a| < 2^37). Therefore implement:

```
fixed_t FixedDiv2(fixed_t a, fixed_t b):
    if b == 0: fatal error "FixedDiv: divide by zero"
    r := int64(a) * 65536
    // error iff the REAL quotient r/b is >= 2^31 or < -2^31
    // (normalise sign so the comparison is exact in int64: 2^31*|b| <= 2^62)
    if b < 0: r := -r; b := -b              // int64 arithmetic, no overflow
    if r >= 2^31 * b or r < -(2^31) * b:
        fatal error "FixedDiv: divide by zero"
    return int32(r / b)                     // int64 division, truncation toward zero
```

The error test is on the real-valued quotient *before* truncation (the original compares
the double), so e.g. a real quotient of −2147483648.5 is an error even though it would
truncate to a representable value. In practice only the `a == MININT` cases below can
reach it.

When called through `FixedDiv`, the guard guarantees no error except when `a == MININT`
and `|b| ≤ 65536` (excluding `b == 65536`, which gives exactly `MININT`), or
`a == MININT, b == 0`. Those cases abort the original program ("FixedDiv: divide by
zero"); a reimplementation should treat them as a fatal error too (they do not occur in
correct demos).

`FixedDiv2` is never called directly from outside `m_fixed.c` in linuxdoom; all callers
use `FixedDiv`.

## 4. Trigonometric tables (`tables.c/h`)

Load the tables from `data/finesine.json` (10240 entries), `data/finetangent.json`
(4096) and `data/tantoangle.json` (2049). **Never regenerate them with floating-point
`sin`/`tan`/`atan`** — the values are not bit-reproducible.

| Table | Size | Index | Meaning |
|---|---|---|---|
| `finesine` | 10240 = 5·FINEANGLES/4 | `angle >> 19` (0..8191) | ≈ `sin((i+0.5)·2π/8192)·65536`; range −65535..65535 (never exactly 0 or ±65536; `finesine[0] = 25`, max 65535 at 2041..2054) |
| `finecosine` | alias | `angle >> 19` (0..8191) | `finecosine[i] ≡ finesine[i + 2048]` (`FINEANGLES/4`), defined in `r_main.c` as a pointer into `finesine`. Indices 8192..10239 of `finesine` exist only so this alias has 8192 valid entries |
| `finetangent` | 4096 = FINEANGLES/2 | `i` (0..4095) | ≈ `tan((i − 2048 + 0.5)·2π/8192)·65536`; `finetangent[0] = −170910304`, `[2047] = −25`, `[2048] = 25`, `[4095] = 170910304`. Covers −90°..+90°; for an angle `a` in that range use index `(a + ANG90) >> 19` (renderer only) |
| `tantoangle` | 2049 = SLOPERANGE+1 | slope 0..2048 | `angle_t` of `atan(i/2048)`; `tantoangle[0] = 0`, `tantoangle[2048] = 0x20000000` (ANG45) |

Canonical use:

```
fine   := angle >> ANGLETOFINESHIFT        // uint32 logical shift → 0..8191
dx     := FixedMul(speed, finecosine[fine])
dy     := FixedMul(speed, finesine[fine])
```

Where the original stores an angle in a **signed** `int` before shifting (a few renderer
sites, e.g. `R_ScaleFromGlobalAngle`), the shift is arithmetic and the index can become
negative; such sites are called out in the chapter that uses them. In game logic the
shift is always on `angle_t` (logical).

### SlopeDiv

```
int SlopeDiv(uint32 num, uint32 den):
    if den < 512: return SLOPERANGE                  // 2048
    ans := uint32(num << 3) / (den >> 8)              // num<<3 WRAPS modulo 2^32; unsigned division
    return (ans <= SLOPERANGE) ? ans : SLOPERANGE
```

- Arguments are **unsigned**; callers pass `int32` values whose bit pattern is
  reinterpreted (relevant only for the `MININT` case below).
- `num << 3` overflows (wraps) for `num ≥ 2^29` (8192 map units). This produces a
  small, wrong slope; it must be reproduced (affects angles between points more than
  8192 units apart along the minor axis).
- If `den < 512` (less than 1/128 map unit), the result is 2048 regardless of `num`
  (→ a 45° answer even when `num == 0`).

## 5. R_PointToAngle, R_PointToAngle2

`R_PointToAngle(x, y)` measures from the renderer globals `viewx, viewy`.
`R_PointToAngle2(x1, y1, x2, y2)` **assigns `viewx := x1; viewy := y1`** and then returns
`R_PointToAngle(x2, y2)`. Game logic only ever calls `R_PointToAngle2`; the renderer
re-sets `viewx/viewy` in `R_SetupFrame` before each frame, so the clobbering has no
visible effect as long as the renderer does the same. A reimplementation may implement
`PointToAngle(x1,y1,x2,y2)` as a pure function.

```
angle_t R_PointToAngle(fixed_t x, fixed_t y):
    x := x - viewx            // int32 wrapping subtraction
    y := y - viewy
    if x == 0 and y == 0: return 0
    T := tantoangle; S := SlopeDiv
    if x >= 0:
        if y >= 0:
            if x > y:  return T[S(y, x)]                       // 0   .. 45°
            else:      return ANG90 - 1 - T[S(x, y)]           // 45° .. 90°
        else:
            y := -y                                             // int32 negate (wraps for MININT)
            if x > y:  return 0 - T[S(y, x)]                   // −45° .. 0   (mod 2^32)
            else:      return ANG270 + T[S(x, y)]              // 270°.. 315°
    else:
        x := -x
        if y >= 0:
            if x > y:  return ANG180 - 1 - T[S(y, x)]          // 135°.. 180°
            else:      return ANG90 + T[S(x, y)]               // 90° .. 135°
        else:
            y := -y
            if x > y:  return ANG180 + T[S(y, x)]              // 180°.. 225°
            else:      return ANG270 - 1 - T[S(x, y)]          // 225°.. 270°
```

All returns are `uint32` modulo 2^32. Comparisons `x > y` are **signed** `int32`
comparisons performed after the negations. Note the asymmetric `- 1` in three of the
eight octants and the use of `x > y` (strict) so that `|x| == |y|` falls into the
"else" branch.

Worked consequences (all must match):

- `(x>0, y=0)`, `x ≥ 512`: `T[S(0,x)] = T[0] = 0`. `x < 512`: `T[2048] = ANG45`.
- `(x=0, y>0)`: `x > y` false → `ANG90 − 1 − T[S(0,y)]` = `ANG90 − 1` = `0x3FFFFFFF` for
  `y ≥ 512` (not exactly `ANG90`).
- `(x<0, y=0)`: `ANG180 − 1 − T[S(0,|x|)]` = `0x7FFFFFFF` for `|x| ≥ 512`.
- `(x=0, y<0)`: `ANG270 + T[0]` = `ANG270` for `|y| ≥ 512`.
- `x == y > 0`: `ANG90 − 1 − T[S(x,x)]`; `S(x,x) = (x<<3)/(x>>8)` ≈ 2048 (clamped) →
  `0x1FFFFFFF` typically.
- `x` or `y` equal to `MININT` after subtraction: negation leaves `MININT`; the signed
  comparison and the unsigned reinterpretation in `SlopeDiv` must follow the rules above.

### R_PointToDist (renderer only)

```
fixed_t R_PointToDist(fixed_t x, fixed_t y):
    dx := abs32(x - viewx); dy := abs32(y - viewy)
    if dy > dx: swap(dx, dy)
    angle := (tantoangle[ FixedDiv(dy, dx) >> DBITS ] + ANG90) >> ANGLETOFINESHIFT
    return FixedDiv(dx, finesine[angle])            // finesine used as cosine
```

`FixedDiv(dy, dx)` is in 0..65536 when `dy ≤ dx`, so the index is 0..2048. If `dx == dy
== 0` the original computes `FixedDiv(0,0) = MAXINT` and indexes `tantoangle[0x3FFFFFF]`
(out of bounds; undefined). Only used by `R_StoreWallRange`; does not affect sync.

### R_PointOnSide / R_PointOnSegSide

Documented in chapter 05/09 (they use `FixedMul(node->dy >> FRACBITS, dx)` etc.). Listed
here only because they live in `r_main.c` next to the above.

## 6. P_AproxDistance

```
fixed_t P_AproxDistance(fixed_t dx, fixed_t dy):
    dx := abs32(dx); dy := abs32(dy)
    if dx < dy: return dx + dy - (dx >> 1)
    return dx + dy - (dy >> 1)
```

Octagonal approximation (max error ≈ 12%). Wrapping `int32` addition; `>>` arithmetic
(matters only for `abs32(MININT)`). When `dx == dy`, the second formula is used (same
value).

## 7. Bounding boxes (`m_bbox.c`)

Index constants: `BOXTOP = 0`, `BOXBOTTOM = 1`, `BOXLEFT = 2`, `BOXRIGHT = 3`. A box is
`fixed_t[4]`.

```
M_ClearBox(box):
    box[BOXTOP] := box[BOXRIGHT] := MININT
    box[BOXBOTTOM] := box[BOXLEFT] := MAXINT

M_AddToBox(box, x, y):
    if x < box[BOXLEFT]:       box[BOXLEFT] := x
    else if x > box[BOXRIGHT]: box[BOXRIGHT] := x
    if y < box[BOXBOTTOM]:     box[BOXBOTTOM] := y
    else if y > box[BOXTOP]:   box[BOXTOP] := y
```

**Quirk to preserve:** the `else if`. On a freshly cleared box the first point only sets
`LEFT` and `BOTTOM`; `RIGHT`/`TOP` stay `MININT` until a later point is not less than the
current `LEFT`/`BOTTOM`. A sequence of strictly decreasing x values never sets `RIGHT`.
This feeds `P_GroupLines` (sector sound origin and `blockbox`, chapter 03), so implement
it literally.

## 8. Byte order (`m_swap.h`)

All multi-byte integers in WAD files (and in demo/savegame data) are **little-endian**.
`SHORT(x)` and `LONG(x)` are identity on little-endian hosts and byte swaps otherwise;
`SHORT` yields a **signed** 16-bit value (sign extended when widened), `LONG` a signed
32-bit value. A reimplementation should simply decode little-endian `int16`/`uint16`/
`int32` explicitly at each field as specified in chapter 03 (signedness per field
matters: e.g. node children are `uint16`, almost everything else is `int16`).

## 9. Random numbers (`m_random.c`)

```
rndtable[256]   := data/rndtable.json   (bytes 0..255; rndtable[0] = 0, [1] = 8, [2] = 109, ...)
rndindex  := 0      // menu / cosmetic generator
prndindex := 0      // play-simulation generator

int P_Random():
    prndindex := (prndindex + 1) & 0xFF
    return rndtable[prndindex]

int M_Random():
    rndindex := (rndindex + 1) & 0xFF
    return rndtable[rndindex]

M_ClearRandom():
    rndindex := 0; prndindex := 0
```

- The index is **pre-incremented**: the first `P_Random()` after a clear returns
  `rndtable[1] = 8`, not `rndtable[0]`. The sequence has period 256.
- Return value is an `int` in 0..255 (never negative), so `P_Random() % n` and
  `P_Random() & m` are straightforward.
- The two generators share the table but have independent indices. `M_Random` must
  never be used by game logic, and cosmetic/UI code must never call `P_Random`.
  (Note: some `P_Random` calls *do* only select sounds — `A_Look`, `A_Scream`,
  `A_Chase` active sound — but they still advance the play index and therefore must be
  kept.)
- **When cleared:** only in `G_InitNew` (both indices). `G_InitNew` is reached from
  `G_DoNewGame` (menu new game, `-warp`/autostart), `G_DoPlayDemo` (start of demo
  playback), `G_DoLoadGame` (loading a savegame) and `D_DoomMain` autostart/`-record`.
  It is **not** cleared on level transitions (`G_DoLoadLevel` / `G_WorldDone`) or on
  player death/reborn, and `prndindex` is **not** stored in savegames. A loaded game
  therefore resumes with `prndindex` equal to whatever the level setup consumed after
  the clear (setup spawns the map things — consuming random numbers — before the
  archived thinkers replace them).
- Network consistency (`G_Ticker`, `g_game.c`): when a player has no `mo`, the
  consistency word is `rndindex` (the *menu* index) — an original oddity; irrelevant for
  single-player demo sync.

### Order of evaluation

Many call sites have the form `(P_Random() - P_Random())`. C leaves the order of the two
calls unspecified; the reference DOS executables (and GCC builds of linuxdoom)
evaluate the **left operand first**. A conforming implementation must do:

```
t1 := P_Random(); t2 := P_Random(); value := t1 - t2      // range -255..255
```

Results are then shifted left (`<< 18`, `<< 20`, …); treat that as multiplication by a
power of two in wrapping `int32` (left-shifting a negative value is two's-complement).

Short-circuit operators matter: in `A && P_Random() < n` the call happens only when `A`
is true; in `P_Random() > 200 || cond` the call always happens.

### P_Random call-site index

Every direct call of `P_Random` in linuxdoom-1.10 (grep), in source order within each
file. "×2" means a `(P_Random() - P_Random())` pair (left first). Conditions summarise
when the call is reached; the owning chapter gives full context.

**Implicit call:** `P_SpawnMobj` (p_mobj.c) calls `P_Random()` **once for every object
spawned** (`mobj->lastlook = P_Random() % MAXPLAYERS`), so every spawn listed elsewhere
(missiles, puffs, blood, fog, map things, players, item respawns, …) consumes one value
at that point in its sequence.

| File | Function | Expression | Notes / when reached |
|---|---|---|---|
| g_game.c | `G_DeathMatchSpawnPlayer` | `P_Random() % selections` | up to 20 tries, one per try (then `P_SpawnPlayer` → spawn) |
| p_enemy.c | `P_CheckMissileRange` | `P_Random() < dist` | after LOS/reaction checks |
| p_enemy.c | `P_TryWalk` | `movecount = P_Random() & 15` | only if `P_Move` succeeded |
| p_enemy.c | `P_NewChaseDir` | `P_Random() > 200 \|\| …` | always when reached (first operand) |
| p_enemy.c | `P_NewChaseDir` | `P_Random() & 1` | search direction choice, when earlier tries failed |
| p_enemy.c | `A_Look` | `sfx_posit1 + P_Random()%3` | seesound is posit1/2/3 |
| p_enemy.c | `A_Look` | `sfx_bgsit1 + P_Random()%2` | seesound is bgsit1/2 |
| p_enemy.c | `A_Chase` | `activesound && P_Random() < 3` | only if `info->activesound != 0` |
| p_enemy.c | `A_FaceTarget` | ×2 `<< 21` | only if target has `MF_SHADOW` |
| p_enemy.c | `A_PosAttack` | ×2 `<< 20`; then `(P_Random()%5+1)*3` | angle first, damage second |
| p_enemy.c | `A_SPosAttack` | per pellet (3): ×2 `<< 20`, then `%5` damage | |
| p_enemy.c | `A_CPosAttack` | ×2 `<< 20`, then `%5` damage | |
| p_enemy.c | `A_CPosRefire` | `P_Random() < 40` | after `A_FaceTarget` |
| p_enemy.c | `A_SpidRefire` | `P_Random() < 10` | after `A_FaceTarget` |
| p_enemy.c | `A_TroopAttack` | `(P_Random()%8+1)*3` | melee only |
| p_enemy.c | `A_SargAttack` | `((P_Random()%10)+1)*4` | melee only |
| p_enemy.c | `A_HeadAttack` | `(P_Random()%6+1)*10` | melee only |
| p_enemy.c | `A_BruisAttack` | `(P_Random()%8+1)*10` | melee only |
| p_enemy.c | `A_Tracer` | `th->tics -= P_Random()&3` | smoke; after `P_SpawnPuff` and smoke spawn; only when `(gametic & 3) == 0` |
| p_enemy.c | `A_SkelFist` | `((P_Random()%10)+1)*6` | melee only |
| p_enemy.c | `A_Scream` | `sfx_podth1 + P_Random()%3` | deathsound podth1/2/3 |
| p_enemy.c | `A_Scream` | `sfx_bgdth1 + P_Random()%2` | deathsound bgdth1/2 |
| p_enemy.c | `A_BrainScream` | per x step: `z = 128 + P_Random()*2*FRACUNIT`; spawn; `momz = P_Random()*512`; `tics -= P_Random()&7` | |
| p_enemy.c | `A_BrainExplode` | ×2 `*2048` (x); `z` as above; spawn; `momz`; `tics&7` | |
| p_enemy.c | `A_SpawnFly` | `r = P_Random()` | after fog spawn, before monster spawn |
| p_inter.c | `P_KillMobj` | `target->tics -= P_Random()&3` | after death state set; (item drop spawn follows) |
| p_inter.c | `P_DamageMobj` | `… && (P_Random()&1)` | "fall forwards": last term of `&&` chain |
| p_inter.c | `P_DamageMobj` | `P_Random() < painchance && !SKULLFLY` | always when target survives |
| p_lights.c | `T_FireFlicker` | `(P_Random()&3)*16` | when count reaches 0 |
| p_lights.c | `T_LightFlash` | `(P_Random()&mintime)+1` / `(P_Random()&maxtime)+1` | one per toggle |
| p_lights.c | `P_SpawnLightFlash` | `(P_Random()&maxtime)+1` | level setup (sector special 1) |
| p_lights.c | `P_SpawnStrobeFlash` | `(P_Random()&7)+1` | only if `!inSync` (specials 2, 3, 4 at setup; also `EV_StartLightStrobing`) |
| p_map.c | `PIT_CheckThing` | `((P_Random()%8)+1)*damage` | skull slam |
| p_map.c | `PIT_CheckThing` | `((P_Random()%8)+1)*damage` | missile impact |
| p_map.c | `PIT_ChangeSector` | ×2 `<<12` momx, then ×2 `<<12` momy | crush blood, after blood spawn |
| p_mobj.c | `P_ExplodeMissile` | `tics -= P_Random()&3` | |
| p_mobj.c | `P_MobjThinker` | `P_Random() > 4` | nightmare respawn check, only after movecount/leveltime checks |
| p_mobj.c | `P_SpawnMobj` | `lastlook = P_Random() % MAXPLAYERS` | **every spawn** |
| p_mobj.c | `P_SpawnMapThing` | `tics = 1 + P_Random() % tics` | only if spawned `tics > 0` |
| p_mobj.c | `P_SpawnPuff` | ×2 `<<10` (z); spawn; `tics -= P_Random()&3` | |
| p_mobj.c | `P_SpawnBlood` | ×2 `<<10` (z); spawn; `tics -= P_Random()&3` | |
| p_mobj.c | `P_CheckMissileSpawn` | `tics -= P_Random()&3` | |
| p_mobj.c | `P_SpawnMissile` | spawn; then ×2 `<<20` | fuzz only if dest has `MF_SHADOW` |
| p_plats.c | `EV_DoPlat` | `status = P_Random()&1` | `perpetualRaise` type only |
| p_pspr.c | `A_Punch` | `(P_Random()%10+1)<<1`; ×2 `<<18` | damage first |
| p_pspr.c | `A_Saw` | `2*(P_Random()%10+1)`; ×2 `<<18` | damage first |
| p_pspr.c | `A_FirePlasma` | `flashstate + (P_Random()&1)` | before missile spawn |
| p_pspr.c | `P_GunShot` | `5*(P_Random()%3+1)`; ×2 `<<18` if `!accurate` | |
| p_pspr.c | `A_FireShotgun2` | per pellet (20): `5*(P_Random()%3+1)`; ×2 `<<19` angle; ×2 `<<5` slope | in that order |
| p_pspr.c | `A_BFGSpray` | `(P_Random()&7)+1` ×15 per target | only for rays that found a target (after the MT_EXTRABFG spawn) |
| p_spec.c | `P_PlayerInSpecialSector` | `!ironfeet \|\| P_Random()<5` | sector special 4/16; called **only when the player has the radiation suit**, every tic standing there |

No other source file calls `P_Random`. `M_Random` is called only by `f_wipe.c`,
`s_sound.c` (pitch variation), `st_stuff.c` (face), `wi_stuff.c` (intermission
animations).

## Quirks to preserve

1. `FixedDiv` saturates to `MAXINT`/`MININT` when `(abs(a)>>14) >= abs(b)` (including
   division by zero) using C `abs`, so `MININT` inputs behave as described in §3.
2. `FixedMul` rounds toward −∞ (arithmetic shift), wraps on overflow.
3. `SlopeDiv`: `den < 512` → 2048; `num<<3` wraps in 32 bits.
4. `R_PointToAngle`: the `−1` in three octants; strict `x > y`; `R_PointToAngle2`
   overwrites `viewx/viewy`.
5. `M_AddToBox` uses `else if`.
6. `P_Random` pre-increments; cleared only by `G_InitNew`; not saved in savegames.
7. `(P_Random() - P_Random())` evaluates left first.
8. `finecosine` is an alias offset 2048 into `finesine`; tables come from data files.

## Verification

- `FixedMul(3<<16, 5<<16) == 15<<16`; `FixedMul(-1, 1) == -1`;
  `FixedMul(0x7FFFFFFF, 0x7FFFFFFF) == -65536` (product `0x3FFFFFFF00000001`, `>>16` =
  `0x3FFFFFFF0000`, low 32 bits `0xFFFF0000`).
- `FixedDiv(1<<16, 0) == MAXINT`; `FixedDiv(-1, 0) == MININT`; `FixedDiv(0,0) == MAXINT`;
  `FixedDiv(1<<16, 3<<16) == 21845`; `FixedDiv(-(1<<16), 3<<16) == -21845` (truncation
  toward zero); `FixedDiv(0x7FFFFFFF, 0x20000) == 1073741823` (guard `131071 >= 131072`
  is false; real quotient 1073741823.5 truncates); `FixedDiv(0x7FFFFFFF, 0x1FFFF) == MAXINT`
  (guard true).
- `SlopeDiv(0, 100) == 2048`; `SlopeDiv(0x20000000, 0x40000000) == 0` (wrap of `num<<3`).
- With `viewx = viewy = 0`: `R_PointToAngle(1<<16, 0) == 0`;
  `R_PointToAngle(0, 1<<16) == 0x3FFFFFFF`; `R_PointToAngle(-(1<<16), 0) == 0x7FFFFFFF`;
  `R_PointToAngle(0, -(1<<16)) == 0xC0000000`; `R_PointToAngle(100, 0) == 0x20000000`.
- First 5 values of `P_Random()` after `M_ClearRandom()`: 8, 109, 220, 222, 241; the
  256th call returns 0 and the 257th returns 8 again.
- `P_AproxDistance(3<<16, 4<<16) == (3+4-1.5)<<16 == 360448`.
- Box: clear, add (5,5): `LEFT=5, BOTTOM=5, RIGHT=TOP=MININT`.
- Demo test (chapter 13): any off-by-one in RNG consumption desyncs within the first
  few seconds of `DEMO1`.
