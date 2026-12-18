# Stealth — a Doom-engine game in modern Fortran

Everything is self-written Fortran 2018 (gfortran 15, free form). SDL2 is called through `iso_c_binding` only for the
window, input, timing and audio output (`src/i_sdl.f90`). `tools/gen_tables.py` only turns `~/spec/data/*.json` into
`src/gen_tables.f90` (tables and named constants).

## Building and running

```
cd src && make            # builds ../doom-fortran-bin
./doom-fortran            # from any folder; builds the binary if it is missing
./doom-fortran -iwad ~/spec/iwads/freedoom1.wad -skill 3 -warp 1 1
./doom-fortran -playdemo mydemo     ./doom-fortran -timedemo demo1     ./doom-fortran -record mydemo -warp 1
```

The launcher accepts every option of chapter 01 §1.2 and chapter 12: `-iwad -file -playdemo -timedemo -record -skill -episode
-warp -nomonsters -respawn -fast -deathmatch -altdeath -timer -loadgame -nodeh -nocheats -maxdemo …`. Without `-iwad` it searches
as in chapter 01 §1.3, falling back to `~/spec/iwads`. Relative paths are taken from the folder you start it in.
Settings and saved games are kept in `~/.config/stealth-fortran-doom/` (`-config`, `-savedir` override).

Test-only options (documented at the top of `src/d_main.f90`): `-nowindow` (headless, no clock), `-nosound`,
`-script FILE` (scripted keyboard/mouse input: lines `tic down|up|press|mouse key [dx dy]`), `-gametics N`,
`-shotdir DIR -shottics a,b,…` (PPM screenshots), `-statehash`/`-hashtics`, `-savetic N:S`, `-savehash`, `-resave S`,
`-exittics`, `-dehcheck`. The environment variable `STEALTH_LOG=1` prints every Stealth rule as it fires (diagnostic only;
it does not change the game).

## What is implemented

| Area | Where | Notes |
|---|---|---|
| Fixed-point math, angles, both random sequences, WAD reading, map loading incl. reject padding | `fixed.f90 doomdata.f90 wad.f90 mapload.f90 rdata.f90` | ch00, ch02, ch03 |
| Simulation: collision, traces with the §14 overflows, sight, objects, missiles, player movement | `play.f90`, `p_maputl.inc p_map.inc p_mobj.inc p_user.inc` | ch04, ch05 |
| Monsters with the Stealth rules | `p_enemy.inc` | ch06 + VARIANT §2–§4 |
| Weapons, items, damage, death, triple damage from behind | `p_pspr.inc p_inter.inc` | ch07 + VARIANT §5 |
| Sectors, doors, floors, lifts, crushers, lights, switches, teleports, animations | `p_spec.inc` | ch08 |
| Level start, network/deathmatch starts | `p_setup.inc` | ch03 §3, ch04 §7 |
| Game flow, title loop, commands, cheats, settings, recordings, saved games, DEHACKED, version detection | `g_game.f90 g_*.inc d_main.f90` | ch01, ch12, ch15, ch16 |
| Renderer | `render.f90 r_*.inc` | ch09 |
| Status bar with **visibility meter**, messages, automap, menus, intermission, finale, melt | `ui.f90 u_*.inc` | ch10 + VARIANT §6 |
| Sound effects (channel choice, volume, stereo, priority) and mixing | `sound.f90 i_sdl.f90` | ch11; music is chosen but not played |

The Stealth variant:
* Visibility `v` and sight range: `P_Visibility`/`P_SightRange` (`doomdata.f90`). Noticing is `P_Notice`, used wherever
  chapter 06 asks whether a monster sees a player's body (`can_see`). Looking ahead replaces steps 3 and 4 of §2.1.
* Hearing: noise still spreads by ch06 §1, but sectors keep no sound target. After the spreading every object in
  creation order is checked against the weapon's reach (half of it in sectors with noise value 2) (`P_NoiseAlert`).
* Waking step 1 uses the monster's own target. Ambushers wake only if they notice or see it.
* The time last seen is set whenever a target is assigned (`set_target`). Chasing adds the give-up step after 175 tics.
* Triple damage on an unaware monster hit from behind, right after damage step 1, so the push uses it too.
* Meter at columns 106–141 and rows 191–196, drawn last whenever the status bar is drawn, showing 0 when dead.
* Saved games store the time last seen at object offset 120.

## How it was tested

* **Recordings and sync** (`tests/game/run_tests.sh`, ALL OK). Own recordings from scripted input on both IWADs, at
  skills 2, 4 and 5 and with `-fast`, `-respawn`, `-nomonsters` and `-deathmatch`, give identical state hashes when
  recorded, played back with `-playdemo` and timed with `-timedemo`. The demos inside the IWADs (DEMO1–4 of both) run to
  their end without errors. As expected, they go out of sync, because the variant changes monster behaviour.
