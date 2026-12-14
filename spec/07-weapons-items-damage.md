# 07 — Player weapons, items, damage and death

Source: `p_pspr.c`, `d_items.c`, `p_inter.c`, plus the three shotgun actions that live in
`p_enemy.c`. Notation follows `00-conventions.md`. **[RNG]** marks each `P_Random()` call, in
the order the calls happen. For `P_Random()-P_Random()`, the left operand is drawn first
(see chapter 06 §0.5; that order is flagged as needing demo confirmation). The RNG cost
of helpers (`P_SpawnMobj` = 1, puff, blood, missile spawn) is listed in chapter 06 §0.4.

---

## 0. Enums and constants

```
weapontype: wp_fist=0, wp_pistol=1, wp_shotgun=2, wp_chaingun=3, wp_missile=4,
            wp_plasma=5, wp_bfg=6, wp_chainsaw=7, wp_supershotgun=8, NUMWEAPONS=9, wp_nochange=10
ammotype:   am_clip=0, am_shell=1, am_cell=2, am_misl=3, NUMAMMO=4, am_noammo=5
powertype:  pw_invulnerability=0, pw_strength=1, pw_invisibility=2, pw_ironfeet=3,
            pw_allmap=4, pw_infrared=5, NUMPOWERS=6
card_t:     it_bluecard=0, it_yellowcard=1, it_redcard=2, it_blueskull=3, it_yellowskull=4, it_redskull=5
psprnum:    ps_weapon=0, ps_flash=1, NUMPSPRITES=2
skill:      sk_baby=0, sk_easy=1, sk_medium=2, sk_hard=3, sk_nightmare=4
gamemode:   shareware, registered, commercial, retail
```

| Constant | Value |
|---|---|
| `LOWERSPEED`, `RAISESPEED` | `6*FRACUNIT` per tic |
| `WEAPONBOTTOM` | `128*FRACUNIT` |
| `WEAPONTOP` | `32*FRACUNIT` |
| `BFGCELLS` | 40 |
| `BONUSADD` | 6 |
| `MAXHEALTH` | 100 |
| `INVULNTICS` | 30*35 = 1050 |
| `INVISTICS` | 60*35 = 2100 |
| `INFRATICS` | 120*35 = 4200 |
| `IRONTICS` | 60*35 = 2100 |
| `MELEERANGE` | `64*FRACUNIT` |
| `MISSILERANGE` | `2048*FRACUNIT` |
| `BASETHRESHOLD` | 100 |
| `maxammo[4]` | `{200, 50, 300, 50}` (clip, shell, cell, misl). This is the initial `player.maxammo`; a backpack doubles it |
| `clipammo[4]` | `{10, 4, 20, 1}` |

### weaponinfo (d_items.c)

`../data/weaponinfo.json` holds the exact state indices. In summary:

| Weapon | Ammo | up / down / ready / atk / flash |
|---|---|---|
| fist | noammo | S_PUNCHUP / S_PUNCHDOWN / S_PUNCH / S_PUNCH1 / S_NULL |
| pistol | clip | S_PISTOLUP / S_PISTOLDOWN / S_PISTOL / S_PISTOL1 / S_PISTOLFLASH |
| shotgun | shell | S_SGUNUP / S_SGUNDOWN / S_SGUN / S_SGUN1 / S_SGUNFLASH1 |
| chaingun | clip | S_CHAINUP / S_CHAINDOWN / S_CHAIN / S_CHAIN1 / S_CHAINFLASH1 |
| missile | misl | S_MISSILEUP / S_MISSILEDOWN / S_MISSILE / S_MISSILE1 / S_MISSILEFLASH1 |
| plasma | cell | S_PLASMAUP / S_PLASMADOWN / S_PLASMA / S_PLASMA1 / S_PLASMAFLASH1 |
| bfg | cell | S_BFGUP / S_BFGDOWN / S_BFG / S_BFG1 / S_BFGFLASH1 |
| chainsaw | noammo | S_SAWUP / S_SAWDOWN / S_SAW / S_SAW1 / S_NULL |
| supershotgun | shell | S_DSGUNUP / S_DSGUNDOWN / S_DSGUN / S_DSGUN1 / S_DSGUNFLASH1 |

---

## 1. The psprite system

Each player has `psprites[2]`: `{state (pointer or null), tics, sx, sy}`. `sx` and `sy` are
fixed-point screen offsets. The renderer draws them (chapter 09), but **`sy` also drives
game timing**: `A_Lower` and `A_Raise` move `sy` and change the weapon when it reaches a
limit. The weapon bob in `A_WeaponReady` writes `sy`, so the bob value (`player.bob`, from
`P_CalcHeight`, chapter 04) affects when a weapon switch completes. It must be exact.

### P_SetPsprite(player, position, stnum)

```
psp := player.psprites[position]
do:
    if stnum == S_NULL:
        psp.state := null
        break
    state := states[stnum]
    psp.state := state
    psp.tics  := state.tics                 // may be 0
    if state.misc1 != 0:                    // never true in the shipped tables (all misc1/misc2 = 0)
        psp.sx := state.misc1 << FRACBITS
        psp.sy := state.misc2 << FRACBITS
    if state.action != null:
        state.action(player, psp)           // psprite actions take (player, psp)
        if psp.state == null: break
    stnum := psp.state.nextstate            // NB: psp.state, which the action may have replaced
while psp.tics == 0
```

**Re-entrancy.** An action may call `P_SetPsprite` on the same psprite, for example
`A_ReFire` → `P_FireWeapon`, or `A_WeaponReady` → the down state. The outer loop then
carries on from the *new* `psp.state` and `psp.tics`. If the new state has nonzero tics,
the outer loop stops there. Implement this with the semantics above: read `psp.state` and
`psp.tics` again after the action. Do not use a local variable.

### P_MovePsprites(player)  — once per tic from P_PlayerThink (chapter 04)

