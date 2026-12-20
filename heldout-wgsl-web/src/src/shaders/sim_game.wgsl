// sim_game.wgsl — one tic of the program (spec 01 §3), pending changes (§3.2, §4, §6), title loop (§7),
// playback of recordings (spec 12 §3). Entry point of the "sim" pipeline.
// mode 1 (tic part A): title loop step, rebirth, pending changes up to a level load.
// mode 2 (tic part B): after the setup pipeline: commands, pause/save buttons, the level's tic or the title page.
// The UI pipeline (mode 3) then runs status bar/automap/messages or intermission/finale and raises the game clock.
// GPLv2.

const PARS_D2 = array<i32, 32>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
  240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30);
const PARS_D1 = array<i32, 27>(30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170,
  90, 45, 90, 150, 90, 90, 165, 30, 135);

fn sky_tex(n: i32) -> i32 { return tab[hdr(H_SKYTEX) + n - 1]; }

// G_InitNew (spec 01 §4.1)
fn g_init_new(skill0: i32, episode0: i32, map0: i32) {
  var skill = skill0; var episode = episode0; var map = map0;
  if (gs.g.paused != 0) { gs.g.paused = 0; }
  if (skill > 4) { skill = 4; }
  if (hdr(H_GAMEMODE) == 2) { if (episode == 0) { episode = 4; } }
  else { if (episode < 1) { episode = 1; } if (episode > 3) { episode = 3; } }
  if (hdr(H_GAMEMODE) == 0 && episode > 1) { episode = 1; }
  if (map < 1) { map = 1; }
  if (map > 9 && !commercial()) { map = 9; }
  gs.g.rndindex = 0; gs.g.prndindex = 0;
  if (skill == 4 || gs.g.respawnparm != 0) { gs.g.respawnmonsters = 1; } else { gs.g.respawnmonsters = 0; }
  // fast monsters (spec 01 §4.4): compares with the skill of the game before
  if (gs.g.fastparm != 0 || (skill == 4 && gs.g.gameskill != 4)) {
    for (var i = 477; i <= 489; i++) { tab[T_STATES + i * STATE_SZ + 2] = tab[T_STATES + i * STATE_SZ + 2] >> 1u; }
    tab[T_MOBJINFO + MT_BARON_SHOT * MI_SZ + MI_SPEED] = 20 * FRACUNIT;
    tab[T_MOBJINFO + MT_CACODEMON_SHOT * MI_SZ + MI_SPEED] = 20 * FRACUNIT;
    tab[T_MOBJINFO + MT_IMP_SHOT * MI_SZ + MI_SPEED] = 20 * FRACUNIT;
  } else if (skill != 4 && gs.g.gameskill == 4) {
    for (var i = 477; i <= 489; i++) { tab[T_STATES + i * STATE_SZ + 2] = tab[T_STATES + i * STATE_SZ + 2] << 1u; }
    tab[T_MOBJINFO + MT_BARON_SHOT * MI_SZ + MI_SPEED] = 15 * FRACUNIT;
    tab[T_MOBJINFO + MT_CACODEMON_SHOT * MI_SZ + MI_SPEED] = 10 * FRACUNIT;
    tab[T_MOBJINFO + MT_IMP_SHOT * MI_SZ + MI_SPEED] = 10 * FRACUNIT;
  }
  for (var i = 0; i < 4; i++) { gs.players[i].playerstate = PST_REBORN; }
  gs.g.usergame = 1; gs.g.paused = 0; gs.g.demoplayback = 0; gs.g.viewactive = 1;
  gs.g.req_amstop = 1;
  gs.g.gameepisode = episode; gs.g.gamemap = map; gs.g.gameskill = skill;
  if (commercial()) {
    gs.g.skytexture = sky_tex(3);
    if (map < 12) { gs.g.skytexture = sky_tex(1); } else if (map < 21) { gs.g.skytexture = sky_tex(2); }
  } else {
    var e = episode; if (e < 1 || e > 4) { e = 1; }
    gs.g.skytexture = sky_tex(e);
  }
  g_do_load_level();
}
fn g_do_load_level() { gs.g.levelload = 1; gs.g.gameaction = GA_NOTHING; }

fn g_do_new_game() {
  gs.g.demoplayback = 0; gs.g.netdemo = 0; gs.g.netgame = 0; gs.g.deathmatch = 0;
  gs.g.playeringame[1] = 0; gs.g.playeringame[2] = 0; gs.g.playeringame[3] = 0;
  gs.g.respawnparm = 0; gs.g.fastparm = 0; gs.g.nomonsters = 0; gs.g.consoleplayer = 0;
  gs.g.gameaction = GA_NOTHING;
  g_init_new(gs.g.d_skill, gs.g.d_episode, gs.g.d_map);
}

