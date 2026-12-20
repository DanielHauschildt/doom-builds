# LUMEN engine — architecture notes for contributors

Task: `~/spec/BUILD.md` (read it first; `~/spec` is read-only). Spec chapters in `~/spec/spec/*.md`.
Everything that is engine logic is hand-written WGSL compute shaders. JavaScript (`src/web/main.js`) is glue only.

## Build and test
- Build: `cd src && node build.mjs` → writes `dist/` (one concatenated `.wgsl` per pipeline, plus `tables.bin`, `glue.json`, web files).
  The build substitutes named constants (`A_*` actions, `S_*` states, `MT_*` types, `SFX_*`, `MUS_*`, `MF_*` flags,
  `TXT_*` text keys and `TXTP_<patch name>` aliases, `G_<NAME>` lump-name ids from `src/shaders/names.txt`, `T_*` table offsets)
  and prepends them to every pipeline. Look at the top of any `dist/*.wgsl` to see the generated constants.
- Pipelines: every `src/shaders/pipelines*.json` is merged: `{ "name": ["file1.wgsl", ...] }`. The last file defines `fn main()`
  (`@compute`). All pipelines share one bind group layout (see `defs.wgsl`, bindings 0–7). Uniform `prm` (binding 7) has
  `mode, k, a, b`; the schedule chooses a parameter slot `s` → `mode = s & 15`, `k = s >> 4` (slots 0..63).
- Schedule: `src/web/schedule.js` builds the per-frame list `[pipeline, slot, workgroupsX, workgroupsY]`, all in ONE compute pass,
  in this order: `events` → 3× (`sim` slot 1+16k, `setup`, `sim` slot 2+16k, 8× (`simm0` … `simm6`), `uitic` slot 3+16k)
  → `sound`, `mix` (16 workgroups) → `window.UI_SCHEDULE_PRE` (`src/web/ui_schedule.js`) → `window.R_SCHEDULE`
  (`src/web/r_schedule.js`) → `window.UI_SCHEDULE_POST` → `stat` → present (render pass).
  Pipelines missing from the build are skipped.
- Test in headless Chrome (from `dist/`):
  `node /home/doombuild114/work/tools/cdp.mjs . 'index.html?autostart&test&warp=1&skill=3' --timeout 10 --snap /tmp/x.png`
  then view `/tmp/x.png` (320×200 readback of `scr.pix`). Options: `--keys "ms:Code/holdms,..."` (DOM key codes, e.g. `3000:ArrowUp/500`),
  `--shots "ms:file.png,..."`, `--eval expr`, `--wait expr`. Console output and WGSL compile errors are printed.
  `test` makes every frame 3 tics (fast, deterministic). URL options: `skill=1..5`, `warp=N`, `playdemo=1..4`, `nomonsters`, `fast`, `respawn`.
  Debug output: write ints to `io.dbg[i]` and `io.dbg_n`; read with `--eval "Array.from(window.__stats.dbg)"`.
- WGSL rules that bit us: no recursion; `target` is reserved; mixing `<<` and `>>` needs parentheses; every loop must be bounded;
  no single dispatch may run long (≪ 2 s on weak GPUs). Keep each pipeline of moderate size (compile time).

## Memory (see `src/shaders/defs.wgsl`)
- `wad` (binding 0, read): WAD bytes + composite-texture pool. Read with `wbyte/wu16/ws16/ws32(byteaddr)`.
- `tab` (binding 1): tables (`T_STATES`, `T_MOBJINFO`, sine/tangent, …) and a runtime header `hdr(H_*)` with decoded lumps:
  textures (`H_TEXTURES`: width, height, widthmask, coltable → per column (byte addr of post data, iscomposite)), flats (`H_FLATS`),
  sprites (`H_SPRITES`), lumps (`H_LUMPS`), `H_COLORMAP`, `H_PLAYPAL`, `H_SKYFLAT`, named lumps `gname_lump(G_*)`, texts
  (`text_len/text_char`), etc. Read `main.js buildTables()` for exact formats.
- `gs` (binding 2): the whole game state `GS`: `g: Game`, `players[4]`, `snd`, `ui: UiState` (ui_defs.wgsl), `rp: RPersist` (r_defs.wgsl),
  thinkers, `mobjs[]`, `movers[]`, `sectors[]`, `lines[]`, `sides[]`, `texturetranslation[]`, `flattranslation[]`.
- `lvl` (binding 3): static level geometry: vertexes, segs, subsectors, nodes, blockmap, reject.
- `scr` (binding 4): `pix[64000]` = the 320×200 picture (palette indices, never cleared), `old/disp` (melt), `bg` (status bar
  background), `palette` (0..13, PLAYPAL number shown), `showdisp` (present shows `disp` instead of `pix`), `gamma`.
- `rs` (binding 5): renderer scratch (`RScratch`, ~24 MB).
- `io` (binding 6): JS ⇄ GPU (input reports, audio, quit/error, debug).

## Ownership
- Simulation, level setup, game flow, commands, cheats, sound: `defs.wgsl`, `sim_*.wgsl`, `setup.wgsl`, `game_shared.wgsl`,
  `events.wgsl`, `sound.wgsl`, `pipelines.json`, `schedule.js`, `main.js` (lead).