```
for i in 0 .. NUMPSPRITES-1:                 // weapon first, then flash
    psp := player.psprites[i]
    if psp.state != null and psp.tics != -1:
        psp.tics -= 1
        if psp.tics == 0: P_SetPsprite(player, i, psp.state.nextstate)
player.psprites[ps_flash].sx := player.psprites[ps_weapon].sx
player.psprites[ps_flash].sy := player.psprites[ps_weapon].sy
```

`P_PlayerThink` runs, in order:
1. movement and height (`P_CalcHeight` sets `player.bob`);
2. sector specials;
3. weapon-change request from `cmd` (below);
4. use-lines;
5. `P_MovePsprites`;
6. power counters.

A dead player's think (`P_DeathThink`) also calls `P_MovePsprites` (chapter 04).

Weapon-change request, for reference. It is owned by chapter 04 and summarised here. If
`cmd.buttons & BT_SPECIAL`, buttons := 0. If `BT_CHANGE`:
```
newweapon := (buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT
if newweapon == wp_fist and owned[chainsaw] and not (readyweapon == chainsaw and powers[pw_strength]):
    newweapon := wp_chainsaw
if gamemode == commercial and newweapon == wp_shotgun and owned[supershotgun] and readyweapon != supershotgun:
    newweapon := wp_supershotgun
if owned[newweapon] and newweapon != readyweapon:
    if (newweapon != plasma and newweapon != bfg) or gamemode != shareware:
        pendingweapon := newweapon
```

### P_SetupPsprites(player)  — at player spawn (P_SpawnPlayer)

```
for each psprite: state := null
player.pendingweapon := player.readyweapon
P_BringUpWeapon(player)
```

### P_CalcSwing

`P_CalcSwing` computes `swingx/swingy` but nothing uses them. Omit it.

### P_BringUpWeapon(player)

```
if player.pendingweapon == wp_nochange: player.pendingweapon := player.readyweapon
if player.pendingweapon == wp_chainsaw: S_StartSound(player.mo, sfx_sawup)
newstate := weaponinfo[player.pendingweapon].upstate
player.pendingweapon := wp_nochange
player.psprites[ps_weapon].sy := WEAPONBOTTOM          // sx unchanged
P_SetPsprite(player, ps_weapon, newstate)
```

### P_CheckAmmo(player) → bool

```
ammo := weaponinfo[player.readyweapon].ammo
count := (readyweapon == wp_bfg) ? BFGCELLS : (readyweapon == wp_supershotgun) ? 2 : 1
if ammo == am_noammo or player.ammo[ammo] >= count: return true

// out of ammo: choose a replacement (fixed preference order)
if   owned[wp_plasma]       and ammo[am_cell] > 0  and gamemode != shareware:  pending := wp_plasma
elif owned[wp_supershotgun] and ammo[am_shell] > 2 and gamemode == commercial: pending := wp_supershotgun
elif owned[wp_chaingun]     and ammo[am_clip] > 0:                             pending := wp_chaingun
elif owned[wp_shotgun]      and ammo[am_shell] > 0:                            pending := wp_shotgun
elif ammo[am_clip] > 0:                                                        pending := wp_pistol
elif owned[wp_chainsaw]:                                                       pending := wp_chainsaw
elif owned[wp_missile]      and ammo[am_misl] > 0:                             pending := wp_missile
elif owned[wp_bfg]          and ammo[am_cell] > 40 and gamemode != shareware:  pending := wp_bfg
else:                                                                          pending := wp_fist
// (the original wraps this in a do/while(pending == wp_nochange) that never loops)
P_SetPsprite(player, ps_weapon, weaponinfo[player.readyweapon].downstate)
return false
```

- The pistol branch does not check `weaponowned[wp_pistol]`.
- The super shotgun needs `> 2` shells, although it fires with 2.
- The BFG needs `> 40` cells, although it fires with 40.
- The plasma rifle is chosen with any cells at all.
- A pending choice can equal the current weapon. For example, with no cells the BFG
  check fails and the fist is chosen. The weapon still goes down and comes back up.

### P_FireWeapon(player)

```
if not P_CheckAmmo(player): return
P_SetMobjState(player.mo, S_PLAY_ATK1)
P_SetPsprite(player, ps_weapon, weaponinfo[player.readyweapon].atkstate)   // may run an attack now
P_NoiseAlert(player.mo, player.mo)
```

Some attack states have their action on the first frame, so the attack runs inside the
`P_SetPsprite` call, before the noise alert: S_CHAIN1, S_PLASMA1, S_SAW1, S_BFG1
(A_BFGsound) and S_MISSILE1 (A_GunFlash).

### P_DropWeapon(player)

`P_SetPsprite(player, ps_weapon, weaponinfo[player.readyweapon].downstate)`. This is called
from `P_KillMobj`.

---

## 2. Psprite action functions

All take `(player, psp)`.

### A_WeaponReady

```
if player.mo.state == S_PLAY_ATK1 or player.mo.state == S_PLAY_ATK2:
    P_SetMobjState(player.mo, S_PLAY)
if player.readyweapon == wp_chainsaw and psp.state == S_SAW:          // S_SAW only, not S_SAWB
    S_StartSound(player.mo, sfx_sawidl)
if player.pendingweapon != wp_nochange or player.health == 0:
    P_SetPsprite(player, ps_weapon, weaponinfo[player.readyweapon].downstate)
    return
if player.cmd.buttons & BT_ATTACK:
    if not player.attackdown or (readyweapon != wp_missile and readyweapon != wp_bfg):
        player.attackdown := true
        P_FireWeapon(player)
        return
    // else: holding fire with missile or BFG: fall through to bob (no auto-fire)
else:
    player.attackdown := false
angle := (128 * leveltime) & FINEMASK                   // FINEMASK = 8191
psp.sx := FRACUNIT + FixedMul(player.bob, finecosine[angle])
angle &= FINEANGLES/2 - 1                               // 4095
psp.sy := WEAPONTOP + FixedMul(player.bob, finesine[angle])
```

