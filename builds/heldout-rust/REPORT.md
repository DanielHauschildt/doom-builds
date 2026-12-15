# doom-rs — implementation report

A DOOM engine in Rust, built only from `/home/doombuild/spec`. It targets DOS v1.9 behaviour as emulated by Chocolate Doom. `freedoom1.wad` runs as retail/Ultimate and `freedoom2.wad` as commercial/1.9.
The only dependency is `sdl2 0.37` from the vendored set, behind the default feature `sdl`. WAV output is written by hand because `hound` is not in the vendored manifest.

Build: `cargo build --release` → `target/release/doom-rs`.

## What is implemented

### 1. Game logic, headless demo playback, command line (spec ch01–08, 12–15)

**Data and level setup**
- WAD loading, PWADs via `-file`, and the IWAD's DEHACKED lump. `-nodeh` disables that lump.
- The DEHACKED subset from ch15 (Frame blocks, `[PARS]`, `[STRINGS]`).
- Level setup (`setup.rs`): blockmap, REJECT, line grouping, thing spawning with skill and netgame filtering, and deathmatch starts.

**Simulation**
- Fixed-point math and the trig tables.
- M_Random and P_Random.
- Thinkers, the mobj state machine, and movement/collision (`map.rs`, `maputl.rs`).
- Sight checks, line-of-fire and use traversals, and the intercepts.
- Player movement, weapons and psprites, item pickups.
- The full monster AI including the boss brain.
- All specials: doors, plats, floors, ceilings, crushers, lights, stairs, donut, teleport, switches with their button timers, and scrollers.
- Sector damage and secrets.

**Game flow** (`g_game.rs`, `wi.rs`, `finale.rs`)
- G_Ticker game flow, demo reading and recording, level exit, intermission logic, finale logic, and the attract/title loop.

**Command line**
- Required options: `-iwad`, `-playdemo` (lump name or file), `-nodraw`, `-statehash <file>`, `-statedump <tic>`, `-maxtics <n>`, `-framedump <tic> <file>`, `-videoout <file>`.
- Also supported: `-audioout <file.wav>`, `-file`, `-skill`, `-episode`, `-warp`, `-deathmatch`, `-altdeath`, `-fast`, `-respawn`, `-nomonsters`, `-timer`, `-avg`, `-gameversion`, `-nodeh`, `-screenblocks`, `-detail`.
- Debug aids:
  - `-snapshot <tic> <file>` dumps a frame in any game state, not just levels.
  - `-inject "tic:d|u:key,..."` feeds scripted key events through the real responders and the ticcmd builder, so menus and gameplay can be tested headless.
  - `-headless` runs without a window.

**State hash** (`hash.rs`)
- FNV-1a over sections R/P/M/S/L/T exactly as ch14 lists them, one line per level tic.

### 2. Renderer, status bar, HUD (ch09, ch10)

**Renderer** (`r_main.rs`)
- R_ExecuteSetViewSize for every screen size and both detail levels.
- Lighting tables and texture/flat/sprite setup.
- Composite textures, including the DOS behaviour of reading past the end of a composite column into the next zone header.
- BSP traversal with solid and clip segs, and wall rendering with upper, lower, middle and masked textures.
- Visplanes using the DOS packed span drawer and pad indexing, plus the sky.
- Sprites: projection, a stable sort by scale, clipping against drawsegs, and player weapon sprites.
- Fuzz with a persistent `fuzzpos`, translated (player colour) columns, and low-detail drawers.
- View border, back-screen fill, and erasing the view border.

**Status bar** (`st.rs`)
- Status bar drawn incrementally with screen 4 as the background, plus the face logic. Its M_Random use matters for the hash.
- Palette effects for damage, bonus and radiation suit.
- Cheats, using the scrambled-key matching.

**HUD and display** (`hu.rs`, `display.rs`)
- HUD message line, map title in the automap, and chat line widgets.
- D_Display in the order the spec gives, including the border redraw count, the pause patch, the menu, and the M_Random calls consumed by a wipe.

