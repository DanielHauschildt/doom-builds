# Zerodoom — report

Zerodoom is a Freedoom engine for x86-64 Linux. Every instruction is a byte typed by hand into a `.hex` file
under `src/code/`. The zerolang 0.18 project is in `src/`, with `project.json` and the combined `game.hex`, and the
packed image is `src/app`. The image runs as a verified static PIE under `zero run-elf` and natively as an ordinary
static executable.

## 1. What is implemented

| Priority | State |
|---|---|
| 1. Game logic, `-playdemo`, `-timedemo`, `-nodraw`, DEHACKED subset (spec 15) | Done. All 8 recordings of `freedoom1.wad` and `freedoom2.wad` play to their end, under `zero run-elf` and natively. Sync with DOS Doom is checked for plausibility only; there was no reference to compare against (§3). |
| 2. Software renderer, status bar, HUD; pictures of chosen tics | Done. `-shot T1,T2,…` (or `-shot all`) with `-shotdir DIR` writes P6 PPM files `shot_<gametic>.ppm`. `-shotdir -` writes them to stdout, which is the only way out under `run-elf` on this host (§5). `tools/shots.py` turns the run-elf report into PNG files. |
| 3. Playable visuals | Done. A terminal front end (`-term`): /dev/tty in raw mode, 24-bit colour upper-half blocks scaled to the terminal, keys turned into events. An X11 front end (`-x11`): Unix socket, MIT-MAGIC-COOKIE-1 authentication, window, PutImage ×2, key press and release through the keyboard mapping. Menus (main, new game, options, quit) and the automap work. |
| 4. `-record`, sound | `-record NAME` (and `-maxdemo`) writes a 1.9 demo, version 109. Recording ends on `q`, on menu quit, on a full buffer or on a fatal error. A recording made in the terminal plays back with a trace identical to the live game. Sound bookkeeping only: S_StartSound with priorities, distance (decision 28) and the display draws the status-bar face depends on. There is no audio output and no music. |

Also implemented: the title/demo loop, intermission and finale screens, wipes, level progression, coop and
deathmatch rules, the game version choice of spec 16, and `-skill -episode -warp -nomonsters -respawn -fast
-deathmatch -altdeath -file`.

**Not implemented:**
- the Doom II cast sequence (only its background is drawn) and the episode 3 end scroll (a still picture);
- save and load;
- cheats, mouse and joystick, chat and multiplayer HUD;
- automap marks and the things view;
- `-left`/`-right`;
- the spec 03 startup fatal errors for broken sprite and patch data;
- the Doom II border flat;
- some F-keys.

Module notes, including the "Fixes" sections: `docs/modules/*.md`.

## 2. Size

| Module | Slots | Code bytes |
|---|---|---|
| core: hub, system calls, WAD, level loading, math leaves | 1–6 | 12 779 |
| m1 objects, movement, collision, sight, player | 10–29 | 16 932 |
| m2 monsters, weapons, items, damage | 30–39 | 17 846 |
| m3 sector and line specials | 50–64 | 12 705 |
| m4 main, game loop, demos, DEHACKED, intermission, finale | 65–77 | 23 411 |
| m5 renderer | 85–100 | 14 706 |
| m6 video, status bar, HUD, menus, automap, wipe, sound, terminal, X11, screenshot | 110–127 | 22 703 |
| **total** | 235 ranges | **121 082 bytes, ≈ 30 100 instructions (≈ 2 700 of them `nop` padding)** |

There are also 138 418 bytes of tables made from `~/spec/data` by `tools/mkdata.py`, which the task allows, and the
147-byte startup envelope that zerolang pins, copied byte for byte. The image file is 991 232 bytes.

## 3. Testing

- **Build checks on every build** (`tools/build.py`):
  - `zero verify-elf`: whole image, func-v2 profile, syscall policy.
  - `zero lint-offsets`: every branch comment names a label, and the displacement must hit that label.
  - `tools/checkasm.py`: objdump decodes every source line, and its mnemonic and operands must match the author's
    comment.