// G_DoPlayDemo (spec 12 §3.1)
fn g_do_play_demo() {
  gs.g.gameaction = GA_NOTHING;
  let d = gs.g.defdemo;
  let ofs = tab[hdr(H_DEMOS) + 2 * d]; let size = tab[hdr(H_DEMOS) + 2 * d + 1];
  if (ofs < 0) { fatal(110, d + 1, 0); return; }
  var p = ofs;
  let ver = wbyte(p); p++;
  if (ver != 109) { fatal(111, ver, 109); return; }
  let skill = wbyte(p); let episode = wbyte(p + 1); let map = wbyte(p + 2);
  gs.g.deathmatch = wbyte(p + 3); gs.g.respawnparm = wbyte(p + 4); gs.g.fastparm = wbyte(p + 5); gs.g.nomonsters = wbyte(p + 6);
  gs.g.consoleplayer = wbyte(p + 7);
  for (var i = 0; i < 4; i++) { gs.g.playeringame[i] = wbyte(p + 8 + i); }
  p += 12;
  if (gs.g.playeringame[1] != 0) { gs.g.netgame = 1; gs.g.netdemo = 1; }
  gs.g.demo_pos = p; gs.g.demo_end = ofs + size;
  g_init_new(skill, episode, map);
  gs.g.usergame = 0; gs.g.demoplayback = 1;
}

// G_CheckDemoStatus at the end of a recording (spec 12 §3.3)
fn g_check_demo_status() {
  if (gs.g.demoplayback != 0) {
    if (gs.g.singledemo != 0) { io.quit = 1; }
    gs.g.demoplayback = 0; gs.g.netdemo = 0; gs.g.netgame = 0; gs.g.deathmatch = 0;
    gs.g.playeringame[1] = 0; gs.g.playeringame[2] = 0; gs.g.playeringame[3] = 0;
    gs.g.respawnparm = 0; gs.g.fastparm = 0; gs.g.nomonsters = 0; gs.g.consoleplayer = 0;
    d_advance_demo();
  }
}

// D_DoAdvanceDemo (spec 01 §7)
fn d_do_advance_demo() {
  gs.players[gs.g.consoleplayer].playerstate = PST_LIVE;
  gs.g.advancedemo = 0; gs.g.usergame = 0; gs.g.paused = 0; gs.g.gameaction = GA_NOTHING;
  if (hdr(H_GAMEMODE) == 2) { gs.g.demosequence = (gs.g.demosequence + 1) % 7; }
  else { gs.g.demosequence = (gs.g.demosequence + 1) % 6; }
  switch (gs.g.demosequence) {
    case 0: {
      if (commercial()) { gs.g.pagetic = 35 * 11; gs.g.req_music = MUS_DM2TTL; } else { gs.g.pagetic = 170; gs.g.req_music = MUS_INTRO; }
      gs.g.gamestate = GS_DEMOSCREEN; gs.g.pagename = G_TITLEPIC;
    }
    case 1: { gs.g.defdemo = 0; gs.g.gameaction = GA_PLAYDEMO; }
    case 2: { gs.g.pagetic = 200; gs.g.gamestate = GS_DEMOSCREEN; gs.g.pagename = G_CREDIT; }
    case 3: { gs.g.defdemo = 1; gs.g.gameaction = GA_PLAYDEMO; }
    case 4: {
      gs.g.gamestate = GS_DEMOSCREEN;
      if (commercial()) { gs.g.pagetic = 35 * 11; gs.g.pagename = G_TITLEPIC; gs.g.req_music = MUS_DM2TTL; }
      else { gs.g.pagetic = 200; if (hdr(H_GAMEMODE) == 2) { gs.g.pagename = G_CREDIT; } else { gs.g.pagename = G_HELP2; } }
    }
    case 5: { gs.g.defdemo = 2; gs.g.gameaction = GA_PLAYDEMO; }
    default: { gs.g.defdemo = 3; gs.g.gameaction = GA_PLAYDEMO; }
  }
}

// G_PlayerFinishLevel
fn g_player_finish_level(p: i32) {
  for (var i = 0; i < 6; i++) { gs.players[p].powers[i] = 0; gs.players[p].cards[i] = 0; }
  let mo = gs.players[p].mo;
  if (mo >= 0) { gs.mobjs[mo].flags &= ~MF_SHADOWED; }
  gs.players[p].extralight = 0; gs.players[p].fixedcolormap = 0; gs.players[p].damagecount = 0; gs.players[p].bonuscount = 0;
}

