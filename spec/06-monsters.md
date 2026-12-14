# 06 — Monsters: AI and action functions

Source: `p_enemy.c` (all of it), with the pieces of `p_mobj.c`, `p_map.c`, `p_switch.c`,
`p_doors.c` and `g_game.c` that monster behavior depends on. Notation is as in
`00-conventions.md`. State and type data come from `../data/states.json` and
`../data/mobjinfo.json`; the tables are not repeated here except in the summary in §9.

Each action function below is called by `P_SetMobjState` when an object **enters** a state
whose `action` names it. The same happens with `P_SetPsprite` for weapon states
(chapter 07). **[RNG]** marks every `P_Random()` call, in call order. "Helper RNG" says
how many calls a helper from another chapter makes, so you can count the whole sequence.

---

## 0. Shared definitions

### 0.1 Constants

| Name | Value | Notes |
|---|---|---|
| `MELEERANGE` | `64*FRACUNIT` | |
| `MISSILERANGE` | `32*64*FRACUNIT` (2048 units) | |
| `FLOATSPEED` | `4*FRACUNIT` | |
| `BASETHRESHOLD` | `100` | set in `P_DamageMobj` (chapter 07) |
| `MAXRADIUS` | `32*FRACUNIT` | |
| `MAPBLOCKSHIFT` | `FRACBITS+7` (blocks are 128 units) | |
| `SKULLSPEED` | `20*FRACUNIT` | |
| `FATSPREAD` | `ANG90/8` = `0x08000000` | |
| `TRACEANGLE` | `0x0C000000` | a global `int` in the original |
| `MAXPLAYERS` | 4 | |
| `ML_TWOSIDED` | 4 | linedef flag |
| `ML_SECRET` | 32 | |
| `ML_SOUNDBLOCK` | 64 | |

### 0.2 Directions

```
dirtype: DI_EAST=0, DI_NORTHEAST=1, DI_NORTH=2, DI_NORTHWEST=3,
         DI_WEST=4, DI_SOUTHWEST=5, DI_SOUTH=6, DI_SOUTHEAST=7, DI_NODIR=8

opposite[9] = { WEST, SOUTHWEST, SOUTH, SOUTHEAST, EAST, NORTHEAST, NORTH, NORTHWEST, NODIR }
diags[4]    = { NORTHWEST, NORTHEAST, SOUTHWEST, SOUTHEAST }

xspeed[8] = { FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000 }
yspeed[8] = { 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000 }
```

47000 is an approximation of `FRACUNIT*0.7071` (the exact value would be 46341). Keep 47000:
diagonal steps really are about 1.4% longer.

`movedir` is stored in the mobj as an integer. The angle of direction `d` is `d << 29`
(that is, `d * ANG45`).

### 0.3 Fields used (mobj_t)

