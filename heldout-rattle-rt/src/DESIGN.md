# Design and working rules (for everyone writing code here)

Task: a Freedoom engine in plain Rattle (`.rt` only, no Rust dialect, no `.rs`), from the spec in `~/spec` (read-only):
`~/spec/spec/*.md` (chapters), `~/spec/data/*.json` (tables), `~/spec/iwads/freedoom{1,2}.wad`. The engine's name is
**Rattle Doom-engine "Rattlebones"** (never call it DOOM in user-visible text).

## Crates (each is a Bazel package `src/NAME` with `src/`, `proofs/`, `specs/`, `BUILD.bazel`)

| Crate | Depends on | Contents | Owner |
|---|---|---|---|
| `fixed` | std | fixed-point math, angle tables, distance, random sequences (spec 02) | fixed agent |
| `info` | std | generated tables (`tools/gen_info.py`): states, things, weapons, sounds, music, sprites, texts, anims, switches, gamma, flags | lead |
| `sound` | fixed, info | sound channels, volume/direction, music state (spec 11). Knows nothing of `World`; the game hands in positions | sound agent |
| `game` | fixed, info, sound | play simulation: WAD, map loading, objects, movement, monsters, weapons, sectors, patches, saved games | lead + agents A, B |
| `render` | game … | 3D picture (spec 09) into an 8-bit framebuffer, and the view border (09 §14.1) | render agent |
| `ui` | game … (not render) | status bar, HUD/messages, automap, menus, intermission, finale, melt, cheats (spec 10, 01 §9) | ui agent |
| `engine` | all above | game loop (spec 01), commands, demos (spec 12), title loop, versions (16) | lead |
| `headless` | all | proved binary: `-timedemo`, `-playdemo`, `-nodraw`, writes pictures of chosen tics | lead |
| `sdl` | all | unproved platform layer (window, keys, audio) | later |

## Building

- Fast, no proofs: `tools/build.sh headless` → `build/headless` (compiles std once, then our crates; a few seconds).
  Only crates that exist are built. For a library crate alone, any binary that depends on it builds it.
- Proved: `/opt/rattle-full/bazel --batch build //src/NAME` from the repo root. **Always `--batch`** (the server mode hangs
  here) and run Bazel with the sandbox disabled (`dangerouslyDisableSandbox: true` on the Bash tool). First build in a
  fresh checkout takes ~2 minutes (library proofs), then ~10–60 s per crate.
- Docs: `/opt/rattle-full/rattle/docs/GUIDE.md`, `REFERENCE.md`, skills `/opt/rattle-full/skills/rattle/SKILL.md`,
  `/opt/rattle-full/skills/antt/SKILL.md`. Library sources: `/opt/rattle-full/rattle/library/*/src`.

## Coding rules (so that proofs are cheap)

Each crate must finally build as a proved Bazel target with **no `proved = False`, no `unproved` modules, no axioms**.
Rattle checks no overflow or index at run time; every operator is a proof obligation. The default tactic (`auto`,
in `proofs/Lib.antt`) discharges most simple goals. So write code that is obviously safe:

- **Game arithmetic wraps** (spec 00 §2): use `wrapping_add/sub/mul/neg/abs/shl`, `wrapping_div` (and check the
  divisor ≠ 0 first), `fixed::fixed_mul`, `fixed::fixed_div`. `>>` by a constant on i32 is fine (arithmetic shift =
  rounding down). Plain `+`,`-`,`*` only where the bound is obvious from a nearby `if`/loop condition (e.g. `i += 1`
  in `while i < v.len()`).
- **Indexing**: `v[i]` only when `i < v.len()` is checked right there (loop condition or `if`). Otherwise use
  `v.get(i)` / `get_mut(i)` with a fallback, or the `World` accessors (`w.mo(id)`, `w.mo_mut(id)`, `w.sector(i)`,
  `w.line(i)`, `w.side(i)`, `w.vertex(i)`, `w.state(i)`, `w.mobjinfo(k)`, `w.player(p)`) which panic on a bad number.
  Fixed-size arrays with constant indices are fine.
- **Casts**: `as` must provably fit. Widening (`i32 as i64`, `u8 as usize`, `u16 as u32`) is fine. For i32→u32 use
  `cast_unsigned()`, u32→i32 `cast_signed()`. For i64→i32 truncation use `fixed::low32`. For i32→usize use
  `game::wad::uidx` (negative→0) or check `x >= 0` first. `x as u8` only after masking (`(x & 255) as u8`).
- No floats in game logic. No iterator chains with closures over `&mut`; plain `while`/`for` loops. Avoid `dyn`, `Cell`,
  `Rc`. Function pointers `fn(&mut World, u32) -> bool` work. Types need `#[derive(Drop)]` (or `Copy`) to be dropped.