// G_DoCompleted (spec 01 §6.2)
fn g_do_completed() {
  gs.g.gameaction = GA_NOTHING;
  for (var i = 0; i < 4; i++) { if (gs.g.playeringame[i] != 0) { g_player_finish_level(i); } }
  gs.g.req_amstop = 1;
  if (!commercial()) {
    if (gs.g.gamemap == 8) { gs.g.gameaction = GA_VICTORY; return; }
    if (gs.g.gamemap == 9) { for (var i = 0; i < 4; i++) { gs.players[i].didsecret = 1; } }
  }
  gs.g.wm_didsecret = gs.players[gs.g.consoleplayer].didsecret;
  gs.g.wm_epsd = gs.g.gameepisode - 1;
  gs.g.wm_last = gs.g.gamemap - 1;
  if (commercial()) {
    if (gs.g.secretexit != 0) {
      if (gs.g.gamemap == 15) { gs.g.wm_next = 30; } else if (gs.g.gamemap == 31) { gs.g.wm_next = 31; }
    } else {
      if (gs.g.gamemap == 31 || gs.g.gamemap == 32) { gs.g.wm_next = 15; } else { gs.g.wm_next = gs.g.gamemap; }
    }
  } else {
    if (gs.g.secretexit != 0) { gs.g.wm_next = 8; }
    else if (gs.g.gamemap == 9) {
      switch (gs.g.gameepisode) { case 1: { gs.g.wm_next = 3; } case 2: { gs.g.wm_next = 5; } case 3: { gs.g.wm_next = 6; } case 4: { gs.g.wm_next = 2; } default: {} }
    } else { gs.g.wm_next = gs.g.gamemap; }
  }
  gs.g.wm_maxkills = gs.g.totalkills; gs.g.wm_maxitems = gs.g.totalitems; gs.g.wm_maxsecret = gs.g.totalsecret;
  gs.g.wm_maxfrags = 0;
  if (commercial()) {
    let m = gs.g.gamemap;
    if (m >= 1 && m <= 32) { gs.g.wm_partime = 35 * PARS_D2[m - 1]; } else { gs.g.wm_partime = -168538955; }
  } else {
    let e = gs.g.gameepisode; let m = gs.g.gamemap;
    if (e >= 1 && e <= 3 && m >= 1 && m <= 9) { gs.g.wm_partime = 35 * PARS_D1[(e - 1) * 9 + m - 1]; }
    else if (e == 4 && m >= 1 && m <= 9) { gs.g.wm_partime = 35 * PARS_D2[m]; }   // reads on into the Doom II table
    else { gs.g.wm_partime = 0; }
  }
  gs.g.wm_pnum = gs.g.consoleplayer;
  for (var i = 0; i < 4; i++) {
    gs.g.wm_in[i] = gs.g.playeringame[i];
    gs.g.wm_skills[i] = gs.players[i].killcount; gs.g.wm_sitems[i] = gs.players[i].itemcount;
    gs.g.wm_ssecret[i] = gs.players[i].secretcount; gs.g.wm_stime[i] = gs.g.leveltime;
    for (var k = 0; k < 4; k++) { gs.g.wm_frags[i * 4 + k] = gs.players[i].frags[k]; }
  }
  gs.g.gamestate = GS_INTERMISSION; gs.g.viewactive = 0;
  gs.g.req_wistart = 1;
}

// G_DoWorldDone (spec 01 §6.4)
fn g_do_world_done() {
  gs.g.gamestate = GS_LEVEL;
  gs.g.gamemap = gs.g.wm_next + 1;
  g_do_load_level();
  gs.g.viewactive = 1;
}

// startup (spec 01 §1.1 step 5), from the options in io.args
fn d_startup() {
  gs.g.startup_done = 1;
  for (var i = 0; i < MAXTEXTURES; i++) { gs.texturetranslation[i] = i; }
  for (var i = 0; i < MAXFLATS; i++) { gs.flattranslation[i] = i; }
  gs.snd.sfxvolume = 8; gs.snd.musicvolume = 8; gs.snd.numchannels = 8;
  ui_defaults();
  gs.g.demosequence = -1;
  gs.g.consoleplayer = 0; gs.g.playeringame[0] = 1;
  gs.g.gameskill = 0;
  let skill = io.args[0]; let warp = io.args[1]; let demo = io.args[2];
  gs.g.timingdemo = io.args[3]; gs.g.nomonsters = io.args[4]; gs.g.fastparm = io.args[5]; gs.g.respawnparm = io.args[6];
  if (demo > 0) { gs.g.singledemo = 1; gs.g.defdemo = demo - 1; gs.g.gameaction = GA_PLAYDEMO; return; }
  if (skill >= 0 || warp >= 0) {
    var sk = 2; if (skill >= 0) { sk = skill - 1; }
    var mp = 1; if (warp >= 0) { mp = warp; }
    var ep = 1;
    if (!commercial() && warp >= 10) { ep = warp / 10; mp = warp % 10; }
    g_init_new(sk, ep, mp);
    return;
  }
  d_start_title();
}