`target`, `tracer` (mobj pointers); `threshold`, `reactiontime`, `movecount`, `movedir`,
`lastlook` (ints); `flags`; `angle`; `health`; `info` (the type's mobjinfo record). See chapter 04.
Two of these are set by `P_SpawnMobj`:

- `reactiontime := info.reactiontime`, except on `sk_nightmare`, where it stays 0.
- `lastlook := P_Random() % MAXPLAYERS`. This is **[RNG]**: *every* `P_SpawnMobj` call
  makes exactly one P_Random call. That includes puffs, blood, smoke, fog and missiles.

### 0.4 RNG cost of helpers from other chapters

| Helper | P_Random calls, in order |
|---|---|
| `P_SpawnMobj` | 1 (`lastlook`) |
| `P_SpawnMissile(src,dst,type)` | `P_SpawnMobj` (1); if `dst.flags & MF_SHADOW`, 2 (angle fuzz `(r1-r2)<<20`); `P_CheckMissileSpawn`: 1 (`tics -= r&3`), plus `P_ExplodeMissile`'s 1 (`tics -= r&3`) if the missile is immediately blocked, plus anything that blocked `P_TryMove` call triggers |
| `P_SpawnPuff` | 2 (`z += (r1-r2)<<10`), `P_SpawnMobj` (1), 1 (`tics -= r&3`) |
| `P_SpawnBlood` | 2, `P_SpawnMobj` (1), 1 |
| `P_LineAttack` | a puff or blood spawn (above), then `P_DamageMobj` (chapter 07) on a hit |
| `P_AimLineAttack`, `P_CheckSight`, `P_AproxDistance`, `R_PointToAngle2` | 0 |
| `P_TryMove` | 0 itself; specials it crosses or things it touches may use the RNG |
| `P_DamageMobj` | see chapter 07 (conditional thrust 1, pain 1, death 1 + drops) |
| `P_RadiusAttack` | 0 itself; one `P_DamageMobj` per affected thing |

### 0.5 Evaluation order of `P_Random()-P_Random()`

C does not define which operand of `a - b` is evaluated first. In every expression of the
form `(P_Random() - P_Random())`, implement it as

```
r1 := P_Random(); r2 := P_Random(); value := r1 - r2     // left operand drawn first
```

This is the order the DOS v1.9 executable is believed to use. Chocolate Doom, which is
demo-verified against v1.9, makes the order explicit in the same way. **Flag:** confirm it
with the IWAD demos (chapter 13). If it were wrong, every spread and fuzz angle would
change sign. `value` is a signed int in `[-255, 255]`. `value << n` means `value * 2^n`
with 32-bit wrap. When the result is added to an angle, reinterpret it as uint32.

---

## 1. Sound propagation

### P_NoiseAlert(target, emitter)

```
soundtarget := target          // global
validcount  := validcount + 1  // global, shared with other traversals
P_RecursiveSound(emitter.subsector.sector, 0)
```

The only caller is `P_FireWeapon` (chapter 07), with `(player.mo, player.mo)`. Every weapon
shot alerts monsters, including the fist and chainsaw. The alert happens *after* the
weapon's attack state was entered (and its action may already have run).

### P_RecursiveSound(sec, soundblocks)

```
if sec.validcount == validcount and sec.soundtraversed <= soundblocks + 1:
    return                                   // already flooded at least as well
sec.validcount     := validcount
sec.soundtraversed := soundblocks + 1
sec.soundtarget    := soundtarget
for i in 0 .. sec.linecount-1:              // the sector's line list, in order
    check := sec.lines[i]
    if not (check.flags & ML_TWOSIDED): continue
    P_LineOpening(check)                     // chapter 05; sets global openrange
    if openrange <= 0: continue              // closed door / no gap
    if sides[check.sidenum[0]].sector == sec:
        other := sides[check.sidenum[1]].sector
    else:
        other := sides[check.sidenum[0]].sector
    if check.flags & ML_SOUNDBLOCK:
        if soundblocks == 0: P_RecursiveSound(other, 1)
    else:
        P_RecursiveSound(other, soundblocks)
```

- Sound passes through at most one sound-blocking line. A sector reached with
  `soundtraversed = 2` (after one block) can be re-flooded later in the same alert with
  `soundtraversed = 1`, and that changes how far the flood goes from there.
- `soundtraversed` = 1 means the sector was reached without crossing a block, 2 means one
  block was crossed. 0 means never reached (level-setup value).
- The traversal is depth-first and uses the native call stack. The order matters only
  for the final `soundtraversed` values, and these are order-independent in effect. Still,
  implement it exactly as above.
- `sector.soundtarget` is never cleared during a level. It is not saved in savegames (it
  is cleared on load; see chapter 12).

---

## 2. Range checks

### P_CheckMeleeRange(actor) → bool

```
if actor.target == null: return false
pl   := actor.target
dist := P_AproxDistance(pl.x - actor.x, pl.y - actor.y)
// range below is the >= v1.5 rule; v1.2 uses plain MELEERANGE (ch16 §16.5.3)
if dist >= MELEERANGE - 20*FRACUNIT + pl.info.radius: return false
if not P_CheckSight(actor, actor.target): return false
return true
```

The function uses `pl.info.radius` (the type's radius), not `pl.radius`. Height is never
checked: melee hits a target above or below, across ledges.

### P_CheckMissileRange(actor) → bool

```
if not P_CheckSight(actor, actor.target): return false     // target assumed non-null
if actor.flags & MF_JUSTHIT:
    actor.flags &= ~MF_JUSTHIT
    return true                                            // retaliate
if actor.reactiontime != 0: return false
dist := P_AproxDistance(actor.x - actor.target.x, actor.y - actor.target.y) - 64*FRACUNIT
if actor.info.meleestate == S_NULL: dist -= 128*FRACUNIT    // no melee: fire more
dist := dist >> 16                                         // arithmetic shift; may be negative
if actor.type == MT_VILE and dist > 14*64: return false     // 896
if actor.type == MT_UNDEAD:
    if dist < 196: return false                            // too close: punch instead
    dist := dist >> 1
if actor.type in {MT_CYBORG, MT_SPIDER, MT_SKULL}: dist := dist >> 1
if dist > 200: dist := 200
if actor.type == MT_CYBORG and dist > 160: dist := 160
if P_Random() < dist: return false                         // [RNG]
return true
```

- The [RNG] is drawn only when execution reaches the last test. Paths that return earlier
  (sight failure, JUSTHIT, reactiontime, vile too far, revenant too close) draw nothing.
- The comparison is signed. A negative `dist` always passes, because `P_Random() ≥ 0`.

---

## 3. Movement

### P_Move(actor) → bool

```
if actor.movedir == DI_NODIR: return false
if (unsigned)actor.movedir >= 8: I_Error("Weird actor->movedir!")
tryx := actor.x + actor.info.speed * xspeed[actor.movedir]   // int32 multiply, wraps
tryy := actor.y + actor.info.speed * yspeed[actor.movedir]
try_ok := P_TryMove(actor, tryx, tryy)                       // chapter 05
if not try_ok:
    if (actor.flags & MF_FLOAT) and floatok:                  // floatok, tmfloorz: globals from P_TryMove
        if actor.z < tmfloorz: actor.z += FLOATSPEED
        else:                  actor.z -= FLOATSPEED
        actor.flags |= MF_INFLOAT
        return true
    if numspechit == 0: return false
    actor.movedir := DI_NODIR
    good := false
    while numspechit-- > 0:            // post-decrement loop: walks spechit from last to first
        ld := spechit[numspechit]
        if P_UseSpecialLine(actor, ld, 0): good := true
    return good                        // numspechit is left at -1
else:
    actor.flags &= ~MF_INFLOAT
if not (actor.flags & MF_FLOAT): actor.z := actor.floorz
return true
```

- For monsters, `info.speed` is a plain integer (map units per step). The product with
  `xspeed` is the fixed-point step.
- The loop is literally `while (numspechit--)`. The test uses the old value, so the body
  sees indices `numspechit-1 … 0`. Afterward `numspechit == -1`. Keep this, because the
  next `P_CheckPosition` resets the count.
- `P_UseSpecialLine(thing, line, side=0)` for a non-player thing (chapter 08):
  - returns **false** if the line has `ML_SECRET`, or if its special is not 1, 32, 33 or 34;
  - otherwise it calls `EV_VerticalDoor` and returns **true**.

  For specials 32, 33 and 34 (locked doors), `EV_VerticalDoor` returns immediately
  without opening anything when the thing is not a player. `P_UseSpecialLine` still
  returns true. See Quirks.
- The `spechit` array has 8 entries and overflow is not checked (chapter 05).
- When the door path returns true, `movedir` is `DI_NODIR`. The monster does not move this
  step, and its next `P_Move` fails at once, which forces `P_NewChaseDir`.

### P_TryWalk(actor) → bool

```
if not P_Move(actor): return false
actor.movecount := P_Random() & 15          // [RNG]
return true
```

### P_NewChaseDir(actor)

```
if actor.target == null: I_Error("P_NewChaseDir: called with no target")
olddir     := actor.movedir
turnaround := opposite[olddir]
deltax := actor.target.x - actor.x
deltay := actor.target.y - actor.y

if   deltax >  10*FRACUNIT: d1 := DI_EAST
elif deltax < -10*FRACUNIT: d1 := DI_WEST
else:                       d1 := DI_NODIR
if   deltay < -10*FRACUNIT: d2 := DI_SOUTH
elif deltay >  10*FRACUNIT: d2 := DI_NORTH
else:                       d2 := DI_NODIR

// 1. direct diagonal
if d1 != DI_NODIR and d2 != DI_NODIR:
    actor.movedir := diags[((deltay < 0) << 1) + (deltax > 0)]
    if actor.movedir != turnaround and P_TryWalk(actor): return

// 2. try the two cardinal directions
if P_Random() > 200 or abs(deltay) > abs(deltax):      // [RNG] always drawn here (left operand)
    swap(d1, d2)
if d1 == turnaround: d1 := DI_NODIR
if d2 == turnaround: d2 := DI_NODIR
if d1 != DI_NODIR:
    actor.movedir := d1
    if P_TryWalk(actor): return
if d2 != DI_NODIR:
    actor.movedir := d2
    if P_TryWalk(actor): return

// 3. keep going the old way
if olddir != DI_NODIR:
    actor.movedir := olddir
    if P_TryWalk(actor): return

// 4. search all directions
if P_Random() & 1:                                     // [RNG]
    for tdir in DI_EAST .. DI_SOUTHEAST (0,1,…,7):
        if tdir != turnaround:
            actor.movedir := tdir
            if P_TryWalk(actor): return
else:
    for tdir in DI_SOUTHEAST .. DI_EAST (7,6,…,0):
        if tdir != turnaround:
            actor.movedir := tdir
            if P_TryWalk(actor): return

// 5. turn around
if turnaround != DI_NODIR:
    actor.movedir := turnaround
    if P_TryWalk(actor): return

actor.movedir := DI_NODIR
```

RNG order:
1. A successful `P_TryWalk` draws one (movecount).
2. The swap test draws one every time step 2 is reached, because `P_Random() > 200` is the
   left operand of `||` and is always evaluated.
3. The search-order bit is drawn only if steps 1–3 all failed.

`diags` index: 0 = NW (Δy≥0, Δx≤0), 1 = NE, 2 = SW, 3 = SE.
Every failed `P_TryWalk` is a real `P_TryMove` attempt. It can trigger crossed-line
specials, and its door handling can set `movedir := DI_NODIR`, which the next assignment
overwrites. If `olddir` was `DI_NODIR`, then `turnaround` is `DI_NODIR` and no direction is
excluded.

---

## 4. Target acquisition

### P_LookForPlayers(actor, allaround) → bool

```
sector := actor.subsector.sector          // unused
c    := 0
stop := (actor.lastlook - 1) & 3
loop:                                     // for(;; actor.lastlook = (actor.lastlook+1)&3)
    if not playeringame[actor.lastlook]: goto next
    if c++ == 2 or actor.lastlook == stop: return false    // c is post-incremented
    player := players[actor.lastlook]
    if player.health <= 0: goto next
    if not P_CheckSight(actor, player.mo): goto next
    if not allaround:
        an := R_PointToAngle2(actor.x, actor.y, player.mo.x, player.mo.y) - actor.angle   // uint32
        if an > ANG90 and an < ANG270:                    // behind (strict compares)
            dist := P_AproxDistance(player.mo.x - actor.x, player.mo.y - actor.y)
            if dist > MELEERANGE: goto next               // not close enough to "feel"
    actor.target := player.mo
    return true                           // lastlook stays on the found player
next:
    actor.lastlook := (actor.lastlook + 1) & 3
```

- `lastlook` persists in the mobj and advances across calls. Players not in the game are
  skipped *before* the `c`/`stop` test, so they never count toward the limit of 2.
- In single player the same player can be examined twice in one call (for example
  `lastlook=0`, the check fails, it goes 1, 2, 3 and back to 0 with `c=1`). That is
  harmless because no RNG is drawn. Still, implement the loop literally so that `lastlook`
  ends up with the same value.
- No RNG.

### A_KeenDie(mo)

```
A_Fall(mo)
for each thinker th in thinker list order:
    if th.function != P_MobjThinker: continue
    if th != mo and th.type == mo.type and th.health > 0: return
junk.tag := 666
EV_DoDoor(junk, open)          // door type 'open' (chapter 08)
```

### A_Look(actor)

```
actor.threshold := 0
targ := actor.subsector.sector.soundtarget
if targ != null and (targ.flags & MF_SHOOTABLE):
    actor.target := targ
    if actor.flags & MF_AMBUSH:
        if P_CheckSight(actor, actor.target): goto seeyou
    else:
        goto seeyou
if not P_LookForPlayers(actor, false): return
seeyou:
if actor.info.seesound != 0:
    switch actor.info.seesound:
      sfx_posit1, sfx_posit2, sfx_posit3: sound := sfx_posit1 + P_Random() % 3   // [RNG]
      sfx_bgsit1, sfx_bgsit2:             sound := sfx_bgsit1 + P_Random() % 2   // [RNG]
      default:                            sound := actor.info.seesound
    if actor.type == MT_SPIDER or actor.type == MT_CYBORG: S_StartSound(null, sound)  // full volume
    else: S_StartSound(actor, sound)
P_SetMobjState(actor, actor.info.seestate)
```

- An ambush monster that hears a sound but cannot see its source keeps `target := targ`
  even when `P_LookForPlayers` then fails. This matters if it is damaged or woken later.
- The see-sound RNG is drawn even though the sound is only audio. It changes sync.

---

## 5. A_Chase

```
A_Chase(actor):
    if actor.reactiontime != 0: actor.reactiontime -= 1

    if actor.threshold != 0:
        if actor.target == null or actor.target.health <= 0: actor.threshold := 0   // v1.2: no such test, always -= 1 (ch16 §16.5.4)
        else: actor.threshold -= 1

    // turn toward movedir, 45° per call
    if actor.movedir < 8:
        actor.angle &= 0xE0000000                        // snap down to a 45° multiple
        delta := int32(actor.angle - (actor.movedir << 29))  // uint32 difference reinterpreted as signed
        if delta > 0: actor.angle -= ANG45
        elif delta < 0: actor.angle += ANG45

    if actor.target == null or not (actor.target.flags & MF_SHOOTABLE):
        if P_LookForPlayers(actor, true): return
        P_SetMobjState(actor, actor.info.spawnstate)
        return

    if actor.flags & MF_JUSTATTACKED:
        actor.flags &= ~MF_JUSTATTACKED
        if gameskill != sk_nightmare and not fastparm:
            P_NewChaseDir(actor)
        return

    if actor.info.meleestate != S_NULL and P_CheckMeleeRange(actor):
        if actor.info.attacksound != 0: S_StartSound(actor, actor.info.attacksound)
        P_SetMobjState(actor, actor.info.meleestate)
        return

    if actor.info.missilestate != S_NULL:
        if gameskill < sk_nightmare and not fastparm and actor.movecount != 0:
            goto nomissile
        if not P_CheckMissileRange(actor): goto nomissile           // may draw [RNG]
        P_SetMobjState(actor, actor.info.missilestate)
        actor.flags |= MF_JUSTATTACKED
        return

nomissile:
    if netgame and actor.threshold == 0 and not P_CheckSight(actor, actor.target):
        if P_LookForPlayers(actor, true): return

    actor.movecount -= 1
    if actor.movecount < 0 or not P_Move(actor):    // short-circuit: P_Move skipped if movecount < 0
        P_NewChaseDir(actor)

    if actor.info.activesound != 0 and P_Random() < 3:      // [RNG] only if activesound != 0
        S_StartSound(actor, actor.info.activesound)
```

Notes:
- Turning: `delta` is a multiple of `0x20000000`. When the difference is exactly 180°,
  `delta = 0x80000000`, which is `INT_MIN` and negative, so the monster turns
  counter-clockwise (+45°).
- `netgame` is the global netgame flag. It is true in multiplayer and in multiplayer demo
  playback.
- `fastparm` is the `-fast` flag, recorded in the demo header (chapter 12).
- `gameskill` values: `sk_baby=0, sk_easy=1, sk_medium=2, sk_hard=3, sk_nightmare=4`.
- RNG order within one call:
  1. `P_CheckMissileRange` (one draw, if reached).
  2. In `P_Move`, any RNG from specials or pickups. `P_TryWalk` draws only inside
     `P_NewChaseDir`; a plain `P_Move` in A_Chase draws nothing itself.
  3. `P_NewChaseDir` draws.
  4. The active-sound draw.

### Movement-variant wrappers

| Function | Effect |
|---|---|
| `A_Hoof(mo)` | `S_StartSound(mo, sfx_hoof); A_Chase(mo)` |
| `A_Metal(mo)` | `S_StartSound(mo, sfx_metal); A_Chase(mo)` |
| `A_BabyMetal(mo)` | `S_StartSound(mo, sfx_bspwlk); A_Chase(mo)` |

### Fast / nightmare tuning (applied in `G_InitNew`, chapter 01)

```
if fastparm or (skill == sk_nightmare and gameskill != sk_nightmare):
    for i in S_SARG_RUN1(477) .. S_SARG_PAIN2(489): states[i].tics >>= 1
    mobjinfo[MT_BRUISERSHOT].speed := 20*FRACUNIT
    mobjinfo[MT_HEADSHOT].speed    := 20*FRACUNIT
    mobjinfo[MT_TROOPSHOT].speed   := 20*FRACUNIT
elif skill != sk_nightmare and gameskill == sk_nightmare:
    for i in 477 .. 489: states[i].tics <<= 1
    BRUISERSHOT := 15*FRACUNIT; HEADSHOT := 10*FRACUNIT; TROOPSHOT := 10*FRACUNIT
```

(`gameskill` is still the *previous* skill at this point.) Quirk: with `-fast`, every
`G_InitNew` halves the tics again (2 → 1 → 0), because the test does not depend on the
previous state. In practice a demo does one `G_InitNew`. The state tables are global and
mutable, so implement them as such.

Nightmare also sets `respawnmonsters` (chapter 04: `P_NightmareRespawn`) and leaves
`reactiontime` at 0 at spawn (§0.3).

---

## 6. Facing and hitscan attacks

### A_FaceTarget(actor)

```
if actor.target == null: return
actor.flags &= ~MF_AMBUSH
actor.angle := R_PointToAngle2(actor.x, actor.y, actor.target.x, actor.target.y)
if actor.target.flags & MF_SHADOW:
    actor.angle += (P_Random() - P_Random()) << 21      // [RNG][RNG] left first
```

A target with `MF_SHADOW` causes 2 extra draws on every face, every hitscan and every
missile (`P_SpawnMissile` fuzzes again by `<<20`). A player has `MF_SHADOW` while
partially invisible. Spectre corpses also keep `MF_SHADOW` (see A_VileChase).

### A_PosAttack(actor)  — zombieman

```
if actor.target == null: return
A_FaceTarget(actor)                                  // maybe 2 [RNG]
angle := actor.angle
slope := P_AimLineAttack(actor, angle, MISSILERANGE)
S_StartSound(actor, sfx_pistol)
angle += (P_Random() - P_Random()) << 20            // [RNG][RNG]
damage := ((P_Random() % 5) + 1) * 3                // [RNG]   3..15
P_LineAttack(actor, angle, MISSILERANGE, slope, damage)
```

### A_SPosAttack(actor)  — shotgun guy, spider mastermind

```
if actor.target == null: return
S_StartSound(actor, sfx_shotgn)
A_FaceTarget(actor)
bangle := actor.angle
slope  := P_AimLineAttack(actor, bangle, MISSILERANGE)
repeat 3 times:
    angle  := bangle + ((P_Random() - P_Random()) << 20)   // [RNG][RNG]
    damage := ((P_Random() % 5) + 1) * 3                   // [RNG]
    P_LineAttack(actor, angle, MISSILERANGE, slope, damage)
```

### A_CPosAttack(actor)  — chaingunner, SS

This is the same as one iteration of A_SPosAttack. The sound is also `sfx_shotgn`, which is
correct for the original. The order is: sound, face, aim, angle RNG ×2, damage RNG, then
the line attack.

### A_CPosRefire(actor)

```
A_FaceTarget(actor)                    // no target check before this; A_FaceTarget handles null
if P_Random() < 40: return             // [RNG]  keep firing
if actor.target == null or actor.target.health <= 0 or not P_CheckSight(actor, actor.target):
    P_SetMobjState(actor, actor.info.seestate)
```

### A_SpidRefire(actor)

This is identical to A_CPosRefire, but the threshold is `P_Random() < 10`.

---

## 7. Missile and melee attacks

### A_BspiAttack(actor)  — arachnotron
`if !target return; A_FaceTarget; P_SpawnMissile(actor, actor.target, MT_ARACHPLAZ)`

### A_TroopAttack(actor)  — imp
```
if actor.target == null: return
A_FaceTarget(actor)
if P_CheckMeleeRange(actor):
    S_StartSound(actor, sfx_claw)
    damage := (P_Random() % 8 + 1) * 3          // [RNG] 3..24
    P_DamageMobj(actor.target, actor, actor, damage)
    return
P_SpawnMissile(actor, actor.target, MT_TROOPSHOT)
```

### A_SargAttack(actor)  — demon, spectre
```
if actor.target == null: return
A_FaceTarget(actor)
if P_CheckMeleeRange(actor):                    // v1.2: no range test; P_Random always drawn
    damage := ((P_Random() % 10) + 1) * 4       // [RNG] 4..40
    P_DamageMobj(actor.target, actor, actor, damage)   // v1.2: P_LineAttack(MELEERANGE, slope 0) instead
```
The melee-range, A_Chase and A_SargAttack rules above are the >= v1.5 rules. v1.2 differs
(see ch16 §16.5.3–16.5.5).
No sound plays here. The bite sound is the demon's `attacksound`, which A_Chase played on
entering the melee state. If the range check fails, nothing happens.

### A_HeadAttack(actor)  — cacodemon
Same as A_TroopAttack without the sound. Melee damage is `(P_Random() % 6 + 1) * 10`
(10..60); otherwise it fires `MT_HEADSHOT`.

### A_CyberAttack(actor)
`if !target return; A_FaceTarget; P_SpawnMissile(actor, actor.target, MT_ROCKET)`

### A_BruisAttack(actor)  — baron, hell knight
```
if actor.target == null: return
// NOTE: no A_FaceTarget here (the preceding states did it)
if P_CheckMeleeRange(actor):
    S_StartSound(actor, sfx_claw)
    damage := (P_Random() % 8 + 1) * 10         // [RNG] 10..80
    P_DamageMobj(actor.target, actor, actor, damage)
    return
P_SpawnMissile(actor, actor.target, MT_BRUISERSHOT)
```

### A_SkelMissile(actor)  — revenant
```
if actor.target == null: return
A_FaceTarget(actor)
actor.z += 16*FRACUNIT
mo := P_SpawnMissile(actor, actor.target, MT_TRACER)
actor.z -= 16*FRACUNIT
mo.x += mo.momx            // moved WITHOUT P_UnsetThingPosition/P_SetThingPosition
mo.y += mo.momy
mo.tracer := actor.target
```
The missile's sector/blockmap links are stale until it next moves (it has `MF_NOBLOCKMAP`,
so only the subsector link is stale). The offset is applied even if `P_CheckMissileSpawn`
already exploded the missile.

### A_Tracer(actor)  — homing missile, called in S_TRACER and S_TRACER2 (2 tics each)
```
if gametic & 3: return                   // gametic, NOT leveltime
P_SpawnPuff(actor.x, actor.y, actor.z)   // [RNG]×4 (see §0.4)
th := P_SpawnMobj(actor.x - actor.momx, actor.y - actor.momy, actor.z, MT_SMOKE)   // [RNG]
th.momz := FRACUNIT
th.tics -= P_Random() & 3                // [RNG]
if th.tics < 1: th.tics := 1

dest := actor.tracer
if dest == null or dest.health <= 0: return

exact := R_PointToAngle2(actor.x, actor.y, dest.x, dest.y)
if exact != actor.angle:
    if exact - actor.angle > 0x80000000:          // unsigned
        actor.angle -= TRACEANGLE
        if exact - actor.angle < 0x80000000: actor.angle := exact
    else:
        actor.angle += TRACEANGLE
        if exact - actor.angle > 0x80000000: actor.angle := exact
f := actor.angle >> ANGLETOFINESHIFT
actor.momx := FixedMul(actor.info.speed, finecosine[f])
actor.momy := FixedMul(actor.info.speed, finesine[f])

dist := P_AproxDistance(dest.x - actor.x, dest.y - actor.y) / actor.info.speed   // int division
if dist < 1: dist := 1
slope := (dest.z + 40*FRACUNIT - actor.z) / dist
if slope < actor.momz: actor.momz -= FRACUNIT/8
else:                  actor.momz += FRACUNIT/8
```
- `gametic` counts every game tic since the program started a game or demo, not just this
  level (chapter 01). Whether a given revenant missile homes on a given tic therefore
  depends on `gametic` modulo 4. Reproduce `gametic` exactly.
- `P_SpawnPuff` checks the global `attackrange == MELEERANGE` (left over from the last
  `P_LineAttack` by anyone). If it matches, the puff is set to `S_PUFF3`. That is a
  state change, not an RNG change, but keep it.

### A_SkelWhoosh(actor)
`if !target return; A_FaceTarget; S_StartSound(actor, sfx_skeswg)`

### A_SkelFist(actor)
```
if actor.target == null: return
A_FaceTarget(actor)
if P_CheckMeleeRange(actor):
    damage := ((P_Random() % 10) + 1) * 6       // [RNG] 6..60
    S_StartSound(actor, sfx_skepch)
    P_DamageMobj(actor.target, actor, actor, damage)
```

### Arch-vile

Globals: `corpsehit`, `vileobj`, `viletryx`, `viletryy`.

#### PIT_VileCheck(thing) → bool (true = keep iterating)
```
if not (thing.flags & MF_CORPSE): return true
if thing.tics != -1: return true                       // still animating
if thing.info.raisestate == S_NULL: return true
maxdist := thing.info.radius + mobjinfo[MT_VILE].radius  // 20*FRACUNIT
if abs(thing.x - viletryx) > maxdist or abs(thing.y - viletryy) > maxdist: return true
corpsehit := thing
corpsehit.momx := 0; corpsehit.momy := 0               // done even if it then doesn't fit
corpsehit.height <<= 2
check := P_CheckPosition(corpsehit, corpsehit.x, corpsehit.y)   // chapter 05; overwrites tm* globals
corpsehit.height >>= 2
if not check: return true
return false                                           // found one
```

#### A_VileChase(actor)
```
if actor.movedir != DI_NODIR:
    viletryx := actor.x + actor.info.speed * xspeed[actor.movedir]
    viletryy := actor.y + actor.info.speed * yspeed[actor.movedir]
    xl := (viletryx - bmaporgx - MAXRADIUS*2) >> MAPBLOCKSHIFT
    xh := (viletryx - bmaporgx + MAXRADIUS*2) >> MAPBLOCKSHIFT
    yl := (viletryy - bmaporgy - MAXRADIUS*2) >> MAPBLOCKSHIFT
    yh := (viletryy - bmaporgy + MAXRADIUS*2) >> MAPBLOCKSHIFT
    vileobj := actor
    for bx in xl..xh:                    // x outer
        for by in yl..yh:                // y inner
            if not P_BlockThingsIterator(bx, by, PIT_VileCheck):
                temp := actor.target
                actor.target := corpsehit
                A_FaceTarget(actor)      // [RNG]×2 if the corpse has MF_SHADOW (spectre)
                actor.target := temp
                P_SetMobjState(actor, S_VILE_HEAL1)
                S_StartSound(corpsehit, sfx_slop)
                info := corpsehit.info
                P_SetMobjState(corpsehit, info.raisestate)
                corpsehit.height <<= 2
                corpsehit.flags  := info.flags
                corpsehit.health := info.spawnhealth
                corpsehit.target := null
                return
A_Chase(actor)
```
- `P_BlockThingsIterator` (chapter 05) returns true at once for out-of-range blocks.
- A raised monster keeps its other fields as they were: `threshold`, `movedir`,
  `reactiontime`, `lastlook`, `tracer`, `movecount`, and its `MF_AMBUSH` is gone because
  `flags` is reset from info. It is **not** removed from the kill tally, so killing it
  again counts again (kills can exceed 100%).
- Crushed corpses ("ghosts"): a crusher (chapter 05 `PIT_ChangeSector`) gives a corpse
  `S_GIBS`, `height = 0`, `radius = 0`, but leaves its `raisestate` alone. Raising it
  gives `height = 0 << 2 = 0` and `radius = 0`, and `flags` regain `MF_SOLID|MF_SHOOTABLE`.
  The result is the famous ghost monster: it walks through things and cannot be hit by
  hitscan. Preserve it.

#### A_VileStart(actor)
`S_StartSound(actor, sfx_vilatk)`

#### A_VileTarget(actor)
```
if actor.target == null: return
A_FaceTarget(actor)
fog := P_SpawnMobj(actor.target.x, actor.target.x, actor.target.z, MT_FIRE)   // y := target.x  (BUG, keep)
actor.tracer := fog
fog.target := actor
fog.tracer := actor.target
A_Fire(fog)
```
The fire is spawned at `(target.x, target.x)` and then usually moved at once by `A_Fire`.
`P_SpawnMobj` sets the fire's state to `S_FIRE1` directly, so **`A_StartFire` (S_FIRE1's
action) never runs**: spawn does not call actions, and nothing later enters S_FIRE1.