- Ready states last 1 tic for every weapon except the chainsaw. S_SAW and S_SAWB last
  4 tics each, so the chainsaw checks for fire and weapon changes only every 4 tics, and
  hums every 8.
- The `sy` bob is always `>= WEAPONTOP`, because `finesine` is ≥ 0 over [0, 4095].

### A_ReFire

```
if (player.cmd.buttons & BT_ATTACK) and player.pendingweapon == wp_nochange and player.health != 0:
    player.refire += 1
    P_FireWeapon(player)
else:
    player.refire := 0
    P_CheckAmmo(player)
```

`refire` makes the pistol and chaingun inaccurate after the first shot.

### A_CheckReload

`P_CheckAmmo(player)`. This runs on the SSG's S_DSGUN4, so an empty SSG lowers mid-reload.

### A_Lower

```
psp.sy += LOWERSPEED
if psp.sy < WEAPONBOTTOM: return
if player.playerstate == PST_DEAD:
    psp.sy := WEAPONBOTTOM
    return                                    // stays in the down state forever (state loops)
if player.health == 0:
    P_SetPsprite(player, ps_weapon, S_NULL)
    return
player.readyweapon := player.pendingweapon
P_BringUpWeapon(player)
```

### A_Raise

```
psp.sy -= RAISESPEED
if psp.sy > WEAPONTOP: return
psp.sy := WEAPONTOP
P_SetPsprite(player, ps_weapon, weaponinfo[player.readyweapon].readystate)
```

Raising from the bottom takes 16 `A_Raise` calls (128 → 32 in steps of 6, landing
exactly on 32). The first call runs inside `P_BringUpWeapon`'s `P_SetPsprite`, in the same
tic as the last `A_Lower`. The rest run one per tic, because the up states last 1 tic. The
ready state is entered on the 16th call.

Lowering works the same way. The first `A_Lower` runs on entry to the down state. It
starts from the current `sy`, which includes the bob, and the switch happens on the call
where `sy >= 128`.

### A_GunFlash

```
P_SetMobjState(player.mo, S_PLAY_ATK2)
P_SetPsprite(player, ps_flash, weaponinfo[player.readyweapon].flashstate)
```

### A_Light0 / A_Light1 / A_Light2

These set `player.extralight := 0 / 1 / 2`. Extralight is used only by the renderer.
`S_LIGHTDONE` (0 tics, A_Light0) → S_NULL ends a flash.

### A_Punch

```
damage := (P_Random() % 10 + 1) << 1                 // [RNG]  2..20
if player.powers[pw_strength] != 0: damage *= 10      // 20..200
angle := player.mo.angle + ((P_Random() - P_Random()) << 18)     // [RNG][RNG]
slope := P_AimLineAttack(player.mo, angle, MELEERANGE)
P_LineAttack(player.mo, angle, MELEERANGE, slope, damage)
if linetarget != null:                                 // set by P_AimLineAttack only
    S_StartSound(player.mo, sfx_punch)
    player.mo.angle := R_PointToAngle2(player.mo.x, player.mo.y, linetarget.x, linetarget.y)
```

### A_Saw

```
damage := 2 * (P_Random() % 10 + 1)                   // [RNG]  2..20 (berserk does not apply)
angle := player.mo.angle + ((P_Random() - P_Random()) << 18)     // [RNG][RNG]
slope := P_AimLineAttack(player.mo, angle, MELEERANGE + 1)       // +1 fixed unit, so the puff isn't the "melee" puff
P_LineAttack(player.mo, angle, MELEERANGE + 1, slope, damage)
if linetarget == null:
    S_StartSound(player.mo, sfx_sawful)
    return
S_StartSound(player.mo, sfx_sawhit)
angle := R_PointToAngle2(player.mo.x, player.mo.y, linetarget.x, linetarget.y)
// all angle arithmetic is uint32; ANG90/20 = 0x03333333, ANG90/21 = 0x030C30C3
if angle - player.mo.angle > ANG180:
    if angle - player.mo.angle < (uint32)(-(ANG90/20)):     // i.e. < 0xFCCCCCCD
        player.mo.angle := angle + ANG90/21
    else:
        player.mo.angle -= ANG90/20
else:
    if angle - player.mo.angle > ANG90/20:
        player.mo.angle := angle - ANG90/21
    else:
        player.mo.angle += ANG90/20
player.mo.flags |= MF_JUSTATTACKED
```

`MF_JUSTATTACKED` on a player mobj is the **chainsaw lunge**. At the start of the next
`P_PlayerThink` (before movement), the flag is consumed and the command is overridden to
`angleturn = 0`, `forwardmove = 0xC800/512` (= 100), `sidemove = 0` (chapter 04).

`P_SpawnPuff` (chapter 06 §0.4) sets the puff to S_PUFF3 only when
`attackrange == MELEERANGE`. That is why the saw uses `MELEERANGE+1`. The fist's
wall puffs do not spark.

### A_FireMissile

```
player.ammo[weaponinfo[readyweapon].ammo] -= 1
P_SpawnPlayerMissile(player.mo, MT_ROCKET)            // chapter 04/05: autoaim, [RNG] as §0.4
```

### A_FireBFG

```
player.ammo[weaponinfo[readyweapon].ammo] -= BFGCELLS
P_SpawnPlayerMissile(player.mo, MT_BFG)
```

### A_FirePlasma

```
player.ammo[weaponinfo[readyweapon].ammo] -= 1
P_SetPsprite(player, ps_flash, weaponinfo[readyweapon].flashstate + (P_Random() & 1))   // [RNG]
P_SpawnPlayerMissile(player.mo, MT_PLASMA)
```

`P_SpawnPlayerMissile` aims, then spawns. Aiming uses no RNG. The order is: spawn
`lastlook` (1), then `P_CheckMissileSpawn` (1, plus an explosion draw if blocked). There is
no shadow fuzz for player missiles.

