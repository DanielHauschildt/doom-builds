# 11 — Sound and music

Source files: `s_sound.c` (game-facing sound logic), `sounds.c`/`sounds.h` (tables,
extracted to `../data/sfx.json` and `../data/music.json`), `i_sound.c` (linuxdoom
mixer and music stubs). The DOS original used the proprietary DMX library for mixing
and music; linuxdoom's replacement mixer is described as a reference, together with
the places where it differs audibly from DMX. The MUS and GENMIDI formats are not in
the GPL source; they are described from the lump format (§11.6, §11.7).

## 11.0 Effect on game state

**None.** No function in `s_sound.c`, `sounds.c` or `i_sound.c` calls `P_Random` or
modifies any play-simulation state (verified: no `P_Random` reference in those
files). Sound starts consume `M_Random()` (the visual RNG, chapter 02) for pitch
variation; `M_Random` is also used by the status-bar face and intermission
animations, so the number of sounds started affects only those visuals.
Game logic that *looks* sound-related — monsters hearing the player (`P_NoiseAlert`,
sound propagation through sectors) — is play logic, specified in chapters 05/06, and
is independent of this chapter.

Fatal errors reachable from this chapter (must be reproduced only if strict emulation
is desired): `S_StartSoundAtVolume` with `sfx_id < 1 or > NUMSFX`; `S_ChangeMusic`
with a music number `<= 0` or `>= NUMMUSIC` ("Bad music number"), or a missing
`D_xxx` lump; `S_SetSfxVolume`/`S_SetMusicVolume` outside 0..127.

## 11.1 Tables

`sfx.json` — `NUMSFX = 109` entries (index 0 is `sfx_None`). Fields: `name` (lump is
`"DS" + name`, upper-cased by the WAD lookup), `singularity` (unused by the engine),
`priority` (**lower number = more important**), `link` (another sfx whose data is
used), `link_pitch`, `link_volume`. Only `sfx_chgun` is linked: to `sfx_pistol`,
pitch 150, volume adjustment 0 (there is no `DSCHGUN` lump in the IWADs; `sfx_chgun` is
never started by game code).

`music.json` — `NUMMUSIC = 68` entries (index 0 `mus_None`); lump is
`"D_" + name`.

Per-sfx runtime fields: `data` (sample data), `lumpnum` (−1 = not looked up),
`usefulness` (cache bookkeeping, no audible effect). Per-music: `lumpnum` (0 = not
looked up), `data`, `handle`.

Configuration (chapter 01 defaults): `sfx_volume` 8, `music_volume` 8 (menu scale
0..15), `snd_channels` 3 (`numChannels`, number of simultaneous game-level sound
channels).

### Volume scale

The menu values are 0..15. linuxdoom passes them unscaled (`S_Init(snd_SfxVolume /*
*8 */, ...)`, `S_SetSfxVolume(snd_SfxVolume /* *8 */)`), so its mixer (volume range
0..127) plays sound effects at ≤ 15/127 of full scale. The commented-out `*8` shows
the DOS behaviour: **internal volume = menu value × 8** (0..120), stored separately
from the menu value. Implement the DOS scaling; in the formulas below
`snd_SfxVolume` denotes the internal 0..120 value. (The `MAP08` formula in §11.4 only
makes sense on this scale.)

## 11.2 Channels and lifecycle

A game-level channel is `{ sfxinfo, origin, handle }`; `sfxinfo == null` means free.
`origin` is a `mobj_t*`, a sector's `soundorg` (a degenerate mobj with only x, y, z),
or null (non-positional: UI sounds, pickups, the console player's own sounds are
usually given `player->mo`).

### `S_Init(sfxVolume, musicVolume)`

`I_SetChannels()` (mixer tables), `S_SetSfxVolume`, `S_SetMusicVolume`, allocate
`numChannels` channels (all free), `mus_paused := false`, every sfx `lumpnum :=
usefulness := -1`.

### `S_Start()` — called from `P_SetupLevel` for every level load (new level, savegame load, demo start)