#### A_Fire(actor)  (and A_StartFire, A_FireCrackle)
```
A_StartFire(a):   S_StartSound(a, sfx_flamst); A_Fire(a)
A_FireCrackle(a): S_StartSound(a, sfx_flame);  A_Fire(a)

A_Fire(actor):
    dest := actor.tracer
    if dest == null: return                  // MT_SPAWNFIRE uses A_Fire with tracer null: no-op
    if not P_CheckSight(actor.target, dest): return     // actor.target is the vile
    an := dest.angle >> ANGLETOFINESHIFT
    P_UnsetThingPosition(actor)
    actor.x := dest.x + FixedMul(24*FRACUNIT, finecosine[an])
    actor.y := dest.y + FixedMul(24*FRACUNIT, finesine[an])
    actor.z := dest.z
    P_SetThingPosition(actor)
```
The fire is placed 24 units in front of the victim, measured along the victim's own facing.

#### A_VileAttack(actor)
```
if actor.target == null: return
A_FaceTarget(actor)
if not P_CheckSight(actor, actor.target): return
S_StartSound(actor, sfx_barexp)
P_DamageMobj(actor.target, actor, actor, 20)
actor.target.momz := 1000*FRACUNIT / actor.target.info.mass     // integer division; assignment, not +=
an := actor.angle >> ANGLETOFINESHIFT
fire := actor.tracer
if fire == null: return
fire.x := actor.target.x - FixedMul(24*FRACUNIT, finecosine[an])   // no position relink
fire.y := actor.target.y - FixedMul(24*FRACUNIT, finesine[an])
P_RadiusAttack(fire, actor, 70)             // bombspot = fire, source = vile
```
- The launch (`momz`) is applied even when the damage was ignored (god mode,
  invulnerability) and even if the target just died.
