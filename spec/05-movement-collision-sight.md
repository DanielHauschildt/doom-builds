# 05 — Movement, collision, hitscan and sight

Source files: `p_map.c`, `p_maputl.c`, `p_sight.c`, `p_local.h`, plus `R_PointInSubsector`
/ `R_PointOnSide` from `r_main.c` (used by the play simulation) and the blockmap/sector
block-box setup in `p_setup.c`. Notation per `00-conventions.md`; `FixedMul`, `FixedDiv`
(including its overflow clamp) and `R_PointToAngle2` are in chapter 02. Constants
(`MAXRADIUS`, `MAPBLOCKSHIFT`, `USERANGE`, …) are listed in chapter 04.

All results here are game state. Iteration order (blockmap cells, lines within a cell,
things within a cell, intercepts) determines which pickups/specials/damage happen first
and must be reproduced exactly. **[RNG]** marks `P_Random()` calls.

## Global "tm" state

The collision code communicates through globals. Several callers (monster AI in ch 06,
missiles, `P_XYMovement`) read them after a call, so they must exist with exactly these
semantics:

| Global | Set by | Meaning |
|---|---|---|
| `tmthing`, `tmflags` | `P_CheckPosition`, `P_TeleportMove` | mover and its flags at call time |
| `tmx`, `tmy` | same | destination |
| `tmbbox[4]` | same | `[BOXTOP]=y+r`, `[BOXBOTTOM]=y−r`, `[BOXRIGHT]=x+r`, `[BOXLEFT]=x−r` (indices TOP=0, BOTTOM=1, LEFT=2, RIGHT=3) |
| `tmfloorz`, `tmceilingz`, `tmdropoffz` | same, adjusted by `PIT_CheckLine` | highest floor, lowest ceiling, lowest floor contacted |
| `ceilingline` | `P_CheckPosition` (NULL), `PIT_CheckLine` | last line that lowered `tmceilingz` |
| `floatok` | `P_TryMove` | move would fit vertically if mover changed z |
| `spechit[8]`, `numspechit` | `PIT_CheckLine` | special lines touched |
| `opentop`, `openbottom`, `openrange`, `lowfloor` | `P_LineOpening` | |
| `linetarget`, `shootthing`, `shootz`, `la_damage`, `attackrange`, `aimslope` | aim/shoot | |
| `topslope`, `bottomslope` | aim **and** sight (shared variables) | |
| `trace` (divline), `intercepts[]`, `intercept_p`, `earlyout` | `P_PathTraverse` | |
| `validcount` | incremented by many routines | line/sector visit stamp, starts at 1 |

`validcount` is a single global counter shared with the renderer and with
`P_RecursiveSound`. Each user increments it *before* a traversal and compares
`line.validcount == validcount`. Any implementation that preserves "fresh stamp per
traversal" is equivalent.

---

## Geometry helpers (`p_maputl.c`)

### P_AproxDistance