### P_BulletSlope(mo)

```
an := mo.angle
bulletslope := P_AimLineAttack(mo, an, 16*64*FRACUNIT)
if linetarget == null:
    an += 1 << 26
    bulletslope := P_AimLineAttack(mo, an, 16*64*FRACUNIT)
    if linetarget == null:
        an -= 2 << 26
        bulletslope := P_AimLineAttack(mo, an, 16*64*FRACUNIT)
```

`bulletslope` is a global. When nothing is found, `P_AimLineAttack` returns 0, so the slope
is 0. The bullet still travels along `mo.angle`, not along `an`.

### P_GunShot(mo, accurate)

```
damage := 5 * (P_Random() % 3 + 1)                    // [RNG]  5,10,15
angle := mo.angle
if not accurate: angle += (P_Random() - P_Random()) << 18     // [RNG][RNG]
P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage)
```

The damage is drawn **before** the spread here. Monster hitscans draw the spread first
(chapter 06).

### A_FirePistol

```
S_StartSound(player.mo, sfx_pistol)
P_SetMobjState(player.mo, S_PLAY_ATK2)
player.ammo[weaponinfo[readyweapon].ammo] -= 1
P_SetPsprite(player, ps_flash, weaponinfo[readyweapon].flashstate)
P_BulletSlope(player.mo)
P_GunShot(player.mo, player.refire == 0)
```

### A_FireShotgun

```
S_StartSound(player.mo, sfx_shotgn)
P_SetMobjState(player.mo, S_PLAY_ATK2)
ammo -= 1
P_SetPsprite(player, ps_flash, flashstate)
P_BulletSlope(player.mo)
repeat 7: P_GunShot(player.mo, false)                 // 7 × (3 draws + line attack draws)
```

### A_FireShotgun2  (super shotgun)

```
S_StartSound(player.mo, sfx_dshtgn)
P_SetMobjState(player.mo, S_PLAY_ATK2)
ammo -= 2
P_SetPsprite(player, ps_flash, flashstate)
P_BulletSlope(player.mo)
repeat 20:
    damage := 5 * (P_Random() % 3 + 1)                             // [RNG]
    angle  := player.mo.angle + ((P_Random() - P_Random()) << 19)  // [RNG][RNG]
    slope  := bulletslope + ((P_Random() - P_Random()) << 5)       // [RNG][RNG] (argument, evaluated before the call)
    P_LineAttack(player.mo, angle, MISSILERANGE, slope, damage)
```

Each pellet makes 5 draws, then the line attack's own draws.

### A_FireCGun

```
S_StartSound(player.mo, sfx_pistol)                   // played even with no ammo
if player.ammo[weaponinfo[readyweapon].ammo] == 0: return
P_SetMobjState(player.mo, S_PLAY_ATK2)
ammo -= 1
P_SetPsprite(player, ps_flash, weaponinfo[readyweapon].flashstate + (psp.state - S_CHAIN1))
        // S_CHAIN1 → S_CHAINFLASH1, S_CHAIN2 → S_CHAINFLASH2
P_BulletSlope(player.mo)
P_GunShot(player.mo, player.refire == 0)
```

### A_BFGsound

`S_StartSound(player.mo, sfx_bfg)`

### A_BFGSpray(mo)  — a *mobj* action, run by the BFG ball's S_BFGLAND3

```
for i in 0 .. 39:
    an := mo.angle - ANG90/2 + (ANG90/40) * i          // ANG90/40 = 0x01999999; uint32
    P_AimLineAttack(mo.target, an, 16*64*FRACUNIT)     // traced FROM THE SHOOTER, not the ball
    if linetarget == null: continue
    P_SpawnMobj(linetarget.x, linetarget.y, linetarget.z + (linetarget.height >> 2), MT_EXTRABFG)   // [RNG]
    damage := 0
    repeat 15: damage += (P_Random() & 7) + 1          // [RNG]×15   15..120
    P_DamageMobj(linetarget, mo.target, mo.target, damage)
```

- `mo.angle` is the ball's flight angle.
- Inflictor and source are both the shooter, so thrust pushes away from the shooter.
- A thing can be hit by several of the 40 rays.
- If the shooter is dead, it is still a valid mobj (player corpses persist), and the
  rays come from the corpse.

### Super shotgun reload actions (in p_enemy.c)

```
A_OpenShotgun2(player, psp):  S_StartSound(player.mo, sfx_dbopn)
A_LoadShotgun2(player, psp):  S_StartSound(player.mo, sfx_dbload)
A_CloseShotgun2(player, psp): S_StartSound(player.mo, sfx_dbcls); A_ReFire(player, psp)
```

Because of the `A_ReFire` inside `A_CloseShotgun2` (S_DSGUN9), a held trigger refires from
S_DSGUN9 and never reaches S_DSGUN10. S_DSGUN10's own `A_ReFire` runs only when the
trigger was released at S_DSGUN9. In that case it calls `P_CheckAmmo` a second time, or
fires if the trigger was pressed again in between.

### Fire timing (informative; derived from states.json)