- Renderer (spec 09 §1–13: 3D view of the display player incl. weapon sprites, fuzz, colormaps): `r_*.wgsl`, `r_defs.wgsl`,
  `pipelines_r.json`, `web/r_schedule.js`.
- UI (spec 10 all, spec 09 §2 view size and §14 border + melt, D_Display order): `ui_*.wgsl` (incl. `ui_defs.wgsl`, replacing
  `ui_stub.wgsl` and `ui_tic_stub.wgsl`), `pipelines_ui.json`, `web/ui_schedule.js`. The UI may edit the `events` entry of
  `pipelines.json` only to replace `ui_stub.wgsl` by its own input/menu files.
- Shared fields that must keep their meaning: the first block of `UiState` (`menuactive, automapactive, screenblocks, detail, view_on,
  view_x/y/w/h, mouse_sens, usegamma, showmessages, wipe`).

## Interfaces
- Tic part C (`uitic`, mode 3, slot 3+16k, runs once per tic k < `gs.g.ntics`, owned by UI): handles requests set by the simulation
  (`gs.g.req_ststart` ST_Start, `req_hustart` HU_Start, `req_amstop` AM_Stop, `req_wistart` WI_Start, `req_fstart` F_StartFinale,
  `req_wipe` force a melt at the next picture (level start), `req_music`), then: level → ST_Ticker, AM_Ticker, HU_Ticker;
  intermission → WI_Ticker (calls `g_world_done()`, and if it returns true starts the Doom II text finale); finale → F_Ticker
  (`g_finale_done()` to continue after a Doom II text screen). Finally `gs.g.gametic += 1` and `io.gametic = gs.g.gametic`.
  Commands for buttons in intermission/finale: `gs.players[i].cmd_buttons`.
- Input (events pipeline, once per time step): the UI provides `m_responder(ev: vec4<i32>) -> bool`, `m_ticker()`,
  `m_start_control_panel()`, `hu_responder(ev) -> bool`, `am_responder(ev) -> bool`, `f_responder(ev) -> bool`,
  `hu_dequeue_chat_char() -> i32`. Event = (type 0 down/1 up/2 mouse/3 joy, key code, ...); key codes are the original ones
  (letters lowercase ASCII, arrows 0xac–0xaf, Esc 27, Enter 13, F1.. = 0xbb.., etc., see `main.js KEYS`).
- Game actions callable from the UI (game_shared.wgsl / sim): `g_defered_init_new(skill, episode, map)`, `d_start_title()`,
  `g_world_done()`, `g_finale_done()`. Quitting: set `io.quit = 1`.
- Sounds: `s_start(origin, sfx)` (origin −1 = no place, i.e. UI sounds) queues a start; the queue is processed in order by
  `snd_flush()` which draws display random numbers. Call `snd_flush()` before every `m_random()` in UI code and at the end of
  each UI tic, so the order of draws matches the original.
- Picture: the renderer draws the display player's view (`gs.g.displayplayer`) into `scr.pix` inside the view window
  (`gs.ui.view_x/y/w/h`, `gs.ui.detail`) only when `gs.ui.view_on == 1` (set by the UI pre pipeline per spec 10 §0.4 / 09 §13).
  Sky: `gs.g.skytexture`. Animated textures/flats: `gs.texturetranslation/flattranslation`. Player light: `players[].extralight,
  fixedcolormap`. Weapon: `players[].psp[]` (state −1 = empty).

## Simulation machine (sim_machine.wgsl, sim_g0..g6.wgsl)
WGSL has no recursion and a single shader holding the whole simulation is too large to compile (SwiftShader inlines every call;
55k inlined lines crashed the GPU process). The P_Ticker part of a tic therefore runs on a small stack machine kept in storage
(`gs.m`: frames `f[]`, resume points `pc[]`, locals `l[]`, `sp`, return value `rv`).
- A machine function is a WGSL function `m_xxx()` with a `switch (gs.m.pc[gs.m.sp])` on its resume point. It reads its locals
  with `L(i)` / `SL(i, v)`, calls another machine function with `call(F_X, resume_pc, a, b, c, d)` and `return`, finishes with
  `ret(v)` (the caller reads `gs.m.rv`) or replaces itself with `tail(F_X)`. Ids are in `sim_machine.wgsl` (`F_A_BASE + action`
  for mobj actions).
- `machine_run()` executes up to 20000 steps per dispatch. Each pipeline `simmK` only knows the functions listed in its
  `sim_gK.wgsl` `dispatch()`; when the top frame belongs to another group, the dispatch ends and the next group pipeline continues.
  Groups are chosen so the common chains (mobj think → move → check position, chase → walk → move, weapon → aim → line attack)
  stay inside one group. Add a new function to every group that calls it frequently.
- Tic phases (`gs.m.tphase`, `gs.m.tdone`): `sim` mode 1 runs the first part of the tic (input, demo, game actions) → phase 1;
  `setup` loads a level if requested; `sim` mode 2 starts `F_TICBODY` (reborns, P_Ticker, sound flush) → phase 2; the machine
  runs for as many group rounds and pictures as it needs; `uitic` finishes the tic (phase 0, `tdone++`) once the stack is empty.
  So a slow tic never breaks the order; it just continues in the next picture.
