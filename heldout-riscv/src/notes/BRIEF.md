# Brief for module authors

We are building DOOM that runs on QEMU's RISC-V `virt` machine with no operating system, written
**entirely in hand-written RISC-V (RV64GC) assembly** for the GNU assembler. No C, no compiler, no
code generators: you write the assembly yourself (GNU as macros are fine). Python is only used for
data conversion (already done).

Project: `~/work/riscv/src`. Read first, in this order:
1. `~/work/riscv/src/MODULES.md` - the module contract: conventions, ownership of globals, function
   signatures of all modules. Your module must provide exactly what it lists for you, with those
   names and argument orders, and may call any function listed for other modules.
2. `~/work/riscv/src/defs.inc` - struct layouts and constants (use these offsets, never invent your own
   for shared structures). Grep `~/work/riscv/src/build/gen.inc` for generated names when needed
   (it is large - grep, don't read it whole).
3. The spec chapters named in your task (`~/spec/spec/`), plus `00-conventions.md`, `02-math-and-random.md`
   and the decisions table in `13-conformance.md`. **The spec is authoritative**: every rounding,
   overflow, order of effects and number of random draws matters, because the demos (recordings) in
   the game file must play back in sync. Structure your code like the original linuxdoom source
   (you know it), but where the spec says something different, follow the spec exactly.
   The game file is freedoom1.wad (behaves as The Ultimate Doom, version "ultimate"); also keep the
   Doom II (freedoom2.wad, version 1.9) rules where they are cheap (check `gamemode`/`gameversion`).

Rules:
* Write only your own files (listed in your task) in `~/work/riscv/src/`. Do not edit defs.inc,
  MODULES.md or other modules' files. If you need something that isn't in the contract, implement it
  privately in your module, or note it in your final report.
* Write complete, working code - no placeholders or TODO stubs for required behavior. This is the
  real game, not a sketch.
* Check that each of your files assembles:
  `cd ~/work/riscv/src && riscv64-unknown-elf-as -march=rv64gc -mabi=lp64 -I . -I build -o /tmp/<you>_<file>.o <file>.s`
  Do **not** run `make` or `make dev` in src/ (other authors work in parallel; the integrator links).
  You may test-link in your own temp dir: assemble all of src/*.s and build/tables.s into /tmp/<you>/ and
  link with `riscv64-unknown-elf-ld -T link.ld` plus your own stub file for the missing symbols.
* Be economical: you have a limited budget. Write each file in a few large Write calls, don't re-read
  your own files needlessly, don't dump huge outputs. Use local numeric labels or a module prefix for
  private labels/symbols.
* Register discipline is the main source of bugs: t* and a* registers are clobbered by every call;
  keep values that must survive calls in s* registers (saved with FENTER/FLEAVE) or on the stack.
  Keep 32-bit values sign-extended; use addw/subw/mulw/sraw/srlw/sllw for 32-bit game arithmetic.
  Branch offsets are limited to +-4 KiB: for far targets use `j`/`call` (the assembler relaxes
  `call`, and `j` reaches +-1 MiB).
* When done, reply with a short report: files written, exported symbols beyond the contract, any
  contract deviations or assumptions other modules must know about, and known gaps.