- Don't write contracts (`requires`/`ensures`) except where asked; panics are allowed (a panic = fatal error).
  Keep functions small-ish; a crate should stay under a few thousand lines (split modules into files).
- `println!`/`eprintln!` only in the binaries (they need `#[unconfined]`). Library code returns `Result<_, String>` for
  fatal errors or panics.

## The game state

`src/game/src/world.rt`: one `World` holds everything of the running game (options, map, objects, movers, players,
random sequences, results of chapter 05 §0.2). Objects live in `w.mobjs` (never reused: a removed object keeps its last
values, spec 04 §1.3; `removed: bool`). References are `u32` numbers, `NONE = u32::MAX`. Movers live in their own
lists (`w.doors`, `w.floors`, …) and are marked `removed`. `w.thinkers` is the order of turns (`Thinker::Mobj(n)`,
`Thinker::Door(n)`, …); new entries are appended. Sectors' object lists and block lists are intrusive lists through
`Mobj::{snext,sprev,bnext,bprev}` (newest first, as in the original). `BOGUS_SECTOR` is the made-up back sector of a
wall piece (spec 03 §2.5); `w.sector(BOGUS_SECTOR)` returns it.

Names follow the original engine's (snake_case): `p_spawn_mobj`, `p_try_move`, `t_move_plane`, `a_chase` …
Module map in `src/game/src/lib.rt`; the stub files list the functions that one agent provides to the other.

Agents only edit the files they own. The shared files `world.rt` and `World::new` have marked sections, one per agent,
for new fields; add fields only there. Commit on your own branch/worktree; the lead merges.

## Proof work (second phase)

Read `/opt/rattle-full/skills/rattle/SKILL.md` (and `/opt/rattle-full/rattle/docs/REFERENCE.md` sections on
contracts) before writing contracts. Fast iteration: `/opt/rattle-full/bazel --batch run //src/CRATE:CRATE.dev`
(add `-- --only PREFIX` to look at some functions; filter with `grep -E '^error|^    goal'`); final check:
`/opt/rattle-full/bazel --batch build //src/CRATE`. Always with the Bash sandbox disabled. Never `proved = False`,
`unproved`, axioms, or weakened contracts.

Behaviour must not change: the traces of the 8 recordings must stay byte-identical. Baseline:
`for w in 1 2; do for d in 1 2 3 4; do ./build/headless -iwad ~/spec/iwads/freedoom$w.wad -timedemo demo$d -nodraw -trace | grep -v timed; done; done | md5sum`
(after `tools/build.sh headless`) — compare before and after your work. Pictures:
`./build/headless -iwad ~/spec/iwads/freedoom2.wad -timedemo demo1 -shot 40,500,1500,2600 -shotdir DIR` must give
identical BMPs.

**Termination recipe** (checked on a scratch crate):
- Crate-wide `#![total]` in `lib.rt` (after `#![targets(..)]`); `#[partial]` only where the task allows it.
- A `while i < n` with `n` fixed: give `loop-i` (an invariant with the bounds, e.g. `now.i ≤ now.n`) and
  `loop-i-measure = λ now. now.n - now.i` in `proofs/Invariants.antt` as
  `abbrev pub F {𝓁} : F-given {𝓁, _}` / `F = record { loop-i = ..; loop-i-measure = ..; }` (copy the names that
  the `.dev` output prints; module-qualified names like `map-p_check_position`).
- Loops whose bound is hard to state (linked lists through World, lists that grow while being walked, `loop {}`
  searches): rewrite `while C { B }` as `for _step in 0..usize::MAX { if !(C) { break; } B }` (a `for` over a range
  needs no measure). This is the same behaviour as long as the loop ends before 2^64 steps. Keep `continue`
  semantics in mind. Prefer a real measure where it is easy.
- Recursion (cycles of calls): add a `depth: u32` argument to the functions of the cycle, pass `depth - 1` on each
  call along the cycle, return early (doing nothing) when it is 0, and start it at a constant `MAXDEPTH` (e.g.
  1_000_000) where the cycle is entered from outside. Sizes in Invariants.antt:
  `use Rattle.game.crate.given as given` / `abbrev pub F-size {𝓁} : given.F-size-type {𝓁}` / `F-size w a depth = depth`.
- Function pointers inside a cycle can't be proved yet: replace them by an enum of the callbacks and a `match`
  that calls them (same behaviour).
- Panics (`panic!`, `unwrap`, `expect`, `fixed::fixed_div`) are not allowed in total code: use the existing
  non-panicking variants (`maputl::fdiv`, `get`), or record a fatal error in `w.fatal: Option<String>` (the
  lead adds this field to World; the engine stops with that message after the tic) and return.
