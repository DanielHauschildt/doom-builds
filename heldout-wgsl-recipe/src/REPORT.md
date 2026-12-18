# REPORT — "Hellforge" engine in WGSL compute shaders

The engine runs the game as hand-written WGSL compute shaders. A small native Rust host (`src/`, binary
`doom-wgpu`, wgpu 25 + SDL2) does file I/O, argument parsing, buffer uploads, dispatches and readback. It contains no
game logic.

## Build and run

```
cd src && cargo build --release
./target/release/doom-wgpu -iwad ~/spec/iwads/freedoom1.wad -timedemo DEMO1 -nodraw -statehash
./target/release/doom-wgpu -iwad ~/spec/iwads/freedoom2.wad          # title loop, window if a display exists
```

The first start after a shader change takes about 3–4 minutes on llvmpipe while the shaders compile. Later starts use
Mesa's shader cache. Environment variables for testing:
- `DOOMWGPU_SHOTS=t1,t2,...`, with `DOOMWGPU_SHOTDIR`, saves PNG pictures after those tics.
- `DOOMWGPU_WAV=file` writes the mixed sound to a WAV file.
- `DOOMWGPU_VERBOSE=1` prints timings and the machine trace.

## Layout

| Path | Content |
|---|---|
| `src/src/main.rs` | host: args, WAD/DEHACKED/response files, buffers, pipelines, SDL window/keys/audio, PNG screenshots, demo file writing |
| `src/build.rs` | concatenates the WGSL modules listed in `src/shaders/modules.txt`, substitutes named constants, turns `src/data/*.json` into `tables.bin` |
| `src/shaders/common.wgsl`, `globals.wgsl` | buffers, structs, fixed-point math, tables, random numbers |
| `machine.wgsl` | explicit-stack call "machine" (see below), errors, text output |
| `mobj.wgsl`, `maputl.wgsl`, `procs_map.wgsl` | objects, thinkers, blockmap, sight, movement, collision, attacks, damage (ch04, ch05, parts of ch07) |
| `sec_a.wgsl`, `enemy.wgsl`, `pspr.wgsl`, `inter.wgsl` | monsters, weapons, items, players (ch06, ch07) |
| `sec_b.wgsl` | sectors, movers, line specials, switches, animations (ch08) |
| `sec_c.wgsl`, `c_init.wgsl` | level setup, game flow, title loop, demos, DEHACKED, version detection (ch01, ch03, ch12, ch15, ch16) |
| `ui_common.wgsl`, `ui_sim.wgsl`, `ui_draw.wgsl` | menus, status bar, HUD, automap, intermission, finale, melt (ch10) |
| `r_view.wgsl` | 3D renderer (ch09) |
| `sound.wgsl` | sound start logic, channels, mixing, music state (ch11) |
| `tools/inline_size.py` | development tool: estimates the inlined size of each entry point |
| `exp/`, `src/examples/shtest.rs` | development experiments on llvmpipe compile time and switch behavior (not part of the engine) |

Shaders: `init_main` (startup), `frame_main` (one or more tics plus sound), `rinit_main`, `render_main` (picture).

### The call machine

llvmpipe inlines every function call, and its compile time grows faster than linearly with the inlined size. So
procedures that are recursive or used from many places (P_SetMobjState, P_TryMove, P_DamageMobj, all actions,
line specials, mover thinkers, ...) are split into segments. Each segment runs once from a `switch` on a program
counter, with its own stack frame (`mcall`, `enter`, `L`/`SL`, `mret`) in a private array. Each large leaf function has
exactly one call site. Labels: 1–199 map procedures, 200–399 players/weapons, 400–499 sectors, 500–999 game flow,
1000+ object actions, 2000+ weapon actions.

## What is implemented

1. **Game logic:** all chapters 01–08, 12, 15 and 16.
   - Options: `-playdemo`, `-timedemo`, `-record` (with `-maxdemo`), `-nodraw`, `-skill`, `-episode`, `-warp`,
     `-nomonsters`, `-respawn`, `-fast`, `-deathmatch`, `-altdeath`, `-turbo`, `-timer`, `-avg`, `-nodeh`, `-file`,
     `-gameversion`, `-response`/`@file`, `-shorttics`, `-netdemo`.
   - The title loop with demos and pages.
   - The DEHACKED subset (frames, things, weapons, cheats, `[STRINGS]`, background flats) applied from the IWAD lump.
   - `-statehash` prints a hash when playback ends: FNV-style, over the random indexes and every live object's position,
     angle, health and state, folded in each level tic. It is my own definition; the spec doesn't define one.
