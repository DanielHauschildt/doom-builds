# RTL conventions (engine and renderer state machines)

The circuit has **no processor**. The game rules are one large hand-written finite state machine in
`engine.v` (register `st`), split over include files `e_<area>.vh` (registers, `localparam` state
numbers, Verilog `function`s for pure combinational helpers) and `e_<area>_states.vh` (the `case`
items). Every state is written out by hand; there is no instruction memory and nothing is decoded.

The behavior to implement is the C reference model in `../model/*.c` (itself written from the spec
`~/spec/spec`). Translate it **statement by statement**, keeping the order of every memory write,
every random draw and every call. When the C and the spec disagree, tell the integrator.

## 1. Names

- A C function `Foo_Bar(a, b)` becomes the state group starting at `S_FOO_BAR` (upper case), with
  argument registers `Foo_Bar_a`, `Foo_Bar_b` (exact C names, so every caller can derive them) and local
  registers `Foo_Bar_<local>`. Results go to `rv0` (and `rv1`); callers copy them right after return.
- Globals of the C model (`tmfloorz`, `validcount`, ...) are registers with the same name, declared
  in the area file that owns the C file defining them.
- Records in external memory use the offsets of `layout.vh` (`MO_X`, `SEC_FLOORH`, ...). Pointers are
  word addresses (25 bits used, stored in 32-bit registers).

## 2. State numbers

`localparam S_... = <number>;` Each area has its own range (see the table in `engine.v`). Number states
densely inside your range. Never reuse a number: Verilator reports `CASEOVERLAP`.

## 3. Memory and tables

- `MRD(addr, NEXT)` reads one XM word into `mrd`; `MWR(addr, data, NEXT)` writes one; `MWRB(byteaddr,
  byte, NEXT)` writes one byte. One access per state. Pattern for reading a field and using it:
  `S_A: `MRD(mo + MO_X, S_B)`  then  `S_B: begin x <= mrd; `MRD(mo + MO_Y, S_C) end`.
- Bytes of the WAD: read the word at `ba >> 2` and select `mrd >> {ba[1:0], 3'b0}`.
- `TRIG(i, NEXT)`, `TRIG_SIN(i, NEXT)`, `TRIG_COS(i, NEXT)` -> `trig_q`; `ATAN(i, NEXT)` -> `atan_q`;
  `STATE(n, NEXT)` -> `stt_q` with fields `STT_SPRITE`, `STT_FRAME`, `STT_TICS`, `STT_ACTION`,
  `STT_NEXT`, `STT_MISC1`, `STT_MISC2`; `MINFO(type, MI_FIELD, NEXT)` -> `mi_q`.
  Weapon info: `wpn_rom[w*8 + WI_field]`, sound info `sfx_rom[n*8 + k]` may be read combinationally.
- Random: a state that draws uses the value `P_RANDOM_NEXT` and executes `P_RANDOM_STEP;` — at most
  one draw per state. Display sequence: `M_RANDOM_NEXT` / `M_RANDOM_STEP`.

## 4. Arithmetic

- 32-bit registers, wraparound arithmetic like the C (`-fwrapv`). Use `$signed()` for signed compares
  and `>>>` on signed values for arithmetic shifts.
- **Multiplication only through the shared multiplier**: set `mul_a`, `mul_b` (signed 32) in one
  state, read `mul_p` (signed 64) in the next. `FixedMul` = `` `FIXMUL `` (= `mul_p[47:16]`). Never write
  `*` between two non-constant values anywhere else (it would build another multiplier). Multiplying by
  a constant power of two: use shifts. By other constants (e.g. `* 320`): allowed, it is shifts and adds.
- **Division only through the shared divider**: `` `DIVS(num64, den32, NEXT) `` -> `div_q` (64-bit,
  truncated toward zero), `div_r`. `FixedDiv(a,b)`: set `fd_a`, `fd_b`, `` `CALL(S_FIXEDDIV, NEXT) `` ->
  `rv0`. `% 2^k` of a value known to be non-negative is a mask; other `%` and `/` use the divider.
- `R_PointToAngle2`: set `pa_x1, pa_y1, pa_x2, pa_y2`, `` `CALL(S_PTOA, NEXT) `` -> `rv0`.
  `P_AproxDistance(dx,dy)` is the combinational function `aprox_dist(dx, dy)`; `fsize(v)` is the
  size (absolute value).

## 5. Calls

- `` `CALL(S_F, NEXT) `` jumps to function F, which returns to NEXT.
- **Leaf functions** (call nothing, so they can never be active twice) return with `` `RET_LEAF ``.
- **Non-leaf functions** save the caller's return state and their own registers that must survive (all
  argument and local registers they still read after any call they make; at most 15 words) in one
  512-bit stack frame in their entry state, and restore them at exit:

  ```verilog
  S_FOO:      begin `PUSHF({Foo_a, Foo_b, Foo_i, 384'd0}); ...first work or a jump... end
  ...
  S_FOO_EXIT: `POPF(S_FOO_RST)
  S_FOO_RST:  begin {Foo_a, Foo_b, Foo_i} <= `FRAME >> 384; st <= `FRAME_RET; end
  ```

  (`FRAME` is 480 bits: put your registers in the high bits, pad with zeros; the return state is
  `FRAME_RET`.) Results set before `POPF` survive (rv0/rv1 are not in the frame). A function that has
  more than 15 registers to save uses two frames (two pushes in two states, two pops). Recursion
  (P_DamageMobj -> P_KillMobj -> ... -> P_DamageMobj, nested position checks, P_SetMobjState inside
  actions, the noise flood fill) then works automatically.
- `call_ret` is only valid in the entry state of a non-leaf function (it is pushed there), and during
  a leaf function.

## 6. Style

- Comment every state group with the C function name and spec section (`// ch05 §3.1 step 4`).
- Keep one C statement per state where it touches memory, tables, the multiplier or the divider; pure
  register arithmetic can be combined in one state when the C order of effects is kept.
- Fatal errors: `err_code <= <unique 8-bit code>; st <= S_HALT;`.
- No `initial` blocks except for table memories, no `#` delays, no `$display` outside `` `ifdef SIM ``.
