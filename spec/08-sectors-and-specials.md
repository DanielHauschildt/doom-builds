# 08 — Sectors and specials

Linedef specials (walk, use, shoot, scroll), sector specials, and the thinkers that move
floors, ceilings, doors and platforms or change light levels. Also switches, animated
textures and flats, teleporters, and the level exits these specials cause. The source files
are `p_spec.c/h`, `p_doors.c`, `p_floor.c`, `p_ceilng.c`, `p_plats.c`, `p_lights.c`,
`p_switch.c` and `p_telept.c`, plus `P_TeleportMove`, `P_ChangeSector` and the call sites in
`p_map.c`, `p_user.c`, `p_tick.c`, `p_enemy.c` and `p_setup.c`.

Notation follows chapter 00. `FRACUNIT = 0x10000`. "LCS", "HCS", "LFS", "HFS" and "NHF" are
short for the utility functions below: Lowest/Highest Ceiling/Floor Surrounding, and Next
Higher Floor. All heights are fixed_t. In speed columns, "1" means `FRACUNIT` per tic.

---

## 1. Where specials are called from (per tic order)

`P_Ticker` (chapter 01/04) does the following each tic:

1. `P_PlayerThink` for each player in game, in player order. Near the end of the player's
   movement code, after `P_CalcHeight`, it does this:
   `if (player->mo->subsector->sector->special) P_PlayerInSpecialSector(player)`. This call
   is skipped for dead players (`PST_DEAD` returns early via `P_DeathThink`).
2. `P_RunThinkers`. Thinkers run in creation order, since new thinkers are added at the
   tail. A thinker whose `function == -1` (removed) is unlinked and freed when reached, and
   one whose `function == NULL` is skipped (this is "stasis" for plats and ceilings). All
   movers and light thinkers in this chapter are thinkers.
3. `P_UpdateSpecials`: the level timer, texture/flat animation, scrolling walls, and switch
   button timers.
4. `P_RespawnSpecials` (chapter 07), then `leveltime++`.

Trigger entry points:

- **Walk-over.** `P_TryMove` (chapter 05) moves a thing whose flags do not include
  `MF_TELEPORT|MF_NOCLIP`. It then walks `spechit[]` from the last entry to the first. For
  each line where `P_PointOnLineSide` differs between the old and new position and
  `line->special != 0`, it calls `P_CrossSpecialLine(linenum, oldside, thing)`. Here
  `oldside` is the side the thing came **from**: 0 = front, 1 = back.
- **Use.** `PTR_UseTraverse` calls `P_UseSpecialLine(usething, line, side)`. Here `side` is
  1 when the user's origin is on the back side of the line. Monsters call it from `P_Move`
  (chapter 06) for every line in `spechit[]` after a blocked move, always with `side = 0`.
  The return value matters there: if any call returns true, the move counts as "good".
- **Gun.** `PTR_ShootTraverse` (chapter 05) calls `P_ShootSpecialLine(shootthing, line)`
  for every line the hitscan trace reaches that has `special != 0`. This call happens
  **before** the code decides whether the line stops the shot, so a shot can trigger a gun
  line it passes through.

---

## 2. Utility functions

`sector->lines[]` lists the sector's lines in increasing line index order. It is built by
`P_GroupLines` (chapter 03), and that order is significant for every search below.
`MAXINT = 0x7fffffff`.

### getSide(currentSector, line, side)
`return &sides[ sectors[currentSector].lines[line]->sidenum[side] ]`. Here `line` is an
index into that sector's line list, not a global line number.

### getSector(currentSector, line, side)
`return sides[ sectors[currentSector].lines[line]->sidenum[side] ].sector`

### twoSided(sector, line)
`return sectors[sector].lines[line]->flags & ML_TWOSIDED` (ML_TWOSIDED = 4). It returns the
masked value, not a boolean.

### getNextSector(line, sec)
```
if (!(line->flags & ML_TWOSIDED)) return NULL
if (line->frontsector == sec) return line->backsector
return line->frontsector
```
The result is decided by the TWOSIDED flag alone, not by whether a back side exists.

### P_FindLowestFloorSurrounding(sec)
Start with `floor = sec->floorheight`. For each line, take `other = getNextSector`, skip it
if NULL, and set `floor = other->floorheight` if it is lower. Return `floor`. The result is
never above the sector's own floor.

### P_FindHighestFloorSurrounding(sec)
Same loop, but start with `floor = -500*FRACUNIT` and keep the maximum. The sector's own
floor is **not** included. If no neighbour exists, or every neighbour is below −500, the
result is −500·FRACUNIT.