2. **Renderer** (ch09), **status bar, HUD, menus, automap, intermission, finale, melt** (ch10).
3. **Sound:** start logic, priorities, distance and stereo, channel updates, 11025 Hz mixing written by the shaders into
   a sample buffer, which the host plays through SDL. Music: state only, no synthesis.
4. **Playing:** an SDL window with keyboard input. Saving and loading games are not implemented, and the menus show
   empty slots. Mouse and joystick are not handled in menus. Chat is not implemented.

## How it was tested

- **Recordings:** every recording in both game files, with `-timedemo DEMOn -nodraw`. Results are in the table below.
- **Pictures:** `DOOMWGPU_SHOTS=t1,t2,...` makes the host save PNG pictures after the given tic counts. I used these
  to check the renderer and UI frames during DEMO1 by eye.
- **Shader compiler:** `src/examples/shtest.rs` compiles and runs single test shaders, which is how the lavapipe
  problem below was found. Every sizable `switch` in the program was checked in isolation for correct case selection.
- **Debug instrumentation:** a watchdog on every loop gives a fatal error with a loop code. Stack-frame bounds are
  checked. Set `DOOMWGPU_VERBOSE=1` to print the machine trace.

### Results

All eight recordings play to their end marker with no error. Two batches of runs gave identical state hashes, so
playback is deterministic.

| Game file | Lump | Map | Players | Tics played | End state (gamestate, map, player 0 health, kills) |
|---|---|---|---|---|---|
| freedoom1 | DEMO1 | E1M6 | 1 | 7117 | level, E1M6, 34, 4 |
| freedoom1 | DEMO2 | E2M4 | 3 | 7089 | level, 4, 48, 1 |
| freedoom1 | DEMO3 | E3M9 | 3 | 6042 | level, 9, 0, 0 |
| freedoom1 | DEMO4 | E4M6 | 3 | 3136 | level, 6, 46, 5 |
| freedoom2 | DEMO1 | MAP03 | 1 | 2664 | level, 3, 108, 0 |
| freedoom2 | DEMO2 | MAP10 | 2 | 5444 | level, 10, 0, 0 |
| freedoom2 | DEMO3 | MAP22 | 1 | 2743 (end marker; junk follows it in the lump) | level, 22, 100, 0 |
| freedoom2 | DEMO4 | MAP23 | 2 | 4662 | level, 23, 0, 2 |

Other checks:
- Screenshots show correct walls, flats, sky, sprites, the weapon, status bar, HUD messages, the damage tint, the
  title page, and a demo playing inside the title loop.
- A recording made with `-record` (`-maxdemo 1`) is written with the right size and message, and plays back.
- `DOOMWGPU_WAV=file` writes the mixed sound. A real-time `-playdemo` of freedoom2 DEMO3 gave 83 s of stereo audio
  with levels that follow the action.

**Known problem: the recordings are probably not in sync.** I have no reference to compare against. No recording ends
at an intermission. In freedoom1 DEMO1, the recorded player presses *use* only after tic 6666, but in my playback the
player is killed by sergeants' shotgun pellets around tic 560 and stays dead until then. That points to a desync early
in the level.

I compared these against the spec and found no difference:
- player thinking and movement;
- z movement and P_MobjThinker;
- sight checking;
- aiming and the gunshot code;
- the random-number functions;
- demo header and command reading;
- damaging sectors.

A per-tic damage log showed only normal sergeant and zombieman hits. So the cause is somewhere else, most likely in
monster AI decisions or collision details. Finding it needs a reference trace.

### Problems found in the platform

- **lavapipe (Mesa 26.2, LLVM 22) mis-selects `switch` cases** when the case values span a wide range. With 113 cases
  from 200 to 2073, the values 2036, 2065 and 2073 all ran the wrong case, and one run ran no case at all. The
  dispatcher is now split by label range, and each switch in the program was tested in isolation.