- `1000*FRACUNIT` = 65,536,000, which fits in int32.
- The fire is moved without relinking. Its `MF_NOBLOCKMAP` means only the subsector link
  is stale. `P_RadiusAttack` uses the new `fire.x/y`.

### Mancubus

#### A_FatRaise(actor)
`A_FaceTarget(actor); S_StartSound(actor, sfx_manatk)`

#### A_FatAttack1(actor)
```
A_FaceTarget(actor)
actor.angle += FATSPREAD
P_SpawnMissile(actor, actor.target, MT_FATSHOT)      // aimed straight at target (angle from positions)
mo := P_SpawnMissile(actor, actor.target, MT_FATSHOT)
mo.angle += FATSPREAD
an := mo.angle >> ANGLETOFINESHIFT
mo.momx := FixedMul(mo.info.speed, finecosine[an])
mo.momy := FixedMul(mo.info.speed, finesine[an])
```
#### A_FatAttack2(actor)
The same, but `actor.angle -= FATSPREAD` and the second missile gets `mo.angle -= FATSPREAD*2`.

#### A_FatAttack3(actor)
```
A_FaceTarget(actor)
mo := P_SpawnMissile(actor, actor.target, MT_FATSHOT); mo.angle -= FATSPREAD/2; recompute momx/momy
mo := P_SpawnMissile(actor, actor.target, MT_FATSHOT); mo.angle += FATSPREAD/2; recompute momx/momy
```
- None of the three checks `target` for null.
- `P_SpawnMissile` computes the angle from the positions, so the change to `actor.angle`
  does not affect the spawned shots. It only persists in the actor.