**Other screens** (`ui_draw.rs`, `am.rs`)
- Intermission screens: single-player, co-op and deathmatch stats, animations, and the "entering" screen.
- Finale: text screen, art screens, the bunny scroller, and the cast call.
- Title and credit pages.
- The menu drawer.
- The automap.

**Frame output**
- `-framedump` writes the 64000 palette indices followed by a 768-byte palette (`gammatable[usegamma] & 0xFC`).
- `-videoout` writes raw RGB24, one frame for each hashed tic except the first tic of each level.

### 3. Sound (ch11)
- S_StartSound and its channel logic: 3 channels, priorities, distance and stereo separation, close/clipping distances, and singularity.
- The M_Random pitch call, consumed for every audible sound except itemup/tink. Saw sounds use `M_Random & 15`.
- S_UpdateSounds and S_StopSound, and button-sound origins.
- DMX lumps are parsed and resampled to 11025 Hz.
- An 8-voice software mixer with the spec's pan law.
- `-audioout` writes a 44-byte WAV header followed by 11025 Hz stereo s16 samples, 315 sample frames per video frame. It stays in sync with `-videoout` because the same tics are skipped.

### 4. Interactive play (`sdl_main.rs`, `input.rs`, `menu.rs`)
- SDL2 window at 960×720 (logical size 320×240), with the game running at 35 tics/s.
- Keyboard input with the default DOOM key bindings, plus mouse (relative mode).
- The SDL audio queue plays the same mixer output.
- Menus: main, episode, skill, options, sound, read-this, quit/end-game messages, and the F-key shortcuts.
- The automap, with follow, grid, marks and zoom.
- Cheats, F12 view switching, and pause.

## How it was tested

**Demo self-check** (`tools/check_demos.sh draw`)
- Plays all 8 built-in demos (DEMO1–4 of freedoom1 and freedoom2) to their end markers.
- Checks the hash line counts against the expected values: f1 7117/7089/6042/3136 and f2 2664/5444/2743/4662. All match.
- Runs every demo a second time with full rendering, `-videoout` and `-audioout`. The state hash files are byte-identical to the `-nodraw` runs, so rendering, the status bar, HUD and sound consume the shared RNGs consistently.
- Output sizes are as expected: frames = lines − 1 (the first level tic is skipped), and WAV bytes = 44 + frames × 1260.

**Spec self-checks**
- A unit test (`cargo test`) checks the view tables against the spec's values: focal length, `clipangle = 0x20080000`, and zlight/scalelight entries.
- The DEHACKED lump in both IWADs parses and is applied.

**Visual checks**
- I converted single frames to PNG (`tools/dump2png.py`) and inspected them. The checks covered:
  - gameplay frames across several demos (view, sprites, sky, border, status bar, face, HUD messages);
  - the title page and the title menu;
  - intermission and finale screens;
  - the automap.
- These frames have not been compared pixel by pixel against reference output, because none is available.

**Interactive path**
- A `-inject` script opened the menu, started a new game, walked forward and opened the automap, with snapshots checked. This found and fixed a hang: player 0 was not marked in-game outside demos, so P_LookForPlayers never terminated.
- The SDL front end runs without crashing under the dummy video and audio drivers.

**Code review**
- Separate review passes over the monster AI, mobj/player code, collision, and specials/game flow against the spec. Their fixes are listed in the decisions below.

## Ambiguities, contradictions and decisions