### P_FindNextHighestFloor(sec, currentheight)
Reference (DOS v1.9) rule, which is the one to implement (ch13 #9):
```
height := currentheight; h := 0          // heightlist has room for 22 entries
for i in 0 .. sec->linecount-1:
    other := getNextSector(sec->lines[i], sec); if !other: continue
    if other->floorheight > height:
        if h == 21: height := other->floorheight          // stack-overwrite emulation
        else if h == 22: fatal "Sector with more than 22 adjoining sectors"
        heightlist[h++] := other->floorheight
if h == 0: return (gameversion < exe_doom_1_5) ? 0 : currentheight   // ch16 §16.5.10
return min(heightlist[0 .. h-1])
```
The list is per *line*, not per distinct sector. Once 21 entries are held, the comparison
height itself is raised to the 22nd entry's floor, so only even higher floors still qualify.
linuxdoom-1.10 differs (do **not** implement for the reference): it stops scanning once
`h >= 20` (checked after every line) and prints "Sector with more than 20 adjoining
sectors" to stderr.

### P_FindLowestCeilingSurrounding(sec)
Start with `height = MAXINT`. Take the minimum `ceilingheight` over all neighbours. The
sector's own ceiling is not included. With no neighbours the result is MAXINT, and
`MAXINT − 4·FRACUNIT` is then a valid door top.

### P_FindHighestCeilingSurrounding(sec)
Start with `height = 0` and take the maximum neighbour ceiling. If every neighbour ceiling
is below 0, the result is 0.

### P_FindSectorFromLineTag(line, start)
```
for i := start+1 .. numsectors-1: if sectors[i].tag == line->tag: return i
return -1
```
Callers loop as `secnum := -1; while ((secnum := P_FindSectorFromLineTag(line, secnum)) >= 0)`.
The search continues from **whatever value the caller's `secnum` holds**, which is what
causes the stair bug (§8.3). A line with tag 0 matches every sector with tag 0.

### P_FindMinSurroundingLight(sector, max)
Start with `min = max` and take the minimum `lightlevel` over all neighbours.

### P_FindShortestTextureAround / lower-texture rule
linuxdoom-1.10 has **no** function by this name. The shortest-lower-texture search is inline
in `EV_DoFloor` (`raiseToTexture`, §8.2). That search accepts any `bottomtexture >= 0`.
Texture number **0** means "no texture" in a sidedef, but it still passes the test, so a
missing lower texture counts with `textureheight[0]`. `textureheight[0]` is the height of
the first texture in TEXTURE1, taken from the IWAD.

---

## 3. T_MovePlane (exact)

```
result_e T_MovePlane(sector, speed, dest, crush, floorOrCeiling, direction)
  // result: ok=0, crushed=1, pastdest=2
  if floorOrCeiling == 0:                         // FLOOR
    if direction == -1:
      if sector->floorheight - speed < dest:
        lastpos := floorheight; floorheight := dest
        if P_ChangeSector(sector, crush):
          floorheight := lastpos; P_ChangeSector(sector, crush)
        return pastdest                           // even if it was restored
      else:
        lastpos := floorheight; floorheight -= speed
        if P_ChangeSector(sector, crush):
          floorheight := lastpos; P_ChangeSector(sector, crush)
          return crushed
    elif direction == 1:
      if sector->floorheight + speed > dest:
        lastpos := floorheight; floorheight := dest
        if P_ChangeSector(sector, crush):
          floorheight := lastpos; P_ChangeSector(sector, crush)
        return pastdest
      else:
        lastpos := floorheight; floorheight += speed
        if P_ChangeSector(sector, crush):
          if crush == true: return crushed         // keeps the new height
          floorheight := lastpos; P_ChangeSector(sector, crush)
          return crushed
  elif floorOrCeiling == 1:                       // CEILING
    if direction == -1:
      if sector->ceilingheight - speed < dest:
        lastpos := ceilingheight; ceilingheight := dest
        if P_ChangeSector(sector, crush):
          ceilingheight := lastpos; P_ChangeSector(sector, crush)
        return pastdest
      else:
        lastpos := ceilingheight; ceilingheight -= speed
        if P_ChangeSector(sector, crush):
          if crush == true: return crushed         // keeps the new height
          ceilingheight := lastpos; P_ChangeSector(sector, crush)
          return crushed
    elif direction == 1:
      if sector->ceilingheight + speed > dest:
        lastpos := ceilingheight; ceilingheight := dest
        if P_ChangeSector(sector, crush):
          ceilingheight := lastpos; P_ChangeSector(sector, crush)
        return pastdest
      else:
        ceilingheight += speed
        P_ChangeSector(sector, crush)              // result ignored; never "crushed"
  return ok
```
Notes:
- The overshoot tests are `<` and `>`, so landing exactly on `dest` in a normal step returns
  `ok`. The thinker then gets `pastdest` on the next tic, when the "final" branch sets
  `height := dest` (no change) and runs `P_ChangeSector` again.
- If the destination is on the **opposite** side of the requested direction (for example
  "lower" to a higher floor), the final-step test is true at once. The plane **snaps to
  `dest` in one tic**.
- `crush == true` compares against 1. Any other non-zero value is treated as false here
  but as true inside `P_ChangeSector`.
- **P_ChangeSector(sector, crunch)** (chapter 05) sets `nofit := false` and
  `crushchange := crunch`. It runs `PIT_ChangeSector` over every thing in the blockmap
  cells of `sector->blockbox`, iterating x (left→right) on the outside and y (bottom→top)
  inside, and returns `nofit`. For each thing, `PIT_ChangeSector` does the following:
  - If `P_ThingHeightClip` succeeds, the thing fits and nothing else happens.
  - Otherwise, a corpse (`health <= 0`) is set to `S_GIBS`, loses `MF_SOLID`, and gets
    `height = radius = 0`.
  - Otherwise, an `MF_DROPPED` thing is removed.
  - Otherwise, a non-shootable thing is ignored.
  - Otherwise, `nofit := true`. Then, if `crushchange && !(leveltime & 3)`, the thing takes
    `P_DamageMobj(thing, NULL, NULL, 10)` **[RNG inside]**. After that,
    `P_SpawnMobj(x, y, z + height/2, MT_BLOOD)` runs **[RNG: lastlook]**, followed by
    `momx := (P_Random() - P_Random()) << 12` **[RNG ×2]** and
    `momy := (P_Random() - P_Random()) << 12` **[RNG ×2]**. The operand evaluation order is
    as specified in chapter 05.
- Each blocked step calls `P_ChangeSector` **twice**, once at the new height and once after
  restoring. With `crush` true, each call can damage things (see Quirks).

---

## 4. Sector specials

### 4.1 Table

| Type | Spawn (`P_SpawnSpecials`) | Special after spawn | Effect in `P_PlayerInSpecialSector` |
|---|---|---|---|
| 0 | — | 0 | (not called) |
| 1 | `P_SpawnLightFlash` **[RNG]** | 0 | — |
| 2 | `P_SpawnStrobeFlash(FASTDARK=15, 0)` **[RNG]** | 0 | — |
| 3 | `P_SpawnStrobeFlash(SLOWDARK=35, 0)` **[RNG]** | 0 | — |
| 4 | `P_SpawnStrobeFlash(FASTDARK, 0)` **[RNG]**, then `special := 4` | 4 | 20 damage (see below) |
| 5 | — | 5 | 10 damage if no radsuit and `!(leveltime&0x1f)` |
| 6 | — | 6 | **I_Error "unknown special 6"** |
| 7 | — | 7 | 5 damage if no radsuit and `!(leveltime&0x1f)` |
| 8 | `P_SpawnGlowingLight` | 0 | — |
| 9 | `totalsecret++` | 9 | `secretcount++`, `special := 0` |
| 10 | `P_SpawnDoorCloseIn30` | 0 | — |
| 11 | — | 11 | exit damage, see below |
| 12 | `P_SpawnStrobeFlash(SLOWDARK, 1)` (in sync, no RNG) | 0 | — |
| 13 | `P_SpawnStrobeFlash(FASTDARK, 1)` | 0 | — |
| 14 | `P_SpawnDoorRaiseIn5Mins` | 0 | — |
| 15 | — | 15 | **I_Error** |
| 16 | — | 16 | 20 damage (same code as 4) |
| 17 | `P_SpawnFireFlicker` (no RNG at spawn) | 0 | — |
| ≥18 | — | unchanged | **I_Error** |

Any special still non-zero when a player stands on the floor, and not in {4,5,7,9,11,16},
causes `I_Error("P_PlayerInSpecialSector: unknown special %i")`. That includes values copied
in at run time by "change" actions (§8.2, §10).

### 4.2 P_PlayerInSpecialSector(player)
```
sector := player->mo->subsector->sector
if player->mo->z != sector->floorheight: return          // exact equality
switch sector->special:
  5:  if !powers[pw_ironfeet]: if !(leveltime & 0x1f): P_DamageMobj(mo, NULL, NULL, 10)
  7:  if !powers[pw_ironfeet]: if !(leveltime & 0x1f): P_DamageMobj(mo, NULL, NULL, 5)
  16, 4:
      if !powers[pw_ironfeet] || P_Random() < 5:           // [RNG] only when ironfeet != 0
          if !(leveltime & 0x1f): P_DamageMobj(mo, NULL, NULL, 20)
  9:  player->secretcount++; sector->special := 0
  11: player->cheats &= ~CF_GODMODE
      if !(leveltime & 0x1f): P_DamageMobj(mo, NULL, NULL, 20)
      if player->health <= 10: G_ExitLevel()
  default: I_Error
```
- For types 4 and 16, `P_Random` is called **every tic** that a player wearing a radiation
  suit stands on the floor. It is not limited to damage tics, because the `leveltime`
  test comes after it. Without a suit, no RNG is used.
- `leveltime` here is the value before this tic's increment.
- Type 11 ignores the radiation suit. It removes god mode every tic and exits when
  `player->health <= 10`. The exit test runs after that tic's damage, and also on tics with
  no damage.

---

## 5. P_SpawnSpecials (level start)

This runs at the end of `P_SetupLevel`. Things are already spawned (`P_LoadThings`) by then,
and so are the deathmatch player spawns. Order:

1. `episode` is computed from `W_CheckNumForName("texture2")` but **never used**.
2. Level timer: `levelTimer := false`. If `-avg` is present **and** `deathmatch`, then
   `levelTimer := true` and `levelTimeCount := 20*60*35` (= 42000). Next, if `-timer N` is
   present **and** `deathmatch`, then `levelTimer := true` and `levelTimeCount := N*60*35`,
   where `N = atoi`. `-timer` overrides `-avg`.
3. Sectors in index order 0..numsectors-1, skipping `special == 0`, are handled as in the
   table in §4.1. Thinkers are created in this order, so the start-of-level **[RNG]**
   sequence is one `P_Random` for each sector of type 1, 2, 3 or 4, in sector index order.
   Types 12, 13, 8, 10, 14 and 17 use none.
4. Lines in index order: every line with `special == 48` is appended to
   `linespeciallist[numlinespecials++]`. `MAXLINEANIMS = 64`. The reference stops with a
   fatal error when there are more than 64 scrollers (66 for v1.2); it does not overflow.
5. Set `activeceilings[0..29] := NULL` and `activeplats[0..29] := NULL`, and zero
   `buttonlist[0..15]`.

---

## 6. Line special table

Abbreviations. Trig: W = walk (cross), S = switch (use), M = manual use (no tag; acts on the
line's back sector), G = gun, — = passive. Rep: 1 = once, R = repeatable. Mon: whether
non-player things can trigger it. Speeds are per tic (1 = FRACUNIT). "−8" means 8 map units.

**"Once" semantics differ by trigger:**
- **W1:** `line->special := 0` is set after the action is called, whether or not it
  succeeded.
- **S1:** the special is cleared only through `P_ChangeSwitchTexture(line, 0)`, which is
  called only when the `EV_` function returned non-zero. A failed S1 switch stays usable.
  Exceptions: 11, 51 (always cleared) and the 138/139 SR lights (texture always swapped).
- **G1:** the special is cleared unconditionally.

Numeric `type` values (hashed as integers, ch14 T), in the original's declaration
order (verified against the reference). vldoor_e: normal=0,
close30ThenOpen=1, close=2, open=3, raiseIn5Mins=4, blazeRaise=5, blazeOpen=6, blazeClose=7.
floor_e: lowerFloor=0, lowerFloorToLowest=1, turboLower=2, raiseFloor=3, raiseFloorToNearest=4,
raiseToTexture=5, lowerAndChange=6, raiseFloor24=7, raiseFloor24AndChange=8,
raiseFloorCrush=9, raiseFloorTurbo=10, donutRaise=11, raiseFloor512=12. ceiling_e:
lowerToFloor=0, raiseToHighest=1, lowerAndCrush=2, crushAndRaise=3, fastCrushAndRaise=4,
silentCrushAndRaise=5. (`close30` below is `close30ThenOpen`.)

Door types (vldoor_e): normal = open, wait 150, close; open = stay open; close = close and
stay closed; close30 = close, wait 1050, reopen. "blaze" types are the same at speed 8.

Floor/ceiling/plat targets: see §8, §9, §10.

### 6.1 Walk-over (P_CrossSpecialLine)

| # | Trig | Mon | Action | Speed | Target / notes |
|---|---|---|---|---|---|
| 2 | W1 | | EV_DoDoor open | 2 | up to LCS−4 |
| 3 | W1 | | EV_DoDoor close | 2 | down to floor |
| 4 | W1 | **yes** | EV_DoDoor normal | 2 | LCS−4, wait 150, close |
| 5 | W1 | | EV_DoFloor raiseFloor | 1 | min(LCS, own ceiling) |
| 6 | W1 | | EV_DoCeiling fastCrushAndRaise | 2 | floor+8 ↔ current ceiling; crush |
| 8 | W1 | | EV_BuildStairs build8 | 1/4 | +8 per step |
| 10 | W1 | **yes** | EV_DoPlat downWaitUpStay | 4 | min(LFS, floor), wait 105, back up |
| 12 | W1 | | EV_LightTurnOn(0) | — | brightest neighbour (sticky, §11.6) |
| 13 | W1 | | EV_LightTurnOn(255) | — | 255 |
| 16 | W1 | | EV_DoDoor close30ThenOpen | 2 | close, 1050 tics, reopen |
| 17 | W1 | | EV_StartLightStrobing | — | strobe SLOWDARK unsynced [RNG]; sets special 0 |
| 19 | W1 | | EV_DoFloor lowerFloor | 1 | HFS |
| 22 | W1 | | EV_DoPlat raiseToNearestAndChange | 1/2 | NHF; floorpic := front sector's; special := 0 |
| 25 | W1 | | EV_DoCeiling crushAndRaise | 1 (1/8 while crushing) | floor+8 ↔ ceiling; crush |
| 30 | W1 | | EV_DoFloor raiseToTexture | 1 | floor + shortest lower texture |
| 35 | W1 | | EV_LightTurnOn(35) | — | 35 |
| 36 | W1 | | EV_DoFloor turboLower | 4 | HFS+8 (unless HFS == floor) |
| 37 | W1 | | EV_DoFloor lowerAndChange | 1 | LFS; on arrival floorpic/special from neighbour |
| 38 | W1 | | EV_DoFloor lowerFloorToLowest | 1 | LFS |
| 39 | W1 | **yes** | EV_Teleport | — | front side only; special cleared even if it fails |
| 40 | W1 | | EV_DoCeiling raiseToHighest **then** EV_DoFloor lowerFloorToLowest | 1 | HCS; the floor part fails on sectors that just got a ceiling thinker |
| 44 | W1 | | EV_DoCeiling lowerAndCrush | 1 (1/8 after blocked) | floor+8; **crush = false** (no damage) |
| 52 | W (never cleared) | | G_ExitLevel | | |
| 53 | W1 | | EV_DoPlat perpetualRaise | 1 | min(LFS, floor) ↔ max(HFS, floor), wait 105 [RNG] |
| 54 | W1 | | EV_StopPlat | | |
| 56 | W1 | | EV_DoFloor raiseFloorCrush | 1 | min(LCS, ceiling) − 8; crush |
| 57 | W1 | | EV_CeilingCrushStop | | |
| 58 | W1 | | EV_DoFloor raiseFloor24 | 1 | floor+24 |
| 59 | W1 | | EV_DoFloor raiseFloor24AndChange | 1 | floor+24; floorpic and special from line front sector **at once** |
| 100 | W1 | | EV_BuildStairs turbo16 | 4 | +16 per step |
| 104 | W1 | | EV_TurnTagLightsOff | | min of self + neighbours |
| 108 | W1 | | EV_DoDoor blazeRaise | 8 | LCS−4, wait 150 |
| 109 | W1 | | EV_DoDoor blazeOpen | 8 | LCS−4 |
| 110 | W1 | | EV_DoDoor blazeClose | 8 | floor |
| 119 | W1 | | EV_DoFloor raiseFloorToNearest | 1 | NHF |
| 121 | W1 | | EV_DoPlat blazeDWUS | 8 | like 10 |
| 124 | W (never cleared) | | G_SecretExitLevel | | |
| 125 | W1 | **monsters only** | EV_Teleport | | a player crossing does nothing and the special stays |
| 130 | W1 | | EV_DoFloor raiseFloorTurbo | 4 | NHF |
| 141 | W1 | | EV_DoCeiling silentCrushAndRaise | 1 (1/8) | like 25, no move sound, pstop at ends |
| 72 | WR | | EV_DoCeiling lowerAndCrush | 1 | as 44 |
| 73 | WR | | EV_DoCeiling crushAndRaise | 1 | as 25 |
| 74 | WR | | EV_CeilingCrushStop | | |
| 75 | WR | | EV_DoDoor close | 2 | |
| 76 | WR | | EV_DoDoor close30ThenOpen | 2 | |
| 77 | WR | | EV_DoCeiling fastCrushAndRaise | 2 | |
| 79 | WR | | EV_LightTurnOn(35) | | |
| 80 | WR | | EV_LightTurnOn(0) | | |
| 81 | WR | | EV_LightTurnOn(255) | | |
| 82 | WR | | EV_DoFloor lowerFloorToLowest | 1 | |
| 83 | WR | | EV_DoFloor lowerFloor | 1 | |
| 84 | WR | | EV_DoFloor lowerAndChange | 1 | |
| 86 | WR | | EV_DoDoor open | 2 | |
| 87 | WR | | EV_DoPlat perpetualRaise | 1 | [RNG] |
| 88 | WR | **yes** | EV_DoPlat downWaitUpStay | 4 | |
| 89 | WR | | EV_StopPlat | | |
| 90 | WR | | EV_DoDoor normal | 2 | |
| 91 | WR | | EV_DoFloor raiseFloor | 1 | |
| 92 | WR | | EV_DoFloor raiseFloor24 | 1 | |
| 93 | WR | | EV_DoFloor raiseFloor24AndChange | 1 | |
| 94 | WR | | EV_DoFloor raiseFloorCrush | 1 | |
| 95 | WR | | EV_DoPlat raiseToNearestAndChange | 1/2 | |
| 96 | WR | | EV_DoFloor raiseToTexture | 1 | |
| 97 | WR | **yes** | EV_Teleport | | |
| 98 | WR | | EV_DoFloor turboLower | 4 | |
| 105 | WR | | EV_DoDoor blazeRaise | 8 | |
| 106 | WR | | EV_DoDoor blazeOpen | 8 | |
| 107 | WR | | EV_DoDoor blazeClose | 8 | |
| 120 | WR | | EV_DoPlat blazeDWUS | 8 | |
| 126 | WR | **monsters only** | EV_Teleport | | |
| 128 | WR | | EV_DoFloor raiseFloorToNearest | 1 | |
| 129 | WR | | EV_DoFloor raiseFloorTurbo | 4 | |

All walk specials are tagged: they act on every sector `s` with `s.tag == line.tag`. The one
exception is the light functions, which also go by tag but scan all sectors directly.

**Non-player filter (P_CrossSpecialLine):**
```
if !thing->player:
    if thing->type in {MT_ROCKET, MT_PLASMA, MT_BFG, MT_TROOPSHOT, MT_HEADSHOT, MT_BRUISERSHOT}: return
    if line->special not in {39, 97, 125, 126, 4, 10, 88}: return
```
Every other non-player thing that moves through `P_TryMove` passes this filter. That
includes other missiles (MT_ARACHPLAZ, MT_FATSHOT, MT_TRACER, MT_SPAWNSHOT ...) and sliding
corpses and other momentum objects, so they can trigger 4, 10 and 88. Missiles are refused
only by EV_Teleport (`MF_MISSILE`). "Monsters only" for 125/126 really means `!thing->player`.

### 6.2 Use (P_UseSpecialLine)

```
if side != 0:
    if line->special != 124: return false   // 124 falls through to the switch and matches nothing -> returns true
if !thing->player:
    if line->flags & ML_SECRET: return false
    if line->special not in {1, 32, 33, 34}: return false
switch special: ...
return true          // for any special that reaches the switch, even if nothing happened
```
Monsters call with side 0 whatever their real side, so they can work a door line from
either side. A monster returns **true** for 32/33/34 even though `EV_VerticalDoor` refuses
it at the key check. `P_Move` then counts the move as "good" (chapter 06).

| # | Trig | Mon | Action | Speed | Notes |
|---|---|---|---|---|---|
| 1 | M R | **yes** | EV_VerticalDoor normal | 2 | re-use reverses (§7.3) |
| 26 | M R | | EV_VerticalDoor normal | 2 | blue key (card or skull), msg PD_BLUEK |
| 27 | M R | | EV_VerticalDoor normal | 2 | yellow, PD_YELLOWK |
| 28 | M R | | EV_VerticalDoor normal | 2 | red, PD_REDK |
| 31 | M 1 | | EV_VerticalDoor open | 2 | special := 0 |
| 32 | M 1 | (filter yes, key no) | EV_VerticalDoor open | 2 | blue; special := 0 |
| 33 | M 1 | (filter yes, key no) | EV_VerticalDoor open | 2 | red |
| 34 | M 1 | (filter yes, key no) | EV_VerticalDoor open | 2 | yellow |
| 117 | M R | | EV_VerticalDoor blazeRaise | 8 | re-use reverses |
| 118 | M 1 | | EV_VerticalDoor blazeOpen | 8 | special := 0 |
| 7 | S1 | | EV_BuildStairs build8 | 1/4 | |
| 9 | S1 | | EV_DoDonut | 1/2 | |
| 11 | S1 (always) | | P_ChangeSwitchTexture(0) then G_ExitLevel | | exit sound bug, §12.2 |
| 14 | S1 | | EV_DoPlat raiseAndChange, 32 | 1/2 | floor+32; floorpic from front sector; special kept |
| 15 | S1 | | EV_DoPlat raiseAndChange, 24 | 1/2 | floor+24 |
| 18 | S1 | | EV_DoFloor raiseFloorToNearest | 1 | NHF |
| 20 | S1 | | EV_DoPlat raiseToNearestAndChange | 1/2 | NHF; special := 0 |
| 21 | S1 | | EV_DoPlat downWaitUpStay | 4 | |
| 23 | S1 | | EV_DoFloor lowerFloorToLowest | 1 | |
| 29 | S1 | | EV_DoDoor normal | 2 | |
| 41 | S1 | | EV_DoCeiling lowerToFloor | 1 | bottom = floor; no crush |
| 49 | S1 | | EV_DoCeiling crushAndRaise | 1 | |
| 50 | S1 | | EV_DoDoor close | 2 | |
| 51 | S1 (always) | | P_ChangeSwitchTexture(0) then G_SecretExitLevel | | |
| 55 | S1 | | EV_DoFloor raiseFloorCrush | 1 | |
| 71 | S1 | | EV_DoFloor turboLower | 4 | |
| 101 | S1 | | EV_DoFloor raiseFloor | 1 | |
| 102 | S1 | | EV_DoFloor lowerFloor | 1 | |
| 103 | S1 | | EV_DoDoor open | 2 | |
| 111 | S1 | | EV_DoDoor blazeRaise | 8 | |
| 112 | S1 | | EV_DoDoor blazeOpen | 8 | |
| 113 | S1 | | EV_DoDoor blazeClose | 8 | |
| 122 | S1 | | EV_DoPlat blazeDWUS | 8 | |
| 127 | S1 | | EV_BuildStairs turbo16 | 4 | |
| 131 | S1 | | EV_DoFloor raiseFloorTurbo | 4 | |
| 133 | S1 | | EV_DoLockedDoor blazeOpen | 8 | blue, msg PD_BLUEO |
| 135 | S1 | | EV_DoLockedDoor blazeOpen | 8 | red, PD_REDO |
| 137 | S1 | | EV_DoLockedDoor blazeOpen | 8 | yellow, PD_YELLOWO |
| 140 | S1 | | EV_DoFloor raiseFloor512 | 1 | floor+512 |
| 42 | SR | | EV_DoDoor close | 2 | |
| 43 | SR | | EV_DoCeiling lowerToFloor | 1 | |
| 45 | SR | | EV_DoFloor lowerFloor | 1 | |
| 60 | SR | | EV_DoFloor lowerFloorToLowest | 1 | |
| 61 | SR | | EV_DoDoor open | 2 | |
| 62 | SR | | EV_DoPlat downWaitUpStay (amount 1, unused) | 4 | |
| 63 | SR | | EV_DoDoor normal | 2 | |
| 64 | SR | | EV_DoFloor raiseFloor | 1 | |
| 65 | SR | | EV_DoFloor raiseFloorCrush | 1 | |
| 66 | SR | | EV_DoPlat raiseAndChange, 24 | 1/2 | |
| 67 | SR | | EV_DoPlat raiseAndChange, 32 | 1/2 | |
| 68 | SR | | EV_DoPlat raiseToNearestAndChange | 1/2 | |
| 69 | SR | | EV_DoFloor raiseFloorToNearest | 1 | |
| 70 | SR | | EV_DoFloor turboLower | 4 | |
| 114 | SR | | EV_DoDoor blazeRaise | 8 | |
| 115 | SR | | EV_DoDoor blazeOpen | 8 | |
| 116 | SR | | EV_DoDoor blazeClose | 8 | |
| 123 | SR | | EV_DoPlat blazeDWUS | 8 | |
| 132 | SR | | EV_DoFloor raiseFloorTurbo | 4 | |
| 99 | SR | | EV_DoLockedDoor blazeOpen | 8 | blue |
| 134 | SR | | EV_DoLockedDoor blazeOpen | 8 | red |
| 136 | SR | | EV_DoLockedDoor blazeOpen | 8 | yellow |
| 138 | SR (always) | | EV_LightTurnOn(255) | | texture always swapped |
| 139 | SR (always) | | EV_LightTurnOn(35) | | texture always swapped |

S/SR: `if (EV_...(line, ...)) P_ChangeSwitchTexture(line, useAgain)` where `useAgain` is 0
for S1 and 1 for SR.

### 6.3 Gun (P_ShootSpecialLine)

```
if !thing->player and line->special != 46: return
24: EV_DoFloor(line, raiseFloor);              P_ChangeSwitchTexture(line, 0)   // G1
46: EV_DoDoor(line, open);                     P_ChangeSwitchTexture(line, 1)   // GR, monsters too
47: EV_DoPlat(line, raiseToNearestAndChange,0); P_ChangeSwitchTexture(line, 0)  // G1
```
The texture is swapped whether or not the action succeeded. For 24 and 47 the special is
always cleared.

### 6.4 Passive

| # | Effect |
|---|---|
| 48 | Scroll: each tic, `sides[line->sidenum[0]].textureoffset += FRACUNIT` (front side only, scrolls left). |

No other special numbers are handled anywhere. A line with any other non-zero special does
nothing when crossed, used (the player still gets `true` and the use trace stops) or shot.

---

## 7. Doors (p_doors.c)

Constants: `VDOORSPEED = 2*FRACUNIT`, `VDOORWAIT = 150`. Blazing speed is `VDOORSPEED*4`
(8 units/tic).

vldoor_t fields: `type, sector, topheight, speed, direction` (1 up, 0 waiting at top,
−1 down, 2 initial wait), `topwait, topcountdown`.

### 7.1 T_VerticalDoor(door)
```
switch door->direction:
 case 0:                                   // waiting
   if --topcountdown == 0:
     blazeRaise:      direction := -1; sound sfx_bdcls
     normal:          direction := -1; sound sfx_dorcls
     close30ThenOpen: direction := 1;  sound sfx_doropn
     other:           nothing (and topcountdown keeps decreasing on later tics)
 case 2:                                   // initial wait
   if --topcountdown == 0:
     raiseIn5Mins: direction := 1; type := normal; sound sfx_doropn
 case -1:
   res := T_MovePlane(sector, speed, sector->floorheight, false, 1, -1)
   if res == pastdest:
     blazeRaise, blazeClose: sector->specialdata := NULL; P_RemoveThinker; sound sfx_bdcls
     normal, close:          sector->specialdata := NULL; P_RemoveThinker
     close30ThenOpen:        direction := 0; topcountdown := 35*30
     other:                  nothing (the thinker stays; it hits pastdest again every tic)
   elif res == crushed:
     blazeClose, close: nothing (keeps pushing; doors never crush)
     other:             direction := 1; sound sfx_doropn      // also for blaze types
 case 1:
   res := T_MovePlane(sector, speed, topheight, false, 1, 1)
   if res == pastdest:
     blazeRaise, normal:               direction := 0; topcountdown := topwait
     close30ThenOpen, blazeOpen, open: sector->specialdata := NULL; P_RemoveThinker
     other:                            nothing
```
The closing destination is the sector's **current** floor height, re-read every tic.

### 7.2 EV_DoDoor(line, type) — tagged
For each tagged sector in index order, skipping sectors whose `specialdata` is set:
`rtn := 1`, create the thinker, `sec->specialdata := door`, `type := type`,
`topwait := 150`, `speed := 2`. Then by type:

| type | topheight | direction | speed | start sound |
|---|---|---|---|---|
| blazeClose | LCS − 4 | −1 | 8 | sfx_bdcls (always) |
| close | LCS − 4 | −1 | 2 | sfx_dorcls (always) |
| close30ThenOpen | sec->ceilingheight | −1 | 2 | sfx_dorcls |
| blazeRaise, blazeOpen | LCS − 4 | 1 | 8 | sfx_bdopn only if `topheight != ceilingheight` |
| normal, open | LCS − 4 | 1 | 2 | sfx_doropn only if `topheight != ceilingheight` |

`topcountdown` is not initialized here; it is always set before it is read. Returns `rtn`.

### 7.3 EV_VerticalDoor(line, thing) — manual (no tag)
```
player := thing->player
key check by line->special:
  26, 32: blue   (cards[it_bluecard] || cards[it_blueskull])     else msg PD_BLUEK
  27, 34: yellow (it_yellowcard || it_yellowskull)                 else PD_YELLOWK
  28, 33: red    (it_redcard || it_redskull)                       else PD_REDK
  For these: if !player: return. If the key is missing: player->message := msg;
  S_StartSound(NULL, sfx_oof); return
sec := sides[line->sidenum[1]].sector          // the BACK side's sector
if sec->specialdata:
   door := sec->specialdata                    // assumed to be a vldoor_t (see Quirks)
   if line->special in {1, 26, 27, 28, 117}:
       if door->direction == -1: door->direction := 1        // reopen, no sound
       else:
           if !thing->player: return                         // monsters never close doors
           door->direction := -1                             // close now (also from 0, 1 or 2)
       return
   // other specials (31-34, 118) fall through and create a SECOND thinker
sound: 117, 118 -> sfx_bdopn; everything else -> sfx_doropn   (always played, at sec->soundorg)
create a door: sec->specialdata := door; direction := 1; speed := 2; topwait := 150
  1, 26, 27, 28: type := normal
  31, 32, 33, 34: type := open;  line->special := 0
  117:            type := blazeRaise; speed := 8
  118:            type := blazeOpen;  speed := 8; line->special := 0
topheight := LCS(sec) − 4*FRACUNIT
```
The function has no return value.

### 7.4 EV_DoLockedDoor(line, type, thing)
```
p := thing->player; if !p: return 0
99, 133:  blue   (it_bluecard || it_blueskull)     else p->message := PD_BLUEO;   sfx_oof (NULL origin); return 0
134, 135: red    (it_redcard || it_redskull)       else PD_REDO
136, 137: yellow (it_yellowcard || it_yellowskull) else PD_YELLOWO
return EV_DoDoor(line, type)
```

### 7.5 P_SpawnDoorCloseIn30(sec) — sector type 10
This creates a door with no check of `specialdata` and sets `sec->specialdata := door`,
`sec->special := 0`, `direction := 0`, `type := normal`, `speed := 2`,
`topcountdown := 30*35` (= 1050). **topheight and topwait are not initialized.** After 1050
tics the door closes (sfx_dorcls) and is removed when it reaches the floor. If it is blocked
while closing, it reopens toward the uninitialized `topheight`.

### 7.6 P_SpawnDoorRaiseIn5Mins(sec, secnum) — sector type 14
Sets `specialdata`, `special := 0`, `direction := 2`, `type := raiseIn5Mins`, `speed := 2`,
`topheight := LCS − 4`, `topwait := 150` and `topcountdown := 5*60*35` (= 10500). When the
countdown ends, the door becomes `normal` and opens with sfx_doropn.

---

## 8. Floors (p_floor.c)

`FLOORSPEED = FRACUNIT`. floormove_t fields: `type, crush, sector, direction, newspecial,
texture (int16), floordestheight, speed`.

### 8.1 T_MoveFloor(floor)
```
res := T_MovePlane(sector, speed, floordestheight, crush, 0, direction)
if !(leveltime & 7): sound sfx_stnmov
if res == pastdest:
    sector->specialdata := NULL
    if direction == 1  and type == donutRaise:     sector->special := newspecial; sector->floorpic := texture
    if direction == -1 and type == lowerAndChange: sector->special := newspecial; sector->floorpic := texture
    P_RemoveThinker; sound sfx_pstop
```
A `crushed` result is ignored: the floor waits and tries again next tic. Non-crushing floors
stay where they are; crushing floors moving up have already moved.

### 8.2 EV_DoFloor(line, floortype) — tagged
For each tagged sector without `specialdata`: `rtn := 1`, create the thinker,
`specialdata := floor`, `type := floortype`, `crush := false`, `sector := sec`. Then:

| type | dir | speed | floordestheight |
|---|---|---|---|
| lowerFloor | −1 | 1 | HFS (may be **above** the floor → instant snap up) |
| lowerFloorToLowest | −1 | 1 | LFS |
| turboLower | −1 | 4 | HFS, then `+8` if `HFS != sec->floorheight` (v1.2: always `+8`; ch16 §16.5.13) |
| raiseFloor | +1 | 1 | LCS; if > `sec->ceilingheight` then use `sec->ceilingheight` |
| raiseFloorCrush | +1 | 1 | same as raiseFloor, then `−8`; `crush := true` |
| raiseFloorTurbo | +1 | 4 | NHF(sec, floorheight) |
| raiseFloorToNearest | +1 | 1 | NHF(sec, floorheight) |
| raiseFloor24 | +1 | 1 | floor + 24 |
| raiseFloor512 | +1 | 1 | floor + 512 |
| raiseFloor24AndChange | +1 | 1 | floor + 24; **at once** `sec->floorpic := line->frontsector->floorpic`, `sec->special := line->frontsector->special` |
| raiseToTexture | +1 | 1 | floor + minsize (below) |
| lowerAndChange | −1 | 1 | LFS; texture/newspecial (below) |

The `−8` for crush is written as `dest -= (8*FRACUNIT) * (floortype == raiseFloorCrush)`.

**raiseToTexture:**
```
minsize := MAXINT
for i in 0 .. sec->linecount-1:
    if twoSided(secnum, i):
        for s in (getSide(secnum,i,0), getSide(secnum,i,1)):
            if s->bottomtexture >= 0 and textureheight[s->bottomtexture] < minsize:
                minsize := textureheight[s->bottomtexture]
dest := sec->floorheight + minsize      // 32-bit wrap if minsize stayed MAXINT
```
Texture 0 is included (see §2). If no two-sided line exists, the destination wraps negative
and the floor snaps down to it at once.

**lowerAndChange:**
```
dest := LFS(sec); floor->texture := sec->floorpic       // newspecial NOT initialized
i := 0
while i < sec->linecount:                // NB: 'sec' is reassigned inside the loop
    if twoSided(secnum, i):
        if getSide(secnum,i,0)->sector == sectors[secnum]:
            sec := getSector(secnum, i, 1)
        else:
            sec := getSector(secnum, i, 0)
        if sec->floorheight == dest:       // v1.2 (< 1.5): test is absent, first two-sided line wins (ch16 §16.5.13)
            floor->texture := sec->floorpic; floor->newspecial := sec->special; break
    i++
```
Reading past the list (not exercised by the demos): all sectors' `lines` lists are
consecutive slices of one buffer of `totallines` line pointers built by P_GroupLines in
sector order (ch03), so `sectors[secnum].lines[i]` with `i >= sectors[secnum].linecount`
is entry `first(secnum) + i` of that buffer, i.e. a line of a following sector. Emulate
that; if `first(secnum) + i >= totallines` (past the whole buffer, undefined in the
original) stop the loop.

`getSide`/`getSector` index the **original** sector (`secnum`). The loop bound, however, is
read from the **reassigned** `sec`, which is the neighbour last examined. This changes how
many lines are scanned, and can read past the original sector's line list. The new
floorpic and special are applied only on arrival (T_MoveFloor). If no neighbour has its
floor at `dest`, `newspecial` is uninitialized in the original; it is 0 (see §17).

### 8.3 EV_BuildStairs(line, type) — tagged
```
secnum := -1; rtn := 0
build8:  speed := FLOORSPEED/4 (0x4000);  stairsize := 8*FRACUNIT
turbo16: speed := FLOORSPEED*4;           stairsize := 16*FRACUNIT
while (secnum := P_FindSectorFromLineTag(line, secnum)) >= 0:
    sec := &sectors[secnum]
    if sec->specialdata: continue
    rtn := 1
    create floor: specialdata := floor; direction := 1; sector := sec; speed := speed
    height := sec->floorheight + stairsize; floordestheight := height
    texture := sec->floorpic
    do:
        ok := 0
        for i in 0 .. sec->linecount-1:
            L := sec->lines[i]
            if !(L->flags & ML_TWOSIDED): continue
            if L->frontsector != sectors[secnum]: continue    // must be this step's front
            tsec := L->backsector
            if tsec->floorpic != texture: continue
            height += stairsize                               // BEFORE the busy check
            if tsec->specialdata: continue                    // keeps scanning with the bumped height
            sec := tsec; secnum := tsec index
            create floor: specialdata, direction 1, sector, speed, floordestheight := height
            ok := 1; break
    while ok
return rtn
```
- Stair floors set `type := lowerFloor (0)` and `crush := 10` on every step (first and
  later); `texture` and `newspecial` stay 0 (ch16 §16.6.1). Because `10 != 1`, a blocked
  step backs off (it does not keep the new height), but each `P_ChangeSector` can still
  damage things.
- **Stair bug 1:** the outer tag search resumes from the **last step's** sector index
  (`secnum` was overwritten), not from the tagged sector. Tagged sectors whose index is not
  above the last step are skipped.
- **Stair bug 2:** `height` is increased for a matching neighbour that is already moving.
  The next valid step is then one `stairsize` higher than it should be.
- The walk follows only lines whose **front** sector is the current step and whose back
  sector has the same floor flat as the first step.

### 8.4 EV_DoDonut(line) — tagged (switch 9)
```
secnum := -1; rtn := 0
while (secnum := P_FindSectorFromLineTag(line, secnum)) >= 0:
    s1 := &sectors[secnum]
    if s1->specialdata: continue
    rtn := 1
    s2 := getNextSector(s1->lines[0], s1)              // ring sector; NULL -> crash in original
    for i in 0 .. s2->linecount-1:
        // original test: ((!s2->lines[i]->flags & ML_TWOSIDED) || backsector == s1)
        // '!' binds first, so the left part is always 0: only "backsector == s1" skips
        if s2->lines[i]->backsector == s1: continue
        s3 := s2->lines[i]->backsector                 // may be s2 itself, or NULL on a one-sided line
        floor A on s2 (s2->specialdata := A, NOT checked beforehand):
            type donutRaise, crush false, direction 1, speed FLOORSPEED/2,
            texture := s3->floorpic, newspecial := 0, floordestheight := s3->floorheight
        floor B on s1 (s1->specialdata := B):
            type lowerFloor, crush false, direction -1, speed FLOORSPEED/2,
            floordestheight := s3->floorheight         // texture/newspecial unset (unused)
        break
return rtn
```
Thinker creation order is the ring (A) first, then the hole (B). When A arrives it sets
`s2->special := 0` and `s2->floorpic := s3's`. `s3` is the **backsector** of the first line
of `s2` whose backsector is not `s1`. A one-sided line there gives `s3 = NULL`, which
crashes or reads garbage in the original (see Open issues).

---

## 9. Ceilings (p_ceilng.c)

`CEILSPEED = FRACUNIT`, `CEILWAIT = 150` (unused), `MAXCEILINGS = 30`. ceiling_t fields:
`type, sector, bottomheight, topheight, speed, crush, direction` (1, 0 = stasis, −1),
`tag, olddirection`.

### 9.1 T_MoveCeiling(c)
```
case 0: nothing
case 1:
  res := T_MovePlane(sector, speed, topheight, false, 1, 1)
  if !(leveltime&7) and type != silentCrushAndRaise: sound sfx_stnmov
  if res == pastdest:
     raiseToHighest: P_RemoveActiveCeiling(c)
     silentCrushAndRaise: sound sfx_pstop; then (fall through) direction := -1
     fastCrushAndRaise, crushAndRaise: direction := -1
case -1:
  res := T_MovePlane(sector, speed, bottomheight, crush, 1, -1)
  if !(leveltime&7) and type != silentCrushAndRaise: sound sfx_stnmov
  if res == pastdest:
     silentCrushAndRaise: sound sfx_pstop; fall through
     crushAndRaise: speed := CEILSPEED; fall through
     fastCrushAndRaise: direction := 1
     lowerAndCrush, lowerToFloor: P_RemoveActiveCeiling(c)
  elif res == crushed:
     silentCrushAndRaise, crushAndRaise, lowerAndCrush: speed := CEILSPEED/8 (0x2000)
```
The speed is restored to CEILSPEED only on reaching the **bottom**, so a slowed crusher
also rises slowly. fastCrushAndRaise never slows down.

### 9.2 EV_DoCeiling(line, type) — tagged
First, for fastCrushAndRaise, silentCrushAndRaise and crushAndRaise:
`P_ActivateInStasisCeiling(line)`. Then for each tagged sector without `specialdata`:
`rtn := 1`, create the thinker, `specialdata`, `sector`, `crush := false`, then:

| type | crush | topheight | bottomheight | dir | speed |
|---|---|---|---|---|---|
| fastCrushAndRaise | true | ceiling | floor+8 | −1 | 2 |
| silentCrushAndRaise, crushAndRaise | true | ceiling | floor+8 | −1 | 1 |
| lowerAndCrush | **false** | (unset) | floor+8 | −1 | 1 |
| lowerToFloor | false | (unset) | floor | −1 | 1 |
| raiseToHighest | false | HCS | (unset) | +1 | 1 |

Then `tag := sec->tag`, `type := type`, `P_AddActiveCeiling(c)`. Returns `rtn`.

### 9.3 Active list
- `P_AddActiveCeiling(c)` puts `c` in the first NULL slot of `activeceilings[30]`. If the
  list is full it **silently does nothing**. Such a ceiling is never found by stop, restart
  or `P_RemoveActiveCeiling`. Its thinker then never ends and its sector stays locked.
- `P_RemoveActiveCeiling(c)` finds the slot, sets `sector->specialdata := NULL`, calls
  `P_RemoveThinker` and clears the slot. If `c` is not found it does nothing.
- `P_ActivateInStasisCeiling(line)`: for each slot with `tag == line->tag` and
  `direction == 0`, set `direction := olddirection` and `function := T_MoveCeiling`.
- `EV_CeilingCrushStop(line)`: for each slot with `tag == line->tag` and `direction != 0`,
  set `olddirection := direction`, `function := NULL` and `direction := 0`, then
  `rtn := 1`. It works on any ceiling type in the list, including lowerToFloor.

---

## 10. Platforms (p_plats.c)

`PLATSPEED = FRACUNIT`, `PLATWAIT = 3` (seconds), `MAXPLATS = 30`. plat_t fields:
`sector, speed, low, high, wait, count, status` (up=0, down=1, waiting=2, in_stasis=3),
`oldstatus, crush, tag, type` (perpetualRaise=0, downWaitUpStay=1, raiseAndChange=2,
raiseToNearestAndChange=3, blazeDWUS=4).

### 10.1 T_PlatRaise(plat)
```
case up:
  res := T_MovePlane(sector, speed, high, crush, 0, 1)
  if type in {raiseAndChange, raiseToNearestAndChange} and !(leveltime&7): sound sfx_stnmov
  if res == crushed and !crush:
      count := wait; status := down; sound sfx_pstart
  elif res == pastdest:
      count := wait; status := waiting; sound sfx_pstop
      if type in {blazeDWUS, downWaitUpStay, raiseAndChange}: P_RemoveActivePlat(plat)
      if type == raiseToNearestAndChange and gameversion > exe_doom_1_2: P_RemoveActivePlat(plat)
          // v1.2: the plat is never removed (ch16 §16.5.14)
case down:
  res := T_MovePlane(sector, speed, low, false, 0, -1)
  if res == pastdest: count := wait; status := waiting; sound sfx_pstop
case waiting:
  if --count == 0:
      status := (sector->floorheight == low) ? up : down
      sound sfx_pstart
case in_stasis: nothing
```
A plat moving down does not react to `crushed`; it waits and tries again.

### 10.2 EV_DoPlat(line, type, amount) — tagged
For perpetualRaise only, first call `P_ActivateInStasis(line->tag)`. Then for each tagged
sector without `specialdata`: `rtn := 1`, create the thinker, `type`, `sector`,
`sector->specialdata := plat`, `crush := false`, `tag := line->tag`. Then:

| type | speed | low | high | wait | status | other | sound |
|---|---|---|---|---|---|---|---|
| raiseToNearestAndChange | 1/2 | (unset) | NHF(sec, floor) | 0 | up | `sec->floorpic := sides[line->sidenum[0]].sector->floorpic`; `sec->special := 0` | sfx_stnmov |
| raiseAndChange | 1/2 | (unset) | floor + amount·FRACUNIT | 0 | up | floorpic as above; special kept | sfx_stnmov |
| downWaitUpStay | 4 | min(LFS, floor) | floor | 105 | down | | sfx_pstart |
| blazeDWUS | 8 | min(LFS, floor) | floor | 105 | down | | sfx_pstart |
| perpetualRaise | 1 | min(LFS, floor) | max(HFS, floor) | 105 | `P_Random() & 1` **[RNG]** (0 = up, 1 = down) | | sfx_pstart |

Then `P_AddActivePlat(plat)`. The **[RNG]** call happens once per perpetual plat created, in
sector index order. The floorpic source is the line's **front** side sector. Returns `rtn`.

### 10.3 Active list
- `P_AddActivePlat`: first NULL slot of `activeplats[30]`; if full, `I_Error("no more plats!")`.
- `P_RemoveActivePlat`: clears `sector->specialdata`, calls `P_RemoveThinker` and clears the
  slot; if not found, `I_Error("can't find plat!")`.
- `P_ActivateInStasis(tag)`: for each slot with matching tag and `status == in_stasis`, set
  `status := oldstatus` and `function := T_PlatRaise`.
- `EV_StopPlat(line)`: for each slot with `status != in_stasis` and matching tag, set
  `oldstatus := status`, `status := in_stasis` and `function := NULL`. Any type can be
  stopped, but only perpetualRaise (53/87) restarts stopped plats.

---

## 11. Lights (p_lights.c)

Constants: `GLOWSPEED = 8`, `STROBEBRIGHT = 5`, `FASTDARK = 15`, `SLOWDARK = 35`. Light
thinkers do **not** use `sector->specialdata`. `sector->lightlevel` is int16.

### 11.1 Fire flicker (type 17)
Spawn: `special := 0`, `maxlight := lightlevel`, `minlight := P_FindMinSurroundingLight(sec,
lightlevel) + 16` and `count := 4`. No RNG at spawn.
```
T_FireFlicker: if --count != 0: return
   amount := (P_Random() & 3) * 16                         // [RNG] every 4 tics
   if sector->lightlevel - amount < minlight: lightlevel := minlight
   else:                                      lightlevel := maxlight - amount
   count := 4
```
The comparison uses the **current** light level, not `maxlight`.

### 11.2 Light flash (type 1)
Spawn: `special := 0`, `maxlight := lightlevel`, `minlight := P_FindMinSurroundingLight(sec,
lightlevel)`, `maxtime := 64`, `mintime := 7`, `count := (P_Random() & 64) + 1` **[RNG]**.
```
T_LightFlash: if --count != 0: return
   if lightlevel == maxlight: lightlevel := minlight; count := (P_Random() & mintime) + 1   // [RNG]
   else:                      lightlevel := maxlight; count := (P_Random() & maxtime) + 1   // [RNG]
```
`& 64` gives only 0 or 64, so bright periods last 1 or 65 tics. Dark periods last 1–8 tics.

### 11.3 Strobe (types 2, 3, 4, 12, 13; line 17)
`P_SpawnStrobeFlash(sector, fastOrSlow, inSync)`: `darktime := fastOrSlow`,
`brighttime := 5`, `maxlight := lightlevel`,
`minlight := P_FindMinSurroundingLight(sec, lightlevel)`; if `minlight == maxlight` then
`minlight := 0`. Then `special := 0` and `count := inSync ? 1 : (P_Random() & 7) + 1`
**[RNG if not in sync]**.
```
T_StrobeFlash: if --count != 0: return
   if lightlevel == minlight: lightlevel := maxlight; count := brighttime
   else:                      lightlevel := minlight; count := darktime
```

### 11.4 Glow (type 8)
Spawn: `minlight := P_FindMinSurroundingLight(sec, lightlevel)`, `maxlight := lightlevel`,
`direction := -1`, `special := 0`.
```
T_Glow: dir -1: lightlevel -= 8; if lightlevel <= minlight: lightlevel += 8; direction := 1
        dir  1: lightlevel += 8; if lightlevel >= maxlight: lightlevel -= 8; direction := -1
```

### 11.5 EV_StartLightStrobing(line)
For each tagged sector (P_FindSectorFromLineTag loop) with `specialdata == NULL`:
`P_SpawnStrobeFlash(sec, SLOWDARK, 0)` **[RNG each]**. This sets `special := 0`, which
erases damage or secret specials. The `specialdata` check refers to movers, not lights, so
repeated activation would stack strobe thinkers.

### 11.6 EV_LightTurnOn(line, bright)
```
for each sector j in index order with tag == line->tag:
    if bright == 0:
        for each neighbour: if neighbour->lightlevel > bright: bright := neighbour->lightlevel
    sector->lightlevel := bright
```
**Sticky quirk:** `bright` is not reset per sector. For lines 12 and 80, the first tagged
sector (that has any neighbour brighter than 0) sets the value, and every later tagged
sector gets that same value.

### 11.7 EV_TurnTagLightsOff(line)
For each sector in index order with a matching tag: `min := own lightlevel`, then the
minimum over its neighbours, then `lightlevel := min`. This is done in place, so a later
tagged sector can see the already-lowered level of an earlier tagged neighbour.

---

## 12. Switches (p_switch.c)

### 12.1 P_InitSwitchList (once, at P_Init)
The table is `data/switches.json` (40 pairs, each `{name1, name2, episode}`, ending with an
episode-0 terminator). The episode cutoff is 1 by default, 2 if
`gamemode == registered` and 3 if `gamemode == commercial`. **In linuxdoom,
`retail` (Ultimate DOOM) gets 1** (see Open issues). For each entry, in table order, with
`episode <= cutoff`, append `R_TextureNumForName(name1)` and then
`R_TextureNumForName(name2)` to `switchlist[]` (I_Error if a texture is missing).
`numswitches := count/2`. `MAXSWITCHES = 50`. The partner of entry `i` is entry `i ^ 1`,
so the lookup works in both directions (SW1 ↔ SW2).

### 12.2 P_ChangeSwitchTexture(line, useAgain)
```
if !useAgain: line->special := 0
side := sides[line->sidenum[0]]
sound := sfx_swtchn
if line->special == 11: sound := sfx_swtchx          // never true: 11 is S1, already cleared
for i in 0 .. numswitches*2-1:
    if switchlist[i] == side.toptexture:    play; side.toptexture    := switchlist[i^1]; if useAgain: P_StartButton(line, top,    switchlist[i], 35); return
    elif switchlist[i] == side.midtexture:  play; side.midtexture    := switchlist[i^1]; if useAgain: P_StartButton(line, middle, switchlist[i], 35); return
    elif switchlist[i] == side.bottomtexture: play; side.bottomtexture := switchlist[i^1]; if useAgain: P_StartButton(line, bottom, switchlist[i], 35); return
```
- **Exit switch sound bug:** the special is cleared before the `== 11` test, so the exit
  switch plays `sfx_swtchn`, not `sfx_swtchx`.
- The sound origin is `buttonlist[0].soundorg` (the first button slot's origin), not the
  line's sector. This is NULL when slot 0 is free, which makes the sound
  non-positional (always started, so it always consumes its pitch `M_Random`).
- Only the front sidedef is checked. Priority goes by switch-list index first and then
  top/mid/bottom.
- If no texture matches, nothing happens (the special is still cleared when `!useAgain`).

### 12.3 P_StartButton(line, where, texture, time)
If any slot has `btimer != 0 && line == line`, return; the texture was already swapped. Else
fill the first slot with `btimer == 0`: `line`, `where`, `btexture := texture`,
`btimer := time` (BUTTONTIME = 35) and `soundorg := &line->frontsector->soundorg`. If no slot
is free: `I_Error("P_StartButton: no button slots left!")`. `MAXBUTTONS = 16`.

### 12.4 Button countdown (in P_UpdateSpecials)
For i in 0..15 with `btimer != 0`: `btimer--`. When it reaches 0, set
`sides[line->sidenum[0]].{top|mid|bottom}texture := btexture`, play `sfx_swtchn`, then
zero the whole slot.

**[QUIRK: preserve, affects `M_Random`]** The original calls
`S_StartSound(&buttonlist[i].soundorg, sfx_swtchn)`: it passes the *address of the slot's
pointer field*, not the sector's sound origin. `S_StartSound`/`S_AdjustSoundParams` then
read `x`/`y` from the bytes that follow that field as if they were a mobj. In the
reference (64-bit layout: `button_t` = 32 bytes with `soundorg` at offset 24, mobj `x`/`y`
at offsets 24/28) this gives
```
origin.x := buttonlist[i+1].btimer      // raw fixed_t, i.e. < 1 map unit
origin.y := 0                           // struct padding, always 0
(i == 15: memory after the array; use (0, 0))
```
so the return sound is positioned at the **map origin (0, 0)** (to within 1/65536 unit;
the DOS 32-bit layout gives `(btexture, btimer)` of slot i+1, also within one unit of
(0, 0)). It is therefore played (and consumes its pitch `M_Random`, ch11) only if the
console player is within the normal audible distance of (0, 0); otherwise
`S_AdjustSoundParams` rejects it with no `M_Random`. Nothing is stopped by its
`S_StopSound(origin)` (the pointer is unique). While the channel plays, its position is
re-read through the same pointer each tic (the slot itself has been zeroed).

---

## 13. Animated textures and flats

### 13.1 P_InitPicAnims (once, at P_Init, after P_InitSwitchList)
The table is `data/animdefs.json` (22 entries in order, each
`{istexture, endname, startname, speed=8}`). `MAXANIMS = 32` (no bounds check). For each
entry:
- Texture: if `R_CheckTextureNumForName(startname) == -1`, skip it. Otherwise
  `picnum := R_TextureNumForName(endname)` and `basepic := R_TextureNumForName(startname)`.
- Flat: if `W_CheckNumForName(startname) == -1` (any lump with that name), skip it.
  Otherwise `picnum := R_FlatNumForName(endname)` and
  `basepic := R_FlatNumForName(startname)`.
- Then `numpics := picnum - basepic + 1`; if `< 2`,
  `I_Error("P_InitPicAnims: bad cycle from %s to %s")`. Copy `speed` and append.

The cycle is every texture or flat whose number lies between start and end. Textures are
numbered in TEXTURE1-then-TEXTURE2 order, and flats in lump order between F_START and F_END.

### 13.2 P_UpdateSpecials(), in order
1. **Level timer:** if `levelTimer`: `levelTimeCount--`; if it is now 0, call `G_ExitLevel()`.
2. **Animations:** for each anim and each `i` in `basepic .. basepic+numpics-1`:
   `pic := basepic + ((leveltime / speed + i) % numpics)`, then
   `texturetranslation[i] := pic` (or `flattranslation[i] := pic`). `i` is the absolute
   number, so the phase depends on `basepic`. `leveltime` has not yet been incremented this
   tic. This step is render-only but must match for visual identity.
3. **Scrollers:** for each entry in `linespeciallist` whose special is **still** 48:
   `sides[sidenum[0]].textureoffset += FRACUNIT`.
4. **Buttons:** §12.4.

---

## 14. Teleport (p_telept.c)

`MO_TELEPORTMAN = 14` is the doomednum of `MT_TELEPORTMAN`.

### EV_Teleport(line, side, thing)
```
if thing->flags & MF_MISSILE: return 0
if side == 1: return 0                     // crossed from the back
for i in 0 .. numsectors-1 with sectors[i].tag == line->tag:
    for each thinker in list order whose function == P_MobjThinker:
        m := mobj; if m->type != MT_TELEPORTMAN: continue
        if m->subsector->sector != &sectors[i]: continue
        oldx, oldy, oldz := thing->x, y, z
        if !P_TeleportMove(thing, m->x, m->y): return 0
        if gameversion != exe_final: thing->z := thing->floorz     // ch16 §16.5.15
        if thing->player: player->viewz := thing->z + player->viewheight
        fog := P_SpawnMobj(oldx, oldy, oldz, MT_TFOG)            // [RNG] (lastlook)
        S_StartSound(fog, sfx_telept)
        an := m->angle >> ANGLETOFINESHIFT
        fog := P_SpawnMobj(m->x + 20*finecosine[an], m->y + 20*finesine[an], thing->z, MT_TFOG)  // [RNG]
        S_StartSound(fog, sfx_telept)
        if thing->player: thing->reactiontime := 18
        thing->angle := m->angle
        thing->momx := thing->momy := thing->momz := 0
        return 1
return 0
```
The destination is the first teleport-man thing in the lowest-indexed tagged sector, taken
in thinker-list order. Only the first one found is tried; if it is blocked, the function
returns 0.

### P_TeleportMove(thing, x, y) (p_map.c)
This sets `tmthing`, `tmflags`, `tmx`, `tmy` and `tmbbox` from `thing->radius`, and finds
`newsubsec := R_PointInSubsector(x, y)`. It sets `ceilingline := NULL`,
`tmfloorz := tmdropoffz := newsubsec->sector->floorheight`,
`tmceilingz := ...ceilingheight`, `validcount++` and `numspechit := 0`. It does **not**
check lines. Over blockmap cells from `(bbox − MAXRADIUS)` to `(bbox + MAXRADIUS)`, with x on
the outside and y inside, it runs `PIT_StompThing`; if that returns false, the move fails.
On success it unsets the position, sets `floorz := tmfloorz`, `ceilingz := tmceilingz`,
`x` and `y`, then sets the position again.

`PIT_StompThing(t)`:
- Non-shootable things are skipped (true).
- If `|t.x − tmx| >= blockdist` or `|t.y − tmy| >= blockdist`, where
  `blockdist = t.radius + tmthing.radius`, return true.
- `t == tmthing` returns true.
- If `!tmthing->player && gamemap != 30`, return false: monsters telefrag only on MAP30, and
  the test is by map number in every game mode.
- Otherwise `P_DamageMobj(t, tmthing, tmthing, 10000)` **[RNG inside]**, then return true.

RNG order for one teleport: stomp damage (cell order), then source fog, then destination fog.

---

## 15. Level exits (summary)

| Source | Call |
|---|---|
| line 11 (S1) | P_ChangeSwitchTexture(line,0); G_ExitLevel |
| line 51 (S1) | P_ChangeSwitchTexture(line,0); G_SecretExitLevel |
| line 52 (W, special not cleared) | G_ExitLevel |
| line 124 (W, not cleared) | G_SecretExitLevel |
| sector 11 | G_ExitLevel when player health ≤ 10 |
| `-timer`/`-avg` (deathmatch) | G_ExitLevel when the count reaches 0 |

`G_ExitLevel`: `secretexit := false`, `gameaction := ga_completed`. `G_SecretExitLevel`:
`secretexit := (gamemode != commercial || W_CheckNumForName("map31") >= 0)`, and
`gameaction := ga_completed`. The level actually ends in `G_Ticker` at the start of the next
tic (chapter 01). Everything else in the current tic still runs.

---

## 16. Quirks to preserve

1. **pastdest with a blocked final step** (T_MovePlane): the plane is put back to `lastpos`,
   but the function still returns `pastdest`. So:
   - A door closing on a thing that does not fit stops short and is **removed**, leaving
     the door slightly open.
   - Lifts and floors also "finish" without reaching their destination.
2. **Double P_ChangeSector on a crushing step.** When a crushing ceiling's final step is
   blocked, P_ChangeSector runs twice with `crush` true, so damage and blood **[RNG]** can
   happen twice in one tic. Crushers (crush true) keep moving into things on normal steps.
3. **Snap to wrong-side destinations:** "lower" to a higher HFS and "raise" to a lower
   target both complete in one tic.
4. **lowerAndCrush (44, 72) does not crush.** `crush` stays false. It slows to 1/8 when
   blocked and never damages.
5. **Line 40:** the floor lowering fails in every sector where the ceiling thinker was just
   created.
6. **Stair bugs** (§8.3): the outer loop resumes from the last step's index, and the height
   is bumped for busy steps.
7. **Donut:** the operator-precedence bug in the two-sided test; `s3` is the backsector; the
   ring sector's `specialdata` is not checked; `rtn = 1` even when nothing spawns.
8. **lowerAndChange loop bound** uses the reassigned neighbour's `linecount`.
9. **raiseToTexture** counts texture 0 (`textureheight[0]`), and MAXINT can overflow.
10. **EV_LightTurnOn(0) sticky brightness** across tagged sectors. **EV_TurnTagLightsOff**
    is order-dependent.
11. **Fire flicker** compares against the current light level, not `maxlight`.
12. **Monster door rules:** monsters can reopen a closing door (1/26/27/28/117) but never
    close one. Monster use of 32–34 "succeeds" (returns true) without opening.
13. **Re-using a raise door** (1/26–28/117) while it opens or waits makes it close at once.
    Reopening a closing door plays **no** sound.
14. **Thinker aliasing in EV_VerticalDoor.** `sec->specialdata` is read as a `vldoor_t`
    whatever it really is. Using the 32-bit DOS layout (thinker_t = 12 bytes, every field
    4 bytes), `door->direction` is at byte offset 28. That is:
    - `ceiling_t.speed` for a ceiling,
    - `floormove_t.newspecial` for a floor,
    - `plat_t.wait` for a plat.

    Field-map implementation (equivalent to the DOS layout): a use of a door line on a
    sector whose `specialdata` is a ceiling reads/writes `speed`, on a floor `newspecial`,
    on a plat `wait` in place of `door->direction`. Not exercised by the demos.

    The value is never −1 in practice, so a player's use writes −1 into that field and
    returns. Results:
    - A plat gets `wait = −1`, so its next wait lasts about 2³² tics (the lift freezes).
    - A ceiling gets `speed = −1`, so it creeps the wrong way by 1/65536 per tic.
    - A floor gets `newspecial = −1`, which is applied on arrival only for
      lowerAndChange/donut.

    Monsters' uses return with no effect. For 31–34 and 118, a second door thinker is
    created and takes over `specialdata`.
15. **Blazing door double sound:** blazeRaise plays `sfx_bdcls` when it starts closing
    **and** again on reaching the floor. blazeClose plays it at the start and on arrival. A
    crushed blaze door reopens with `sfx_doropn`, not `sfx_bdopn`.
16. **W1 lines are consumed even on failure.** That includes teleport 39 crossed from the
    back, a blocked teleport, or a monster using up 4/10/39. Gun 24/47 are always consumed.
17. **Missiles other than six listed types**, and moving corpses, can trigger 4/10/88.
    Corpses can also teleport.
18. **`P_Random` in sector types 4/16** is drawn every tic only while a radiation suit is
    active.
19. **Unknown sector specials** (6, 15, ≥18, or any value copied in by 59/93/37/84/donut)
    cause I_Error when a player lands on that floor. Copying 9 creates an extra secret.
20. **EV_StartLightStrobing** clears the sector special.
21. **Ceiling list full:** the ceiling is silently untracked and never removed. **Plat list
    full:** I_Error.
22. **Exit switch** plays `sfx_swtchn` (§12.2).
23. **P_FindNextHighestFloor** stops scanning after 20 qualifying lines (linuxdoom only; the reference uses the 22-entry rule, ch13 #9).
24. **HFS floor of −500, HCS floor of 0** when no neighbour exceeds them.
25. **Scrolling list overflow** past 64 lines (MAXLINEANIMS): fatal error in the reference
    (66 for v1.2), see §5 item 4.

---

## 17. Open issues / implementation guidance

- **Uninitialized fields** (the original uses non-zeroed zone memory):
  - stair floors: `texture`, `newspecial` (zero them; `type` and `crush` are set, see §8.3);
  - lowerAndChange `newspecial` when no neighbour matches;
  - door-close-in-30: `topheight` and `topwait`;
  - raise*Change plats: `low`.

  These affect play only in unusual situations: a crushed stair, a blocked 30-second door,
  or a blocked change-plat, but they are hashed (ch14 T). **Rule:** the reference allocates
  every sector-special thinker (doors, floors, ceilings, plats, lights, stairs, donuts) from
  zero-filled memory, so every field not set by the code is **0**: zero-initialize every
  such thinker. The only exception is the stair `crush` field, which is 10: stairs **do**
  damage things (10 hp every 4th tic) but back off when blocked (ch16 §16.6.1).
- **Donut with a one-sided line** in the ring sector before a valid line reads through a
  NULL `s3` in the original. Treat it as an error or follow your target port's emulation
  (chapter 13).
- **Retail switch list:** linuxdoom gives Ultimate DOOM episode 1 switches only. DOS v1.9
  Ultimate DOOM includes the episode 2 switches. This affects only switch textures, buttons
  and sounds, not game state, so either choice keeps demo sync.

---

## 18. Verification

- **RNG count at level start:**
  - `P_Random` calls in P_SpawnSpecials must equal (number of sectors with special 1, 2,
    3 or 4).
  - Run E1M1 for 1 tic and compare `rndindex` with a reference port.
- **Light timing:**
  - A type-12/13 strobe toggles on tics 1, then every 5 (bright) / 15 or 35 (dark).
  - A type-17 sector draws one RNG every 4 tics.
- **Movers:** run a small test map and log `floorheight`/`ceilingheight` each tic.
  - Door speed is 2 per tic, and the door waits exactly 150 tics.
  - DWUS waits 105 tics.
  - A crusher slows to 0x2000 per tic when blocked.
  - build8 stairs rise 0x4000 per tic.
- **Stair bug:** two tagged stair-start sectors where the first stair's last step has a
  higher sector index than the second start. Only the first staircase must build.
- **Demo acceptance:** DOOM.WAD and DOOM2.WAD `DEMO1`–`DEMO3` (and DEMO4 in Ultimate DOOM)
  must stay in sync through door, lift, crusher and teleporter use (chapter 13). Check the
  per-tic sector heights, light levels and `rndindex` against a reference port.
