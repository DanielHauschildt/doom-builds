# 01 — Startup, main loop, tic timing, ticcmds, game flow, config, cheats

Source files: `i_main.c`, `d_main.c`, `d_net.c`, `g_game.c`, `d_ticcmd.h`, `d_event.h`,
`doomdef.h`, `doomstat.[ch]`, `m_argv.c`, `m_misc.c`, `m_cheat.c`, `st_stuff.c` (cheats),
`i_system.c`, `i_net.c` (only the single-player defaults). Conventions: see `00-conventions.md`.

Everything in this chapter that touches `players[]`, `gameaction`, `gametic`, the RNG,
level loading or ticcmds is **sync-relevant**. Display, sound and platform I/O are not,
except where noted.

---

## 1. Core enums and constants

### 1.1 Game mode / mission / language (`doomdef.h`)

| enum `GameMode_t` | value | meaning |
|---|---|---|
| `shareware` | 0 | DOOM 1 shareware, episode 1 only |
| `registered` | 1 | DOOM 1 registered, episodes 1–3 |
| `commercial` | 2 | DOOM II (also Plutonia / TNT, see below) |
| `retail` | 3 | The Ultimate DOOM, episodes 1–4 |
| `indetermined` | 4 | no IWAD recognised |

`GameMission_t`: `doom`=0, `doom2`=1, `pack_tnt`=2, `pack_plut`=3, `none`=4.
`gamemission` is initialised to `doom` and **never assigned** in linuxdoom-1.10: Plutonia
and TNT run as plain `commercial`. `Language_t`: `english`=0, `french`=1, `german`=2,
`unknown`=3; `language` is `english` except when `doom2f.wad` is found (§3.2).

`VERSION = 110` (linuxdoom). The DOS release the IWAD demos were made with is v1.9, whose
`VERSION` is `109` — see chapter 12 §1.3 and chapter 13.

### 1.2 Other constants

| Name | Value | Notes |
|---|---|---|
| `TICRATE` | 35 | tics per second |
| `MAXPLAYERS` | 4 | |
| `MAXNETNODES` | 8 | |
| `BACKUPTICS` | 12 | ring size of ticcmd buffers |
| `MAXEVENTS` | 64 | event ring size (power of two) |
| `NUMKEYS` | 256 | size of `gamekeydown[]` |
| `SCREENWIDTH`×`SCREENHEIGHT` | 320×200 | |
| `MAX_DM_STARTS` | 10 | deathmatch starts kept (extra type-11 things ignored) |
| `BODYQUESIZE` | 32 | player-corpse queue (netgame respawns) |
| `SAVESTRINGSIZE` | 24 | savegame description |
| `VERSIONSIZE` | 16 | savegame version field |
| `SAVEGAMESIZE` | 0x2c000 | savegame buffer limit |
| `DEMOMARKER` | 0x80 | end-of-demo byte |

`gamestate_t`: `GS_LEVEL`=0, `GS_INTERMISSION`=1, `GS_FINALE`=2, `GS_DEMOSCREEN`=3.

`skill_t`: `sk_baby`=0, `sk_easy`=1, `sk_medium`=2, `sk_hard`=3, `sk_nightmare`=4.

`gameaction_t` (order matters only for readability): `ga_nothing`, `ga_loadlevel`,
`ga_newgame`, `ga_loadgame`, `ga_savegame`, `ga_playdemo`, `ga_completed`, `ga_victory`,
`ga_worlddone`, `ga_screenshot`.

`playerstate_t`: `PST_LIVE`=0, `PST_DEAD`=1, `PST_REBORN`=2.
`cheat_t` flags in `player.cheats`: `CF_NOCLIP`=1, `CF_GODMODE`=2, `CF_NOMOMENTUM`=4.

Other enums (weapons, ammo, powers, cards) are in `../data/enums.json`.
`maxammo[] = {200, 50, 300, 50}` (clip, shell, cell, missile).

### 1.3 Key codes (`doomdef.h`)

The platform layer must deliver keys as DOOM key codes: printable keys as their
**lower-case ASCII** code, plus:

| Key | Code | Key | Code |
|---|---|---|---|
| `KEY_RIGHTARROW` | 0xAE | `KEY_F1`..`KEY_F10` | 0x80+0x3B .. 0x80+0x44 |
| `KEY_LEFTARROW` | 0xAC | `KEY_F11` | 0x80+0x57 |
| `KEY_UPARROW` | 0xAD | `KEY_F12` | 0x80+0x58 |
| `KEY_DOWNARROW` | 0xAF | `KEY_BACKSPACE` | 127 |
| `KEY_ESCAPE` | 27 | `KEY_PAUSE` | 0xFF |
| `KEY_ENTER` | 13 | `KEY_EQUALS` | 0x3D |
| `KEY_TAB` | 9 | `KEY_MINUS` | 0x2D |
| `KEY_RSHIFT` | 0x80+0x36 | `KEY_RCTRL` | 0x80+0x1D |
| `KEY_RALT` = `KEY_LALT` | 0x80+0x38 | | |

---

## 2. Events and ticcmds

### 2.1 `event_t`, `D_PostEvent`, `D_ProcessEvents`

```
event_t { type: ev_keydown=0 | ev_keyup=1 | ev_mouse=2 | ev_joystick=3;
          data1: int  // key code, or button bitmask (bit0,1,2[,3])
          data2: int  // mouse/joystick x delta (mouse: +right)
          data3: int  // mouse/joystick y delta (mouse: +forward/up) }
```

`D_PostEvent(ev)`: `events[eventhead] := ev; eventhead := (eventhead+1) & 63`.
No overflow check: 64 unconsumed events silently wrap.

`D_ProcessEvents()`:

```
if gamemode == commercial and W_CheckNumForName("map01") < 0: return   // "store demo" build: no input
while eventtail != eventhead:
    ev := events[eventtail]
    if not M_Responder(ev): G_Responder(ev)      // menu first
    eventtail := (eventtail+1) & 63
```

### 2.2 `ticcmd_t` (8 bytes, in this order)

| Field | Type | Meaning |
|---|---|---|
| `forwardmove` | int8 | forward speed; ×2048 → momentum (`P_Thrust`, ch. 04) |
| `sidemove` | int8 | strafe speed (+ = right) |
| `angleturn` | int16 | added to `mo->angle` as `angleturn << 16` |
| `consistancy` | int16 | net sync check (§6.4) |
| `chatchar` | uint8 | chat character (HU, not sync-relevant) |
| `buttons` | uint8 | see below |

All arithmetic on these fields wraps to their width (C `char`/`short` stores).

### 2.3 Button bits (`d_event.h`)

Normal command (`BT_SPECIAL` clear):

| Bits | Name | Meaning |
|---|---|---|
| 0x01 | `BT_ATTACK` | fire |
| 0x02 | `BT_USE` | use |
| 0x04 | `BT_CHANGE` | weapon change requested |
| 0x38 | `BT_WEAPONMASK` | weapon number, `(buttons & 0x38) >> 3` (`BT_WEAPONSHIFT`=3) |
| 0x80 | `BT_SPECIAL` | special command, see next table |

Special command (`buttons & 0x80` set; the other meanings above are void):

| Bits | Name | Meaning |
|---|---|---|
| `buttons & 3` == 1 | `BTS_PAUSE` | toggle pause |
| `buttons & 3` == 2 | `BTS_SAVEGAME` | save game |
| 0x1C | `BTS_SAVEMASK` | slot, `(buttons & 0x1C) >> 2` (`BTS_SAVESHIFT`=2) |

(`BT_SPECIALMASK` = 3.)

### 2.4 Control variables and constants (`g_game.c`)

```
forwardmove[2] = {0x19, 0x32}      // 25 walk, 50 run   (modified by -turbo, §3.3)
sidemove[2]    = {0x18, 0x28}      // 24 walk, 40 run   (modified by -turbo)
angleturn[3]   = {640, 1280, 320}  // normal, fast, slow-start
SLOWTURNTICS   = 6
MAXPLMOVE      = forwardmove[1]    // evaluated at use time (after turbo)
TURBOTHRESHOLD = 0x32
```

State that persists between calls (all sync-irrelevant except through the cmds produced):
`gamekeydown[256]`, `turnheld`, `mousearray[4]` with `mousebuttons = &mousearray[1]`
(so index −1 is valid, used to disable a binding), `mousex`, `mousey`, `dclicktime`,
`dclickstate`, `dclicks`, `dclicktime2`, `dclickstate2`, `dclicks2`, `joyxmove`, `joyymove`,
`joyarray[5]` with `joybuttons = &joyarray[1]`, `sendpause`, `sendsave`, `savegameslot`,
`savedescription[32]`.

