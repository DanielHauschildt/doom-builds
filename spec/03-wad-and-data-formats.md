# 03 — WAD files, map data, level setup, graphics data formats

Sources: `w_wad.c/h`, `doomdata.h`, `p_setup.c`, `p_mobj.c` (`P_SpawnMapThing`,
`P_SpawnPlayer`), `g_game.c` (`G_DeathMatchSpawnPlayer`, `G_CheckSpot`), `r_data.c`,
`r_things.c` (`R_InitSprites`), `r_draw.c` (`R_InitTranslationTables`), `r_defs.h`,
`z_zone.c`.

All multi-byte values in WAD data are **little-endian** (chapter 02 §8). "int16" means
signed two's-complement 16-bit, "uint16" unsigned, "int32" signed 32-bit. Record counts
are always `lumpLength / recordSize` with integer division (trailing bytes ignored).

## 1. WAD container (`w_wad.c`)

### 1.1 Header (`wadinfo_t`, 12 bytes, at file offset 0)

| Offset | Size | Type | Field |
|---|---|---|---|
| 0 | 4 | char[4] | `identification`: `"IWAD"` or `"PWAD"` |
| 4 | 4 | int32 | `numlumps` |
| 8 | 4 | int32 | `infotableofs` — file offset of the directory |

Any other identification → fatal error `"Wad file %s doesn't have IWAD or PWAD id"`.
IWAD and PWAD are handled **identically** by the WAD layer (the distinction only matters
to `D_DoomMain`, chapter 01, which sets `modifiedgame` when `-file` is used).

### 1.2 Directory entry (`filelump_t`, 16 bytes, `numlumps` entries at `infotableofs`)

| Offset | Size | Type | Field |
|---|---|---|---|
| 0 | 4 | int32 | `filepos` — file offset of lump data |
| 4 | 4 | int32 | `size` — bytes |
| 8 | 8 | char[8] | `name`, NUL-padded; **not** NUL-terminated when 8 chars long |

### W_AddFile / W_InitMultipleFiles

- Files are added in command-line order: the IWAD first, then each `-file` argument.
  All lumps go into one global array `lumpinfo[0..numlumps-1]` in file order, directory
  order within a file. Lump numbers are indices into this array.
- A file whose name does **not** end in `"wad"` (last 3 characters, case-insensitive) is
  added as a **single lump** whose data is the whole file and whose name is the
  upper-cased base file name without directory and extension (error if longer than 8
  characters).
- A file name starting with `~` is a development "reload" hack (`W_Reload`, re-reads the
  directory at each level start). Not needed for a reimplementation.
- Each stored name is copied with `strncpy(name, entry.name, 8)`: **every byte after the
  first NUL is forced to 0**; the case of the stored name is **not** changed.
- No files found → fatal `"W_InitFiles: no files found"`.

### W_CheckNumForName / W_GetNumForName

```
int W_CheckNumForName(name):
    key[0..8] := 0
    copy up to 8 chars of name into key, stopping at NUL (strncpy; rest zero)
    key[8] := 0
    uppercase key (toupper on each char until the first NUL)
    for i from numlumps-1 down to 0:              // scan BACKWARDS
        if lumpinfo[i].name[0..7] == key[0..7]:    // 8-byte exact comparison
            return i
    return -1

W_GetNumForName(name): i := W_CheckNumForName(name); if i == -1: fatal "W_GetNumForName: %s not found!"
```

Rules that follow:

- **Last loaded wins**: a PWAD lump replaces an IWAD lump of the same name; within a file
  the later directory entry wins.
- The **query** is upper-cased; the **stored** names are compared byte-exactly. A
  directory entry containing lower-case letters can never be found by name (it is still
  reachable by number — see map lumps, flats and sprites below).
- Names longer than 8 characters are truncated to 8.

### W_LumpLength / W_ReadLump / W_CacheLumpNum / W_CacheLumpName

`W_LumpLength(n)` = directory `size` (error if `n >= numlumps`). Reading copies `size`
bytes from `filepos`; a short read is fatal. Caching is a memory optimisation with no
observable effect. Lump data are read-only to the engine except where noted (`BLOCKMAP`
is byte-swapped in place on big-endian hosts; `THINGS` records are byte-swapped in place
— neither matters on little-endian hosts nor for a reimplementation).

### Marker ranges

Several resources are located by **lump-number ranges** between marker lumps, each found
with `W_GetNumForName` (therefore the **last** marker of that name in the whole lump
list):

| Range | First | Last | Used for |
|---|---|---|---|
| Flats | `F_START` + 1 | `F_END` − 1 | `firstflat`, `lastflat`, `numflats = last − first + 1` |
| Sprites | `S_START` + 1 | `S_END` − 1 | `firstspritelump`, `lastspritelump`, `numspritelumps` |

Everything between the markers counts, including nested zero-length marker lumps
(`F1_START`, `F1_END`, `F2_START`, … in the IWADs); they simply occupy flat numbers.
**Quirk:** a PWAD that contains its own `F_START`/`F_END` (or `S_START`/`S_END`) moves the
whole range to the PWAD, so IWAD flats/sprites fall outside it (vanilla needs merged
WADs). `P_START`/`P_END` are not used by the engine; patches are found by name only.

## 2. Map lumps (`doomdata.h`, `p_setup.c`)

A map is a label lump (`ExMy` or `MAPxx`) followed **by position** by ten lumps. The
engine never checks their names; it uses `labelLump + offset`:

