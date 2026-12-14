# 04 — Objects and thinkers

Source files: `p_tick.c`, `p_mobj.c`, `p_mobj.h`, `p_user.c`, `d_player.h`, `p_local.h`,
and the thing-spawning parts of `p_setup.c` / `g_game.c`. Notation per `00-conventions.md`.
Collision primitives (`P_TryMove`, `P_CheckPosition`, `P_SlideMove`, `P_AimLineAttack`,
`P_SetThingPosition`, …) are specified in chapter 05; monster actions in 06; weapons,
pickups and `P_DamageMobj` in 07; sector specials in 08.

Every `P_Random()` call is marked **[RNG]**. The number and order of these calls is part
of demo sync.

## Constants (from `p_local.h`, `p_mobj.c`, `p_user.c`)

| Name | Value | Notes |
|---|---|---|
| `FLOATSPEED` | `4*FRACUNIT` | float-towards-target step |
| `MAXHEALTH` | 100 | |
| `VIEWHEIGHT` | `41*FRACUNIT` | |
| `MAPBLOCKUNITS` / `MAPBLOCKSIZE` | 128 / `128*FRACUNIT` | blockmap cell |
| `MAPBLOCKSHIFT` | `FRACBITS+7` = 23 | |
| `MAPBTOFRAC` | 7 | |
| `PLAYERRADIUS` | `16*FRACUNIT` | (informational; real value from mobjinfo) |
| `MAXRADIUS` | `32*FRACUNIT` | blockmap search margin |
| `GRAVITY` | `FRACUNIT` | |
| `MAXMOVE` | `30*FRACUNIT` | momentum clamp |
| `USERANGE` | `64*FRACUNIT` | |
| `MELEERANGE` | `64*FRACUNIT` | |
| `MISSILERANGE` | `32*64*FRACUNIT` (2048 units) | |
| `BASETHRESHOLD` | 100 | |
| `ONFLOORZ` | `MININT` = `-2147483648` | sentinel z for `P_SpawnMobj` |
| `ONCEILINGZ` | `MAXINT` = `2147483647` | sentinel z |
| `ITEMQUESIZE` | 128 | item respawn queue (power of two) |
| `STOPSPEED` | `0x1000` | |
| `FRICTION` | `0xE800` | |
| `MAXBOB` | `0x100000` (16 units) | |
| `INVERSECOLORMAP` | 32 | invulnerability colormap index |
| `ANG5` | `ANG90/18` = `0x038E38E3` | (integer division) |
| `MAXPLAYERS` | 4 | |
| `BODYQUESIZE` | 32 | (g_game.c) |
| `MTF_EASY, MTF_NORMAL, MTF_HARD, MTF_AMBUSH` | 1, 2, 4, 8 | mapthing option bits; bit 16 = "not in single player" |
| `INVULNTICS, INVISTICS, INFRATICS, IRONTICS` | 30·35, 60·35, 120·35, 60·35 | power durations (used in ch 07) |

Enum indices (`weapontype_t`, `ammotype_t`, `powertype_t`, `card_t`, `skill_t`, state and
mobj type numbers) are in `../data/enums.json` and in `doomdef.h` order:
weapons `wp_fist=0, wp_pistol, wp_shotgun, wp_chaingun, wp_missile, wp_plasma, wp_bfg,
wp_chainsaw, wp_supershotgun` (`NUMWEAPONS=9`, `wp_nochange=10`); powers
`pw_invulnerability=0, pw_strength, pw_invisibility, pw_ironfeet, pw_allmap, pw_infrared`
(`NUMPOWERS=6`); cards `it_bluecard=0, it_yellowcard, it_redcard, it_blueskull,
it_yellowskull, it_redskull` (`NUMCARDS=6`); skills `sk_baby=0 … sk_nightmare=4`.

---

## Thinkers (`p_tick.c`)

### thinker_t and the thinker list

```
thinker_t { prev, next : thinker_t*;  function : pointer }
```

`function` has three meaningful kinds of value:

1. a real routine (`P_MobjThinker`, `T_MoveFloor`, `T_VerticalDoor`, … ) — called with the
   thinker as argument;
2. `NULL` — the thinker is **kept in the list but skipped** (used to suspend plats and
   ceilings "in stasis", ch 08);
3. the sentinel `-1` ("removed") — the thinker is unlinked and freed the next time
   `P_RunThinkers` reaches it.

An implementation must keep these three states distinct. Code elsewhere identifies mobjs by
testing `function == P_MobjThinker` while walking the list (boss-death checks, brain target
search, savegames) — a removed mobj (`-1`) must **not** match.

There is one global doubly-linked circular list with a sentinel head `thinkercap`.

- `P_InitThinkers()`: `thinkercap.prev = thinkercap.next = &thinkercap`. Called from
  `P_SetupLevel` (and savegame load).
- `P_AddThinker(t)`: append at the **tail** (`thinkercap.prev`). Order of creation = order
  of execution.
- `P_RemoveThinker(t)`: only sets `t.function := -1`. Nothing is unlinked or freed yet.

### P_RunThinkers

```
current := thinkercap.next
while current != &thinkercap:
    if current.function == -1:
        unlink current (current.next.prev := current.prev; current.prev.next := current.next)
        free current          // original reads current.next after Z_Free; save it first
    else if current.function != NULL:
        current.function(current)
    current := current.next
```

Consequences that matter for sync:

