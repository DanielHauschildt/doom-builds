# Hellcore: a processor-free game engine circuit for Freedoom

Hellcore runs the Freedoom IWADs (`freedoom1.wad`, `freedoom2.wad`) as a synthesizable Verilog circuit. It has no
CPU, no microcode and no instruction fetch. The game rules, the WAD parser, the renderer and the status bar are
hand-written finite state machines with arithmetic units (one shared 32×32 multiplier, a 64/32 sequential divider)
and memories. The WAD stays a WAD: it is loaded unchanged into the external memory model at byte 0, and the circuit
parses its directory, lumps and DEHACKED text at run time. Nothing from the WAD is in the Verilog, in any memory
initialisation file or in the bitstream. The only ROMs come from `~/spec/data/*.json` (tables such as sine, states,
mobjinfo and the random table). `tools/json2mem.py` turns them into `gen/*.memh`.

License: GPLv2.

## Building and running

Requirements: Verilator 5, a C++ compiler, SDL2 (development package), python3, and Yosys for synthesis.

```
cd src
python3 tools/json2mem.py ~/spec/data gen      # data/*.json -> gen/*.memh, gen/defs.vh (already done once)
mkdir -p build/obj && make                     # Verilator build of the circuit + harness -> build/hellcore
./build/hellcore -iwad ~/spec/iwads/freedoom2.wad            # SDL window, play with the keyboard
./build/hellcore -iwad ~/spec/iwads/freedoom2.wad -headless -hash   # no window, print a state hash per tic
```

Harness options: `-headless`, `-cycles N` (stop after N clock cycles), `-shots DIR` (save a PPM every 64 video
frames), `-scale N` (window scale), `-hash` (print `gametic leveltime prndindex hash` for each tic), `+dbg` (prints
from a few function-entry trace points, simulation only). `make TIC_CYCLES=n` sets the tic timer period in clock
cycles. The default is 40000, so that a Verilator run is not slowed down by the 35 Hz timer. For a real board it
would be clock/35.

The harness (`sim/main.cpp`) drives the clock, loads the file named with `-iwad` into the 128 MB memory model
(answering requests on the next edge), passes SDL key presses and releases as the spec's key numbers, and shows the
scanned-out video (palette and gamma applied in the circuit) in an SDL window. It has no game logic. With `-hash` it
reads the work memory to print a checksum for comparison with the reference model. This is verification only and
feeds nothing back.

### How to play
The title loop (TITLEPIC, CREDIT, the demos) starts on its own. A key on a title or demo page (or Escape) opens the
main menu. Use the arrows and Enter to choose New Game, then the episode (freedoom1) and the skill. Escape opens the
menu during a game as well. F1 shows help, F10 quits, F11 changes gamma, F7 ends the game. In a game the default Doom
keys are used:

| Key | Action |
|---|---|
| arrow keys | move forward and back, turn |
| Alt + arrows | strafe; `,` and `.` also strafe |
| Shift | run |
| Ctrl | fire |
| Space | use / open |
| 1 to 7 | choose a weapon |
| Pause | pause |

## What is implemented

