// events.wgsl — keeping time, input reports, commands and cheats (spec 01 §2, §3.5, §9).
// Entry point of the "events" pipeline (1 thread, once per frame before the tics).
// Calls into the UI code: m_responder, m_ticker, m_start_control_panel, hu_responder, am_responder, f_responder.
// GPLv2.

const EV_KEYDOWN: i32 = 0;
const EV_KEYUP: i32 = 1;
const EV_MOUSE: i32 = 2;
const EV_JOY: i32 = 3;

const KEY_RIGHT: i32 = 0xae; const KEY_LEFT: i32 = 0xac; const KEY_UP: i32 = 0xad; const KEY_DOWN: i32 = 0xaf;
const KEY_CTRL: i32 = 0x9d; const KEY_SHIFT: i32 = 0xb6; const KEY_ALT: i32 = 0xb8; const KEY_PAUSE: i32 = 0xff;
const KEY_F12: i32 = 0xd8; const KEY_ESC: i32 = 27; const KEY_ENTER: i32 = 13;
const KEY_STRAFELEFT: i32 = 44; const KEY_STRAFERIGHT: i32 = 46; const KEY_USE: i32 = 32;

fn keydown(k: i32) -> bool { return gs.g.gamekeydown[k & 255] != 0; }

// ---------------------------------------------------------------- cheats (spec 01 §9)
const CH_MUS: i32 = 0; const CH_CHOPPERS: i32 = 1; const CH_DQD: i32 = 2; const CH_KFA: i32 = 3; const CH_FA: i32 = 4;
const CH_SPISPOPD: i32 = 5; const CH_CLIP: i32 = 6; const CH_BEHOLDV: i32 = 7; const CH_BEHOLD: i32 = 13; const CH_CLEV: i32 = 14;
const CH_MYPOS: i32 = 15;

fn cheat_len(c: i32) -> i32 { return tab[hdr(H_CHEATS) + 16 * c]; }
fn cheat_char(c: i32, i: i32) -> i32 { return tab[hdr(H_CHEATS) + 16 * c + 1 + i]; }

// gs.g.cheatpos[c]: progress; for idmus/idclev positions len, len+1 hold the two extra keys in cheatpos[16+..]
fn cheat_check(c: i32, key: i32, extra: i32) -> bool {
  let n = cheat_len(c);
  if (n <= 0) { return false; }
  let pos = gs.g.cheatpos[c];
  if (pos < n) {
    if (key == cheat_char(c, pos)) { gs.g.cheatpos[c] = pos + 1; } else { gs.g.cheatpos[c] = 0; }
    if (gs.g.cheatpos[c] == n && extra == 0) { gs.g.cheatpos[c] = 0; return true; }
    return false;
  }
  // parameter keys
  let slot = 16 + select(0, 2, c == CH_CLEV);
  gs.g.cheatpos[slot + pos - n] = key;
  gs.g.cheatpos[c] = pos + 1;
  if (pos + 1 == n + extra) { gs.g.cheatpos[c] = 0; return true; }
  return false;
}

fn give_power(p: i32, pw: i32) {
  switch (pw) {
    case 0: { gs.players[p].powers[0] = 30 * 35; }
    case 1: { if (gs.players[p].health < 100) { gs.players[p].health = 100; let mo = gs.players[p].mo; if (mo >= 0) { gs.mobjs[mo].health = 100; } } gs.players[p].powers[1] = 1; }
    case 2: { gs.players[p].powers[2] = 60 * 35; let mo = gs.players[p].mo; if (mo >= 0) { gs.mobjs[mo].flags |= MF_SHADOWED; } }
    case 3: { gs.players[p].powers[3] = 60 * 35; }
    case 5: { gs.players[p].powers[5] = 120 * 35; }
    default: { gs.players[p].powers[pw] = 1; }
  }
}