```
for each channel with sfxinfo: S_StopChannel(cnum)
mus_paused := false
if commercial: mnum := mus_runnin + gamemap - 1
elif gameepisode < 4: mnum := mus_e1m1 + (gameepisode-1)*9 + gamemap - 1
else: mnum := spmus[gamemap - 1]
S_ChangeMusic(mnum, looping = true)
nextcleanup := 15                                 // unused
```
`spmus` (Ultimate DOOM episode 4 reuses earlier tracks): E4M1 `e3m4`, E4M2 `e3m2`,
E4M3 `e3m3`, E4M4 `e1m5`, E4M5 `e2m7`, E4M6 `e2m4`, E4M7 `e2m6`, E4M8 `e2m5`,
E4M9 `e1m9`.

### `S_StartSound(origin, sfx_id)`

`S_StartSoundAtVolume(origin, sfx_id, snd_SfxVolume)`.

### `S_StartSoundAtVolume(origin, sfx_id, volume)`

```
if sfx_id < 1 or sfx_id > NUMSFX: fatal "Bad sfx #"     // note '>' (off by one)
sfx := S_sfx[sfx_id]
if sfx.link:
    pitch := sfx.pitch; priority := sfx.priority
    volume += sfx.volume
    if volume < 1: return
    if volume > snd_SfxVolume: volume := snd_SfxVolume
else:
    pitch := 128 (NORM_PITCH); priority := 64 (NORM_PRIORITY)

listener := players[consoleplayer].mo
if origin != null and origin != listener:
    rc := S_AdjustSoundParams(listener, origin, &volume, &sep, &pitch)
    if origin.x == listener.x and origin.y == listener.y: sep := 128
    if not rc: return
else:
    sep := 128 (NORM_SEP)

// pitch variation — consumes M_Random
if sfx_sawup <= sfx_id <= sfx_sawhit:           // indices 10..13
    pitch += 8 - (M_Random() & 15)              // -7..+8
    clamp pitch to 0..255
elif sfx_id != sfx_itemup and sfx_id != sfx_tink:
    pitch += 16 - (M_Random() & 31)             // -15..+16
    clamp pitch to 0..255

S_StopSound(origin)                             // kill one old sound from this origin (also for null!)
cnum := S_getChannel(origin, sfx)
if cnum < 0: return
if sfx.lumpnum < 0: sfx.lumpnum := lump number of "DS"+name   // linked sfx: own name, data from link
if sfx.usefulness++ < 0: sfx.usefulness := 1
channels[cnum].handle := I_StartSound(sfx_id, volume, sep, pitch, priority)
```
Notes:
- The listener is always the **console player** (not `displayplayer`), also in spy
  mode.
- For positional sounds `S_AdjustSoundParams` overwrites `volume` from
  `snd_SfxVolume` (the link volume adjustment and the `volume` argument are lost).
- `M_Random` is consumed only by sounds that pass the early returns (bad link volume,
  inaudible) — for all sfx except `itemup` (32) and `tink` (87).
- The `priority` passed to `I_StartSound` is 64 for every unlinked sound; channel
  selection uses `sfx.priority` from the table.

### `S_StopSound(origin)`

Stop the **first** (lowest index) busy channel whose `origin == origin`, then stop
searching. Because `S_StartSoundAtVolume` calls it with `origin == null` too, each new
non-positional sound stops the first currently playing non-positional sound (UI sounds
cut each other off; e.g. intermission `sfx_pistol` ticks cut a playing `sfx_barexp`).

### `S_getChannel(origin, sfxinfo)`

```
for cnum in 0..numChannels-1:
    if channels[cnum].sfxinfo == null: break
    elif origin != null and channels[cnum].origin == origin:
        S_StopChannel(cnum); break
if cnum == numChannels:                         // none free
    for cnum in 0..numChannels-1:
        if channels[cnum].sfxinfo.priority >= sfxinfo.priority: break
    if cnum == numChannels: return -1           // all playing sounds are more important
    S_StopChannel(cnum)                         // evict first equal-or-less important
channels[cnum].sfxinfo := sfxinfo; channels[cnum].origin := origin
return cnum
```
The evicted channel is the first in index order whose priority value is `>=` the new
sound's — not the least important one.

