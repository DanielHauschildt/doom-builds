# 16 — Game versions (`gameversion`)

The reference port (Chocolate Doom) emulates one of several DOS executables. The choice is
the global `gameversion`, fixed once at startup. Many routines then branch on it. This
chapter covers four things: how the version is chosen, every place it changes behaviour,
the exact rules for each branch that affects game state, and two related confirmed findings
(stair `crush`, `numspechit`). Where this chapter and chapters 01–12 disagree, **this
chapter and chapter 13 win**. The list in §16.8 names each wrong passage.

Terms used below: **sync** means the branch changes game state, so it shows up in the
chapter 14 hash or in what a demo does. **UI** means display, sound or menus only.

---

## 16.1 The enums (order matters)

Comparisons such as `gameversion >= exe_ultimate` use the **numeric order** below.

| value | `gameversion` | executable | `-gameversion` arg |
|---|---|---|---|
| 0 | `exe_doom_1_2` | Doom v1.2 (shareware/registered) | `1.2` |
| 1 | `exe_doom_1_5` | Doom v1.5 | `1.5` |
| 2 | `exe_doom_1_666` | Doom / Doom II v1.666 | `1.666` |
| 3 | `exe_doom_1_7` | v1.7/1.7a | `1.7` |
| 4 | `exe_doom_1_8` | v1.8 | `1.8` |
| 5 | `exe_doom_1_9` | v1.9 (registered Doom, Doom II) | `1.9` |
| 6 | `exe_hacx` | Hacx | `hacx` |
| 7 | `exe_ultimate` | The Ultimate Doom | `ultimate` |
| 8 | `exe_final` | Final Doom (first exe) | `final` |
| 9 | `exe_final2` | Final Doom (id Anthology exe) | `final2` |
| 10 | `exe_chex` | Chex Quest | `chex` |

Because of this order:
- `exe_hacx` counts as "≥ 1.5, > 1.2, < ultimate". Hacx gets **none** of the Ultimate
  behaviours.
- `exe_final`, `exe_final2` and `exe_chex` all count as "≥ ultimate".
- There is no version between 1.2 and 1.5. So `< exe_doom_1_5`, `<= exe_doom_1_2` and
  `== exe_doom_1_2` all select the same version.

Shorthand used in this chapter:
- `V12 := (gameversion == exe_doom_1_2)`
- `ULT := (gameversion >= exe_ultimate)`, which covers ultimate, final, final2 and chex.

`gamemission` values: `doom`=0, `doom2`=1, `pack_tnt`=2, `pack_plut`=3, `pack_chex`=4,
`pack_hacx`=5 (others are not Doom). `logical_gamemission` is `doom` for `pack_chex`,
`doom2` for `pack_hacx`, and `gamemission` otherwise.
`gamemode` values: `shareware`=0, `registered`=1, `commercial`=2, `retail`=3, `indetermined`=4.

---

## 16.2 Choosing the version

Startup order in `D_DoomMain`, with only the relevant steps:

1. `D_FindIWAD` finds the IWAD and sets `gamemission` from its **file name**.
2. The IWAD is added. PWADs from `-file` are **not** loaded yet.
3. `D_IdentifyVersion` sets `gamemode` (and may set `gamemission`).
4. `InitGameVersion` sets `gameversion`.
5. `gamevariant` is detected (`freedoom` when the IWAD has a `FREEDOOM` lump and no
   `FREEDM` lump). `LoadIwadDeh` then applies the IWAD's DEHACKED lump (chapter 15) and the
   version-specific patches (§16.4, rows D1–D3).
6. Later: PWADs are loaded, then `D_SetGameDescription`. That function only builds the
   title string (for example "Freedoom: Phase 1") and has **no effect on the version**.

### 16.2.1 `gamemission` from the file name (`IdentifyIWADByName`)

The base name of the `-iwad` path is compared case-insensitively against this table, in
order. The first match wins.

| name | mission | (mode hint, unused for Doom) |
|---|---|---|
| doom2.wad | doom2 | commercial |
| plutonia.wad | pack_plut | commercial |
| tnt.wad | pack_tnt | commercial |
| doom.wad | doom | retail |
| doom1.wad | doom | shareware |
| doom2f.wad | doom2 | commercial |
| chex.wad | pack_chex | retail |
| hacx.wad | pack_hacx | commercial |
| **freedoom2.wad** | **doom2** | commercial |
| **freedoom1.wad** | **doom** | retail |
| freedm.wad | doom2 | commercial |

If no name matches, `gamemission := none`.

### 16.2.2 `D_IdentifyVersion` (sets `gamemode`)

```
if gamemission == none:                         // unknown file name: look at the content
    for each lump in directory order:
        if name == "MAP01": gamemission := doom2; break
        if name == "E1M1":  gamemission := doom;  break
    if still none: fatal "Unknown or invalid IWAD file."
if logical_gamemission == doom:
    if   W_CheckNumForName("E4M1") > 0: gamemode := retail      // NB: "> 0", not ">= 0"
    elif W_CheckNumForName("E3M1") > 0: gamemode := registered
    else:                               gamemode := shareware
else:
    gamemode := commercial
    if -pack <doom2|tnt|plutonia> given: gamemission := that pack
```