fn st_responder_cheats(key: i32) {
  if (gs.g.netgame != 0) { return; }
  let p = gs.g.consoleplayer;
  var k = key;
  if (k >= 65 && k <= 90) { k += 32; }
  if (gs.g.gameskill != 4) {
    // group 1, first only
    if (cheat_check(CH_DQD, k, 0)) {
      gs.players[p].cheats ^= CF_GODMODE;
      if ((gs.players[p].cheats & CF_GODMODE) != 0) {
        let mo = gs.players[p].mo; if (mo >= 0) { gs.mobjs[mo].health = 100; }
        gs.players[p].health = 100; gs.players[p].message = TXTP_STSTR_DQDON;
      } else { gs.players[p].message = TXTP_STSTR_DQDOFF; }
    } else if (cheat_check(CH_FA, k, 0)) {
      gs.players[p].armorpoints = 200; gs.players[p].armortype = 2;
      for (var i = 0; i < 9; i++) { gs.players[p].weaponowned[i] = 1; }
      for (var i = 0; i < 4; i++) { gs.players[p].ammo[i] = gs.players[p].maxammo[i]; }
      gs.players[p].message = TXTP_STSTR_FAADDED;
    } else if (cheat_check(CH_KFA, k, 0)) {
      gs.players[p].armorpoints = 200; gs.players[p].armortype = 2;
      for (var i = 0; i < 9; i++) { gs.players[p].weaponowned[i] = 1; }
      for (var i = 0; i < 4; i++) { gs.players[p].ammo[i] = gs.players[p].maxammo[i]; }
      for (var i = 0; i < 6; i++) { gs.players[p].cards[i] = 1; }
      gs.players[p].message = TXTP_STSTR_KFAADDED;
    } else if (cheat_check(CH_MUS, k, 2)) {
      gs.players[p].message = TXTP_STSTR_MUS;
      let a = gs.g.cheatpos[16] - 48; let b = gs.g.cheatpos[17] - 48;
      if (commercial() || hdr(H_GAMEMODE) < 2) {
        let n = a * 10 + b;
        if (n > 35) { gs.players[p].message = TXTP_STSTR_NOMUS; }
        else { gs.g.req_music = MUS_RUNNIN + n - 1 + 0x10000; }   // 0x10000: looping
      } else {
        let n = (a - 1) * 9 + (b - 1);
        if (n > 31) { gs.players[p].message = TXTP_STSTR_NOMUS; }
        else { gs.g.req_music = MUS_E1M1 + n + 0x10000; }
      }
    } else if ((!commercial() && cheat_check(CH_SPISPOPD, k, 0)) || (commercial() && cheat_check(CH_CLIP, k, 0))) {
      gs.players[p].cheats ^= CF_NOCLIP;
      if ((gs.players[p].cheats & CF_NOCLIP) != 0) { gs.players[p].message = TXTP_STSTR_NCON; } else { gs.players[p].message = TXTP_STSTR_NCOFF; }
    }
    // group 2: all six
    for (var i = 0; i < 6; i++) {
      if (cheat_check(CH_BEHOLDV + i, k, 0)) {
        if (gs.players[p].powers[i] == 0) { give_power(p, i); }
        else if (i != 1) { gs.players[p].powers[i] = 1; }
        else { gs.players[p].powers[i] = 0; }
        gs.players[p].message = TXTP_STSTR_BEHOLDX;
      }
    }
    // group 3, first only
    if (cheat_check(CH_BEHOLD, k, 0)) { gs.players[p].message = TXTP_STSTR_BEHOLD; }
    else if (cheat_check(CH_CHOPPERS, k, 0)) {
      gs.players[p].weaponowned[WP_CHAINSAW] = 1; gs.players[p].powers[0] = 1;
      gs.players[p].message = TXTP_STSTR_CHOPPERS;
    } else if (cheat_check(CH_MYPOS, k, 0)) {
      let mo = gs.players[p].mo;
      gs.players[p].message = MSG_MYPOS;
      if (mo >= 0) {
        gs.players[p].msgarg[0] = i32(gs.mobjs[mo].angle); gs.players[p].msgarg[1] = gs.mobjs[mo].x; gs.players[p].msgarg[2] = gs.mobjs[mo].y;
      }
    }
  }
  // 4: idclev
  if (cheat_check(CH_CLEV, k, 2)) {
    let a = gs.g.cheatpos[18] - 48; let b = gs.g.cheatpos[19] - 48;
    var ep = 1; var mp = 1;
    if (commercial()) {
      ep = 1; mp = a * 10 + b;
      if (mp < 1 || mp > 40) { return; }
    } else {
      ep = a; mp = b;
      let maxep = select(3, 4, hdr(H_GAMEMODE) == 2);
      if (ep < 1 || ep > maxep || mp < 1 || mp > 9) { return; }
      if (hdr(H_GAMEMODE) == 0 && ep > 1) { return; }
    }
    let key2 = select(ep * 10 + mp, mp, commercial());
    if (key2 < 0 || key2 > 63 || tab[hdr(H_MAPS) + 3 * key2] < 0) { fatal(120, ep, mp); return; }
    gs.players[p].message = TXTP_STSTR_CLEV;
    g_defered_init_new(gs.g.gameskill, ep, mp);
  }
}