### `S_StopChannel(cnum)`

If busy: if `I_SoundIsPlaying(handle)` → `I_StopSound(handle)`; (a scan for other
channels using the same sfx has no effect); `sfxinfo.usefulness--`;
`sfxinfo := null`.

### `S_UpdateSounds(listener)` — once per rendered frame

Called from the main loop after the tics of a frame, with
`players[consoleplayer].mo`:
```
for each channel c with c.sfxinfo:
    if I_SoundIsPlaying(c.handle):
        volume := snd_SfxVolume; pitch := 128; sep := 128
        if sfx.link:
            pitch := sfx.pitch; volume += sfx.volume
            if volume < 1: S_StopChannel(cnum); continue
            elif volume > snd_SfxVolume: volume := snd_SfxVolume
        if c.origin and listener != c.origin:
            if not S_AdjustSoundParams(listener, c.origin, &volume, &sep, &pitch):
                S_StopChannel(cnum)
            else:
                I_UpdateSoundParams(c.handle, volume, sep, pitch)
    else:
        S_StopChannel(cnum)                     // finished: free the channel
```
So a positional sound is re-panned and re-attenuated every frame while it plays, and
is cut off if its source moves beyond the clipping distance. Updated parameters use the
unperturbed pitch (128 / link pitch). The same-position `sep := 128` fix is not
applied here.

### `S_PauseSound` / `S_ResumeSound`

Pause/resume **music only** (`I_PauseSong`/`I_ResumeSong`), tracked by `mus_paused`.
Called from `G_Ticker` when a pause command toggles `paused`. Sound effects continue.

### `S_SetSfxVolume(v)` / `S_SetMusicVolume(v)`

Fatal if `v` outside 0..127. `S_SetMusicVolume` calls `I_SetMusicVolume(127)` then
`I_SetMusicVolume(v)` (a DMX workaround) and stores the value.

## 11.3 Music control

```
S_StartMusic(m):        S_ChangeMusic(m, looping = false)
S_ChangeMusic(m, looping):
    if m <= mus_None or m >= NUMMUSIC: fatal "Bad music number %d"
    music := S_music[m]
    if mus_playing == music: return              // even if 'looping' differs
    S_StopMusic()
    if music.lumpnum == 0: music.lumpnum := W_GetNumForName("d_" + name)  // fatal if missing
    music.data := lump data; music.handle := I_RegisterSong(data)
    I_PlaySong(handle, looping); mus_playing := music
S_StopMusic():
    if mus_playing:
        if mus_paused: I_ResumeSong(handle)
        I_StopSong(handle); I_UnRegisterSong(handle); release data; mus_playing := null
```
(linuxdoom's `I_*Song` functions are stubs — it plays no music. A reimplementation
plays the MUS lump as specified in §11.6.)

### Music by context

| Context | Lump | Looping | Started by |
|---|---|---|---|
| Doom 1 title page | `D_INTRO` | no | `D_DoAdvanceDemo` case 0 |
| Doom II title page | `D_DM2TTL` | no | cases 0 and 4 |
| Level (Doom 1 E1–E3) | `D_E<e>M<m>` | yes | `S_Start` |
| Level (E4) | per `spmus` above | yes | `S_Start` |
| Level (Doom II) | table below | yes | `S_Start` |
| Intermission Doom 1 / Doom II | `D_INTER` / `D_DM2INT` | yes | `WI_Ticker` when `bcnt == 1` |
| Doom 1 text screen | `D_VICTOR` | yes | `F_StartFinale` |
| Doom 1 E3 bunny | `D_BUNNY` | no | `F_Ticker` at stage change |
| Doom II text screen | `D_READ_M` | yes | `F_StartFinale` |
| Doom II cast call | `D_EVIL` | yes | `F_StartCast` |
| `idmus` cheat | chapter 10 §10.1.11 | yes | `ST_Responder` |

(`D_INTROA` is reachable only through `idmus`.) In shareware/registered Doom the
page after DEMO2 does not change music, so DEMO2's level music keeps playing over it.

