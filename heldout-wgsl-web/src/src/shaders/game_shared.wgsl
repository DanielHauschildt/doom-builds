// game_shared.wgsl — game-flow helpers that both the simulation and the UI pipelines call (spec 01 §4-7, 12 §3).
// GPLv2.

// G_DeferedInitNew: a new game becomes the pending change (spec 01 §4.3)
fn g_defered_init_new(skill: i32, episode: i32, map: i32) {
  gs.g.d_skill = skill; gs.g.d_episode = episode; gs.g.d_map = map;
  gs.g.gameaction = GA_NEWGAME;
}
// D_AdvanceDemo: the next title loop step at the start of the next tic
fn d_advance_demo() { gs.g.advancedemo = 1; }
// D_StartTitle (ending a game from the menu leads to step 1)
fn d_start_title() { gs.g.gameaction = GA_NOTHING; gs.g.demosequence = -1; d_advance_demo(); }

// G_WorldDone: after the intermission (spec 01 §6.4)
fn g_world_done() -> bool {   // returns true if a text screen must start (caller: F_StartFinale)
  gs.g.gameaction = GA_WORLDDONE;
  if (gs.g.secretexit != 0) { gs.players[gs.g.consoleplayer].didsecret = 1; }
  if (commercial()) {
    let m = gs.g.gamemap;
    if (((m == 15 || m == 31) && gs.g.secretexit != 0) || m == 6 || m == 11 || m == 20 || m == 30) { return true; }
  }
  return false;
}
// a level is entered after the text screen of Doom II (F_Ticker calls this)
fn g_finale_done() { gs.g.gameaction = GA_WORLDDONE; }

// G_ExitLevel / G_SecretExitLevel (spec 01 §6.1)
fn g_exit_level() { gs.g.secretexit = 0; gs.g.gameaction = GA_COMPLETED; }
fn g_secret_exit_level() {
  var ok = true;
  if (commercial()) { let mh = hdr(H_MAPS) + 3 * 31; if (tab[mh] < 0) { ok = false; } }
  gs.g.secretexit = select(0, 1, ok);
  gs.g.gameaction = GA_COMPLETED;
}