| Offset | Constant | Lump |
|---|---|---|
| 0 | `ML_LABEL` | label |
| 1 | `ML_THINGS` | THINGS |
| 2 | `ML_LINEDEFS` | LINEDEFS |
| 3 | `ML_SIDEDEFS` | SIDEDEFS |
| 4 | `ML_VERTEXES` | VERTEXES |
| 5 | `ML_SEGS` | SEGS |
| 6 | `ML_SSECTORS` | SSECTORS |
| 7 | `ML_NODES` | NODES |
| 8 | `ML_SECTORS` | SECTORS |
| 9 | `ML_REJECT` | REJECT |
| 10 | `ML_BLOCKMAP` | BLOCKMAP |

Label name (`P_SetupLevel`): if `gamemode == commercial`: `"map0%d"` for map < 10 else
`"map%d"` (lower case; the lookup upper-cases it) → `MAP01`…`MAP32`. Otherwise
`"E" + ('0'+episode) + "M" + ('0'+map)` (single characters). The label is found with
`W_GetNumForName` (last one wins, so PWAD maps replace IWAD maps).

### 2.1 THINGS — `mapthing_t`, 10 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `x` (map units) |
| 2 | int16 | `y` |
| 4 | int16 | `angle` (degrees) |
| 6 | int16 | `type` (editor number, `doomednum`) |
| 8 | int16 | `options` (flags) |

`options` bits: `1` `MTF_EASY` (skills baby & easy), `2` `MTF_NORMAL` (medium), `4`
`MTF_HARD` (hard & nightmare), `8` `MTF_AMBUSH` (deaf), `16` not-in-single-player
(spawned only when `netgame`). Other bits are ignored.

### 2.2 LINEDEFS — `maplinedef_t`, 14 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `v1` (vertex index) |
| 2 | int16 | `v2` |
| 4 | int16 | `flags` |
| 6 | int16 | `special` |
| 8 | int16 | `tag` |
| 10 | int16 | `sidenum[0]` (front sidedef) |
| 12 | int16 | `sidenum[1]` (back sidedef, −1 = none) |

Line flag bits (`ML_*`): `1` BLOCKING, `2` BLOCKMONSTERS, `4` TWOSIDED, `8`
DONTPEGTOP, `16` DONTPEGBOTTOM, `32` SECRET (automap: draw as one-sided), `64`
SOUNDBLOCK, `128` DONTDRAW (automap), `256` MAPPED (set at run time when seen).

### 2.3 SIDEDEFS — `mapsidedef_t`, 30 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `textureoffset` |
| 2 | int16 | `rowoffset` |
| 4 | char[8] | `toptexture` |
| 12 | char[8] | `bottomtexture` |
| 20 | char[8] | `midtexture` |
| 28 | int16 | `sector` |

### 2.4 VERTEXES — `mapvertex_t`, 4 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `x` |
| 2 | int16 | `y` |

### 2.5 SEGS — `mapseg_t`, 12 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `v1` |
| 2 | int16 | `v2` |
| 4 | int16 | `angle` (BAM, upper 16 bits) |
| 6 | int16 | `linedef` |
| 8 | int16 | `side` (0 = front, 1 = back) |
| 10 | int16 | `offset` (map units along the linedef to seg start) |

### 2.6 SSECTORS — `mapsubsector_t`, 4 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `numsegs` |
| 2 | int16 | `firstseg` |

### 2.7 NODES — `mapnode_t`, 28 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `x` partition start |
| 2 | int16 | `y` |
| 4 | int16 | `dx` partition direction |
| 6 | int16 | `dy` |
| 8 | int16[4] | `bbox[0]`: right/front child box, order TOP, BOTTOM, LEFT, RIGHT |
| 16 | int16[4] | `bbox[1]`: left/back child box, same order |
| 24 | uint16 | `children[0]` (right / front side, `R_PointOnSide == 0`) |
| 26 | uint16 | `children[1]` (left / back side) |

A child with bit 15 set (`NF_SUBSECTOR = 0x8000`) is subsector `child & 0x7FFF`;
otherwise it is a node index. The root is node `numnodes − 1`. If `numnodes == 0` the map
is a single subsector (`R_PointInSubsector` returns subsector 0).

### 2.8 SECTORS — `mapsector_t`, 26 bytes

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `floorheight` |
| 2 | int16 | `ceilingheight` |
| 4 | char[8] | `floorpic` (flat name) |
| 12 | char[8] | `ceilingpic` |
| 20 | int16 | `lightlevel` |
| 22 | int16 | `special` |
| 24 | int16 | `tag` |

### 2.9 REJECT

A bit array, `numsectors × numsectors` bits, row-major, LSB first:

```
pnum    := s1 * numsectors + s2           // s1 = looker's sector, s2 = target's sector
bytenum := pnum >> 3
bit     := 1 << (pnum & 7)
rejected := (reject[bytenum] & bit) != 0  // 1 = no line of sight possible
```

The lump is used raw (cached, `PU_LEVEL`); its length is **not** checked. IWAD maps
have full-size tables. For a too-short lump the original reads past its end (undefined
memory); a reimplementation should treat missing bytes as 0 and document the divergence.
Use in `P_CheckSight`: chapter 05.

### 2.10 BLOCKMAP

All entries are 16-bit words, read **as int16** (`short*`):