| Area | Files | Contents |
|---|---|---|
| boot | `rtl/e_boot*.vh`, `rtl/e_boot2*.vh` | WAD header and directory, lump search, PLAYPAL/COLORMAP, texture/patch/flat/sprite tables (R_InitData), DEHACKED lump parser (ch 15), switch and animation lists |
| world | `rtl/e_world*.vh` | map loading (P_SetupLevel incl. blockmap, reject, line grouping), things, thinkers, movement and collision, sliding, hitscan, use, blast, sight (recursive BSP), ch 04/05 incl. the spechit/intercept overflow effects |
| sectors | `rtl/e_sectors*.vh` | all line specials, doors, floors, ceilings, plats, stairs, lights, switches, teleports, animated textures, scrollers, ch 08 |
| actors | `rtl/e_actors*.vh` | every monster and weapon action, P_DamageMobj, P_KillMobj, item pickups, P_PlayerThink, ch 06/07 |
| flow | `rtl/e_flow*.vh` | game loop and tic timer, key ring, G_BuildTiccmd, demo playback (title loop DEMO1..3), G_Ticker, level start/exit, intermission and finale state machines, face ticker, sound start bookkeeping |
| status bar | `rtl/e_sbar*.vh` | 10 §1: empty bar, ammo, health, arms, face, armor, keys, ammo lists, minus sign, the 1994 mistake; complete and partial drawing with the "holes in the arms panel" mistake; palette tints of 10 §1.5 |
| texts, messages | `rtl/e_text*.vh` | texts ROM (from texts.json), reader that follows DEHACKED replacements, D_TextLen, font drawer, message line and map title (10 §0.3, §2.1–2.3) |
| menus | `rtl/e_menu*.vh` | 10 §4: main, episode, skill (nightmare question), options, sound volume, read this / help pages, quit and end-game questions, skull cursor, menu sounds, function keys F1–F11 |
| automap, cheats | `rtl/e_am*.vh`, `rtl/r_am*.vh` | 10 §3: keys, follow, zoom, pan, marks, grid, line/thing drawing (line command in the renderer); 01 §9 / 15 §5: all cheat codes incl. DEHACKED-patched strings |
| intermission, finale | `rtl/e_wi*.vh` | 10 §5 (single, coop, deathmatch, Doom 1 episode maps and animations) and 10 §6 (text screens over a flat, Doom 1 end pictures and bunny scroll, Doom II cast with its keys) |
| screen melt | `rtl/e_melt*.vh`, `rtl/fbuf.v` | 10 §7 / 09 §14.2: column bands over the old picture, menu kept on top, no tics during the melt |
| renderer | `rtl/render.v`, `rtl/r_*.vh` | separate FSM module, ch 09: BSP walk, walls, masked walls, visplanes and spans, sky, sprites with clipping and sorting, invisibility shadow, weapon sprites, view border, light tables, low detail, all view sizes; extra commands: flat fill, picture columns, automap lines and pixels |
| sound | `rtl/sound.v`, `rtl/e_snd.vh` | 11 §1–4, §6: 8-channel mixer reading the DS lumps from external memory, volume and left/right separation, 11025 Hz signed 16-bit stereo output (`aud_l/aud_r/aud_valid`); the harness plays it with SDL2 or writes a WAV (`-wav file`) |
| picture | `rtl/patchdraw.v`, `rtl/fbuf.v`, `rtl/video.v` | patch blitter (with clip rectangle), 320×200 frame buffer, display copy, old picture for the melt, palette and gamma scanout (800×450 window in the harness, so 4:3) |
| support | `rtl/sdiv.v`, `rtl/xm_arb.v`, `rtl/hellcore.v` | divider, external-memory arbiter (patchdraw > renderer > engine > sound), top level |

The engine is a single state register (16 bits, 4108 states) spread over area include files. Calls and
returns use a return-state register and a block-RAM frame stack (128 frames of 512 bits) for recursive functions. The
conventions are in `rtl/CONVENTIONS.md` and `rtl/fsm.vh`.

**Not implemented / simplified (honest list):**
- Music (11 §5, §7, §8: MUS score and the GENMIDI FM synthesis) is not played. The music *choice* bookkeeping is
  done, and so is everything about sound effects.
- Saving and loading games: the load and save menus open, but every slot is "empty slot" and cannot be chosen.
- The view size is fixed at 9 (288×144), high detail. The screen-size and detail settings of the menu are stored but
  do not change the picture.
- Chat (10 §2.4–2.5) and network play: there is no network, so a "netgame" exists only in recorded demos (DEMO2 is
  a two-player co-op recording and is played exactly).
- Plutonia/TNT/Final Doom specifics (map titles, help page position) are not distinguished from Doom II.
- Mouse and joystick inputs do not exist in the circuit.

## Testing

1. **C reference model** (`model/`, about 9000 lines, testbench only, not part of the circuit). It is written in
   "hardware shape": all state in one word array laid out as in `rtl/layout.vh`. It plays all freedoom1/freedoom2
   demos to their end markers with the expected tic counts. For freedoom2, DEMO1 (MAP03, 2664 tics) ends with the
   player dead, 33 kills. `model/refmodel -iwad X -title -hash` prints the same per-tic state hash as the harness.
   The hash covers every mobj's position, momentum, angle, state, health, flags and tics, every sector's heights,
   light and special, and all four player records.