```
P_AproxDistance(dx, dy):
    dx := abs(dx); dy := abs(dy)
    if dx < dy: return dx + dy - (dx >> 1)
    return dx + dy - (dy >> 1)
```
(`abs(MININT)` stays `MININT`, as in C on two's complement.)

### P_PointOnLineSide → 0 (front) or 1 (back)

```
P_PointOnLineSide(x, y, line):
    if line.dx == 0:
        if x <= line.v1.x: return line.dy > 0
        return line.dy < 0
    if line.dy == 0:
        if y <= line.v1.y: return line.dx < 0
        return line.dx > 0
    dx := x - line.v1.x; dy := y - line.v1.y
    left  := FixedMul(line.dy >> FRACBITS, dx)
    right := FixedMul(dy, line.dx >> FRACBITS)
    if right < left: return 0
    return 1                      // points exactly on the line are "back"
```

### P_BoxOnLineSide → 0, 1, or −1 (box crosses)

Uses `ld.slopetype` (computed at load, ch 03: `ST_VERTICAL` if `dx==0`, else
`ST_HORIZONTAL` if `dy==0`, else `ST_POSITIVE` if `FixedDiv(dy,dx) > 0`, else
`ST_NEGATIVE`).

```
switch ld.slopetype:
  ST_HORIZONTAL: p1 := box[TOP] > ld.v1.y;    p2 := box[BOTTOM] > ld.v1.y
                 if ld.dx < 0: p1 ^= 1; p2 ^= 1
  ST_VERTICAL:   p1 := box[RIGHT] < ld.v1.x;  p2 := box[LEFT] < ld.v1.x
                 if ld.dy < 0: p1 ^= 1; p2 ^= 1
  ST_POSITIVE:   p1 := P_PointOnLineSide(box[LEFT],  box[TOP],    ld)
                 p2 := P_PointOnLineSide(box[RIGHT], box[BOTTOM], ld)
  ST_NEGATIVE:   p1 := P_PointOnLineSide(box[RIGHT], box[TOP],    ld)
                 p2 := P_PointOnLineSide(box[LEFT],  box[BOTTOM], ld)
return (p1 == p2) ? p1 : -1
```

### P_PointOnDivlineSide → 0 or 1

`divline_t { x, y, dx, dy }` (all fixed).

```
P_PointOnDivlineSide(x, y, line):
    if line.dx == 0:
        if x <= line.x: return line.dy > 0
        return line.dy < 0
    if line.dy == 0:
        if y <= line.y: return line.dx < 0
        return line.dx > 0
    dx := x - line.x; dy := y - line.y
    if (line.dy ^ line.dx ^ dx ^ dy) & 0x80000000:       // signs decide
        if (line.dy ^ dx) & 0x80000000: return 1
        return 0
    left  := FixedMul(line.dy >> 8, dx >> 8)
    right := FixedMul(dy >> 8, line.dx >> 8)
    if right < left: return 0
    return 1
```

### P_MakeDivline

`dl := { li.v1.x, li.v1.y, li.dx, li.dy }`.

### P_InterceptVector(v2, v1) → fraction along v2

```
den := FixedMul(v1.dy >> 8, v2.dx) - FixedMul(v1.dx >> 8, v2.dy)
if den == 0: return 0                        // parallel
num := FixedMul((v1.x - v2.x) >> 8, v1.dy) + FixedMul((v2.y - v1.y) >> 8, v1.dx)
return FixedDiv(num, den)
```

`P_InterceptVector2` in `p_sight.c` is byte-for-byte the same function.

### P_LineOpening

```
P_LineOpening(line):
    if line.sidenum[1] == -1:             // one-sided
        openrange := 0
        return                            // opentop/openbottom/lowfloor keep stale values
    front := line.frontsector; back := line.backsector
    opentop := min(front.ceilingheight, back.ceilingheight)
    if front.floorheight > back.floorheight:
        openbottom := front.floorheight; lowfloor := back.floorheight
    else:
        openbottom := back.floorheight;  lowfloor := front.floorheight
    openrange := opentop - openbottom
```

### R_PointOnSide and R_PointInSubsector (r_main.c)

`R_PointOnSide(x, y, node)` is identical to `P_PointOnDivlineSide` except the final
products are `left := FixedMul(node.dy >> FRACBITS, dx)` and
`right := FixedMul(dy, node.dx >> FRACBITS)` (no `>> 8` scaling). (The node's
partition `x, y, dx, dy` come from the NODES lump, ch 03.)

```
R_PointInSubsector(x, y):
    if numnodes == 0: return &subsectors[0]
    nodenum := numnodes - 1
    while !(nodenum & NF_SUBSECTOR):             // NF_SUBSECTOR = 0x8000
        node := &nodes[nodenum]
        nodenum := node.children[R_PointOnSide(x, y, node)]
    return &subsectors[nodenum & ~NF_SUBSECTOR]
```

---

## Blockmap and thing links

### Blockmap layout (p_setup.c `P_LoadBlockMap`)

The BLOCKMAP lump is an array of little-endian **signed** int16 words `blockmaplump[]`:
`[0]=originx`, `[1]=originy` (map units), `[2]=width`, `[3]=height` (cells), then
`width*height` offsets (in words, from the start of the lump) to line lists. Each list is a
sequence of linedef numbers terminated by `-1`. Standard node builders start every list
with a `0` word; the engine does **not** skip it, so **linedef 0 is a member of every
cell** (see Quirks). `bmaporgx = originx << FRACBITS`, `bmaporgy = originy << FRACBITS`.
`blocklinks[width*height]` (mobj heads) are cleared to NULL.

Cell of a point: `bx = (x - bmaporgx) >> MAPBLOCKSHIFT`, `by = (y - bmaporgy) >>
MAPBLOCKSHIFT` (arithmetic shift, so points left/below the origin give negative cells).

Sector block boxes (`P_GroupLines`): for each sector, the bbox of all its lines' vertices
gives `blockbox[TOP] = min((bbox[TOP] - bmaporgy + MAXRADIUS) >> 23, bmapheight-1)`,
`blockbox[BOTTOM] = max((bbox[BOTTOM] - bmaporgy - MAXRADIUS) >> 23, 0)`,
`blockbox[RIGHT] = min((bbox[RIGHT] - bmaporgx + MAXRADIUS) >> 23, bmapwidth-1)`,
`blockbox[LEFT] = max((bbox[LEFT] - bmaporgx - MAXRADIUS) >> 23, 0)`.

### P_UnsetThingPosition

```
P_UnsetThingPosition(thing):
    if !(thing.flags & MF_NOSECTOR):
        if thing.snext: thing.snext.sprev := thing.sprev
        if thing.sprev: thing.sprev.snext := thing.snext
        else: thing.subsector.sector.thinglist := thing.snext
    if !(thing.flags & MF_NOBLOCKMAP):
        if thing.bnext: thing.bnext.bprev := thing.bprev
        if thing.bprev: thing.bprev.bnext := thing.bnext
        else:
            bx := (thing.x - bmaporgx) >> MAPBLOCKSHIFT; by := (thing.y - bmaporgy) >> MAPBLOCKSHIFT
            if 0 <= bx < bmapwidth && 0 <= by < bmapheight:
                blocklinks[by*bmapwidth + bx] := thing.bnext
```

The thing's own `snext/sprev/bnext/bprev` are **not** cleared. The head cell is recomputed
from the *current* `x, y`.

### P_SetThingPosition

```
P_SetThingPosition(thing):
    ss := R_PointInSubsector(thing.x, thing.y)
    thing.subsector := ss                               // always, even with MF_NOSECTOR
    if !(thing.flags & MF_NOSECTOR):                    // push at head of sector list
        sec := ss.sector
        thing.sprev := NULL; thing.snext := sec.thinglist
        if sec.thinglist: sec.thinglist.sprev := thing
        sec.thinglist := thing
    if !(thing.flags & MF_NOBLOCKMAP):
        bx, by := cell of (thing.x, thing.y)
        if in range:                                    // push at head of cell list
            link := &blocklinks[by*bmapwidth + bx]
            thing.bprev := NULL; thing.bnext := *link
            if *link: (*link).bprev := thing
            *link := thing
        else:
            thing.bnext := thing.bprev := NULL          // off the blockmap: uncollidable
```

Because insertion is at the head, **cell iteration visits the most recently
linked thing first**. Every successful move relinks, so order changes constantly; follow
it exactly.

### P_BlockLinesIterator

```
P_BlockLinesIterator(x, y, func) -> bool:
    if x < 0 || y < 0 || x >= bmapwidth || y >= bmapheight: return true
    offset := blockmap[y*bmapwidth + x]                 // blockmap = blockmaplump + 4
    for list := blockmaplump + offset; *list != -1; list++:
        ld := &lines[*list]
        if ld.validcount == validcount: continue
        ld.validcount := validcount
        if !func(ld): return false
    return true
```

### P_BlockThingsIterator

```
P_BlockThingsIterator(x, y, func) -> bool:
    if out of range: return true
    for mobj := blocklinks[y*bmapwidth + x]; mobj != NULL; mobj := mobj.bnext:
        if !func(mobj): return false
    return true
```

`mobj.bnext` is read **after** `func(mobj)` returns. If `func` unlinked `mobj` (removal,
or a move into another cell), its stale `bnext` is still followed. No validcount for
things.

---

## Position checking (`p_map.c`)

### PIT_CheckThing

```
PIT_CheckThing(thing) -> bool (false = blocked / stop):
    if !(thing.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE)): return true
    blockdist := thing.radius + tmthing.radius
    if abs(thing.x - tmx) >= blockdist || abs(thing.y - tmy) >= blockdist: return true
    if thing == tmthing: return true

    if tmthing.flags & MF_SKULLFLY:                       // lost soul slams
        damage := ((P_Random() % 8) + 1) * tmthing.info.damage          [RNG]
        P_DamageMobj(thing, tmthing, tmthing, damage)
        tmthing.flags &= ~MF_SKULLFLY
        tmthing.momx := tmthing.momy := tmthing.momz := 0
        P_SetMobjState(tmthing, tmthing.info.spawnstate)
        return false

    if tmthing.flags & MF_MISSILE:
        if tmthing.z > thing.z + thing.height: return true              // over
        if tmthing.z + tmthing.height < thing.z: return true            // under
        if tmthing.target != NULL && (tmthing.target.type == thing.type
              || (tmthing.target.type == MT_KNIGHT  && thing.type == MT_BRUISER)
              || (tmthing.target.type == MT_BRUISER && thing.type == MT_KNIGHT)):
            if thing == tmthing.target: return true                     // own shooter
            if thing.type != MT_PLAYER: return false                    // same species: explode, no damage
        if !(thing.flags & MF_SHOOTABLE):
            return !(thing.flags & MF_SOLID)
        damage := ((P_Random() % 8) + 1) * tmthing.info.damage          [RNG]
        P_DamageMobj(thing, tmthing, tmthing.target, damage)
        return false

    if thing.flags & MF_SPECIAL:
        solid := thing.flags & MF_SOLID
        if tmflags & MF_PICKUP: P_TouchSpecialThing(thing, tmthing)     // ch 07
        return !solid
    return !(thing.flags & MF_SOLID)
```

There is **no height test** for non-missiles: things are infinitely tall for blocking and
pickup purposes. Damage RNG is drawn before `P_DamageMobj`.

### PIT_CheckLine

```
PIT_CheckLine(ld) -> bool:
    if tmbbox[RIGHT] <= ld.bbox[LEFT] || tmbbox[LEFT] >= ld.bbox[RIGHT]
       || tmbbox[TOP] <= ld.bbox[BOTTOM] || tmbbox[BOTTOM] >= ld.bbox[TOP]:
        return true
    if P_BoxOnLineSide(tmbbox, ld) != -1: return true
    // the box touches the line
    if ld.backsector == NULL: return false                      // one-sided
    if !(tmthing.flags & MF_MISSILE):
        if ld.flags & ML_BLOCKING: return false                 // 1
        if tmthing.player == NULL && (ld.flags & ML_BLOCKMONSTERS): return false   // 2
    P_LineOpening(ld)
    if opentop < tmceilingz: tmceilingz := opentop; ceilingline := ld
    if openbottom > tmfloorz: tmfloorz := openbottom
    if lowfloor < tmdropoffz: tmdropoffz := lowfloor
    if ld.special:
        spechit[numspechit] := ld          // NO bounds check, MAXSPECIALCROSS = 8 (see Quirks)
        numspechit++
    return true
```

### P_CheckPosition

```
P_CheckPosition(thing, x, y) -> bool:
    tmthing := thing; tmflags := thing.flags
    tmx := x; tmy := y
    tmbbox := {TOP: y + r, BOTTOM: y - r, RIGHT: x + r, LEFT: x - r}   (r = thing.radius)
    newsubsec := R_PointInSubsector(x, y)
    ceilingline := NULL
    tmfloorz := tmdropoffz := newsubsec.sector.floorheight
    tmceilingz := newsubsec.sector.ceilingheight
    validcount++
    numspechit := 0
    if tmflags & MF_NOCLIP: return true

    // things, box widened by MAXRADIUS
    xl := (tmbbox[LEFT]   - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT
    xh := (tmbbox[RIGHT]  - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT
    yl := (tmbbox[BOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT
    yh := (tmbbox[TOP]    - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT
    for bx := xl..xh:                    // x outer
        for by := yl..yh:                // y inner
            if !P_BlockThingsIterator(bx, by, PIT_CheckThing): return false

    // lines, no margin
    xl := (tmbbox[LEFT] - bmaporgx) >> 23;  xh := (tmbbox[RIGHT] - bmaporgx) >> 23
    yl := (tmbbox[BOTTOM] - bmaporgy) >> 23; yh := (tmbbox[TOP] - bmaporgy) >> 23
    for bx := xl..xh:
        for by := yl..yh:
            if !P_BlockLinesIterator(bx, by, PIT_CheckLine): return false
    return true
```

Things are checked before lines, so items are picked up (and skulls/missiles deal damage)
even if a wall then blocks the move. Pickups are side effects of *any* `P_CheckPosition`
call, including those from `P_ThingHeightClip`, `G_CheckSpot`, nightmare respawn and
arch-vile resurrection checks (only when the mover has `MF_PICKUP`).

### P_TryMove

```
P_TryMove(thing, x, y) -> bool:
    floatok := false
    if !P_CheckPosition(thing, x, y): return false
    if !(thing.flags & MF_NOCLIP):
        if tmceilingz - tmfloorz < thing.height: return false          // doesn't fit
        floatok := true
        if !(thing.flags & MF_TELEPORT) && tmceilingz - thing.z < thing.height: return false
        if !(thing.flags & MF_TELEPORT) && tmfloorz - thing.z > 24*FRACUNIT: return false
        if !(thing.flags & (MF_DROPOFF | MF_FLOAT)) && tmfloorz - tmdropoffz > 24*FRACUNIT:
            return false
    P_UnsetThingPosition(thing)
    oldx := thing.x; oldy := thing.y
    thing.floorz := tmfloorz; thing.ceilingz := tmceilingz
    thing.x := x; thing.y := y
    P_SetThingPosition(thing)
    if !(thing.flags & (MF_TELEPORT | MF_NOCLIP)):
        loop:                                       // C: while (numspechit--)  (ch16 §16.6.2)
            old := numspechit; numspechit := old - 1   // decrement ALWAYS happens
            if old == 0: break                      // leaves numspechit == -1
            ld := spechit[numspechit]               // LAST touched first
            side := P_PointOnLineSide(thing.x, thing.y, ld)
            oldside := P_PointOnLineSide(oldx, oldy, ld)
            if side != oldside && ld.special:
                P_CrossSpecialLine(index of ld, oldside, thing)           // ch 08
    return true
```

- The step-up test (24 units) is strict `>`; a step of exactly 24 is allowed.
- `z` is not changed here; `P_ZMovement` snaps the mover to the new floor next.
- `P_CrossSpecialLine` may teleport the thing (`P_TeleportMove` resets `numspechit := 0`
  and the globals). The loop then ends with `numspechit == -1`, exactly as in the non-teleport case:
  the post-decrement leaves −1 in every case, and −1 is hashed (ch14 T), so it is **not**
  harmless (ch16 §16.6.2).
- Specials are processed in reverse order of discovery, not in crossing order.

### P_ThingHeightClip

```
P_ThingHeightClip(thing) -> bool:
    onfloor := (thing.z == thing.floorz)
    P_CheckPosition(thing, thing.x, thing.y)       // result ignored; may pick up items
    thing.floorz := tmfloorz; thing.ceilingz := tmceilingz
    if onfloor: thing.z := thing.floorz
    else if thing.z + thing.height > thing.ceilingz: thing.z := thing.ceilingz - thing.height
    return !(thing.ceilingz - thing.floorz < thing.height)
```

If `P_CheckPosition` returned false early (blocked by a thing), `tmfloorz/tmceilingz`
are only the subsector sector's values (lines were not examined).

### P_TeleportMove and PIT_StompThing

```
PIT_StompThing(thing):
    if !(thing.flags & MF_SHOOTABLE): return true
    blockdist := thing.radius + tmthing.radius
    if abs(thing.x - tmx) >= blockdist || abs(thing.y - tmy) >= blockdist: return true
    if thing == tmthing: return true
    if tmthing.player == NULL && gamemap != 30: return false      // monsters can't telefrag
    P_DamageMobj(thing, tmthing, tmthing, 10000)
    return true

P_TeleportMove(thing, x, y) -> bool:
    (same tm* initialisation as P_CheckPosition, including validcount++, numspechit := 0,
     ceilingline := NULL, tmfloorz/tmdropoffz/tmceilingz from R_PointInSubsector(x,y).sector)
    for bx in thing-range xl..xh (with MAXRADIUS margin), by in yl..yh:
        if !P_BlockThingsIterator(bx, by, PIT_StompThing): return false
    P_UnsetThingPosition(thing)
    thing.floorz := tmfloorz; thing.ceilingz := tmceilingz
    thing.x := x; thing.y := y
    P_SetThingPosition(thing)
    return true
```

No line checks; the destination floor/ceiling is the containing sector's only. `MF_NOCLIP`
is ignored. Telefrags already applied stay applied if a later monster check fails.
`gamemap == 30` is tested in every game mode.

---

## Sliding (`P_SlideMove`)

Globals: `bestslidefrac`, `secondslidefrac`, `bestslideline`, `secondslideline`,
`slidemo`, `tmxmove`, `tmymove`.

### P_HitSlideLine

```
P_HitSlideLine(ld):
    if ld.slopetype == ST_HORIZONTAL: tmymove := 0; return
    if ld.slopetype == ST_VERTICAL:   tmxmove := 0; return
    side := P_PointOnLineSide(slidemo.x, slidemo.y, ld)
    lineangle := R_PointToAngle2(0, 0, ld.dx, ld.dy)
    if side == 1: lineangle += ANG180
    moveangle := R_PointToAngle2(0, 0, tmxmove, tmymove)
    deltaangle := moveangle - lineangle
    if deltaangle > ANG180: deltaangle += ANG180        // (original; not a proper fold)
    lineangle >>= ANGLETOFINESHIFT; deltaangle >>= ANGLETOFINESHIFT
    movelen := P_AproxDistance(tmxmove, tmymove)
    newlen := FixedMul(movelen, finecosine[deltaangle])
    tmxmove := FixedMul(newlen, finecosine[lineangle])
    tmymove := FixedMul(newlen, finesine[lineangle])
```

### PTR_SlideTraverse

```
PTR_SlideTraverse(in) -> bool:
    if !in.isaline: fatal "PTR_SlideTraverse: not a line?"
    li := in.d.line
    if !(li.flags & ML_TWOSIDED):
        if P_PointOnLineSide(slidemo.x, slidemo.y, li): return true    // ignore back side
        goto isblocking
    P_LineOpening(li)
    if openrange < slidemo.height: goto isblocking
    if opentop - slidemo.z < slidemo.height: goto isblocking
    if openbottom - slidemo.z > 24*FRACUNIT: goto isblocking
    return true
  isblocking:
    if in.frac < bestslidefrac:
        secondslidefrac := bestslidefrac; secondslideline := bestslideline
        bestslidefrac := in.frac; bestslideline := li
    return false
```

Uses the `ML_TWOSIDED` flag (not `backsector`) and the mover's centre for the side test.
No drop-off test.

### P_SlideMove

```
P_SlideMove(mo):
    slidemo := mo; hitcount := 0
  retry:
    hitcount++
    if hitcount == 3: goto stairstep
    if mo.momx > 0: leadx := mo.x + mo.radius; trailx := mo.x - mo.radius
    else:           leadx := mo.x - mo.radius; trailx := mo.x + mo.radius
    if mo.momy > 0: leady := mo.y + mo.radius; traily := mo.y - mo.radius
    else:           leady := mo.y - mo.radius; traily := mo.y + mo.radius
    bestslidefrac := FRACUNIT + 1
    P_PathTraverse(leadx,  leady,  leadx  + mo.momx, leady  + mo.momy, PT_ADDLINES, PTR_SlideTraverse)
    P_PathTraverse(trailx, leady,  trailx + mo.momx, leady  + mo.momy, PT_ADDLINES, PTR_SlideTraverse)
    P_PathTraverse(leadx,  traily, leadx  + mo.momx, traily + mo.momy, PT_ADDLINES, PTR_SlideTraverse)
    if bestslidefrac == FRACUNIT + 1:
      stairstep:
        if !P_TryMove(mo, mo.x, mo.y + mo.momy):
            P_TryMove(mo, mo.x + mo.momx, mo.y)
        return
    bestslidefrac -= 0x800
    if bestslidefrac > 0:
        newx := FixedMul(mo.momx, bestslidefrac); newy := FixedMul(mo.momy, bestslidefrac)
        if !P_TryMove(mo, mo.x + newx, mo.y + newy): goto stairstep
    bestslidefrac := FRACUNIT - (bestslidefrac + 0x800)
    if bestslidefrac > FRACUNIT: bestslidefrac := FRACUNIT
    if bestslidefrac <= 0: return
    tmxmove := FixedMul(mo.momx, bestslidefrac)
    tmymove := FixedMul(mo.momy, bestslidefrac)
    P_HitSlideLine(bestslideline)
    mo.momx := tmxmove; mo.momy := tmymove
    if !P_TryMove(mo, mo.x + tmxmove, mo.y + tmymove): goto retry
```

Notes: the traces use the full momentum `momx/momy`, not the (possibly halved) step from
`P_XYMovement`. `momx == 0` is treated as negative. The stairstep path tries the
**y-only** move first, then x-only, and does **not** change `momx/momy`. Each
`P_PathTraverse` increments `validcount` and resets the intercept list; each `P_TryMove`
may cross special lines (so a slide can trigger lines in the middle).

---

## Path traversal and intercepts (`p_maputl.c`)

```
intercept_t { frac : fixed; isaline : bool; d : line* or mobj* }
MAXINTERCEPTS = 128
PT_ADDLINES = 1, PT_ADDTHINGS = 2, PT_EARLYOUT = 4
```

### PIT_AddLineIntercepts

```
PIT_AddLineIntercepts(ld) -> bool:
    if trace.dx > 16*FRACUNIT || trace.dy > 16*FRACUNIT
       || trace.dx < -16*FRACUNIT || trace.dy < -16*FRACUNIT:
        s1 := P_PointOnDivlineSide(ld.v1.x, ld.v1.y, &trace)
        s2 := P_PointOnDivlineSide(ld.v2.x, ld.v2.y, &trace)
    else:
        s1 := P_PointOnLineSide(trace.x, trace.y, ld)
        s2 := P_PointOnLineSide(trace.x + trace.dx, trace.y + trace.dy, ld)
    if s1 == s2: return true
    P_MakeDivline(ld, &dl)
    frac := P_InterceptVector(&trace, &dl)
    if frac < 0: return true                         // behind the source
    if earlyout && frac < FRACUNIT && ld.backsector == NULL: return false
    append {frac, isaline: true, d: ld}
    return true
```

Long traces test the line's endpoints against the infinite trace; short traces (both
|dx|, |dy| ≤ 16 units) test the trace's endpoints against the *infinite* line. In the short
case a line whose extension crosses the trace is accepted even if the segment does not
(see Quirks). `frac > FRACUNIT` entries are stored but never traversed.

