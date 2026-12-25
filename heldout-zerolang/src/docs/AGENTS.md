# Brief for module authors (read fully before starting)

You write one module of **Zerodoom**, a Freedoom engine that is x86-64 machine code typed by hand as hex. The
specification is in `~/spec` (read-only): `~/spec/spec/NN-*.md` chapters, `~/spec/data/*.json` tables,
`~/spec/iwads/freedoom1.wad` / `freedoom2.wad`. The target is DOS Doom 1.9 / Ultimate Doom behaviour **exactly**
(demos must stay in sync), see chapter 13. Work in `~/work/zerolang` (git repo). Read `docs/DESIGN.md` (conventions,
memory map, structures), `docs/API.md` (all cross-module entries), `docs/TABLES.md` (table addresses, state/thing/
action numbers) and the chapters named in your task.

## Hard rules
1. **Every instruction byte is typed by you** into your `.hex` files. No assembler, compiler or linker (nasm, as,
   gcc, llvm-mc, keystone, … are forbidden), and **no program that produces or patches instruction bytes** (no
   "mini assembler", no templates, no automatic displacement fixing). You may use `python3 -c` as a calculator
   (e.g. `hex(0x1234-0x56)`), and `objdump`, `tools/checkasm.py`, `zero lint-offsets` to *check*.
2. Edit only your own files (your slots, your test drivers under `tests/drivers/`, your section in `docs/API.md`, and
   notes in `docs/modules/<you>.md`). If you need something from another module that is not in API.md, write down
   the need in your notes and in the final report; use the placeholder (returns 0) meanwhile.
3. Never edit `src/code/s001*`, `s002*`, `elf.hex`, `envelope.hex`, `tools/*` or `docs/DESIGN.md` (core).
4. Commit your own files only: `git add <your files> && git commit -m "<module>: ..." ` with the line
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` at the end of the message. Others commit at the same
   time; if git reports a lock, wait a few seconds and retry. Never `git add -A`, never reset/checkout others' files.

## How code is written (summary; DESIGN.md is the reference)
- Slot n = 4096 bytes at VA 0x4000+(n−1)·0x1000, file `src/code/sNNN_<name>.hex` (one range) or several
  `sNNN_oXXXX_<name>.hex` (ranges at offset XXXX in the slot). Rulers are offsets inside the file's range.
- Calls between functions use tokens and the hub (DESIGN §3): `41 bb kk nn 00 00` (mov r11d, token),
  `41 53` (push r11), `e9 rel32` (jmp entry); return with `e9 rel32` to HUB (VA 0x4000). Each slot starts with
  `jmp sNNN.ret` and the entry stubs; `sNNN.ret` is the dispatcher over the site ids `kk` used in that slot.
  Calls inside your own slot also go through entries/tokens (there is no `ret`). Only pure leaves (no writes, no
  push/pop, no rsp change) may use `call`/`ret`, each in its own range.
- No `push imm`, no string ops, no `bt/bsf/bsr/bswap/shld/shrd`, no SSE, no indirect jmp/call, no data in code.
- 32-bit absolute addresses for all data (`[disp32]`, `[reg+disp32]`, `[reg*4+disp32]`). Heap is mapped zeroed.
- Your private globals: the 64 KiB block of your module (DESIGN §6/§8). Globals others must read: put them in your
  shared block (m1 0x10004000, m2 0x10006000, m3 0x10008000, m4 0x1000A000, m5 0x1000C000, m6 0x1000E000, 8 KiB
  each) and list them in your API.md section.
- Write small functions, leave `90` padding between them, and keep a free tail in each slot, so a change does not
  shift everything (re-computing displacements by hand is the main cost). Put new functions into new slots of your
  range rather than growing a full one. Branch comments must name labels (`; jne s023.loop`) so `lint-offsets`
  checks them; label every branch target. Comments: `; [label:] mnemonic operands (free text)`.

## Build and test
```
python3 tools/build.py --out /tmp/<you>            # your private build: /tmp/<you>/app
python3 tools/build.py --out /tmp/<you> --override 65=tests/drivers/<you>_main.hex   # with your test driver
```
The build packs the image, runs `zero verify-elf`, `zero lint-offsets` and `tools/checkasm.py` (objdump vs. your
comments). All three must be clean for your files (others' unfinished files may show problems — ignore those, but
`verify-elf` stops at the first problem anywhere; if another module blocks you, use `--placeholder N,...` to swap
that module's slots for placeholders in your build).
Slots of modules without a real file are placeholders (every API entry returns 0). Slot 65 holds `D_DoomMain`
(the program entry, called by core startup with heap, tables and argv ready). For unit tests write a driver
`tests/drivers/<you>_main.hex` as a replacement of slot 65 (keep entries 1 D_DoomMain and 2 G_FatalHook; copy the
layout of `src/code/s065_test.hex`), print results with `I_PrintHex`/`I_PrintDec`/`I_Print` (stderr), and run:
```
/tmp/<you>/app -iwad ~/spec/iwads/freedoom1.wad </dev/null       # natively (stdin must not be a terminal)
zero run-elf --elf /tmp/<you>/app --project /tmp/<you> --fixture-dir ~/spec/iwads --output-dir /tmp/<you>/out \
  --rss-bytes 1073741824 --timeout-ms 600000 --cpu-ms 600000 --stack-bytes 16777216 \
  --allow-syscalls read,write,openat,close,lseek,mmap,exit_group,ioctl,fcntl,clock_gettime,nanosleep \
  --argv -iwad --argv /home/doombuild121/spec/iwads/freedoom1.wad            # stdout/stderr come back hex-encoded in the JSON.
# NOTE: on this host run-elf does not mount --fixture-dir at /fixture (report: fixture.mounted=false);
# the guest opens the real host paths (also for --output-dir).
```
`gdb` may be used to debug the native binary (`gdb -batch -ex run -ex bt -ex 'info registers' --args ...`).
Debugging tip: a crash address minus the load base gives VA; slot = (VA−0x4000)/0x1000+1.

## Report
When done (or when your share of the budget — about the cost of writing your module once plus testing — is used),
commit, write `docs/modules/<you>.md` (what is implemented, entry list, globals, what is untested, needs from
others) and answer with a short summary (≤ 30 lines). Do not paste code into the answer.