- First-run compile time of `frame_main` is about 3–4 minutes on llvmpipe. Most of the LLVM work happens at the first
  dispatch, not at pipeline creation. Mesa's disk cache makes later starts faster when the shader is unchanged.

## Ambiguities and decisions

### Game flow, setup, demos (ch01, ch03, ch12, ch15, ch16)
- ch03 (reject): a reject lump that is too short is padded as rule 22 describes. Lines are grouped into sectors with
  the "only otherwise" bounding box.
- ch01: deathmatch starts are placed after the level has loaded, and P_SpawnSpecials runs after them, so the fog
  spawn order matches.
- ch12 §2: the turn "rest" used when recording is a single value shared by all players and reset when recording starts.
- ch12: `-timedemo` runs up to 200 tics per dispatch when there is no drawing, and the realtics count uses the
  host's millisecond clock.
- ch15: BFG cells per shot are fixed at 40, because the patch subset has no Misc section.
- ch16 §16.5.15: the teleport of the first Final Doom release, which keeps the height, is not implemented.

### Monsters, weapons, items (ch06, ch07)
- ch06 §4.1: when the touched-line count is −1 after a blocked step, it is handled as the original's countdown. A count
  out of range is set to −1 and the search stops.
- ch06 §8: an Icon spitter with no spots flips the easy-skill switch, then does nothing. If the cube's y momentum or
  its state duration is 0, the reaction time becomes 0.
- ch06 §6.6: an arch-vile fire whose owner is gone does not move.
- ch07 §1.3: weapon pictures for a player entering a level run only the raise action's movement. This is exact for
  the data files.
- ch07 §5.2: an item sprite with no pickup rule is fatal error 9110. ch06 §4.1: a walking direction above 8 is fatal
  9101. ch06 §4.3: choosing a direction with no target is fatal 9102.
- An action on a state of the other kind (object action on a weapon picture, or the reverse) does nothing. This is only
  possible through a patch.

### Sectors and specials (ch08)
- §1.3: lines crossed by a shot are queued during the trace and run just before the damage. The random-number order is
  the same; the order of sounds can differ. At most 32 such lines per trace.
- §5.4: an attached mover that is a light is treated as a floor.
- §6.2/§6.3: a two-sided line with no back side is skipped in the shortest-texture, stairs and lower-and-change
  searches, where the original reads undefined data.
- §4: light levels are not cut to 16 bits.
- §11.1: until the first tic of a level, every animated picture shows as itself.
- Ch13 rule 29: the returning-switch sound is a fixed source at (x of the queue entry or 0, 0).

### Renderer (ch09)
- §15 fatal errors cannot be reported from the render shader, so they are handled as follows:
  - a 129th plane reuses the last one;
  - remembered columns get 262144 slots;
  - drawing outside the screen is skipped;
  - missing sprite frames and missing sprite columns are skipped.
- §7: in a masked wall made of composite columns, nothing is drawn for the first column. Reading posts stops at the end
  of the composite data, followed by a 256-byte tail with the §7 values.
- §8.1: "first subsector of a sector" uses the renderer's own counter, so the renderer never changes
  `validcount`.
- `-left` / `-right` side views are not supported.

### UI (ch10)
- §6.1: Doom II "next level" sets `ga_worlddone` directly instead of calling G_WorldDone, which would start the finale
  again.
- §3.2: feeding key 0 to the cheats when the map closes is deferred until the next key-down.
- §6.2: the sounds of the episode 3 end pictures are timed from the tic counter in F_Ticker.
- §1.2: the status bar is drawn completely every frame, so the leftovers that come from drawing only what changed are
  not reproduced. The face background uses the console player at start, or player 0 during playback.
- The melt advances one step per drawn frame.

### Sound (ch11)
- §2.2: with no listener body, an object's sound plays at full volume in the center.
- §3 step 6: the lowest free channel is taken, otherwise the lowest channel whose priority number is ≥ the new one.
- §6.1: a missing sound lump is fatal only when drawing is on. With `-nodraw` the sound is silent.
- §4: when a sound ends is measured in samples by the mixer clock in both modes. This never changes display draws.
- §6.2: resampling is nearest-sample.
