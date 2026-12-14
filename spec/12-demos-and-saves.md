# 12 — Demos and savegames

Source files: `g_game.c` (demo recording/playback, savegame header, load/save driver),
`p_saveg.c` (archive/unarchive of players, world, thinkers, specials), `d_main.c`
(command-line wiring). Conventions: `00-conventions.md`. Game loop context: chapter 01.

All multi-byte values in both formats are **little-endian** (the original simply wrote
i386 memory). Structure layouts below are the 32-bit gcc/i386 layout of linuxdoom-1.10
(4-byte `int`, enums and `boolean`; 4-byte pointers; natural alignment).

---

## 1. Demo lump format

### 1.1 Header (13 bytes)

| Offset | Size | Field | Written from (`G_BeginRecording`) | Read into (`G_DoPlayDemo`) |
|---|---|---|---|---|
| 0 | 1 | version | `VERSION` (110 linuxdoom; 109 DOS v1.9) | must equal `G_VanillaVersionCode()` (109 for 1.9/Ultimate; §1.3, ch16 §16.5.18) |
| 1 | 1 | skill | `gameskill` (0..4) | local `skill` |
| 2 | 1 | episode | `gameepisode` (1..4; 1 for DOOM II) | local `episode` |
| 3 | 1 | map | `gamemap` | local `map` |
| 4 | 1 | deathmatch | `deathmatch` (0, 1, 2) | `deathmatch` |
| 5 | 1 | respawn | `respawnparm` | `respawnparm` |
| 6 | 1 | fast | `fastparm` | `fastparm` |
| 7 | 1 | nomonsters | `nomonsters` | `nomonsters` |
| 8 | 1 | consoleplayer | `consoleplayer` | `consoleplayer` |
| 9..12 | 4 | playeringame[0..3] | `playeringame[i]` (0/1) | `playeringame[i]` |

### 1.2 Body and end marker

The body is a sequence of tics. For each game tic, for each player `i = 0..3` **with
`playeringame[i]`** in index order, 4 bytes:

| Byte | Field | Encoding |
|---|---|---|
| 0 | `forwardmove` | int8 |
| 1 | `sidemove` | int8 |
| 2 | `angleturn` | high byte: written `(uint8)((angleturn + 128) >> 8)` (arithmetic shift); read back as `angleturn := (int16)(byte << 8)` |
| 3 | `buttons` | uint8, verbatim (including `BT_SPECIAL` commands) |

`consistancy` and `chatchar` are not stored. The stream ends with a single byte `0x80`
(`DEMOMARKER`), checked **at the position where the next player's `forwardmove` would
be** — i.e. a `forwardmove` of −128 is indistinguishable from the end marker.

Total length = 13 + 4 · (number of players) · (number of tics) + 1.

### 1.3 Version compatibility