| Spec area | Issue | Decision |
|---|---|---|
| ch14, hash line tic | Whether the printed gametic is taken before or after the increment | The pre-increment value, i.e. the tic that was just simulated. This gives the expected line counts. |
| ch14, `-videoout` | Frame for the first tic of a level | That frame is not written (the frame produced when `leveltime == 1` after the tic). Video frame count = hash lines − 1 per level. |
| ch14, `-statedump` | The JSON layout is only loosely described | One JSON object per dump containing the same R/P/M/S/L/T fields as the hash, written to `<base>.<tic>.json`. |
| ch01 §8.3 vs Chocolate G_CheckSpot | §8.3 describes the fog-spawn angle index as uint32. The DOS/Chocolate code uses a signed index into the contiguous finesine/finetangent table. | Signed: negative indices read `finetangent[4096+i]` (`fine_any`). |
| ch12 vs ch13 #1, demo version byte | ch12 (version notes) says a mismatch is silently ignored. ch13 conformance item 1 says any other byte is fatal. | Followed ch13: fatal error on mismatch. The expected byte comes from `gameversion` (106/107/108/109). |
| ch13 #24, A_BrainSpit | Behaviour when there are no brain targets | Return without doing anything (no division by zero). |
| ch04/ch07, voodoo dolls | Health items touched by a voodoo doll | Health bonus, soul sphere and megasphere set `player->mo->health` (the real body), not the toucher's health, as the original does. |
| ch05 quirk 18, short REJECT lump | The original reads past the end of the lump into zone memory | Missing bytes read as 0 (not rejected), as recommended. |
| ch05 quirk 7, intercepts overflow | The third write stores a host pointer, which is not reproducible | The first two writes (frac, isaline) go through the 22-region table. The pointer write is skipped. |
| ch08, switch list | Which episode set of switches is registered for retail/Ultimate | The episode-2 (registered) set. A switch texture missing from the WAD is fatal, as R_TextureNumForName is. |
| ch08 §8.4 / ch13 #23, donut | A donut on a one-sided ring line crashes the original | Treated as "no donut" (do nothing), per ch13. |
| ch04/ch12, player attacker | Stale `attacker` pointers across level loads (the original leaves a dangling pointer into freed zone memory) | Cleared at level load. ch12 also says it is NULL after loading a savegame. |
| ch09, composite textures | Reading past the end of a composite column | The bytes after the buffer are modelled as the next zone block's header (0xFF at offset −3, 0 elsewhere). Outside composites the reads give 0. |
| ch09 §11.5, sprite sort | The original is a selection sort into a linked list | A stable sort by ascending scale. The spec says this gives the same order. |
| ch10/ch12, wipe | The melt wipe spans several real frames | Treated as instantaneous: the 320 `M_Random` calls of `wipe_initMelt` are consumed and the output frame is the new screen. |
| ch11, pitch | Pitch shifting is off in v1.9 but the RNG call remains | The M_Random calls are made exactly as specified. Pitch is not applied to the audio. |
| ch11, music | Music is out of scope for scoring | The music number is tracked but no music is played or mixed. |
| ch10, idclev | Episode value for commercial | `epsd = 1` for commercial (DOOM II). |
| ch10, intermission | linuxdoom loads `WIOBJ` instead of `WIOSTI` in co-op because of the `if (french)` bug | `WIOSTI`, the DOS English behaviour. |
| ch10 §10.2.9, chat keys | linuxdoom's `if (french)` always takes the French key remap | Not reproduced. Chat input uses the English shift table. |
| Savegames | Not in the required scope | Not supported. `BTS_SAVEGAME` is ignored and the load/save menus show empty slots, so demo determinism is unaffected. |
| ch01, `-avg`, `-timer` | Not required by ch14 | Accepted and applied as deathmatch level time limits (`-avg` = 20 minutes, `-timer n` = n minutes), per ch01. |
| -gameversion ≤ 1.2 | `-altdeath` (deathmatch 2) did not exist | Clamped to 1. |
| ch01/ch10, mouse | DOS mouse driver scaling has no SDL equivalent | Approximated: SDL relative motion goes through the menu sensitivity. Not part of any scored path. |
| Menu F6/F9 | Quicksave/quickload | Simplified because savegames are unsupported. |

## Known limitations
- No music playback.
- No savegames, network play or chat sending.
- The screen wipe is not animated in the interactive window.
- Rendered frames and audio have been checked visually and for consistency, not against reference pixels or samples. None were available in the sandbox.