- `momz` is not recomputed.
- Each spawn's `P_CheckMissileSpawn` ran with the *original* momentum. A missile that
  exploded on spawn still gets new momx/momy.

### Lost soul and pain elemental

#### A_SkullAttack(actor)
```
if actor.target == null: return
dest := actor.target
actor.flags |= MF_SKULLFLY
S_StartSound(actor, actor.info.attacksound)
A_FaceTarget(actor)
an := actor.angle >> ANGLETOFINESHIFT
actor.momx := FixedMul(SKULLSPEED, finecosine[an])
actor.momy := FixedMul(SKULLSPEED, finesine[an])
dist := P_AproxDistance(dest.x - actor.x, dest.y - actor.y) / SKULLSPEED
if dist < 1: dist := 1
actor.momz := (dest.z + (dest.height >> 1) - actor.z) / dist
```
The impact (chapter 05 `PIT_CheckThing`) deals `((P_Random()%8)+1) * info.damage`
(damage 3). It then clears `MF_SKULLFLY`, zeroes momentum and sets the spawnstate. Hitting
a wall is handled in `P_XYMovement`/`P_ZMovement` (chapter 04).

#### A_PainShootSkull(actor, angle)
```
count := 0
for each thinker th: if th.function == P_MobjThinker and th.type == MT_SKULL: count += 1
if count > 20: return                           // so up to 21 skulls can exist (and dying ones count)
an := angle >> ANGLETOFINESHIFT
prestep := 4*FRACUNIT + 3*(actor.info.radius + mobjinfo[MT_SKULL].radius)/2   // int: 3*sum then /2
x := actor.x + FixedMul(prestep, finecosine[an])
y := actor.y + FixedMul(prestep, finesine[an])
z := actor.z + 8*FRACUNIT
newmobj := P_SpawnMobj(x, y, z, MT_SKULL)       // [RNG]
if not P_TryMove(newmobj, newmobj.x, newmobj.y):
    P_DamageMobj(newmobj, actor, actor, 10000)  // kill it at once
    return
newmobj.target := actor.target
A_SkullAttack(newmobj)
```
- For the pain elemental, `prestep = 262144 + 3*(31+16)*65536/2 = 4882432` (about 74.5 units).
- `P_TryMove` to the thing's own position only validates the spot. Because the
  position does not change, no lines are crossed. Skulls lack `MF_PICKUP`, so nothing is picked up.