linuxdoom-1.10 accepts only version byte 110 and rejects (prints "Demo is from a different
game version!" and does nothing else) the 109 demos stored in retail IWADs. The format of
v1.9 (109) demos is byte-identical; since the IWAD demos are the acceptance tests
(chapter 13), a reimplementation **must accept 109**. The reference rejects every version byte except
`G_VanillaVersionCode()` (109 for 1.9/Ultimate), plus bytes 0–4 (pre-1.4 demos: no version
byte; 7-byte header `skill, episode, map, playeringame[4]`) only under v1.2 (ch16 §16.5.18);
110 is rejected.

On rejection the original leaves `gameaction = ga_nothing` and the previous `gamestate`
unchanged: in the attract loop from a page this immediately advances to the next item
(`pagetic` is already negative); after a previous demo the level stays loaded with
`demoplayback = false` and live input (the familiar linuxdoom attract-mode symptom).

---

## 2. Recording

### 2.1 `G_RecordDemo(name)` (from `-record name`)

```
usergame := false
demoname := name + ".lmp"
maxsize := 0x20000; if -maxdemo n (with argument): maxsize := atoi(n) * 1024
demobuffer := allocate maxsize; demoend := demobuffer + maxsize
demorecording := true
```

`D_DoomMain` then sets `autostart := true`, so the game starts with `G_InitNew(startskill,
startepisode, startmap)` (chapter 01 §3.3), and `D_DoomLoop` calls `G_BeginRecording`
before the first tic.

### 2.2 `G_BeginRecording`

Writes the 13-byte header (§1.1) from the **current** globals, `demo_p` left after it.

### 2.3 `G_WriteDemoTiccmd(cmd)` (from `G_Ticker`, per in-game player, after copying the netcmd)

```
if gamekeydown['q']: G_CheckDemoStatus()            // 'q' ends recording (exits the program)
write cmd.forwardmove, cmd.sidemove, (cmd.angleturn + 128) >> 8, cmd.buttons at demo_p..demo_p+3
// demo_p is NOT advanced here
if demo_p > demoend - 16: G_CheckDemoStatus(); return     // buffer full: finish
G_ReadDemoTiccmd(cmd)        // reads the 4 bytes back, advancing demo_p by 4
```

The read-back makes the recording machine use exactly the quantized command a later
playback will see: `angleturn` is rounded to a multiple of 256 (to nearest, ties toward
+∞), and `consistancy`/`chatchar` are left as they were.

### 2.4 `G_CheckDemoStatus` → bool

```
if timingdemo:
    fatal-exit with "timed %i gametics in %i realtics" (gametic, I_GetTime() - starttime)
if demoplayback:
    if singledemo: I_Quit()
    release demo lump
    demoplayback := false; netdemo := false; netgame := false; deathmatch := 0
    playeringame[1] := playeringame[2] := playeringame[3] := false
    respawnparm := false; fastparm := false; nomonsters := false
    consoleplayer := 0
    D_AdvanceDemo()
    return true
if demorecording:
    *demo_p++ := 0x80
    write file demoname (demo_p - demobuffer bytes)
    demorecording := false
    fatal-exit with "Demo %s recorded"         // the program terminates
return false
```

`I_Error` (any fatal error) calls `G_CheckDemoStatus` first if recording, so a crash still
saves the demo. A network `NCMD_EXIT` from another player also finishes the recording.
Normal quit via the menu (`I_Quit`) does **not** save it.

### 2.5 Quirks to preserve (recording)

- The `'q'` check happens before the current tic is written, for every in-game player.
- When the buffer fills, the tic being written is discarded (the marker overwrites it).
- `G_BeginRecording` uses the globals at loop start: with `-record` plus `-loadgame`, the
  header holds the values *before* the load runs (the load is deferred to the first tic).
- Menu "new game", `idclev`, loading a game, cheats, pausing and saving while recording are
  not represented in the header: `ga_newgame`/`ga_loadgame` change the game without
  restarting the demo, and cheats are not in ticcmds → desync on playback. Pause/save
  commands *are* recorded (`BT_SPECIAL`) and are re-executed during playback (playback
  pauses/unpauses, and **writes a savegame**).
- A `forwardmove` byte of 0x80 (−128, only reachable with `-turbo` ≥ 256) ends the demo
  when read back.

---

## 3. Playback

### 3.1 Entry points

```
G_DeferedPlayDemo(name): defdemoname := name; gameaction := ga_playdemo
G_TimeDemo(name):        nodrawers := CheckParm("-nodraw"); noblit := CheckParm("-noblit")
                         timingdemo := true; singletics := true
                         defdemoname := name; gameaction := ga_playdemo
```

`-playdemo X` sets `singledemo := true` and defers `X`; `-timedemo X` calls `G_TimeDemo`.
For both, `D_DoomMain` earlier added the file `X.lmp` to the WAD list, so the demo is the
lump named after the file (ch. 03 single-lump files); the IWAD demos are lumps `DEMO1`..
`DEMO4` (lump names are case-insensitive).

### 3.2 `G_DoPlayDemo` (executed inside `G_Ticker`)

```
gameaction := ga_nothing
demobuffer := demo_p := lump defdemoname
if *demo_p++ != VERSION: print warning; gameaction := ga_nothing; return     // see §1.3
skill := *demo_p++; episode := *demo_p++; map := *demo_p++
deathmatch := *demo_p++; respawnparm := *demo_p++; fastparm := *demo_p++; nomonsters := *demo_p++
consoleplayer := *demo_p++
for i in 0..3: playeringame[i] := *demo_p++
if playeringame[1]: netgame := true; netdemo := true
precache := false
G_InitNew(skill, episode, map)         // M_ClearRandom, fast/nightmare handling, level load
precache := true
usergame := false
demoplayback := true
```

Since this runs inside `G_Ticker`, the same `G_Ticker` then reads the **first** demo tic
and runs `P_Ticker` (chapter 01 §5).

### 3.3 `G_ReadDemoTiccmd(cmd)` (from `G_Ticker`, per in-game player)

```
if *demo_p == 0x80: G_CheckDemoStatus(); return      // cmd keeps the live netcmd contents
cmd.forwardmove := (int8)*demo_p++
cmd.sidemove    := (int8)*demo_p++
cmd.angleturn   := (int16)((uint8)*demo_p++ << 8)
cmd.buttons     := (uint8)*demo_p++
```

Only these four fields are overwritten; `consistancy` and `chatchar` keep the values the
local input produced (irrelevant to game state).

### 3.4 Playback timing

Normal playback runs in real time through `TryRunTics` (35 Hz); the local ticcmds are
still built every tic and then overwritten. The net-clock adaptation is skipped during
`demoplayback`. With `-timedemo` (`singletics`) one tic is run per main-loop iteration as
fast as possible (chapter 01 §4.1); at the end marker the program exits printing
`timed <gametic> gametics in <realtics> realtics`. `-nodraw` skips `D_Display`
entirely; `-noblit` skips the final blit.

### 3.5 Quirks to preserve (playback)

- `netgame`/`netdemo` are set **only** if `playeringame[1]` is set (a demo with players 1
  and 3 only is played as a non-netgame, with single-player rules — chapter 01 §6.5).
- When the marker is hit for player *i*, `G_CheckDemoStatus` clears `playeringame[1..3]`
  and `demoplayback` immediately; the rest of that `G_Ticker` (including `P_Ticker`) still
  runs, with player *i*'s command being the live local input. Nothing of this tic matters
  for comparison purposes: compare state only up to the tic before the marker.
- `G_InitNew` is used, so a demo with `fast = 1` compounds the demon state-tic halving
  each time it (or any later `-fast` demo) is played in the same session (chapter 01 §7.5),
  while `G_CheckDemoStatus` clears `fastparm` without undoing it. A conforming
  implementation of the attract loop must reproduce this.
- A missing marker makes the original read past the lump; treat end-of-lump as the marker.
- During playback any key opens the menu (not with `-playdemo`), and `P_Ticker` does not
  pause for the menu. With `-playdemo`, key presses reach chat/cheat/automap responders.
- Level exits, intermission, finale and DOOM II text screens all consume demo tics; the
  intermission and finale read `cmd.buttons` from the demo.

---

## 4. Savegame file

### 4.1 File names, slots, triggers

- Slots 0..5; file `doomsav<slot>.dsg` in the current directory (`-cdrom`:
  `c:\doomdata\doomsav<slot>.dsg`). `-loadgame c` uses the first character of its argument.
- Saving: menu → `G_SaveGame(slot, description)` copies the 24-char description to
  `savedescription`, sets `savegameslot` and `sendsave := true`; the next built ticcmd
  carries `BT_SPECIAL | BTS_SAVEGAME | slot<<2`; `G_Ticker` turns it into
  `gameaction := ga_savegame`, executed by the **following** `G_Ticker` before any
  thinking. In a netgame every node saves its own file (description "NET GAME" if its
  `savedescription` was empty). The menu only allows saving when `usergame` and
  `gamestate == GS_LEVEL`.
- Loading: `G_LoadGame(name)` stores the name and sets `gameaction := ga_loadgame`
  (menu refuses loading in a netgame).

### 4.2 Overall layout

| Offset | Size | Content |
|---|---|---|
| 0 | 24 | description (`SAVESTRINGSIZE`): raw copy of the 24 first bytes of `savedescription` (NUL-terminated text; bytes after the NUL are whatever the buffer held — write zeros) |
| 24 | 16 | version: `"version 110"` (DOS v1.9: `"version 109"`), NUL-padded to 16 |
| 40 | 1 | `gameskill` |
| 41 | 1 | `gameepisode` |
| 42 | 1 | `gamemap` |
| 43 | 4 | `playeringame[0..3]`, one byte each |
| 47 | 3 | `leveltime` big-endian 24-bit: `(lt>>16)&255, (lt>>8)&255, lt&255` |
| 50 | … | players section (§4.4) |
| … | … | world section (§4.5) |
| … | … | thinkers section (§4.6) |
| … | … | specials section (§4.7) |
| last | 1 | `0x1D` consistency marker |

**Padding (`PADSAVEP`)**: before every structure in the players, thinkers and specials
sections, the write/read position is advanced with zero bytes to the next multiple of 4
(`pos += (4 - (pos & 3)) & 3`). The original aligns the absolute memory address; both
buffers it uses are 4-aligned, so this equals aligning the **file offset**. No padding is
inserted before the world section (it is always reached at a 4-aligned offset because the
players section ends aligned) or before class bytes.

The total must not exceed `SAVEGAMESIZE` = 0x2C000 (180 224) bytes; the original checks
only after writing ("Savegame buffer overrun" fatal error).

Pointer fields are stored as raw 4-byte values in the original. Below, "ptr (ignored)"
means the stored value is meaningless and ignored on load — a reimplementation should
write 0. "index" fields are converted as described.

### 4.3 `G_DoSaveGame`

```
write header (§4.2) with VERSION
P_ArchivePlayers(); P_ArchiveWorld(); P_ArchiveThinkers(); P_ArchiveSpecials()
write 0x1D
if length > 0x2C000: fatal "Savegame buffer overrun"
write file; gameaction := ga_nothing; savedescription[0] := 0
players[consoleplayer].message := GGSAVED ("game saved.")
```

### 4.4 Players section (`P_ArchivePlayers`)

For each `i` in 0..3 with `playeringame[i]`, in order: `PADSAVEP`, then the 280-byte
`player_t`:

| Off | Size | Field | Save / load handling |
|---|---|---|---|
| 0 | 4 | `mo` | ptr (ignored); set to NULL on load, re-linked by the thinker section |
| 4 | 4 | `playerstate` | |
| 8 | 8 | `cmd` (ticcmd_t: fwd i8, side i8, angleturn i16, consistancy i16, chatchar u8, buttons u8) | |
| 16 | 4 | `viewz` | |
| 20 | 4 | `viewheight` | |
| 24 | 4 | `deltaviewheight` | |
| 28 | 4 | `bob` | |
| 32 | 4 | `health` | |
| 36 | 4 | `armorpoints` | |
| 40 | 4 | `armortype` | |
| 44 | 24 | `powers[6]` | |
| 68 | 24 | `cards[6]` (int booleans) | |
| 92 | 4 | `backpack` | |
| 96 | 16 | `frags[4]` | |
| 112 | 4 | `readyweapon` | |
| 116 | 4 | `pendingweapon` | |
| 120 | 36 | `weaponowned[9]` | |
| 156 | 16 | `ammo[4]` | |
| 172 | 16 | `maxammo[4]` | |
| 188 | 4 | `attackdown` | |
| 192 | 4 | `usedown` | |
| 196 | 4 | `cheats` | god/noclip persist across save/load |
| 200 | 4 | `refire` | |
| 204 | 4 | `killcount` | |
| 208 | 4 | `itemcount` | |
| 212 | 4 | `secretcount` | |
| 216 | 4 | `message` | ptr (ignored); NULL on load |
| 220 | 4 | `damagecount` | |
| 224 | 4 | `bonuscount` | |
| 228 | 4 | `attacker` | ptr (ignored); NULL on load |
| 232 | 4 | `extralight` | |
| 236 | 4 | `fixedcolormap` | |
| 240 | 4 | `colormap` | |
| 244 | 16 | `psprites[0]` (weapon): `state`, `tics`, `sx`, `sy` | `state`: index into `states[]`, 0 if NULL |
| 260 | 16 | `psprites[1]` (flash) | same |
| 276 | 4 | `didsecret` | |

On load a psprite state index of 0 becomes NULL (so `S_NULL` and "no sprite" are the same).

### 4.5 World section (`P_ArchiveWorld`) — sequence of int16

For each sector in map order, 7 int16:
`floorheight >> 16`, `ceilingheight >> 16`, `floorpic`, `ceilingpic`, `lightlevel`,
`special`, `tag`.

Then for each linedef in map order: `flags`, `special`, `tag` (3 int16), then for
`j = 0, 1`: if `sidenum[j] != -1`, 5 int16 for that sidedef:
`textureoffset >> 16`, `rowoffset >> 16`, `toptexture`, `bottomtexture`, `midtexture`.

A sidedef shared by several lines is written once per referencing line side (and restored
in that order; the last write wins).

Load (`P_UnArchiveWorld`) is the inverse with `<< 16` for heights/offsets, and additionally
sets each sector's `specialdata := NULL` and `soundtarget := NULL`.

### 4.6 Thinkers section (`P_ArchiveThinkers`) — map objects only

For each thinker in thinker-list order whose function is `P_MobjThinker`: byte
`tc_mobj` = 1, `PADSAVEP`, then the 156-byte `mobj_t`. Other thinkers are skipped. End:
byte `tc_end` = 0.

| Off | Size | Field | Handling |
|---|---|---|---|
| 0 | 4 | `thinker.prev` | ptr (ignored) |
| 4 | 4 | `thinker.next` | ptr (ignored) |
| 8 | 4 | `thinker.function` | ptr (ignored); set to `P_MobjThinker` on load |
| 12 | 4 | `x` | |
| 16 | 4 | `y` | |
| 20 | 4 | `z` | |
| 24 | 4 | `snext` | ptr (ignored), relinked |
| 28 | 4 | `sprev` | ptr (ignored), relinked |
| 32 | 4 | `angle` | |
| 36 | 4 | `sprite` | |
| 40 | 4 | `frame` | |
| 44 | 4 | `bnext` | ptr (ignored), relinked |
| 48 | 4 | `bprev` | ptr (ignored), relinked |
| 52 | 4 | `subsector` | ptr (ignored), recomputed |
| 56 | 4 | `floorz` | ignored, recomputed |
| 60 | 4 | `ceilingz` | ignored, recomputed |
| 64 | 4 | `radius` | |
| 68 | 4 | `height` | |
| 72 | 4 | `momx` | |
| 76 | 4 | `momy` | |
| 80 | 4 | `momz` | |
| 84 | 4 | `validcount` | |
| 88 | 4 | `type` | |
| 92 | 4 | `info` | ptr (ignored); `&mobjinfo[type]` on load |
| 96 | 4 | `tics` | |
| 100 | 4 | `state` | index into `states[]` |
| 104 | 4 | `flags` | |
| 108 | 4 | `health` | |
| 112 | 4 | `movedir` | |
| 116 | 4 | `movecount` | |
| 120 | 4 | `target` | ptr (ignored); **NULL on load** |
| 124 | 4 | `reactiontime` | |
| 128 | 4 | `threshold` | |
| 132 | 4 | `player` | 0 = none, else player number + 1 |
| 136 | 4 | `lastlook` | |
| 140 | 10 | `spawnpoint` (mapthing_t: x, y, angle, type, options as int16) | |
| 150 | 2 | padding | zero |
| 152 | 4 | `tracer` | ptr — **not converted** on save or load (see quirks) |

`P_UnArchiveThinkers`:

```
for every thinker in the list: if mobj: P_RemoveMobj(it) else free it
P_InitThinkers()                         // empty list
loop:
    class := next byte
    tc_end (0): return
    tc_mobj (1): PADSAVEP; read mobj
        state := &states[index]; target := NULL
        if player != 0: player := &players[player-1]; player.mo := this
        P_SetThingPosition(mobj)          // sets subsector, sector & blockmap links (unless MF_NOSECTOR/MF_NOBLOCKMAP)
        info := &mobjinfo[type]
        floorz := subsector.sector.floorheight; ceilingz := subsector.sector.ceilingheight
        function := P_MobjThinker; P_AddThinker(mobj)    // appended in file order
    other: fatal "Unknown tclass %i in savegame"
```

### 4.7 Specials section (`P_ArchiveSpecials`)

Iterate the thinker list again in order; for each thinker:

- function NULL: if it is one of `activeceilings[0..29]` (a ceiling in stasis) → save as
  `tc_ceiling`; otherwise skip (this drops in-stasis platforms).
- `T_MoveCeiling` → `tc_ceiling`; `T_VerticalDoor` → `tc_door`; `T_MoveFloor` → `tc_floor`;
  `T_PlatRaise` → `tc_plat`; `T_LightFlash` → `tc_flash`; `T_StrobeFlash` → `tc_strobe`;
  `T_Glow` → `tc_glow`.
- Anything else (mobjs, `T_FireFlicker`, …) → skipped.

Each record: class byte, `PADSAVEP`, structure. The `sector` pointer is stored as the
sector index. End: byte `tc_endspecials` = 7.

| Class | Value | Struct |
|---|---|---|
| `tc_ceiling` | 0 | `ceiling_t` (48) |
| `tc_door` | 1 | `vldoor_t` (40) |
| `tc_floor` | 2 | `floormove_t` (44) |
| `tc_plat` | 3 | `plat_t` (56) |
| `tc_flash` | 4 | `lightflash_t` (36) |
| `tc_strobe` | 5 | `strobe_t` (36) |
| `tc_glow` | 6 | `glow_t` (28) |
| `tc_endspecials` | 7 | — |

All structures start with the 12-byte thinker (`prev`, `next`, `function`); only
`function`'s zero/non-zero-ness is meaningful, and only for ceilings and plats.

`ceiling_t`: 12 `type`, 16 `sector` (index), 20 `bottomheight`, 24 `topheight`,
28 `speed`, 32 `crush`, 36 `direction`, 40 `tag`, 44 `olddirection`.

`vldoor_t`: 12 `type`, 16 `sector`, 20 `topheight`, 24 `speed`, 28 `direction`,
32 `topwait`, 36 `topcountdown`.

`floormove_t`: 12 `type`, 16 `crush`, 20 `sector`, 24 `direction`, 28 `newspecial`,
32 `texture` (int16), 34 padding (2), 36 `floordestheight`, 40 `speed`.

`plat_t`: 12 `sector`, 16 `speed`, 20 `low`, 24 `high`, 28 `wait`, 32 `count`,
36 `status`, 40 `oldstatus`, 44 `crush`, 48 `tag`, 52 `type`.

`lightflash_t`: 12 `sector`, 16 `count`, 20 `maxlight`, 24 `minlight`, 28 `maxtime`,
32 `mintime`.

`strobe_t`: 12 `sector`, 16 `count`, 20 `minlight`, 24 `maxlight`, 28 `darktime`,
32 `brighttime`.

`glow_t`: 12 `sector`, 16 `minlight`, 20 `maxlight`, 24 `direction`.

(Enum values for `type`/`status` are the ones in chapter 08 / `enums.json`.)

`P_UnArchiveSpecials`, per record (allocated with level lifetime, appended to the thinker
list in file order, i.e. **after all mobjs**):

| Class | Restore |
|---|---|
| ceiling | `sector := &sectors[idx]`; `sector.specialdata := it`; if stored function ≠ 0 → `T_MoveCeiling` (else stays NULL = in stasis); add thinker; `P_AddActiveCeiling(it)` |
| door | `sector`, `sector.specialdata := it`; function `T_VerticalDoor`; add |
| floor | `sector`, `sector.specialdata := it`; function `T_MoveFloor`; add |
| plat | `sector`, `sector.specialdata := it`; if stored function ≠ 0 → `T_PlatRaise`; add; `P_AddActivePlat(it)` |
| flash | `sector`; `T_LightFlash`; add (specialdata untouched) |
| strobe | `sector`; `T_StrobeFlash`; add |
| glow | `sector`; `T_Glow`; add |
| other | fatal "P_UnarchiveSpecials:Unknown tclass %i in savegame" |

The active ceiling/plat tables were cleared by `P_SpawnSpecials` during the level setup
that preceded the load.

### 4.8 `G_DoLoadGame`

```
gameaction := ga_nothing
read whole file
pos := 24                                     // skip description
if the 16 bytes at pos, as a C string, != "version " + VERSION: return    // silently ignored
pos += 16
gameskill := byte; gameepisode := byte; gamemap := byte
playeringame[0..3] := 4 bytes
G_InitNew(gameskill, gameepisode, gamemap)    // M_ClearRandom, level setup, spawns everything fresh
leveltime := (b0 << 16) + (b1 << 8) + b2
P_UnArchivePlayers(); P_UnArchiveWorld(); P_UnArchiveThinkers(); P_UnArchiveSpecials()
if byte at pos != 0x1D: fatal "Bad savegame"
(view-size / border refresh)
```

`deathmatch`, `netgame`, `respawnparm`, `fastparm`, `nomonsters` are **not** stored and keep
their current values. The menu's slot list reads only the first 24 bytes of each file.

### 4.9 Quirks to preserve (savegames)

- **Fast monsters after load:** `gameskill` is overwritten from the file *before*
  `G_InitNew`, so `G_InitNew`'s "previous skill" test sees the new value: loading a
  nightmare save from a non-nightmare session does not speed demons up, and loading a
  non-nightmare save from a nightmare session does not slow them down. With `fastparm`
  set, each load halves the demon tics again (chapter 01 §7.5).
- **RNG not saved:** both RNG indices are 0 after a load (`M_ClearRandom` in `G_InitNew`).
- **Thinker order changes:** all mobjs come first (in saved order), then all saved
  specials; non-saved thinkers are gone. A loaded game therefore runs thinkers in a
  different order than the game that was saved.
- **Lost state:** `T_FireFlicker` lights; platforms in stasis (function NULL, not in
  `activeceilings`) — they vanish (their `activeplats` entry is not restored either);
  switch/button timers (`buttonlist`), so a pressed switch keeps its "on" texture forever;
  the item-respawn queue; `sector.soundtarget`; mobj `target` (monsters forget their
  target, missiles forget their shooter); `player.attacker`; `player.message`.
- **Fractional loss:** sector floor/ceiling heights and sidedef offsets are saved as whole
  map units (`>> 16`, arithmetic shift = floor); a floor saved mid-move resumes from the
  truncated height.
- **`floorz`/`ceilingz`** are reset to the containing sector's heights, not the
  radius-wide values `P_CheckPosition` would compute.
- **Item respawn queue pollution:** the fresh level's mobjs are removed with
  `P_RemoveMobj`, which queues every non-dropped `MF_SPECIAL` item (except `MT_INV`,
  `MT_INS`) into the item-respawn queue with the just-restored `leveltime`. In
  `deathmatch == 2` those spots can later respawn duplicate items.
- **`tracer` is a dangling pointer** after load (stored raw, never fixed up; revenant
  tracers and the archvile fire use it). The original's behavior is undefined; a
  reimplementation should set it to NULL (or, optionally, store an object index) and
  document the choice. This is the only intentional deviation recommended here.
- `leveltime` is stored in 24 bits (wraps after 2^24 tics ≈ 5.5 days).
- A version mismatch is silently ignored (no message, game continues).
- In-stasis ceilings are saved with `function = 0` and restored in stasis.
- **DOS v1.9 layout uncertainty:** these offsets are for the gcc/i386 build. If the DOS
  executable packed structures differently (notably the 2-byte padding after
  `mobj_t.spawnpoint` and after `floormove_t.texture`), DOS `.dsg` files would differ in
  those places. Savegames never affect demo sync; cross-compatibility with DOS saves is
  not required by this spec.

---

## 5. Verification

Demos:
- `DEMO1` of any v1.9 IWAD: byte 0 = 109; length = 13 + 4·N_players·N_tics + 1; last
  byte 0x80; header players match the number of 4-byte groups per tic.
- Recording 1 tic of `angleturn = -640` writes byte `0xFE` (−512 after read-back); 640
  writes `0x03` (768); 1280 writes `0x05`; −1280 writes `0xFB`.
- Recording then playing back a demo yields identical per-tic state hashes (player x, y,
  z, angle, health, `prndindex`) on every tic, including across a level exit and
  intermission.
- The first demo ticcmd is applied in the same tic in which the demo's level is loaded;
  `leveltime` after N demo tics of play (no pauses, no menus) is N.
- Playing a `fast = 1` demo twice in one session: `states[477].tics` is quartered on the
  second play (original behaviour).
- End of `-playdemo` exits the program; end of an attract demo advances the sequence;
  end of `-timedemo` prints the tic counts.

Savegames:
- Saving then loading in single player reproduces: player struct (except pointers),
  every sector/line/side field listed in §4.5 (integer-truncated), every mobj position,
  momentum, state index, tics, flags, health; saved specials with identical fields.
- File structure: description at 0, `"version 110"` at 24, skill/ep/map at 40..42, first
  player record at offset 52 (two pad bytes at 50..51), marker 0x1D as last byte.
- After a load, the first `P_Random()` returns `rndtable[1]` = 8.
- The save file is written at the start of the `G_Ticker` *after* the one that consumed
  the `BT_SPECIAL|BTS_SAVEGAME` ticcmd, before that tic's thinking; the tic that consumed
  the special command ran with no fire/use/weapon-change buttons.
