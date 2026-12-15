# 17 — Override: SUPERHOT (time moves when you move)

This chapter changes the game. Where it differs from chapters 01–16, **this chapter wins**;
everything it does not mention stays as specified there. It always applies (no option).

## 17.1 World tics and frozen tics

In `P_Ticker` (chapter 04), after the `paused` and menu checks and **before** the
`P_PlayerThink` loop, decide whether the world moves in this tic:

```
world := (leveltime & 7) == 0                    // leveltime before this tic's increment
for i in 0..3: if playeringame[i]:
    p := players[i]
    if p.playerstate != PST_LIVE: world := true
    c := p.cmd                                   // as delivered for this tic, before P_PlayerThink changes it
    if c.forwardmove != 0 or c.sidemove != 0: world := true
    if (c.buttons & BT_SPECIAL) == 0 and (c.buttons & (BT_ATTACK | BT_USE | BT_CHANGE)) != 0: world := true
```

Turning alone does not move time. A player standing still sees the world run at 1/8 speed.

Then:

```
for i in 0..3: if playeringame[i]: P_PlayerThink(players[i])      // always
if world:
    P_RunThinkers(); P_UpdateSpecials(); P_RespawnSpecials()      // as chapter 04
else:
    frozen P_RunThinkers (17.2)                                   // the other two are skipped
leveltime += 1                                                    // always
```

## 17.2 The frozen thinker walk

Same walk as `P_RunThinkers`, in the same order, and removed thinkers are unlinked and freed
as usual. A thinker's function is called only if it is `P_MobjThinker` **and** the mobj's
`player` is not null. So players (and voodoo dolls) keep moving and animating, while monsters,
missiles, puffs, items, doors, lifts, lights, scrolling walls, animated textures, button timers
and item respawns stand still. A frozen thinker's `tics` do not count down.

Weapon sprites, power timers, damage floors, `damagecount` and `bonuscount` belong to
`P_PlayerThink` and run every tic. Status bar, sound and rendering are unchanged.

## 17.3 Verification

- A player who sends empty commands: monsters' `tics` change only in tics whose
  `leveltime & 7` was 0 before the increment.
- A rocket fired by a player who then stands still hangs in the air and moves every 8th tic.