### 2.5 `G_Responder(ev)` → bool (eaten)

```
// spy mode (allowed even during demos)
if gamestate == GS_LEVEL and ev.type == ev_keydown and ev.data1 == KEY_F12
   and (singledemo or not deathmatch):
    do { displayplayer++; if displayplayer == MAXPLAYERS: displayplayer := 0 }
    while not playeringame[displayplayer] and displayplayer != consoleplayer
    return true

// any other input during demos / title opens the menu
if gameaction == ga_nothing and not singledemo and (demoplayback or gamestate == GS_DEMOSCREEN):
    if ev.type == ev_keydown or (ev.type == ev_mouse and ev.data1 != 0)
       or (ev.type == ev_joystick and ev.data1 != 0):
        M_StartControlPanel(); return true
    return false

if gamestate == GS_LEVEL:
    if HU_Responder(ev): return true      // chat
    if ST_Responder(ev): return true      // cheats (§12); always returns false in practice
    if AM_Responder(ev): return true      // automap
if gamestate == GS_FINALE:
    if F_Responder(ev): return true

switch ev.type:
  ev_keydown:
    if ev.data1 == KEY_PAUSE: sendpause := true; return true
    if ev.data1 < NUMKEYS: gamekeydown[ev.data1] := true
    return true
  ev_keyup:
    if ev.data1 < NUMKEYS: gamekeydown[ev.data1] := false
    return false
  ev_mouse:
    mousebuttons[0] := ev.data1 & 1; mousebuttons[1] := ev.data1 & 2; mousebuttons[2] := ev.data1 & 4
    mousex := ev.data2 * (mouseSensitivity + 5) / 10      // C int division, truncates toward 0
    mousey := ev.data3 * (mouseSensitivity + 5) / 10
    return true
  ev_joystick:
    joybuttons[0..3] := ev.data1 & 1, & 2, & 4, & 8
    joyxmove := ev.data2; joyymove := ev.data3
    return true
return false
```

Note `mousex`/`mousey` are **overwritten** (not accumulated) by each mouse event; they are
zeroed after being consumed by `G_BuildTiccmd`. Joystick values persist until the next
joystick event.

### 2.6 `G_BuildTiccmd(cmd)` — exact

```
cmd := *I_BaseTiccmd()            // all zero in linuxdoom
cmd.consistancy := consistancy[consoleplayer][maketic % BACKUPTICS]

strafe := gamekeydown[key_strafe] or mousebuttons[mousebstrafe] or joybuttons[joybstrafe]
speed  := gamekeydown[key_speed]  or joybuttons[joybspeed]          // 0 or 1
forward := 0; side := 0

// two-stage accelerative turning (keyboard + joystick only)
if joyxmove != 0 or gamekeydown[key_right] or gamekeydown[key_left]:
    turnheld += ticdup
else:
    turnheld := 0
tspeed := (turnheld < SLOWTURNTICS) ? 2 : speed

if strafe:
    if gamekeydown[key_right]: side += sidemove[speed]
    if gamekeydown[key_left]:  side -= sidemove[speed]
    if joyxmove > 0: side += sidemove[speed]
    if joyxmove < 0: side -= sidemove[speed]
else:
    if gamekeydown[key_right]: cmd.angleturn -= angleturn[tspeed]
    if gamekeydown[key_left]:  cmd.angleturn += angleturn[tspeed]
    if joyxmove > 0: cmd.angleturn -= angleturn[tspeed]
    if joyxmove < 0: cmd.angleturn += angleturn[tspeed]

if gamekeydown[key_up]:   forward += forwardmove[speed]
if gamekeydown[key_down]: forward -= forwardmove[speed]
if joyymove < 0: forward += forwardmove[speed]
if joyymove > 0: forward -= forwardmove[speed]
if gamekeydown[key_straferight]: side += sidemove[speed]
if gamekeydown[key_strafeleft]:  side -= sidemove[speed]

cmd.chatchar := HU_dequeueChatChar()

if gamekeydown[key_fire] or mousebuttons[mousebfire] or joybuttons[joybfire]:
    cmd.buttons |= BT_ATTACK
if gamekeydown[key_use] or joybuttons[joybuse]:
    cmd.buttons |= BT_USE
    dclicks := 0

for i in 0 .. NUMWEAPONS-2:                 // i = 0..7, keys '1'..'8'
    if gamekeydown['1' + i]:
        cmd.buttons |= BT_CHANGE | (i << BT_WEAPONSHIFT)
        break                               // lowest-numbered key wins

if mousebuttons[mousebforward]: forward += forwardmove[speed]

// forward-button double click = use
if mousebuttons[mousebforward] != dclickstate and dclicktime > 1:
    dclickstate := mousebuttons[mousebforward]
    if dclickstate: dclicks++
    if dclicks == 2: cmd.buttons |= BT_USE; dclicks := 0
    else: dclicktime := 0
else:
    dclicktime += ticdup
    if dclicktime > 20: dclicks := 0; dclickstate := 0

// strafe-button double click = use
bstrafe := mousebuttons[mousebstrafe] or joybuttons[joybstrafe]
if bstrafe != dclickstate2 and dclicktime2 > 1:
    dclickstate2 := bstrafe
    if dclickstate2: dclicks2++
    if dclicks2 == 2: cmd.buttons |= BT_USE; dclicks2 := 0
    else: dclicktime2 := 0
else:
    dclicktime2 += ticdup
    if dclicktime2 > 20: dclicks2 := 0; dclickstate2 := 0

forward += mousey
if strafe: side += mousex * 2
else:      cmd.angleturn -= mousex * 8          // int16 wrap
mousex := 0; mousey := 0

forward := clamp(forward, -MAXPLMOVE, MAXPLMOVE)
side    := clamp(side,    -MAXPLMOVE, MAXPLMOVE)  // note: clamped to forwardmove[1], not sidemove[1]
cmd.forwardmove += forward                         // int8 wrap
cmd.sidemove    += side

if sendpause:
    sendpause := false
    cmd.buttons := BT_SPECIAL | BTS_PAUSE            // replaces all buttons
if sendsave:
    sendsave := false
    cmd.buttons := BT_SPECIAL | BTS_SAVEGAME | (savegameslot << BTS_SAVESHIFT)
```

Weapon numbers produced: key `'1'`→0 (`wp_fist`) … `'7'`→6 (`wp_bfg`), `'8'`→7
(`wp_chainsaw`). Weapon 8 (`wp_supershotgun`) cannot be requested directly; the
fist→chainsaw and shotgun→super-shotgun substitutions happen in `P_PlayerThink`
(chapter 04/07). Mouse/joystick button bindings are indices into the `[−1..]` arrays.

### 2.7 Quirks to preserve (ticcmd building)

- **Strafe-50**: `side` is clamped to `forwardmove[1]` (50), so `key_strafe`+turn key
  (40) plus a strafe key (40) yields 50 sidemove, more than the normal maximum 40.
- Holding `key_strafe` with arrow keys resets nothing in `turnheld`: arrows still count as
  "turn held" for the acceleration counter even while they strafe.
- `-turbo` values above 255 % make `forwardmove[1]*scale/100` exceed 127; the result is
  stored through int8 (wraps). With exactly 256 % the run speed becomes 0x80 = −128, which
  is also the demo end marker (chapter 12).
- Special buttons **replace** the whole `buttons` byte for that tic (no fire/use).
- Mouse and joystick: mouse only contributes `mousebfire`, `mousebstrafe`,
  `mousebforward`; joystick contributes fire/strafe/use/speed buttons and signs of axes.

---

## 3. Startup (`main` → `D_DoomMain`)

`main` stores `argc/argv` in `myargc/myargv` and calls `D_DoomMain`.

`M_CheckParm(s)`: returns the first index `i` in `1..myargc-1` with
`strcasecmp(s, myargv[i]) == 0`, else 0. Many options read `myargv[p+1]` guarded only by
`p < myargc-1`.

### 3.1 `FindResponseFile`

For the first argument starting with `@`: read the named file (missing → print and exit);
tokens are maximal runs of bytes in `0x21..0x7A` (`' '+1 .. 'z'`); all other bytes
(including `{|}~` and ≥0x7B) are separators. New argv = `argv[0]`, file tokens, then the
original arguments that followed the `@file` argument (arguments *before* it are dropped).
Max 100 argv entries. Only the first `@` argument is processed.

### 3.2 `IdentifyVersion`

Directory `DOOMWADDIR` (env) or `"."`. `basedefault := $HOME/.doomrc` (missing `HOME` →
fatal error). Development switches `-shdev`, `-regdev`, `-comdev` set mode and dev paths
(ignore in a reimplementation). Otherwise test readability **in this order**, first hit wins:

| # | File | gamemode | extra |
|---|---|---|---|
| 1 | `doom2f.wad` | commercial | `language := french` |
| 2 | `doom2.wad` | commercial | |
| 3 | `plutonia.wad` | commercial | |
| 4 | `tnt.wad` | commercial | |
| 5 | `doomu.wad` | retail | |
| 6 | `doom.wad` | registered | |
| 7 | `doom1.wad` | shareware | |
| — | none | indetermined | continue anyway |

The found file becomes `wadfiles[0]`.

**Implementation guidance (not original behaviour):** because the user supplies the IWAD,
a reimplementation should also accept an explicit `-iwad <path>` and classify by lump
content when the name is unknown: `MAP01` present → commercial; else `E4M1` → retail;
else `E3M1` → registered; else `E1M1` → shareware. (Freedoom: `freedoom2.wad` →
commercial, `freedoom1.wad` → retail.) The *mission* (doom / doom2 / tnt / plutonia) comes from the file name; the *mode* comes
from the `E4M1` / `E3M1` lumps (ch16 §16.2), and the version-dependent logic then keys on
`gameversion` (ch16 §16.2.3).

### 3.3 `D_DoomMain` — order of operations

```
FindResponseFile(); IdentifyVersion()
modifiedgame := false
nomonsters  := CheckParm("-nomonsters") != 0
respawnparm := CheckParm("-respawn")    != 0
fastparm    := CheckParm("-fast")       != 0
devparm     := CheckParm("-devparm")    != 0
if CheckParm("-altdeath"): deathmatch := 2
else if CheckParm("-deathmatch"): deathmatch := 1
print title banner (mode-dependent; cosmetic)
-cdrom: basedefault := "c:/doomdata/default.cfg" (also changes savegame paths)
-turbo [n]: scale := 200; if p < myargc-1: scale := atoi(argv[p+1])
            clamp scale to [10, 400]
            forwardmove[0] := forwardmove[0]*scale/100; forwardmove[1] likewise
            sidemove[0], sidemove[1] likewise           // integer math
-wart e m: dev hack (rewrites the arg to -warp and adds a dev map file) — ignore
-file f1 f2 ...: modifiedgame := true; add each following arg until one starts with '-'
-playdemo X or (if absent) -timedemo X: add file "X.lmp" to the WAD list
startskill := sk_medium; startepisode := 1; startmap := 1; autostart := false
-skill n:   startskill := argv[p+1][0] - '1'; autostart := true          // no range check
-episode n: startepisode := argv[p+1][0] - '0'; startmap := 1; autostart := true
-timer n / -avg: only printed here (effect in P_SpawnSpecials, §8.5)
-warp:      if commercial: startmap := atoi(argv[p+1])
            else: startepisode := argv[p+1][0]-'0'; startmap := argv[p+2][0]-'0'
            autostart := true
V_Init(); M_LoadDefaults() (§11); Z_Init(); W_InitMultipleFiles(wadfiles)
if modifiedgame:
    if gamemode == shareware: fatal "You cannot -file with the shareware version. Register!"
    if gamemode == registered: each of e2m1..e2m9, e3m1, e3m3, e3m3, e3m4..e3m9,
        dphoof, bfgga0, heada1, cybra1, spida1d1 must exist, else fatal
        (sic: "e3m3" twice, e3m2 never checked)
    print "modified" banner and wait for Enter (cosmetic; skip)
M_Init(); R_Init(); P_Init(); I_Init()
D_CheckNetGame()                 // §6.1; may overwrite skill/episode/map/deathmatch/... on non-key nodes
S_Init(sfxVolume, musicVolume); HU_Init(); ST_Init()
-statcopy addr: external stats pointer (ignore)
-record X:   G_RecordDemo(X); autostart := true
-playdemo X: singledemo := true; G_DeferedPlayDemo(X); D_DoomLoop()      // never returns
-timedemo X: G_TimeDemo(X); D_DoomLoop()
-loadgame c: G_LoadGame("doomsav" + c + ".dsg")    // c = first char of argv[p+1]
if gameaction != ga_loadgame:
    if autostart or netgame: G_InitNew(startskill, startepisode, startmap)
    else: D_StartTitle()
D_DoomLoop()
```

Note that `G_InitNew` (direct call, not deferred) runs the first level load **before** the
main loop; `-loadgame` and `-playdemo` are deferred `gameaction`s executed by the first
`G_Ticker`.

Command-line options summary (sync-relevant ones in bold):

| Option | Effect |
|---|---|
| **`-skill n`** | `startskill = n-1` (char arithmetic, `'1'..'5'`) |
| **`-episode n`** | `startepisode = n`, `startmap = 1` |
| **`-warp e m` / `-warp m`** | start map (Doom 1 needs two args, Doom 2 one) |
| **`-nomonsters`** | no monsters spawned (P_SpawnMapThing) |
| **`-respawn`** | monsters respawn (`respawnmonsters`) |
| **`-fast`** | fast monsters (§7.1) |
| **`-deathmatch`, `-altdeath`** | `deathmatch = 1 / 2` |
| **`-turbo [n]`** | scales movement constants |
| **`-timer n`**, **`-avg`** | deathmatch level time limit (n min / 20 min) |
| `-record X`, `-playdemo X`, `-timedemo X`, `-maxdemo kb`, `-nodraw`, `-noblit` | chapter 12 |
| `-loadgame n` | load `doomsav<n>.dsg` |
| `-file ...` | PWADs |
| `-config f` | config file (§11) |
| `-net p host...`, `-dup n`, `-extratic`, `-port n` | network (§6) |
| `-devparm`, `-debugfile`, `-cdrom`, `-statcopy` | debug / platform |

### 3.4 Quirks to preserve (startup)

- `-skill 0` gives `startskill = -1`; `G_InitNew` clamps only the upper bound. Behaviour
  with skill −1 is undefined in the original (shift by negative in `P_SpawnMapThing`); a
  reimplementation may reject it.
- `-warp` on Doom 1 with only one argument reads past argv (crash in the original).
- `-episode` after `-warp`: `-warp` is parsed later and wins for the map; `-episode`
  always resets `startmap` to 1 but is parsed first.
- `fastparm` is **not** transmitted in the net start packet (§6.1): each node uses its own.

---

## 4. Main loop

### 4.1 `D_DoomLoop`

```
if demorecording: G_BeginRecording()          // writes demo header (ch. 12)
I_InitGraphics()
loop forever:
    I_StartFrame()
    if singletics:                             // -timedemo
        I_StartTic(); D_ProcessEvents()
        G_BuildTiccmd(&netcmds[consoleplayer][maketic % BACKUPTICS])
        if advancedemo: D_DoAdvanceDemo()
        M_Ticker(); G_Ticker()
        gametic++; maketic++
    else:
        TryRunTics()                           // runs ≥ 1 tic (or returns early, see below)
    S_UpdateSounds(players[consoleplayer].mo)
    D_Display()                                // also calls NetUpdate(); may run a blocking screen wipe
    (sound submit)
```

`I_GetTime()` returns whole tics since program start: `(sec - basesec)*35 + usec*35/1000000`.
`gametic` starts at 0 and is incremented after every `G_Ticker`. `maketic` counts ticcmds
built for the console player.

### 4.2 `NetUpdate` (single player and net)

```
nowtime := I_GetTime() / ticdup
newtics := nowtime - gametime; gametime := nowtime
if newtics <= 0: goto listen
if skiptics <= newtics: newtics -= skiptics; skiptics := 0
else: skiptics -= newtics; newtics := 0
netbuffer.player := consoleplayer
gameticdiv := gametic / ticdup
for i in 0 .. newtics-1:
    I_StartTic(); D_ProcessEvents()
    if maketic - gameticdiv >= BACKUPTICS/2 - 1: break      // at most 5 tics ahead
    G_BuildTiccmd(&localcmds[maketic % BACKUPTICS]); maketic++
if singletics: return
for each node i < doomcom.numnodes with nodeingame[i]:
    realstart := resendto[i]
    netbuffer.starttic := realstart (low byte); netbuffer.numtics := maketic - realstart
    if numtics > BACKUPTICS: fatal
    resendto[i] := maketic - doomcom.extratics
    netbuffer.cmds[j] := localcmds[(realstart + j) % BACKUPTICS] for j < numtics
    if remoteresend[i]: netbuffer.retransmitfrom := nettics[i]; HSendPacket(i, NCMD_RETRANSMIT)
    else: netbuffer.retransmitfrom := 0; HSendPacket(i, 0)
listen:
GetPackets()
```