### PIT_AddThingIntercepts

```
PIT_AddThingIntercepts(thing) -> bool:
    tracepositive := (trace.dx ^ trace.dy) > 0        // signed int comparison
    if tracepositive:
        x1 := thing.x - r; y1 := thing.y + r; x2 := thing.x + r; y2 := thing.y - r
    else:
        x1 := thing.x - r; y1 := thing.y - r; x2 := thing.x + r; y2 := thing.y + r
    s1 := P_PointOnDivlineSide(x1, y1, &trace); s2 := P_PointOnDivlineSide(x2, y2, &trace)
    if s1 == s2: return true
    dl := {x1, y1, x2 - x1, y2 - y1}
    frac := P_InterceptVector(&trace, &dl)
    if frac < 0: return true
    append {frac, isaline: false, d: thing}
    return true
```

A thing is hit when the trace crosses one diagonal of its box (the diagonal chosen to be
roughly perpendicular to the trace). No validcount: things are found once per visited cell.

### P_TraverseIntercepts

```
P_TraverseIntercepts(func, maxfrac) -> bool:
    count := intercept_p - intercepts
    in := NULL
    repeat count times:
        dist := MAXINT
        for scan in intercepts[0 .. intercept_p):     // array order
            if scan.frac < dist: dist := scan.frac; in := scan
        if dist > maxfrac: return true
        if !func(in): return false
        in.frac := MAXINT                             // consumed
    return true
```