// ---------------------------------------------------------------- G_Responder (spec 01 §2.2)
fn g_responder(ev: vec4<i32>) -> bool {
  // 2. view change
  if (gs.g.gamestate == GS_LEVEL && ev.x == EV_KEYDOWN && ev.y == KEY_F12 && (gs.g.singledemo != 0 || gs.g.deathmatch == 0)) {
    for (var i = 0; i < 4; i++) {
      gs.g.displayplayer = (gs.g.displayplayer + 1) & 3;
      if (gs.g.playeringame[gs.g.displayplayer] != 0 || gs.g.displayplayer == gs.g.consoleplayer) { break; }
    }
    return true;
  }
  // 3. title loop
  if (gs.g.gameaction == GA_NOTHING && gs.g.singledemo == 0 && (gs.g.demoplayback != 0 || gs.g.gamestate == GS_DEMOSCREEN)) {
    if (ev.x == EV_KEYDOWN || (ev.x == EV_MOUSE && ev.y != 0) || (ev.x == EV_JOY && ev.y != 0)) {
      m_start_control_panel(); return true;
    }
    return false;
  }
  // 4. level
  if (gs.g.gamestate == GS_LEVEL) {
    if (hu_responder(ev)) { return true; }
    if (ev.x == EV_KEYDOWN) { st_responder_cheats(ev.y); }
    if (am_responder(ev)) { return true; }
  }
  // 5. finale
  if (gs.g.gamestate == GS_FINALE) { if (f_responder(ev)) { return true; } }
  // 6. controls
  switch (ev.x) {
    case 0: {
      if (ev.y == KEY_PAUSE) { gs.g.sendpause = 1; return true; }
      gs.g.gamekeydown[ev.y & 255] = 1; return true;
    }
    case 1: { gs.g.gamekeydown[ev.y & 255] = 0; return false; }
    case 2: {
      gs.g.mousebuttons[0] = ev.y & 1; gs.g.mousebuttons[1] = (ev.y >> 1u) & 1; gs.g.mousebuttons[2] = (ev.y >> 2u) & 1;
      gs.g.mousex = ev.z * (gs.ui.mouse_sens + 5) / 10; gs.g.mousey = ev.w * (gs.ui.mouse_sens + 5) / 10;
      return true;
    }
    default: { return true; }
  }
}

fn process_event(ev: vec4<i32>) {
  if (m_responder(ev)) { return; }
  g_responder(ev);
}