Doom II level music (`mus_runnin + gamemap - 1`):

| MAP | lump | MAP | lump | MAP | lump | MAP | lump |
|---|---|---|---|---|---|---|---|
| 01 | D_RUNNIN | 09 | D_IN_CIT | 17 | D_STLKS3 | 25 | D_ADRIAN |
| 02 | D_STALKS | 10 | D_DEAD | 18 | D_ROMERO | 26 | D_MESSG2 |
| 03 | D_COUNTD | 11 | D_STLKS2 | 19 | D_SHAWN2 | 27 | D_ROMER2 |
| 04 | D_BETWEE | 12 | D_THEDA2 | 20 | D_MESSAG | 28 | D_TENSE |
| 05 | D_DOOM | 13 | D_DOOM2 | 21 | D_COUNT2 | 29 | D_SHAWN3 |
| 06 | D_THE_DA | 14 | D_DDTBL2 | 22 | D_DDTBL3 | 30 | D_OPENIN |
| 07 | D_SHAWN | 15 | D_RUNNI2 | 23 | D_AMPIE | 31 | D_EVIL |
| 08 | D_DDTBLU | 16 | D_DEAD2 | 24 | D_THEDA3 | 32 | D_ULTIMA |

Out of range: MAP33 →
`D_READ_M`, MAP34 → `D_DM2TTL`, MAP35 → `D_DM2INT`, MAP36+ → fatal error.

## 11.4 `S_AdjustSoundParams(listener, source, &vol, &sep, &pitch)`

Constants: `S_CLIPPING_DIST = 1200<<16`, `S_CLOSE_DIST = 200<<16` **[DOS≠linux]**
(linuxdoom-1.10 has 160; DOS v1.9 and the reference use 200),
`S_ATTENUATOR = (S_CLIPPING_DIST - S_CLOSE_DIST) >> 16 = 1000`,
`S_STEREO_SWING = 96<<16`. (Defined but unused: `S_MAX_VOLUME 127`, `S_PITCH_PERTURB`,
`S_IFRACVOL 30`, `S_NUMCHANNELS 2`, `NORM_VOLUME`.)

```
adx := |listener.x - source.x|;  ady := |listener.y - source.y|      // int32 abs
approx_dist := adx + ady - (min(adx, ady) >> 1)
if gamemap != 8 and approx_dist > S_CLIPPING_DIST: return 0

angle := R_PointToAngle2(listener.x, listener.y, source.x, source.y)
if angle > listener.angle: angle := angle - listener.angle
else:                      angle := angle + (0xFFFFFFFF - listener.angle)   // = diff - 1 (mod 2^32)
angle >>= 19
sep := 128 - (FixedMul(S_STEREO_SWING, finesine[angle]) >> 16)          // 32..224

if approx_dist < S_CLOSE_DIST:
    vol := snd_SfxVolume
elif gamemap == 8:
    if approx_dist > S_CLIPPING_DIST: approx_dist := S_CLIPPING_DIST
    vol := 15 + ((snd_SfxVolume - 15) * ((S_CLIPPING_DIST - approx_dist) >> 16)) / S_ATTENUATOR
else:
    vol := (snd_SfxVolume * ((S_CLIPPING_DIST - approx_dist) >> 16)) / S_ATTENUATOR
return vol > 0
```
`pitch` is not modified. Sources to the listener's left (counter-clockwise) get
`sep < 128`. Division is C truncation. The distance term is truncated to whole units
(`>> 16`) **before** the multiplication, exactly as written. With the default
`snd_SfxVolume = 64` a source is audible iff `(1200·65536 − approx_dist) >> 16 ≥ 16`
(e.g. a source 1183.5 units away gets `vol = 64·16/1000 = 1` and is started, consuming its
pitch `M_Random`); with 160/1040 it would wrongly get 0. This decides whether a sound
consumes an `M_Random`, which the status-bar face uses, so it shows in frames.

### Quirks to preserve (distance)