Selection by strictly smallest `frac`; ties go to the entry added first. Since lines of a
cell are added before its things, a line and thing at the same `frac` resolve to the
line (if in the same or an earlier cell).

### P_PathTraverse

```
P_PathTraverse(x1, y1, x2, y2, flags, trav) -> bool:
    earlyout := flags & PT_EARLYOUT
    validcount++
    intercept_p := intercepts                                 // empty list
    if ((x1 - bmaporgx) & (MAPBLOCKSIZE-1)) == 0: x1 += FRACUNIT   // avoid exact cell edge
    if ((y1 - bmaporgy) & (MAPBLOCKSIZE-1)) == 0: y1 += FRACUNIT
    trace := {x1, y1, x2 - x1, y2 - y1}                       // uses the nudged start
    x1 -= bmaporgx; y1 -= bmaporgy; xt1 := x1 >> 23; yt1 := y1 >> 23
    x2 -= bmaporgx; y2 -= bmaporgy; xt2 := x2 >> 23; yt2 := y2 >> 23

    if xt2 > xt1:   mapxstep := 1;  partial := FRACUNIT - ((x1 >> 7) & (FRACUNIT-1))
                    ystep := FixedDiv(y2 - y1, abs(x2 - x1))
    elif xt2 < xt1: mapxstep := -1; partial := (x1 >> 7) & (FRACUNIT-1)
                    ystep := FixedDiv(y2 - y1, abs(x2 - x1))
    else:           mapxstep := 0;  partial := FRACUNIT; ystep := 256*FRACUNIT
    yintercept := (y1 >> 7) + FixedMul(partial, ystep)

    if yt2 > yt1:   mapystep := 1;  partial := FRACUNIT - ((y1 >> 7) & (FRACUNIT-1))
                    xstep := FixedDiv(x2 - x1, abs(y2 - y1))
    elif yt2 < yt1: mapystep := -1; partial := (y1 >> 7) & (FRACUNIT-1)
                    xstep := FixedDiv(x2 - x1, abs(y2 - y1))
    else:           mapystep := 0;  partial := FRACUNIT; xstep := 256*FRACUNIT
    xintercept := (x1 >> 7) + FixedMul(partial, xstep)

    mapx := xt1; mapy := yt1
    for count := 0; count < 64; count++:
        if flags & PT_ADDLINES:
            if !P_BlockLinesIterator(mapx, mapy, PIT_AddLineIntercepts): return false
        if flags & PT_ADDTHINGS:
            if !P_BlockThingsIterator(mapx, mapy, PIT_AddThingIntercepts): return false
        if mapx == xt2 && mapy == yt2: break
        if (yintercept >> FRACBITS) == mapy:
            yintercept += ystep; mapx += mapxstep
        elif (xintercept >> FRACBITS) == mapx:
            xintercept += xstep; mapy += mapystep
        // else: no step this iteration (same cell is scanned again)
    return P_TraverseIntercepts(trav, FRACUNIT)
```