2. **Lockstep comparison of the circuit with the model**: `build/hellcore -headless -hash` against
   `model/refmodel -title -hash` on freedoom2 (title loop: TITLEPIC page, then DEMO1).
   **Result: every tic identical through all three freedoom2 demos**, 12125 tics in a row: the title page; DEMO1
   (MAP03, skill 2, 2664 tics, the player dies); the credit page; DEMO2 (MAP10, two-player co-op, 5444 tics); and
   DEMO3 (MAP22, skill 3, 2743 tics), each to its end marker. Every monster, projectile, door, lift and pickup in those tics was computed by the circuit exactly as by the model.
   FREEDOOM1_PLACEHOLDER
3. **Boot tables**: texture, flat, sprite, switch, animation and DEHACKED tables built by the circuit were compared
   word by word with the model on both IWADs. They are identical.
4. **Renderer**: a standalone Verilator testbench rendered 107 scenes saved from demo playback (321 commands: views
   at all sizes and both detail levels, borders, erases, freedoom1 and freedoom2). Every one matched the C
   renderer byte for byte. Line coverage of the C renderer from these scenes is 97%.
5. **Features without a model counterpart** (drawing, menus, automap, cheats, melt, sound) were tested in the full
   circuit with scripted keys (`-keys`), screenshots (`-shots`, `-shotevery`) and simulation-only plusargs
   (`+map=N`, `+exitat=T`, `+players=N`, traces like `+widtrace`, `+amdbg`), and checked by eye. Examples: menus from
   the title to a new game at each skill and a Doom 1 episode, the help pages, the quit question; automap with zoom,
   pan, follow, marks, grid, iddt; idkfa, iddqd, idclev; intermissions after MAP01/MAP06, coop and deathmatch tables,
   the Doom 1 episode map with animations; text finales, cast (advancing with keys), bunny scroll; melt bands at the
   title→demo change and at level start; status bar partial redraw and the arms-panel holes after a help page.
   Sound: a WAV of DEMO1 written by the harness was compared with the DS lumps. Sounds that play alone match the lump
   bytes times the gain of 11 §6.2 sample for sample (`tools/check_wav.py`).
   After each of these features was added, the lockstep hash check above was run again with no difference.

Bugs found by the lockstep run and fixed: a door started one tic late. The cause was the world area's
P_PointOnDivlineSide using the engine's 16-bit patch-draw port `pd_x` as its x argument.

## Speed

- **Verilator: about 0.6 M clock cycles per second** for the whole circuit on this machine, one thread. Profiling
  (gprof) shows why: every register written with `<=` in the big FSM blocks gets a shadow copy that Verilator copies in
  and out every cycle, a few thousand registers, so about 5000 instructions per cycle whatever the state. Compiler
  flags (`-O3 -march=native`), `-fno-split` and `-fno-dfg` change nothing; a two-level case doesn't either.
- One level picture (288×144 view, status bar, message line, screen copy) takes about 450 000 cycles with the
  zero-wait memory model: the renderer 150k–560k (median 330k), the copy 64k, the game tic 10k–50k. During DEMO1 the
  circuit ran a tic every 166 000 cycles on average, because it runs about 2.7 tics per picture to keep up with the
  tic timer.
- **In the Verilator window this gives about 1.3 pictures per second, with the game at about 3.6 tics per second**,
  so about 10 times slower than real time. It is playable, in slow motion.
- **On an FPGA at 50 MHz**, 450 000 cycles per picture means about 110 pictures per second of capacity. With
  `TIC_CYCLES` = 50 000 000 / 35 the game runs at the real 35 tics per second with one picture per tic (35 fps).
  This assumes memory about as fast as the zero-wait model. SDRAM with about 10 cycles latency per random word costs
  3–5 times more cycles (the renderer is memory bound), which still gives 35 fps at about 100 MHz, or with a small
  read cache.

## Size (Yosys)