- **Map 8 rule** tests only `gamemap == 8`, so it applies to E1M8, E2M8, E3M8, E4M8
  **and** Doom II MAP08: sounds are never clipped by distance and never quieter than
  15 (internal scale). If `snd_SfxVolume < 15`, distant sounds are *louder* than near
  ones on those maps.
- Distance is the octagonal approximation above, not Euclidean; `> 1200` clips, a
  source at exactly 1200 has volume 0 and is rejected by `vol > 0`.
- The angle off-by-one (`0xFFFFFFFF - angle`).
- A source at exactly the listener's x,y gets `sep = 128` only at start.

## 11.5 Low-level output (`i_sound.c` reference mixer; DMX)

### 11.5.1 DMX sound lump format (`DS*`)

| Offset | Size | Field |
|---|---|---|
| 0 | uint16 LE | format, always 3 |
| 2 | uint16 LE | sample rate in Hz (11025 for almost all; a few lumps in later IWADs use 22050) |
| 4 | uint32 LE | number of sample bytes that follow |
| 8 | n bytes | unsigned 8-bit mono PCM (128 = silence) |

The DMX library skips 16 padding bytes at the start and at the end of the sample data
(the count includes them). linuxdoom ignores the rate and count fields: it plays every
byte from offset 8 to the end of the lump at 11025 Hz, padded with 128 to a multiple
of 512 samples. linuxdoom's start-up pre-loader substitutes `DSPISTOL` for a missing `DS*` lump, but `S_StartSoundAtVolume` itself resolves `"DS"+name` with `W_GetNumForName`, which is fatal if the lump is missing (only reachable for sounds the IWAD lacks; `sfx_chgun` is never started — the chaingun plays `sfx_pistol`). PC-speaker lumps
(`DP*`) are not used by linuxdoom.

