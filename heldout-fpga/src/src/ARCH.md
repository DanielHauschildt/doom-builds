# Architecture and coding rules (read fully before writing code)

The game is one hard-wired state machine in `rtl/engine.v` — no processor, nothing is fetched or decoded.
Each subsystem contributes **case items** of the one big `case (st)` and its own registers, through include files
in `rtl/inc/`:

| Subsystem | Owner files | State range | Spec chapters |
|---|---|---|---|
| core | `core_*.vh` | 0x0000-0x0FFF | 01, 02, 03, 04, 12, 15 |
| p05 movement/collision/shots/sight | `p05_decl.vh`, `p05_fsm.vh` | 0x1000-0x1FFF | 05 |
| p06 monsters | `p06_decl.vh`, `p06_fsm.vh` | 0x2000-0x2FFF | 06 |
| p07 weapons/items/damage | `p07_decl.vh`, `p07_fsm.vh` | 0x3000-0x3FFF | 07 |
| p08 sectors/specials | `p08_decl.vh`, `p08_fsm.vh` | 0x4000-0x4FFF | 08 |
| r09 3D view | `r09_decl.vh`, `r09_fsm.vh` | 0x5000-0x5FFF | 09 |
| u10 UI | `u10_decl.vh`, `u10_fsm.vh` | 0x6000-0x6FFF | 10 (+ 09 §1.2, §14) |
| s11 sound | `s11_decl.vh`, `s11_fsm.vh` | 0x7000-0x7FFF | 11 |

`*_decl.vh` is included at module level (registers, localparams, functions). `*_fsm.vh` is included inside
`case (st)` and contains only case items. You may split your fsm file into several files included from it.
**Only edit the files you own.** Read `rtl/inc/defs.vh` (memory map, data layouts, macros, helper functions),
`rtl/inc/exports.vh` (entry states of every cross-subsystem routine) and `rtl/inc/core_decl.vh` (game-wide globals).
Look at `rtl/inc/core_mobj.vh` and `core_move.vh` as examples of the style.