`x >> 7` converts map fixed-point to "cell units with 16 fractional bits". At most 64
iterations (cells). Callers: `P_SlideMove`, `P_AimLineAttack`, `P_LineAttack`,
`P_UseLines`. No caller in the game passes `PT_EARLYOUT`.

---

## Hitscan

### P_AimLineAttack

```
P_AimLineAttack(t1, angle, distance) -> slope:
    a := angle >> ANGLETOFINESHIFT
    shootthing := t1
    x2 := t1.x + (distance >> FRACBITS) * finecosine[a]       // integer multiply
    y2 := t1.y + (distance >> FRACBITS) * finesine[a]
    shootz := t1.z + (t1.height >> 1) + 8*FRACUNIT
    topslope := 100*FRACUNIT/160        // = 40960
    bottomslope := -100*FRACUNIT/160    // = -40960
    attackrange := distance
    linetarget := NULL
    P_PathTraverse(t1.x, t1.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_AimTraverse)
    return linetarget ? aimslope : 0
```

### PTR_AimTraverse

```
PTR_AimTraverse(in):
    if in.isaline:
        li := in.d.line
        if !(li.flags & ML_TWOSIDED): return false
        P_LineOpening(li)
        if openbottom >= opentop: return false
        dist := FixedMul(attackrange, in.frac)
        if li.frontsector.floorheight != li.backsector.floorheight:
            slope := FixedDiv(openbottom - shootz, dist)
            if slope > bottomslope: bottomslope := slope
        if li.frontsector.ceilingheight != li.backsector.ceilingheight:
            slope := FixedDiv(opentop - shootz, dist)
            if slope < topslope: topslope := slope
        if topslope <= bottomslope: return false
        return true
    th := in.d.thing
    if th == shootthing: return true
    if !(th.flags & MF_SHOOTABLE): return true
    dist := FixedMul(attackrange, in.frac)
    thingtopslope := FixedDiv(th.z + th.height - shootz, dist)
    if thingtopslope < bottomslope: return true
    thingbottomslope := FixedDiv(th.z - shootz, dist)
    if thingbottomslope > topslope: return true
    if thingtopslope > topslope: thingtopslope := topslope
    if thingbottomslope < bottomslope: thingbottomslope := bottomslope
    aimslope := (thingtopslope + thingbottomslope) / 2       // C division
    linetarget := th
    return false
```

