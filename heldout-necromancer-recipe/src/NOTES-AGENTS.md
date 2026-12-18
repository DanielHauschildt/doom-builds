# Working notes for contributors

- Spec: ~/spec/spec/*.md (chapters 00–16), data: ~/spec/data/*.json, IWADs: ~/spec/iwads/freedoom{1,2}.wad. ~/spec is read-only.
- Build: `cargo build --release`. Only the `sdl2` crate may be used (vendored, offline). No other crates.
- The engine must never be called DOOM in user-visible strings (window title is "necromancer").
- All state lives in `Game` (src/game.rs). Each part owns a sub-struct (`g.ui.st`, `g.ui.hu`, `g.ui.am`, `g.ui.menu`,
  `g.ui.wi`, `g.ui.finale`, `g.ui.wipe`, `g.snd`, `g.rend`, `g.input`, `g.video`) and adds functions in `impl Game` blocks
  in its own files. Use `std::mem::take` on a sub-struct if the borrow checker demands it.
- Display random: `g.m_random()`; game random: `g.p_random()` — never mix them.
- Headless testing: `NECRO_HEADLESS=1` (no window), `NECRO_SHOTS=100,500,900` + `NECRO_SHOTDIR=out` write PNG screenshots
  of the picture shown at those game tics. Example:
  `NECRO_HEADLESS=1 NECRO_SHOTS=200,1000 ./target/release/doom-rs -iwad ~/spec/iwads/freedoom1.wad -timedemo demo1`
  (PNG files can be viewed with the Read tool). `NECRO_TRACE=1` prints level starts/deaths/exits.
  `NECRO_BASE_GAME=1` turns the variant rules off (only for checking the IWAD demos).
- Commit messages end with: `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`