### 16.2.3 `InitGameVersion` (sets `gameversion`)

```
if -gameversion <arg> given:
    gameversion := row of §16.1 whose arg matches exactly (case-sensitive)
    no match: print the list, fatal "Unknown game version '<arg>'"
else:
    if   gamemission == pack_chex: gameversion := exe_chex
    elif gamemission == pack_hacx: gameversion := exe_hacx
    elif gamemode in {shareware, registered}
         or (gamemode == commercial and gamemission == doom2):
        gameversion := exe_doom_1_9
        for i in 1, 2, 3:                                  // lumps "demo1".."demo3" only
            if W_CheckNumForName("demo<i>") > 0:           // "> 0"
                v := first byte of that lump
                if   v in 0..4: gameversion := exe_doom_1_2; break
                elif v == 106:  gameversion := exe_doom_1_666; break
                elif v == 107:  gameversion := exe_doom_1_7;  break
                elif v == 108:  gameversion := exe_doom_1_8;  break
                elif v == 109:  gameversion := exe_doom_1_9;  break
                // any other byte (105, 110, 111, ...): try the next demo lump
    elif gamemode == retail:      gameversion := exe_ultimate     // no demo scan
    elif gamemode == commercial:  gameversion := exe_final        // tnt / plutonia (or -pack)

// adjustments, applied after either path:
if gameversion <= exe_doom_1_2 and deathmatch == 2: deathmatch := 1   // no altdeath before v1.4
if gameversion < exe_ultimate and gamemode == retail: gamemode := registered
if gameversion < exe_final and gamemode == commercial
   and gamemission in {pack_tnt, pack_plut}: gamemission := doom2
```

**What does and does not influence the choice:**
- Only the **IWAD's own** `DEMO1`..`DEMO3` lumps are read, and only for shareware,
  registered and Doom II IWADs. PWADs are loaded later and are never consulted. `DEMO4` is
  never consulted.
- **The demo being played does not change `gameversion`.** `G_DoPlayDemo` only checks the
  version byte (§16.5.18). A mismatch is a fatal error, not a switch.
- `-gameversion` overrides everything, including a retail or Final Doom IWAD.
  Example: `-gameversion 1.9` with a retail IWAD demotes `gamemode` to `registered`.
- `-pack tnt` or `-pack plutonia` on a Doom II IWAD gives `exe_final`.

### 16.2.4 Results for the Freedoom IWADs (verified against the 0.13 files)

| IWAD | mission (by name) | `E4M1` / `E3M1` / `MAP01` | gamemode | demo bytes | **gameversion** |
|---|---|---|---|---|---|
| `freedoom1.wad` | doom | E4M1 at index 297 | **retail** | DEMO1–4: 109 (not read) | **`exe_ultimate`** |
| `freedoom2.wad` | doom2 | MAP01 at index 0 | **commercial** | DEMO1: 109 | **`exe_doom_1_9`** |

Both have `gamevariant = freedoom` and get their DEHACKED lump applied. Chocolate prints
"Emulating the behavior of the 'Ultimate Doom' executable." for freedoom1 and "... 'Doom 1.9'
..." for freedoom2. If the files are renamed, the content scan gives the same result:
freedoom1 meets `E1M1` before any `MAP01`, and freedoom2's first lump is `MAP01`.

A conforming engine must default to the same choices. It should also accept
`-gameversion <arg>` with the §16.1 values. The recommended minimum is to support
`exe_doom_1_9` and `exe_ultimate` exactly (this covers all Freedoom demos), and to keep
every other version's branches as specified below.

---

## 16.3 Version predicates per Freedoom IWAD

| predicate | freedoom1 (ultimate) | freedoom2 (1.9) |
|---|---|---|
| `V12` | false | false |
| `gameversion >= exe_doom_1_5` | true | true |
| `ULT` | **true** | **false** |
| `gameversion == exe_final` | false | false |
| `gameversion == exe_chex` | false | false |

So among the sync rules, the only ones that differ between the two Freedoom IWADs are
these:
- the lost-soul floor bounce (§16.5.1);
- `G_InitNew`'s episode handling (§16.5.17);
- the attract-loop length (§16.5.19).

`A_BossDeath` (§16.5.2) is the Ultimate version for freedoom1. It is unused for freedoom2,
which is commercial.

---

## 16.4 Every version-dependent branch

Columns: **ID**; **file:function**; **condition (true side)**; **true side → else side**;
**Sync?**. IDs that start with "S" have exact rules in §16.5.

### Game logic