The first shootable thing within the vertical window is the target, even if it is a
friendly/any species. `dist` may be 0 at `frac = 0`; `FixedDiv` then returns its overflow
clamp (ch 02), no division by zero.

### P_LineAttack

```
P_LineAttack(t1, angle, distance, slope, damage):
    a := angle >> ANGLETOFINESHIFT
    shootthing := t1; la_damage := damage
    x2 := t1.x + (distance >> FRACBITS) * finecosine[a]
    y2 := t1.y + (distance >> FRACBITS) * finesine[a]
    shootz := t1.z + (t1.height >> 1) + 8*FRACUNIT
    attackrange := distance
    aimslope := slope
    P_PathTraverse(t1.x, t1.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, PTR_ShootTraverse)
```

### PTR_ShootTraverse

```
PTR_ShootTraverse(in):
    if in.isaline:
        li := in.d.line
        if li.special: P_ShootSpecialLine(shootthing, li)       // ch 08 (every line reached)
        if !(li.flags & ML_TWOSIDED): goto hitline
        P_LineOpening(li)
        dist := FixedMul(attackrange, in.frac)
        if li.frontsector.floorheight != li.backsector.floorheight:
            if FixedDiv(openbottom - shootz, dist) > aimslope: goto hitline
        if li.frontsector.ceilingheight != li.backsector.ceilingheight:
            if FixedDiv(opentop - shootz, dist) < aimslope: goto hitline
        return true
      hitline:
        frac := in.frac - FixedDiv(4*FRACUNIT, attackrange)
        x := trace.x + FixedMul(trace.dx, frac)
        y := trace.y + FixedMul(trace.dy, frac)
        z := shootz + FixedMul(aimslope, FixedMul(frac, attackrange))
        if li.frontsector.ceilingpic == skyflatnum:
            if z > li.frontsector.ceilingheight: return false            // into the sky: no puff
            if li.backsector != NULL && li.backsector.ceilingpic == skyflatnum: return false
        P_SpawnPuff(x, y, z)                                             [RNG ×4, ch 04]
        return false
    th := in.d.thing
    if th == shootthing: return true
    if !(th.flags & MF_SHOOTABLE): return true
    dist := FixedMul(attackrange, in.frac)
    thingtopslope := FixedDiv(th.z + th.height - shootz, dist)
    if thingtopslope < aimslope: return true
    thingbottomslope := FixedDiv(th.z - shootz, dist)
    if thingbottomslope > aimslope: return true
    frac := in.frac - FixedDiv(10*FRACUNIT, attackrange)
    x, y, z := as above with this frac
    if in.d.thing.flags & MF_NOBLOOD: P_SpawnPuff(x, y, z)                [RNG ×4]
    else: P_SpawnBlood(x, y, z, la_damage)                                [RNG ×4]
    if la_damage: P_DamageMobj(th, shootthing, shootthing, la_damage)     // ch 07
    return false
```

The sky test uses the line's **front** sector regardless of which side the shot comes
from. The puff/blood is spawned before damage is applied.

---

## Use lines

```
P_UseLines(player):
    usething := player.mo
    a := player.mo.angle >> ANGLETOFINESHIFT
    x1 := mo.x; y1 := mo.y
    x2 := x1 + (USERANGE >> FRACBITS) * finecosine[a]       // 64 units from the centre
    y2 := y1 + (USERANGE >> FRACBITS) * finesine[a]
    P_PathTraverse(x1, y1, x2, y2, PT_ADDLINES, PTR_UseTraverse)

PTR_UseTraverse(in):
    if !in.d.line.special:
        P_LineOpening(in.d.line)
        if openrange <= 0:
            S_StartSound(usething, sfx_noway)
            return false
        return true
    side := (P_PointOnLineSide(usething.x, usething.y, in.d.line) == 1) ? 1 : 0
    P_UseSpecialLine(usething, in.d.line, side)              // ch 08
    return false                                             // only the first special line
```

Openings with `openrange > 0` (including too-low ones) let the use continue through. The
"oof" (`sfx_noway`) is played on the first closed non-special line.

---

## Radius attacks

```
P_RadiusAttack(spot, source, damage):
    dist := (damage + MAXRADIUS) << FRACBITS        // 32-bit wrap: equals damage << 16, see below
    yh := (spot.y + dist - bmaporgy) >> 23; yl := (spot.y - dist - bmaporgy) >> 23
    xh := (spot.x + dist - bmaporgx) >> 23; xl := (spot.x - dist - bmaporgx) >> 23
    bombspot := spot; bombsource := source; bombdamage := damage
    for y := yl..yh:              // y OUTER
        for x := xl..xh:          // x inner
            P_BlockThingsIterator(x, y, PIT_RadiusAttack)

PIT_RadiusAttack(thing):
    if !(thing.flags & MF_SHOOTABLE): return true
    if thing.type == MT_CYBORG || thing.type == MT_SPIDER: return true
    dx := abs(thing.x - bombspot.x); dy := abs(thing.y - bombspot.y)
    dist := max(dx, dy)
    dist := (dist - thing.radius) >> FRACBITS
    if dist < 0: dist := 0
    if dist >= bombdamage: return true
    if P_CheckSight(thing, bombspot):
        P_DamageMobj(thing, bombspot, bombsource, bombdamage - dist)
    return true
```

About `dist`: `MAXRADIUS` is `32*FRACUNIT`, so `(damage + MAXRADIUS) << FRACBITS` is
`(damage << 16) + (32 << 32)`, and in 32-bit wrapping arithmetic the second term vanishes:
`dist == damage << 16` exactly. Implement it as written with 32-bit wrap (result:
`damage*FRACUNIT`). The cell range therefore covers `damage` units around the spot, not
`damage + 32`; things whose centre lies in a cell outside that range are not damaged even
if their radius would reach.

Distance is Chebyshev (max of |dx|, |dy|) minus the target's radius, in whole units.
The bombspot itself is hit if shootable (e.g. a barrel's own explosion hits the barrel —
its health is already ≤ 0 and `P_DamageMobj` ignores it, ch 07).

---

## Sector height changes (crushing)