// G_DoReborn (spec 01 §5.1), single player only here; network rebirth is in the simulation
fn g_do_reborn_single() { gs.g.gameaction = GA_LOADLEVEL; }

fn pending_changes() {
  for (var guard = 0; guard < 8; guard++) {
    if (gs.g.gameaction == GA_NOTHING || gs.g.levelload != 0 || gs.g.error != 0) { return; }
    switch (gs.g.gameaction) {
      case 1: { g_do_load_level(); }               // GA_LOADLEVEL
      case 2: { g_do_new_game(); }                 // GA_NEWGAME
      case 5: { g_do_play_demo(); }                // GA_PLAYDEMO
      case 6: { g_do_completed(); }                // GA_COMPLETED
      case 7: { gs.g.gameaction = GA_NOTHING; gs.g.gamestate = GS_FINALE; gs.g.req_fstart = 1; } // GA_VICTORY
      case 8: { g_do_world_done(); }               // GA_WORLDDONE
      case 9: { gs.g.gameaction = GA_NOTHING; gs.players[gs.g.consoleplayer].message = MSG_SCREENSHOT; }
      default: { gs.g.gameaction = GA_NOTHING; }   // load/save games are not available in this build
    }
  }
}

fn tic_part_a() {
  // 2. title loop step
  if (gs.g.advancedemo != 0) { d_do_advance_demo(); }
  // 3. rebirth
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] != 0 && gs.players[i].playerstate == PST_REBORN) {
      if (gs.g.netgame == 0) { g_do_reborn_single(); } else { gs.g.reborn_req |= (1 << u32(i)); }
    }
  }
  // 4. pending changes
  pending_changes();
}

fn read_demo_cmd(p: i32) -> bool {
  let pos = gs.g.demo_pos;
  if (pos >= gs.g.demo_end || wbyte(pos) == 0x80) { g_check_demo_status(); return false; }
  gs.players[p].cmd_forward = (wbyte(pos) << 24u) >> 24u;
  gs.players[p].cmd_side = (wbyte(pos + 1) << 24u) >> 24u;
  gs.players[p].cmd_angle = ((wbyte(pos + 2) << 8u) << 16u) >> 16u;
  gs.players[p].cmd_buttons = wbyte(pos + 3);
  gs.g.demo_pos = pos + 4;
  return true;
}

var<private> run_ticker: bool;
fn tic_part_b() {
  // 5. commands
  let buf = gs.g.gametic & 15;
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] == 0) { continue; }
    if (i == gs.g.consoleplayer) {
      let c = gs.g.localcmds[buf];
      gs.players[i].cmd_forward = c.x; gs.players[i].cmd_side = c.y; gs.players[i].cmd_angle = c.z;
      gs.players[i].cmd_buttons = c.w & 255; gs.players[i].cmd_chat = (c.w >> 8u) & 255;
    }
    if (gs.g.demoplayback != 0) { read_demo_cmd(i); }
    // turbo warning (spec 01 §3.3)
    if (gs.players[i].cmd_forward > 50) { gs.players[i].turbo_mark = 1; }
    if ((gs.g.gametic & 31) == 0 && ((gs.g.gametic >> 5u) & 3) == i && gs.players[i].turbo_mark != 0) {
      gs.players[gs.g.consoleplayer].message = MSG_TURBO; gs.players[gs.g.consoleplayer].msgarg[0] = i;
      gs.players[i].turbo_mark = 0;
    }
  }
  // 6. pause and save buttons
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] == 0) { continue; }
    let b = gs.players[i].cmd_buttons;
    if ((b & BT_SPECIAL) != 0) {
      if ((b & 3) == BTS_PAUSE) { gs.g.paused ^= 1; }
      else if ((b & 3) == BTS_SAVEGAME) { gs.g.savegameslot = (b & BTS_SAVEMASK) >> 2u; gs.g.gameaction = GA_SAVEGAME; }
    }
  }
  // 7. phase work of the level and the title page (the UI pipeline does the rest)
  if (gs.g.gamestate == GS_LEVEL) { run_ticker = true; }
  else if (gs.g.gamestate == GS_DEMOSCREEN) { gs.g.pagetic -= 1; if (gs.g.pagetic < 0) { d_advance_demo(); } }
}

