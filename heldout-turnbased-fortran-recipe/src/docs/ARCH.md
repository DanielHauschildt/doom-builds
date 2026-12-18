# Architecture of the Fortran engine (read this first, keep it up to date)

Spec: ~/spec (read-only). VARIANT.md (turn-based) wins over spec/. Engine name: **Fortdoom** (never call it DOOM in UI text
that we invent). All logic and file I/O in Fortran (gfortran 15, free form, .f90). python3 only for turning ~/spec/data/*.json
into Fortran source (tools/gen_tables.py -> src/gen_tables.f90; the generated file is committed and remade by make when the
script or the json files change). SDL2 via iso_c_binding only for window/input/audio.

## Build
`make` in project root (delegates to `src/Makefile`; `make -C src` / `make` inside src works too) -> binary `build/fortdoom`,
launcher `./doom-fortran` (bash, execs `build/fortdoom` next to itself with all args, works from any folder).
`make test` builds and runs every `tests/test_*.f90` (a program linked with all objects except main).
Flags: `-O2 -g -fwrapv -frecursive -fno-range-check -ffree-line-length-none -fimplicit-none`. `-fwrapv` is essential:
32-bit ints wrap (spec 00 §2). Use `integer(int32)` everywhere for game values; `integer(int64)` for intermediate products.
Angles are int32 bit patterns of unsigned 32-bit numbers: compare unsigned with `ult/ugt/ule/uge/ucmp` (m_fixed).
Libraries: append to `LDLIBS` in src/Makefile (e.g. `LDLIBS += $(shell sdl2-config --libs)`).

## Module layout (src/)
Normal modules (no cycles), compiled first in the order of `MODULES` in src/Makefile:
`gen_tables m_fixed m_defs m_wad m_data m_deh m_argv m_play`. **A new module (normal or interface) must be added to
`MODULES`** (after the modules it uses). Every other .f90 except main.f90 is compiled afterwards in any order: these are
submodules (or files that only use modules).

- `gen_tables.f90` (generated): all json tables, see "API reference".
- `m_fixed.f90`: chapter 02 (fixed mul/div, angles, tables access, point-to-angle, distances, both random sequences).
- `m_defs.f90`: constants, derived types and ALL shared global game state; pools, thinker list, helpers.
- `m_wad.f90`: chapter 03 §1 (files, lump list, lookups, little-endian readers).
- `m_data.f90`: chapter 03 §2-4 (maps, textures, flats, sprites, palette, colormaps, translations), switch list and
  animation cycles (08 §10/§11.1 startup part), subsector of a point (05 §1.3).
- `m_deh.f90`: chapter 16 §16.2 (game/edition/version), chapter 15 (DEHACKED), 01 §1.4 added-file checks.
  (ARCH earlier said `deh.f90` submodule; it is this normal module.)
- `m_argv.f90`: command line words (01 §1.2: case-insensitive, first occurrence, @response files), IWAD search (01 §1.3).
- `m_play.f90`: INTERFACE module of the playsim. Implementations are SUBMODULES of m_play, one file per area:
  `p_tick.f90` (done: p_ticker, p_runthinkers, p_levelruns), `p_setup.f90` (done: p_setuplevel = 03 §3),
  `p_action.f90` (done: p_callaction dispatcher), and stubs to fill: `p_mobj.f90` `p_user.f90` (04), `p_map.f90`
  `p_sight.f90` (05), `p_enemy.f90` (06), `p_weapon.f90` `p_inter.f90` (07), `p_spec.f90` `p_floor.f90` `p_doors.f90`
  `p_ceilng.f90` `p_plats.f90` `p_lights.f90` `p_switch.f90` `p_telept.f90` (08). Each stub file's header names its sections.
- Other subsystems follow the same pattern: interface module + submodule(s): renderer `m_render.f90` + `r_*.f90` (09),
  UI `m_ui.f90` + `st_*.f90, hu_*, am_*, mn_*, wi_*, f_*` (10), sound `m_sound.f90` + `s_*.f90` (11), game loop
  `m_game.f90` + `g_*.f90` (01, 12 demos/saves, 16, variant), system `m_sys.f90` + `i_sdl.f90` (SDL2), `main.f90`.
  Interface modules should only `use` m_defs (and m_fixed/gen_tables), so submodules of any area can use any interface.
- `main.f90` (currently minimal; the game-loop agent owns it): startup order of 01 §1.1 steps 1-3, then `-testload`
  (loads every map of the IWAD, prints counts). Keep the startup calls:
  `m_init_args; init_texts; m_find_iwad; w_addfile; d_identify; d_apply_version_patches; -file w_addfile...;
  d_check_added_files; d_init_data`.

### How to add a procedure / submodule
1. Add the interface to the interface module with Edit (never rewrite m_play.f90 wholesale; others edit it too):
   `module subroutine p_foo(mo)` ... `end subroutine p_foo` inside the `interface` block, with a `!>` comment naming the
   spec section.
2. Implement it in a submodule: `submodule (m_play) p_area` ... `contains` ... `module procedure p_foo` ... `end procedure`.
   Inside a submodule everything of m_play (and through it m_defs, m_fixed, gen_tables) is visible; `use m_data`,
   `use m_wad` etc. explicitly where needed (as in p_setup.f90).
3. Private helpers of an area may simply be `contains` procedures of the submodule (not visible to others).
4. A new file is picked up automatically by the Makefile (submodule), a new module must be added to `MODULES`.

## Rules for everyone
- Exact integer semantics: 32-bit wrap (int32 + -fwrapv), division truncates toward zero (Fortran `/`), "halving"/shift
  right is `shifta` (or `sar`), logical right shift of angles is `shiftr`, remainder is `mod` (sign of dividend) -- check
  each spec statement. "Size" of a number is `iabs32` (abs(MININT) = MININT).
- Count every random draw exactly as spec says. **Never put two `p_random()` calls in one expression** (Fortran
  evaluation order is unspecified): use temporaries or `p_subrandom()` (first minus second).
- Exactly one draw per object creation is inside p_spawnmobj.
- Commit with git as you go (small commits). Run `make` before committing; if another area's file doesn't compile
  because of in-progress work, don't edit it, just retry later.
- Test programs go under `tests/test_*.f90` (run by `make test`), scripts under `tools/`.
- Fatal error (00 §5): `call i_error('message')` (stderr, exit status 1; calls the procedure pointer `fatal_hook` first if set).

## API reference

### Index conventions (important)
| Thing | Arrays | Base | "none" |
|---|---|---|---|
| map elements: vertexes, sectors, sides, lines, segs, subsectors, nodes, mapthings | `vertexes(0:n-1)` ... | **0** (numbers of the map file) | **-1** |
| objects (mobjs), thinkers, movers (doors, floors, ...) | `mobjs(1:)`, `doors(1:)` ... | **1** | **0** |
| players | `players(0:3)` | 0 | `mobj%player` = 0 none, else player number + 1 |
| states, types (MT_), sprites, sounds, music | as in the json files | 0 | 0 = state "none" / no sound |
| texture numbers | `textures(0:numtextures-1)` | 0 | 0 = no texture |
| flat numbers | lump - firstflat | 0 | – |

`sectors(numsectors)` exists: it is the made-up sector of 03 §2.5 (floor 1675863, ceiling 7341812, all else 0),
used as `segs(i)%backsector` for two-sided segs without a back side.

### gen_tables (generated; names from the spec labels)
- Counts: `NUMSTATES=967, NUMMOBJTYPES=137, NUMSPRITES=138, NUMWEAPONS=9, NUMSFX=109, NUMMUSIC=68, NUMTEXTS, NUMACTIONS=74`.
- Constants from labels (non-alphanumerics -> `_`, upper case): `S_<state label>` (e.g. `S_PLAYER`=149,
  `S_PLAYER_CHASE_1`=150, `S_BULLET_PUFF_3`), `MT_<type label>` (`MT_PLAYER`, `MT_ZOMBIEMAN`, `MT_IMP_SHOT`,
  `MT_TELEPORT_FOG`, `MT_ROCKET`, `MT_BARREL`...), `SPR_<name>`, `SFX_<name>` (`SFX_PISTOL`, `SFX_OOF`, `SFX_TELEPT`...),
  `MUS_<name>` (`MUS_E1M1`, `MUS_RUNNIN`...), `WP_<label>` (`WP_FIST`..`WP_SUPER_SHOTGUN`, = 0..8),
  `TXT_<key>` (texts.json keys, e.g. `TXT_PICKUP_GREEN_ARMOR`, `TXT_ASK_NIGHTMARE`, `TXT_TITLE_E1M1`),
  `ACT_<action label>` (e.g. `ACT_WEAPON_READY`, `ACT_LOOK_FOR_A_TARGET`; 0 = none). The action procedure is
  `a_<same in lower case>` (e.g. `a_weapon_ready(pn, psp)`, `a_look_for_a_target(mo)`).
  (ARCH earlier proposed `A_xxx` constants; they would clash with the procedure names, Fortran ignores case.)
- Object flags `MF_<flags.json label>` -- spec labels, NOT the original MF_ names: `MF_PICKUP`=1 (original MF_SPECIAL),
  `MF_SOLID`, `MF_SHOOTABLE`, `MF_NOT_IN_SECTOR_LIST`, `MF_NOT_IN_BLOCKMAP`, `MF_AMBUSH`, `MF_JUST_HURT`,
  `MF_JUST_ATTACKED`, `MF_HANGS_FROM_CEILING`, `MF_NO_GRAVITY`, `MF_CROSSES_LEDGES` (dropoff), `MF_PICKS_UP_ITEMS`
  (original MF_PICKUP), `MF_NO_CLIPPING`, `MF_SLIDES`, `MF_FLOATS`, `MF_TELEPORTING`, `MF_MISSILE`, `MF_DROPPED`,
  `MF_SHADOWED`, `MF_NO_BLOOD`, `MF_CORPSE`, `MF_ADJUSTING_HEIGHT` (infloat), `MF_COUNTS_AS_KILL`, `MF_COUNTS_AS_ITEM`,
  `MF_CHARGING` (skullfly), `MF_NOT_IN_DEATHMATCH`, `MF_COLOR` (translation bits), `MF_TRANSSHIFT`=26.
- `states(0:966)` of `state_t`: `sprite, frame (picture number + FF_FULLBRIGHT=32768 if bright; FF_FRAMEMASK=32767),
  tics (-1 forever), action (ACT_ id), nextstate, misc1, misc2` (x/y offset of weapon pictures). Variables (DEHACKED and
  fast monsters change them).
- `mobjinfo(0:136)` of `mobjinfo_t`: `doomednum (-1 none), spawnstate, spawnhealth, seestate, seesound, reactiontime,
  attacksound, painstate, painchance, painsound, meleestate, missilestate, deathstate, xdeathstate (gib), deathsound,
  speed (monsters whole units, missiles raw), radius, height (raw), mass, damage, activesound, flags, raisestate`.
  Sounds are SFX numbers (0 none), states are numbers (0 none).
- `weaponinfo(0:8)`: `ammo (0 bullets,1 shells,2 cells,3 rockets,5 none), upstate, downstate, readystate, atkstate,
  flashstate`.
- `sfxinfo(0:108)`: `name (lump 'DS'//name), priority, link (sound it plays instead, 0 none), pitch, volume`.
- `musicnames(0:67)` (lump 'D_'//name), `sprnames(0:137)`.
- `switch_off/switch_on/switch_game(1:40)`, `animdef_istexture/first/last/speed(1:22)` (raw json; use the startup lists
  in m_defs instead: `switchlist`, `anims`).
- Tables: `finesine(0:10239)`, `finetangent(0:4095)`, `tantoangle(0:2048)`, `rndtable(0:255)`, `gammatable(0:255,0:4)`.
- Texts: `get_text(TXT_xxx)` current text (patched), `get_text_by_key('pickup green armor')`, `text_id(key)`,
  `texts(i)%key/patch/orig/text`. `init_texts()` must run first (main does; the getters also do it lazily).

### m_fixed
`MAXINT, MININT, FRACBITS=16, FRACUNIT, ANG45, ANG90, ANG180, ANG270, ANG1, ANGLETOFINESHIFT=19, FINEANGLES, FINEMASK,
SLOPERANGE, DBITS`.
`fixedmul(a,b)`, `fixeddiv(a,b)` (02 §3 incl. overflow rule; MININT/0 fatal), `wrap32(i64)`, `u32(a)` (unsigned value as
int64), `ult ugt ule uge ucmp udiv` (unsigned), `iabs32`, `sar/shr/shl` (arith. right / logical right / left shift),
`fineidx(angle)` (0..8191), `fsin(angle)`, `fcos(angle)`, `finecosine(i)`, `finesine_x(i)`/`finetangent_x(i)` (reads before
/ past a table per 02 §4), `along_x(len,angle)`, `along_y(len,angle)`, `slopediv`, `point_to_angle(x1,y1,x2,y2)` (02 §5),
`approx_distance(dx,dy)` (02 §6), `point_to_dist(viewx,viewy,x,y)` (02 §7, renderer).
Random: `p_random()` (game), `m_random()` (display), `p_subrandom()` (two draws, first-second), `m_clearrandom()`;
positions `prndindex`, `rndindex`.

### m_defs: constants
`MAXPLAYERS, TICRATE`, editions `GM_SHAREWARE/REGISTERED/RETAIL/COMMERCIAL`, games `GAME_DOOM/DOOM2/TNT/PLUTONIA/CHEX/HACX`,
versions `GV_1_2 < GV_1_5 < GV_1_666 < GV_1_7 < GV_1_8 < GV_1_9 < GV_HACX < GV_ULTIMATE < GV_FINAL < GV_FINAL2 < GV_CHEX`
(16.1 order, compare with < / >=), `GS_LEVEL/INTERMISSION/FINALE/DEMOSCREEN`, `GA_*` pending changes, `SK_BABY..SK_NIGHTMARE`,
`MAPBLOCKSHIFT, MAPBLOCKSIZE, MAXRADIUS, GRAVITY, MAXMOVE, STOPSPEED, FRICTION, VIEWHEIGHT, USERANGE, MELEERANGE,
MISSILERANGE, FLOATSPEED, ONFLOORZ, ONCEILINGZ`, `BOXTOP=0,BOXBOTTOM=1,BOXLEFT=2,BOXRIGHT=3`, line flags `ML_*`,
`ST_HORIZONTAL/VERTICAL/POSITIVE/NEGATIVE`, `NF_SUBSECTOR`, thing options `MTF_*`, `PST_LIVE/DEAD/REBORN`,
`PS_WEAPON=0, PS_FLASH=1`, powers `PW_*` (0..5) and durations, cards `IT_*` (0..5), `WP_NOCHANGE=10`, ammo `AM_*`,
`maxammo_default, clipammo`, cheats `CF_NOCLIP/GODMODE/NOMOMENTUM`, buttons `BT_*` (incl. variant `BT_WAIT=64`) and
`BTS_*`, directions `DI_*`, mover types: doors `DR_*`, floors `FL_*`, stairs `STAIRS_*`, ceilings `CL_*`, lifts `PL_*` and
phases `PLAT_UP/DOWN/WAITING/INSTASIS`, `RES_OK/CRUSHED/PASTDEST`, limits `MAXCEILINGS, MAXPLATS, MAXBUTTONS, BUTTONTIME,
MAXLINEANIMS, BODYQUESIZE, ITEMQUESIZE, MAX_DM_STARTS`, `SW_TOP/MIDDLE/BOTTOM`, thinker kinds `TH_*`.
All numeric codes follow the spec's numbering (e.g. door types = 08 §5.2 table).

### m_defs: types (fields mirror the original structs; units: fixed = raw 1/65536)
- `vertex_t`: x, y.
- `sector_t`: floorheight, ceilingheight, floorpic, ceilingpic, lightlevel, special, tag, soundtraversed (noise),
  soundtarget (mobj), blockbox(0:3) (cell range), soundorg_x/y (center, 03 §2.8), validcount, thinglist (first mobj),
  specialdata (attached mover = **thinker id**, 0 none), linecount, firstline (index into `linebuffer`: the sector's lines
  are `linebuffer(firstline : firstline+linecount-1)`; all lists are consecutive, so reading on past a list continues in the
  next sector's, decision 32), bbox(0:3).
- `side_t`: textureoffset, rowoffset (fixed), toptexture, bottomtexture, midtexture, sector.
- `line_t`: v1, v2, dx, dy, flags, special, tag, sidenum(0:1) (-1 none), bbox(0:3), slopetype, frontsector, backsector
  (-1 none; from the back side only, not the two-sided flag), validcount, specialdata.
- `seg_t`: v1, v2, offset, angle, sidedef, linedef, side (0/1), frontsector, backsector (-1 none, `numsectors` = made-up).
- `subsector_t`: sector, numlines, firstline. `node_t`: x, y, dx, dy, bbox(0:3, 0:1), children(0:1) (NF_SUBSECTOR bit).
- `mapthing_t`: x, y, angle, type, options (raw map values).
- `mobj_t`: x, y, z, snext/sprev (sector list), bnext/bprev (cell list), angle, sprite, frame, subsector, floorz,
  ceilingz, radius, height, momx/momy/momz, validcount, type (MT_), tics, state, flags, health, movedir, movecount,
  target, reactiontime, threshold (loyalty), player (0 / pn+1), lastlook (next player), spawnpoint (mapthing_t), tracer,
  thinker (its thinker id), removed (logical), blockcell (cell index it is linked in, -1 none; free for p_map's use).
- `ticcmd_t`: forwardmove, sidemove, angleturn, consistancy, chatchar, buttons.
- `pspdef_t`: state (0 empty), tics, sx, sy.
- `player_t`: mo, playerstate, cmd, viewz (eye height in the level), viewheight (above feet), deltaviewheight, bob,
  health, armorpoints, armortype, powers(0:5), cards(0:5) logical, backpack, frags(0:3), readyweapon, pendingweapon,
  weaponowned(0:8), ammo(0:3), maxammo(0:3), attackdown, usedown, cheats, refire, killcount, itemcount, secretcount,
  message (allocatable string), damagecount (red flash), bonuscount (pickup flash), attacker, extralight,
  fixedcolormap, colormap, psprites(0:1), didsecret, turbo_marked.
- `wbstartstruct_t` / `wbplayerstruct_t` (intermission info, original wbstartstruct_t; epsd/last/next are 0-based).
- Movers (1-based pools, each has `thinker`): `door_t` (type, sector, topheight, speed, direction, topwait,
  topcountdown), `floormove_t` (type, crush, sector, direction, newspecial, texture, floordestheight, speed),
  `ceiling_t` (type, sector, bottomheight, topheight, speed, crush, direction, tag, olddirection), `plat_t` (sector, speed,
  low, high, wait, count, status, oldstatus, crush, tag, type), `lightflash_t` (sector, count, maxlight, minlight, maxtime,
  mintime), `strobe_t` (sector, count, minlight, maxlight, darktime, brighttime), `glow_t` (sector, minlight, maxlight,
  direction), `fireflicker_t` (sector, count, maxlight, minlight).
- `button_t` (line (-1 free), where, btexture, btimer, soundsector), `anim_t` (istexture, picnum, basepic, numpics,
  speed), `divline_t` (x, y, dx, dy), `intercept_t` (frac, isaline, line, thing).

### m_defs: global state
- Identification/options: `gamemode, gamemission, gameversion, modifiedgame, iwadfile`, `gamestate, oldgamestate,
  wipegamestate, gameaction, gameskill, gameepisode, gamemap, prevskill, startskill/episode/map, autostart, d_skill/
  d_episode/d_map, gametic, leveltime, netgame, solonet, deathmatch (0/1/2), paused, menuactive, automapactive,
  viewactive, usergame, demoplayback, demorecording, timingdemo, singledemo, netdemo, nodrawers, noblit, respawnparm,
  fastparm, nomonsters, devparm, respawnmonsters, nodeh, nocheats, timelimit, turbo_scale, ticdup, consoleplayer,
  displayplayer, playeringame(0:3), players(0:3), secretexit, wminfo, totalkills/items/secret, skytexture, skyflatnum,
  levelstarttic, precache, maxdemo_kb`.
- Variant (game loop owns): `tb_anchor, tb_action, tb_action_tic, tb_repeat_cmd, tb_fire_blocked`.
- Cheats: `cheat_codes(CHT_*)` current sequences, `cheat_len` current length, `cheat_origlen`, `cheat_dehnames`
  (`CHT_MUS, CHT_CHOPPERS, CHT_GOD, CHT_AMMO (idkfa), CHT_AMMONOKEY (idfa), CHT_NOCLIP (idspispopd, "No Clipping 1"),
  CHT_COMMERCIAL_NOCLIP (idclip, "No Clipping 2"), CHT_POWERUP_V/S/I/R/A/L, CHT_BEHOLD, CHT_CLEV, CHT_MYPOS, CHT_MAP`).
- Finale backgrounds: `bgflat_e(1:4), bgflat06, bgflat11, bgflat20, bgflat30, bgflat15, bgflat31, bgcastcall`.
- Map: `numvertexes, numsectors, numsides, numlines, numsegs, numsubsectors, numnodes, nummapthings`, arrays above,
  `linebuffer(0:totallinebuffer-1)`, blockmap `blockmaplump(0:)` (whole lump as signed 16-bit values: [0],[1] origin,
  [2] columns, [3] rows, [4+cell] offset of the cell's list in blockmaplump, lists end with -1), `bmaporgx, bmaporgy`
  (fixed), `bmapwidth, bmapheight`, `blocklinks(0:w*h-1)` (first mobj per cell, 0 none), `rejectmatrix(0:)` (int8,
  padded per decision 22 so bit `a*numsectors+b` is always readable), `rejectlumplen`.
- Objects: `mobjs(:)`, `nummobjs`. Thinker list: `th_next(0:), th_prev(0:), th_kind(0:), th_ref(0:)`, head 0,
  `numthinkers`. Mover pools `doors floors ceilings plats lightflashes strobes glows fireflickers` with counts `num*`.
- Playsim lists: `activeceilings(30), activeplats(30)` (pool indices, 0 free), `buttonlist(16)`, `linespeciallist(64),
  numlinespecials`, `levelTimer, levelTimeCount`, `playerstarts(0:3)` (persist across levels), `deathmatchstarts(10),
  numdeathmatchstarts`, `bodyque(0:31), bodyqueslot`, `itemrespawnque(0:127), itemrespawntime, iquehead, iquetail`,
  `braintargets(:), numbraintargets, braintargeton, brain_easy`.
- Results that outlive rules (05 §0.2): `tmthing, tmflags, tmx, tmy, tmbbox, tmfloorz, tmceilingz, tmdropoffz,
  ceilingline (-1 none), spechit(:)/numspechit (all kept, decision 4; use spechit_add), floatok, crushchange, nofit,
  opentop, openbottom, openrange, lowfloor, attackrange, linetarget (0 none), onground, validcount`.
- Pictures: `firstflat, lastflat, numflats, firstspritelump, lastspritelump, numspritelumps, numtextures,
  texturetranslation(0:numtextures), flattranslation(0:numflats)` (shown picture per number, set by animations),
  `anims(1:numanims)`, `switchlist(1:2*numswitches)` (texture numbers off,on,off,on,... in switches.json order).

### m_defs: helpers
- `pools_reset()` (level start), `pools_reserve(n)`: pools (mobjs, thinkers, movers) grow ONLY there. p_ticker calls
  `pools_reserve(4096)` at the start of each level tic and p_setuplevel after loading the map, so **during a tic the
  arrays never move: `associate (mo => mobjs(id))` and pointers into pools are safe within a tic, but not across
  pools_reserve**. (`mobj_alloc`/`new_*` still grow in an emergency.)
- `mobj_alloc()` -> new id with default fields (no thinker, not linked). p_spawnmobj must do
  `id = mobj_alloc(); ... mobjs(id)%thinker = th_add(TH_MOBJ, id)`.
- Removing an object: `mobjs(id)%removed = .true.; call th_remove(mobjs(id)%thinker)` (+ unlinking etc. per 04 §3.2).
  The slot is never reused during the level, so references see the values at removal (04 §1.3).
- Thinker list: `th_add(kind, ref)` appends (order of creation), `th_remove(id)` marks removed (kind TH_REMOVED),
  `th_unlink(id)` (p_runthinkers only), iterate `t = th_first(); do while (t /= 0); if (th_kind(t) == TH_MOBJ) ...;
  t = th_next(t); end do`, or `t = th_next_mobj(t)` (live objects only; start with t = 0).
- Movers: `new_door() new_floor() new_ceiling() new_plat() new_lightflash() new_strobe() new_glow() new_fireflicker()`
  return a pool index with default (0) fields and the thinker already appended. To end a mover: `th_remove(x%thinker)`
  (and clear `sectors(s)%specialdata` where 08 §0.3 says). Paused ceilings/lifts stay in the list; `t_moveceiling` /
  `t_platraise` simply do nothing while paused (direction 0 / PLAT_INSTASIS).
- `spechit_add(line)`, `i_error(msg)`, `itoa(i)`, `upper(s)`, `name8(s)` (8-letter upper-case lump-style name),
  `mobj_playernum(id)` (-1 if not a player's body).

### m_wad
`lumpinfo(0:numlumps-1)` (`name` upper case, `rawname` case kept, `filepos, size, file`), `w_addfile(path)` (03 §1.2;
non-.wad file = one lump), `w_checknumforname(name)` (last match, -1), `w_getnumforname(name)` (fatal if missing),
`w_findfirst(name)`, `w_lumplength(l)`, `w_lumpname(l)`, `w_lump(l)` -> `integer(int8), pointer :: p(:)` 0-based view of
the lump bytes (no copy), `w_filedata(l)` 0-based view of the lump's whole file (lump starts at `lumpinfo(l)%filepos`),
readers `rd_u8 rd_s8 rd_u16 rd_s16 rd_s32 (p, ofs)` (little-endian, 0-based offsets), `rd_name(p, ofs, n)`,
`w_read_file(path, buf, ok)` (whole file into an int8 array, for demos/saves too).

### m_data
- `d_init_data()`: PLAYPAL, COLORMAP, translations, textures, flats, sprites, switch list, animation cycles, skyflatnum.
- `d_loadmap(lumpnum)`: everything of 03 §2 (called by p_setuplevel). `map_lumpname(episode, map)` ('MAPxx'/'ExMy').
- `playpal(0:2, 0:255, 0:13)` (rgb, color, palette), `colormaps(0:255, 0:33)` (int8), `translationtables(0:255, 1:3)`
  (int8; players 1..3).
- Textures: `textures(0:numtextures-1)` of `texture_t` (name, width, height, widthmask, patchcount, patches(:) (originx,
  originy, patch lump), columnlump(0:w-1) (-1 = put together), columnofs(0:w-1), compositesize, composite(0:) incl. the
  tail of 09 §7). `r_texcolumn(tex, col, src, ofs)`: column bytes are `src(ofs+i)` (src = whole patch file or the
  composite buffer; read 0 past `ubound(src)`); masked walls read strips from `ofs-3`. `r_texcolumn_fill(tex, col, buf)`
  copies with those rules. col is used as given (apply `widthmask` for walls yourself).
  `r_texturenumforname(name)` (fatal), `r_checktexturenumforname(name)` (-1; '-' = 0), `r_flatnumforname(name)` (fatal),
  `flat_lump(flatnum)` (lump to draw, after flattranslation).
- Sprites: `sprites(0:137)` of `spritedef_t` (numframes, frames(0:numframes-1) of `spriteframe_t`: rotate (0 one view, 1
  eight), lump(0:7) absolute lump numbers (view 1 = index 0), flip(0:7)). Patch headers (width, offsets) are read from
  the lump with rd_s16.
- `r_pointonside(x, y, node)` and `r_pointinsubsector(x, y)` (05 §1.3).

### m_deh, m_argv
`d_identify(iwadpath, gameversion_opt, pack_opt)`, `d_apply_version_patches(iwadpath)`, `deh_apply_text(bytes)`,
`d_check_added_files()`, `version_name(gv)`. `m_init_args()`, `myargc`, `myargv(i)`, `m_checkparm(name)` (index or 0),
`m_checkparmwithargs(name, n)`, `m_arg_after(name)` (next word or ''), `m_find_iwad(name)`, `m_progdir()`.

### m_play (playsim interface; see the file for every signature and its spec section)
Tick: `p_ticker` (one level tic; the caller decides if it runs), `p_runthinkers`, `p_levelruns()` (01 §3.1 steps 1-2).
Level: `p_setuplevel(episode, map)` = 03 §3 (caller does the sound part, step 3, right before it).
Actions: `p_callaction(action, mo, pn, psp)` dispatches `ACT_xxx` to `a_xxx(mo)` or `a_xxx(pn, psp)`; p_setmobjstate and
p_setpsprite call it.
04: `p_spawnmobj(x,y,z,type)`, `p_removemobj`, `p_setmobjstate(mo,state)`, `p_mobjthinker`, `p_xymovement`,
`p_zmovement`, `p_nightmarerespawn`, `p_respawnspecials`, `p_spawnmapthing(mt)`, `p_spawnplayer(mt)`, `p_playerreborn(pn)`,
`p_checkspot(pn,mt)`, `p_deathmatchspawnplayer(pn)`, `p_rebornnet(pn)`, `p_spawnpuff`, `p_spawnblood`,
`p_checkmissilespawn`, `p_explodemissile`, `p_spawnmissile(source,dest,type)`, `p_spawnplayermissile(source,type)`,
`p_playerthink(pn)`, `p_thrust(pn,angle,move)`, `p_calcheight`, `p_deaththink`.
05: `p_pointonlineside`, `p_pointondivlineside`, `p_boxonlineside`, `p_makedivline`, `p_interceptvector`,
`p_lineopening`, `p_unsetthingposition`, `p_setthingposition`, `p_blocklinesiterator(x,y,func)`,
`p_blockthingsiterator(x,y,func)`, `p_pathtraverse(x1,y1,x2,y2,flags,trav)` (abstract interfaces `line_iter_f`,
`thing_iter_f`, `traverser_f`; `PT_ADDLINES/ADDTHINGS/EARLYOUT`), `p_checkposition`, `p_trymove`, `p_teleportmove`,
`p_slidemove`, `p_aimlineattack`, `p_lineattack`, `p_uselines(pn)`, `p_radiusattack(spot,source,damage)`,
`p_changesector(sector,crunch)`, `p_checksight(t1,t2)`.
06: `p_noisealert`, `p_checkmeleerange`, `p_checkmissilerange`, `p_move`, `p_trywalk`, `p_newchasedir`,
`p_lookforplayers`, object actions `a_*(mo)`.
07: `p_setpsprite(pn,position,state)`, `p_setuppsprites`, `p_movepsprites`, `p_dropweapon`, `p_bringupweapon`,
`p_checkammo`, `p_fireweapon`, weapon actions `a_*(pn,psp)`, `a_bfg_rays(mo)`, `p_giveammo(pn,ammo,num)`,
`p_giveweapon(pn,weapon,dropped)`, `p_givebody`, `p_givearmor`, `p_givecard`, `p_givepower`,
`p_touchspecialthing(special,toucher)`, `p_killmobj(source,target)`, `p_damagemobj(target,inflictor,source,damage)`.
08: `getside`, `getsector`, `twosided`, `getnextsector`, `p_find*surrounding`, `p_findnexthighestfloor`,
`p_findminsurroundinglight`, `p_findsectorfromlinetag(ld,start)` (-1 = none, start = -1 to begin),
`p_crossspecialline(linenum,side,thing)`, `p_shootspecialline`, `p_usespecialline`, `p_playerinspecialsector`,
`p_updatespecials` (end of tic: level timer, animations, scrolling walls, buttons), `p_spawnspecials`, `t_moveplane`,
`t_movefloor`, `ev_dofloor`, `ev_buildstairs`, `ev_donut`, `t_verticaldoor`, `ev_dolockeddoor`, `ev_dodoor`,
`ev_verticaldoor`, `p_spawndoorclosein30`, `p_spawndoorraisein5mins`, `t_moveceiling`, `ev_doceiling`,
`p_add/removeactiveceiling`, `p_activateinstasisceiling`, `ev_ceilingcrushstop`, `t_platraise`, `ev_doplat`,
`p_add/removeactiveplat`, `p_activateinstasis(tag)`, `ev_stopplat`, `t_lightflash`, `t_strobeflash`, `t_glow`,
`t_fireflicker`, `p_spawnlightflash`, `p_spawnstrobeflash(sec,fastorslow,insync)`, `p_spawnglowinglight`,
`p_spawnfireflicker`, `ev_startlightstrobing`, `ev_turntaglightsoff`, `ev_lightturnon(ld,bright)`,
`p_changeswitchtexture(ld,useagain)`, `p_startbutton`, `ev_teleport(ld,side,thing)`.
Sounds from the playsim go through the sound interface module (m_sound, to be created by the sound agent); until it
exists, leave a `! SOUND: s_startsound(mo, SFX_xxx)` comment at the place (sounds never affect the game state, but the
ones that make display draws must happen in order, 11 §3).

## Known gaps of the foundation
- 03 §1.2 `~file` (re-read at each level start) is not implemented.
- main.f90: startup steps 1-3 (settings are read first), then `d_doommain` (m_game) does the rest.

## Sound calls (m_sound, chapter 11)
Interface module `m_sound` (compiled before m_play): `s_startsound(mo, sfx)` (mo = mobj id, 0 = no origin),
`s_startsound_sector(sec, sfx)` (origin = sector sound spot), `s_startsound_xy(x,y,sfx)`, `s_stopsound(mo)`,
`s_changemusic(mus, looping)`, `s_start_level()`, `s_updatesounds(listener)`, `s_pausesound/s_resumesound`.
Playsim/UI: `use m_sound` in the submodule and call these directly (currently stubs in s_sound.f90).

## Screens (m_video)
`m_video` (normal module, before m_sound/m_play): `screens(0:319,0:199,0:4)` int8 palette indices, `usegamma`,
`cur_palette`. Renderer agent owns it and adds patch-drawing helpers (v_drawpatch etc., 09 §1.2) here; UI uses them.

## Chapter 08 (sectors and specials) -- p_spec p_floor p_doors p_ceilng p_plats p_lights p_switch p_telept
- Entry points for others: `p_crossspecialline(line, side, mo)` (p_map, after a move; side = side the center came FROM),
  `p_usespecialline(mo, line, side)` (p_map use trace / monsters: returns success), `p_shootspecialline(mo, line)` (shots,
  before deciding whether the line stops them), `p_playerinspecialsector(pn)` (p_playerthink, only if the sector special
  /= 0; it re-checks), `p_updatespecials()` (p_ticker end of tic), `p_spawnspecials()` (p_setuplevel step 10).
- Exits: specials 11/52 (and sector 11, the deathmatch timer) set `secretexit=.false.; gameaction=GA_COMPLETED`; 51/124 set
  `secretexit` (false in a Doom II file without MAP31) and `gameaction=GA_COMPLETED`. The game loop acts on it next tic.
- Level timer uses `timelimit` (minutes; game loop sets it from -timer/-avg) and `deathmatch`.
- Moving planes call `p_changesector(sector, crush /= 0)` (ch05); `t_moveplane` returns RES_OK/CRUSHED/PASTDEST.
- Attached mover = `sectors(s)%specialdata` = thinker id; cleared whenever a door/floor/ceiling/lift ends.
- Paused ceilings/lifts stay in the thinker list and do nothing (direction 0 / PLAT_INSTASIS).
- Key messages go to `players(pn)%message` (TXT_NEED_*_KEY_FOR_DOOR / _FOR_SWITCH), `oof` via `s_startsound(0, SFX_OOF)`.
- Switch sounds: on use from `buttonlist(1)%soundsector` (no position if place 1 free); on return
  `s_startsound_xy(btimer of the next place, 0, SFX_SWTCHN)` (decision 29). Sound agent: each button place is meant to be a
  sound source of its own (a new return sound on the same place replaces the old one).
- Version rules implemented: 16.5.10-16.5.15 via `gameversion < GV_1_5` (1.2) and `gameversion == GV_FINAL` (teleport).
- Test: tests/test_specials.f90 (re-runs itself once per IWAD; drives movers with its own mover-only tic loop).

## Chapter 09 (renderer) -- m_video (shared), m_render (interface) + r_main.f90 (submodule)
- m_video: `v_drawpatch(x,y,scrn,lump)` (09 §1.2: offsets applied, off-screen = fatal), `v_drawpatchflipped`,
  `v_drawpatchname(x,y,scrn,'NAME')`, `v_patch_width/height/leftoffset/topoffset(lump)`, `v_copyrect`, `v_drawblock`,
  `v_getblock`, `v_tileflat(scrn,flatlump,x,y,w,h)` (64x64 grid from the screen corner; finale backgrounds too),
  `v_screen_rgb(rgb(0:2,0:319,0:199))` / `v_palette_lut(lut(0:2,0:255))` (screen 0 through `cur_palette` + `usegamma`,
  low 2 bits cleared, 09 §1.3; for the SDL window), `v_write_ppm(fname,ok)`, `v_write_bmp(fname,ok)`,
  `v_devparm_dots(n)`. Melt (09 §14.2 / 10 §7): `wipe_start_screen()` before drawing the new picture (keeps screen 0 in
  screen 2), draw the new picture (with menu), `wipe_end_screen()` (keeps it in screen 3, puts the old one back, makes
  the 320 m_random draws), then per refresh `done = wipe_do_melt(tics)` (>= 1 step; composes screen 0), draw the menu,
  show; the melt ends with the first refresh that returns .true.. Screens: 0 shown, 1 border backing (renderer),
  2/3 melt, 4 free (status bar background).
- m_render: settings `setblocks` (3..11), `setdetail` (0/1), `setsizeneeded`; `r_setviewsize(blocks,detail)` requests,
  `r_executesetviewsize()` applies (10 §0.4 step 1; also refills screen 1 border backing) -- the game loop calls it at the
  start of a picture when `setsizeneeded` and then sets its border counter to 3 (09 §14.1).
  Current view: `r_viewblocks r_detailshift r_scaledviewwidth r_viewwidth r_viewheight r_viewwindowx r_viewwindowy`.
- `r_init()` after d_init_data. `r_renderplayerview(pn)` draws walls, flats, sky, sprites, masked walls and the weapon
  into screen 0 (09 §13 steps 2-6; caller checks level/automap/gametic). `viewangleoffset` (ANG90/ANG270 for
  -left/-right; nonzero = no weapon).
- `r_choosesky()`: decision 11 / 01 §4.1 step 10 -- the game loop must call it in G_InitNew and after loading a game
  (sets `skytexture` from gamemode/gameepisode/gamemap); NOT at every level start.
- Border: `r_drawviewborder()` copies the border (rows 0..167 outside the view) from screen 1; `r_videoerase(ofs,count)`
  = R_VideoErase (linear offset y*320+x, screen 1 -> 0) for 10 §0.5 message-line restores. `r_fillbackscreen()` redraws
  screen 1 (called by r_executesetviewsize). The counter logic of §14.1 belongs to the game loop.
- `r_screenshot(fname, ok)`: .bmp -> BMP, else PPM (01 §3.2 screen shot).
- The renderer sets `ML_MAPPED` on lines it draws (automap). It reads sector thing lists (`thinglist`/`snext`),
  `mobj%sprite/frame/angle/flags (MF_SHADOWED, MF_COLOR)/x/y/z/subsector`, player `mo, viewz, extralight,
  fixedcolormap, powers(PW_INVISIBILITY), psprites(:)%state/sx/sy`, `texturetranslation`, `flattranslation`.
- Test: tests/test_render.f90 (writes PPMs of several views to /tmp/fortdoom_render; env FORTDOOM_IWAD,
  FORTDOOM_RENDER_MAPS="MAP01 MAP07", FORTDOOM_RENDER_OUT). Spawns map things itself as plain sprites (no playsim).

## Chapters 04/05 (playsim objects, player, movement, collision, sight) -- p_mobj, p_user, p_map, p_sight
- Entry points as in m_play (04: p_spawnmobj ... p_spawnplayermissile; 05: p_checkposition, p_trymove, p_teleportmove,
  p_slidemove, p_pathtraverse, p_aimlineattack, p_lineattack, p_uselines, p_radiusattack, p_changesector,
  p_checksight). `p_checksight12` (p_map) = version 1.2 sight (16.5.9), called by p_checksight when gameversion==GV_1_2.
- Removed objects: `p_removemobj` sets `mobjs(id)%removed` and keeps bnext/snext (iterators continue past them,
  05 §2). Calling it twice is a no-op. p_setmobjstate returns .false. if the object was removed (state 0).
  An endless chain of 0-tic states (> 100000) is fatal.
- Results of 05 §0.2 are the m_defs globals (tmthing, tmfloorz, ceilingline, spechit/numspechit, floatok, opentop,
  openbottom, openrange, lowfloor, attackrange, linetarget). Touched lines: `spechit(1:numspechit)` (1-based; the
  count can be -1 after a successful move, decision 27; adding with count -1 only raises the count to 0, as the
  original). p_map uses its own adder (overflow 05 §14.1); `spechit_add` in m_defs doesn't emulate the overflow.
- `bulletslope` (m_defs) is the player's gun slope of 07 (P_BulletSlope) -- ch07 should use this global, because the
  143rd crossing of a trace overwrites it (05 §14.2). §14.2 also changes playerstarts, bmapwidth/height/orgx/orgy.
- `onground` (m_defs) is set by the player's walk / death think (04 §9.4: one value for all players).
- `playerspawn_hook` (m_defs) is called by p_spawnplayer for the local player (ST_Start/HU_Start, 04 §7.1 step 9).
- Reborn: single player = reload the level (game loop). Network: `p_rebornnet(pn)` (G_DoReborn netgame part),
  `p_playerreborn(pn)` = G_PlayerReborn (starting values; called by p_spawnplayer when PST_REBORN).
  Starting values 100 health / 50 bullets are parameters in p_mobj (Misc patch values unsupported, Freedoom has none).
- Missile infighting patch (05 §3.2 step 2) is not supported (vanilla behavior).
- Test: tests/test_play.f90 (freedoom2 MAP01, then re-runs itself for freedoom1 E1M1; FORTDOOM_IWAD to choose):
  1200 scripted tics (walk/turn/strafe/fire/use) + a 45-degree wall-slide check.

## Chapters 06/07 (monsters, weapons, items, damage, death) -- p_enemy, p_weapon, p_inter
- Everything of 06 and 07 incl. all a_* actions (dispatch in p_action.f90 checked against 06 §12 / 07 §10) and the
  version rules 16.5.2-16.5.7 (by `gameversion`/`gamemode`/`gamemission`), Doom II-only rules by `gamemode == GM_COMMERCIAL`.
- **Game loop must call** `p_applyfastmonsters(skill)` at every new game (G_InitNew) BEFORE assigning `gameskill = skill`
  (06 §5.1: halves/doubles states 477-489 and sets the 3 missile speeds; uses `fastparm` and the old `gameskill`).
- Player-side hooks used by p_user (04): `p_movepsprites(pn)` each player tic, `p_setuppsprites(pn)` at level entry,
  `p_touchspecialthing(item, toucher)` from p_map. Messages are put in `players(pn)%message` (texts via `get_text`, so
  DEHACKED-patched: Freedoom's clip text is "Picked up some bullets."). Death of the local player calls `am_stop()` (m_ui).
- "The level ends" (last boss, Icon of Sin) = `secretexit = .false.; gameaction = GA_COMPLETED` (G_ExitLevel).
- Last-boss floors/doors use line 0 with its tag temporarily set to 666/667 as the original's made-up line.
- Rules that need a missing object "as if at 0,0,0" (mancubus volleys / cube without target, BFG rays without shooter)
  use an unlinked dummy from `mobj_alloc()` marked removed (no draw, no thinker); p_spawnmissile/p_aimlineattack get it.
- Icon of Sin target list: `braintargets(1:numbraintargets)` (1-based), `braintargeton` 0-based position, `brain_easy`
  is the never-reset switch.
- Test: `tests/test_combat.f90` (MAP01 of freedoom2: items, damage, all 9 weapons with exact ammo use per 07 §3.8,
  11 monster kinds acting for 700 tics).

## UI (chapter 10): m_ui + st_stuff, hu_stuff, am_map, mn_menu, wi_stuff, f_finale (submodules of m_ui)
`use m_ui` gives the event type, key codes, shared UI variables and all entry points. Test: `tests/test_ui.f90` (draws every
screen into PPM files in `$FORTDOOM_UIOUT`, default /tmp/fortdoom_ui; look at them after changes).
**Startup:** `ui_init()` after `d_init_data` (fonts, graphics, menu tables, `-savedir`, sets `playerspawn_hook`).
**Events** (`type(event_t)`: `type` EV_KEYDOWN/KEYUP/MOUSE/JOYSTICK, `data1..3`; keys as the original: ASCII lower case,
`KEY_RIGHTARROW=174 ...`, F1=187.., F11=215, F12=216, see m_ui): call, until one returns `.true.` (event eaten), in this order
(01 §2.2): `m_responder` (every event, every phase; menu also sees mouse/joystick), then in a level `hu_responder` (chat),
`st_responder` (cheats, never eats), `am_responder` (Tab etc.), then in the finale `f_responder` (cast keys), then the
player controls. Set `ui_gettime` (real time in tics, as I_GetTime) before calling `m_responder` (mouse/joystick waits).
**Per tic:** `m_ticker` every tic (skull; not during a melt). Level, after the game rules (also when paused/stopped/waiting):
`st_ticker` (face, one display draw), `am_ticker` (only does something while the map is open), `hu_ticker`. Intermission:
`wi_ticker` (uses `players(i)%cmd%buttons`; ends by setting `gameaction = GA_WORLDDONE`). Finale: `f_ticker` (sets
`GA_WORLDDONE` when a Doom II text screen is left, starts the cast itself after MAP30).
**Per picture** (10 §0.4): level: `hu_erase` (border behind texts; checks automap/view size itself), then `am_drawer` (if
`automapactive`), `st_drawer(refresh)` (refresh = .true. when the picture begins with a melt; the other conditions of the
complete drawing are tracked inside; also sets `cur_palette`), the 3D view (renderer, only if the map is closed), `hu_drawer`.
Intermission `wi_drawer`, finale `f_drawer`. Then the renderer's view border, `ui_drawpause()` and last `m_drawer()`.
**Starting things:** `wi_start()` (reads the global `wminfo`; sets gamestate/viewactive/automapactive), `f_start()` (reads
`gameepisode, gamemap, gamemission`; sets `gamestate=GS_FINALE`, `gameaction=GA_NOTHING`, music; call for Doom 1 after map 8
(GA_VICTORY) and for the Doom II text screens from the G_WorldDone logic; the game loop does `didsecret` and that choice).
`st_start/hu_start` run through `playerspawn_hook` (already called by p_spawnplayer). `ui_levelcompleted()` at 01 §6.2 (closes
the map, sets the "automap hides the view" mark `am_hidesview`, palette 0). `am_stop()` closes the map (death, Tab); for a
new/loaded game just set `automapactive = .false.` (the cheat key-0 feed then happens at the next opening, as specified).
The game loop must clear `am_hidesview` when a game starts and when the next level is entered after an intermission.
**Requests the UI makes (game loop must act):** `gameaction = GA_NEWGAME` with `d_skill/d_episode/d_map` (menu, idclev);
`gameaction = GA_LOADGAME` with `loadgameslot`; `sendsave = .true.` with `savegameslot`, `savedescription` (24 chars blank
padded, use `len_trim`; the next made command carries the save button, 12 §4.2; afterwards the game says "game saved." by
`players(consoleplayer)%message`); `ui_title_requested` (end game -> D_StartTitle, loop clears it); `ui_quit_requested`
(+ `ui_quit_delay_ms`, wait that long while the sound plays, then exit); `ui_wantmelt` (finale picture / cast: next picture
begins with a melt, loop clears it); `gameaction = GA_SCREENSHOT` (F1 in -devparm); `m_quitrequest()` when the window is
closed. Save file names: `ui_savefilename(slot)` (honours `-savedir`). Chat letters: `hu_nextchatchar()` for each made command
(`cmd%chatchar`), 0 if none. Messages for the local player: `players(consoleplayer)%message = '...'` (or `hu_setmessage(text,
priority)`).
**Settings** the menu changes (public in m_ui, the cfg reader/writer sets and saves them): `screenblocks` (3..11),
`detaillevel` (0/1), `showmessages`, `mouse_sensitivity` (0..9), `sfx_volume`/`music_volume` (0..15; flag `ui_volumechanged`
when the menu moved them), `usegamma` (m_video), `chatmacros(0:9)` ('' = default text). After the menu changes view size or detail
`ui_setsizeneeded = .true.`: the renderer takes the new size at the next picture and clears the flag.
**Screens used:** screen 4 = empty status bar (rows 0..31); `hu_erase` copies the border pattern from screen 1 (renderer must keep
the view border background there, 09 §14.1); everything else draws into screen 0 with `v_drawpatch` & co.
Only on request: `f_start` after `GA_VICTORY`; during the cast `f_responder` eats key downs.

## System and sound (m_sys, m_synth, s_sound.f90) -- ch. 11
`m_sys` (SDL2 via iso_c_binding; the only SDL user) and `m_synth` (music synth, no SDL) are normal modules after m_ui.
Headless = no window/audio device: env `FORTDOOM_HEADLESS` set or `i_set_headless(.true.)` (also automatic if SDL init fails).
- Video: `i_init_graphics([scale=3],[full])` (window 320*scale x 240*scale = 4:3 aspect correction, resizable, title Fortdoom;
  relative mouse grab on unless env `FORTDOOM_NOGRAB`), `i_set_palette(n)` (sets `cur_palette`), `i_finish_update()` (screen 0 ->
  palette+gamma (`v_screen_rgb`) -> texture -> present; no-op headless), `i_grab_mouse(on)`, `i_set_fullscreen(on)`, `i_quit()`.
- Input: `i_start_tic()`/`i_get_events()` poll SDL (+ scripted events) into a queue; `while (i_pop_event(ev)) call g_responder(ev)`.
  Keys = original codes (m_ui KEY_*), no auto-repeat; one EV_MOUSE per poll (buttons bitmask, dx right, dy forward = -SDL yrel).
  Window close or script `quit` -> `i_quit_requested()` true (the loop does the normal quit). `i_request_quit()` sets it too.
- Time: `i_get_time_ms()`, `i_get_time_tics()` (35 Hz, monotonic from first call), `i_sleep_ms(ms)`.
- Script (tests, no person): `i_load_script(file, ok)`; lines `tic keydown <code>`, `tic keyup <code>`, `tic mousemove dx dy`,
  `tic mousedown <b>`, `tic mouseup <b>` (b 0 left,1 right,2 middle), `tic quit`, `#` comments, tic order. The loop calls
  `i_set_script_tic(gametic)` before `i_get_events()`; `i_script_done()` is true after the last line was injected.
- Sound (`m_sound`): at startup (after the WAD is loaded and the args read) `s_init()` (honours -nosound/-nosfx/-nomusic,
  opens the audio device 44100 Hz stereo s16, loads GENMIDI); at exit `s_shutdown()`. Settings `snd_channels` (8),
  `snd_pitchshift` (off) live in m_sound; `sfx_volume`/`music_volume` (0..15) are read from m_ui at the call (music follows
  changes automatically, sfx volume applies to newly started sounds).
  Once per displayed frame call `s_updatesounds(players(consoleplayer)%mo)` (not during the melt) and `s_mix_and_queue()`
  (mixes elapsed/needed time, keeps ~100 ms queued; without a device it mixes and discards so channels still expire).
  `s_startsound*` use `players(consoleplayer)%mo` as listener at call time. All display draws (m_random) of 11 §3 happen
  exactly once per audible sound (not for itemup/tink), independent of -nosound. `s_start_level()` = stop all sounds + level
  music (11 §5.2); other music with `s_changemusic(mus, looping)` (same track = no-op; intro -> introa if present).
  Pause: `s_pausesound()` / `s_resumesound()` (music only). Freedoom music lumps are MIDI (MThd): both MIDI and MUS are played.
- Tests: `tests/test_sys.f90` (headless; writes /tmp/fortdoom_sfx.wav and /tmp/fortdoom_mus.wav; with env FORTDOOM_TEST_WINDOW=1
  and SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy also opens window+audio device).

## Game loop (chapters 01, 12, 16 parts; VARIANT) -- m_game + g_input, g_game, g_demo, g_main
- `m_game` (normal module after m_sys): settings variables (key codes; files store scan codes, table in g_input), input
  state, command queue, title-loop/recording state, variant switches. Interfaces of the submodules:
  `g_input` (01 §2, §8: `g_load_settings/g_save_settings` ($HOME/.config/fortdoom/default.cfg or -config, -extraconfig),
  `g_responder` (01 §2.2 steps 2-6), `g_buildticcmd` (01 §2.5/2.6 incl. wait button 64 = setting `key_wait`, default z)),
  `g_game` (01 §3-7: `g_ticker` = one tic in the order of 01 §3.1, pending changes, `g_initnew`, `g_doloadlevel`,
  completion/next map/par times, `g_doworlddone` (the G_WorldDone part when coming from the intermission), title loop
  `d_starttitle`, the variant `tb_level`), `g_demo` (12: record/playback/timedemo, end rules, version check 16.5.18,
  saved games byte-exact per 12 §5), `g_main` (01 §1.2 options, §1.1 step 5, the loop of §3.5 / §3.6, the picture of
  10 §0.4 with melt, quitting).
- Loop modes: real time (window; commands per 1/35 s time step, at most 3 waiting) or single-tic (one command + one tic per
  round, as fast as possible): -timedemo, headless (`FORTDOOM_HEADLESS`), or a script (`FORTDOOM_SCRIPT`, m_sys format;
  the program ends when the script is done). `FORTDOOM_REALTIME=1` forces real time.
- Developer switches (env): `FORTDOOM_NOVARIANT=1` (plain game, for IWAD demo sync), `FORTDOOM_TBDEBUG=1|2` (variant trace on
  stderr per level tic: RUN/WAIT, action kind and tic, delivered and effective command, angle, anchor, position, health,
  weapon state, owned weapons; 2 also traces every tic without the variant), `FORTDOOM_FRAMEDIR=dir` + `FORTDOOM_FRAMESTEP=n`
  (PPM of every n-th picture), `FORTDOOM_QUITTIC=n`, `FORTDOOM_EXITTIC=n` (level completed at that tic, to test the
  intermission).
- Variant (g_game `tb_level`): decided after commands and pause/save buttons, only when the level would run and it isn't a
  network game. State in m_defs `tb_*`. Anchor := body angle after every running tic, in `g_doloadlevel` and after loading.
  Picture only: until the first running tic of a level the view is drawn at body z + 41 (the eye height is still the mark).
- Screenshots: Print Screen, or F12 when no other player is in the game (otherwise F12 changes the view), F1 with -devparm.
- Tests: `tests/variant/*.script` + `tools/check_variant.py` (see REPORT.md).