| Weapon | First attack | Cycle when held |
|---|---|---|
| Fist | entry of S_PUNCH2 (4 tics after S_PUNCH1) | S_PUNCH1..5: 4+4+5+4+5 = 22 |
| Pistol | S_PISTOL2 (after 4) | 4+6+4+5 = 19 |
| Shotgun | S_SGUN2 (after 3) | 3+7+5+5+4+5+5+3+7 = 44 |
| Chaingun | S_CHAIN1 immediately, S_CHAIN2 at +4 | 8 tics / 2 shots (S_CHAIN3 0-tic refire) |
| Rocket | S_MISSILE2 (after 8) | 8+12 = 20 |
| Plasma | S_PLASMA1 immediately | 3 (S_PLASMA2's A_ReFire runs on entry); 20-tic cooldown on release |
| BFG | S_BFG3 (after 20+10) | 20+10+10+20 = 60 |
| Chainsaw | S_SAW1 immediately, S_SAW2 at +4 | 8 / 2 attacks |
| SSG | S_DSGUN2 (after 3) | 3+7+7+7+7+7+7+6 = 51 (refire at S_DSGUN9) |

---

## 3. Giving things (p_inter.c)

### P_GiveAmmo(player, ammo, num) → bool

`num` counts clips; `num == 0` means half a clip.

```
if ammo == am_noammo: return false
if ammo < 0 or ammo > NUMAMMO: I_Error("P_GiveAmmo: bad type %i")     // off by one: NUMAMMO itself passes
if player.ammo[ammo] == player.maxammo[ammo]: return false
if num != 0: num := num * clipammo[ammo]
else:        num := clipammo[ammo] / 2                 // 5, 2, 10, 0 (rockets: 0!)
if gameskill == sk_baby or gameskill == sk_nightmare: num <<= 1
oldammo := player.ammo[ammo]
player.ammo[ammo] += num
if player.ammo[ammo] > player.maxammo[ammo]: player.ammo[ammo] := player.maxammo[ammo]
if oldammo != 0: return true
// was empty: maybe switch weapon
switch ammo:
  am_clip:  if readyweapon == wp_fist:
                pendingweapon := owned[wp_chaingun] ? wp_chaingun : wp_pistol
  am_shell: if readyweapon == wp_fist or readyweapon == wp_pistol:
                if owned[wp_shotgun]: pendingweapon := wp_shotgun
  am_cell:  if readyweapon == wp_fist or readyweapon == wp_pistol:
                if owned[wp_plasma]: pendingweapon := wp_plasma
  am_misl:  if readyweapon == wp_fist:
                if owned[wp_missile]: pendingweapon := wp_missile
return true
```

- Pickup succeeds whenever ammo is below the maximum, even if the amount is clamped.
- With shells, the switch goes to the shotgun, never to the super shotgun.

### P_GiveWeapon(player, weapon, dropped) → bool

```
if netgame and deathmatch != 2 and not dropped:
    // weapons stay in coop and deathmatch 1
    if owned[weapon]: return false
    player.bonuscount += BONUSADD
    owned[weapon] := true
    P_GiveAmmo(player, weaponinfo[weapon].ammo, deathmatch != 0 ? 5 : 2)
    player.pendingweapon := weapon
    if player == players[consoleplayer]: S_StartSound(null, sfx_wpnup)
    return false                     // the item is not removed and the caller adds nothing more
if weaponinfo[weapon].ammo != am_noammo:
    gaveammo := P_GiveAmmo(player, weaponinfo[weapon].ammo, dropped ? 1 : 2)
else:
    gaveammo := false
if owned[weapon]: gaveweapon := false
else:
    gaveweapon := true
    owned[weapon] := true
    player.pendingweapon := weapon
return gaveweapon or gaveammo
```

`dropped` is any nonzero value. The callers pass `special.flags & MF_DROPPED`.

### P_GiveBody(player, num) → bool

```
if player.health >= MAXHEALTH: return false
player.health += num
if player.health > MAXHEALTH: player.health := MAXHEALTH
player.mo.health := player.health
return true
```

### P_GiveArmor(player, armortype) → bool

```
hits := armortype * 100
if player.armorpoints >= hits: return false
player.armortype := armortype
player.armorpoints := hits
return true
```

### P_GiveCard(player, card)

```
if player.cards[card]: return
player.bonuscount := BONUSADD          // assignment, not +=
player.cards[card] := true
```

### P_GivePower(player, power) → bool

```
pw_invulnerability: powers[p] := INVULNTICS; return true
pw_invisibility:    powers[p] := INVISTICS; player.mo.flags |= MF_SHADOW; return true
pw_infrared:        powers[p] := INFRATICS; return true
pw_ironfeet:        powers[p] := IRONTICS; return true
pw_strength:        P_GiveBody(player, 100); powers[p] := 1; return true
other (pw_allmap):  if powers[p] != 0: return false
                    powers[p] := 1; return true
```

Timed powers restart at full duration even if already active. Berserk resets its
fade counter to 1 (it counts up in `P_PlayerThink`).

---

## 4. P_TouchSpecialThing(special, toucher)

It is called from `PIT_CheckThing` (chapter 05) when the moving thing has `MF_PICKUP` and
touches a thing with `MF_SPECIAL`.

```
delta := special.z - toucher.z
if delta > toucher.height or delta < -8*FRACUNIT: return      // out of reach
sound := sfx_itemup
player := toucher.player
if toucher.health <= 0: return              // sliding corpse
switch special.sprite:                      // by SPRITE, not type
  ... (table below) ...
  default: I_Error("P_SpecialThing: Unknown gettable thing")
if special.flags & MF_COUNTITEM: player.itemcount += 1
P_RemoveMobj(special)
player.bonuscount += BONUSADD
if player == players[consoleplayer]: S_StartSound(null, sound)
```

"fail" in the table means `return` at once: no removal, no bonus, no sound.
`player.message` is set to the string with the given ID (English text in chapter 10).

| Sprite (thing) | Action | Fail if | Message | Sound |
|---|---|---|---|---|
| ARM1 (green armor 2018) | `P_GiveArmor(1)` | returns false | GOTARMOR | itemup |
| ARM2 (blue armor 2019) | `P_GiveArmor(2)` | returns false | GOTMEGA | itemup |
| BON1 (health bonus 2014) | `health += 1`, cap 200; `mo.health := health` | – | GOTHTHBONUS | itemup |
| BON2 (armor bonus 2015) | `armorpoints += 1`, cap 200; `if armortype == 0: armortype := 1` | – | GOTARMBONUS | itemup |
| SOUL (soulsphere 2013) | `health += 100`, cap 200; `mo.health := health` | – | GOTSUPER | getpow |
| MEGA (megasphere 83) | `health := 200; mo.health := 200; P_GiveArmor(2)` (result ignored) | `gamemode != commercial` | GOTMSPHERE | getpow |
| BKEY (5) | message only if the card was not owned; `P_GiveCard(bluecard)`; in a netgame `return` (key stays, no sound or bonus beyond GiveCard's) | – | GOTBLUECARD | itemup |
| YKEY (6) | same, yellowcard | – | GOTYELWCARD | itemup |
| RKEY (13) | same, redcard | – | GOTREDCARD | itemup |
| BSKU (40) | same, blueskull | – | GOTBLUESKUL | itemup |
| YSKU (39) | same, yellowskull | – | GOTYELWSKUL | itemup |
| RSKU (38) | same, redskull | – | GOTREDSKULL | itemup |
| STIM (2011) | `P_GiveBody(10)` | returns false | GOTSTIM | itemup |
| MEDI (2012) | `P_GiveBody(25)`; message `GOTMEDINEED` if `health < 25` (tested *after* healing), else `GOTMEDIKIT` | returns false | see left | itemup |
| PINV (2022) | `P_GivePower(pw_invulnerability)` | false | GOTINVUL | getpow |
| PSTR (2023) | `P_GivePower(pw_strength)`; `if readyweapon != wp_fist: pendingweapon := wp_fist` | false (never) | GOTBERSERK | getpow |
| PINS (2024) | `P_GivePower(pw_invisibility)` | false | GOTINVIS | getpow |
| SUIT (2025) | `P_GivePower(pw_ironfeet)` | false | GOTSUIT | getpow |
| PMAP (2026) | `P_GivePower(pw_allmap)` | false (already have) | GOTMAP | getpow |
| PVIS (2045) | `P_GivePower(pw_infrared)` | false | GOTVISOR | getpow |
| CLIP (2007, and zombie drops) | `P_GiveAmmo(am_clip, special.flags & MF_DROPPED ? 0 : 1)` | false | GOTCLIP | itemup |
| AMMO (box of bullets 2048) | `P_GiveAmmo(am_clip, 5)` | false | GOTCLIPBOX | itemup |
| ROCK (2010) | `P_GiveAmmo(am_misl, 1)` | false | GOTROCKET | itemup |
| BROK (2046) | `P_GiveAmmo(am_misl, 5)` | false | GOTROCKBOX | itemup |
| CELL (2047) | `P_GiveAmmo(am_cell, 1)` | false | GOTCELL | itemup |
| CELP (17) | `P_GiveAmmo(am_cell, 5)` | false | GOTCELLBOX | itemup |
| SHEL (2008) | `P_GiveAmmo(am_shell, 1)` | false | GOTSHELLS | itemup |
| SBOX (2049) | `P_GiveAmmo(am_shell, 5)` | false | GOTSHELLBOX | itemup |
| BPAK (8) | if no backpack yet: every `maxammo[i] *= 2` and `backpack := true`. Then `P_GiveAmmo(i, 1)` for i = 0..3 in order (results ignored) | never | GOTBACKPACK | itemup |
| BFUG (2006) | `P_GiveWeapon(wp_bfg, false)` | false | GOTBFG9000 | wpnup |
| MGUN (2002) | `P_GiveWeapon(wp_chaingun, flags & MF_DROPPED)` | false | GOTCHAINGUN | wpnup |
| CSAW (2005) | `P_GiveWeapon(wp_chainsaw, false)` | false | GOTCHAINSAW | wpnup |
| LAUN (2003) | `P_GiveWeapon(wp_missile, false)` | false | GOTLAUNCHER | wpnup |
| PLAS (2004) | `P_GiveWeapon(wp_plasma, false)` | false | GOTPLASMA | wpnup |
| SHOT (2001) | `P_GiveWeapon(wp_shotgun, flags & MF_DROPPED)` | false | GOTSHOTGUN | wpnup |
| SGN2 (82) | `P_GiveWeapon(wp_supershotgun, flags & MF_DROPPED)` | false | GOTSHOTGUN2 | wpnup |

Message strings (`d_englsh.h`):

| ID | Text |
|---|---|
| GOTARMOR | "Picked up the armor." |
| GOTMEGA | "Picked up the MegaArmor!" |
| GOTHTHBONUS | "Picked up a health bonus." |
| GOTARMBONUS | "Picked up an armor bonus." |
| GOTSTIM | "Picked up a stimpack." |
| GOTMEDINEED | "Picked up a medikit that you REALLY need!" |
| GOTMEDIKIT | "Picked up a medikit." |
| GOTSUPER | "Supercharge!" |
| GOTBLUECARD | "Picked up a blue keycard." |
| GOTYELWCARD | "Picked up a yellow keycard." |
| GOTREDCARD | "Picked up a red keycard." |
| GOTBLUESKUL | "Picked up a blue skull key." |
| GOTYELWSKUL | "Picked up a yellow skull key." |
| GOTREDSKULL | "Picked up a red skull key." |
| GOTINVUL | "Invulnerability!" |
| GOTBERSERK | "Berserk!" |
| GOTINVIS | "Partial Invisibility" |
| GOTSUIT | "Radiation Shielding Suit" |
| GOTMAP | "Computer Area Map" |
| GOTVISOR | "Light Amplification Visor" |
| GOTMSPHERE | "MegaSphere!" |
| GOTCLIP | "Picked up a clip." |
| GOTCLIPBOX | "Picked up a box of bullets." |
| GOTROCKET | "Picked up a rocket." |
| GOTROCKBOX | "Picked up a box of rockets." |
| GOTCELL | "Picked up an energy cell." |
| GOTCELLBOX | "Picked up an energy cell pack." |
| GOTSHELLS | "Picked up 4 shotgun shells." |
| GOTSHELLBOX | "Picked up a box of shotgun shells." |
| GOTBACKPACK | "Picked up a backpack full of ammo!" |
| GOTBFG9000 | "You got the BFG9000!  Oh, yes." (two spaces) |
| GOTCHAINGUN | "You got the chaingun!" |
| GOTCHAINSAW | "A chainsaw!  Find some meat!" |
| GOTLAUNCHER | "You got the rocket launcher!" |
| GOTPLASMA | "You got the plasma gun!" |
| GOTSHOTGUN | "You got the shotgun!" |
| GOTSHOTGUN2 | "You got the super shotgun!" |

Resulting amounts are doubled on baby and nightmare:

| Item | Normal | Notes |
|---|---|---|
| clip | 10 | dropped: 5 |
| box of bullets | 50 | |
| shells | 4 | |
| box of shells | 20 | |
| rocket | 1 | |
| box of rockets | 5 | |
| cell | 20 | |
| cell pack | 100 | |
| backpack | 10 / 4 / 20 / 1 | |
| placed weapon (SP or dm 2) | 2 clips | shotgun 8, chaingun 20, launcher 2, plasma/BFG 40, SSG 8 |
| dropped weapon | 1 clip | shotgun 4, chaingun 10 |
| coop / dm 1 placed weapon | 2 clips / 5 clips | the weapon stays |

`P_RemoveMobj` of a special (non-dropped, not invulnerability or invisibility) puts it
in the item-respawn queue (chapter 04). Only `deathmatch == 2` uses that queue.

---

## 5. P_KillMobj(source, target)

```
target.flags &= ~(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY)
if target.type != MT_SKULL: target.flags &= ~MF_NOGRAVITY
target.flags |= MF_CORPSE | MF_DROPOFF
target.height >>= 2

if source != null and source.player != null:
    if target.flags & MF_COUNTKILL: source.player.killcount += 1
    if target.player != null: source.player.frags[index(target.player)] += 1   // includes suicide
elif not netgame and (target.flags & MF_COUNTKILL):
    players[0].killcount += 1          // monster killed by a monster, barrel, crusher… (single player)

if target.player != null:
    if source == null: target.player.frags[index(target.player)] += 1       // environment death
    target.flags &= ~MF_SOLID
    target.player.playerstate := PST_DEAD
    P_DropWeapon(target.player)        // P_SetPsprite → down state; A_Lower runs at once (+6 sy)
    if target.player == players[consoleplayer] and automapactive: AM_Stop()

if target.health < -target.info.spawnhealth and target.info.xdeathstate != S_NULL:
    P_SetMobjState(target, target.info.xdeathstate)
else:
    P_SetMobjState(target, target.info.deathstate)
target.tics -= P_Random() & 3                       // [RNG]
if target.tics < 1: target.tics := 1

switch target.type:
  MT_WOLFSS, MT_POSSESSED: item := MT_CLIP
  MT_SHOTGUY:              item := MT_SHOTGUN
  MT_CHAINGUY:             item := MT_CHAINGUN
  default: return
mo := P_SpawnMobj(target.x, target.y, ONFLOORZ, item)   // [RNG]
mo.flags |= MF_DROPPED
```

- `frags` is indexed by the *victim's* player number. A player killed by their own rocket
  gets `frags[self] += 1`. The scoreboard subtracts self-frags (chapter 10).
- In a netgame, monster kills by non-players are not credited to anyone.
- `P_SetMobjState` runs the first death state's action at once, before the tics RNG.
  In the shipped tables this happens for MT_SPIDER and MT_BABY (`A_Scream`, no RNG) and
  for MT_BOSSBRAIN (`A_BrainScream`, 260 draws). The random tic reduction would also turn
  a `-1` (infinite) state into 1, but no shipped first death state has `tics == -1`.
- The drop is spawned at `ONFLOORZ` with no momentum.

---

## 6. P_DamageMobj(target, inflictor, source, damage)

`inflictor` is what hit (a missile or a monster for melee; may be null for slime or
crushers). `source` is who gets blamed and targeted (may be null).

```
if not (target.flags & MF_SHOOTABLE): return
if target.health <= 0: return
if target.flags & MF_SKULLFLY:
    target.momx := target.momy := target.momz := 0      // flag itself stays set

player := target.player
if player != null and gameskill == sk_baby: damage >>= 1      // arithmetic shift

// thrust
if inflictor != null and not (target.flags & MF_NOCLIP)
   and (source == null or source.player == null or source.player.readyweapon != wp_chainsaw):
    ang := R_PointToAngle2(inflictor.x, inflictor.y, target.x, target.y)
    thrust := damage * (FRACUNIT >> 3) * 100 / target.info.mass      // int32, left to right, WRAPS
    if damage < 40 and damage > target.health
       and target.z - inflictor.z > 64*FRACUNIT
       and (P_Random() & 1):                                          // [RNG] only if the 3 tests pass
        ang += ANG180
        thrust *= 4
    ang >>= ANGLETOFINESHIFT
    target.momx += FixedMul(thrust, finecosine[ang])
    target.momy += FixedMul(thrust, finesine[ang])

// player specific
if player != null:
    if target.subsector.sector.special == 11 and damage >= target.health:
        damage := target.health - 1                         // E1M8 exit sector: can't die
    if damage < 1000 and ((player.cheats & CF_GODMODE) or player.powers[pw_invulnerability]):
        return
    if player.armortype != 0:
        saved := (player.armortype == 1) ? damage / 3 : damage / 2
        if player.armorpoints <= saved:
            saved := player.armorpoints
            player.armortype := 0
        player.armorpoints -= saved
        damage -= saved
    player.health -= damage
    if player.health < 0: player.health := 0
    player.attacker := source
    player.damagecount += damage
    if player.damagecount > 100: player.damagecount := 100
    // I_Tactile(...) — no effect

target.health -= damage                                     // may go far negative (gibbing test)
if target.health <= 0:
    P_KillMobj(source, target)
    return

if P_Random() < target.info.painchance and not (target.flags & MF_SKULLFLY):   // [RNG] always drawn
    target.flags |= MF_JUSTHIT
    P_SetMobjState(target, target.info.painstate)

target.reactiontime := 0

if (target.threshold == 0 or target.type == MT_VILE)
   and source != null and source != target and source.type != MT_VILE:
    target.target := source
    target.threshold := BASETHRESHOLD
    if target.state == states[target.info.spawnstate] and target.info.seestate != S_NULL:
        P_SetMobjState(target, target.info.seestate)
```

Details that affect sync:
- **Thrust formula.** Compute `((damage * 8192) * 100) / mass` in int32 with wraparound,
  then truncating division. It overflows when `damage ≥ 2622`. Telefrag and stuck-skull
  kills use 10000, which gives `8192000000 mod 2^32 → -397934592` before the division.
  Keep this. `mass` 10000000 (Keen, Icon) gives near-zero thrust.
- **The "fall forward" push** (`ang += ANG180; thrust *= 4`) draws its RNG only when
  `damage < 40`, `damage > target.health` and the target is more than 64 units above the
  inflictor. `&&` short-circuits in that order.
- **The chainsaw exemption** checks the source player's *current* `readyweapon` at the
  moment of damage. If the player switched to the chainsaw while a rocket was in flight,
  that rocket gives no thrust.
- **The pain [RNG]** is drawn for every surviving damage event, including players and
  skull-flying souls. A painchance of 256 (lost soul, Keen) always passes the comparison,
  but `MF_SKULLFLY` still blocks pain.
- **`reactiontime := 0`** is applied to players too. Teleport freezes the player by
  setting reactiontime 18 (chapter 08), so being hurt cancels the freeze.
- **The target-switch spawnstate test** compares against the *first* spawn state only. A
  monster idling in its second look frame (e.g. S_POSS_STND2) does not jump to its
  seestate. It still gets the target and wakes on its next `A_Look`.
- Barrels and other shootable non-monsters also get `target := source`. That is how a
  barrel credits its explosion (`A_Explode` uses `target` as the source).
- Player health (`player.health`, clamped at 0) and mobj health (`mo.health`, unclamped)
  diverge on death. `A_PlayerScream` and the xdeath test read `mo.health`.
- God mode and invulnerability return *after* thrust has been applied, so invulnerable
  players are still pushed.

---

## 7. Quirks to preserve

1. **`P_CheckAmmo` thresholds**: SSG auto-select needs `> 2` shells and BFG `> 40` cells.
   The pistol is selected without an ownership check. The plasma rifle is selected for
   any cells, but never in shareware.
2. **The chaingun plays `sfx_pistol` even with no ammo**, before the ammo check.
3. **`A_CloseShotgun2` calls `A_ReFire`**, so the SSG refires one state early, and
   S_DSGUN10's refire runs only after release.
4. **The BFG spray is traced from the shooter's position** using the ball's angle.
5. **The weapon bob writes `sy`**, so the time to lower a weapon depends on `player.bob`
   and `leveltime`.
6. **The chainsaw ready state lasts 4 tics.** Fire and switch input is polled only on
   entry to S_SAW and S_SAWB.
7. **Chainsaw lunge** comes from `MF_JUSTATTACKED` on the player's mobj.
8. **Missile and BFG don't auto-repeat from the ready state while the trigger is held**,
   but `A_ReFire` refires them.
9. **`P_GiveAmmo` with `num == 0` for rockets gives 0.** It is never used. The bounds check
   is off by one.
10. **The medikit "REALLY need" message never appears**, because it tests health after
    healing.
11. **Keys in netgames** are not removed, play no pickup sound and add no extra bonus.
    `P_GiveCard` sets `bonuscount = 6` only the first time.
12. **Coop/dm1 weapon pickup** returns false (the weapon stays) but still gives ammo,
    bonus and sound. A second pickup by the same player gives nothing.
13. **Megasphere** is ignored outside commercial (Doom II) mode. Doom 1 IWADs have no
    megaspheres, but a PWAD could place one.
14. **Damage thrust overflow** for damage ≥ 2622. Thrust uses `info.mass`.
15. **Invulnerability doesn't stop thrust or the vile launch.** Damage ≥ 1000
    (telefrag) kills even god mode.
16. **`P_KillMobj` credits players[0]** for monster-on-monster kills in single player.
17. **The berserk fist damage** multiplier (×10) applies to the fist only, not the chainsaw.
18. **The fall-forward push** RNG is conditional, as described above.

---

## 8. Verification

- **Unit, RNG stub:**
  - `A_FireShotgun2` (no linetarget, empty map) consumes exactly `20 × 5` = 100 draws plus
    the puffs' draws (4 each when a wall is hit).
  - `P_GunShot(accurate)` draws 1 plus the line attack's draws; the inaccurate version
    draws 3 plus those.
  - `A_BFGSpray` with one target in all rays draws `40 × 16` = 640 plus the damage draws.
- **Ammo tables:** for each skill, check every pickup against the amounts table in §4.
  Check the clamp to `maxammo` and the backpack doubling (once only).
- **Weapon switching:**
  - Run out of ammo with every combination of owned weapons and gamemode, and compare
    with the `P_CheckAmmo` order.
  - Pick up ammo at 0 while holding the fist or pistol and check the auto-switch.
- **Timing:** the switch takes `ceil((128 − sy₀)/6)` `A_Lower` calls, then 16 `A_Raise`
  calls. The first call of each sequence happens in the tic the state is entered (see
  A_Raise). Check this against the bob-dependent `sy₀`.
- **Damage:**
  - Armor type 1 absorbs `damage/3` and type 2 absorbs `damage/2` (integer). Armor runs
    out exactly when `armorpoints <= saved`.
  - Baby-skill halving happens before armor and thrust.
  - Sector-11 clamp.
- **Demos:** DOOM.WAD DEMO1–3 cover pistol, shotgun, chaingun and rocket fire, pickups and
  barrels. DOOM2.WAD demos cover the SSG. Log `P_Random` index at each `P_DamageMobj`
  entry and exit to find desyncs quickly.
