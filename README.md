# doom-spec: rebuild DOOM from a spec

This repository is a complete behavioral specification of the DOOM engine. An agent or a
person can use it to write a **demo-exact** reimplementation in any language **without
looking at the original source**. The result loads a user-supplied IWAD: the free
[Freedoom](https://freedoom.github.io) IWADs, or an original `DOOM.WAD`/`DOOM2.WAD`.

"Exact" is measurable: every implementation writes a hash of the full game state after
every tic (`spec/14`). Those hashes are compared with hashes from a reference port that
is known to be exact. That reference is Chocolate Doom plus the same hash code, built by
`tools/reference/`.

## Contents

| Path | What |
|---|---|
| `spec/00-conventions.md` | **Start here.** Notation, integer semantics, chapter map |
| `spec/01`–`12` | The engine, subsystem by subsystem: loop, math, WAD, objects, collision, monsters, weapons, sectors, renderer, UI, sound, demos/saves |
| `spec/13-conformance.md` | Which original behavior to target, decisions, acceptance tests, **build order**, notes per target language |
| `spec/14-state-hash.md` | Per-tic state hash and the command-line interface every build must offer |
| `spec/15-iwad-dehacked.md` | The DEHACKED subset that the Freedoom IWADs need |
| `data/` | Exact tables extracted from the GPL source (states, things, trig, RNG, …) |
| `reference-hashes/` | Reference hashes for all 8 Freedoom demos (52,897 tics) |
| `tools/extract_tables.py` | Regenerates `data/` from the GPL source |
| `tools/reference/` | Builds the reference port (Chocolate Doom + state hash) |
| `tools/compare-hashes.py` | Scores a build: sync tics, first desync, which chapter to look at |
| `GOAL.md` | The full task: four builds (Rust, WAT, WGSL/wgpu, Forth), videos, benchmark, self-improving spec loop |
| `iwads/` | Not committed. Run `tools/fetch-freedoom.sh` |

## Quick start for an implementing agent

1. Read `spec/00` and `spec/13`. Then follow the build order in `spec/13.3`.
2. `tools/fetch-freedoom.sh` downloads the test IWADs.
3. After the game logic is in place, score the build:
   ```
   your-engine -iwad iwads/freedoom2.wad -playdemo DEMO1 -nodraw -statehash out.txt
   tools/compare-hashes.py reference-hashes/freedoom2-DEMO1.txt out.txt
   ```

Rule for the self-improving loop: if a desync is caused by a gap or error in the spec,
fix **the spec** and record it in `spec/CHANGELOG.md`. Don't silently patch the build.

## Status

- Spec: 16 chapters, about 13,000 lines. Data tables were extracted and checked.
- Many claims that the agents wrote from memory have been checked against Chocolate
  Doom: the overflow emulations, renderer details and sound formats (list in
  `spec/13.1`).
- Reference hashes: generated for all Freedoom demos.
- Not done yet: the `-framedump` option in the reference, the builds, the videos and the
  benchmark (see `GOAL.md`).

## License

GPLv2 (`LICENSE-GPLv2.txt`). The spec and data are derived from id Software's GPL
release of the DOOM source (linuxdoom-1.10), and the reference tooling builds on Chocolate
Doom (GPLv2). No game assets are included. Freedoom is BSD-licensed and is downloaded
separately.