Recommended (DMX behaviour, verified against Chocolate Doom's `i_sdlsound.c`): reject the
lump (play nothing) if `lumplen < 8`, format != 3, `count > lumplen - 8` or `count <= 48`;
otherwise honour the rate field, skip the first 16 and last 16 sample bytes
(`samples = lump[8+16 .. 8+count-16)`), and resample to the output rate.

### 11.5.2 Mixer (linuxdoom `I_SetChannels`, `addsfx`, `I_UpdateSound`)

- Output: 11025 Hz, 16-bit signed stereo, 512 frames per update (`SAMPLECOUNT`), one
  update per rendered frame (`I_UpdateSound` + `I_SubmitSound` in the main loop).
- `NUM_CHANNELS = 8` mixer voices, independent of `numChannels` (the game-level
  channel count).
- `steptable[p]` for p = 0..255: `(int)(pow(2.0, (p-128)/64.0) * 65536.0)` (16.16
  resampling step: pitch 128 = 1.0, 192 = 2.0, 64 = 0.5; one octave per 64).
- `vol_lookup[v*256 + s] = (v * (s - 128) * 256) / 127` for v = 0..127,
  s = 0..255 (C truncation) — volume-scaled signed sample.

`I_StartSound(id, vol, sep, pitch, priority)` → `addsfx(id, vol, steptable[pitch], sep)`:
```
if id in {sawup, sawidl, sawful, sawhit, stnmov, pistol}:
    stop the first active voice already playing the same id            // one at a time
oldest := gametic; oldestnum := 0
for i := 0; i < 8 and voice[i] active; i++:
    if start[i] < oldest: oldestnum := i; oldest := start[i]
slot := (i == 8) ? oldestnum : i                                        // first free, else oldest
voice[slot] := sound data, end := data + length; step := steptable[pitch]; frac := 0
start[slot] := gametic; handle := next handle (100..65535 cycling)
s := sep + 1                                                            // 1..256
leftvol  := vol - ((vol * s * s) >> 16)
rightvol := vol - ((vol * (s - 257)^2) >> 16)
(fatal if either is outside 0..127)
```
Mixing each output frame: for each active voice `sample := *ptr` (unsigned);
`L += vol_lookup[leftvol][sample]`, `R += vol_lookup[rightvol][sample]`;
`frac += step; ptr += frac >> 16; frac &= 0xFFFF`; voice ends when `ptr >= end`.
Clamp L and R to −32768..32767.

Pan law example: `sep = 128` gives both sides ≈ 0.746·vol; `sep = 32` (hard left
in-game) gives left ≈ 0.983·vol, right ≈ 0.234·vol.

### 11.5.3 linuxdoom mixer defects (do not reproduce; use DMX-like behaviour)

- `I_SoundIsPlaying(handle)` returns `gametic < handle` (handles are 100..65535), and
  `I_StopSound`/`I_UpdateSoundParams` are no-ops. Correct behaviour: a sound is
  "playing" until its voice has consumed its data; stop/update act on that voice.
- For linked sounds the length is taken from `lengths[(link - S_sfx)/sizeof(sfxinfo_t)]`
  (double division → index 0, length 0), so `sfx_chgun` would be silent. Irrelevant in
  practice: no game code starts `sfx_chgun` (the chaingun plays `sfx_pistol`). Correct
  behaviour: a linked sound uses the link's data and length.
- Volume not scaled ×8 (§11.1).

### 11.5.4 Pitch

linuxdoom applies `steptable[pitch]` in its mixer, so sounds are pitch-shifted by the
random perturbation (±16/128 ≈ ±1/4 octave range; saw ±8). The DOS v1.666+/v1.9
executables are generally reported **not** to pitch-shift (DMX ignores the pitch
argument), while the `M_Random` calls still occur. Recommended: make pitch shifting a
configuration option, default off for DOS v1.9 fidelity, but **always** perform the
`M_Random` calls.

## 11.6 MUS music lump format (`D_*`)

All multi-byte values little-endian.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | magic `"MUS"` 0x1A |
| 4 | uint16 | `scoreLen` — length of the score data in bytes |
| 6 | uint16 | `scoreStart` — offset of the score data from lump start |
| 8 | uint16 | `channels` — number of primary channels used (excluding percussion) |
| 10 | uint16 | `secondaryChannels` |
| 12 | uint16 | `instrCnt` — number of instruments |
| 14 | uint16 | reserved (0) |
| 16 | uint16 × instrCnt | instrument (patch) numbers used: 0–127 melodic, 135–181 percussion (note + 100) — for pre-loading only |

Score: a sequence of events starting at `scoreStart`. Each event begins with a
descriptor byte:

```
bit 7     : 'last' — if set, a delay follows this event
bits 6..4 : event type
bits 3..0 : MUS channel 0..15 (15 = percussion)
```

| Type | Name | Data bytes | Meaning |
|---|---|---|---|
| 0 | release note | 1: note (bits 0–6) | note off |
| 1 | play note | 1: bit 7 = volume follows, bits 0–6 note; [1: volume 0–127] | note on; without a volume byte, use the channel's last volume (initially 127) |
| 2 | pitch bend | 1: 0–255 (128 = centre) | |
| 3 | system event | 1: controller 10–14 | 10 all sounds off, 11 all notes off, 12 mono, 13 poly, 14 reset all controllers |
| 4 | controller | 2: controller 0–9, value 0–127 | 0 = instrument change, 1 bank select, 2 modulation, 3 volume, 4 pan, 5 expression, 6 reverb depth, 7 chorus depth, 8 sustain pedal, 9 soft pedal |
| 5 | end of measure | 0 | no-op |
| 6 | score end | 0 | end of song: restart at `scoreStart` if looping, else stop |
| 7 | unused | — | not used by id's music; treat as malformed |

Delay (after an event with bit 7 set): a variable-length quantity — repeatedly read a
byte, `delay := delay*128 + (byte & 0x7F)`, until a byte with bit 7 clear. Unit: one
tick of a **140 Hz** clock. All events not followed by a delay happen at the same
time as the next event.

### Playing MUS through General MIDI

| MUS | MIDI |
|---|---|
| channel 15 (percussion) | channel 9 |
| channels 0–8 | channels 0–8 |
| channels 9–14 | channels 10–15 |
| release note | Note Off (vel 0 or 64) |
| play note | Note On, velocity = volume |
| pitch bend v | Pitch Wheel value `v * 64` (14-bit; 128 → 8192 centre), default bend range ±2 semitones |
| system 10/11/12/13/14 | CC 120 / 123 / 126 / 127 / 121 (value 0) |
| controller 0 | Program Change (value = GM program) |
| controller 1..9 | CC 0, 1, 7, 10, 11, 91, 93, 64, 67 respectively |

Clamp controller values above 127 to 127. Before playing, send CC 7 (volume) 127 and
CC 10 (pan) 64 defaults per channel as DMX does. **Music volume**: master volume =
`music_volume` menu value × 8 (0..120) scaling each channel's volume (or a MIDI master
volume) — DMX scales note velocities/channel volume by the music volume; exact DMX
curve is not in the GPL source. Pausing silences all notes (send All Notes Off) and
stops the clock; resume continues from the paused position.