Node 0 is always the local machine: `HSendPacket(0, …)` stores the packet in a one-slot
"rebound" buffer that the next `HGetPacket` returns as coming from node 0. **In single
player** (`numnodes = 1`, `ticdup = 1`, `extratics = 0`) the net layer therefore reduces to:

> each built `localcmds[t % 12]` is copied to `netcmds[consoleplayer][t % 12]`, and
> `nettics[0] = maketic`.

An implementation may replace the whole net layer with this for single-player/demo use.

### 4.3 `TryRunTics`

```
entertic := I_GetTime() / ticdup
realtics := entertic - oldentertics; oldentertics := entertic     // static
NetUpdate()
lowtic := min over nodes i with nodeingame[i] of nettics[i]
availabletics := lowtic - gametic/ticdup
if realtics < availabletics - 1: counts := realtics + 1
else if realtics < availabletics: counts := realtics
else: counts := availabletics
if counts < 1: counts := 1
frameon++
if not demoplayback:                                   // net clock adaptation
    i := first index with playeringame[i]
    if consoleplayer != i:                             // key player never adapts
        if nettics[0] <= nettics[nodeforplayer[i]]: gametime--
        frameskip[frameon & 3] := (oldnettics > nettics[nodeforplayer[i]])
        oldnettics := nettics[0]
        if frameskip[0..3] all true: skiptics := 1
while lowtic < gametic/ticdup + counts:                # wait for commands
    NetUpdate(); recompute lowtic
    if lowtic < gametic/ticdup: fatal "TryRunTics: lowtic < gametic"
    if I_GetTime()/ticdup - entertic >= 20: M_Ticker(); return     # give the menu a chance
repeat counts times:
    for i in 0 .. ticdup-1:
        if gametic/ticdup > lowtic: fatal
        if advancedemo: D_DoAdvanceDemo()
        M_Ticker()
        G_Ticker()
        gametic++
        if i != ticdup-1:                              # duplicated tics
            buf := (gametic/ticdup) % BACKUPTICS
            for every player j: netcmds[j][buf].chatchar := 0
                                if netcmds[j][buf].buttons & BT_SPECIAL: netcmds[j][buf].buttons := 0
    NetUpdate()
```

Per-tic order is therefore: `D_DoAdvanceDemo` (if pending) → `M_Ticker` → `G_Ticker` →
`gametic++`. Rendering never runs between those.

### 4.4 `D_Display` (sync-irrelevant summary)

Draws according to `gamestate`; on a `gamestate` change (or `wipegamestate = -1`) performs a
blocking melt wipe during which no tics run (tics simply accumulate and are caught up by
`TryRunTics`, bounded by the 5-tic look-ahead). Pause graphic `M_PAUSE` drawn when
`paused`. Calls `NetUpdate()` before presenting. Details in chapters 09/10.

---

## 5. `G_Ticker` — the game state machine

```
G_Ticker():
  for i in 0..3: if playeringame[i] and players[i].playerstate == PST_REBORN: G_DoReborn(i)

  while gameaction != ga_nothing:
      switch gameaction:
        ga_loadlevel:  G_DoLoadLevel()
        ga_newgame:    G_DoNewGame()
        ga_loadgame:   G_DoLoadGame()            // ch. 12
        ga_savegame:   G_DoSaveGame()            // ch. 12
        ga_playdemo:   G_DoPlayDemo()            // ch. 12
        ga_completed:  G_DoCompleted()
        ga_victory:    F_StartFinale()           // sets ga_nothing
        ga_worlddone:  G_DoWorldDone()
        ga_screenshot: M_ScreenShot(); gameaction := ga_nothing

  buf := (gametic / ticdup) % BACKUPTICS
  for i in 0..3 with playeringame[i]:
      cmd := &players[i].cmd
      *cmd := netcmds[i][buf]
      if demoplayback:  G_ReadDemoTiccmd(cmd)    // ch. 12
      if demorecording: G_WriteDemoTiccmd(cmd)   // ch. 12
      if cmd.forwardmove > TURBOTHRESHOLD and (gametic & 31) == 0 and ((gametic >> 5) & 3) == i:
          players[consoleplayer].message := player_names[i] + "is turbo!"   // HUSTR_PLR* + "%s is turbo!"
      if netgame and not netdemo and gametic % ticdup == 0:
          if gametic > BACKUPTICS and consistancy[i][buf] != cmd.consistancy:
              fatal "consistency failure (%i should be %i)"
          consistancy[i][buf] := players[i].mo ? (int16) players[i].mo.x : (int16) rndindex
                                 // rndindex = the M_Random index, not the P_Random one

  for i in 0..3 with playeringame[i]:
      if players[i].cmd.buttons & BT_SPECIAL:
          switch players[i].cmd.buttons & BT_SPECIALMASK:
            BTS_PAUSE:    paused ^= 1; pause/resume sound
            BTS_SAVEGAME: if savedescription[0] == 0: savedescription := "NET GAME"
                          savegameslot := (buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT
                          gameaction := ga_savegame      // executed at the start of the NEXT G_Ticker

  switch gamestate:
    GS_LEVEL:        P_Ticker(); ST_Ticker(); AM_Ticker(); HU_Ticker()
    GS_INTERMISSION: WI_Ticker()
    GS_FINALE:       F_Ticker()
    GS_DEMOSCREEN:   D_PageTicker()
```

Important consequences:

- A game action raised during a tic (e.g. `G_ExitLevel` from a line special inside
  `P_Ticker`) is executed at the beginning of the **next** `G_Ticker`.
- Game actions loop: e.g. `ga_completed` may produce `ga_victory` which is executed in the
  same `while`.
- After a level is (re)loaded inside the `while`, the **same** `G_Ticker` reads the next
  ticcmd and runs `P_Ticker` on the fresh level. This holds for `G_DoPlayDemo`,
  `G_DoNewGame`, `G_DoWorldDone`, `G_DoLoadLevel` (single-player death) and `G_DoLoadGame`.
- Ticcmds are copied (and read from / written to a demo) every tic in **every** gamestate,
  including intermission, finale and demo screen. Intermission and finale use
  `players[i].cmd.buttons` (chapter 10).
- Commands of players not in game are not copied (their `cmd` keeps stale contents).

### 5.1 `P_Ticker` gating (from `p_tick.c`, for reference)

```
if paused: return
if not netgame and menuactive and not demoplayback and players[consoleplayer].viewz != 1: return
for i with playeringame[i]: P_PlayerThink(&players[i])
P_RunThinkers(); P_UpdateSpecials(); P_RespawnSpecials()
leveltime++
```

`viewz == 1` is set by `P_SetupLevel` for the console player and means "no tic run yet on
this level", so the first tic of a level always runs even with the menu open.

---

## 6. Network basics (sync-relevant parts)

### 6.1 `D_CheckNetGame` and `D_ArbitrateNetStart`

```
for i < MAXNETNODES: nodeingame[i] := false; nettics[i] := 0; remoteresend[i] := false; resendto[i] := 0
I_InitNetwork()
   single player (no -net): netgame := false; numplayers := numnodes := 1; consoleplayer := 0;
                            ticdup := (-dup n) ? clamp(n,1,9) : 1; extratics := -extratic ? 1 : 0
   -net p host...: netgame := true; consoleplayer := p-1; numnodes := 1 + number of hosts;
                   numplayers := numnodes
consoleplayer := displayplayer := doomcom.consoleplayer
if netgame: D_ArbitrateNetStart()
ticdup := doomcom.ticdup; maxsend := max(1, BACKUPTICS/(2*ticdup) - 1)
for i < numplayers: playeringame[i] := true
for i < numnodes:   nodeingame[i] := true
```

`D_ArbitrateNetStart` sets `autostart := true`. Player 0 (key player) repeatedly sends a
setup packet (flag `NCMD_SETUP`) to all nodes until it has received any packet from each
node 1..numnodes-1:

| Field | Value |
|---|---|
| `retransmitfrom` | `startskill | (deathmatch << 6) | (nomonsters ? 0x20 : 0) | (respawnparm ? 0x10 : 0)` |
| `starttic` | `startepisode * 64 + startmap` (byte) |
| `player` | `VERSION` |
| `numtics` | 0 |

Other nodes wait for it; mismatched `player` (version) is fatal; they decode
`startskill = rf & 15`, `deathmatch = (rf & 0xC0) >> 6`, `nomonsters = (rf & 0x20) != 0`,
`respawnparm = (rf & 0x10) != 0`, `startmap = st & 0x3F`, `startepisode = st >> 6`.
Pressing Escape during arbitration aborts.