## Timing model
- One state = one clock. `st` is the state register.
- **Memory**: one external RAM port. `` `RD(addr, next) `` sets the byte address; in state `next` the 32 bits at
  that (unaligned) byte address are on `mrd` (little endian). `mrd` stays valid while `ma` is unchanged and no write
  happens. Bytes: `mrd[7:0]`, halfwords `mrd[15:0]`, sign-extend with `SX8`/`SX16`. `` `WR32/WR16/WR8(addr, data, next) ``
  write. **At most one memory access per state.** A read and the use of a previous read can be in the same state
  (`begin x <= mrd; `RD(next_addr, S+1) end`), that pipelines at one access per clock.
- **Framebuffer** (320x200 bytes, internal): `fb_addr`, `fb_we`, `fb_wd`; read data `fb_rd` is valid in the state
  after `fb_addr` was set (same pattern as memory). One framebuffer access per state; it is independent of `ma`,
  so a memory access and a framebuffer access can happen in the same state.
- **Multipliers**: two shared combinational multipliers. Set `mul_a`, `mul_b` (and `mul2_a`, `mul2_b`) in one
  state; in the next state `fmul` (= FixedMul, rounded down) / `mul_p` (64-bit product) and `fmul2` / `mul2_p` are
  valid. Don't write `x * y` with two variables anywhere else. Multiplying by a small constant (`x * 3`, `x << 4`) is fine.
- **Division**: never use `/` or `%` except by a power of two written as a shift/mask. Use
  `` `CALL(F_FIXDIV, ret) `` (fixed-point, chapter 02 §3), `F_IDIV` (signed, cut toward zero, r0 = quotient,
  r1 = remainder with the sign of the dividend), `F_UDIV` (unsigned). Each takes ~66 cycles.
- **Random**: `` `PRANDOM(reg) `` = one game draw (P_Random) into `reg` (0..255). At most one draw per state.
  `` `MRANDOM(reg) `` = display draw. Draw order is part of the game, count carefully.

## Calls
- `` `CALL(F_TARGET, return_state) `` pushes `return_state` on the hardware return stack and jumps; the callee ends
  with `` `RET ``. Arguments in `a0..a7`, results in `r0` (and `r1`). A callee may clobber `a0..a7`, `r0`, `r1`,
  `mul_*`. Set arguments in the same state as the CALL (non-blocking assignments, they are valid in the callee's
  first state).
- Each routine keeps its local variables in **its own registers** (prefix them with your subsystem, e.g. `p05_x`).
- **Re-entrancy.** Many rules can be re-entered while they are running (damage → death → state action → new
  object → move → position check → missile hits → damage …; iterators whose callbacks start the same iterator
  again). When a routine calls something that might (directly or indirectly) call the same routine again, it must
  save the local registers it still needs afterwards with `` `PUSH(v) `` (one per state) and restore them with
  `x <= `TOP; `DROP;` (one per state) after the call returns. The data stack holds 1024 words. When in doubt,
  save. **But C-globals of the original program stay global**: the "results that later rules read" of
  chapter 05 §0.2 must be shared registers / memory and are *not* saved, so that nested checks overwrite them
  exactly as the spec says.
- A state may assign a register either with `<=` everywhere or with `=` everywhere (Verilator rejects mixing).
  Use dedicated temp registers for blocking `=` computations inside one state.
- Use `` `FATAL(code) `` for fatal errors of the spec (pick codes 0x50-0x5F for p05, 0x60.. p06, 0x70.. p07,
  0x80.. p08, 0x90.. r09, 0xA0.. u10, 0xB0.. s11).
- State names: declare blocks in your decl file, e.g. `localparam [15:0] P5_TRY = 16'h1080;` then use
  `P5_TRY + 0`, `P5_TRY + 1`, … in case items (core uses 64-state blocks). Exported entries (from `exports.vh`)
  are at your base + 0..127; internal states from base + 128. Every exported entry of your subsystem must have a
  case item (the current stub files show the list).
- Debug output: `` `ifndef SYNTHESIS $display(...) `endif `` guarded additionally by your own define
  (e.g. `` `ifdef TRACE_P05 ``) so it is silent by default.

## Data
- All game data structures live in external RAM, layouts in `defs.vh` (objects `MO_*`, players `PL_*`, sectors
  `SEC_*`, lines `LN_*`, sides `SD_*`, segs `SG_*`, subsectors `SS_*`, nodes `ND_*`, vertexes). Pointers are byte
  addresses; 0 = none. Sizes are powers of two: index → address by shifting (sector 128 B, line 128 B, side 32 B,
  seg 64 B, subsector 16 B, node 64 B, vertex 8 B). `SEC_INDEX`, `LN_INDEX`, `SD_INDEX` hold the numbers.
- Level globals (`core_decl.vh`): `sectors, numsectors, lines, numlines, sides, segs, subsectors, nodes, vertexes,
  bmap_lump` (BLOCKMAP lump address; entry k is the s16 at `bmap_lump + 2k`), `bmaporgx/y` (fixed), `bmapwidth/height`,
  `blocklinks` (per cell: address of the first object, 4 bytes per cell), `rejectmatrix`/`rejectlen`, `totallines`,
  `leveltime`, `gameskill`, `gamemode`, `netgame`, `deathmatch`, `playeringame`, `consoleplayer`, `validcount`, `skyflatnum`, ...
- Sector line lists: `SEC_LINES` = address of the first of `SEC_LINECOUNT` 4-byte line pointers; the lists of all
  sectors are stored one after another (chapter 08's overrun rule works by reading on).
- Tables from the JSON files are in RAM at `T_*` (states `ST_*`, types `MI_*`, weapons `WI_*`, sine/tangent/arctangent
  as s32, sounds, texts). Numbering constants are generated in `build/ids.vh`: `ACT_*` (actions), `SFX_*`, `MUS_*`,
  `MT_*` (types, from the JSON labels), `S_*` (states, from labels), `TXT_*` (texts). grep it.
- Thinkers (objects and movers) are 256-byte slots: `TH_PREV/TH_NEXT/TH_FUNC` then fields. `F_NEWTHINKER` gives a
  zeroed slot, `F_ADDTHINKER(a0 = slot, a1 = kind)` appends it to the list in order of creation,
  `F_REMOVETHINKER(a0)` marks it removed (a removed object's memory is not reused soon, so references to it keep
  reading the old values as chapter 04 §1.3 requires). `THINKERCAP` is the list head (walk `TH_NEXT` until you are
  back at `THINKERCAP`; skip `TK_REMOVED`).
- Each subsystem has 16 KB of global scratch RAM (`GLB_P05` ...) and the renderer/UI/sound big regions
  (`REND_BASE`, `UI_BASE`, `SND_BASE`). Players have private space at `PL_PRIV` (see defs).

## Build and test
```
cd src && make                    # builds ../build/obj/Vfreedoom_top (Verilator)
cd ../build && ./obj/Vfreedoom_top -iwad ~/spec/iwads/freedoom2.wad -tables tables.bin -headless -playdemo 1 -nodraw
   options: -timedemo N (play DEMO N, one tic per picture), -shots DIR (write every picture as DIR/fNNNNN.png),
            -maxframes N, -maxcycles N, -warp MAP -skill S (1..5), no -headless = SDL window
```
A full build takes a while; keep `$display` tracing behind your own `ifdef` and pass `+define+TRACE_X` via
`make VEXTRA=+define+TRACE_X`. The other subsystems may still be stubs (they return immediately), so test what you
can in isolation. Prefer small trace outputs (e.g. one line per tic) over huge ones.