| Word index | Field |
|---|---|
| 0 | `bmaporgx` (map units; engine stores `<< FRACBITS`) |
| 1 | `bmaporgy` |
| 2 | `bmapwidth` (columns) |
| 3 | `bmapheight` (rows) |
| 4 … 4 + w·h − 1 | per-block offset, **in words from the start of the lump** (`blockmaplump`), block index `y*bmapwidth + x` |
| … | block lists: each is `0`, then linedef numbers, then `−1` (`0xFFFF`) |

`blockmap` = `blockmaplump + 4` (the offset table). Block size `MAPBLOCKUNITS = 128`
map units; `MAPBLOCKSHIFT = FRACBITS + 7 = 23`; block of a fixed_t coordinate is
`(coord − bmaporg) >> MAPBLOCKSHIFT`.

**Quirks to preserve** (`P_BlockLinesIterator`, chapter 05):

- Iteration starts **at** the list offset, so the leading `0` word is treated as
  linedef 0: linedef 0 is visited in every block whose list begins with the customary
  `0` (it is usually skipped as already-checked by `validcount` after the first visit).
- Offsets and line numbers are **signed** int16: offsets ≥ 32768 words or linedef
  numbers ≥ 32768 break (not the case in the IWADs).
- The engine never builds a blockmap; the lump is required.

`P_LoadBlockMap` also allocates `blocklinks[bmapwidth*bmapheight]` (thing chains), all
NULL.

## 3. Runtime structures and derived fields (`r_defs.h`)

Load functions convert as follows (all `int16` sign-extended first; `<<FRACBITS` means
multiply by 65536 with wrap):

### P_LoadVertexes
`vertex.x = x << 16`, `vertex.y = y << 16`.

### P_LoadSectors
| Runtime field | Source |
|---|---|
| `floorheight`, `ceilingheight` | `<< 16` |
| `floorpic`, `ceilingpic` | `R_FlatNumForName(name)` (int16 storage) |
| `lightlevel`, `special`, `tag` | copied (int16) |
| `thinglist` | NULL |
| all other fields (`soundtraversed`, `soundtarget`, `validcount`, `specialdata`, `linecount`, `blockbox`, `soundorg`) | 0 / NULL (record zeroed) until `P_GroupLines` |

### P_LoadSideDefs
| Runtime field | Source |
|---|---|
| `textureoffset`, `rowoffset` | `<< 16` |
| `toptexture`, `bottomtexture`, `midtexture` | `R_TextureNumForName(name)` (§5.4; `-` → 0; unknown → fatal) |
| `sector` | `&sectors[sector]` (no range check) |

### P_LoadLineDefs
```
flags, special, tag := copied
v1 := &vertexes[v1]; v2 := &vertexes[v2]
dx := v2.x - v1.x;  dy := v2.y - v1.y
slopetype := dx == 0 ? ST_VERTICAL
           : dy == 0 ? ST_HORIZONTAL
           : FixedDiv(dy, dx) > 0 ? ST_POSITIVE : ST_NEGATIVE
bbox[BOXLEFT]/[BOXRIGHT]   := min/max of v1.x, v2.x   (if v1.x < v2.x then left=v1.x else left=v2.x)
bbox[BOXBOTTOM]/[BOXTOP]   := min/max of v1.y, v2.y
sidenum[0], sidenum[1]     := copied (int16; -1 = none)
frontsector := sidenum[0] != -1 ? sides[sidenum[0]].sector : NULL
backsector  := sidenum[1] != -1 ? sides[sidenum[1]].sector : NULL
validcount := 0; specialdata := NULL
```
`slopetype` enum: `ST_HORIZONTAL = 0`, `ST_VERTICAL = 1`, `ST_POSITIVE = 2`,
`ST_NEGATIVE = 3`. Note: `backsector` is set from `sidenum[1]` regardless of the
`ML_TWOSIDED` flag; the flag is what most game code tests.

### P_LoadSubsectors
`numlines = numsegs`, `firstline = firstseg`, `sector` set later by `P_GroupLines`.

### P_LoadNodes
`x, y, dx, dy << 16`; `bbox[j][k] << 16`; `children[j]` copied as uint16.

### P_LoadSegs
```
v1, v2 := &vertexes[...]
angle  := uint32(int16 angle) << 16       // i.e. uint16 bits in the top half
offset := int16 offset << 16
linedef := &lines[linedef]
sidedef := &sides[linedef.sidenum[side]]
frontsector := sides[linedef.sidenum[side]].sector
backsector  := (linedef.flags & ML_TWOSIDED) ? sides[linedef.sidenum[side ^ 1]].sector : NULL
```
**Quirk:** a seg on a line flagged two-sided whose other `sidenum` is −1 indexes
`sides[-1]` (undefined; does not occur in IWADs). Note that seg `backsector` *does*
depend on `ML_TWOSIDED`, unlike line `backsector`.

### P_GroupLines