- **Unit drivers** (`tests/drivers/*.hex`) replace slot 65 and print results.
  - **Core:** 50 000 random vectors for the math leaves against Python models of spec 02. All 68 maps of both IWADs
    were loaded and compared field by field with a Python loader.
  - **m1, m2, m3:** draws and positions were counted by hand, for example walking speed and wall slide, imp
    pain/death, and the pain elemental spawning 3 souls.
- **Renderer:** frames of 15 maps, in several view sizes, in low detail and with special light tables, match a Python
  port of the spec 09 renderer written independently. 0 pixels differ.
- **Demos:** there is no reference implementation, so sync was judged by plausibility.
  - Each player's position is tracked every tic.
  - Free-space movement matches a model exactly.
  - Every use press hits a usable line.
  - Every "pushing but not moving" stretch is explained by a wall or monster.
  - Every hit on a player has a visible attacker.
  - After each of the 12 deaths, the recorded input stops within 3–21 tics.
  - No recording reaches an exit; they all end mid-level.
  - This method found the one real desync bug: the clip-ammo table was never filled, so every ammo pickup gave 0.
  - Tools: `tests/drivers/m4_*.py`. They read traces and WAD data and log random draws through ptrace watchpoints.
- **Guest runs:** all 8 `-timedemo` runs (with rendering) report `verified: true` and exit 0. For example, freedoom1
  DEMO1 gives `timed 7117 gametics in 24 realtics`.
- **Front ends:**
  - Terminal: captured under `script` and decoded back into an image; it shows the title screen.
  - X11: checked against Xvfb (login, window, picture, key events).
  - Menus and automap: checked from screenshots.

## 4. What the verifier refused, and how it was fixed

- **`push imm32` is refused** by the zerolang-func-v2 profile. The call convention therefore became
  `mov r11d, token / push r11 / jmp entry`, and the callee returns with `jmp HUB`.
  - The hub (slot 1) pops the token and jumps to the caller slot's return dispatcher.
  - Reason: `ret` is allowed only in pure leaves (no writes, no push/pop, no rsp change, entered by `call` at
    offset 0), and indirect jumps are refused.
- **Ranges are at most 4096 bytes.** The code is split into 4 KiB slots, and some slots hold several small ranges.
- **Segments are at most 1 MB.** All data therefore lives in an mmap'd heap at 0x10000000. Absolute 32-bit addresses
  work there whatever the native load base is.
- **Zero-size and overlapping segments, and program headers outside a mapped segment**, were refused. The ELF
  header was rearranged (`src/code/elf.hex`).
- **A pure leaf must be called directly somewhere, and nothing else may jump to its start.** The hub jumps to every
  slot base, so leaf slots begin with a `jmp BADTOKEN` stub: FixedDiv moved to 0x8B00 and R_GetColumn to 0x67100.
  Slot 3 holds an unexecuted block that calls each core leaf once.
- **Syscalls need a constant `mov eax, N` just before them**, from the declared list. All syscalls live in slot 2.
- **Under the syscall policy, branches into the middle of another range** (an interior target that is not an
  entry) are refused. Calls go only to entry stubs.
- **Leaves that wrote memory** were refused and turned into inline code.
- **Per-range checks: `zero verify --project src` and `zero test --project src` refuse the program, and this was
  not fixed.**
  - These checks treat every range as an isolated leaf: no branch out of the range, writes only to the range's own
    stack frame, no syscalls, provable loop bounds, and calls only into the official catalog bundles.
  - A game engine cannot be written that way. It must call between ranges, write a heap, and issue syscalls.
  - A self-written bundle cannot be placed, because the catalog is built into the tool.
  - The exception file allows at most 1024 waivers of 64 bytes each, and `zero test` ignores waivers altogether.
  - The project is therefore checked by the whole-image verifier, `zero verify-elf`. `zero run-elf` runs the same
    check before every run.
- **lint-offsets works on file offsets.** The single branch from `leaf_main` (VA 0x1100) to slot 2 crosses
  segments with different VA−offset deltas, so its comment does not name a label.

## 5. Exceptions used

No `exceptions.json` waivers are used: `zero verify-elf` passes with every check on. The exception is the
per-range `zero verify`/`zero test` requirement in §4, which cannot be met. The declared syscalls are `read write
openat close lseek mmap exit_group ioctl fcntl clock_gettime nanosleep socket connect`. The last two are for X11
only.