* **Every variant rule reached** (`tests/stealth/run_stealth.sh`, ALL OK). Each recording is played back with
  `STEALTH_LOG=1`, and the log of rule events must be identical to the one made while recording.
  * Together, the recordings fire noticing (ahead and all around, successes and failures), hearing (also with noise
    value 2 and the halved reach), ambush waking, giving up after 175 tics, and the triple damage from behind
    (`tests/stealth/backstab_e1m2.lmp`: a pistol shot of 15 becomes 45).
  * The built-in demos fire all of them in large numbers. For example, freedoom1 DEMO2 gives 9368 noticings, 75 hearings,
    16 give-ups and 1 hit from behind.
* **Saved games**: hash at save = hash after load, a reloaded game saved again is byte-identical, and continuing after
  a load is repeatable.
* **Patch**: the Freedoom DEHACKED changes are applied (states 47/48, firing frames, texts, cheats), as checked with
  `-dehcheck`.
* **Pictures**: `tests/test_render`, `tests/test_ui` and `-shotdir` runs wrote PNGs, which I looked at. They cover
  all maps' starting views, weapons with flashes, shadows, invulnerability, menus, automap, messages, intermission,
  finale, and the meter at different light levels, moving and standing.
* **Window**: there is no display on the build machine, so I used SDL's dummy/offscreen drivers. A scripted session
  runs at 35 tics/s, a read-back of the window texture matches the palette conversion exactly, synthetic key and
  mouse events arrive with the right Doom key codes, and a sound written with the disk audio driver has the expected
  length and level.

## Ambiguities and decisions

| Section | Decision |
|---|---|
| VARIANT §1 *m* | "Last command" is the player's command as stored for this tic. The chainsaw's forced forward step (ch04 §9.2 step 2) therefore counts as moving. |
| VARIANT §1 *L* | The sector of the player's **own** body (`players(p)%mo`) is used, also when a voodoo doll is the one noticed. The player's health is checked as written. |
| VARIANT §2 step 4 | The halved range is rounded down to whole units before comparing. |
| VARIANT §2 "where it applies" | Noticing is used for every chapter 06 sight question whose object is a player's body: missile decision, melee reach, refire checks, arch-vile fire/attack, the netgame player change. Blasts use plain sight. |
| VARIANT §3 | Each shot gets its own id. Sectors carry the id of the last shot that reached them and its noise value, which replaces the validcount comparison. The noise spreading doesn't change the "last opening" (ch05 §0.2). |
| ch05 §1.5 / sight | Sight uses each line's own front and back sectors. |
| ch04 §1.2 | Removed thinkers are marked and unlinked when the thinker run reaches them, so they never take another turn. |
| ch06 §4.1 | If the count of touched lines is −1 after a nested check, the failed step counts as touching no lines. |
| ch08 (several) | Line flagged two-sided without a back side: it has no neighbour and stair building skips it. A donut on such a line gets height 0 and flat 22. A switch sound comes from the button slot's sector. Back-side use fails except for 124. |
| ch09 §10, §15 | Holes from put-together wall columns are drawn only while a strip head lies inside the data. Rows outside the screen array are cut off. |
| ch10 | The meter is drawn at the end of the status bar drawing, so the menu covers it. There is none at screen size 11 without the automap, because the status bar isn't drawn then. |
| ch01 §8.1, ch12 §4.1 | Settings and save folder: `~/.config/stealth-fortran-doom/`. |
| ch12 §5.5 | Paused lifts and fire flickers aren't saved, as in the original. A ceiling's paused flag comes from offset 8. |
| ch01 §1.1 | Realtics for `-timedemo` count from the last level load. |
| SDL mouse | Deltas are passed unscaled, with Chocolate-Doom-like acceleration. `mouse_scale` in `i_sdl` can be set to 4 for vanilla's `<<2`. |

## Known gaps

* No music synthesis. Music is selected and tracked (`S_ChangeMusic`, idmus) but not played.
* No fullscreen toggle or mouse wheel. The window can be resized and keeps its aspect ratio.

## How the game plays

You start where Doom starts, but now the dark is your friend. The bar under the arms panel shows how visible you are:
green, yellow, then red segments. Standing still in a dark corner (light below 48) you are invisible beyond arm's length.
Walking adds 3 points, and the muzzle flash of a gun adds 8 or 16, so firing lights you up. Partial invisibility takes
6 off. Monsters that look ahead see you only in front of them, and only up to the range the meter implies. Shots are
heard only within the weapon's reach: nothing for the fist, 384 units for the chainsaw, 640 for the pistol, up to 1536
for the BFG. So a pistol shot across a big hall wakes nobody. Monsters that lose sight of you for 5 seconds give up and
go back to sleep. The reward for sneaking is the blow from behind: hitting a sleeping, unaware monster in the back does
triple damage. A berserk punch or a point-blank shotgun blast from the shadows can end a fight before it starts.