- The telefrag-style kill goes through the full `P_DamageMobj`. The thrust overflows:
  `10000*8192*100` wraps (chapter 07), but keep it. It also draws a death-tics [RNG].
  `actor` is the source, so `killcount` is not affected (the skull lacks `MF_COUNTKILL`).

#### A_PainAttack(actor)
`if !target return; A_FaceTarget(actor); A_PainShootSkull(actor, actor.angle)`

#### A_PainDie(actor)
```
A_Fall(actor)
A_PainShootSkull(actor, actor.angle + ANG90)
A_PainShootSkull(actor, actor.angle + ANG180)
A_PainShootSkull(actor, actor.angle + ANG270)
```
No target check is made. If `actor.target` is null, the new skulls get a null target and
`A_SkullAttack` returns at once, so the skulls just hover.

---

## 8. Death, pain and misc actions

### A_Scream(actor)
```
switch actor.info.deathsound:
  0: return                                                // no RNG
  sfx_podth1, sfx_podth2, sfx_podth3: sound := sfx_podth1 + P_Random() % 3   // [RNG]
  sfx_bgdth1, sfx_bgdth2:             sound := sfx_bgdth1 + P_Random() % 2   // [RNG]
  default: sound := actor.info.deathsound
if actor.type == MT_SPIDER or actor.type == MT_CYBORG: S_StartSound(null, sound)
else: S_StartSound(actor, sound)
```

### A_XScream(actor)
`S_StartSound(actor, sfx_slop)`

### A_Pain(actor)
`if actor.info.painsound != 0: S_StartSound(actor, actor.info.painsound)`

### A_Fall(actor)
`actor.flags &= ~MF_SOLID`

### A_Explode(thingy)
`P_RadiusAttack(thingy, thingy.target, 128)`. Bombspot is the exploding thing and the
source is its `target`:
- For a rocket, `target` is the shooter.
- For a barrel, it is whoever last damaged it. `P_DamageMobj`'s target switching
  (chapter 07) sets `target := source` on any shootable thing, barrels included.
- For brain-explosion rockets, it is null.

### A_PlayerScream(mo)
```
sound := sfx_pldeth
if gamemode == commercial and mo.health < -50: sound := sfx_pdiehi
S_StartSound(mo, sound)
```

### A_BossDeath(mo)
Called from the death states of the mancubus, baron (not the hell knight), spider
mastermind, arachnotron and cyberdemon.

The per-episode switch below is the `gameversion >= exe_ultimate` rule. Before Ultimate the
non-commercial check is the one in ch16 §16.5.2 (any boss type on map 8, baron only in
episode 1).
```
if gamemode == commercial:
    if gamemap != 7: return
    if mo.type != MT_FATSO and mo.type != MT_BABY: return
else:
    switch gameepisode:
      1: if gamemap != 8 or mo.type != MT_BRUISER: return
      2: if gamemap != 8 or mo.type != MT_CYBORG:  return
      3: if gamemap != 8 or mo.type != MT_SPIDER:  return
      4: if gamemap == 6: (if mo.type != MT_CYBORG: return)
         elif gamemap == 8: (if mo.type != MT_SPIDER: return)
         else: return
      default: if gamemap != 8: return          // any boss type
// someone must be alive
if no i in 0..3 with playeringame[i] and players[i].health > 0: return
// all others of this type dead?
for each mobj thinker mo2 (thinker order):
    if mo2 != mo and mo2.type == mo.type and mo2.health > 0: return
// victory
if gamemode == commercial:
    if gamemap == 7:
        if mo.type == MT_FATSO: junk.tag := 666; EV_DoFloor(junk, lowerFloorToLowest); return
        if mo.type == MT_BABY:  junk.tag := 667; EV_DoFloor(junk, raiseToTexture);    return
else:
    switch gameepisode:
      1: junk.tag := 666; EV_DoFloor(junk, lowerFloorToLowest); return
      4: if gamemap == 6: junk.tag := 666; EV_DoDoor(junk, blazeOpen);           return
         if gamemap == 8: junk.tag := 666; EV_DoFloor(junk, lowerFloorToLowest); return
G_ExitLevel()                                   // E2M8, E3M8 (and default episodes)
```
`junk` is a dummy line. Only its `tag` is read by `EV_DoFloor`/`EV_DoDoor` (chapter 08).
"Dead" means `health <= 0`, so a boss still playing its death animation counts as dead.