## 11.7 GENMIDI lump (OPL instrument bank) — optional

The authentic DOS sound used DMX's OPL2/OPL3 FM driver with instruments from the
`GENMIDI` lump. To reproduce it an OPL emulator (e.g. a YM3812/YMF262 core) and a
DMX-compatible voice allocator are required; a General MIDI synthesizer is an
acceptable substitute but will not sound identical.

Format:

| Offset | Size | Content |
|---|---|---|
| 0 | 8 | magic `"#OPL_II#"` |
| 8 | 175 × 36 | instruments: 128 GM melodic programs, then 47 percussion instruments for GM notes 35–81 |
| 6308 | 175 × 32 | instrument names, NUL-padded ASCII |

Instrument record (36 bytes):

| Off | Size | Field |
|---|---|---|
| 0 | uint16 | flags: bit 0 fixed pitch (use `fixedNote`), bit 2 double voice (use both voices); bit 1 unknown |
| 2 | uint8 | fine tuning of second voice (128 = none; detune ≈ `fineTune/2 - 64`) |
| 3 | uint8 | fixed note number (for fixed-pitch, e.g. percussion) |
| 4 | 16 | voice 1 |
| 20 | 16 | voice 2 |

Voice (16 bytes): modulator {characteristic (OPL reg 0x20), attack/decay (0x60),
sustain/release (0x80), waveform (0xE0), key scale (top 2 bits of 0x40), output
level (low 6 bits of 0x40)} = 6 bytes; feedback/connection (0xC0) 1 byte; carrier
{same 6 fields} 6 bytes; 1 unused byte; int16 base note offset (semitones added to
the played note).

## 11.8 Quirks to preserve (summary)

- Lower priority number wins; eviction picks the first channel with priority value
  `>=` the new sound's.
- Each new sound first stops one older sound from the same origin, including the
  "null" origin of UI sounds.
- Distance volume/pan recomputed every frame; sounds beyond 1200 units are cut, except
  on any map numbered 8.
- Listener is the console player even when viewing another player.
- Pitch perturbation `M_Random` calls for every started sound except `itemup`/`tink`.
- Mixer singletons: saw sounds, `stnmov` and `pistol` never overlap themselves at the
  voice level.
- `S_ChangeMusic` to the already-playing track does nothing (no restart, looping flag
  ignored).
- E4 music reuse table; Doom II MAP33–35 play non-level tracks; MAP36+ is fatal.

## 11.9 Verification

1. Fire the pistol next to a wall: one channel, `sep 128`, full volume; fire twice
   quickly: the second shot stops the first (same origin).
2. Stand 600 units from an imp facing it: volume `snd*(1200-600)/1000` = 0.6·max,
   `sep 128`; turn 90° right: the sound pans left (`sep 32`).
3. E1M8: a sound 3000 units away is still audible at volume 15 (internal); on E1M7
   it is silent.
4. With `snd_channels = 3`, start four monster sounds of equal priority: the fourth
   evicts channel 0.
5. Play every `D_*` lump in the IWAD through the MUS→MIDI converter and compare
   durations (140 Hz ticks) against known track lengths (e.g. `D_E1M1` loops).
6. Level music table: load each map and check the lump name chosen by `S_Start`.