```
for each subsector ss:  ss.sector := segs[ss.firstline].sidedef.sector

total := 0
for each line li (index order):
    total++; li.frontsector.linecount++
    if li.backsector != NULL and li.backsector != li.frontsector:
        li.backsector.linecount++; total++

for each sector s (index order):
    M_ClearBox(bbox)
    s.lines := next free slot of a shared buffer
    for each line li (index order):
        if li.frontsector == s or li.backsector == s:
            append li to s.lines
            M_AddToBox(bbox, li.v1.x, li.v1.y)
            M_AddToBox(bbox, li.v2.x, li.v2.y)
    (fatal "P_GroupLines: miscounted" if count != s.linecount)
    s.soundorg.x := (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2     // int32 add, C division (toward zero)
    s.soundorg.y := (bbox[BOXTOP]   + bbox[BOXBOTTOM]) / 2
    // soundorg.z is left 0
    b := (bbox[BOXTOP]    - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;  s.blockbox[BOXTOP]    := min(b, bmapheight-1)
    b := (bbox[BOXBOTTOM] - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;  s.blockbox[BOXBOTTOM] := max(b, 0)
    b := (bbox[BOXRIGHT]  - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;  s.blockbox[BOXRIGHT]  := min(b, bmapwidth-1)
    b := (bbox[BOXLEFT]   - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;  s.blockbox[BOXLEFT]   := max(b, 0)
```

`MAXRADIUS = 32*FRACUNIT`; `>>` arithmetic. `M_AddToBox` with its `else if` (chapter 02
§7) must be used literally. The `/ 2` is a C signed division (rounds toward zero), not
a shift. A sector with no lines keeps a cleared box: `soundorg = ((MININT+MAXINT)/2,
...)` = (0, 0) (since MININT + MAXINT = −1 and −1/2 = 0). `s.lines` order is linedef
index order; it is used by many sector functions (chapter 08), so it matters.

## 4. P_SetupLevel (exact order)

Called by `G_DoLoadLevel` with `(gameepisode, gamemap, 0, gameskill)`.

1. `totalkills = totalitems = totalsecret = wminfo.maxfrags = 0`; `wminfo.partime = 180`.
2. For all 4 players: `killcount = secretcount = itemcount = 0`.
3. `players[consoleplayer].viewz = 1` (marker meaning "first frame"; see `G_CheckSpot`).
4. `S_Start()` (stops sounds, picks music; chapter 11).
5. Free all level memory (`Z_FreeTags(PU_LEVEL, PU_PURGELEVEL-1)`): all mobjs, thinkers,
   map arrays from the previous level.
6. `P_InitThinkers()` (empty thinker list).
7. (`W_Reload()` development hack.)
8. Find the map label; `leveltime = 0`.
9. Load, in this order: **BLOCKMAP, VERTEXES, SECTORS, SIDEDEFS, LINEDEFS, SSECTORS,
   NODES, SEGS**, then cache **REJECT**. (Sidedefs need sectors; linedefs need sides;
   segs need lines and sides.)
10. `P_GroupLines()`.
11. `bodyqueslot = 0`; `deathmatch_p = deathmatchstarts` (empty list).
12. `P_LoadThings()` (§4.1).
13. If `deathmatch`: for `i = 0..3` with `playeringame[i]`: `players[i].mo = NULL`;
    `G_DeathMatchSpawnPlayer(i)` (§4.3).
14. `iquehead = iquetail = 0` (item respawn queue, chapter 07).
15. `P_SpawnSpecials()` (chapter 08; sector specials in sector index order, then line
    specials).
16. `R_PrecacheLevel()` if `precache` (no effect on state; skipped during demo playback).

### 4.1 P_LoadThings

```
for i in 0 .. numthings-1 (lump order):
    mt := record i
    if gamemode != commercial and mt.type in {68, 64, 88, 89, 69, 67, 71, 65, 66, 84}:
        BREAK                       // QUIRK: stops loading ALL remaining things
    P_SpawnMapThing(mt)
```

The Doom II–only types (68 Arachnotron, 64 Arch-vile, 88 Boss Brain, 89 Boss Shooter, 69
Hell Knight, 67 Mancubus, 71 Pain Elemental, 65 Chaingunner, 66 Revenant, 84 Wolf SS)
were meant to be skipped, but the code uses `break`, so in Doom/Ultimate Doom the first
such thing **ends the THINGS loop**. Preserve.

### 4.2 P_SpawnMapThing

```
if mt.type == 11:                                   // deathmatch start
    if fewer than 10 stored: append copy to deathmatchstarts
    return
if mt.type <= 4:                                    // player start (also catches type <= 0: QUIRK, out-of-bounds; never in IWADs)
    playerstarts[mt.type - 1] := mt
    if not deathmatch: P_SpawnPlayer(mt)
    return
if not netgame and (mt.options & 16): return
bit := (gameskill == sk_baby) ? 1 : (gameskill == sk_nightmare) ? 4 : 1 << (gameskill - 1)
         // sk_baby=0→1, sk_easy=1→1, sk_medium=2→2, sk_hard=3→4, sk_nightmare=4→4
if not (mt.options & bit): return
i := first index in mobjinfo (index order) with doomednum == mt.type
     (none → fatal "P_SpawnMapThing: Unknown type %i at (%i, %i)")
if deathmatch and (mobjinfo[i].flags & MF_NOTDMATCH): return
if nomonsters and (i == MT_SKULL or (mobjinfo[i].flags & MF_COUNTKILL)): return
z := (mobjinfo[i].flags & MF_SPAWNCEILING) ? ONCEILINGZ : ONFLOORZ     // MAXINT / MININT sentinels
mobj := P_SpawnMobj(mt.x << 16, mt.y << 16, z, i)                       // [RNG] 1 call
mobj.spawnpoint := mt
if mobj.tics > 0: mobj.tics := 1 + P_Random() % mobj.tics              // [RNG] 1 call
if mobj.flags & MF_COUNTKILL: totalkills++
if mobj.flags & MF_COUNTITEM: totalitems++
mobj.angle := ANG45 * (mt.angle / 45)          // C division toward zero, uint32 wrap
if mt.options & MTF_AMBUSH: mobj.flags |= MF_AMBUSH
```