- Thinkers appended during the walk (missiles, puffs, blood, spawned monsters, new
  doors/floors created by a line activated during a mobj's move) are **run in the same
  tic**, when the walk reaches the tail. Likewise mobjs spawned during `P_PlayerThink` (which
  runs before `P_RunThinkers`) run their first `P_MobjThinker` in the same tic.
- A thinker removed before its turn this tic is not run; it is freed when reached. One
  removed after its turn is freed next tic.
- After `current.function(current)` returns, `current.next` is read; if the routine
  removed `current`, `next` is still intact (removal never unlinks immediately).
- Freed memory: in the original, other objects may still hold pointers (`target`,
  `tracer`, `player->attacker`) to a freed mobj; the zone allocator leaves the freed block's
  contents intact until the block is reused. A reimplementation should keep removed mobj
  records readable (with their last field values) as long as references exist (e.g.
  garbage-collected or reference-counted records) rather than recycling them. Note that a
  mobj removed through `P_SetMobjState(mo, S_NULL)` has `state = NULL` (index 0 = `S_NULL`).

### P_Ticker

Called once per game tic from `G_Ticker` when `gamestate == GS_LEVEL` (ch 01).

```
P_Ticker():
    if paused: return
    if !netgame && menuactive && !demoplayback && players[consoleplayer].viewz != 1:
        return                      // menu pauses single player, but only after one tic ran
    for i in 0..MAXPLAYERS-1:
        if playeringame[i]: P_PlayerThink(&players[i])
    P_RunThinkers()
    P_UpdateSpecials()              // ch 08: animated flats/textures, scrollers, button timers
    P_RespawnSpecials()             // deathmatch item respawn, below
    leveltime := leveltime + 1
```

`leveltime` is set to 0 in `P_SetupLevel`, so during the first tic of a level
`leveltime == 0`, and every reader inside a tic sees the pre-increment value.
`P_SetupLevel` sets `players[consoleplayer].viewz := 1` as a "no tic has run yet" marker;
`P_CalcHeight` overwrites it on the first tic.

---

## Map objects (`p_mobj.h`)

### mobj_t fields

| Field | Type | Meaning |
|---|---|---|
| `thinker` | thinker_t | list links + function (`P_MobjThinker`) |
| `x, y, z` | fixed | origin = bottom centre |
| `snext, sprev` | mobj* | sector thing list links (unless `MF_NOSECTOR`) |
| `angle` | angle_t | facing |
| `sprite` | int | sprite number (from state) |
| `frame` | int | frame, bit 15 (`0x8000`) = fullbright |
| `bnext, bprev` | mobj* | blockmap cell links (unless `MF_NOBLOCKMAP`) |
| `subsector` | subsector* | subsector containing (x,y); always valid |
| `floorz, ceilingz` | fixed | highest floor / lowest ceiling contacted at last position check |
| `radius, height` | fixed | collision box (copied from mobjinfo; can be changed) |
| `momx, momy, momz` | fixed | momentum per tic |
| `validcount` | int | unused by game logic |
| `type` | int | mobjtype index |
| `info` | mobjinfo* | `&mobjinfo[type]` |
| `tics` | int | tics left in current state; `-1` = forever |
| `state` | state* | current state (index into `states`) |
| `flags` | int | `MF_*` bits |
| `health` | int | |
| `movedir` | int | 0..7 monster walking direction, 8 = `DI_NODIR` (ch 06) |
| `movecount` | int | monsters: steps before new direction; corpses: nightmare respawn timer |
| `target` | mobj* | attack target; for missiles: the shooter |
| `reactiontime` | int | tics before attacking / player freeze after teleport |
| `threshold` | int | tics to keep chasing current target |
| `player` | player* | non-NULL for player bodies (and voodoo dolls) |
| `lastlook` | int | 0..3, next player index to look for |
| `spawnpoint` | mapthing_t | copy of the map thing (x, y, angle, type, options; all int16) |
| `tracer` | mobj* | revenant tracer target, arch-vile fire, etc. |

### MF_ flags

Bit values are in `../data/mobjflags.json`. Exact effect of each:

| Flag | Value | Effect in the engine |
|---|---|---|
| `MF_SPECIAL` | 0x1 | Pickup: `PIT_CheckThing` calls `P_TouchSpecialThing` when the mover has `MF_PICKUP`. Non-dropped specials enter the item respawn queue on removal. |
| `MF_SOLID` | 0x2 | Blocks movement of other things (`PIT_CheckThing`). Cleared on death/gibbing. |
| `MF_SHOOTABLE` | 0x4 | Can be damaged; hit by hitscan/aim, radius attacks, crushers, telefrags. Cleared on death. |
| `MF_NOSECTOR` | 0x8 | Not linked into the sector thing list (invisible to renderer). |
| `MF_NOBLOCKMAP` | 0x10 | Not linked into blockmap: cannot be collided with or hit, but can still move and collide (missiles, puffs, blood, decorations without collision). |
| `MF_AMBUSH` | 0x20 | Deaf monster (ch 06); set from `MTF_AMBUSH`. |
| `MF_JUSTHIT` | 0x40 | Set when damaged; makes the monster try to attack back (ch 06/07). |
| `MF_JUSTATTACKED` | 0x80 | Monsters: take a step before attacking again. Players: set by the chainsaw (`A_Saw`); `P_PlayerThink` then forces forward motion for one tic. |
| `MF_SPAWNCEILING` | 0x100 | Spawn with z = `ONCEILINGZ`. |
| `MF_NOGRAVITY` | 0x200 | No gravity in `P_ZMovement`. |
| `MF_DROPOFF` | 0x400 | May move over drop-offs > 24 units (`P_TryMove`). |
| `MF_PICKUP` | 0x800 | Picks up specials (players). |
| `MF_NOCLIP` | 0x1000 | No position checks; also missiles with it do not explode on floor/ceiling. Mirrors `CF_NOCLIP` for players. |
| `MF_SLIDE` | 0x2000 | Defined, never tested anywhere. |
| `MF_FLOAT` | 0x4000 | Active floater: floats toward target height, ignores drop-off rule. |
| `MF_TELEPORT` | 0x8000 | `P_TryMove` skips the step-height and ceiling checks and does not cross special lines. (No standard type has it.) |
| `MF_MISSILE` | 0x10000 | Projectile: explodes on blocking, damages on contact, no friction, ignores `ML_BLOCKING`/`ML_BLOCKMONSTERS`. Cleared when it explodes. |
| `MF_DROPPED` | 0x20000 | Item dropped by a dying monster: never queued for respawn; removed by crushers. |
| `MF_SHADOW` | 0x40000 | Fuzz drawing; monsters aiming at a shadowed target get angle noise; partial invisibility for players. |
| `MF_NOBLOOD` | 0x80000 | Hitscan spawns a puff instead of blood. |
| `MF_CORPSE` | 0x100000 | Keeps sliding off ledges (friction exception); set on death. |
| `MF_INFLOAT` | 0x200000 | Floater is currently adjusting height via a move (no auto-float in `P_ZMovement`). |
| `MF_COUNTKILL` | 0x400000 | Counted in `totalkills` at map spawn; kill credited on death; enables nightmare respawn. |
| `MF_COUNTITEM` | 0x800000 | Counted in `totalitems` at map spawn; item credit on pickup. |
| `MF_SKULLFLY` | 0x1000000 | Lost soul charging. |
| `MF_NOTDMATCH` | 0x2000000 | Not spawned in deathmatch. |
| `MF_TRANSLATION` | 0xC000000 | 2-bit player colour translation (`flags >> 26 & 3`). |

`MF_TRANSSHIFT = 26`.

---

## P_SetMobjState

```
P_SetMobjState(mobj, state) -> bool:
    do:
        if state == S_NULL:
            mobj.state := NULL (S_NULL)
            P_RemoveMobj(mobj)
            return false
        st := &states[state]
        mobj.state  := st
        mobj.tics   := st.tics
        mobj.sprite := st.sprite
        mobj.frame  := st.frame
        if st.action != NULL:
            st.action(mobj)          // may itself call P_SetMobjState, P_Random, spawn things…
        state := st.nextstate        // st = the state set in THIS iteration
    while mobj.tics == 0
    return true
```

- Zero-tic states chain immediately, calling every action on the way, in one call.
- The loop condition reads `mobj.tics`, which an action may have changed (e.g. by setting
  another state through a nested `P_SetMobjState`). If after a nested state change the
  current `tics` is non-zero, the loop ends; if it is 0, the loop continues with the
  **outer** `st.nextstate`, not the nested one. Reproduce literally.
- If an action removed the mobj (without S_NULL), the loop still evaluates `mobj.tics`
  on the (still readable) record.
- An infinite chain of 0-tic states hangs the original; no guard.

## P_ExplodeMissile

```
P_ExplodeMissile(mo):
    mo.momx := mo.momy := mo.momz := 0
    P_SetMobjState(mo, mobjinfo[mo.type].deathstate)
    mo.tics := mo.tics - (P_Random() & 3)          [RNG]
    if mo.tics < 1: mo.tics := 1
    mo.flags := mo.flags & ~MF_MISSILE
    if mo.info.deathsound: S_StartSound(mo, deathsound)
```

The RNG call happens after the death state's action (if any) has run.

## P_MobjThinker

The thinker function of every mobj.

```
P_MobjThinker(mobj):
    if mobj.momx != 0 || mobj.momy != 0 || (mobj.flags & MF_SKULLFLY):
        P_XYMovement(mobj)
        if mobj.thinker.function == -1: return          // removed
    if mobj.z != mobj.floorz || mobj.momz != 0:
        P_ZMovement(mobj)
        if mobj.thinker.function == -1: return
    if mobj.tics != -1:
        mobj.tics := mobj.tics - 1
        if mobj.tics == 0:
            if !P_SetMobjState(mobj, mobj.state.nextstate): return
    else:
        // nightmare / -respawn monster respawning
        if !(mobj.flags & MF_COUNTKILL): return
        if !respawnmonsters: return
        mobj.movecount := mobj.movecount + 1
        if mobj.movecount < 12*35: return
        if leveltime & 31: return
        if P_Random() > 4: return                         [RNG]
        P_NightmareRespawn(mobj)
```

`respawnmonsters` is true for skill nightmare or `-respawn` (ch 01). `movecount` is not
reset on death: it continues from whatever the living monster had.

## P_XYMovement

```
P_XYMovement(mo):
    if mo.momx == 0 && mo.momy == 0:
        if mo.flags & MF_SKULLFLY:
            mo.flags &= ~MF_SKULLFLY
            mo.momx := mo.momy := mo.momz := 0
            P_SetMobjState(mo, mo.info.spawnstate)
        return

    player := mo.player
    clamp mo.momx to [-MAXMOVE, MAXMOVE]; clamp mo.momy likewise
    xmove := mo.momx; ymove := mo.momy

    do:
        if xmove > MAXMOVE/2 || ymove > MAXMOVE/2:      // NOTE: positive values only
            ptryx := mo.x + xmove/2                     // C division, truncates toward 0
            ptryy := mo.y + ymove/2
            xmove := xmove >> 1                         // arithmetic shift (floor)
            ymove := ymove >> 1
        else:
            ptryx := mo.x + xmove
            ptryy := mo.y + ymove
            xmove := ymove := 0

        if !P_TryMove(mo, ptryx, ptryy):
            if mo.player:
                P_SlideMove(mo)
            else if mo.flags & MF_MISSILE:
                if ceilingline != NULL && ceilingline.backsector != NULL
                   && ceilingline.backsector.ceilingpic == skyflatnum:
                    P_RemoveMobj(mo)                    // sky hack: vanish silently
                    return
                P_ExplodeMissile(mo)
            else:
                mo.momx := mo.momy := 0
    while xmove != 0 || ymove != 0

    // friction
    if player && (player.cheats & CF_NOMOMENTUM):
        mo.momx := mo.momy := 0; return
    if mo.flags & (MF_MISSILE | MF_SKULLFLY): return
    if mo.z > mo.floorz: return                         // airborne: no friction
    if mo.flags & MF_CORPSE:
        if mo.momx > FRACUNIT/4 || mo.momx < -FRACUNIT/4
           || mo.momy > FRACUNIT/4 || mo.momy < -FRACUNIT/4:
            if mo.floorz != mo.subsector.sector.floorheight: return
    if mo.momx > -STOPSPEED && mo.momx < STOPSPEED
       && mo.momy > -STOPSPEED && mo.momy < STOPSPEED
       && (player == NULL || (player.cmd.forwardmove == 0 && player.cmd.sidemove == 0)):
        if player && (unsigned)(stateindex(player.mo.state) - S_PLAY_RUN1) < 4:
            P_SetMobjState(player.mo, S_PLAY)
        mo.momx := 0; mo.momy := 0
    else:
        mo.momx := FixedMul(mo.momx, FRICTION)
        mo.momy := FixedMul(mo.momy, FRICTION)
```

Notes:
- `ceilingline` is the global set by the last `P_CheckPosition` (ch 05).
- The split loop runs at most twice (after one halving the value is ≤ 15 units).
- After `P_SlideMove` or after a missile explodes, the loop **continues** with the
  remaining local `xmove/ymove` (from before the slide/explosion). An exploded missile
  (no longer `MF_MISSILE`) thus attempts its second half-step; if that fails it takes the
  `else` branch.
- The walking-frame check uses `player.mo`, which for a voodoo doll is the real player body.

## P_ZMovement

```
P_ZMovement(mo):
    // smooth step-up for the view
    if mo.player && mo.z < mo.floorz:
        mo.player.viewheight -= mo.floorz - mo.z
        mo.player.deltaviewheight := (VIEWHEIGHT - mo.player.viewheight) >> 3

    mo.z := mo.z + mo.momz

    if (mo.flags & MF_FLOAT) && mo.target != NULL:
        if !(mo.flags & MF_SKULLFLY) && !(mo.flags & MF_INFLOAT):
            dist  := P_AproxDistance(mo.x - mo.target.x, mo.y - mo.target.y)
            delta := (mo.target.z + (mo.height >> 1)) - mo.z   // NOTE: mo's height, not target's
            if delta < 0 && dist < -(delta*3): mo.z -= FLOATSPEED
            else if delta > 0 && dist < delta*3: mo.z += FLOATSPEED

    if mo.z <= mo.floorz:                                  // hit floor
        if (mo.flags & MF_SKULLFLY) && gameversion >= exe_ultimate: mo.momz := -mo.momz   // bounce (ch16 §16.5.1)
        if mo.momz < 0:
            if mo.player && mo.momz < -GRAVITY*8:
                mo.player.deltaviewheight := mo.momz >> 3
                S_StartSound(mo, sfx_oof)
            mo.momz := 0
        mo.z := mo.floorz
        if (mo.flags & MF_SKULLFLY) && gameversion < exe_ultimate: mo.momz := -mo.momz    // v1.2-v1.9, Hacx: negate AFTER landing (ch16 §16.5.1)
        if (mo.flags & MF_MISSILE) && !(mo.flags & MF_NOCLIP):
            P_ExplodeMissile(mo); return
    else if !(mo.flags & MF_NOGRAVITY):
        if mo.momz == 0: mo.momz := -GRAVITY*2              // first tic of a fall
        else:            mo.momz := mo.momz - GRAVITY

    if mo.z + mo.height > mo.ceilingz:                     // hit ceiling
        if mo.momz > 0: mo.momz := 0
        mo.z := mo.ceilingz - mo.height
        if mo.flags & MF_SKULLFLY: mo.momz := -mo.momz     // momz already 0 if it was rising
        if (mo.flags & MF_MISSILE) && !(mo.flags & MF_NOCLIP):
            P_ExplodeMissile(mo); return
```

- Gravity is applied after the move, and only when not on/below the floor this tic.
- Missiles explode on floors and ceilings with **no sky check** (only `P_XYMovement` has the
  sky hack). Missiles hitting a sky ceiling from below explode.
- `mo.momz` of a player landing is used for the squat; sound is `sfx_oof`.

## P_NightmareRespawn

```
P_NightmareRespawn(mobj):
    x := mobj.spawnpoint.x << FRACBITS; y := mobj.spawnpoint.y << FRACBITS
    if !P_CheckPosition(mobj, x, y): return     // uses the corpse's flags/radius; sets tm* globals
    mo := P_SpawnMobj(mobj.x, mobj.y, mobj.subsector.sector.floorheight, MT_TFOG)   [RNG in spawn]
    S_StartSound(mo, sfx_telept)
    ss := R_PointInSubsector(x, y)
    mo := P_SpawnMobj(x, y, ss.sector.floorheight, MT_TFOG)                         [RNG in spawn]
    S_StartSound(mo, sfx_telept)
    z := (mobj.info.flags & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ
    mo := P_SpawnMobj(x, y, z, mobj.type)                                           [RNG in spawn]
    mo.spawnpoint := mobj.spawnpoint
    mo.angle := ANG45 * (mthing.angle / 45)          // C int division, see P_SpawnMapThing
    if mthing.options & MTF_AMBUSH: mo.flags |= MF_AMBUSH
    mo.reactiontime := 18
    P_RemoveMobj(mobj)
```

No tic randomisation, `totalkills` is not incremented. The respawned monster is appended
to the thinker list and runs this same tic.

## P_SpawnMobj

```
P_SpawnMobj(x, y, z, type) -> mobj:
    mobj := new zeroed mobj_t            // every field 0 / NULL
    info := &mobjinfo[type]
    mobj.type := type; mobj.info := info
    mobj.x := x; mobj.y := y
    mobj.radius := info.radius; mobj.height := info.height
    mobj.flags := info.flags
    mobj.health := info.spawnhealth
    if gameskill != sk_nightmare: mobj.reactiontime := info.reactiontime   // else stays 0
    mobj.lastlook := P_Random() % MAXPLAYERS                                [RNG]
    st := &states[info.spawnstate]       // set directly: the action is NOT called
    mobj.state := st; mobj.tics := st.tics; mobj.sprite := st.sprite; mobj.frame := st.frame
    P_SetThingPosition(mobj)             // sets subsector, sector & block links (ch 05)
    mobj.floorz := mobj.subsector.sector.floorheight
    mobj.ceilingz := mobj.subsector.sector.ceilingheight
    if z == ONFLOORZ:        mobj.z := mobj.floorz
    else if z == ONCEILINGZ: mobj.z := mobj.ceilingz - mobj.info.height
    else:                    mobj.z := z
    mobj.thinker.function := P_MobjThinker
    P_AddThinker(&mobj.thinker)
    return mobj
```

**Every** `P_SpawnMobj` consumes exactly one `P_Random()` — fog, puffs, blood, missiles,
dropped items, players. `floorz/ceilingz` come from the containing sector only (not from
nearby lines) until the first position check. `spawnpoint` is zeroed unless the caller
sets it.

## P_RemoveMobj and the item respawn queue

```
itemrespawnque[ITEMQUESIZE] : mapthing_t;  itemrespawntime[ITEMQUESIZE] : int
iquehead, iquetail : int                  // reset to 0 in P_SetupLevel (after P_LoadThings)

P_RemoveMobj(mobj):
    if (mobj.flags & MF_SPECIAL) && !(mobj.flags & MF_DROPPED)
       && mobj.type != MT_INV && mobj.type != MT_INS:
        itemrespawnque[iquehead] := mobj.spawnpoint
        itemrespawntime[iquehead] := leveltime
        iquehead := (iquehead + 1) & (ITEMQUESIZE-1)
        if iquehead == iquetail:                       // full: drop the oldest
            iquetail := (iquetail + 1) & (ITEMQUESIZE-1)
    P_UnsetThingPosition(mobj)
    S_StopSound(mobj)
    P_RemoveThinker(&mobj.thinker)                     // function := -1
```

The queue is filled in every game mode but only consumed in `deathmatch == 2`.
`P_RemoveMobj` must not be called twice for the same mobj (the original would corrupt the
sector/block lists; no standard path does so).

### P_RespawnSpecials

```
P_RespawnSpecials():
    if deathmatch != 2: return
    if iquehead == iquetail: return
    if leveltime - itemrespawntime[iquetail] < 30*35: return
    mthing := &itemrespawnque[iquetail]
    x := mthing.x << FRACBITS; y := mthing.y << FRACBITS
    ss := R_PointInSubsector(x, y)
    mo := P_SpawnMobj(x, y, ss.sector.floorheight, MT_IFOG)                 [RNG in spawn]
    S_StartSound(mo, sfx_itmbk)
    i := first index in 0..NUMMOBJTYPES-1 with mobjinfo[i].doomednum == mthing.type
         (if none, i = NUMMOBJTYPES — out of range in the original; see Quirks)
    z := (mobjinfo[i].flags & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ
    mo := P_SpawnMobj(x, y, z, i)                                           [RNG in spawn]
    mo.spawnpoint := *mthing
    mo.angle := ANG45 * (mthing.angle / 45)
    iquetail := (iquetail + 1) & (ITEMQUESIZE-1)
```

At most one item per tic. No tic randomisation, no `MTF_AMBUSH`, no `totalitems` change.
The new item's thinker first runs next tic (it is spawned after `P_RunThinkers`).

---

## Level spawning of map things

### P_LoadThings (p_setup.c)

Reads the THINGS lump as 10-byte records (`x, y, angle, type, options`, all little-endian
`int16`) in lump order. For each record:

```
spawn := true
if gamemode != commercial:
    if type in {68, 64, 88, 89, 69, 67, 71, 65, 66, 84}: spawn := false   // Doom II only types
if !spawn: break                 // NOTE: break, not continue — see Quirks
P_SpawnMapThing(mt)
```

Order of level setup relevant here (`P_SetupLevel`): … `P_GroupLines`; `bodyqueslot := 0`;
`deathmatch_p := deathmatchstarts`; `P_LoadThings`; if `deathmatch`: for each `i` in
0..3 with `playeringame[i]`: `players[i].mo := NULL; G_DeathMatchSpawnPlayer(i)`;
`iquehead := iquetail := 0`; `P_SpawnSpecials()` (ch 08). `leveltime := 0` and
`P_InitThinkers()` happen earlier in `P_SetupLevel`.

### P_SpawnMapThing

```
P_SpawnMapThing(mthing):
    if mthing.type == 11:                           // deathmatch start
        if deathmatch_p < &deathmatchstarts[10]: *deathmatch_p++ := *mthing
        return
    if mthing.type <= 4:                            // player starts 1..4 (no skill check)
        playerstarts[mthing.type-1] := *mthing
        if !deathmatch: P_SpawnPlayer(mthing)
        return
    if !netgame && (mthing.options & 16): return     // multiplayer-only thing
    bit := (gameskill == sk_baby) ? 1 : (gameskill == sk_nightmare) ? 4 : 1 << (gameskill-1)
           // baby,easy→1 (MTF_EASY); medium→2; hard,nightmare→4
    if !(mthing.options & bit): return
    i := first index with mobjinfo[i].doomednum == mthing.type
    if none: fatal error "P_SpawnMapThing: Unknown type %i at (%i, %i)"
    if deathmatch && (mobjinfo[i].flags & MF_NOTDMATCH): return
    if nomonsters && (i == MT_SKULL || (mobjinfo[i].flags & MF_COUNTKILL)): return
    x := mthing.x << FRACBITS; y := mthing.y << FRACBITS
    z := (mobjinfo[i].flags & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ
    mobj := P_SpawnMobj(x, y, z, i)                                         [RNG in spawn]
    mobj.spawnpoint := *mthing
    if mobj.tics > 0: mobj.tics := 1 + (P_Random() % mobj.tics)             [RNG]
    if mobj.flags & MF_COUNTKILL: totalkills++
    if mobj.flags & MF_COUNTITEM: totalitems++
    mobj.angle := ANG45 * (mthing.angle / 45)
    if mthing.options & MTF_AMBUSH: mobj.flags |= MF_AMBUSH
```

- `mthing.angle / 45` is C integer division (truncation toward zero) of a signed 16-bit
  value; the product `ANG45 * n` is computed in 32-bit unsigned arithmetic and wraps
  (e.g. angle −90 → n = −2 → `0xC0000000`).
- The tic randomisation `[RNG]` only happens for things whose spawn state has `tics > 0`
  (states with `tics == -1` consume nothing extra).
- Option bits above 16 are ignored. `doomednum` values are in `mobjinfo.json`; types with
  doomednum −1 can never be placed.

### P_SpawnPlayer

```
P_SpawnPlayer(mthing):
    pn := mthing.type - 1
    if !playeringame[pn]: return
    p := &players[pn]
    if p.playerstate == PST_REBORN: G_PlayerReborn(pn)
    mobj := P_SpawnMobj(mthing.x << FRACBITS, mthing.y << FRACBITS, ONFLOORZ, MT_PLAYER)  [RNG]
    if mthing.type > 1: mobj.flags |= (mthing.type - 1) << MF_TRANSSHIFT
    mobj.angle := ANG45 * (mthing.angle / 45)
    mobj.player := p
    mobj.health := p.health
    p.mo := mobj
    p.playerstate := PST_LIVE
    p.refire := 0; p.message := NULL; p.damagecount := 0; p.bonuscount := 0
    p.extralight := 0; p.fixedcolormap := 0
    p.viewheight := VIEWHEIGHT
    P_SetupPsprites(p)         // ch 07: clears psprites, pendingweapon := readyweapon, P_BringUpWeapon
    if deathmatch: for i in 0..NUMCARDS-1: p.cards[i] := true
    if pn == consoleplayer: ST_Start(); HU_Start()
```

Note that `viewz` and `deltaviewheight` are not reset here.

### G_PlayerReborn (g_game.c)

```
save frags[4], killcount, itemcount, secretcount
zero the whole player_t
restore the saved fields
p.usedown := p.attackdown := true      // no action on the first tic
p.playerstate := PST_LIVE
p.health := MAXHEALTH (100)
p.readyweapon := p.pendingweapon := wp_pistol
p.weaponowned[wp_fist] := p.weaponowned[wp_pistol] := true
p.ammo[am_clip] := 50
p.maxammo[i] := maxammo[i] for all i      // {200, 50, 300, 50}, ch 07
```

### Deathmatch and coop respawn helpers (g_game.c)

```
G_CheckSpot(playernum, mthing) -> bool:
    if players[playernum].mo == NULL:           // first spawn of the level
        for i in 0..playernum-1:
            if players[i].mo.x == mthing.x << FRACBITS && players[i].mo.y == mthing.y << FRACBITS:
                return false
        return true                              // no fog, no RNG
    x := mthing.x << FRACBITS; y := mthing.y << FRACBITS
    if !P_CheckPosition(players[playernum].mo, x, y): return false
    if bodyqueslot >= BODYQUESIZE: P_RemoveMobj(bodyque[bodyqueslot % BODYQUESIZE])
    bodyque[bodyqueslot % BODYQUESIZE] := players[playernum].mo
    bodyqueslot++
    ss := R_PointInSubsector(x, y)
    an := (ANG45 * (mthing.angle/45)) >> ANGLETOFINESHIFT
    mo := P_SpawnMobj(x + 20*finecosine[an], y + 20*finesine[an], ss.sector.floorheight, MT_TFOG)  [RNG]
    if players[consoleplayer].viewz != 1: S_StartSound(mo, sfx_telept)
    return true

G_DeathMatchSpawnPlayer(playernum):
    selections := deathmatch_p - deathmatchstarts
    if selections < 4: fatal "Only %i deathmatch spots, 4 required"
    repeat 20 times:
        i := P_Random() % selections                                        [RNG]
        if G_CheckSpot(playernum, &deathmatchstarts[i]):
            deathmatchstarts[i].type := playernum + 1
            P_SpawnPlayer(&deathmatchstarts[i]); return
    P_SpawnPlayer(&playerstarts[playernum])
```

`G_DoReborn` (respawn after death in netgames, ch 01) clears `players[pn].mo.player`
(turning the corpse into an ordinary mobj), then in deathmatch calls
`G_DeathMatchSpawnPlayer`; otherwise tries `G_CheckSpot` at the own start, then at each
other start `i = 0..3` (temporarily setting `playerstarts[i].type := pn+1`, restoring
`i+1` afterwards), and finally spawns at the own start regardless. In single player death
reloads the level (`ga_loadlevel`). Note: the `P_CheckPosition` inside `G_CheckSpot` uses
the old corpse as `tmthing` (its flags/radius).

---

## Game spawn helpers

### P_SpawnPuff

```
P_SpawnPuff(x, y, z):
    z := z + ((P_Random() - P_Random()) << 10)          [RNG][RNG]  (left operand first)
    th := P_SpawnMobj(x, y, z, MT_PUFF)                 [RNG]
    th.momz := FRACUNIT
    th.tics := th.tics - (P_Random() & 3)               [RNG]
    if th.tics < 1: th.tics := 1
    if attackrange == MELEERANGE: P_SetMobjState(th, S_PUFF3)   // punches: no spark
```

`attackrange` is the global from the last `P_AimLineAttack`/`P_LineAttack` (ch 05).

**Evaluation order of `P_Random() - P_Random()`.** C leaves it unspecified; the original
binaries evaluate the **left** call first (`r1 := P_Random(); r2 := P_Random(); r1 - r2`).
Use this everywhere the pattern appears.

### P_SpawnBlood

```
P_SpawnBlood(x, y, z, damage):
    z := z + ((P_Random() - P_Random()) << 10)          [RNG][RNG]
    th := P_SpawnMobj(x, y, z, MT_BLOOD)                [RNG]
    th.momz := FRACUNIT*2
    th.tics := th.tics - (P_Random() & 3)               [RNG]
    if th.tics < 1: th.tics := 1
    if 9 <= damage <= 12: P_SetMobjState(th, S_BLOOD2)
    else if damage < 9:   P_SetMobjState(th, S_BLOOD3)
```

### P_CheckMissileSpawn

```
P_CheckMissileSpawn(th):
    th.tics := th.tics - (P_Random() & 3)               [RNG]
    if th.tics < 1: th.tics := 1
    th.x += th.momx >> 1; th.y += th.momy >> 1; th.z += th.momz >> 1   // moved WITHOUT relinking
    if !P_TryMove(th, th.x, th.y): P_ExplodeMissile(th)                [RNG on explode]
```

The position is changed directly and then `P_TryMove` to the same point does the
relinking. (Standard missiles are `MF_NOBLOCKMAP`, so the blockmap unlink—which
recomputes the cell from the *new* x,y—cannot go wrong; implement literally anyway.) The
explosion here has **no sky hack**.

### P_SpawnMissile (monsters)

```
P_SpawnMissile(source, dest, type) -> mobj:
    th := P_SpawnMobj(source.x, source.y, source.z + 32*FRACUNIT, type)  [RNG]
    if th.info.seesound: S_StartSound(th, seesound)
    th.target := source
    an := R_PointToAngle2(source.x, source.y, dest.x, dest.y)
    if dest.flags & MF_SHADOW: an += (P_Random() - P_Random()) << 20      [RNG][RNG]
    th.angle := an
    th.momx := FixedMul(th.info.speed, finecosine[an >> 19])
    th.momy := FixedMul(th.info.speed, finesine[an >> 19])
    dist := P_AproxDistance(dest.x - source.x, dest.y - source.y) / th.info.speed   // int division
    if dist < 1: dist := 1
    th.momz := (dest.z - source.z) / dist                                 // int division
    P_CheckMissileSpawn(th)                                               [RNG …]
    return th
```

(`<< 20` of a negative difference: compute in 32-bit and add to the unsigned angle with wrap.)

### P_SpawnPlayerMissile (with autoaim)

```
P_SpawnPlayerMissile(source, type):
    an := source.angle
    slope := P_AimLineAttack(source, an, 16*64*FRACUNIT)
    if linetarget == NULL:
        an := an + (1 << 26)
        slope := P_AimLineAttack(source, an, 16*64*FRACUNIT)
        if linetarget == NULL:
            an := an - (2 << 26)
            slope := P_AimLineAttack(source, an, 16*64*FRACUNIT)
        if linetarget == NULL:
            an := source.angle
            slope := 0
    th := P_SpawnMobj(source.x, source.y, source.z + 32*FRACUNIT, type)  [RNG]
    if th.info.seesound: S_StartSound(th, seesound)
    th.target := source
    th.angle := an
    th.momx := FixedMul(th.info.speed, finecosine[an >> 19])
    th.momy := FixedMul(th.info.speed, finesine[an >> 19])
    th.momz := FixedMul(th.info.speed, slope)
    P_CheckMissileSpawn(th)                                               [RNG …]
```

Aiming is done first (no RNG), with range 1024 units; the missile flies at the side angle
(±`1<<26` ≈ 5.6°) if that is where a target was found. Horizontal speed is not reduced
for vertical slope. The aim origin is `z + height/2 + 8` (ch 05) while the missile
spawns at `z + 32`.

---

## Players

### player_t (`d_player.h`)

| Field | Meaning |
|---|---|
| `mo` | the player's body mobj |
| `playerstate` | `PST_LIVE=0`, `PST_DEAD=1`, `PST_REBORN=2` |
| `cmd` | this tic's ticcmd (`forwardmove` int8, `sidemove` int8, `angleturn` int16, `consistancy` int16, `chatchar` uint8, `buttons` uint8) |
| `viewz` | eye z (render, plus pause/first-tic marker) |
| `viewheight` | eye height above `mo.z` |
| `deltaviewheight` | squat/recover speed |
| `bob` | bob amplitude |
| `health` | carried between levels; `mo.health` used during a level |
| `armorpoints`, `armortype` (0..2) | |
| `powers[6]` | tic counters (strength: counts up from 1) |
| `cards[6]` | bool |
| `backpack` | bool |
| `frags[4]` | |
| `readyweapon`, `pendingweapon` | `pendingweapon == wp_nochange` when not changing |
| `weaponowned[9]`, `ammo[4]`, `maxammo[4]` | |
| `attackdown`, `usedown` | button held last tic |
| `cheats` | `CF_NOCLIP=1`, `CF_GODMODE=2`, `CF_NOMOMENTUM=4` |
| `refire` | consecutive refires |
| `killcount`, `itemcount`, `secretcount` | |
| `message` | HUD message pointer |
| `damagecount`, `bonuscount` | palette flash counters |
| `attacker` | last damage source (NULL for sector damage) |
| `extralight` | gun flash light |
| `fixedcolormap` | 0, 1 (infrared) or 32 (invulnerability) |
| `colormap` | 0..3 skin colour (not used by game logic) |
| `psprites[2]` | weapon and flash overlay states (ch 07) |
| `didsecret` | |

Button bits (`d_event.h`): `BT_ATTACK=1`, `BT_USE=2`, `BT_CHANGE=4`,
`BT_WEAPONMASK=0x38`, `BT_WEAPONSHIFT=3`, `BT_SPECIAL=128` (`BT_SPECIALMASK=3`,
`BTS_PAUSE=1`, `BTS_SAVEGAME=2`, `BTS_SAVEMASK=0x1C`, `BTS_SAVESHIFT=2`).

`onground` is a single **global** boolean in `p_user.c`, shared by all players.

### P_Thrust

```
P_Thrust(player, angle, move):
    a := angle >> ANGLETOFINESHIFT
    player.mo.momx += FixedMul(move, finecosine[a])
    player.mo.momy += FixedMul(move, finesine[a])
```

### P_PlayerThink

```
P_PlayerThink(player):
    if player.cheats & CF_NOCLIP: player.mo.flags |= MF_NOCLIP
    else:                         player.mo.flags &= ~MF_NOCLIP
    cmd := &player.cmd                                   // modified in place
    if player.mo.flags & MF_JUSTATTACKED:                // chainsaw lunge
        cmd.angleturn := 0
        cmd.forwardmove := 0xC800/512                    // = 100
        cmd.sidemove := 0
        player.mo.flags &= ~MF_JUSTATTACKED
    if player.playerstate == PST_DEAD:
        P_DeathThink(player); return
    if player.mo.reactiontime: player.mo.reactiontime -= 1    // frozen after teleport
    else: P_MovePlayer(player)
    P_CalcHeight(player)                                 // uses global onground (possibly stale)
    if player.mo.subsector.sector.special: P_PlayerInSpecialSector(player)   // ch 08
    if cmd.buttons & BT_SPECIAL: cmd.buttons := 0
    if cmd.buttons & BT_CHANGE:
        newweapon := (cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT
        if newweapon == wp_fist && player.weaponowned[wp_chainsaw]
           && !(player.readyweapon == wp_chainsaw && player.powers[pw_strength]):
            newweapon := wp_chainsaw
        if gamemode == commercial && newweapon == wp_shotgun
           && player.weaponowned[wp_supershotgun] && player.readyweapon != wp_supershotgun:
            newweapon := wp_supershotgun
        if player.weaponowned[newweapon] && newweapon != player.readyweapon:
            if (newweapon != wp_plasma && newweapon != wp_bfg) || gamemode != shareware:
                player.pendingweapon := newweapon
    if cmd.buttons & BT_USE:
        if !player.usedown: P_UseLines(player); player.usedown := true     // ch 05
    else: player.usedown := false
    P_MovePsprites(player)                                                  // ch 07
    // power-up counters
    if player.powers[pw_strength]: player.powers[pw_strength] += 1         // counts up
    if player.powers[pw_invulnerability]: player.powers[pw_invulnerability] -= 1
    if player.powers[pw_invisibility]:
        player.powers[pw_invisibility] -= 1
        if player.powers[pw_invisibility] == 0: player.mo.flags &= ~MF_SHADOW
    if player.powers[pw_infrared]: player.powers[pw_infrared] -= 1
    if player.powers[pw_ironfeet]: player.powers[pw_ironfeet] -= 1
    // pw_allmap is never decremented
    if player.damagecount: player.damagecount -= 1
    if player.bonuscount: player.bonuscount -= 1
    // colormap
    if player.powers[pw_invulnerability]:
        player.fixedcolormap := (powers[pw_invulnerability] > 4*32 || (powers[pw_invulnerability] & 8))
                                ? INVERSECOLORMAP : 0
    else if player.powers[pw_infrared]:
        player.fixedcolormap := (powers[pw_infrared] > 4*32 || (powers[pw_infrared] & 8)) ? 1 : 0
    else: player.fixedcolormap := 0
```

The weapon change is only *requested* here; the actual switch happens when the weapon
psprite reaches `A_WeaponReady`/`A_Lower` (ch 07). No ammo check is made here.
`BT_SPECIAL` commands still move the player (the buttons are cleared only after movement).

### P_MovePlayer

```
P_MovePlayer(player):
    cmd := &player.cmd
    player.mo.angle += cmd.angleturn << 16               // int16 sign-extended, then wraps
    onground := (player.mo.z <= player.mo.floorz)
    if cmd.forwardmove && onground: P_Thrust(player, player.mo.angle, cmd.forwardmove * 2048)
    if cmd.sidemove && onground:    P_Thrust(player, player.mo.angle - ANG90, cmd.sidemove * 2048)
    if (cmd.forwardmove || cmd.sidemove) && player.mo.state == &states[S_PLAY]:
        P_SetMobjState(player.mo, S_PLAY_RUN1)
```

Thrust uses the already-turned angle; forward before side. No air control.

### P_CalcHeight

```
P_CalcHeight(player):
    player.bob := FixedMul(mo.momx, mo.momx) + FixedMul(mo.momy, mo.momy)
    player.bob := player.bob >> 2
    if player.bob > MAXBOB: player.bob := MAXBOB
    if (player.cheats & CF_NOMOMENTUM) || !onground:
        player.viewz := mo.z + VIEWHEIGHT
        if player.viewz > mo.ceilingz - 4*FRACUNIT: player.viewz := mo.ceilingz - 4*FRACUNIT
        player.viewz := mo.z + player.viewheight          // overrides the clamp above (original)
        return
    angle := (FINEANGLES/20 * leveltime) & FINEMASK       // FINEANGLES/20 = 409, FINEMASK = 8191
    bob := FixedMul(player.bob / 2, finesine[angle])
    if player.playerstate == PST_LIVE:
        player.viewheight += player.deltaviewheight
        if player.viewheight > VIEWHEIGHT:
            player.viewheight := VIEWHEIGHT; player.deltaviewheight := 0
        if player.viewheight < VIEWHEIGHT/2:
            player.viewheight := VIEWHEIGHT/2
            if player.deltaviewheight <= 0: player.deltaviewheight := 1
        if player.deltaviewheight:
            player.deltaviewheight += FRACUNIT/4
            if player.deltaviewheight == 0: player.deltaviewheight := 1
    player.viewz := mo.z + player.viewheight + bob
    if player.viewz > mo.ceilingz - 4*FRACUNIT: player.viewz := mo.ceilingz - 4*FRACUNIT
```

(`mo` = `player.mo`. `FINEANGLES/20*leveltime` is int multiplication, wrapping after
~5.2 million tics.) `viewz`/`viewheight` do not feed back into game logic except via the
`viewz != 1` checks, but reproduce them exactly for rendering and savegames.

### P_DeathThink

```
P_DeathThink(player):
    P_MovePsprites(player)
    if player.viewheight > 6*FRACUNIT: player.viewheight -= FRACUNIT
    if player.viewheight < 6*FRACUNIT: player.viewheight := 6*FRACUNIT
    player.deltaviewheight := 0
    onground := (player.mo.z <= player.mo.floorz)
    P_CalcHeight(player)
    if player.attacker && player.attacker != player.mo:
        angle := R_PointToAngle2(mo.x, mo.y, attacker.x, attacker.y)
        delta := angle - mo.angle                      // unsigned
        if delta < ANG5 || delta > (unsigned)(-ANG5):
            mo.angle := angle
            if player.damagecount: player.damagecount -= 1
        else if delta < ANG180: mo.angle += ANG5
        else: mo.angle -= ANG5
    else if player.damagecount: player.damagecount -= 1
    if player.cmd.buttons & BT_USE: player.playerstate := PST_REBORN
```

Dead players get no power-up countdown, no sector specials, no use-lines. `G_Ticker`
handles `PST_REBORN` (ch 01).

---

## Quirks to preserve

1. **Thinkers spawned mid-tic run the same tic** (appended to tail of the list being
   walked). Removal is lazy (`function = -1`); removed thinkers are skipped.
2. **Freed mobjs stay referenced.** `target`/`tracer`/`attacker` may point at removed mobjs;
   keep those records readable with their final values.
3. **One RNG call in every `P_SpawnMobj`** (`lastlook`), plus the extra map-spawn tic
   randomisation `[RNG]` only for `tics > 0` spawn states.
4. **`P_Random() - P_Random()`** evaluates left first.
5. **`P_XYMovement` split check tests only positive momentum** (`xmove > MAXMOVE/2 ||
   ymove > MAXMOVE/2`): objects moving fast in −x/−y directions take one full step of up to
   30 units instead of two halves, so they can pass thin obstacles more easily in those
   directions. Also `xmove/2` (truncation) vs `xmove >>= 1` (floor) loses/gains 1/65536.
6. **Remaining half-step after a slide or explosion** is still attempted.
7. **Sky hack only in XY movement**, and only via `ceilingline.backsector`; missiles
   exploding on floor/ceiling or in `P_CheckMissileSpawn` explode even against sky.
8. **Lost soul ceiling "bounce"** is a no-op (momz zeroed before being negated); floor bounce
   works.
9. **Float target height** uses the floater's own `height>>1` added to `target.z`.
10. **`P_CalcHeight` airborne clamp is overwritten** (viewz = z + viewheight unclamped).
11. **`onground` is global**: if `reactiontime > 0` (`P_MovePlayer` skipped), `P_CalcHeight`
    uses the `onground` value left by the previous player/tic.
12. **Voodoo dolls**: several start spots for the same player each call `P_SpawnPlayer`; each
    creates a `MT_PLAYER` mobj with `player = p`, and `p.mo` ends as the **last** one
    spawned. Earlier bodies are not driven by `P_PlayerThink` but act as the player
    elsewhere: they pick up items for `p`, pass damage to `p`, trigger player-only lines,
    use `P_SlideMove`, use `p.cmd` in the friction test, change `p.viewheight` in
    `P_ZMovement`, and the walking-frame reset in `P_XYMovement` changes the *real*
    `p.mo`'s state. `G_PlayerReborn` only runs for the first (`PST_REBORN` → `PST_LIVE`).
13. **`P_LoadThings` uses `break`** for a Doom II-only type in a non-commercial game: every
    later THINGS entry is skipped too.
14. **Nightmare respawn** reuses `movecount` as a timer, checks position with the corpse's
    flags/radius, and only draws `[RNG]` when `leveltime & 31 == 0` and the timer is ≥ 420.
15. **Item respawn queue** records any removed non-dropped special including ones with a
    zero `spawnpoint` (e.g. specials not placed by the map); respawning such an entry looks up
    doomednum 0, finds none, and indexes `mobjinfo[NUMMOBJTYPES]` (out of range in the
    original; never happens with standard data). The queue overwrites its oldest entry when
    128 are pending.
16. **`P_SetMobjState` nested changes**: loop continues with the outer `st.nextstate` if
    `tics` is 0 after the action.
17. **Missiles adjust position without relinking** in `P_CheckMissileSpawn`.
18. **Shareware weapon block** only blocks *selection* of plasma/BFG.
19. **`P_SpawnPlayer` does not reset `deltaviewheight`/`viewz`**.

## Verification

- Spawn every thing of E1M1 (UV, single player) and record the RNG index after
  `P_LoadThings`: it must equal 1 (per `P_SpawnMobj`) + 1 (per `tics > 0` map thing). Compare
  with a reference port (e.g. Chocolate Doom) via the `rndindex` after level load.
- Unit test `P_SetMobjState` on a chain with 0-tic states: all actions are called in order
  in one call; on `S_NULL` the thinker function becomes `-1`.
- Unit test thinker ordering: a mobj spawned by a thinker during `P_RunThinkers` executes
  its `P_MobjThinker` in the same tic; a removed thinker is not executed.
- Friction: a mobj with `momx = 10*FRACUNIT` on the floor ends with `FixedMul(10<<16,
  0xE800) = 0x91000` after one tic; with `momx = 0xFFF` it stops.
- Player: holding forward (`forwardmove = 50`) from rest, momx after tic 1 is
  `FixedMul(50*2048, finecosine[a])` then friction-reduced; compare against a reference
  port tic by tic.
- The IWAD demos (ch 13) exercise all of the above; first desync tic usually identifies
  spawn RNG count, friction order or `P_ZMovement` order.