### A_OpenShotgun2 / A_LoadShotgun2 / A_CloseShotgun2
These are player weapon actions that happen to live in `p_enemy.c`. They are specified in
chapter 07.

### Icon of Sin (MAP30)

Globals: `braintargets[32]`, `numbraintargets`, `braintargeton`, and a function-static
`easy` in A_BrainSpit.

#### A_BrainAwake(mo)  — spitter's seestate S_BRAINEYESEE
```
numbraintargets := 0
braintargeton   := 0
for each mobj thinker m (thinker order):
    if m.type == MT_BOSSTARGET:
        braintargets[numbraintargets] := m; numbraintargets += 1     // no bound check (32)
S_StartSound(null, sfx_bossit)
```

#### A_BrainPain(mo)
`S_StartSound(null, sfx_bospn)`

#### A_BrainScream(mo)
```
for x := mo.x - 196*FRACUNIT; x < mo.x + 320*FRACUNIT; x += 8*FRACUNIT:     // 65 iterations
    y := mo.y - 320*FRACUNIT
    z := 128 + P_Random() * 2 * FRACUNIT        // [RNG]  NB: "128" is raw fixed, not 128 units
    th := P_SpawnMobj(x, y, z, MT_ROCKET)       // [RNG]
    th.momz := P_Random() * 512                 // [RNG]
    P_SetMobjState(th, S_BRAINEXPLODE1)         // tics 10, no action
    th.tics -= P_Random() & 7                   // [RNG]
    if th.tics < 1: th.tics := 1
S_StartSound(null, sfx_bosdth)
```

#### A_BrainExplode(mo)  — S_BRAINEXPLODE3 of each explosion rocket
```
x := mo.x + (P_Random() - P_Random()) * 2048    // [RNG][RNG]
y := mo.y
z := 128 + P_Random() * 2 * FRACUNIT            // [RNG]
th := P_SpawnMobj(x, y, z, MT_ROCKET)           // [RNG]
th.momz := P_Random() * 512                     // [RNG]
P_SetMobjState(th, S_BRAINEXPLODE1)
th.tics -= P_Random() & 7                       // [RNG]
if th.tics < 1: th.tics := 1
```
Each explosion spawns its successor, so the chain continues until `A_BrainDie` exits the
level. These rockets are real `MT_ROCKET` missiles with `target == null`. If one reaches a
ceiling it explodes normally (chapter 04), and `A_Explode` then does a radius attack
with a null source.

#### A_BrainDie(mo)
`G_ExitLevel()`

#### A_BrainSpit(mo)
```
static easy := 0                 // persists for the whole program run; never reset
easy ^= 1
if gameskill <= sk_easy and easy == 0: return
targ := braintargets[braintargeton]
braintargeton := (braintargeton + 1) % numbraintargets       // numbraintargets==0 → divide-by-zero crash
newmobj := P_SpawnMissile(mo, targ, MT_SPAWNSHOT)
newmobj.target := targ
newmobj.reactiontime := ((targ.y - mo.y) / newmobj.momy) / newmobj.state.tics
S_StartSound(null, sfx_bospit)
```
- `newmobj.state.tics` is the *state's* tic count (S_SPAWN1 = 3). It is not the mobj's
  `tics`, which `P_CheckMissileSpawn` reduced. Both divisions are int32 and truncate
  toward zero. `momy == 0` would divide by zero (the original crashes).
- On baby and easy skill, every other call does nothing. Because `easy` is static and
  never reset, the phase depends on the whole session's history (earlier demos, earlier
  MAP30 visits). A conforming implementation must keep one such counter per process,
  starting at 0.

#### A_SpawnSound(mo)
`S_StartSound(mo, sfx_boscub); A_SpawnFly(mo)`. This is S_SPAWN1's action. The cube's first
entry into S_SPAWN1 happens at spawn, and spawn does not call actions, so that first entry
does not count.

#### A_SpawnFly(mo)  — S_SPAWN2..4 (and S_SPAWN1 via A_SpawnSound)
```
mo.reactiontime -= 1
if mo.reactiontime != 0: return               // still flying
targ := mo.target
fog := P_SpawnMobj(targ.x, targ.y, targ.z, MT_SPAWNFIRE)    // [RNG]
S_StartSound(fog, sfx_telept)
r := P_Random()                                              // [RNG]
type :=  r <  50 ? MT_TROOP     //  50/256
       : r <  90 ? MT_SERGEANT  //  40
       : r < 120 ? MT_SHADOWS   //  30
       : r < 130 ? MT_PAIN      //  10
       : r < 160 ? MT_HEAD      //  30
       : r < 162 ? MT_VILE      //   2
       : r < 172 ? MT_UNDEAD    //  10
       : r < 192 ? MT_BABY      //  20
       : r < 222 ? MT_FATSO     //  30
       : r < 246 ? MT_KNIGHT    //  24
       :           MT_BRUISER   //  10
newmobj := P_SpawnMobj(targ.x, targ.y, targ.z, type)        // [RNG]
if P_LookForPlayers(newmobj, true): P_SetMobjState(newmobj, newmobj.info.seestate)
P_TeleportMove(newmobj, newmobj.x, newmobj.y)                // chapter 05; telefrags (10000 dmg)
P_RemoveMobj(mo)
```
- The decrement happens every 3 tics (every S_SPAWN state). If the computed
  `reactiontime` was ≤ 0, the decrement goes negative and never reaches 0, so the cube
  flies forever (`MF_NOCLIP`).
- The new monster's `P_LookForPlayers` uses its random `lastlook` from spawn.

---

## 9. Monster summary

Values come from `mobjinfo.json`. Speed is map units per `P_Move` step. "Run" is the tics
per chase state, so a monster steps once per that many tics. Every monster has
`reactiontime = 8` (0 on nightmare). Radius and height are given in map units.