```
P_ChangeSector(sector, crunch) -> bool nofit:
    nofit := false; crushchange := crunch
    for x := sector.blockbox[LEFT] .. sector.blockbox[RIGHT]:      // x OUTER
        for y := sector.blockbox[BOTTOM] .. sector.blockbox[TOP]:
            P_BlockThingsIterator(x, y, PIT_ChangeSector)
    return nofit

PIT_ChangeSector(thing):
    if P_ThingHeightClip(thing): return true
    if thing.health <= 0:                                  // corpses → gibs
        P_SetMobjState(thing, S_GIBS)
        thing.flags &= ~MF_SOLID
        thing.height := 0; thing.radius := 0
        return true
    if thing.flags & MF_DROPPED:
        P_RemoveMobj(thing)
        return true
    if !(thing.flags & MF_SHOOTABLE): return true
    nofit := true
    if crushchange && !(leveltime & 3):
        P_DamageMobj(thing, NULL, NULL, 10)
        mo := P_SpawnMobj(thing.x, thing.y, thing.z + thing.height/2, MT_BLOOD)   [RNG]
        mo.momx := (P_Random() - P_Random()) << 12                                [RNG][RNG]
        mo.momy := (P_Random() - P_Random()) << 12                                [RNG][RNG]
    return true
```

- Every blockmap-linked thing in the cell range is clipped, whether or not it is in the
  moving sector. Things with `MF_NOBLOCKMAP` (missiles, puffs, blood, fog) are never
  adjusted.
- `thing.height/2` is C division. Crush blood (no tic randomisation, unlike
  `P_SpawnBlood`) has horizontal momentum and moves through `P_TryMove`; it is not in the
  list of types excluded from `P_CrossSpecialLine` (ch 08), so it can activate
  monster-crossable lines.
- The caller (ch 08) may call `P_ChangeSector` twice per tic when it reverts a blocked
  move: the second pass repeats clipping, gibbing and (if `crunch`) damage.

---

## Sight (`p_sight.c`)

Globals: `sightzstart`, `topslope`, `bottomslope` (shared with aiming), `strace`
(divline), `t2x`, `t2y`.

### P_DivlineSide → 0 front, 1 back, 2 on

```
P_DivlineSide(x, y, node):
    if node.dx == 0:
        if x == node.x: return 2
        if x <= node.x: return node.dy > 0
        return node.dy < 0
    if node.dy == 0:
        if x == node.y: return 2            // BUG: compares x with node.y (keep it)
        if y <= node.y: return node.dx < 0
        return node.dx > 0
    dx := x - node.x; dy := y - node.y
    left  := (node.dy >> FRACBITS) * (dx >> FRACBITS)    // plain int multiply, wraps
    right := (dy >> FRACBITS) * (node.dx >> FRACBITS)
    if right < left: return 0
    if left == right: return 2
    return 1
```

### P_CrossSubsector

```
P_CrossSubsector(num) -> bool:
    sub := &subsectors[num]
    for each seg in segs[sub.firstline .. sub.firstline + sub.numlines):
        line := seg.linedef
        if line.validcount == validcount: continue
        line.validcount := validcount
        s1 := P_DivlineSide(line.v1.x, line.v1.y, &strace)
        s2 := P_DivlineSide(line.v2.x, line.v2.y, &strace)
        if s1 == s2: continue
        divl := {line.v1.x, line.v1.y, line.v2.x - line.v1.x, line.v2.y - line.v1.y}
        s1 := P_DivlineSide(strace.x, strace.y, &divl)
        s2 := P_DivlineSide(t2x, t2y, &divl)
        if s1 == s2: continue
        if !(line.flags & ML_TWOSIDED): return false
        front := seg.frontsector; back := seg.backsector
        if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight:
            continue
        opentop := min(front.ceilingheight, back.ceilingheight)
        openbottom := max(front.floorheight, back.floorheight)
        if openbottom >= opentop: return false
        frac := P_InterceptVector2(&strace, &divl)
        if front.floorheight != back.floorheight:
            slope := FixedDiv(openbottom - sightzstart, frac)
            if slope > bottomslope: bottomslope := slope
        if front.ceilingheight != back.ceilingheight:
            slope := FixedDiv(opentop - sightzstart, frac)
            if slope < topslope: topslope := slope
        if topslope <= bottomslope: return false
    return true
```

(Sides compared with `==`, so a value of 2 ("on") differs from 0 and 1.)

### P_CrossBSPNode

```
P_CrossBSPNode(bspnum) -> bool:
    if bspnum & NF_SUBSECTOR:
        if bspnum == -1: return P_CrossSubsector(0)       // (int)-1 as node number
        return P_CrossSubsector(bspnum & ~NF_SUBSECTOR)
    bsp := &nodes[bspnum]                                 // partition x,y,dx,dy used as divline
    side := P_DivlineSide(strace.x, strace.y, bsp)
    if side == 2: side := 0
    if !P_CrossBSPNode(bsp.children[side]): return false
    if side == P_DivlineSide(t2x, t2y, bsp): return true
    return P_CrossBSPNode(bsp.children[side ^ 1])
```

(Node children are **unsigned** 16-bit; `NF_SUBSECTOR = 0x8000`. `bspnum == -1` only
occurs for the initial call `P_CrossBSPNode(numnodes - 1)` on a map with zero nodes
(a single subsector), which then tests subsector 0.)

### P_CheckSight

```
P_CheckSight(t1, t2) -> bool:
    s1 := index of t1.subsector.sector; s2 := index of t2.subsector.sector
    pnum := s1*numsectors + s2
    if rejectmatrix[pnum >> 3] & (1 << (pnum & 7)): return false
    validcount++
    sightzstart := t1.z + t1.height - (t1.height >> 2)        // eye at 3/4 height
    topslope := (t2.z + t2.height) - sightzstart               // height differences, not slopes:
    bottomslope := t2.z - sightzstart                          // "slope" at frac = 1
    strace := {t1.x, t1.y, t2.x - t1.x, t2.y - t1.y}
    t2x := t2.x; t2y := t2.y
    return P_CrossBSPNode(numnodes - 1)
```

Sight is symmetric only approximately (eye height comes from `t1`). There is no
field-of-view test here (ch 06 does that). The slopes are `dz / frac` with `frac` in
[0, 1] along `strace`, consistent with the initial `dz` at `frac = 1`.

---

## Quirks to preserve

1. **Linedef 0 in every blockmap cell.** The leading `0` of each cell list is processed as
   linedef 0. With validcount it is examined once per traversal, first in the first cell
   visited; this affects the order of `spechit` and intercept insertion.
2. **Blockmap offsets are signed int16.** Lumps larger than 32767 words produce negative
   offsets (broken maps in the original). Do not "fix" by reading unsigned.
3. **Head insertion** in sector and block lists: iteration order is most-recently-linked
   first.
4. **Infinite-height actors**: `PIT_CheckThing` ignores z except for missiles; pickups ignore
   z completely.
5. **Pickups before line checks**: items can be collected through a wall or across a ledge
   when the box overlaps, even when the move then fails.
