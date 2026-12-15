# 17 — Override: NECROMANCER (the dead rise and fight for you)

This chapter changes the game. Where it differs from chapters 01–16, **this chapter wins**;
everything it does not mention stays as specified there. It always applies (no option).

Dead monsters rise after a while as **thralls**: they hunt other monsters and cannot hurt
players.

## 17.1 The thrall flag

`MF_THRALL = 0x10000000`, a new bit in `mobj.flags` (hashed like every other flag). "X is a
thrall" means `X.flags & MF_THRALL != 0`. A thrall keeps the bit when it dies. An arch-vile that
raises a corpse sets `flags := info.flags` (chapter 06), so that monster is hostile again.

## 17.2 Rising

`P_KillMobj` (chapter 07) sets `target.movecount := 0` as its first action, for every target.

In `P_MobjThinker` (chapter 04), the branch for `tics == -1` starts with this, before the
nightmare respawn test:

```
if (mo.flags & MF_CORPSE) and not (mo.flags & MF_THRALL)
   and mo.info.raisestate != S_NULL and mo.height != 0:
    mo.movecount += 1
    if mo.movecount < 175: return
    if leveltime & 15: return
    mo.height <<= 2
    ok := P_CheckPosition(mo, mo.x, mo.y)
    mo.height >>= 2
    if not ok: return                                  // tried again later
    S_StartSound(mo, sfx_slop)
    P_SetMobjState(mo, mo.info.raisestate)
    mo.height <<= 2
    mo.flags := (mo.info.flags & ~MF_COUNTKILL) | MF_THRALL
    mo.health := mo.info.spawnhealth
    mo.target := NULL
    mo.threshold := 0
    mo.movecount := 0
    return
```

When the first condition is false, the chapter 04 branch runs as before. When it is true, the
nightmare respawn code is never reached for that corpse.

## 17.3 Whom a thrall hunts

`P_LookForPlayers(actor, allaround)` (chapter 06) starts with:

```
if actor is a thrall:
    best := NULL; bestdist := 1024*FRACUNIT
    for each thinker th in list order with function P_MobjThinker:
        if th == actor or th.health <= 0: continue
        if not (th.flags & MF_SHOOTABLE) or not (th.flags & MF_COUNTKILL): continue
        if th is a thrall: continue
        dist := P_AproxDistance(th.x - actor.x, th.y - actor.y)
        if dist >= bestdist: continue
        if not P_CheckSight(actor, th): continue
        best := th; bestdist := dist
    if best == NULL: return false
    actor.target := best
    return true                                        // lastlook is not touched
```

`A_Look`: a thrall ignores the sector's sound target (act as if `soundtarget` were NULL), so it
goes straight to `P_LookForPlayers`. Ordinary monsters still look only for players; they turn on
a thrall when it hurts them, by the normal rules.

## 17.4 Damage

In `P_DamageMobj` (chapter 07), right after the `target.health <= 0` test:

```
if source != NULL and source is a thrall and (target.player != NULL or target is a thrall): return
```

In the retaliation step at its end (`target.target := source` …), add the condition
`not (target is a thrall and (source.player != NULL or source is a thrall))`. Pain chance and
pain state are unchanged. Players can hurt and kill thralls.

In `PIT_CheckThing` (chapter 05), the same-species missile rule applies only if the shooter
(`tmthing.target`) and `thing` are both thralls or both not thralls. Otherwise the missile goes on
to the normal damage code.

## 17.5 Death and other special cases

- `P_KillMobj`: a thrall drops no item (return before the drop step). Without `MF_COUNTKILL` it
  does not count as a kill.
- A dead thrall does not rise again (17.2 excludes it).
- `A_BossDeath`: return at once if the dying `mo` is a thrall. In the scan for other living bosses
  of the same type, skip thralls.
- `A_PainShootSkull`: if `actor` is a thrall, set `MF_THRALL` on the new skull after the
  `P_TryMove` test has succeeded and before its `target` is set.

## 17.6 Look

A thrall, alive or dead, is drawn at full brightness, as if its frame had `FF_FULLBRIGHT`
(chapter 09, sprite projection). Fuzz and a fixed colormap still come first.

## 17.7 Verification

- Kill a zombieman: at the earliest 175 tics after its death frame ends it stands up, its kill
  stays counted once, and it walks towards the nearest visible monster.
- A thrall's shots pass no damage to the player; shooting it makes it flinch but not turn on you.