### 6.2 Packet format (`doomdata_t`, host byte order)

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | `checksum` (low 28 bits = checksum, always 0 on Unix; flags `NCMD_EXIT` 0x80000000, `NCMD_RETRANSMIT` 0x40000000, `NCMD_SETUP` 0x20000000, `NCMD_KILL` 0x10000000) |
| 4 | 1 | `retransmitfrom` (low byte of tic) |
| 5 | 1 | `starttic` (low byte of tic) |
| 6 | 1 | `player` (bit 7 = drone) |
| 7 | 1 | `numtics` |
| 8 | 8·n | `cmds[numtics]` (ticcmd_t) |

Packet length must equal `8 + 8*numtics`. Tic numbers are reconstructed by
`ExpandTics(low)`: `delta = low - (maketic & 0xFF)`; if `|delta| ≤ 64` → `(maketic & ~0xFF) + low`;
if `delta > 64` → `… - 256 + low`; if `delta < -64` → `… + 256 + low`.

`GetPackets` (per received packet, ignoring `NCMD_SETUP` packets): `netconsole = player & 0x7F`;
on `NCMD_EXIT` mark node and player out of game, message "Player N left the game"
(and stop demo recording); `NCMD_KILL` → fatal; record `nodeforplayer`; handle retransmit
requests (`resendcount`, `RESENDCOUNT` = 10); drop duplicates/out-of-order
(`realend <= nettics[node]`); if `realstart > nettics[node]` set `remoteresend[node]` and drop;
else copy the new commands into `netcmds[netconsole][t % 12]` for
`t = nettics[node] .. realend-1`.

`D_QuitNetGame` (on quit/error, only if `netgame && usergame && !demoplayback`): sends
`NCMD_EXIT` with `numtics = 0` to every in-game node 1.. four times, with a 1/70 s wait each.

### 6.3 `ticdup`

With `ticdup = n > 1` one ticcmd drives `n` consecutive game tics; between the duplicated
tics `chatchar` is cleared and any special-button command is cleared to 0 (§4.3). Turn
acceleration and double-click timers count `ticdup` per built command.

### 6.4 Consistency

Each node puts `consistancy[consoleplayer][maketic % 12]` into its command; `G_Ticker`
compares (only when `netgame && !netdemo && gametic % ticdup == 0 && gametic > 12`) and then
stores the low 16 bits of `mo->x` (or `rndindex` if no `mo`). A mismatch is a fatal error.
Demos do not store it.

### 6.5 Single-player vs netgame differences that affect sync

| Where | netgame | single player |
|---|---|---|
| `G_DoReborn` | respawn at a start spot (§8.5) | reload the whole level (`ga_loadlevel`) |
| `P_Ticker` menu pause | never | pauses while menu open (not in demo playback) |
| Cheats (`ST_Responder`) | disabled except `idclev` | enabled |
| `P_SpawnMapThing` | spawns things flagged multiplayer-only (options & 16) | skips them |
| Weapon pickups (ch. 07) | in coop / `deathmatch==1`, placed weapons stay | removed |
| `G_DoCompleted` / WI | netgame stats screen | single stats |

`netgame` is true during playback of a demo whose header has `playeringame[1]` set
(chapter 12), so these rules apply to multiplayer demos.

---

## 7. New game, level load

### 7.1 `G_InitNew(skill, episode, map)`

```
if paused: paused := false; S_ResumeSound()
if skill > sk_nightmare: skill := sk_nightmare
if gameversion >= exe_ultimate:              // ch16 §16.5.17 (the linuxdoom gamemode clamp is not the reference)
    if episode == 0: episode := 4            // no other clamping
else:
    if episode < 1: episode := 1
    if episode > 3: episode := 3
if episode > 1 and gamemode == shareware: episode := 1
if map < 1: map := 1
if map > 9 and gamemode != commercial: map := 9
M_ClearRandom()                     // rndindex := prndindex := 0  (both RNGs)
respawnmonsters := (skill == sk_nightmare or respawnparm)

if fastparm or (skill == sk_nightmare and gameskill != sk_nightmare):
    for s in S_SARG_RUN1 .. S_SARG_PAIN2 (state indices 477..489): states[s].tics >>= 1
    mobjinfo[MT_BRUISERSHOT].speed := 20*FRACUNIT
    mobjinfo[MT_HEADSHOT].speed    := 20*FRACUNIT
    mobjinfo[MT_TROOPSHOT].speed   := 20*FRACUNIT
else if skill != sk_nightmare and gameskill == sk_nightmare:
    for s in 477..489: states[s].tics <<= 1
    mobjinfo[MT_BRUISERSHOT].speed := 15*FRACUNIT
    mobjinfo[MT_HEADSHOT].speed    := 10*FRACUNIT
    mobjinfo[MT_TROOPSHOT].speed   := 10*FRACUNIT

for i in 0..3: players[i].playerstate := PST_REBORN
usergame := true; paused := false; demoplayback := false
automapactive := false; viewactive := true
gameepisode := episode; gamemap := map; gameskill := skill
skytexture := (commercial) ? (gamemap < 12 ? SKY1 : gamemap < 21 ? SKY2 : SKY3)
                           : SKY<episode>  (1..4)
G_DoLoadLevel()
```

`gameskill` (the *previous* skill) is read before it is overwritten; its initial value at
program start is 0 (`sk_baby`).

### 7.2 `G_DoLoadLevel`

```
skyflatnum := R_FlatNumForName("F_SKY1")
if gamemode == commercial or gamemode == pack_tnt or gamemode == pack_plut:   // see quirk
    skytexture := gamemap < 12 ? SKY1 : gamemap < 21 ? SKY2 : SKY3
levelstarttic := gametic
if wipegamestate == GS_LEVEL: wipegamestate := -1          // force wipe
gamestate := GS_LEVEL
for i in 0..3:
    if playeringame[i] and players[i].playerstate == PST_DEAD: players[i].playerstate := PST_REBORN
    players[i].frags[0..3] := 0                            // frags reset every level
P_SetupLevel(gameepisode, gamemap, 0, gameskill)           // ch. 03/04
displayplayer := consoleplayer
starttime := I_GetTime()
gameaction := ga_nothing
clear gamekeydown[], joyxmove, joyymove, mousex, mousey, mousebuttons[], joybuttons[]
sendpause := sendsave := paused := false
```

`P_SetupLevel` resets `leveltime := 0`, `totalkills/items/secret := 0`, every player's
`killcount/itemcount/secretcount := 0`, sets `players[consoleplayer].viewz := 1`,
`bodyqueslot := 0`, collects `playerstarts[]`/`deathmatchstarts[]`, spawns things (players
via `P_SpawnPlayer`, which calls `G_PlayerReborn` for `PST_REBORN` players), and in
deathmatch then spawns every in-game player with `players[i].mo := NULL;
G_DeathMatchSpawnPlayer(i)` in index order (§8.4). The level lump is `MAPxx` (commercial,
two digits) or `ExMy`.

### 7.3 `G_DoNewGame` / `G_DeferedInitNew`

`G_DeferedInitNew(skill, ep, map)` stores `d_skill/d_episode/d_map` and sets
`gameaction := ga_newgame`. Used by the menu and by the `idclev` cheat.

```
G_DoNewGame():
  demoplayback := false; netdemo := false; netgame := false; deathmatch := 0
  playeringame[1] := playeringame[2] := playeringame[3] := false
  respawnparm := false; fastparm := false; nomonsters := false
  consoleplayer := 0
  G_InitNew(d_skill, d_episode, d_map)
  gameaction := ga_nothing
```

### 7.4 Skill effects (summary, with cross-references)

| Effect | Condition | Where |
|---|---|---|
| Thing spawn filter bit | baby/easy → `MTF_EASY`(1); medium → `MTF_NORMAL`(2); hard/nightmare → `MTF_HARD`(4) | `P_SpawnMapThing` (`bit = 1` for baby, `4` for nightmare, else `1 << (skill-1)`) |
| Ammo pickups doubled | baby, nightmare | `P_GiveAmmo` (ch. 07) |
| Damage to players halved | baby | `P_DamageMobj` (ch. 07) |
| Monster `reactiontime` = 0 at spawn | nightmare | `P_SpawnMobj` (ch. 04) |
| Monsters respawn | nightmare or `-respawn` | `respawnmonsters` (ch. 04) |
| Fast monsters | nightmare or `-fast` | `G_InitNew` (above) + `A_Chase` (ch. 06) |

### 7.5 Quirks to preserve (new game)