| ID | file:function | condition | behaviour (true → else) | Sync? |
|---|---|---|---|---|
| S1 | p_mobj.c:P_ZMovement | `ULT` | lost soul hitting the floor reverses `momz` **before** the landing code (real bounce) → reverses it **after** `momz` was zeroed (no bounce when falling; reverses an upward `momz`) | **yes** |
| S2 | p_enemy.c:CheckBossEnd (A_BossDeath, non-commercial only) | `ULT` | per-episode boss types (E1 baron, E2 cyber, E3 spider, E4M6 cyber, E4M8 spider) → any boss on map 8, but a baron only in episode 1 | **yes** |
| S3 | p_enemy.c:P_CheckMeleeRange | `< 1.5` | range `MELEERANGE` → `MELEERANGE − 20·FRACUNIT + target.info.radius` | **yes** |
| S4 | p_enemy.c:A_Chase | `> 1.2` | threshold reset to 0 when the target is gone or dead, else decrement → always decrement | **yes** |
| S5 | p_enemy.c:A_SargAttack | `>= 1.5` | require `P_CheckMeleeRange` → no range check | **yes** |
| S6 | p_enemy.c:A_SargAttack | `V12` | `P_LineAttack(actor, actor.angle, MELEERANGE, 0, damage)` → `P_DamageMobj(target, actor, actor, damage)` | **yes** |
| S7 | p_inter.c:P_DamageMobj | `< 1.5` | a monster can retarget itself (`source == target` allowed) → not allowed | **yes** |
| S8 | p_inter.c:P_KillMobj | `== exe_chex` | no item drop at all → normal drop | **yes** |
| S9 | p_map.c:PIT_ChangeSector | `> 1.2` | crushed corpse loses `MF_SOLID` → keeps it | **yes** |
| S10 | p_sight.c:P_CheckSight | `V12` | blockmap line walk (`P_PathTraverse` + `PTR_SightTraverse`) → BSP walk | **yes** |
| S11 | p_spec.c:P_FindNextHighestFloor | `< 1.5` | no higher neighbour → return 0 (instead of `currentheight`) | **yes** |
| S12 | p_spec.c:P_CrossSpecialLine | `V12` | specials > 98 except 104 ignored; missiles not filtered → v1.5+ missile filter | **yes** |
| S13 | p_spec.c:P_SpawnSpecials | `> 1.2` | sector type 17 spawns a fire flicker → nothing (special stays 17) | **yes** |
| S14 | p_floor.c:EV_DoFloor turboLower | `V12` | always `+8` → `+8` only if HFS ≠ floor | **yes** |
| S15 | p_floor.c:EV_DoFloor lowerAndChange | `< 1.5` | first two-sided neighbour supplies texture and special → only a neighbour whose floor == dest | **yes** |
| S16 | p_plats.c:T_PlatRaise | `> 1.2` | raiseToNearestAndChange removed at the top → stays active forever | **yes** |
| S17 | g_game.c:G_InitNew | `ULT` | episode 0 → 4, no other clamp → clamp episode to 1..3 | **yes** (which map) |
| S18 | p_telept.c:EV_Teleport | `!= exe_final` | `thing.z := thing.floorz` → z unchanged | **yes** |
| S19 | d_main.c:D_DoAdvanceDemo | `== exe_ultimate or == exe_final` | 7-step loop (plays DEMO4) → 6-step loop | flow (no hash) |
| S20 | g_game.c:G_DoCompleted | `== exe_chex` (non-commercial) | map 5 ends the episode (victory) → map 8 ends it; map 9 sets didsecret | **yes** |
| S21 | g_game.c:G_DoPlayDemo | `V12` | accept version bytes 0..4 (7-byte header) as well as 109 → only `G_VanillaVersionCode()` | **yes** (header) |
| S22 | g_game.c:G_BeginRecording | `> 1.2` | 13-byte header with version byte → 7-byte header without one | rec only |
| S23 | g_game.c:G_VanillaVersionCode | per version | 1.666 → 106, 1.7 → 107, 1.8 → 108, every other version → 109 | **yes** (S21) |
| S24 | d_main.c:InitGameVersion | `<= 1.2` | `deathmatch` 2 becomes 1 | **yes** |
| S25 | d_main.c:InitGameVersion | `< ultimate` | retail → registered | flow (menus, ch01 `gamemode` tests) |
| S26 | d_main.c:InitGameVersion | `< final` | tnt/plutonia mission → doom2 | UI (names, texts) |
| D1 | d_main.c:LoadIwadDeh | `== exe_hacx` | load the IWAD DEHACKED (fatal if missing) | **yes** (tables) |
| D2 | d_main.c:LoadIwadDeh | `== exe_chex` | load `chex.deh` next to the IWAD (fatal if missing) | **yes** (tables) |
| D3 | d_main.c:LoadIwadDeh | `V12` | load `doom12.deh` next to the IWAD (fatal if missing) | **yes** (tables) |
| N1 | p_floor.c:T_MoveFloor | `> 1.2` | `sfx_pstop` when a floor finishes → silent | no |
| N2 | p_inter.c:P_TouchSpecialThing | `> 1.2` | soulsphere, megasphere, invulnerability, berserk, invisibility, suit, computer map and visor play `sfx_getpow` → `sfx_itemup` (8 sites) | no |
| N3 | p_spec.c:P_SpawnSpecials | `V12` | scroller limit 66 → 64 (fatal error above it in Chocolate) | no (limit) |
| N4 | g_game.c:G_DoLoadLevel | commercial and (`final2` or `chex`) | sky set from gamemap on every level load → only in G_InitNew (ch13 #11) | no |
| N5 | g_game.c:G_DoCompleted | chex, episode 1, map < 6 | par from `chexpars` | no |

### UI, sound and rendering (none affect sync)

| ID | file:function | condition | behaviour |
|---|---|---|---|
| U1 | am_map.c:AM_Responder | `!deathmatch or <= 1.8` | `iddt` works in the automap (1.9+: not in deathmatch) |
| U2 | hu_stuff.c:HU_Start | doom2 and `<= 1.9` and map ≥ 33 | empty level name (Final Doom exes read past the array) |
| U3 | hu_stuff.c:HU_Start | doom and `chex` | level name `HU_TITLE_CHEX` |
| U4 | hu_stuff.c:HU_Ticker | not commercial and `> 1.2` | chat message sound `sfx_tink` (1.2: none; commercial: `sfx_radio`) |
| U5 | st_stuff.c:ST_Responder (idmus) | commercial or `< ultimate` | Doom II music numbering for `idmus` (v1.9 bug); `> 35` gives "IMPOSSIBLE SELECTION" only if `>= 1.8` |
| U6 | st_stuff.c:ST_Responder (idclev) | `chex` | clamp to E1, map ≤ 5 |
| U7 | st_stuff.c:ST_Responder (idclev) | episode 4 and `< ultimate` | rejected |
| U8 | st_stuff.c:ST_doPaletteStuff | `chex` | red pain palettes replaced by the radiation palette |
| U9 | st_lib.c:STlib_drawNum | `< 1.5` | negative numbers not drawn, and no "1994" special case |
| U10 | m_menu.c:M_NewGame | commercial or `chex` | skip the episode menu |
| U11 | m_menu.c:M_Responder (F1) | `ULT` | help opens ReadDef2 (one page) instead of ReadDef1 |
| U12 | m_menu.c:M_Init | `ULT` | main-menu "Read This" goes to page 2 directly |
| U13 | m_menu.c:M_Init | final/final2 | ReadDef2 draws the commercial help |
| U14 | m_menu.c:M_Init | `< ultimate` / `chex` | episode menu has 3 items / 1 item |
| U15 | wi_stuff.c:WI_loadUnloadData | `ULT` and episode 4 | background `INTERPIC` |
| U16 | wi_stuff.c:WI_initVariables | `< ultimate` | `wbs.epsd > 2` is reduced by 3 |
| U17 | f_finale.c:F_StartFinale | `chex` | Doom 1 text screens trigger on map 5 |
| U18 | f_finale.c:F_ArtScreenDrawer | `ULT` | episode 1 end picture `CREDIT` (else `HELP2`) |
| U19 | d_main.c:D_DoAdvanceDemo | `ULT`, non-commercial | step 4 page `CREDIT` (else `HELP2`) |
| U20 | r_things.c:R_InitSpriteDefs | `> 1.2` and modifiedgame | sprite lumps resolved by name (PWAD replacements) |
| U21 | s_sound.c:S_Init | `1.666` | OPL driver variant |

**Count:** 24 `gameversion` branches can change game state during demo playback:
S1–S18, S20, S21 (with S23, which supplies its comparison value), S24 and D1–D3. Two
more affect only game flow outside a demo: S19 (attract loop) and S25 (mode demotion).
§16.6's two findings are not version branches.

### `gamemode` / `gamemission` branches (all already in chapters 01–08)

These were checked against Chocolate and agree with the existing chapters:
- `P_LoadThings` Doom II-only types plus the `break` (ch04);
- `P_CheckAmmo` and the weapon change rules for shareware and commercial (ch07);
- megasphere only in commercial (ch07);
- `A_PlayerScream` `sfx_pdiehi` (ch06);
- A_BossDeath's commercial part (ch06);
- P_InitSwitchList episode 1/2/3 (ch13 #10);
- G_DoCompleted, G_WorldDone, G_SecretExitLevel and par times (ch01);
- `P_SetupLevel` map lump names (ch03);
- sliding doors (Doom II only, never triggered by any line special).

`WeaponSelectable` in g_game.c (super shotgun not in doom, plasma/BFG not in shareware)
belongs to Chocolate's next/previous-weapon keys. It only builds input and never runs
during demo playback.

---

## 16.5 Exact rules for the sync-relevant branches

### 16.5.1 S1 — P_ZMovement, lost soul floor bounce

Replaces the floor-hit block of chapter 04 `P_ZMovement`. The ceiling block is the same in
every version: `if MF_SKULLFLY: momz := -momz`, after `momz` has been clipped to ≤ 0.

```
correct_lost_soul_bounce := (gameversion >= exe_ultimate)
...
if mo.z <= mo.floorz:                                    // hit the floor
    if correct_lost_soul_bounce and (mo.flags & MF_SKULLFLY):
        mo.momz := -mo.momz                              // Ultimate/Final/Chex: real bounce
    if mo.momz < 0:
        if mo.player and mo.momz < -GRAVITY*8:
            mo.player.deltaviewheight := mo.momz >> 3
            S_StartSound(mo, sfx_oof)
        mo.momz := 0
    mo.z := mo.floorz
    if !correct_lost_soul_bounce and (mo.flags & MF_SKULLFLY):
        mo.momz := -mo.momz                              // v1.2–v1.9, Hacx
    if (mo.flags & MF_MISSILE) and !(mo.flags & MF_NOCLIP):
        P_ExplodeMissile(mo); return
else if !(mo.flags & MF_NOGRAVITY): ... (unchanged)
```

Effect for v1.9 (freedoom2): a charging soul that falls onto the floor ends with
`momz = 0` (−0). A soul whose `momz ≥ 0` but which is at or below the floor (a rising floor
caught it, or it was flying level) gets `momz := -momz`. A positive value therefore turns
negative. This is the "raising floor reverses momentum" bug. The same applies to any mobj
with `MF_SKULLFLY`.

### 16.5.2 S2 — A_BossDeath for non-commercial games

The commercial part and everything after the type check (living player, other bosses,
victory actions) is as in chapter 06. The non-commercial check is:

```
CheckBossEnd(type):
    if gameversion < exe_ultimate:
        if gamemap != 8: return false
        if type == MT_BRUISER and gameepisode != 1: return false
        return true                                       // any boss type on map 8
    else:
        switch gameepisode:
          1: return gamemap == 8 and type == MT_BRUISER
          2: return gamemap == 8 and type == MT_CYBORG
          3: return gamemap == 8 and type == MT_SPIDER
          4: return (gamemap == 6 and type == MT_CYBORG) or (gamemap == 8 and type == MT_SPIDER)
          default: return gamemap == 8
A_BossDeath(mo):
    if gamemode == commercial: (chapter 06)
    else if !CheckBossEnd(mo.type): return
    ...
```

"Boss" here means any type whose death state calls `A_BossDeath`: mancubus, baron,
spider, arachnotron and cyberdemon. Before Ultimate, a cyberdemon dying on E1M8 runs the
episode 1 action (lower tag 666). After all of its kind are dead, so does a mancubus on
E3M8.

### 16.5.3 S3 — P_CheckMeleeRange

```
if actor.target == null: return false
pl := actor.target
dist := P_AproxDistance(pl.x - actor.x, pl.y - actor.y)
range := (gameversion < exe_doom_1_5) ? MELEERANGE
                                      : MELEERANGE - 20*FRACUNIT + pl.info.radius
if dist >= range: return false
return P_CheckSight(actor, actor.target)
```

### 16.5.4 S4 — A_Chase threshold

```
if actor.threshold != 0:
    if gameversion > exe_doom_1_2 and (actor.target == null or actor.target.health <= 0):
        actor.threshold := 0
    else:
        actor.threshold -= 1
```

### 16.5.5 S5 and S6 — A_SargAttack

```
if actor.target == null: return
A_FaceTarget(actor)
if gameversion >= exe_doom_1_5:
    if !P_CheckMeleeRange(actor): return
damage := ((P_Random() % 10) + 1) * 4                    // [RNG]
if gameversion <= exe_doom_1_2:
    P_LineAttack(actor, actor.angle, MELEERANGE, 0, damage)   // slope 0, hitscan (ch05)
else:
    P_DamageMobj(actor.target, actor, actor, damage)
```

In v1.2 the `P_Random` call happens even when the target is out of reach.

### 16.5.6 S7 — P_DamageMobj retarget

```
if (target.threshold == 0 or target.type == MT_VILE)
   and source != null
   and (source != target or gameversion < exe_doom_1_5)
   and source.type != MT_VILE:
    target.target := source; target.threshold := BASETHRESHOLD
    if target.state == &states[target.info.spawnstate] and target.info.seestate != S_NULL:
        P_SetMobjState(target, target.info.seestate)
```

### 16.5.7 S8 — P_KillMobj item drop

After `target.tics -= P_Random() & 3` and the `tics < 1` clamp: `if gameversion == exe_chex:
return`. No drop happens, so its `P_SpawnMobj` (and that mobj's lastlook `[RNG]`) is skipped.

### 16.5.8 S9 — PIT_ChangeSector corpse

```
if thing.health <= 0:
    P_SetMobjState(thing, S_GIBS)
    if gameversion > exe_doom_1_2: thing.flags &= ~MF_SOLID
    thing.height := 0; thing.radius := 0
    return true
```

### 16.5.9 S10 — P_CheckSight in v1.2

The REJECT test, `sightcounts`, `validcount++`, `sightzstart`, `topslope` and
`bottomslope` are the same as in chapter 05. Then:

```
if gameversion <= exe_doom_1_2:
    return P_PathTraverse(t1.x, t1.y, t2.x, t2.y, PT_EARLYOUT | PT_COMPATADDLINES, PTR_SightTraverse)
(else: strace/t2x/t2y setup and P_CrossBSPNode(numnodes-1) as in chapter 05)
```

`P_PathTraverse` is chapter 05's routine, including its own `validcount++`, the `+FRACUNIT`
nudges and the 64-step block walk. The difference is that, for flag `PT_COMPATADDLINES`,
each block runs `P_BlockLinesIterator(mapx, mapy, PIT_CompatAddLineIntercepts)` (after the
`PT_ADDLINES` and `PT_ADDTHINGS` calls, neither of which is set here). It then calls
`P_TraverseIntercepts(PTR_SightTraverse, FRACUNIT)`.

```
PIT_CompatAddLineIntercepts(ld):
    s1 := P_PointOnDivlineSide(ld.v1.x, ld.v1.y, &trace)
    s2 := P_PointOnDivlineSide(ld.v2.x, ld.v2.y, &trace)
    if s1 == s2: return true
    P_MakeDivline(ld, &dl)
    s1 := P_PointOnDivlineSide(trace.x, trace.y, &dl)
    s2 := P_PointOnDivlineSide(trace.x + trace.dx, trace.y + trace.dy, &dl)
    if s1 == s2: return true
    frac := P_InterceptVector(&trace, &dl)
    if ld.backsector == null: return false              // one-sided: blocked, stop
    append intercept {frac, isaline=true, line=ld}       // with intercepts-overrun emulation (ch05)
    return true

PTR_SightTraverse(in):
    li := in.d.line
    P_LineOpening(li)                                    // sets opentop/openbottom/... globals
    if openbottom >= opentop: return false
    if li.frontsector.floorheight != li.backsector.floorheight:
        slope := FixedDiv(openbottom - sightzstart, in.frac)
        if slope > bottomslope: bottomslope := slope
    if li.frontsector.ceilingheight != li.backsector.ceilingheight:
        slope := FixedDiv(opentop - sightzstart, in.frac)
        if slope < topslope: topslope := slope
    if topslope <= bottomslope: return false
    return true
```

Note that `frac` is not range-checked: lines behind the start are added too.
`P_PathTraverse` returns false if any iterator or traverser returned false. So "visible"
means the walk completed.

### 16.5.10 S11 — P_FindNextHighestFloor with an empty list

This applies after the list collection of ch13 #9: `if h == 0: return (gameversion <
exe_doom_1_5) ? 0 : currentheight`. Chocolate's `last_height_0` is a non-static local
initialised to 0 on every call, so the v1.2 result is always 0.

### 16.5.11 S12 — P_CrossSpecialLine entry filter

```
if gameversion <= exe_doom_1_2:
    if line.special > 98 and line.special != 104: return
else:
    if thing.player == null and thing.type in
       {MT_ROCKET, MT_PLASMA, MT_BFG, MT_TROOPSHOT, MT_HEADSHOT, MT_BRUISERSHOT}: return
if thing.player == null:
    if line.special not in {39, 97, 125, 126, 4, 10, 88}: return
(switch on line.special as chapter 08 §6.1)
```

In v1.2 a missile can trigger 4, 10 and 88 (teleports reject missiles themselves).

### 16.5.12 S13 — P_SpawnSpecials sector type 17

`case 17: if gameversion > exe_doom_1_2: P_SpawnFireFlicker(sector)`. In v1.2 no thinker is
created and `special` stays 17. A player standing on that floor then reaches the `default`
of `P_PlayerInSpecialSector`, which is a fatal error ("unknown special 17").

### 16.5.13 S14 and S15 — EV_DoFloor

```
turboLower:
    direction := -1; speed := FLOORSPEED*4; floordestheight := HFS(sec)
    if gameversion <= exe_doom_1_2 or floordestheight != sec.floorheight:
        floordestheight += 8*FRACUNIT
lowerAndChange (loop of chapter 08 §8.2, with the test changed):
    ...
        if gameversion < exe_doom_1_5 or sec.floorheight == floor.floordestheight:
            floor.texture := sec.floorpic; floor.newspecial := sec.special; break
```

### 16.5.14 S16 — T_PlatRaise, raiseToNearestAndChange

In the `up` case on `pastdest`, `count := wait; status := waiting; sound sfx_pstop`, then:

```
switch plat.type:
  blazeDWUS, downWaitUpStay, raiseAndChange: P_RemoveActivePlat(plat)
  raiseToNearestAndChange: if gameversion > exe_doom_1_2: P_RemoveActivePlat(plat)
```

In v1.2 the plat stays in the thinker list and in `activeplats`, and
`sector.specialdata` stays set, so the sector can never move again. Its `wait` is 0, so
`count` becomes 0. The waiting case `if --count == 0` then counts down from −1 through the
whole int range, about 2³² tics, which in practice is forever.

### 16.5.15 S18 — EV_Teleport

```
if !P_TeleportMove(thing, m.x, m.y): return 0
if gameversion != exe_final: thing.z := thing.floorz
if thing.player: thing.player.viewz := thing.z + thing.player.viewheight
fog at (oldx, oldy, oldz); fog at destination + 20·angle, z = thing.z   (uses the possibly unchanged z)
```

### 16.5.16 S20 — G_DoCompleted (non-commercial)

```
if gamemode != commercial:
    if gameversion == exe_chex:
        if gamemap == 5: gameaction := ga_victory; return
    else:
        if gamemap == 8: gameaction := ga_victory; return
        if gamemap == 9: for i in 0..3: players[i].didsecret := true
// (Chocolate then repeats the map 8 / map 9 tests unconditionally — so even Chex ends on map 8)
```

### 16.5.17 S17 — G_InitNew episode handling (replaces chapter 01 §7.1 lines 3–6)

```
if skill > sk_nightmare: skill := sk_nightmare
if gameversion >= exe_ultimate:
    if episode == 0: episode := 4                 // no other clamping at all
else:
    if episode < 1: episode := 1
    if episode > 3: episode := 3
if episode > 1 and gamemode == shareware: episode := 1
if map < 1: map := 1
if map > 9 and gamemode != commercial: map := 9
```

The linuxdoom `gamemode`-based clamp (min 1, retail max 4, shareware max 1, else max 3) is
**not** in the DOS executables. For Doom II demos (episode byte 1) all versions agree. For
Ultimate, an episode byte of 5 or more is passed through unchanged. The map then loads as
`E5My`, and its lump must exist, or the result is a fatal error.

### 16.5.18 S21, S23 — G_DoPlayDemo version check

```
v := byte 0
olddemo := (v in 0..4)                     // pre-v1.4: no version byte; byte 0 is the skill
if olddemo: rewind one byte
if v == 111 and -longtics-style playback allowed: longtics := true   (non-vanilla, out of scope)
else if v != G_VanillaVersionCode() and !(gameversion <= exe_doom_1_2 and olddemo):
    fatal "Demo is from a different game version! (read v, should be code)"
skill, episode, map := next 3 bytes
if !olddemo: deathmatch, respawnparm, fastparm, nomonsters, consoleplayer := next 5 bytes
else:        all five := 0
playeringame[0..3] := next 4 bytes
```

`G_VanillaVersionCode()` is 106 for 1.666, 107 for 1.7, 108 for 1.8, and **109 for every
other version** (1.2, 1.5, 1.9, hacx, ultimate, final, final2, chex). So with
`exe_doom_1_2` both old demos and 109 demos play. Byte 110 (linuxdoom) is **rejected** by
the reference.

### 16.5.19 S19 — D_DoAdvanceDemo

```
demosequence := (demosequence + 1) % ((gameversion == exe_ultimate or gameversion == exe_final) ? 7 : 6)
```

The keys are `exe_ultimate` and `exe_final`. It does **not** depend on `gamemode == retail`,
and final2 and chex use 6. `exe_final` with a TNT or Plutonia IWAD therefore reaches
`demo4`, which those IWADs lack, so the reference stops with a fatal error. Freedoom:
freedoom1 runs 7 steps (DEMO4 is played) and freedoom2 runs 6 (DEMO4 is never played in the
attract loop).

### 16.5.20 S24, S25 — startup adjustments

These are listed in §16.2.3. `deathmatch := 1` for an `-altdeath` start under v1.2. Old demo
headers force `deathmatch := 0` in any case.

### 16.5.21 D1–D3 — required patches

For Hacx, Chex and v1.2 the reference applies a full DeHackEd patch before play. It changes
`states`, `mobjinfo` and similar tables. Without that file those versions cannot be
emulated, so treat them as unsupported unless the patch is supplied.

---

## 16.6 Two confirmed findings (not version branches; all versions)

### 16.6.1 Stair floors: `type = lowerFloor`, `crush = 10`

`EV_BuildStairs` (chapter 08 §8.3) sets these on **every** step it creates, the first and
each later one:

```
floor.type  := lowerFloor             // = 0
floor.crush := 10                     // STAIRS_UNINITIALIZED_CRUSH_FIELD_VALUE
```

The original left `crush` uninitialized. Chocolate stores 10, "not 0 and not 1", to imitate
that. `texture` and `newspecial` are never set; the reference hash tool zeroes level-special
memory, so hash them as 0. `crush` is an `int` (Chocolate's `boolean` is `int`), so 10 stays
10. `T_MoveFloor` passes it to `T_MovePlane(sector, speed, dest, crush=10, 0, direction=+1)`,
with these exact semantics:

- **Every** `P_ChangeSector(sector, 10)` call sets `crushchange := 10`, which is true. Each
  call can therefore crush: for every shootable thing that does not fit, if `!(leveltime & 3)`,
  `P_DamageMobj(thing, NULL, NULL, 10)` and a blood spawn with 4 `P_Random`s (chapter 08 §3).
  Corpses still become gibs and dropped items are still removed, as with any mover.
- **Normal step** (`floorheight + speed <= dest`): raise by `speed`, then call
  `P_ChangeSector`. If that returns true (something does not fit): `crush == true` means
  `10 == 1`, which is **false**. So the step **backs off**: `floorheight := lastpos`, a second
  `P_ChangeSector(sector, 10)` (which may also damage), and `return crushed`. `T_MoveFloor`
  ignores `crushed`, so the step tries again next tic. A blocked stair therefore pushes
  every tic and deals damage every 4th tic, but never moves through the thing.
- **Final step** (`floorheight + speed > dest`): set `floorheight := dest` and call
  `P_ChangeSector`. If it does not fit, restore `lastpos` and call `P_ChangeSector` again.
  Either way the result is **`pastdest`**, so the thinker ends (`specialdata := NULL`,
  `sfx_pstop` if `> 1.2`). A step blocked on its last move stays below its destination
  forever.
- Compared with `crush = 0`, the only differences are the damage, the blood and the RNG
  draws. Compared with `crush = 1`, the difference is that a blocked step backs off instead
  of keeping the new height.

### 16.6.2 `numspechit` ends at −1

Both special-line loops are the C post-decrement `while (numspechit--)`. The test uses the
old value and the decrement always happens, so the loop always exits with `numspechit ==
-1`.

```
P_TryMove (success, thing has neither MF_TELEPORT nor MF_NOCLIP):
    loop:
        old := numspechit; numspechit := old - 1
        if old == 0: break
        ld := spechit[numspechit]
        ... (cross test, P_CrossSpecialLine)
    // numspechit == -1 here
P_Move (after a failed P_TryMove, numspechit != 0): same loop, ends at -1
```

- This holds even when `P_CrossSpecialLine` teleports the thing. `P_TeleportMove` sets
  `numspechit := 0`, so the next test sees 0 and leaves −1.
- With `MF_TELEPORT` or `MF_NOCLIP`, the loop is skipped and `numspechit` keeps the count
  from `P_CheckPosition`.
- A failed `P_TryMove` leaves the count from `P_CheckPosition`. Then either `P_Move` runs
  its loop, or the value stays until the next `P_CheckPosition` / `P_TeleportMove`.
- Spec 14 hashes `numspechit` at the end of section T as `h_i32`. −1 is hashed as
  `0xFFFFFFFF`, and it appears after almost every tic in which something moved.

---

## 16.7 Checklist for a Freedoom-conforming engine

1. Choose `gameversion` as in §16.2: freedoom1 gives `exe_ultimate`, freedoom2 gives
   `exe_doom_1_9`. Accept `-gameversion`.
2. Implement S1 with the version test. Without it, freedoom2 DEMO2 desyncs at tic 5098
   (CHANGELOG #2).
3. Stairs: `crush = 10`, `type = 0`. Without it, freedoom1 DEMO2 desyncs at tics 5177–5188
   (CHANGELOG #3).
4. `numspechit` ends at −1. Without it, freedoom2 DEMO1 desyncs at tic 18 (CHANGELOG #1).
5. Use the ≥ 1.5 side of S3–S16, S18 and S21 for both IWADs. Use S2 Ultimate logic, S17
   Ultimate episode handling and the S19 7-step loop for freedoom1. Use the v1.9 logic for
   freedoom2.

---

## 16.8 Corrections to other chapters

| chapter, section | wrong text | right text |
|---|---|---|
| 04, P_ZMovement | `if mo.flags & MF_SKULLFLY: mo.momz := -mo.momz // bounce` unconditionally at the start of the floor-hit block | only if `gameversion >= exe_ultimate`; otherwise negate **after** `mo.z := mo.floorz` (§16.5.1) |
| 05, P_TryMove pseudocode | `while numspechit > 0: numspechit--` … | `while (numspechit--)` post-decrement; leaves −1 (§16.6.2) |
| 05, P_TryMove notes | "The loop then ends (`numspechit` is 0; C leaves it at −1, harmless because every user resets it first)" | it ends at −1 in every case, and −1 is hashed (ch14 T); it is not harmless |
| 06, A_BossDeath | the per-episode switch shown as the only non-commercial rule | that is the `gameversion >= exe_ultimate` rule; before Ultimate use §16.5.2 (any boss on map 8, baron only in E1) |
| 06, P_CheckMeleeRange / A_Chase / A_SargAttack | unconditional v1.5+ rules | correct for ≥ 1.5; v1.2 differs (§16.5.3–16.5.5) |
| 08, §8.3 EV_BuildStairs note | "Stair floors do **not** set `type` or `crush` … Implement them as `crush := false`" | the reference sets `type := lowerFloor (0)` and `crush := 10` on every step; `texture`, `newspecial` = 0 (§16.6.1) |
| 08, §17 Open issues | "Recommended: zero-initialize … For the stair `crush` field this matches the observed behaviour (stairs do not crush)." | stairs have `crush = 10`: they **do** damage things (10 hp every 4th tic) but back off when blocked |
| 08, §2 P_FindNextHighestFloor | linuxdoom stop-at-20 rule | ch13 #9 rule (22 entries, 23rd fatal); empty list → `currentheight` (≥ v1.5) or 0 (v1.2) |
| 08, §5 P_SpawnSpecials item 4 | "`MAXLINEANIMS = 64`, and there is **no bounds check**" | the reference stops with a fatal error above 64 scrollers (66 for v1.2) |
| 08, §14 EV_Teleport | `thing->z := thing->floorz` unconditional | skipped when `gameversion == exe_final` |
| 08, §10.1 T_PlatRaise | raiseToNearestAndChange always removed | only if `gameversion > exe_doom_1_2` |
| 08, §8.2 turboLower / lowerAndChange | v1.5+ rules only | v1.2 rules in §16.5.13 |
| 01, §7.1 G_InitNew | `if episode < 1: 1; retail ≤ 4; shareware ≤ 1; else ≤ 3` | §16.5.17 (the clamp depends on `gameversion`; Ultimate maps only 0 → 4) |
| 01, §10.2 D_DoAdvanceDemo | `% (gamemode == retail ? 7 : 6)` | `% ((gameversion == exe_ultimate or exe_final) ? 7 : 6)`; page 4 `CREDIT` if `gameversion >= exe_ultimate` |
| 01, §3.2 IWAD detection | mode from the file name table | mission from the file name; mode from `E4M1`/`E3M1` lumps (§16.2) |
| 12, §1.3 and 13 #1 | "should accept 110" | the reference rejects every version byte except `G_VanillaVersionCode()` (109 for 1.9/Ultimate), plus 0–4 only under v1.2 |

Applied to chapters on 2026-12-14.
