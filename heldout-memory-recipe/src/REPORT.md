# Ironwad: implementation report

Ironwad is a Rust engine (binary `doom-rs`, about 14,700 lines in `src/`) that
plays `freedoom1.wad` as Ultimate DOOM and `freedoom2.wad` as DOOM II, aiming
for DOS v1.9 behavior. I had no DOOM source code, specification, or reference
executable while writing it. Everything is reimplemented from my knowledge of
id Software's GPL DOOM v1.9 / linuxdoom-1.10 code. The only crate used is
`sdl2` 0.37 (from the vendored set).

## What is implemented

**1. Game logic, demos and DEHACKED (priority 1)**

- **Play simulation**, ported function by function from the `p_*.c` files:
  - map objects and thinkers;
  - player movement, weapons and psprites;
  - monster AI and every action function;
  - collision, sliding, aiming, hitscans, use and radius attacks;
  - sight checks (REJECT plus BSP traversal);
  - pickups, damage and death;
  - all line and sector specials: doors, floors, stairs, donuts, ceilings and crushers, platforms, lights, teleports, switches and buttons, animated flats and walls, scrolling walls.
- **Vanilla quirks kept on purpose**, because they affect demo sync:
  - the blockmap's leading 0 entry, so line 0 is checked in every block;
  - `P_DivlineSide`'s `x == node->y` bug;
  - `A_VileTarget` using `target->x` twice;
  - the `P_RadiusAttack` distance overflow;
  - the lost-soul bounce order (correct for Ultimate, buggy for DOOM II);
  - `EV_VerticalDoor` writing a "direction" field into other mover types;
  - the stair-builder `secnum` reuse;
  - the lowerAndChange loop-limit quirk;
  - `EV_DoDonut` operator precedence;
  - the static `easy` toggle in `A_BrainSpit`;
  - `P_LoadThings` stopping (`break`) at the first DOOM II-only thing when playing an Ultimate game;
  - the player-in-menu pause rule in `P_Ticker`.
- **Fixed-point tables** are generated at startup with id's original generator formula (the commented-out code in `r_main.c`: `PI = 3.141592657` in single-precision float). This reproduces all the table values I'm sure of exactly, including `finetangent[0] = -170910304`.
- **Random numbers:** `P_Random` and `M_Random` share the vanilla 256-entry table. `M_Random` is called exactly where vanilla calls it: sound pitch (after the audibility check, except itemup/tink), the status-bar face, the 320 calls when a screen melt starts, and intermission animations.
- **Game flow:**
  - `G_InitNew` (including Nightmare and `-fast` changes), level loading, reborn, exit and secret exit;
  - intermission, finale and cast call;
  - the title loop (`D_DoAdvanceDemo`: 7 steps for Ultimate, 6 for DOOM II).
- **Demos:**
  - `-playdemo` and `-timedemo` (prints `timed N gametics in M realtics`);
  - `-record` (v1.9 format, `-maxdemo`);
  - `-nodraw`;
  - co-op net demos (up to 4 players).
