# Architecture and work split

The spec is in `~/spec` (read-only): `VARIANT.md` (wins over everything), `spec/00..16`, `data/*.json` (copied to `./data`),
`TEST-INTERFACE.md`, IWADs in `~/spec/iwads/freedoom1.wad` / `freedoom2.wad`. No serde/json crate: use `src/json.rs`.
Crates: only `sdl2 0.37` (vendored, offline). **Only `src/platform*` may use SDL.** Game (`src/game`) must not depend on render/ui/sound.

## Shared modules (integrator owns; small additions OK, say so in your report)
- `fixed.rs`  fixed_mul/fixed_div, angle tables (`finesine`, `finecosine`, `finetangent`, `tantoangle`), `point_to_angle2`,
  `approx_distance`, `Rng` (game `p_random`, display `m_random`).
- `info.rs`   `Info` (states, mobjinfo, weapons, sfx, sprnames, music, texts, switches, anims), flag consts `MF_*`, `FF_FULLBRIGHT`.
- `defs.rs`   generated consts: `MT_*` types, `S_*` states, `SFX_*` sounds (named after labels in data/*.json).
- `action.rs` `Action` enum, one per action label of states.json.
- `wad.rs`    `Wad` (lumps, `get_num`, `check_num`, `lump`, `lump_by_name`), `fatal()`, `rd_i16/rd_u16/rd_i32`.
- `assets.rs` texture definitions/numbers, flat numbers (`flat_num_for_name`, `firstflat`), sprite lump range, `sky_flat`.
- `level.rs`  map structures + `load_level` (ch03 §2): `Level { vertexes, sectors, sides, lines, segs, subsectors, nodes, things,
  sector_lines, reject, blockmap, bmaporgx/y, bmapwidth/height, blocklinks }`, `point_in_subsector`, `DUMMY_SECTOR`.
- `video.rs`  `Video { screens[5] (320×200 palette indices), palette, playpal, colormap }`, `draw_patch`, `for_each_post`.
- `event.rs`  input reports with original key codes (`KEY_*`).
- `game/mod.rs` `World` (everything of a running level), `Mobj`, `Player`, `TicCmd`, `Thinker`, consts, sound requests.
- `game/movers.rs` mover structs. `game/tick.rs` the level tic.

## Conventions
- Objects live in `World::mobjs: Vec<Mobj>`; `MobjId` = index. A removed object keeps its slot with `removed = true`, so references
  to it still read its last values (ch04 §1.3). Slots are never reused within a level. `World::mobjs` and `thinkers` are cleared at level start.
- Turn order: `World::thinkers: Vec<Thinker>` in order of creation (objects and movers mixed). New ones are pushed at the end and run
  in the same tic. Removed movers become `Thinker::Removed` (indices are stable; sectors refer to their mover by thinker index).
- All arithmetic in game rules: i32 with wrapping (`wrapping_add` etc.), fixed-point via `fixed_mul`/`fixed_div`, angles `u32`.
- Draws: `w.p_random()` (game), `w.rng.m_random()` (display). Spread n: `w.p_spread(n)` = (first − second) << n.
- Sounds from the game: `w.start_sound(Some(id)/None, sfx)`, `w.start_sound_sector(sec, sfx)`, `w.start_sound_point(x,y,sfx)`,
  `w.stop_sound(SoundOrigin::Mobj(id))`. They push `SoundEvent`s with position snapshots; the sound system consumes them.
- Messages: `w.players[p].message = Some(text)`; texts by key: `w.info.text("pickup clip")`.
- Level exit: `w.exit_request = Some(secret)`; the game loop handles it.
- The game loop, level start (ch03 §3), recordings, saved games, dehacked, version selection, state hash, SDL: integrator.

## Owners
- A: `game/maputl.rs`, `game/map.rs`, `game/sight.rs`, `game/spec*` (ch05, ch08).
- B: `game/mobj.rs`, `game/user.rs`, `game/enemy.rs`, `game/pspr.rs`, `game/inter.rs`, `game/possess.rs` (+ new files) (ch04, ch06, ch07, VARIANT).
- C: `render/` (ch09, ch03 §4 pictures).
- D: `ui/` (ch10).
- E: `sound/` (ch11).
- Integrator: everything else.