Player and deathmatch starts are handled **before** the skill and multiplayer-flag
tests, so those flags do not affect them. Only the first 10 deathmatch starts are kept.
In single player every type-1 start spawns a player mobj (the last one becomes
`players[0].mo`; earlier ones are "voodoo dolls", chapter 04).

### P_SpawnPlayer (as used at setup)

```
if not playeringame[type-1]: return
p := &players[type-1]
if p.playerstate == PST_REBORN: G_PlayerReborn(type-1)
mobj := P_SpawnMobj(x<<16, y<<16, ONFLOORZ, MT_PLAYER)                  // [RNG] 1 call
if type > 1: mobj.flags |= (type-1) << MF_TRANSSHIFT                    // colour translation, §5.8
mobj.angle := ANG45 * (angle/45); mobj.player := p; mobj.health := p.health
p.mo := mobj; p.playerstate := PST_LIVE; p.refire := 0; p.message := NULL
p.damagecount := p.bonuscount := p.extralight := p.fixedcolormap := 0
p.viewheight := VIEWHEIGHT
P_SetupPsprites(p)
if deathmatch: all cards given
if type-1 == consoleplayer: ST_Start(); HU_Start()
```

(Full semantics in chapter 04.)

### 4.3 G_DeathMatchSpawnPlayer / G_CheckSpot (at level start)

```
selections := number of deathmatch starts; if < 4: fatal "Only %i deathmatch spots, 4 required"
repeat 20 times:
    i := P_Random() % selections                                        // [RNG]
    if G_CheckSpot(playernum, &deathmatchstarts[i]):
        deathmatchstarts[i].type := playernum + 1
        P_SpawnPlayer(&deathmatchstarts[i]); return                      // [RNG] via spawn
P_SpawnPlayer(&playerstarts[playernum])
```

At level start `players[playernum].mo == NULL`, so `G_CheckSpot` only rejects a spot
whose x,y equals the current `mo` position of any player with a lower number (it
dereferences `players[i].mo` for every `i < playernum`, even players not in game —
**quirk**: requires lower-numbered players to be present). No fog is spawned in this
path. (Respawn-time behaviour of `G_CheckSpot`: chapter 04.)

### 4.4 RNG consumption during level setup (summary)

In order:
1. For each map thing in lump order that passes the filters: 1 call in `P_SpawnMobj`,
   plus 1 call if its spawn state has `tics > 0`. Player starts (non-deathmatch): 1 call
   per spawned player (player spawn state has `tics = -1`, no second call).
2. Deathmatch: per player in index order, 1–20 spot picks plus 1 spawn.
3. `P_SpawnSpecials`, sectors in index order: special 1 → 1 call
   (`P_SpawnLightFlash`); specials 2, 3, 4 → 1 call each (`P_SpawnStrobeFlash` with
   `inSync = 0`); specials 12, 13 (synchronised strobes), 8, 9, 10, 14, 17 → none.
   (Line specials at setup: none consume RNG.)

The RNG is **not** reset at level start (chapter 02 §9).

## 5. Graphics resources (`r_data.c`, `r_things.c`, `r_draw.c`)

Startup order (`R_Init` → `R_InitData`): `R_InitTextures`, `R_InitFlats`,
`R_InitSpriteLumps`, `R_InitColormaps`; later in `R_Init`: `R_InitTranslationTables`.
`P_Init` then calls `P_InitSwitchList`, `P_InitPicAnims` (chapter 08) and
`R_InitSprites(sprnames)`.

### 5.1 Patch format (`patch_t`) — walls, sprites, UI graphics

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `width` (columns) |
| 2 | int16 | `height` |
| 4 | int16 | `leftoffset` (pixels left of origin; sprites/UI only) |
| 6 | int16 | `topoffset` (pixels above origin; sprites/UI only) |
| 8 | int32[width] | `columnofs[x]` — byte offset **from the start of the lump** to column x |

Each column is a sequence of **posts**:

| Offset | Type | Field |
|---|---|---|
| 0 | uint8 | `topdelta` — first row of this post; `0xFF` ends the column |
| 1 | uint8 | `length` — number of pixels |
| 2 | uint8 | unused padding |
| 3 | uint8[length] | palette indices |
| 3+length | uint8 | unused padding |

Next post at `post + length + 4`. `topdelta` is an absolute row (0..254); there is no
"relative topdelta" tall-patch extension in the original. Transparent pixels are simply
absent from posts.

### 5.2 PNAMES

| Offset | Type | Field |
|---|---|---|
| 0 | int32 | `nummappatches` |
| 4 + 8·i | char[8] | patch lump name i |

`patchlookup[i] = W_CheckNumForName(name_i)` — any lump with that name (last wins), not
restricted to a marker range; −1 if absent. A missing patch is fatal only if a texture
references it (`"R_InitTextures: Missing patch in texture %s"`).

### 5.3 TEXTURE1 / TEXTURE2

Lump layout:

| Offset | Type | Field |
|---|---|---|
| 0 | int32 | `numtextures` |
| 4 + 4·i | int32 | offset of texture i from the start of the lump |

`maptexture_t` at each offset (22 bytes + 10 per patch):