- **Cumulative `-fast` halving.** With `fastparm` set, *every* `G_InitNew` halves the
  demon/spectre state tics again (1→0, 2→1, …): a second new game, demo, `idclev` *before*
  `fastparm` is cleared, or a savegame load (which calls `G_InitNew`) compounds it. Fast
  settings are undone only by a transition *from* `gameskill == sk_nightmare` to a
  non-nightmare skill. Starting a non-fast game after a `-fast` game keeps fast demons.
  This matters for attract-mode demo sequences.
- `G_DoNewGame` clears `fastparm/respawnparm/nomonsters`, so menu new game and `idclev`
  drop those command-line options (but not already-halved state tics).
- `M_ClearRandom` is called only by `G_InitNew`: single-player death reloads and
  `G_DoWorldDone` level transitions do **not** reset the RNG.
- **Sky bug:** `G_DoLoadLevel` compares `gamemode` (a `GameMode_t`) against `pack_tnt` (2)
  and `pack_plut` (3), which numerically equal `commercial` and `retail`. In The Ultimate
  DOOM (retail) every map therefore gets SKY1 (maps < 12). Visual only. (DOS v1.9 shows
  per-episode skies; choose per chapter 13.)

---

## 8. Players: reborn, spawning, death respawn

### 8.1 `G_PlayerReborn(player)`

```
save frags[4], killcount, itemcount, secretcount
zero the whole player_t
restore frags, killcount, itemcount, secretcount
usedown := attackdown := true          // nothing happens until buttons are released
playerstate := PST_LIVE
health := MAXHEALTH (100)
readyweapon := pendingweapon := wp_pistol
weaponowned[wp_fist] := weaponowned[wp_pistol] := true
ammo[am_clip] := 50
maxammo[i] := maxammo_table[i] for all 4
```

`G_InitPlayer(p)` just calls `G_PlayerReborn(p)`.

### 8.2 `G_PlayerFinishLevel(player)` (from `G_DoCompleted`)

`powers[*] := 0; cards[*] := false; mo->flags &= ~MF_SHADOW; extralight := 0;
fixedcolormap := 0; damagecount := 0; bonuscount := 0`.

### 8.3 `G_CheckSpot(playernum, mthing)` → bool

```
if players[playernum].mo == NULL:                  // first spawn of the level (deathmatch start)
    for i in 0 .. playernum-1:
        if players[i].mo.x == mthing.x << 16 and players[i].mo.y == mthing.y << 16: return false
    return true
x := mthing.x << 16; y := mthing.y << 16
if not P_CheckPosition(players[playernum].mo, x, y): return false
if bodyqueslot >= BODYQUESIZE: P_RemoveMobj(bodyque[bodyqueslot % 32])     // flush old corpse
bodyque[bodyqueslot % 32] := players[playernum].mo; bodyqueslot++
ss := R_PointInSubsector(x, y)
an := (uint32)(ANG45 * (mthing.angle / 45)) >> ANGLETOFINESHIFT    // wrapping; C int division; a multiple of 1024
(xa, ya) := fog offset for an, table below         // NOT always finecosine/finesine
mo := P_SpawnMobj(x + 20*xa, y + 20*ya, ss.sector.floorheight, MT_TFOG)   [RNG] (inside P_SpawnMobj)
if players[consoleplayer].viewz != 1: S_StartSound(mo, sfx_telept)
return true
```

In the DOS executable `an` is signed, so the four angles from 180° up index before the start of the
tables and read `finetangent`. All arithmetic wraps to int32 (`20*finetangent[0]` overflows):

| `an` | mapthing angle | `xa` | `ya` |
|---|---|---|---|
| 0, 1024, 2048, 3072 | 0, 45, 90, 135 | `finecosine[an]` | `finesine[an]` |
| 4096 | 180 | `finetangent[2048]` = 25 | `finetangent[0]` = −170910304 |
| 5120 | 225 | `finetangent[3072]` = 65586 | `finetangent[1024]` = −65485 |
| 6144 | 270 | `finesine[0]` = 25 | `finetangent[2048]` = 25 |
| 7168 | 315 | `finesine[1024]` = 46358 | `finetangent[3072]` = 65586 |

So a player who respawns facing west gets a fog far outside the map.

`P_CheckPosition` is evaluated with the *dead* body as the test object (its radius/flags),
and has the usual side effects of `P_CheckPosition` (globals `tmfloorz` etc., ch. 05).

### 8.4 `G_DeathMatchSpawnPlayer(playernum)`

```
selections := number of deathmatch starts collected (≤ 10)
if selections < 4: fatal "Only %i deathmatch spots, 4 required"
repeat 20 times:
    i := P_Random() % selections                          [RNG]
    if G_CheckSpot(playernum, &deathmatchstarts[i]):
        deathmatchstarts[i].type := playernum + 1          // permanent modification
        P_SpawnPlayer(&deathmatchstarts[i])                 [RNG] (P_SpawnMobj)
        return
P_SpawnPlayer(&playerstarts[playernum])                     [RNG] (P_SpawnMobj)
```

### 8.5 `G_DoReborn(playernum)`

```
if not netgame:
    gameaction := ga_loadlevel            // whole level reloads, same skill/map, RNG not reset
else:
    players[playernum].mo.player := NULL  // detach corpse
    if deathmatch: G_DeathMatchSpawnPlayer(playernum); return
    if G_CheckSpot(playernum, &playerstarts[playernum]):
        P_SpawnPlayer(&playerstarts[playernum]); return
    for i in 0..3:
        if G_CheckSpot(playernum, &playerstarts[i]):
            playerstarts[i].type := playernum + 1     // pretend to be that start
            P_SpawnPlayer(&playerstarts[i])
            playerstarts[i].type := i + 1
            return
    P_SpawnPlayer(&playerstarts[playernum])          // will be stuck inside something
```

`P_SpawnPlayer` (ch. 04) calls `G_PlayerReborn` because `playerstate == PST_REBORN`
(set by `P_DeathThink` when use is pressed), creates the mobj (one [RNG] in
`P_SpawnMobj`), sets angle `ANG45*(angle/45)`, color translation from `type`, gives all
keys in deathmatch, etc.

Deathmatch level timer (`P_SpawnSpecials`, `P_UpdateSpecials`): if `deathmatch` and `-avg`,
`levelTimeCount = 20*60*35`; if `deathmatch` and `-timer n`, `levelTimeCount = n*60*35`
(`-timer` wins as it is processed second). Each `P_UpdateSpecials` decrements it and calls
`G_ExitLevel` when it reaches exactly 0 (so `-timer 0` never ends).

### 8.6 Quirks to preserve (players)

- The first-spawn branch of `G_CheckSpot` dereferences `players[i].mo` for every
  `i < playernum` without checking `playeringame[i]` (crash in the original if a lower
  player is absent; a reimplementation should skip absent players).
- `G_DoReborn`'s loop re-tests the player's own start (already failed) and on success
  pushes a body into the queue and spawns a fog **per successful check only**.
- `deathmatchstarts[i].type` is overwritten and never restored.
- Body queue: the 33rd netgame respawn removes the oldest queued corpse (even if it has
  been gibbed / is a different object state).

---

## 9. Level completion and transitions

### 9.1 Exits

```
G_ExitLevel():        secretexit := false; gameaction := ga_completed
G_SecretExitLevel():  secretexit := not (gamemode == commercial and W_CheckNumForName("map31") < 0)
                      gameaction := ga_completed
```

Callers: exit linedef specials (switch/walkover), `A_BossDeath`/`A_BrainDie` (ch. 06/08),
deathmatch timer.

### 9.2 `G_DoCompleted`

```
gameaction := ga_nothing
for in-game players: G_PlayerFinishLevel(i)
if automapactive: AM_Stop()
if gamemode != commercial:
    if gamemap == 8: gameaction := ga_victory; return        // no intermission after ExM8
    if gamemap == 9: for all 4 players: players[i].didsecret := true
wminfo.didsecret := players[consoleplayer].didsecret
wminfo.epsd := gameepisode - 1; wminfo.last := gamemap - 1
// wminfo.next is 0-based
if commercial:
    if secretexit:
        if gamemap == 15: next := 30         // MAP31
        if gamemap == 31: next := 31         // MAP32
        (other maps: wminfo.next is NOT assigned — keeps its previous value)
    else:
        if gamemap == 31 or 32: next := 15   // MAP16
        else: next := gamemap                // MAP(n+1)
else:
    if secretexit: next := 8                 // ExM9
    else if gamemap == 9: next := {E1: 3, E2: 5, E3: 6, E4: 2}[gameepisode]   // E1M4, E2M6, E3M7, E4M3
    else: next := gamemap
wminfo.maxkills/maxitems/maxsecret := totalkills/totalitems/totalsecret; maxfrags := 0
wminfo.partime := 35 * (commercial ? cpars[gamemap-1] : pars[gameepisode][gamemap])
wminfo.pnum := consoleplayer
for i in 0..3: plyr[i] := {in: playeringame[i], skills: killcount, sitems: itemcount,
                           ssecret: secretcount, stime: leveltime, frags: frags[0..3]}
gamestate := GS_INTERMISSION; viewactive := false; automapactive := false
WI_Start(&wminfo)
```