- **DEHACKED parser:** handles Thing, Frame, Pointer, Weapon, Ammo, Misc, Text, BEX `[STRINGS]` (with `\` line continuations), `[PARS]` (both episode/map and map-only forms) and `[CODEPTR]`. It applies the IWAD's own `DEHACKED` lump, then any `-deh` files.

**2. Rendering, status bar, HUD (priority 2)**

- **Software renderer** following r_main/r_bsp/r_segs/r_plane/r_things/r_draw/r_sky:
  - BSP traversal with solid-seg clipping, wall columns with light diminishing, and the 128-pixel texture wrap;
  - visplanes and spans (v1.9 span stepping), sky;
  - sprites with silhouette clipping, masked mid-textures, player sprites;
  - fuzz effect with the global fuzz position, player color translation;
  - fixed colormaps for invulnerability and light amplification.
- **View sizes:** screen sizes 3–11 with a border. The default is 10: full-width view plus status bar.
- **Status bar:** numbers, percent signs, weapons owned, keys, ammo, and the face logic including the inverted "ouch" bug. The palette flashes for damage, bonus, berserk and radiation suit.
- **HUD:** message line and the automap level title.
- **Screen melt** (wipe).

**3. Sound (priority 3)**

- **`s_sound.c` channel logic:**
  - 8 channels with priorities;
  - distance and stereo attenuation, including the MAP08 exception;
  - one sound per origin;
  - per-tic updates of active channels;
  - the vanilla pitch randomization calls.
- **Mixer:** an SDL audio callback mixes the DMX sound lumps.
- **Without an audio device:** the game-side logic, and so every `M_Random` call that drives the face, runs exactly the same.
- **Missing:** music.

**4. Playable window, menus, automap (priority 4)**

- **Window:** SDL2, 4:3 aspect-corrected, keyboard input with a vanilla `G_BuildTiccmd` (slow-turn ramp-up, run, strafe).
- **Menus:** main, episode, skill, Nightmare confirmation, options (messages, screen size, sound and music volume), read-this page, quit confirmation.
- **Automap:** wall colors as in vanilla, follow mode, grid, marks and zoom.
- **Missing:** saving and loading games show a "not supported" message.

## How it was tested

- **The 8 IWAD demos** were run with `-timedemo demoN -nodraw` and `-playdemo`. All eight play to the end on their own map without crashing. At the end the engine prints the state of every player. The reviews and fixes below changed the results a lot along the way: the first build desynced within about 500 tics.
- **The demo headers** show that only `DEMO1` of each IWAD and DOOM II `DEMO3` are single-player. The others are 2- or 3-player co-op demos, recorded from player 1, 2 or 3.
- **Sync evidence.** In every demo, the player whose view is recorded is dead when the recording ends, and the other co-op players are alive. The three single-player demos die 75, 62 and 134 tics before the end. That is consistent with a recording that stops shortly after the recorder dies, which is a typical way demos end. A desync would rarely produce that ending in all 8 demos.
  - Each recording player's last death comes 62 to 680 tics before the end.
  - The per-player reports show plausible kill and item counts. For example, in Freedoom 1 demo 1 the player has 86 of 192 kills on E1M6 by the end.
- **Visual checks:** contact sheets rendered from frames of every demo (`-shotdir DIR -shotevery N -montage`, plus `-viewplayer` for co-op) show players moving with purpose, fighting, picking things up, and respawning in co-op.
- **Record and playback.** A deterministic pseudo-random input generator (`-bot seed`) produced demos with `-record` on several maps and skills, including Nightmare and `-fast`. These include deaths and level reloads. Played back with `-timedemo`, each one reproduces the recording's end state exactly.
- **UI checks.** Scripted key presses (`-keys tic:key,...`) together with `-testexit tic` exercised:
  - the intermission (stat counting, accelerate by key);
  - the Ultimate E1 finale (text, then the credits page);
  - the DOOM II MAP06 text screen, continuing to MAP07;
  - the menus, the automap and the title loop.
- **Window mode** was run under SDL's dummy video and audio drivers, because this machine has no display.
- **Code review.** Five parallel line-by-line reviews checked the game-logic modules against the C semantics. Each one fixed what it found. The fixes that mattered:
  - map-thing ambush tested the wrong bit (`MF_AMBUSH` instead of `MTF_AMBUSH`);
  - the same bug in Nightmare respawn;
  - the trig tables used double-precision PI instead of id's float generator, which was the largest desync source;
  - the lowerAndChange loop limit.

## Uncertainties and decisions

- **No bit-exact reference.** With no reference executable or tic traces, I can't prove sync. The evidence is indirect (the endings described above). The co-op demos are the least certain, because a dead or respawning player there is normal and proves little.
- **Data tables from memory.** The state, mobjinfo and `rndtable` tables were written from memory (`tools/states.txt`, `tools/mobjinfo.txt` → `src/info.rs` via `tools/geninfo.py`). I spot-checked them against DEHACKED frame numbers and known values. A wrong entry would show up as a desync in some situation.
- **Vanilla overflow and undefined behavior not emulated:**
  - spechit, intercepts and visplane overflows (limits are raised or the extras are ignored);
  - memory reuse of freed mobjs;
  - reads of uninitialized fields (Rust starts them at 0);
  - the null back-sector dereference in `EV_DoDonut` (those lines are skipped);
  - unknown sector specials, which vanilla treats as a fatal `I_Error` (they are ignored).

  Demos that depend on these behave differently.
- **Sight and timing choices:**
  - `FixedDiv` uses exact 64-bit division (DOS and Chocolate behavior), not linuxdoom's double version.
  - The lost-soul bounce follows the executable version (Ultimate: fixed order; DOOM II: buggy order), as Chocolate Doom does.
  - `A_BossDeath` follows the v1.9 per-gamemode rules.
- **Multiplayer limits.** Co-op and deathmatch logic is implemented for demo playback, but there is no networking. The intermission shows only the single-player stats screen, even after net demos. This doesn't affect sync, because accelerating the intermission reads every player's buttons.
- **Renderer limits.** Multi-patch textures are drawn from a composite. Masked multi-patch textures get posts built from their opaque pixels. Single-patch "tutti-frutti" garbage is not reproduced.
- **Display defaults and window details:**
  - The default view size is 10 (vanilla's default config uses 9, which adds a border). Use `-screenblocks 9` for the vanilla look.
  - While the screen melts, the game does not tick, as in vanilla.
  - Headless frame dumps skip the melt animation but still make its 320 `M_Random` calls, so the face sequence is the same as in windowed play.
- **Not implemented:** music, save and load games, cheats, chat, and the network game screens.