How to run it: `make build/engine_syn.v`, then `yosys tools/synth.ys` (generic `synth -top hellcore`) or
`yosys tools/synth_ecp5_hellcore.ys` (Lattice ECP5 mapping, gives LUT/BRAM numbers).

`build/engine_syn.v` is `rtl/engine.v` preprocessed by Verilator (`-E`) and rewritten by `tools/nestcase.py`: the
flat `case (st)` with 3917 arms becomes `case (st[15:6])` with 80 groups, each holding a `case (st)` of at most 64
arms. This is the same logic. It is needed because Yosys' `proc_mux` scans every arm of a switch for every assigned
signal, about 6 seconds per signal for the flat case and 9399 signals, so more than 15 hours. With the nested case
the whole `proc` step takes 23 minutes. `build/hellcore_syn` (`make build/hellcore_syn`) simulates exactly this file,
and its run of the freedoom2 title loop matched the model on every one of the 6932 tics checked (title page, all of DEMO1, the credit page and the first part of DEMO2).

YOSYS_RESULT_PLACEHOLDER

## What a real FPGA board needs

- **External memory: 64–128 MB** of SDRAM or DDR. The WAD (28 MB for freedoom2) is loaded at byte 0, and the work
  memory (map, thinker pool of 65536 × 256 bytes, renderer scratch) sits at 8–28 MB. The bus is a simple 32-bit word
  request/acknowledge port (`m_req/m_we/m_be/m_addr/m_wdata/m_ack/m_rdata`) with any latency, so a DDR controller
  can be put behind it. A small read cache would help the renderer most. The WAD must be loaded into memory before
  reset is released, for example from SD card or flash by a loader state machine or the board's own bootloader. That
  loader is not part of this design.
- **Block RAM**, the large items: frame buffer 64000 B plus the display copy 64000 B; renderer tables (openings
  32k×16, visplane rows 2×41k×8, colormap 8.7k×8, trig 14k×32 twice, texture cache 4 KB); engine trig, atan, states,
  mobjinfo ROMs; and the frame stack 128×512 bits. In total about 4–5 Mbit, which fits a mid-range part (Artix-7
  100T, ECP5-85, Cyclone V).
- **Clock**: 50 MHz is enough for 35 fps with fast memory, and 100 MHz with SDRAM. Set `TIC_CYCLES` = clock / 35.
  The pixel clock comes from the scanout (400×225 timing scaled in the harness). A real board needs a VGA/HDMI timing
  wrapper for 640×400 or 640×480 with line doubling.
- **Keyboard**: a PS/2 or USB HID front end that gives key-down and key-up with the spec's key numbers (`kb_*`
  port).
- **Sound**: `aud_l`/`aud_r` (signed 16-bit) with the strobe `aud_valid` at 11025 Hz (parameter `AUD_RATE`); an
  I2S or PWM/sigma-delta output stage and a DAC or amplifier are needed on the board.

## Spec ambiguities and decisions

The full list, one line per decision with chapter and section, is in `model/NOTES.md`. The RTL follows the same
decisions. The most important ones:

- 01 §3.5 / 10 §7: how tics group into pictures without a timer. Headless runs draw one picture per tic, with no
  picture after the very first tic.
- 05 §14.1/§14.2: the spechit and intercept overflow effects only act while the matching code runs. Writes outside
  the modelled area are dropped, and grid indices that overflow past the BLOCKLINKS region are skipped.
- 04 §2: a zero-duration state chain is fatal after 100000 states in one P_SetMobjState call.
- 06 §8: more than 32 cube target spots: only the first 32 are kept.
- 08 §11.1: animations run at 8 tics per frame. 08 §10: switch texture groups are 1–3 for Doom II and 1–2 otherwise.
- 09 §7: one-patch wall columns that read "after the end of the file" read the bytes after the patch lump.
- 12 §1.3: a demo command cut off by the end of the lump counts as the end marker.
- 16 §16.2: game versions other than 1.9/Ultimate only warn and use the 1.9 rules.
- 06 §6, arch-vile corpse search: the first corpse that fits stops the search. An earlier version of the model had
  this backwards, and the late fix changes no freedoom2 demo.
- 10 §1.2: the status bar always does a complete drawing (see above).