| Offset | Type | Field |
|---|---|---|
| 0 | char[8] | `name` |
| 8 | int32 | `masked` (unused) |
| 12 | int16 | `width` |
| 14 | int16 | `height` |
| 16 | int32 | `columndirectory` (obsolete, unused) |
| 20 | int16 | `patchcount` |
| 22 | `mappatch_t`[patchcount] | patches |

`mappatch_t`, 10 bytes:

| Offset | Type | Field |
|---|---|---|
| 0 | int16 | `originx` (texture column of the patch's left edge) |
| 2 | int16 | `originy` (texture row of the patch's top edge) |
| 4 | int16 | `patch` (index into PNAMES) |
| 6 | int16 | `stepdir` (unused) |
| 8 | int16 | `colormap` (unused) |

### R_InitTextures

- `TEXTURE1` is required; `TEXTURE2` optional. Texture numbers: TEXTURE1 entries
  `0..n1-1`, then TEXTURE2 entries `n1..n1+n2-1`.
- For each directory entry: if `offset > lumpLength` → fatal
  `"R_InitTextures: bad texture directory"` (only the upper bound is checked).
- Per texture: `name` (8 bytes, copied raw), `width`, `height`, `patchcount`; for each
  patch `originx`, `originy`, `patch = patchlookup[mappatch.patch]` (lump number). The
  patch lump's own `leftoffset/topoffset` are ignored for textures.
- `texturewidthmask[i]`: `j := 1; while j*2 <= width: j <<= 1; mask := j - 1` (largest
  power of two ≤ width, minus one). Column lookups use `col & mask`, so textures whose
  width is not a power of two repeat early when tiled (e.g. width 72 → only columns
  0..63 ever shown when wrapping).
- `textureheight[i] = height << FRACBITS` (used for pegging; game-visible through
  renderer only).
- `texturetranslation[i] = i` for animation (array has `numtextures + 1` entries).
- Then `R_GenerateLookup(i)` for every texture.

### R_GenerateLookup (column directory)

```
patchcount[0..width-1] := 0
for each patch p of the texture, in definition order:
    x1 := p.originx; x2 := x1 + patchlump.width
    x  := max(x1, 0); x2 := min(x2, texture.width)
    for x in [x, x2):
        patchcount[x]++
        collump[x] := p.patch                     // LAST covering patch wins
        colofs[x]  := patchlump.columnofs[x - x1] + 3   // points at the first post's pixels
compositesize := 0
for x in 0 .. width-1:
    if patchcount[x] == 0:
        print "R_GenerateLookup: column without a patch (%s)"; RETURN   // QUIRK: stops processing
    if patchcount[x] > 1:
        collump[x] := -1                          // composite column
        colofs[x]  := compositesize
        if compositesize > 0x10000 - height: fatal "R_GenerateLookup: texture %i is >64k"
        compositesize += height
```

Quirks:
- A column with no patch aborts the second loop: later multi-patch columns are **not**
  marked composite and keep the last patch's column; uncovered columns keep
  uninitialised values. (Rendering only; no IWAD texture has such gaps except where it
  is harmless.)
- Single-patch columns reference the patch lump directly at the first post's data.
  Wall drawing then reads `height`-many bytes straight from there, *through* any post
  headers and gaps, i.e. a single-patch column with holes or multiple posts shows
  garbage; and the wall column drawer wraps rows with `& 127`, so textures taller than
  128 repeat their first 128 rows and shorter textures read past their data when the
  wall is taller ("tutti-frutti").
- For masked mid-textures the renderer converts the column pointer back to posts
  (`R_GetColumn(...) - 3`); for composite columns this misreads pixel data as post
  headers (the "Medusa" effect).
  All three affect rendering only, never game state.

### R_GenerateComposite / R_DrawColumnInCache (on first use of a composite column)

```
block := new byte[compositesize]           // NOT cleared (uncovered pixels are undefined)
for each patch p in definition order (later patches overwrite earlier):
    for each x in the patch's clipped column range with collump[x] < 0:
        post := patch column (x - x1)
        while post.topdelta != 0xFF:
            count := post.length; pos := p.originy + post.topdelta
            if pos < 0: count += pos; pos := 0
            if pos + count > texture.height: count := texture.height - pos
            if count > 0: copy count bytes from post data (start) to block[colofs[x] + pos]
            post := next post
```

Note: when `pos < 0` the copy still starts at the **first** source byte (the clipped-off
top is not skipped in the source) — original bug, rendering only. A reimplementation may
fill uncovered composite bytes with 0.

### R_GetColumn(tex, col)

```
col &= texturewidthmask[tex]
lump := texturecolumnlump[tex][col]; ofs := texturecolumnofs[tex][col]
if lump > 0: return lumpdata(lump) + ofs
build composite if needed; return composite[tex] + ofs
```

### 5.4 Texture name lookup

```
R_CheckTextureNumForName(name):
    if name[0] == '-': return 0                      // "no texture"; ANY name starting with '-'
    for i in 0 .. numtextures-1:                      // FORWARD scan: first match wins
        if strncasecmp(textures[i].name, name, 8) == 0: return i
    return -1
R_TextureNumForName(name): -1 → fatal "R_TextureNumForName: %s not found"
```

- Comparison is case-insensitive, at most 8 chars, stops at NUL.
- Unlike lumps, the **first** definition wins (TEXTURE1 before TEXTURE2).
- Texture number 0 means "no texture" everywhere in the renderer, so the first
  texture in TEXTURE1 (a dummy, `AASTINKY`/`AASHITTY` in the IWADs) can never be
  displayed; a sidedef naming it gets 0 = nothing.

### 5.5 Flats

Lumps between `F_START`/`F_END` (§1). Each flat is 4096 bytes: 64×64 palette indices,
row-major (`index = y*64 + x`). No header.

```
R_FlatNumForName(name):
    i := W_CheckNumForName(name)       // ANY lump with that name, last wins
    if i == -1: fatal "R_FlatNumForName: %.8s not found"
    return i - firstflat
```

The result is not range-checked (a same-named non-flat lump later in the lump list
would yield a bogus number). `flattranslation[i] = i` (`numflats + 1` entries). The sky
flat name is `F_SKY1` (`skyflatnum`, chapter 09). Flat animations depend on consecutive
lump order (chapter 08).

### 5.6 Sprites

#### R_InitSpriteLumps
For each lump `firstspritelump + i` (`i` in `0..numspritelumps-1`):
`spritewidth[i] = width << 16`, `spriteoffset[i] = leftoffset << 16`,
`spritetopoffset[i] = topoffset << 16` (from the patch header).

#### R_InitSprites / R_InitSpriteDefs

Sprite name list: `data/sprnames.json` (138 names, index = `spritenum_t`).

Lump naming: `NNNNFR[FR]` — 4-char sprite name, frame letter `F` (`'A'` = frame 0, up
to `']'` = 28), rotation digit `R` (`'0'` = all rotations, `'1'..'8'` = specific view),
optionally a second frame/rotation pair that uses the same lump **mirrored**.

```
for each sprite index s (in sprnames order):
    sprtemp[0..28]: rotate := -1, lump[0..7] := -1, flip[0..7] := 0xFF
    maxframe := -1
    for l from firstspritelump to lastspritelump (lump order):
        if first 4 bytes of lumpinfo[l].name == sprnames[s] (exact bytes, case-sensitive):
            frame := name[4] - 'A'; rot := name[5] - '0'
            patched := modifiedgame ? W_GetNumForName(name) : l      // PWAD replacement
            InstallSpriteLump(patched, frame, rot, flipped=false)
            if name[6] != 0:
                InstallSpriteLump(l, name[6]-'A', name[7]-'0', flipped=true)   // note: l, not patched
    if maxframe == -1: sprites[s].numframes := 0; continue     // sprite absent: allowed
    maxframe++
    for frame in 0 .. maxframe-1:
        rotate == -1 → fatal "No patches found for %s frame %c"
        rotate == 1 and any lump[r] == -1 → fatal "Sprite %s frame %c is missing rotations"
    sprites[s].numframes := maxframe; sprites[s].spriteframes := sprtemp[0..maxframe-1]

InstallSpriteLump(lump, frame, rot, flipped):        // frame, rot treated as unsigned
    if frame >= 29 or rot > 8: fatal "Bad frame characters in lump %i"
    maxframe := max(maxframe, frame)
    if rot == 0:
        if sprtemp[frame].rotate == 0: fatal "...has multip rot=0 lump"
        if sprtemp[frame].rotate == 1: fatal "...has rotations and a rot=0 lump"
        sprtemp[frame].rotate := 0
        for r in 0..7: lump[r] := lump - firstspritelump; flip[r] := flipped
        return
    if sprtemp[frame].rotate == 0: fatal "...has rotations and a rot=0 lump"
    sprtemp[frame].rotate := 1
    r := rot - 1
    if lump[r] != -1: fatal "...has two lumps mapped to it"
    lump[r] := lump - firstspritelump; flip[r] := flipped
```

Stored lump numbers are relative to `firstspritelump` (int16). `spriteframe_t` =
`{rotate, lump[8], flip[8]}`. The renderer picks
`rot = (angleFromViewerToThing − thing.angle + (ANG45/2)*9) >> 29` and uses `lump[rot]`,
`flip[rot]` (chapter 09); index 0 corresponds to name digit `1` (thing faces the viewer).
The sprite/frame of a mobj comes from its state (`data/states.json`; frame low 15 bits,
bit 15 = full-bright).

### 5.7 PLAYPAL and COLORMAP

**PLAYPAL**: 14 palettes × 256 entries × 3 bytes (R, G, B, 0..255) = 10752 bytes.

| Palette | Use (st_stuff.c constants) |
|---|---|
| 0 | normal |
| 1..8 | damage / berserk red (`STARTREDPALS = 1`, `NUMREDPALS = 8`) |
| 9..12 | item pickup yellow (`STARTBONUSPALS = 9`, `NUMBONUSPALS = 4`) |
| 13 | radiation suit green (`RADIATIONPAL = 13`) |

The selected palette is passed through `gammatable[usegamma]` (5 levels, `v_video.c`)
when sent to the display (chapters 09/10).

**COLORMAP**: 34 maps × 256 bytes = 8704 bytes; each map translates a palette index to a
palette index.

| Map | Use |
|---|---|
| 0..31 | light levels, 0 = brightest (`NUMCOLORMAPS = 32`; light tables, chapter 09) |
| 32 | invulnerability (inverse grey; `INVERSECOLORMAP = 32`, `p_user.c`) |
| 33 | all black; not referenced by the engine |

The light-amplification visor uses fixed map 1. (`R_InitColormaps` aligns the buffer to
256 bytes — irrelevant to a reimplementation.)

### 5.8 R_InitTranslationTables (player colours)

Three 256-byte tables:

```
for i in 0..255:
    if 0x70 <= i <= 0x7F:                      // the green ramp
        table0[i] := 0x60 + (i & 0xF)          // grey
        table1[i] := 0x40 + (i & 0xF)          // brown
        table2[i] := 0x20 + (i & 0xF)          // red
    else:
        table0[i] := table1[i] := table2[i] := i
```

Selection: mobj flags bits 26–27 (`MF_TRANSLATION = 0x0C000000`, `MF_TRANSSHIFT = 26`);
value `t` ∈ 1..3 → `table[t-1]`; 0 = untranslated. `P_SpawnPlayer` sets
`t = playernumber` (0-based) for players 2..4, so player 1 green (untranslated), player 2
grey (table0), player 3 brown (table1), player 4 red (table2).

### 5.9 Other lumps referenced only by name

- `ENDOOM` — 4000-byte 80×25 text-mode screen (char, attribute pairs) shown on exit by
  the DOS version; unused by linuxdoom.
- `GENMIDI` — OPL2 instrument bank for the DOS music driver (chapter 11 for MUS);
  not read by linuxdoom.
- `DMXGUS` — Gravis UltraSound patch mapping for the DOS driver; not read by linuxdoom.
- Sound (`DS*`), music (`D_*`), PC speaker (`DP*`), demos (`DEMO1..4`), status bar,
  menu and intermission graphics: chapters 10–12.

## 6. Zone memory (`z_zone.c`)

The original allocates from a 6 MiB zone heap (`mb_used = 6`) with purge tags
(`PU_STATIC 1`, `PU_SOUND 2`, `PU_MUSIC 3`, `PU_DAVE 4`, `PU_LEVEL 50`, `PU_LEVSPEC 51`,
`PU_PURGELEVEL 100`, `PU_CACHE 101`). It has **no observable effect on game state**: a
reimplementation needs no zone allocator. Only side effects worth knowing: exhaustion is
fatal (`"Z_Malloc: failed on allocation of %i bytes"`, only with very large PWADs);
`Z_Malloc` does not clear memory (noted above where it shows: composite textures, short
REJECT); level teardown frees everything tagged `PU_LEVEL`/`PU_LEVSPEC` (all mobjs and
special thinkers).

## Quirks to preserve

1. Lump lookup scans backwards (last wins), upper-cases only the query, compares 8 raw
   bytes; names are NUL-padded after the first NUL.
2. Marker ranges use the **last** `F_START/F_END`, `S_START/S_END`.
3. Map lumps located by position after the label, not by name.
4. `P_LoadThings` `break`s (not `continue`s) at the first Doom II–only monster in
   non-commercial games.
5. Player starts (types 1–4) and deathmatch starts (11, max 10) bypass skill and
   multiplayer flags; type ≤ 0 is treated as a player start (undefined).
6. Thing angle snapped with `ANG45 * (angle / 45)` (division toward zero).
7. RNG consumption: every `P_SpawnMobj` + random initial tics for map things.
8. `P_GroupLines`: `M_AddToBox` `else if`, `/2` toward zero, line order = linedef index
   order, blockbox clamping only on one side each.
9. Seg backsector depends on `ML_TWOSIDED`; line backsector does not.
10. BLOCKMAP lists' leading 0 is iterated as linedef 0; entries are signed int16.
11. Texture lookup: forward scan, first match wins, case-insensitive; `-…` → 0;
    texture 0 is invisible.
12. `R_FlatNumForName` uses plain lump lookup minus `firstflat`.
13. Texture width mask = largest power of two ≤ width; wall rows wrap at 128;
    `R_GenerateLookup` early return; composite memory uncleared (render-only).
14. Sprite install uses `patched` lump for the first frame and the raw lump for the
    mirrored frame.

## Verification

- Parse the IWAD header and directory; `W_CheckNumForName("e1m1")` (Doom) or `"map01"`
  (Doom II) returns the same index as an exact-case search for `E1M1`/`MAP01`; adding a
  PWAD with that name changes the result to the PWAD's lump.
- For every IWAD map: `numvertexes = len(VERTEXES)/4`, `numlines = len/14`,
  `numsides = len/30`, `numsegs = len/12`, `numsubsectors = len/4`, `numnodes = len/28`,
  `numsectors = len/26`, `numthings = len/10`; REJECT length ≥ ceil(numsectors²/8);
  `P_GroupLines` per-sector line counts match (no "miscounted").
- Thing counts after `P_LoadThings` on E1M1 at each skill equal the intermission totals
  (`totalkills`, `totalitems`) shown by the original.
- Starting `DEMO1` of the IWAD, `prndindex` after `P_SetupLevel` equals the number of
  spawned mobjs + spawned map things with `tics > 0` + light/strobe sectors (types 1, 2,
  3, 4) — compare against a reference build if available.
- `R_TextureNumForName("-") == 0`; `R_TextureNumForName("aastinky") == 0` in DOOM.WAD;
  texture count equals `n(TEXTURE1) + n(TEXTURE2)`.
- `numflats = F_END − F_START − 1`; `R_FlatNumForName("F_SKY1")` is in range.
- `R_InitSprites` completes without fatal errors on DOOM.WAD, DOOM2.WAD and Freedoom; in
  DOOM1/DOOM.WAD the Doom II–only sprites have `numframes == 0`.
- Translation: `table0[0x70] == 0x60`, `table2[0x7F] == 0x2F`, `table1[0x6F] == 0x6F`.
- PLAYPAL length 10752, COLORMAP length 8704 (34 maps) in all IWADs.