| Type (idx) | Ednum | HP | Speed | Run | R/H | Mass | Pain | Melee | Ranged | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| MT_POSSESSED (1) | 3004 | 20 | 8 | 4 | 20/56 | 100 | 200 | – | A_PosAttack 1 bullet 3..15 | drops MT_CLIP |
| MT_SHOTGUY (2) | 9 | 30 | 8 | 3 | 20/56 | 100 | 170 | – | A_SPosAttack 3×3..15 | drops MT_SHOTGUN |
| MT_VILE (3) | 64 | 700 | 15 | 2 | 20/56 | 500 | 10 | – | fire: 20 + launch + radius 70 | raises corpses; missile only within 896 (adj. dist) |
| MT_UNDEAD (5) | 66 | 300 | 10 | 2 | 20/56 | 500 | 100 | A_SkelFist 6..60 | MT_TRACER homing (dmg 10, spd 10) | no missile if adj. dist <196 |
| MT_FATSO (8) | 67 | 600 | 8 | 4 | 48/64 | 1000 | 80 | – | 6× MT_FATSHOT (dmg 8, spd 20) | A_BossDeath MAP07 |
| MT_CHAINGUY (10) | 65 | 70 | 8 | 3 | 20/56 | 100 | 170 | – | A_CPosAttack burst, refire 40/256 | drops MT_CHAINGUN |
| MT_TROOP (11) | 3001 | 60 | 8 | 3 | 20/56 | 100 | 200 | claw 3..24 | MT_TROOPSHOT (dmg 3, spd 10/20 fast) | melee & missile share a state |
| MT_SERGEANT (12) | 3002 | 150 | 10 | 2 | 30/56 | 400 | 180 | bite 4..40 | – | fast: states 477–489 halved |
| MT_SHADOWS (13) | 58 | 150 | 10 | 2 | 30/56 | 400 | 180 | bite 4..40 | – | MF_SHADOW |
| MT_HEAD (14) | 3005 | 400 | 8 | 3 | 31/56 | 400 | 128 | bite 10..60 | MT_HEADSHOT (dmg 5, spd 10/20) | MF_FLOAT, NOGRAVITY |
| MT_BRUISER (15) | 3003 | 1000 | 8 | 3 | 24/64 | 1000 | 50 | claw 10..80 | MT_BRUISERSHOT (dmg 8, spd 15/20) | A_BossDeath E1M8 |
| MT_KNIGHT (17) | 69 | 500 | 8 | 3 | 24/64 | 1000 | 50 | claw 10..80 | MT_BRUISERSHOT | no A_BossDeath |
| MT_SKULL (18) | 3006 | 100 | 8 | 6 | 16/56 | 50 | 256 | – | charge 20 u/tic, hit 3..24 | not COUNTKILL; float |
| MT_SPIDER (19) | 7 | 3000 | 12 | 3 | 128/100 | 1000 | 40 | – | A_SPosAttack ×2/cycle, refire 10/256 | full-volume sounds |
| MT_BABY (20) | 68 | 500 | 12 | 3 | 64/64 | 600 | 128 | – | MT_ARACHPLAZ (dmg 5, spd 25), refire 10 | A_BossDeath MAP07 |
| MT_CYBORG (21) | 16 | 4000 | 16 | 3 | 40/110 | 1000 | 20 | – | 3× MT_ROCKET (dmg 20) | dist halved, capped 160 |
| MT_PAIN (22) | 71 | 400 | 8 | 3 | 31/56 | 400 | 128 | – | spits MT_SKULL | 3 skulls on death |
| MT_WOLFSS (23) | 84 | 50 | 8 | 3 | 20/56 | 100 | 170 | – | 2× A_CPosAttack, refire 40 | drops MT_CLIP |
| MT_KEEN (24) | 72 | 100 | 0 | – | 16/72 | 10000000 | 256 | – | – | A_KeenDie tag 666 |
| MT_BOSSBRAIN (25) | 88 | 250 | 0 | – | 16/16 | 10000000 | 255 | – | – | not COUNTKILL; death exits |
| MT_BOSSSPIT (26) | 89 | 1000 | 0 | – | – | – | – | – | MT_SPAWNSHOT cubes | NOBLOCKMAP|NOSECTOR |

Missile impact damage is `((P_Random()%8)+1) * info.damage` (chapter 05). Monsters with
both melee and missile states try melee first in A_Chase. Melee damage always comes from
the action function, never from `info.damage`.

---

## 10. Quirks to preserve

1. **Locked doors "succeed" for monsters.** For specials 32, 33 and 34, `P_UseSpecialLine`
   returns true but the door does not open. `P_Move` returns true with
   `movedir = DI_NODIR`, so the monster keeps trying the door without finding a new path
   until its next step.
2. **`numspechit` ends at -1** after `P_Move`'s door loop. `spechit` overflow beyond 8
   behaves as described in chapter 05.
3. **Diagonal speed 47000** instead of 46341.
4. **A_VileTarget spawns the fire at `(target.x, target.x)`.** `A_StartFire` never runs
   (no `sfx_flamst`).
5. **Vile launch** sets `momz` regardless of god mode or invulnerability. The fire is
   moved without relinking.
6. **Ghost monsters** come from raising crushed corpses (height and radius 0). Corpses
   that the vile checks but cannot raise still get `momx = momy = 0`.
7. **Raised monsters** count as kills again.
8. **Pain elemental limit** is `count > 20`, so 21 lost souls are possible. Dying skulls
   still count. The kill of a stuck skull uses the overflowing 10000-damage thrust.
9. **`A_Tracer` homes on `gametic & 3 == 0`.** It uses `gametic`, not `leveltime`.
10. **A_SkelMissile** moves the missile by one momentum step without relinking.
11. **A_BrainScream / A_BrainExplode** use `z = 128 + r*2*FRACUNIT` (the 128 is raw).
12. **A_BrainSpit `easy`** is a static that is never reset. `numbraintargets == 0` or
    `momy == 0` crash. `braintargets` is not saved. A savegame loaded on MAP30 after the
    spitter woke has `numbraintargets == 0` until the spitter re-runs A_BrainAwake (it
    doesn't), so the original crashes. Implement this as "undefined; mimic the crash if
    you want, never silently differ in demos".
13. **Melee range ignores height.** It uses the target's `info.radius`.
14. **Ambush monsters keep a heard `target`** even when they don't wake.
15. **`P_LookForPlayers` checks at most 2 players** per call (`c++ == 2`). Players beyond
    that are found on later calls via `lastlook`.
16. **A_Chase turning** snaps the angle to a 45° multiple by masking (truncation). It
    resolves an exact 180° difference counter-clockwise.
17. **`-fast` halving** stacks on each `G_InitNew`.
18. **A_FatAttack** angle changes on `actor.angle` don't affect the "straight" missile.
19. **A_BruisAttack has no A_FaceTarget.**
20. **A_CPosAttack uses `sfx_shotgn`.**
21. **Every `P_SpawnMobj` draws one P_Random** (`lastlook`), including purely visual
    objects (puffs, smoke, fog, brain explosions).

---

## 11. Verification

- **Unit (no map):** build an RNG stub. Check that:
  - `A_PosAttack` with no shadow draws exactly 3 numbers in the order angle-1, angle-2,
    damage, plus those made by the line attack's puff or blood;
  - `A_SPosAttack` draws 9 plus line-attack draws;
  - `A_SpawnFly` on its final tic draws fog-lastlook, `r`, monster-lastlook (then any
    telefrag draws);
  - `A_BrainScream` draws exactly 4 × 65 = 260.
- **Table checks:** feed `P_CheckMissileRange` synthetic distances for each special-cased
  type and confirm the thresholds (vile 896, revenant 196, cyberdemon 160 cap, halving).
- **P_NewChaseDir:** with all moves blocked, confirm the try order: diagonal, then d1, d2,
  olddir, the 8-direction sweep (direction chosen by RNG bit), then turnaround. Confirm the
  draws: one for the swap and one for the sweep, none from TryWalk.
- **Sound flood:** on a map with two `ML_SOUNDBLOCK` lines in series, confirm that sound
  crosses exactly one.
- **Demos:** DEMO1–3 of DOOM.WAD/DOOM2.WAD exercise A_Chase, the hitscan attackers, imps,
  demons and barrels heavily. A desync usually first appears as a monster stepping
  differently. Log `(gametic, P_Random index, mobj id, movedir, movecount)` per A_Chase
  call and compare.