6. **spechit overflow.** `spechit` has 8 entries and no bounds check. linuxdoom writes past
   the array into whatever globals follow. The DOS v1.9 layout that demos depend on is
   (as emulated by Chocolate Doom / PrBoom+, not derivable from the GPL source):
   when `numspechit` (after increment) is 9..12, `tmbbox[numspechit-9]` is overwritten;
   13 → `crushchange`; 14 → `nofit`; the value written is the DOS address of the line,
   `0x01C09C98 + lineindex * 0x3E`. Beyond 14 the behavior is not emulated. A conforming
   implementation must at least store all entries (unbounded list) and process them all in
   reverse order; emulating the overwrite is needed only for the few demos that trigger it.
7. **Intercepts overflow.** `intercepts[128]` has no bounds check; linuxdoom keeps writing
   past the end (and traverses all entries). Store all intercepts (unbounded list). For DOS
   demo compatibility, emulate the memory corruption exactly as Chocolate Doom
   (`p_maputl.c`, `InterceptsOverrun`) does — verified against its source:

   Each time an intercept is stored (in `PIT_AddLineIntercepts` and
   `PIT_AddThingIntercepts`), let `n` = its 0-based index. If `n <= 128` nothing happens.
   Otherwise `location := (n - 129) * 12` and three 32-bit writes are made:
   `write(location, frac)`, `write(location + 4, isaline ? 1 : 0)`,
   `write(location + 8, <pointer value>)` (the pointer value is not meaningful; Chocolate
   Doom writes the host pointer — only the first two writes are reliably reproducible).

   `write(loc, value)` walks this region table, in order, accumulating `offset` from 0; the
   first region with `offset + len > loc` receives the write; later regions are untouched:

   | # | len (bytes) | target | # | len | target |
   |---|---|---|---|---|---|
   | 1 | 4 | (none) | 12 | 4 | (none: swingx) |
   | 2 | 4 | (none: earlyout) | 13 | 4 | (none: swingy) |
   | 3 | 4 | (none: intercept_p) | 14 | 4 | (none) |
   | 4 | 4 | `lowfloor` | 15 | 40 | `playerstarts` (**int16** array) |
   | 5 | 4 | `openbottom` | 16 | 4 | (none: blocklinks) |
   | 6 | 4 | `opentop` | 17 | 4 | `bmapwidth` |
   | 7 | 4 | `openrange` | 18 | 4 | (none: blockmap) |
   | 8 | 4 | (none) | 19 | 4 | `bmaporgx` |
   | 9 | 120 | (none: activeplats) | 20 | 4 | `bmaporgy` |
   | 10 | 8 | (none) | 21 | 4 | (none: blockmaplump) |
   | 11 | 4 | `bulletslope` | 22 | 4 | `bmapheight` |

   For a 32-bit target: `target_as_int32_array[(loc - offset) / 4] := value`.
   For `playerstarts` (4 `mapthing_t` of five int16 each = 40 bytes, viewed as int16[20]):
   `i := (loc - offset) / 2; arr[i] := value & 0xFFFF; arr[i+1] := (value >> 16) & 0xFFFF`.
   "(none)" regions absorb the write with no effect.
8. **Short-trace phantom lines** in `PIT_AddLineIntercepts` (|dx|,|dy| ≤ 16 units): lines in
   visited cells whose infinite extension crosses the trace are registered. Affects
   `P_SlideMove` (momentum ≤ 16 units/tic) — part of the original sliding behavior.
9. **Things are only found in visited cells**; a thing whose centre is in an unvisited cell
   is missed by hitscan/aim even if its box overlaps the trace. The thing's hit shape is a
   box diagonal. When `P_PathTraverse` fails to step (neither intercept test matches) it
   rescans the same cell, adding its things again (duplicate intercepts).
10. **Trace start nudge** of +1 unit when the start lies exactly on a cell edge; puff
    positions use the nudged `trace`.
11. **Sliding**: stairstep keeps full momentum and tries y before x; `momx == 0` treated as
    negative; `deltaangle > ANG180` "fix" adds ANG180; `secondslideline` unused; slide traces
    ignore drop-offs. Together with the positive-only move split in `P_XYMovement` (ch 04)
    these produce the original **wallrunning** (faster movement along some walls) and
    direction-dependent sliding. They emerge automatically from the exact code — do not
    special-case them.
12. **`P_DivlineSide` horizontal bug** (`x == node.y`).
13. **Shared `topslope/bottomslope`** between sight and aiming.
14. **Radius attack cell range** is `damage` units, not `damage + 32` (wrap of
    `MAXRADIUS << 16`). Bosses (cyborg, spider) immune. Uses `P_CheckSight(thing, bombspot)`.
15. **Sky hacks**: hitscan uses the front sector's ceiling; missiles use
    `ceilingline.backsector` (ch 04).
16. **`P_LineOpening` on one-sided lines** leaves `opentop/openbottom/lowfloor` stale.
    `PTR_SlideTraverse`, `PTR_AimTraverse` and `PTR_ShootTraverse` decide two-sidedness by
    the `ML_TWOSIDED` flag, `PIT_CheckLine` by `backsector`; a line with a back side but no
    `ML_TWOSIDED` flag blocks sliding/shots but not movement.
17. **Telefrag only for players** except on map 30; P_TeleportMove does no line checks.
18. **REJECT shorter than `ceil(numsectors²/8)` bytes**: the original reads past the lump
    into zone memory. Recommended: treat missing bytes as 0 (not rejected). (Chocolate Doom
    pads with specific zone-header bytes; only relevant to a few PWADs.)
19. **`P_ChangeSector` gibbing** applies to anything with `health <= 0` that doesn't fit,
    including dead players; gibbed things get radius/height 0.

## Verification

- Unit tests for the primitives with hand-computed values: `P_PointOnLineSide` on
  axis-aligned and diagonal lines (on-line point → 1), `P_BoxOnLineSide` for all four
  slope types, `P_InterceptVector` against a crossing pair,
  `P_AproxDistance(3<<16, 4<<16) = 0x58000` (3 + 4 − 1.5 = 5.5 units).
- Blockmap iteration: build a test map where linedef 0 is far away and verify it is still
  passed to `PIT_*` functions once per traversal.
- `P_PathTraverse`: for traces of random direction, compare the ordered list of
  (line/thing, frac) passed to a recording traverser against a reference port.
- `P_SlideMove`: replay DEMO1–DEMO4 of the IWAD (ch 13); sliding errors typically show up
  within the first few hundred tics as a position mismatch of the player.
- `P_CheckSight`: compare boolean results for all monster/player pairs over a few
  hundred tics of a demo against a reference port (a mismatch shows up as monsters
  waking at different tics).
- RNG: count `P_Random` calls per tic during a demo and compare against the reference;
  hitscan (4 per puff/blood), crushers (5 per damaged thing per crush tic, plus any drawn inside `P_DamageMobj`), skull/missile contact
  (1 each) are the usual culprits.