Par times (seconds):

| Doom 1 | M1 | M2 | M3 | M4 | M5 | M6 | M7 | M8 | M9 |
|---|---|---|---|---|---|---|---|---|---|
| E1 | 30 | 75 | 120 | 90 | 165 | 180 | 180 | 30 | 165 |
| E2 | 90 | 90 | 90 | 120 | 90 | 360 | 240 | 30 | 170 |
| E3 | 90 | 45 | 90 | 150 | 90 | 90 | 165 | 30 | 135 |

(`pars[4][10]`, row 0 and column 0 are zero. Episode 4 indexes `pars[4]`, past the end of
the array — the par is not displayed for episode 4 (ch. 10), so its value is irrelevant.)

Doom II `cpars[32]` (MAP01..MAP32):
`30,90,120,120,90,150,120,120,270,90, 210,150,150,150,210,150,420,150,210,150,
240,150,180,150,150,300,330,420,300,180, 120,30`.

### 9.3 `G_WorldDone` (called by the intermission when it finishes) and `G_DoWorldDone`

```
G_WorldDone():
  gameaction := ga_worlddone
  if secretexit: players[consoleplayer].didsecret := true
  if commercial:
      if gamemap in {15, 31} and secretexit, or gamemap in {6, 11, 20, 30}:
          F_StartFinale()          // sets gameaction := ga_nothing, gamestate := GS_FINALE

G_DoWorldDone():
  gamestate := GS_LEVEL
  gamemap := wminfo.next + 1
  G_DoLoadLevel()
  gameaction := ga_nothing; viewactive := true
```

In DOOM II the finale text screen, when skipped (any `players[i].cmd.buttons` nonzero after
`finalecount > 50`), sets `ga_worlddone` (or starts the cast for MAP30) — chapter 10.
Doom 1 `ga_victory` (ExM8) → `F_StartFinale` → end sequence; the game does not continue.

### 9.4 Next-map summary

| Mode | From | Normal exit | Secret exit |
|---|---|---|---|
| Doom 1 | ExM1–ExM7 | ExM(n+1) | ExM9 |
| Doom 1 | ExM8 | finale (no intermission) | finale |
| Doom 1 | E1M9/E2M9/E3M9/E4M9 | E1M4/E2M6/E3M7/E4M3 | ExM9 again |
| Doom 2 | MAP15 | MAP16 | MAP31 (text screen first) |
| Doom 2 | MAP31 | MAP16 | MAP32 (text screen first) |
| Doom 2 | MAP32 | MAP16 | previous `wminfo.next` (quirk) |
| Doom 2 | other | MAP(n+1) (text after 6, 11, 20; cast after 30) | previous `wminfo.next` (quirk) |

### 9.5 Quirks to preserve (transitions)

- Doom 2 secret exit on a map other than 15/31 leaves `wminfo.next` unchanged (value
  from the last completed level; 0 = MAP01 at program start).
- Doom 1 secret exit from ExM9 goes to ExM9 again.
- `didsecret` is set for all four players when leaving ExM9.
- `frags` are cleared on every level load, `killcount` etc. in `P_SetupLevel`.

---

## 10. Title / attract loop

### 10.1 `D_StartTitle`, `D_AdvanceDemo`, `D_PageTicker`

```
D_StartTitle():  gameaction := ga_nothing; demosequence := -1; D_AdvanceDemo()
D_AdvanceDemo(): advancedemo := true          // acted on at the start of the next tic (§4.3)
D_PageTicker():  if --pagetic < 0: D_AdvanceDemo()       // called from G_Ticker in GS_DEMOSCREEN
D_PageDrawer():  draw patch `pagename` at (0,0)
```

A page with `pagetic = N` is therefore ticked `N+1` times before the advance is requested.

### 10.2 `D_DoAdvanceDemo`

```
players[consoleplayer].playerstate := PST_LIVE
advancedemo := false; usergame := false; paused := false; gameaction := ga_nothing
demosequence := (demosequence + 1) % ((gameversion == exe_ultimate or gameversion == exe_final) ? 7 : 6)
// (see ch16 §16.5.19; not gamemode == retail)
```

| `demosequence` | shareware / registered / indetermined | retail | commercial |
|---|---|---|---|
| 0 | page `TITLEPIC`, 170 tics, music `mus_intro` | same | page `TITLEPIC`, 385 tics (35·11), music `mus_dm2ttl` |
| 1 | play `demo1` | same | same |
| 2 | page `CREDIT`, 200 | same | same |
| 3 | play `demo2` | same | same |
| 4 | page `HELP2`, 200 (page `CREDIT` if `gameversion >= exe_ultimate`) | page `CREDIT`, 200 | page `TITLEPIC`, 385, music `mus_dm2ttl` |
| 5 | play `demo3` | same | same |
| 6 | — | play `demo4` | — |

Pages set `gamestate := GS_DEMOSCREEN`. "Play" means `G_DeferedPlayDemo(name)` (chapter
12); the demo ends via `G_CheckDemoStatus`, which calls `D_AdvanceDemo`. Music is started
only where listed (DOOM 1 page 2/4 keep playing the intro music).

During the attract loop any key / mouse button / joystick button opens the menu
(`G_Responder`, §2.5). In a commercial IWAD lacking `map01`, all input is ignored (§2.1).

---

## 11. Configuration file (`M_LoadDefaults` / `M_SaveDefaults`)

File: `-config <file>` or `$HOME/.doomrc`. `M_LoadDefaults` first sets every entry to its
default, then reads lines with `fscanf("%79s %[^\n]\n")`: a name and the rest of the line.
Value parsing: starts with `"` → string (quotes stripped: first char removed and last char
of the line truncated); starts with `0x` → hex; otherwise `%i` (decimal, or `0x`/leading-0
octal). Unknown names are ignored. `M_SaveDefaults` (on quit) writes `name\t\tvalue` per
entry in table order; strings as `"text"`. (An entry is treated as a string iff its
*default* value lies outside `(-0xfff, 0xfff)`, i.e. is a pointer.)

| Name | Variable | Default |
|---|---|---|
| `mouse_sensitivity` | mouseSensitivity | 5 |
| `sfx_volume` | snd_SfxVolume | 8 |
| `music_volume` | snd_MusicVolume | 8 |
| `show_messages` | showMessages | 1 |
| `key_right` | key_right | 0xAE (174, right arrow) |
| `key_left` | key_left | 0xAC (172) |
| `key_up` | key_up | 0xAD (173) |
| `key_down` | key_down | 0xAF (175) |
| `key_strafeleft` | key_strafeleft | `,` (44) |
| `key_straferight` | key_straferight | `.` (46) |
| `key_fire` | key_fire | KEY_RCTRL (157) |
| `key_use` | key_use | space (32) |
| `key_strafe` | key_strafe | KEY_RALT (184) |
| `key_speed` | key_speed | KEY_RSHIFT (182) |
| `sndserver` | sndserver_filename | `"sndserver"` (platform) |
| `mb_used` | mb_used | 2 (zone MB; platform) |
| `mousedev` | mousedev | `"/dev/ttyS0"` (Linux only) |
| `mousetype` | mousetype | `"microsoft"` (Linux only) |
| `use_mouse` | usemouse | 1 |
| `mouseb_fire` | mousebfire | 0 |
| `mouseb_strafe` | mousebstrafe | 1 |
| `mouseb_forward` | mousebforward | 2 |
| `use_joystick` | usejoystick | 0 |
| `joyb_fire` | joybfire | 0 |
| `joyb_strafe` | joybstrafe | 1 |
| `joyb_use` | joybuse | 3 |
| `joyb_speed` | joybspeed | 2 |
| `screenblocks` | screenblocks | 9 |
| `detaillevel` | detailLevel | 0 |
| `snd_channels` | numChannels | 3 |
| `usegamma` | usegamma | 0 |
| `chatmacro0`..`chatmacro9` | chat_macros[0..9] | `HUSTR_CHATMACRO0..9`: "No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!", "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes" |

None of these affect game state directly; they only shape the ticcmds produced.

---

## 12. Cheats

### 12.1 Matching algorithm (`cht_CheckCheat`)

Each cheat is a byte sequence stored **scrambled**, with a cursor `p` (initially the
start). `SCRAMBLE(a)` permutes the 8 bits of `a`:

```
SCRAMBLE(a) = ((a&1)<<7) + ((a&2)<<5) + (a&4) + ((a&8)<<1)
            + ((a&16)>>1) + (a&32) + ((a&64)>>5) + ((a&128)>>7)
```

Special bytes in a sequence: `1` = start of parameter area, `0` = parameter slot,
`0xFF` = end.

```
cht_CheckCheat(cht, key):        // key = (char) ev.data1
    if *p == 0:                  // parameter slot: store raw key
        *p := key; p++
    else if SCRAMBLE((uint8)key) == *p:
        p++
    else:
        p := start               // the mismatching key is NOT re-tested against byte 0
    if *p == 1: p++              // skip parameter marker
    else if *p == 0xFF:
        p := start; return 1
    return 0

cht_GetParam(cht, buf):          // copy parameter bytes after marker 1, zeroing them
    q := position after the byte 1
    repeat: c := *q; *buf++ := c; *q++ := 0   while c != 0 and *q != 0xFF
    if *q == 0xFF: *buf := 0
```

Equivalent plaintext (an implementation can compare plaintext with identical cursor
semantics):

| Cheat | Plaintext | Params |
|---|---|---|
| `cheat_mus` | `idmus` | 2 chars |
| `cheat_god` | `iddqd` | |
| `cheat_ammo` | `idkfa` | |
| `cheat_ammonokey` | `idfa` | |
| `cheat_noclip` | `idspispopd` | |
| `cheat_commercial_noclip` | `idclip` | |
| `cheat_powerup[0..5]` | `idbeholdv`, `idbeholds`, `idbeholdi`, `idbeholdr`, `idbeholda`, `idbeholdl` | |
| `cheat_powerup[6]` | `idbehold` | |
| `cheat_choppers` | `idchoppers` | |
| `cheat_clev` | `idclev` | 2 chars |
| `cheat_mypos` | `idmypos` | |

Keys must arrive as lower-case codes. Parameter slots accept any key.

### 12.2 `ST_Responder` cheat dispatch (keydown events while `gamestate == GS_LEVEL` and the chat did not eat the key)

`plyr = &players[consoleplayer]`. Each `cht_CheckCheat` call advances only that cheat's
cursor, so evaluation order (and short-circuiting) matters:

```
if ev.type == ev_keydown:
  if not netgame:
    if   check(god):        toggle CF_GODMODE; if now on: (if plyr.mo: plyr.mo.health := 100); plyr.health := 100; msg STSTR_DQDON
                            else msg STSTR_DQDOFF
    elif check(ammonokey):  armorpoints := 200; armortype := 2; weaponowned[0..8] := true;
                            ammo[i] := maxammo[i] (all 4); msg STSTR_FAADDED
    elif check(ammo):       same as idfa + cards[0..5] := true; msg STSTR_KFAADDED
    elif check(mus):        msg STSTR_MUS; get param a,b
                            commercial: n := (a-'0')*10 + (b-'0'); if n > 35: msg STSTR_NOMUS
                                        else S_ChangeMusic(mus_runnin + n - 1, looping)
                            else: n := (a-'1')*9 + (b-'1'); if n > 31: msg STSTR_NOMUS
                                        else S_ChangeMusic(mus_e1m1 + n, looping)
    elif check(noclip) or check(commercial_noclip):     // || short-circuits
                            toggle CF_NOCLIP; msg STSTR_NCON / STSTR_NCOFF
    for i in 0..5:          // every one checked, no else
      if check(powerup[i]):
          if plyr.powers[i] == 0: P_GivePower(plyr, i)          // ch. 07
          else if i != pw_strength: plyr.powers[i] := 1        // expires next tic
          else: plyr.powers[i] := 0
          msg STSTR_BEHOLDX
    if   check(powerup[6]): msg STSTR_BEHOLD
    elif check(choppers):   weaponowned[wp_chainsaw] := true; powers[pw_invulnerability] := 1; msg STSTR_CHOPPERS
    elif check(mypos):      msg "ang=0x%x;x,y=(0x%x,0x%x)" of the console player's mo
  if check(clev):                                     // NOT guarded by !netgame
      get param a,b
      commercial: epsd := 0; map := (a-'0')*10 + (b-'0')
      else:       epsd := a-'0'; map := b-'0'
      if epsd < 1 or map < 1: return false
      retail:     reject if epsd > 4 or map > 9
      registered: reject if epsd > 3 or map > 9
      shareware:  reject if epsd > 1 or map > 9
      commercial: reject if epsd > 1 or map > 34
      msg STSTR_CLEV; G_DeferedInitNew(gameskill, epsd, map)
return false                                          // key continues to G_Responder's key handling
```

Power indices: 0 invulnerability (v), 1 strength (s), 2 invisibility (i), 3 ironfeet/rad
suit (r), 4 allmap (a), 5 infrared/lite-amp (l).

### 12.3 Quirks to preserve (cheats)

- **`idclev` never works in DOOM II under linuxdoom-1.10**: `epsd = 0` fails the `epsd < 1`
  check. (Whether to fix is a chapter 13 decision; DOS v1.9 accepted it.)
- `idchoppers` invulnerability is the value 1 (one tic), not a full duration.
- `idfa`/`idkfa` give all nine weapons including the super shotgun in DOOM 1, and set ammo
  to `maxammo` (doubled if the backpack was taken).
- `idmus` with digits giving negative indices is not rejected (only the upper bound is
  checked).
- Cheats are not stored in ticcmds: using a cheat while recording desyncs the demo; in
  `-playdemo` (singledemo) keys reach `ST_Responder` and cheats can alter the playback.
- `idclev` works in netgames (only locally) and, via `G_DoNewGame`, ends the netgame state.
- Since `ST_Responder` returns false, cheat letters also set `gamekeydown[]` (harmless
  except for keys bound to actions, e.g. `'1'..'8'` typed as `idclev` parameters also
  request a weapon change on the same tic).

---

## 13. Quirks to preserve (chapter summary)

1. Game actions raised during a tic run at the start of the next `G_Ticker`; after a level
   load inside `G_Ticker` the same tic reads a ticcmd and runs `P_Ticker`.
2. Ticcmds (and demo bytes) are consumed in every gamestate, including intermission/finale.
3. `M_ClearRandom` only in `G_InitNew`; single-player death reload keeps the RNG running.
4. Cumulative fast-monster halving with `-fast` (§7.5).
5. Doom 2 secret exits from maps other than 15/31 reuse a stale `wminfo.next`.
6. Strafe-50 clamp; `-turbo` int8 wrap.
7. Ultimate DOOM sky forced to SKY1 by the enum mix-up in `G_DoLoadLevel` (visual).
8. `idclev` broken in DOOM II; `idchoppers` 1-tic invulnerability.
9. Consistency uses `rndindex` (menu RNG index) when a player has no `mo`.
10. `G_SecretExitLevel` in DOOM II without a `map31` lump becomes a normal exit.

---

## 14. Verification

- With no input, single player: `netcmds[0][t%12]` is all-zero except `consistancy`;
  the game advances exactly one `G_Ticker` per `I_GetTime` tic.
- Holding the right arrow produces `angleturn` = −320 on the first 5 tics (`turnheld`
  1..5 < 6), then −640 (or −1280 with run) from the 6th tic on (`ticdup` = 1).
- Run + forward produces `forwardmove = 50`; run + strafe key + strafe-modified turn key
  produces `sidemove = 50`; walk strafe produces 24.
- Pressing `'3'` produces `buttons = 0x04 | (2<<3) = 0x14`.
- Pause key produces exactly one ticcmd with `buttons = 0x81`; save in slot 3 produces
  `0x80 | 0x02 | (3<<2) = 0x8E`, and the file is written at the start of the following tic.
- Attract loop of a retail IWAD: TITLEPIC 171 tics → DEMO1 → CREDIT 201 tics → DEMO2 →
  CREDIT → DEMO3 → DEMO4 → TITLEPIC …; commercial: TITLEPIC 386 tics, … , TITLEPIC, DEMO3.
- `G_InitNew` resets `prndindex` to 0: the first `P_Random()` after a new game returns
  `rndtable[1]` = 8.
- Starting with `-fast -skill 4` (medium): `states[477].tics` is halved once; starting a
  second new game with `fastparm` still set halves it again.
- E1M9 normal exit → E1M4; E2M9 → E2M6; E3M9 → E3M7; E4M9 → E4M3; MAP15 secret → MAP31;
  MAP31 secret → MAP32; MAP32 → MAP16.
- Death in single player reloads the map with the RNG index continuing (not reset).
- `cht_CheckCheat`: typing `iiddqd` does **not** trigger god mode; `iddqd` does.
