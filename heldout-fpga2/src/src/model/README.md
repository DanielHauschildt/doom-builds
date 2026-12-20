# C reference model (testbench only)

This directory is **not part of the circuit**. It is a golden model used to (1) check our reading of
the spec against the recordings in the game files quickly, and (2) diff the Verilog design against,
word by word, after every tic. The circuit (../rtl) must never depend on it.

The spec is in `~/spec/spec/*.md` (authoritative), tables in `~/spec/data/*.json`, converted by
`../tools/json2mem.py` into `../gen/*.memh` + `../gen/defs.vh` (constants `MF_*`, `MT_*`, `ACT_*`,
`SFX_*`, `MUS_*`, `TXT_*`, `MI_*`, `NUM*`). Game files: `~/spec/iwads/freedoom2.wad` (main target:
Doom II rules, version 1.9) and `freedoom1.wad` (Ultimate Doom rules).

## Hardware-shaped rules (important: the C will be translated to Verilog state machines)

1. **All game state lives in `M[]`** (word-addressed external memory) with the record layouts of
   `../rtl/layout.vh`. Objects, sectors, lines, players, movers are *word addresses* (`int32_t`),
   0 = none. Use the helpers `G(p,FIELD)` (signed read), `S(p,FIELD,v)` (write), `SECP(i)`, `LINEP(i)`,
   `PLAYERP(i)` ... from `core.h`. Do not create C structs for game state.
2. Scalar game globals ("registers") are declared in `game.h`. If you need another one, define it in
   your own .c file and list it in a comment block at the top of the file ("REGISTERS:"), because the
   Verilog needs to know it. Small fixed arrays (e.g. the 30 active ceilings) go into the XM regions
   reserved in layout.vh.
3. Tables: `states[n][ST_*]`, `mobjinfo[type][MI_*]`, `weaponinfo[w][WI_*]`, `finesine()`,
   `finecosine()`, `finetangent()`, `tantoangle[]`, `P_Random()`, `M_Random()`. States and mobjinfo
   are RAM (patched at boot by DEHACKED and by fast monsters).
4. Integer math only. 32-bit wraparound: do arithmetic in `uint32_t` (or cast) where the spec says
   values wrap; plain `int32_t` signed overflow is undefined in C — avoid it. Use `FixedMul`,
   `FixedDiv` from core.c (exact per ch. 02). Right shift of negative numbers = floor (gcc does that).
   Division `/` truncates toward zero, as the spec's "cut off toward zero".
5. Reading the WAD: `RB(byteaddr)`, `RS16`, `RU16`, `R32`; lump lookup `W_CheckNumForName(n0,n1)` with
   names as two little-endian 32-bit words (`name8("STRING",&n0,&n1)`).
6. Recursion is allowed where the original recurses (damage -> death -> spawn, nested position
   checks, P_SetMobjState inside actions, the noise flood fill, BSP walk). The Verilog uses a stack.
7. Keep functions small and close to the spec wording, with a comment `// ch05 §3.1 step 4` style
   reference on each rule. Every original mistake that the spec says must be kept, must be kept.
8. Where the spec is ambiguous, decide, and append a line to `NOTES.md`: chapter/section, the question,
   your decision.

## Files and owners

| File | Contents |
|---|---|
| core.h/.c | memory, WAD, tables, FixedMul/Div, PointToAngle, AproxDistance, random, thinker pool (given) |
| game.h | globals + function contract (given; extend only by adding, tell the integrator) |
| p_setup.c, p_mobj.c, p_tick.c, p_maputl.c, p_map.c, p_sight.c | ch 03 (map loading), 04 (objects, minus §9), 05 |
| p_spec.c, p_doors.c, p_floor.c, p_ceilng.c, p_plats.c, p_lights.c, p_switch.c, p_telept.c | ch 08 |
| p_enemy.c, p_pspr.c, p_inter.c, p_user.c | ch 06, 07, 04 §9 |
| g_game.c, dehacked.c, s_sound.c, st_stuff.c, main.c | ch 01, 12, 15, 11 (logic + display draws), 10 §1 face logic, driver |
| r_data.c, r_*.c | ch 03 §4 (textures/flats/sprites at boot), ch 09 renderer |

Build: `make -C src/model` produces `src/model/refmodel`.