// ---------------------------------------------------------------- G_BuildTiccmd (spec 01 §2.5)
fn build_ticcmd() -> vec4<i32> {
  var forward = 0; var side = 0; var turn = 0; var buttons = 0;
  let strafe = keydown(KEY_ALT) || gs.g.mousebuttons[1] != 0;
  let speed = select(0, 1, keydown(KEY_SHIFT));
  let fwdmove = array<i32, 2>(25, 50); let sidemove = array<i32, 2>(24, 40); let turnspd = array<i32, 3>(640, 1280, 320);
  if (keydown(KEY_RIGHT) || keydown(KEY_LEFT)) { gs.g.turnheld += 1; } else { gs.g.turnheld = 0; }
  var tspeed = speed; if (gs.g.turnheld < 6) { tspeed = 2; }
  if (strafe) {
    if (keydown(KEY_RIGHT)) { side += sidemove[speed]; }
    if (keydown(KEY_LEFT)) { side -= sidemove[speed]; }
  } else {
    if (keydown(KEY_RIGHT)) { turn -= turnspd[tspeed]; }
    if (keydown(KEY_LEFT)) { turn += turnspd[tspeed]; }
  }
  if (keydown(KEY_UP)) { forward += fwdmove[speed]; }
  if (keydown(KEY_DOWN)) { forward -= fwdmove[speed]; }
  if (keydown(KEY_STRAFERIGHT)) { side += sidemove[speed]; }
  if (keydown(KEY_STRAFELEFT)) { side -= sidemove[speed]; }
  let chat = hu_dequeue_chat_char();
  if (keydown(KEY_CTRL) || gs.g.mousebuttons[0] != 0) { buttons |= BT_ATTACK; }
  if (keydown(KEY_USE)) { buttons |= BT_USE; gs.g.dclicks = 0; }
  gs.g.nextweapon_req = 0;
  for (var i = 0; i < 8; i++) {
    if (keydown(49 + i)) { buttons |= BT_CHANGE | (i << u32(BT_WEAPONSHIFT)); break; }
  }
  if (gs.g.mousebuttons[2] != 0) { forward += fwdmove[speed]; }
  // double clicks: forward button
  let bf = gs.g.mousebuttons[2];
  if (bf != gs.g.dclickstate && gs.g.dclicktime > 1) {
    gs.g.dclickstate = bf;
    if (bf != 0) { gs.g.dclicks += 1; }
    if (gs.g.dclicks == 2) { buttons |= BT_USE; gs.g.dclicks = 0; } else { gs.g.dclicktime = 0; }
  } else {
    gs.g.dclicktime += 1;
    if (gs.g.dclicktime > 20) { gs.g.dclicks = 0; gs.g.dclickstate = 0; }
  }
  let bs = gs.g.mousebuttons[1];
  if (bs != gs.g.dclickstate2 && gs.g.dclicktime2 > 1) {
    gs.g.dclickstate2 = bs;
    if (bs != 0) { gs.g.dclicks2 += 1; }
    if (gs.g.dclicks2 == 2) { buttons |= BT_USE; gs.g.dclicks2 = 0; } else { gs.g.dclicktime2 = 0; }
  } else {
    gs.g.dclicktime2 += 1;
    if (gs.g.dclicktime2 > 20) { gs.g.dclicks2 = 0; gs.g.dclickstate2 = 0; }
  }
  forward += gs.g.mousey;
  if (strafe) { side += gs.g.mousex * 2; } else { turn -= gs.g.mousex * 8; }
  gs.g.mousex = 0; gs.g.mousey = 0;
  if (forward > 50) { forward = 50; } else if (forward < -50) { forward = -50; }
  if (side > 50) { side = 50; } else if (side < -50) { side = -50; }
  forward = (forward << 24u) >> 24u; side = (side << 24u) >> 24u; turn = (turn << 16u) >> 16u;
  if (gs.g.sendpause != 0) { gs.g.sendpause = 0; buttons = BT_SPECIAL | BTS_PAUSE; }
  if (gs.g.sendsave != 0) { gs.g.sendsave = 0; buttons = BT_SPECIAL | BTS_SAVEGAME | (gs.g.savegameslot << u32(BTS_SAVESHIFT)); }
  return vec4<i32>(forward, side, turn, (buttons & 255) | ((chat & 255) << 8u));
}

// one time step (spec 01 §3.5)
fn time_step() {
  for (var i = 0; i < 64; i++) {
    if (gs.g.evq_tail == gs.g.evq_head) { break; }
    let ev = gs.g.evq[gs.g.evq_tail & 63];
    gs.g.evq_tail = (gs.g.evq_tail + 1) & 63;
    process_event(ev);
  }
  m_ticker();
  if (gs.g.maketic - gs.g.gametic > 2) { return; }
  gs.g.localcmds[gs.g.maketic & 15] = build_ticcmd();
  gs.g.maketic += 1;
}

@compute @workgroup_size(1) fn main() {
  gs.g.ntics = 0;
  io.ntics_run = 0;
  gs.m.tdone = 0;
  if (gs.g.error != 0) { io.error = gs.g.error; return; }
  if (gs.g.startup_done == 0) {
    d_startup();
    gs.g.lastrealtic = io.realtics;
    gs.g.maketic = gs.g.gametic;
  }
  // new reports join the ring of 64 (overflow: the ring counts as empty)
  for (var i = 0; i < min(io.nevents, IO_MAXEV); i++) {
    gs.g.evq[gs.g.evq_head & 63] = io.events[i];
    gs.g.evq_head = (gs.g.evq_head + 1) & 63;
  }
  if (gs.ui.wipe != 0) { gs.g.lastrealtic = io.realtics; return; }
  if (gs.g.timingdemo != 0) {
    time_step();
  } else {
    var steps = io.realtics - gs.g.lastrealtic;
    if (steps > 40) { steps = 40; }
    for (var s = 0; s < steps; s++) { time_step(); }
  }
  gs.g.lastrealtic = io.realtics;
  var n = gs.g.maketic - gs.g.gametic;
  if (n < 0) { n = 0; } if (n > 3) { n = 3; }
  gs.g.ntics = n;
  io.ntics_run = n;
  snd_flush();
}