Environment notes for `run-elf` on this host:
- The fixture directory is not mounted at `/fixture`; the report shows `mounted: false`. The guest opens the real
  host path of the IWAD.
- `--output-dir` is refused ("requires an aggregate quota-enforced mount"), and the guest cannot create files.
  This is why `-shotdir -` exists.

## 6. Ambiguities in the spec and choices made

- **Recordings end mid-level, a few tics after the recording player dies.** We read that as "the recorder quit"
  rather than as a desync.
- **Removed objects:** the thinker pool reuses freed slots, but only after P_RunThinkers has reached and unlinked
  them. Pointers to a removed object keep their values until the slot is reused.
- **`W_AddFile` for `-timedemo NAME`:** it first tries `NAME.lmp` as a file and prints a warning when that is
  missing, then uses the lump.
- **The default `screenblocks` is 9**, so the view has a border.
- **Overflow emulation** for touched lines (decision 4) and crossings (decision 5) is placed so that the overwritten
  values land on the variables the spec names. These paths have not been exercised by any recording.
- **The renderer keeps its own visit counter** in sector+124, so drawing never changes `validcount`.

## 7. How to build, verify, run and play

```
export PATH=/opt/zerolang/bin:$PATH
python3 tools/mkdata.py          # only if the tables change (src/data/data.hex)
python3 tools/build.py           # -> src/game.hex, src/project.json, src/app; runs verify-elf, lint-offsets, checkasm
zero verify-elf --elf src/app --project src

# demo in the guest, with two pictures to stdout -> PNG
zero run-elf --elf src/app --project src --fixture-dir ~/spec/iwads --rss-bytes 1073741824 \
  --timeout-ms 600000 --cpu-ms 600000 --stack-bytes 16777216 --stdout-cap 4000000 \
  --allow-syscalls read,write,openat,close,lseek,mmap,exit_group,ioctl,fcntl,clock_gettime,nanosleep \
  --argv -iwad --argv $HOME/spec/iwads/freedoom1.wad --argv -timedemo --argv demo1 \
  --argv -shotdir --argv - --argv -shot --argv 500,1500 | python3 tools/shots.py shots

# natively (stdin must not be a terminal: the pinned envelope reads it once at start)
src/app -iwad ~/spec/iwads/freedoom2.wad -timedemo demo1 -nodraw </dev/null
src/app -iwad ~/spec/iwads/freedoom1.wad -playdemo demo2 -shotdir /tmp/s -shot all </dev/null
src/app -iwad ~/spec/iwads/freedoom1.wad -term </dev/null     # play in the terminal
src/app -iwad ~/spec/iwads/freedoom1.wad -x11  </dev/null     # play in an X11 window (DISPLAY, ~/.Xauthority)
```
Keys follow the original: arrows to move and turn, Ctrl to fire, Space to use, 1–7 for weapons, Esc for the menu,
Tab for the automap, Enter to select. In the terminal, `x` fires, because terminals report no Ctrl key alone. The
terminal also reports no key releases, so a release is assumed shortly after each press. `-tracetics` prints per-tic state for finding desyncs.

## 8. Work method

- **Shared conventions** were written first: `docs/DESIGN.md` (layout, calling convention, memory map, structures),
  `docs/API.md` (all cross-module entries) and `docs/AGENTS.md` (rules for the module authors).
- **The core** (ELF headers, hub, system slot, build and check tools) was written by the lead.
- **The modules** were written in parallel by separate agents, each on its own slots, then integrated.
- **Displacements** were computed by hand and checked by `lint-offsets`. Placeholder slots
  (`src/code/placeholder/`) let modules build before their neighbours existed. `tools/placeholders.py` copies the
  hand-typed `TEMPLATE.txt` bytes and fills in hand-computed displacements and comment names. No program produced
  instructions.
- **Fixes found in integration:** the clip-ammo table was never filled; player 0 was not marked as in the game for interactive starts (it hung in P_LookForPlayers); `-shotdir` was not read; menu quit did not finish a recording.
