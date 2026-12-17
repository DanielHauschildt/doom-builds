// ---- chapters 01, 10 (the parts that aren't drawing) and 12: the flow of the game ----
fn ckey(t: i32) -> i32 { return G.txo[t]; }
// texts put together while running
fn tstart(slot: i32) { G.txo[slot] = HEAPSZ - 512 * (420 - slot); G.txl[slot] = 0; }
fn tput(slot: i32, c: i32) { let n = G.txl[slot]; if (n < 511) { G.heap[G.txo[slot] + n] = c; G.txl[slot] = n + 1; } }
fn tadd(slot: i32, t: i32) { let o = G.txo[t]; for (var i = 0; i < G.txl[t]; i++) { tput(slot, G.heap[o + i]); } }
fn thex(slot: i32, v: i32) { var on = false; for (var s = 28; s >= 0; s -= 4) { let d = (v >> u32(s)) & 15; if (d != 0 || s == 0) { on = true; } if (on) { tput(slot, select(87 + d, 48 + d, d < 10)); } } }
fn say(t: i32) { G.pl[G.consolep].msg = t; }
fn ssnd(s: i32) { snd(0, s); }

// ---- status bar (10 §1.4) ----
fn painlevel(h: i32) -> i32 { return ((100 - min(h, 100)) * 5) / 101; }
fn st_start() {
  let p = G.consolep; G.st_first = 2; G.st_face = 0; G.st_oldhealth = -1; G.st_pal = -1; G.showpal = 0;
  for (var i = 0; i < 9; i++) { G.st_owned[i] = G.pl[p].owned[i]; } for (var i = 0; i < 3; i++) { G.st_keys[i] = -1; }
  G.hu_on = 0; G.hu_prot = 0; G.hu_force = 0; G.hu_text = -1; G.pl[p].msg = -1;
  if (G.commercial != 0) { G.hu_title = select(-1, TX_title_MAP01 + G.map - 1, G.map <= 32); } else { G.hu_title = select(TX_title_episode_5, TX_title_E1M1 + (G.episode - 1) * 9 + G.map - 1, G.episode <= 4); }
}
fn st_tick() {
  let r = drnd(); let p = G.consolep; let hp = G.pl[p].health; let pn = painlevel(hp) * 8; let m = G.pl[p].mo;
  for (var i = 0; i < 3; i++) { var k = -1; if (G.pl[p].cards[i] != 0) { k = i; } if (G.pl[p].cards[i + 3] != 0) { k = i + 3; } G.st_keys[i] = k; }
  var f = -G.pl[p].frags[p]; for (var i = 0; i < 4; i++) { if (i != p) { f += G.pl[p].frags[i]; } } G.st_frags = f;
  if (G.st_rank < 10 && hp == 0) { G.st_rank = 9; G.st_face = 41; G.st_time = 1; }
  if (G.st_rank < 9 && G.pl[p].bonuscount != 0) {
    var d = false; for (var i = 0; i < 9; i++) { if (G.st_owned[i] != G.pl[p].owned[i]) { d = true; G.st_owned[i] = G.pl[p].owned[i]; } }
    if (d) { G.st_rank = 8; G.st_time = 70; G.st_face = pn + 6; }
  }
  if (G.st_rank < 8 && G.pl[p].damagecount != 0 && G.pl[p].attacker != 0 && G.pl[p].attacker != m) {
    G.st_rank = 7; G.st_time = 35;
    if (hp - G.st_oldhealth > 20 && G.st_oldhealth >= -1) { G.st_face = pn + 5; }
    else {
      let k = G.pl[p].attacker; let a = u32(ptoa(G.mo[m].x, G.mo[m].y, G.mo[k].x, G.mo[k].y)); let b = u32(G.mo[m].angle); var d = 0u; var tr = false;
      if (a > b) { d = a - b; tr = d > 0x80000000u; } else { d = b - a; tr = d <= 0x80000000u; }
      if (d < 0x20000000u) { G.st_face = pn + 7; } else if (tr) { G.st_face = pn + 3; } else { G.st_face = pn + 4; }
    }
  }
  if (G.st_rank < 7 && G.pl[p].damagecount != 0) { if (hp - G.st_oldhealth > 20) { G.st_rank = 7; G.st_face = pn + 5; } else { G.st_rank = 6; G.st_face = pn + 7; } G.st_time = 35; }
  if (G.st_rank < 6) {
    if (G.pl[p].attackdown != 0) { if (G.st_fire == -1) { G.st_fire = 70; } else { G.st_fire -= 1; if (G.st_fire == 0) { G.st_rank = 5; G.st_face = pn + 7; G.st_time = 1; G.st_fire = 1; } } } else { G.st_fire = -1; }
  }
  if (G.st_rank < 5 && ((G.pl[p].cheats & 2) != 0 || G.pl[p].powers[PW_INVUL] != 0)) { G.st_rank = 4; G.st_face = 40; G.st_time = 1; }
  if (G.st_time == 0) { G.st_face = pn + r % 3; G.st_time = 17; G.st_rank = 0; }
  G.st_time -= 1; G.st_oldhealth = hp;
}
fn hu_tick() {
  if (G.hu_count != 0) { G.hu_count -= 1; if (G.hu_count == 0) { G.hu_on = 0; G.hu_prot = 0; } }
  let m = G.pl[G.consolep].msg;
  if ((G.showmsg != 0 || G.hu_force != 0) && m >= 0 && (G.hu_prot == 0 || G.hu_force != 0)) {
    G.hu_text = m; G.hu_on = 1; G.hu_count = 140; G.hu_prot = G.hu_force; G.hu_force = 0; G.pl[G.consolep].msg = -1;
  }
}
// ---- automap (10 §3) ----
fn am_size() { G.am_w = fmul(320 * FU, G.am_iscale); G.am_h = fmul(168 * FU, G.am_iscale); }
fn am_rescale(s: i32) {
  let cx = G.am_x + G.am_w / 2; let cy = G.am_y + G.am_h / 2; G.am_scale = s; G.am_iscale = fdiv(FU, s); am_size(); G.am_x = cx - G.am_w / 2; G.am_y = cy - G.am_h / 2;
}
fn am_limit() {
  if (G.am_panx != 0 || G.am_pany != 0) { G.am_follow = 0; G.am_fx = 0x7fffffff; }
  G.am_x += G.am_panx; G.am_y += G.am_pany; let hw = G.am_w / 2; let hh = G.am_h / 2;
  if (G.am_x + hw > G.am_maxx) { G.am_x = G.am_maxx - hw; } else if (G.am_x + hw < G.am_minx) { G.am_x = G.am_minx - hw; }
  if (G.am_y + hh > G.am_maxy) { G.am_y = G.am_maxy - hh; } else if (G.am_y + hh < G.am_miny) { G.am_y = G.am_miny - hh; }
}
fn am_player() -> i32 { var p = G.consolep; if (G.pl[p].ingame == 0) { p = 0; while (p < 3 && G.pl[p].ingame == 0) { p += 1; } } return G.pl[p].mo; }
fn am_stop() { if (G.amactive != 0) { G.amactive = 0; G.am_stopped = 1; } }
fn am_open() {
  if (G.am_started != 0) { am_stop(); G.chtkey = 1; } G.am_started = 1;
  if (G.am_lastmap != G.map || G.am_lastep != G.episode) {
    G.am_lastmap = G.map; G.am_lastep = G.episode; for (var i = 0; i < 10; i++) { G.am_markx[i] = -1; } G.am_marknum = 0;
    var x0 = 0x7fffffff; var y0 = x0; var x1 = -x0; var y1 = -x0;
    for (var i = 0; i < G.numverts; i++) { let x = G.vx[i]; let y = G.vy[i]; if (x < x0) { x0 = x; } else if (x > x1) { x1 = x; } if (y < y0) { y0 = y; } else if (y > y1) { y1 = y; } }
    G.am_minx = x0; G.am_miny = y0; G.am_maxx = x1; G.am_maxy = y1;
    G.am_min = min(fdiv(320 * FU, x1 - x0), fdiv(168 * FU, y1 - y0)); G.am_max = 344064;
    G.am_scale = fdiv(G.am_min, 45875); if (G.am_scale > G.am_max) { G.am_scale = G.am_min; } G.am_iscale = fdiv(FU, G.am_scale);
  }
  G.amactive = 1; G.viewactive = 0; G.am_fx = 0x7fffffff; G.am_panx = 0; G.am_pany = 0; G.am_zoom = FU; am_size();
  let m = am_player(); G.am_x = G.mo[m].x - G.am_w / 2; G.am_y = G.mo[m].y - G.am_h / 2; am_limit();
  G.am_ox = G.am_x; G.am_oy = G.am_y; G.am_ow = G.am_w; G.am_oh = G.am_h; G.st_refresh = 1; G.st_stopped = 1;
}
fn am_tick() {
  if (G.amactive == 0) { return; }
  let m = am_player();
  if (G.am_follow != 0 && (G.am_fx != G.mo[m].x || G.am_fy != G.mo[m].y)) {
    G.am_x = fmul((fmul(G.mo[m].x, G.am_scale) >> 16u) << 16u, G.am_iscale) - G.am_w / 2; G.am_y = fmul((fmul(G.mo[m].y, G.am_scale) >> 16u) << 16u, G.am_iscale) - G.am_h / 2;
    G.am_fx = G.mo[m].x; G.am_fy = G.mo[m].y;
  }
  if (G.am_zoom != FU) { am_rescale(clamp(fmul(G.am_scale, G.am_zoom), G.am_min, G.am_max)); }
  if (G.am_panx != 0 || G.am_pany != 0) { am_limit(); }
}
fn am_key(k: i32, down: bool) -> bool {
  if (G.amactive == 0) { if (down && k == 9) { am_open(); return true; } return false; }
  if (!down) {
    if ((k == 0xac || k == 0xae) && G.am_follow == 0) { G.am_panx = 0; } if ((k == 0xad || k == 0xaf) && G.am_follow == 0) { G.am_pany = 0; }
    if (k == 45 || k == 61) { G.am_zoom = FU; } return false;
  }
  var used = true; let pan = fmul(4 * FU, G.am_iscale);
  switch (k) {
    case 0xae: { if (G.am_follow == 0) { G.am_panx = pan; } else { used = false; } } case 0xac: { if (G.am_follow == 0) { G.am_panx = -pan; } else { used = false; } }
    case 0xad: { if (G.am_follow == 0) { G.am_pany = pan; } else { used = false; } } case 0xaf: { if (G.am_follow == 0) { G.am_pany = -pan; } else { used = false; } }
    case 45: { G.am_zoom = 64250; } case 61: { G.am_zoom = 66846; }
    case 9: { G.am_big = 0; am_stop(); G.chtkey = 1; G.viewactive = 1; }
    case 48: {
      G.am_big ^= 1; G.am_fx = 0x7fffffff;
      if (G.am_big != 0) { G.am_ox = G.am_x; G.am_oy = G.am_y; G.am_ow = G.am_w; G.am_oh = G.am_h; am_rescale(G.am_min); }
      else { G.am_w = G.am_ow; G.am_h = G.am_oh; if (G.am_follow == 0) { G.am_x = G.am_ox; G.am_y = G.am_oy; } else { let m = am_player(); G.am_x = G.mo[m].x - G.am_w / 2; G.am_y = G.mo[m].y - G.am_h / 2; } G.am_scale = fdiv(320 * FU, G.am_w); G.am_iscale = fdiv(FU, G.am_scale); }
    }
    case 102: { G.am_follow ^= 1; G.am_fx = 0x7fffffff; say(select(TX_follow_mode_off, TX_follow_mode_on, G.am_follow != 0)); }
    case 103: { G.am_grid ^= 1; say(select(TX_grid_off, TX_grid_on, G.am_grid != 0)); }
    case 109: {
      let n = G.am_marknum; tstart(CUSTOM); tadd(CUSTOM, TX_marked_spot); tput(CUSTOM, 32); tput(CUSTOM, 48 + n); say(CUSTOM);
      G.am_markx[n] = G.am_x + G.am_w / 2; G.am_marky[n] = G.am_y + G.am_h / 2; G.am_marknum = (n + 1) % 10;
    }
    case 99: { for (var i = 0; i < 10; i++) { G.am_markx[i] = -1; } G.am_marknum = 0; say(TX_marks_cleared); }
    default: { used = false; }
  }
  if (G.deathmatch == 0 && cht(15, k)) { G.am_cheat = (G.am_cheat + 1) % 3; used = false; }
  return used;
}
// ---- cheats (01 §9) ----
fn cht(i: i32, k: i32) -> bool {
  let n = G.cheats[i].len; let q = G.cheats[i].params; if (n < 0) { return false; } if (n + q == 0) { return true; }
  let g = G.cheats[i].prog;
  if (g < n) { if (G.cheatseq[i * 20 + g] == k) { G.cheats[i].prog = g + 1; } else { G.cheats[i].prog = 0; } }
  else { if (g == n) { G.cheats[i].p0 = k; } else { G.cheats[i].p1 = k; } G.cheats[i].prog = g + 1; }
  if (G.cheats[i].prog >= n + q) { G.cheats[i].prog = 0; return true; }
  return false;
}
fn cheatkey(k: i32) {
  if (G.netgame != 0) { return; }
  let p = G.consolep; let m = G.pl[p].mo; var done1 = false; var done3 = false;
  for (var i = 0; i < 15; i++) {
    if (i < 14 && G.skill == 4) { continue; } if ((i < 5 && done1) || (i >= 11 && i < 14 && done3)) { continue; }
    if (!cht(i, k)) { continue; }
    if (i < 5) { done1 = true; } if (i >= 11) { done3 = true; }
    switch (i) {
      case 0: { G.pl[p].cheats ^= 2; if ((G.pl[p].cheats & 2) != 0) { G.mo[m].health = 100; G.pl[p].health = 100; say(TX_cheat_god_mode_on); } else { say(TX_cheat_god_mode_off); } }
      case 1, 2: {
        G.pl[p].armorpts = 200; G.pl[p].armortype = 2; for (var j = 0; j < 9; j++) { G.pl[p].owned[j] = 1; } for (var j = 0; j < 4; j++) { G.pl[p].ammo[j] = G.pl[p].maxammo[j]; }
        if (i == 2) { for (var j = 0; j < 6; j++) { G.pl[p].cards[j] = 1; } say(TX_cheat_weapons_and_keys); } else { say(TX_cheat_weapons); }
      }
      case 3: {
        let a = G.cheats[3].p0 - 48; let b = G.cheats[3].p1 - 48; say(TX_cheat_music);
        if (G.commercial != 0 || G.ultimate == 0) { if (a * 10 + b > 35) { say(TX_cheat_no_such_music); } } else if ((a - 1) * 9 + b - 1 > 31) { say(TX_cheat_no_such_music); }
      }
      case 4: { G.pl[p].cheats ^= 1; say(select(TX_cheat_no_clipping_off, TX_cheat_no_clipping_on, (G.pl[p].cheats & 1) != 0)); }
      case 5, 6, 7, 8, 9, 10: {
        let w = i - 5;
        if (G.pl[p].powers[w] != 0) { G.pl[p].powers[w] = select(1, 0, w == PW_STR); }
        else {
          G.pl[p].powers[w] = array<i32, 6>(1050, 1, 2100, 2100, 1, 4200)[w]; if (w == PW_INVIS) { G.mo[m].flags |= MF_shadowed; }
          if (w == PW_STR && G.pl[p].health < 100) { G.pl[p].health = 100; G.mo[m].health = 100; }
        }
        say(TX_cheat_power_up_toggled);
      }
      case 11: { say(TX_cheat_power_up_list); }
      case 12: { G.pl[p].owned[7] = 1; G.pl[p].powers[PW_INVUL] = 1; say(TX_cheat_chainsaw); }
      case 13: {
        tstart(CUSTOM); var n = 0; let o = G.txo[TX_cheat_position];
        for (var j = 0; j < G.txl[TX_cheat_position]; j++) { let c = G.heap[o + j]; if (c == 37) { j += 1; thex(CUSTOM, select(select(G.mo[m].y, G.mo[m].x, n == 1), G.mo[m].angle, n == 0)); n += 1; } else { tput(CUSTOM, c); } }
        say(CUSTOM);
      }
      default: {
        let a = G.cheats[14].p0 - 48; let b = G.cheats[14].p1 - 48; var e = a; var mp_ = b; if (G.commercial != 0) { e = 1; mp_ = a * 10 + b; }
        if (G.commercial != 0) { if (mp_ < 1 || mp_ > 40) { continue; } } else if (e < 1 || e > select(3, 4, G.ultimate != 0) || mp_ < 1 || mp_ > 9) { continue; }
        say(TX_cheat_changing_level); G.d_skill = G.skill; G.d_episode = e; G.d_map = mp_; G.action = ACTN_NEWGAME;
      }
    }
  }
}
// ---- menus (10 §4): 1 main 2 episode 3 skill 4 options 5 sound 6 load 7 save 8 help 9 second help page ----
fn mcount(m: i32) -> i32 { return array<i32, 10>(0, select(6, 5, G.commercial != 0), select(3, 4, G.ultimate != 0), 5, 8, 4, 6, 6, 1, 1)[m]; }
fn mprev(m: i32) -> i32 { return array<i32, 10>(0, 0, 1, select(2, 1, G.commercial != 0), 1, 4, 1, 1, select(1, 0, G.ultimate != 0), 8)[m]; }
fn mainitem(i: i32) -> i32 { return select(i, 5, G.commercial != 0 && i == 4); }
fn mstat(m: i32, i: i32) -> i32 {
  if (m == 4) { return array<i32, 8>(1, 1, 1, 2, -1, 2, -1, 1)[i]; } if (m == 5) { return array<i32, 4>(2, -1, 2, -1)[i & 3]; }
  if (m == 6) { return G.savehave[i]; } return 1;
}
fn mletter(m: i32, i: i32) -> i32 {
  switch (m) {
    case 1: { return array<i32, 6>(110, 111, 108, 115, 114, 113)[mainitem(i)]; } case 2: { return array<i32, 4>(107, 116, 105, 116)[i & 3]; } case 3: { return array<i32, 5>(105, 104, 104, 117, 110)[i]; }
    case 4: { return array<i32, 8>(101, 109, 103, 115, 0, 109, 0, 115)[i]; } case 5: { return array<i32, 4>(115, 0, 109, 0)[i & 3]; } case 6, 7: { return 49 + i; } default: { return 0; }
  }
}
fn openmenu(m: i32) { G.menu = m; G.menuitem = G.menulast[m]; }
fn note(t: i32, act: i32, ask: i32) { G.menumsg = t + 1; G.menuact = act; G.msgneedin = ask; if (G.menu == 0) { G.menu = -1; } }
fn inlevel() -> bool { return G.phase == 0; }
fn setsize(d: i32) { G.needsize = 1; G.setvsize = clamp(G.setvsize + d, 3, 11); }
fn askslot(t: i32, act: i32) {
  tstart(QUESTION); let o = G.txo[t];
  for (var j = 0; j < G.txl[t]; j++) { let c = G.heap[o + j]; if (c == 37 && j + 1 < G.txl[t]) { j += 1; if (G.heap[o + j] == 115) { for (var k = 0; k < 24; k++) { let v = G.savestr[G.quickslot * 24 + k]; if (v == 0) { break; } tput(QUESTION, v); } } else { tput(QUESTION, 37); } } else { tput(QUESTION, c); } }
  note(QUESTION, act, 1);
}
fn readslots() { // the names that the host found
  for (var i = 0; i < 6; i++) {
    G.savehave[i] = (P.v[PV_SAVEHAVE] >> u32(i)) & 1;
    if (G.savehave[i] != 0) { for (var k = 0; k < 24; k++) { G.savestr[i * 24 + k] = (P.sav[i * 6 + (k >> 2u)] >> (u32(k & 3) * 8u)) & 255; } G.savestr[i * 24 + 23] = 0; }
    else { for (var k = 0; k < 24; k++) { G.savestr[i * 24 + k] = 0; } let o = G.txo[TX_empty_slot]; for (var k = 0; k < G.txl[TX_empty_slot]; k++) { G.savestr[i * 24 + k] = G.heap[o + k]; } }
  }
}
fn effect(m: i32, i0: i32) { // what an item does
  var i = i0;
  switch (m) {
    case 1: {
      i = mainitem(i);
      switch (i) {
        case 0: { if (G.netgame != 0 && G.demoplay == 0) { note(TX_note_new_game_in_network_game, 0, 0); } else { openmenu(select(2, 3, G.commercial != 0)); } }
        case 1: { openmenu(4); }
        case 2: { if (G.netgame != 0) { note(TX_note_load_in_network_game, 0, 0); } else { openmenu(6); readslots(); } }
        case 3: { if (G.usergame == 0) { note(TX_note_save_without_game, 0, 0); } else if (inlevel()) { openmenu(7); readslots(); } }
        case 4: { openmenu(8); }
        default: {
          tstart(QUESTION); tadd(QUESTION, select(TX_quit_Doom_I_0, TX_quit_Doom_II_0, G.commercial != 0) + (G.gametic & 7)); tput(QUESTION, 10); tput(QUESTION, 10); tadd(QUESTION, TX_quit_ending); note(QUESTION, 3, 1);
        }
      }
    }
    case 2: { if (G.shareware != 0 && i > 0) { openmenu(8); note(TX_note_shareware, 0, 0); } else { G.menuep = i + 1; openmenu(3); } }
    case 3: { if (i == 4) { note(TX_ask_nightmare, 1, 1); } else { startgame(i); G.menu = 0; } }
    case 4: {
      switch (i) {
        case 0: { if (G.usergame == 0) { ssnd(SFX_oof); } else if (G.netgame != 0) { note(TX_note_end_network_game, 0, 0); } else { note(TX_ask_end_game, 2, 1); } }
        case 1: { G.showmsg ^= 1; say(select(TX_messages_off, TX_messages_on, G.showmsg != 0)); G.hu_force = 1; }
        case 2: { G.setdetail ^= 1; G.needsize = 1; say(select(TX_low_detail, TX_high_detail, G.setdetail == 0)); }
        case 3: { setsize(1); } case 5: { G.mousesens = min(G.mousesens + 1, 9); } default: { openmenu(5); }
      }
    }
    case 5: { if (i == 0) { G.sfxvol = min(G.sfxvol + 1, 15); } else { G.musvol = min(G.musvol + 1, 15); } }
    case 6: { G.loadslot = i; G.action = ACTN_LOADGAME; G.menu = 0; }
    case 7: {
      G.saveedit = 1; G.saveslot = i; var n = 0; for (var k = 0; k < 24; k++) { G.saveold[k] = G.savestr[i * 24 + k]; }
      if (G.savehave[i] == 0) { for (var k = 0; k < 24; k++) { G.savestr[i * 24 + k] = 0; } } while (n < 23 && G.savestr[i * 24 + n] != 0) { n += 1; } G.savelen = n;
    }
    case 8: { openmenu(select(9, 1, G.ultimate != 0 || G.commercial != 0)); }
    default: { openmenu(1); }
  }
}
fn startgame(s: i32) { G.d_skill = s; G.d_episode = select(G.menuep, 1, G.commercial != 0 || G.menuep == 0); G.d_map = 1; G.action = ACTN_NEWGAME; }
fn dosave(slot: i32) { G.sendsave = slot + 1; G.saved = slot + 1; if (G.quickslot == -2) { G.quickslot = slot; } }
fn slide(m: i32, i: i32, d: i32) {
  if (m == 4) { if (i == 3) { setsize(d); } else { G.mousesens = clamp(G.mousesens + d, 0, 9); } } else if (i == 0) { G.sfxvol = clamp(G.sfxvol + d, 0, 15); } else { G.musvol = clamp(G.musvol + d, 0, 15); }
}
fn strw(o: i32, n: i32) -> i32 { var w = 0; for (var i = 0; i < n; i++) { var c = G.savestr[o + i]; if (c >= 97 && c <= 122) { c -= 32; } if (c < 33 || c > 95) { w += 4; } else { w += G.fontw[c - 33]; } } return w; }
var<private> efm: i32; var<private> efi: i32;
fn seteff(m: i32, i: i32) { efm = m; efi = i; }
fn menukey(k: i32) -> bool {
  if (G.saveedit != 0) {
    let o = G.saveslot * 24; let n = G.savelen;
    if (k == 127) { if (n > 0) { G.savelen = n - 1; G.savestr[o + n - 1] = 0; } }
    else if (k == 27) { G.saveedit = 0; for (var i = 0; i < 24; i++) { G.savestr[o + i] = G.saveold[i]; } }
    else if (k == 13) { G.saveedit = 0; if (G.savestr[o] != 0) { dosave(G.saveslot); G.menu = 0; } }
    else { var c = k; if (c >= 97 && c <= 122) { c -= 32; } if (c >= 32 && c <= 95 && n < 23 && strw(o, n) < 176) { G.savestr[o + n] = c; G.savestr[o + n + 1] = 0; G.savelen = n + 1; } }
    return true;
  }
  if (G.menumsg != 0) {
    if (G.msgneedin != 0 && k != 32 && k != 110 && k != 121 && k != 27) { return false; }
    let act = G.menuact; G.menumsg = 0; G.menuact = 0;
    if (k == 121) {
      switch (act) {
        case 1: { startgame(4); } case 2: { G.demoseq = -1; G.advancedemo = 1; G.usergame = 0; G.demoplay = 0; }
        case 3: {
          if (G.netgame == 0) { ssnd(array<i32, 16>(SFX_pldeth, SFX_dmpain, SFX_popain, SFX_slop, SFX_telept, SFX_posit1, SFX_posit3, SFX_sgtatk, SFX_vilact, SFX_getpow, SFX_boscub, SFX_slop, SFX_skeswg, SFX_kntdth, SFX_bspact, SFX_sgtatk)[((G.gametic >> 2u) & 7) + G.commercial * 8]); }
          G.quitwait = select(1, 52, G.netgame == 0);
        }
        case 4: { dosave(G.quickslot); } case 5: { G.loadslot = G.quickslot; G.action = ACTN_LOADGAME; } default: {}
      }
    }
    G.menu = 0; ssnd(SFX_swtchx); return true;
  }
  let m = G.menu;
  if (m == 0) {
    var item = -1; var men = 1; var before = false; var after = false;
    switch (k) {
      case 45, 61: { if (G.amactive != 0 || G.phase != 0) { return false; } setsize(select(1, -1, k == 45)); ssnd(SFX_stnmov); return true; }
      case 0xbb: { openmenu(select(8, 9, G.ultimate == 0 && G.commercial == 0)); if (G.commercial == 0 && G.ultimate == 0) { G.menu = 8; } ssnd(SFX_swtchn); return true; }
      case 0xbc: { ssnd(SFX_swtchn); openmenu(1); seteff(1, 3); return true; } case 0xbd: { ssnd(SFX_swtchn); openmenu(1); seteff(1, 2); return true; }
      case 0xbe: { openmenu(5); G.menuitem = 0; ssnd(SFX_swtchn); return true; } case 0xbf: { seteff(4, 2); ssnd(SFX_swtchn); return true; }
      case 0xc0: {
        ssnd(SFX_swtchn); if (G.usergame == 0) { ssnd(SFX_oof); } else if (inlevel()) { if (G.quickslot < 0) { openmenu(7); readslots(); G.quickslot = -2; } else { askslot(TX_ask_quicksave, 4); } } return true;
      }
      case 0xc1: { ssnd(SFX_swtchn); seteff(4, 0); return true; } case 0xc2: { seteff(4, 1); ssnd(SFX_swtchn); return true; }
      case 0xc3: { ssnd(SFX_swtchn); if (G.netgame != 0) { note(TX_note_quickload_in_network_game, 0, 0); } else if (G.quickslot < 0) { note(TX_note_no_quicksave_slot, 0, 0); } else { askslot(TX_ask_quickload, 5); } return true; }
      case 0xc4: { ssnd(SFX_swtchn); seteff(1, select(5, 4, G.commercial != 0)); return true; }
      case 0xd7: { G.gamma = (G.gamma + 1) % 5; say(TX_gamma_0 + G.gamma); G.showpal = 0; return true; }
      case 27: { openmenu(1); ssnd(SFX_swtchn); return true; }
      default: { return false; }
    }
  }
  let n = mcount(m); let i = G.menuitem;
  switch (k) {
    case 0xaf, 0xad: { var j = i; for (var c = 0; c < 8; c++) { j = (j + select(n - 1, 1, k == 0xaf)) % n; ssnd(SFX_pstop); if (m >= 6 || mstat(m, j) != -1) { break; } } G.menuitem = j; }
    case 0xac, 0xae: { if (mstat(m, i) == 2) { ssnd(SFX_stnmov); slide(m, i, select(1, -1, k == 0xac)); } }
    case 13: { let s = mstat(m, i); if (s <= 0) { return true; } G.menulast[m] = i; if (s == 2) { slide(m, i, 1); ssnd(SFX_stnmov); } else { seteff(m, i); ssnd(SFX_pistol); } }
    case 27: { G.menulast[m] = i; G.menu = 0; ssnd(SFX_swtchx); }
    case 127: { G.menulast[m] = i; let b = mprev(m); if (b != 0) { openmenu(b); ssnd(SFX_swtchn); } }
    default: {
      for (var c = 1; c <= n; c++) { let j = (i + c) % n; if (k != 0 && mletter(m, j) == k) { G.menuitem = j; ssnd(SFX_pstop); return true; } }
      return false;
    }
  }
  return true;
}
// ---- one report (01 §2.2) ----
fn respond(kind: i32, d1: i32, d2: i32, d3: i32) {
  var k = d1; let down = kind == 0;
  // menu
  if (kind == 2) {
    if (G.menu != 0 && G.menutic > G.mousewait) {
      G.mousey += d3; G.mousex += d2; var c = -1;
      if (G.mousey < -30) { c = 0xaf; G.mousewait = G.menutic + 5; G.mousey = 0; } else if (G.mousey > 30) { c = 0xad; G.mousewait = G.menutic + 5; G.mousey = 0; }
      if (G.mousex < -30) { c = 0xac; G.mousewait = G.menutic + 5; G.mousex = 0; } else if (G.mousex > 30) { c = 0xae; G.mousewait = G.menutic + 5; G.mousex = 0; }
      if ((d1 & 1) != 0) { c = 13; G.mousewait = G.menutic + 15; } if ((d1 & 2) != 0) { c = 127; G.mousewait = G.menutic + 15; }
      if (c >= 0) { k = c; }
    }
    if (G.menu != 0 && k == d1) { return; }
  }
  if (down || (kind == 2 && G.menu != 0)) { efm = 0; let used = menukey(k); if (efm != 0) { effect(efm, efi); } if (used || kind == 2) { return; } }
  if (inlevel() && down && k == 0xd8 && (G.deathmatch == 0 || (P.v[PV_FLAGS] & 16) != 0)) { for (var i = 0; i < 4; i++) { G.displayp = (G.displayp + 1) & 3; if (G.pl[G.displayp].ingame != 0 || G.displayp == G.consolep) { break; } } return; }
  if (G.action == 0 && (P.v[PV_FLAGS] & 16) == 0 && (G.demoplay != 0 || G.phase == 3)) { if (down || (kind == 2 && d1 != 0)) { openmenu(1); ssnd(SFX_swtchn); } return; }
  if (inlevel() && kind != 2) {
    if (down && k == 13) { G.hu_on = i32(G.hu_text >= 0); G.hu_count = 140; return; }
    if (down) { cheatkey(k); }
    if (am_key(k, down)) { if (G.chtkey != 0) { G.chtkey = 0; G.am_stopped = 1; } return; }
  }
  if (G.phase == 2 && down && G.f_stage == 2) { if (G.f_castdeath == 0) { let t = casttype(G.f_cast); G.f_castdeath = 1; G.f_caststate = info(t, I_death); G.f_casttics = G.states[G.f_caststate].tics; G.f_castframes = 0; G.f_castatk = 0; ssnd(info(t, I_deathsnd)); } return; }
  if (kind == 2) { G.mbtn = d1; G.mdx = d2 * (G.mousesens + 5) / 10; G.mdy = d3 * (G.mousesens + 5) / 10; return; }
  if (k < 0 || k > 255) { return; }
  if (down) { if (k == 0xff) { G.sendpause = 1; } else { G.keys[k] = 1; } } else { G.keys[k] = 0; }
}
fn info(t: i32, f: i32) -> i32 { return T[T_INFO + t * ISZ + f]; }
fn dclick(i: i32, b: i32) -> bool {
  if (b != G.dc[i] && G.dc[i + 1] > 1) { G.dc[i] = b; if (b != 0) { G.dc[i + 2] += 1; } if (G.dc[i + 2] == 2) { G.dc[i + 2] = 0; return true; } G.dc[i + 1] = 0; }
  else { G.dc[i + 1] += 1; if (G.dc[i + 1] > 20) { G.dc[i + 2] = 0; G.dc[i] = 0; } }
  return false;
}
fn makecmd() { // 01 §2.5
  let run = G.keys[0xb6]; let mb = G.mbtn; let strafe = G.keys[0xb8] != 0 || (mb & 2) != 0; let r = G.keys[0xae]; let l = G.keys[0xac];
  if ((r | l) != 0) { G.turnheld += 1; } else { G.turnheld = 0; }
  let tb = P.v[PV_TURBO]; var fs = select(25, 50, run != 0) * tb / 100; let ss = select(24, 40, run != 0) * tb / 100; let mx = 50 * tb / 100;
  let tn = select(select(640, 1280, run != 0), 320, G.turnheld < 6); var f = 0; var s = 0; var t = 0; var b = 0;
  if (strafe) { s += (r - l) * ss; } else { t += (l - r) * tn; }
  f += (max(G.keys[0xad], G.keys[119]) - max(G.keys[0xaf], G.keys[115])) * fs; s += (max(G.keys[46], G.keys[100]) - max(G.keys[44], G.keys[97])) * ss;
  if (G.keys[0x9d] != 0 || (mb & 1) != 0) { b |= 1; } if (G.keys[32] != 0) { b |= 2; G.dc[2] = 0; }
  for (var i = 0; i < 8; i++) { if (G.keys[49 + i] != 0) { b |= 4 | (i << 3u); break; } }
  if ((mb & 4) != 0) { f += fs; }
  if (dclick(0, (mb >> 2u) & 1)) { b |= 2; } if (dclick(3, (mb >> 1u) & 1)) { b |= 2; }
  f += G.mdy; if (strafe) { s += G.mdx * 2; } else { t -= G.mdx * 8; } G.mdx = 0; G.mdy = 0;
  f = clamp(f, -mx, mx); s = clamp(s, -mx, mx);
  if (G.sendpause != 0) { G.sendpause = 0; b = 129; } if (G.sendsave != 0) { b = 130 + (G.sendsave - 1) * 4; G.sendsave = 0; }
  G.c_fwd = (f << 24u) >> 24u; G.c_side = (s << 24u) >> 24u; G.c_turn = (t << 16u) >> 16u; G.c_btn = b;
}
// ---- intermission (10 §5) ----
fn wi_anims() {
  if (G.commercial != 0 || G.wi_epsd > 2) { return; }
  let n = array<i32, 3>(10, 9, 6)[G.wi_epsd];
  for (var i = 0; i < n; i++) { G.wi_an[i].ctr = -1; if (G.wi_epsd == 1) { G.wi_an[i].nexttic = G.wi_bcnt + 1; } else { let per = select(11, 8, G.wi_epsd == 2 && i == 5); G.wi_an[i].nexttic = G.wi_bcnt + 1 + drnd() % per; } }
}
fn wi_animtick() {
  if (G.commercial != 0 || G.wi_epsd > 2) { return; }
  let n = array<i32, 3>(10, 9, 6)[G.wi_epsd];
  for (var i = 0; i < n; i++) {
    if (G.wi_bcnt != G.wi_an[i].nexttic) { continue; }
    if (G.wi_epsd == 1) {
      let want = select(i + 1, 8, i >= 7); if (i == 7 && G.wi_state == 0) { G.wi_an[i].nexttic = G.wi_bcnt + 1; continue; }
      if (G.wi_next != want) { continue; }
      let np = select(1, 3, i == 7); if (G.wi_an[i].ctr < np - 1) { G.wi_an[i].ctr += 1; } G.wi_an[i].nexttic = G.wi_bcnt + 11;
    } else { G.wi_an[i].ctr = (G.wi_an[i].ctr + 1) % 3; G.wi_an[i].nexttic = G.wi_bcnt + select(11, 8, G.wi_epsd == 2 && i == 5); }
  }
}
fn fragsum(p: i32) -> i32 { var f = -G.wi_fr[p * 4 + p]; for (var i = 0; i < 4; i++) { if (i != p && G.pl[i].ingame != 0) { f += G.wi_fr[p * 4 + i]; } } return f; }
fn wi_start() {
  G.phase = 1; G.viewactive = 0; G.wi_acc = 0; G.wi_bcnt = 0; G.wi_cnt = 35; G.wi_sp = 1; G.wi_state = 0;
  G.wi_maxk = max(G.totkills, 1); G.wi_maxi = max(G.totitems, 1); G.wi_maxs = max(G.totsecret, 1);
  if (G.totkills < 0) { G.wi_maxk = G.totkills; }
  let s0 = select(0, -1, G.netgame == 0); G.wi_time = -1; G.wi_parc = -1;
  for (var i = 0; i < 4; i++) {
    G.wi_pk[i] = s0; G.wi_pi[i] = s0; G.wi_ps[i] = s0; G.wi_f[i] = 0; G.wi_tot[i] = 0; G.wi_k[i] = G.pl[i].kills; G.wi_i[i] = G.pl[i].items; G.wi_s[i] = G.pl[i].secrets;
    for (var j = 0; j < 4; j++) { G.wi_fr[i * 4 + j] = G.pl[i].frags[j]; G.wi_dm[i * 4 + j] = 0; }
  }
  if (G.netgame != 0 && G.deathmatch == 0) { var d = G.wi_dofrags; for (var i = 0; i < 4; i++) { if (G.pl[i].ingame != 0) { d += fragsum(i); } } G.wi_dofrags = i32(d != 0); }
  wi_anims();
}
fn wi_goals() {
  let t = G.leveltime / 35; let pr = G.wi_par / 35;
  for (var i = 0; i < 4; i++) { if (G.netgame == 0 || G.pl[i].ingame != 0) { G.wi_pk[i] = G.wi_k[i] * 100 / G.wi_maxk; G.wi_pi[i] = G.wi_i[i] * 100 / G.wi_maxi; G.wi_ps[i] = G.wi_s[i] * 100 / G.wi_maxs; if (G.wi_dofrags != 0) { G.wi_f[i] = fragsum(i); } } }
  G.wi_time = t; G.wi_parc = pr;
}
fn wi_tick() {
  G.wi_bcnt += 1;
  for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0) { continue; } let b = G.pl[p].buttons;
    if ((b & 1) != 0) { if (G.pl[p].attackdown == 0) { G.wi_acc = 1; } G.pl[p].attackdown = 1; } else { G.pl[p].attackdown = 0; }
    if ((b & 2) != 0) { if (G.pl[p].usedown == 0) { G.wi_acc = 1; } G.pl[p].usedown = 1; } else { G.pl[p].usedown = 0; }
  }
  wi_animtick(); let tick = (G.wi_bcnt & 3) == 0;
  if (G.wi_state == 1) { G.wi_cnt -= 1; if (G.wi_cnt == 0 || G.wi_acc != 0) { G.wi_state = 2; G.wi_acc = 0; G.wi_cnt = 10; } else { G.wi_ptr = i32((G.wi_cnt & 31) < 20); } return; }
  if (G.wi_state == 2) { G.wi_cnt -= 1; if (G.wi_cnt == 0) { worlddone(); } return; }
  let me = G.consolep; var next = false;
  if (G.deathmatch != 0) {
    if (G.wi_acc != 0 && G.wi_sp != 4) { G.wi_acc = 0; for (var i = 0; i < 4; i++) { if (G.pl[i].ingame != 0) { for (var j = 0; j < 4; j++) { if (G.pl[j].ingame != 0) { G.wi_dm[i * 4 + j] = G.wi_fr[i * 4 + j]; } } G.wi_tot[i] = fragsum(i); } } ssnd(SFX_barexp); G.wi_sp = 4; }
    if (G.wi_sp == 2) {
      if (tick) { ssnd(SFX_pistol); } var still = false;
      for (var i = 0; i < 4; i++) { if (G.pl[i].ingame == 0) { continue; } for (var j = 0; j < 4; j++) { let g = G.wi_fr[i * 4 + j]; let v = G.wi_dm[i * 4 + j]; if (G.pl[j].ingame != 0 && v != g) { G.wi_dm[i * 4 + j] = clamp(v + select(1, -1, g < 0), -99, 99); still = true; } } G.wi_tot[i] = clamp(fragsum(i), -99, 99); }
      if (!still) { ssnd(SFX_barexp); G.wi_sp = 3; }
    } else if (G.wi_sp == 4) { if (G.wi_acc != 0) { ssnd(SFX_slop); next = true; } }
    else { G.wi_cnt -= 1; if (G.wi_cnt == 0) { G.wi_sp += 1; G.wi_cnt = 35; } }
  } else {
    let net = G.netgame != 0;
    if (G.wi_acc != 0 && G.wi_sp != 10) { G.wi_acc = 0; wi_goals(); ssnd(SFX_barexp); G.wi_sp = 10; }
    let s = G.wi_sp;
    if (s == 2 || s == 4 || s == 6) {
      if (tick) { ssnd(SFX_pistol); } var still = false;
      for (var p = 0; p < 4; p++) {
        if (net) { if (G.pl[p].ingame == 0) { continue; } } else if (p != me) { continue; }
        if (s == 2) { let g = G.wi_k[p] * 100 / G.wi_maxk; G.wi_pk[p] += 2; if (G.wi_pk[p] >= g) { G.wi_pk[p] = g; } else { still = true; } }
        if (s == 4) { let g = G.wi_i[p] * 100 / G.wi_maxi; G.wi_pi[p] += 2; if (G.wi_pi[p] >= g) { G.wi_pi[p] = g; } else { still = true; } }
        if (s == 6) { let g = G.wi_s[p] * 100 / G.wi_maxs; G.wi_ps[p] += 2; if (G.wi_ps[p] >= g) { G.wi_ps[p] = g; } else { still = true; } }
      }
      if (!still) { ssnd(SFX_barexp); G.wi_sp += select(1, 3, net && s == 6 && G.wi_dofrags == 0); }
    } else if (s == 8 && net) {
      if (tick) { ssnd(SFX_pistol); } var still = false;
      for (var p = 0; p < 4; p++) { if (G.pl[p].ingame != 0) { let g = fragsum(p); G.wi_f[p] += 1; if (G.wi_f[p] >= g) { G.wi_f[p] = g; } else { still = true; } } }
      if (!still) { ssnd(SFX_pldeth); G.wi_sp = 9; }
    } else if (s == 8) {
      if (tick) { ssnd(SFX_pistol); } let t = G.leveltime / 35; let g = G.wi_par / 35;
      G.wi_time = min(G.wi_time + 3, t); G.wi_parc += 3; if (G.wi_parc >= g) { G.wi_parc = g; if (G.wi_time >= t) { ssnd(SFX_barexp); G.wi_sp = 9; } }
    } else if (s == 10) { if (G.wi_acc != 0) { ssnd(SFX_sgcock); next = true; } }
    else { G.wi_cnt -= 1; if (G.wi_cnt == 0) { G.wi_sp += 1; G.wi_cnt = 35; } }
  }
  if (next) { G.wi_acc = 0; if (G.commercial != 0) { G.wi_state = 2; G.wi_cnt = 10; } else { G.wi_state = 1; G.wi_cnt = 140; wi_anims(); } }
}
fn worlddone() {
  G.action = ACTN_WORLDDONE; if (G.secretexit != 0) { G.pl[G.consolep].didsecret = 1; }
  if (G.commercial != 0) { let m = G.map; if (m == 6 || m == 11 || m == 20 || m == 30 || ((m == 15 || m == 31) && G.secretexit != 0)) { startfinale(); } }
}
fn startfinale() {
  G.action = 0; G.phase = 2; G.viewactive = 0; am_stop(); G.f_stage = 0; G.f_count = 0; G.f_laststage = 0; var i = G.episode - 1; var t = TX_finale_E1 + i;
  if (G.commercial != 0) {
    switch (G.map) { case 6: { i = 4; } case 11: { i = 5; } case 20: { i = 6; } case 30: { i = 7; } case 15: { i = 8; } default: { i = 9; } }
    t = array<i32, 6>(TX_finale_MAP06, TX_finale_MAP11, TX_finale_MAP20, TX_finale_MAP30, TX_finale_MAP15, TX_finale_MAP31)[i - 4];
  } else if (G.episode > 4 || G.episode < 1) { i = 0; t = TX_finale_E1; }
  G.f_text = t; G.f_flat = i;
}
fn casttype(i: i32) -> i32 { return array<i32, 17>(1, 2, 10, 11, 12, 18, 14, 17, 15, 20, 22, 5, 8, 3, 19, 21, 0)[i]; }
fn f_tick() {
  if (G.commercial != 0 && G.f_count > 50) {
    var any = false; for (var i = 0; i < 4; i++) { if (G.pl[i].buttons != 0) { any = true; } }
    if (any) { if (G.map == 30) { G.wipe = 1; G.f_stage = 2; G.f_cast = 0; G.f_caststate = info(casttype(0), I_see); G.f_casttics = G.states[G.f_caststate].tics; G.f_castdeath = 0; G.f_castframes = 0; G.f_castmelee = 0; G.f_castatk = 0; } else { G.action = ACTN_WORLDDONE; } }
  }
  G.f_count += 1;
  if (G.f_stage == 2) { casttick(); return; }
  if (G.commercial == 0 && G.f_stage == 0 && G.f_count > 3 * G.txl[G.f_text] + 250) { G.f_count = 0; G.f_stage = 1; G.wipe = 1; }
}
fn casttick() {
  G.f_casttics -= 1; if (G.f_casttics > 0) { return; }
  var st = G.f_caststate; var stop_ = false; var t = casttype(G.f_cast);
  if (G.states[st].tics == -1 || G.states[st].next == 0) { G.f_cast = (G.f_cast + 1) % 17; t = casttype(G.f_cast); G.f_castdeath = 0; let s = info(t, I_seesnd); if (s != 0) { ssnd(s); } st = info(t, I_see); G.f_castframes = 0; }
  else if (st == 154) { stop_ = true; }
  else {
    st = G.states[st].next; G.f_castframes += 1; var s = 0;
    switch (st) {
      case 154: { s = SFX_dshtgn; } case 185: { s = SFX_pistol; } case 218: { s = SFX_shotgn; } case 256: { s = SFX_vilatk; } case 336: { s = SFX_skeswg; } case 338: { s = SFX_skepch; } case 340: { s = SFX_skeatk; }
      case 377, 380, 383: { s = SFX_firsht; } case 417, 418, 419, 616, 617: { s = SFX_shotgn; } case 454: { s = SFX_claw; } case 486: { s = SFX_sgtatk; } case 505, 538, 567: { s = SFX_firsht; } case 590, 710: { s = SFX_sklatk; }
      case 648: { s = SFX_plasma; } case 685, 687, 689: { s = SFX_rlaunc; } default: {}
    }
    if (s != 0) { ssnd(s); }
  }
  if (!stop_) {
    if (G.f_castframes == 12) {
      G.f_castatk = 1; st = select(info(t, I_missile), info(t, I_melee), G.f_castmelee != 0); G.f_castmelee ^= 1;
      if (st == 0) { st = select(info(t, I_missile), info(t, I_melee), G.f_castmelee != 0); }
    }
    if (G.f_castatk != 0 && (G.f_castframes == 24 || st == info(t, I_see))) { stop_ = true; }
  }
  if (stop_) { G.f_castatk = 0; G.f_castframes = 0; st = info(t, I_see); }
  G.f_caststate = st; G.f_casttics = G.states[st].tics; if (G.f_casttics == -1) { G.f_casttics = 15; }
}
fn completed() {
  G.action = 0;
  for (var p = 0; p < 4; p++) {
    if (G.pl[p].ingame == 0) { continue; }
    for (var i = 0; i < 6; i++) { G.pl[p].powers[i] = 0; G.pl[p].cards[i] = 0; }
    G.mo[G.pl[p].mo].flags &= ~MF_shadowed; G.pl[p].extralight = 0; G.pl[p].fixedcm = 0; G.pl[p].damagecount = 0; G.pl[p].bonuscount = 0;
  }
  if (G.amactive != 0) { am_stop(); G.am_stopped = 1; } G.viewactive = 0; G.st_pal = -1; G.showpal = 0;
  let m = G.map;
  if (G.commercial == 0) { if (m == 8) { G.action = ACTN_VICTORY; return; } if (m == 9) { for (var p = 0; p < 4; p++) { G.pl[p].didsecret = 1; } } }
  G.wi_didsecret = G.pl[G.consolep].didsecret; G.wi_epsd = G.episode - 1; G.wi_last = m - 1;
  if (G.commercial != 0) {
    if (G.secretexit != 0) { if (m == 15) { G.wi_next = 30; } else if (m == 31) { G.wi_next = 31; } } else if (m == 31 || m == 32) { G.wi_next = 15; } else { G.wi_next = m; }
    G.wi_par = 35 * array<i32, 34>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30, 0, 0)[min(m - 1, 33)];
    if (m == 33) { G.wi_par = -168538955; }
  } else {
    if (G.secretexit != 0) { G.wi_next = 8; } else if (m == 9) { if (G.episode <= 4) { G.wi_next = array<i32, 4>(3, 5, 6, 2)[clamp(G.episode - 1, 0, 3)]; } } else { G.wi_next = m; }
    if (G.episode >= 1 && G.episode <= 3) { G.wi_par = 35 * array<i32, 27>(30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135)[(G.episode - 1) * 9 + m - 1]; }
    else { G.wi_par = 35 * array<i32, 10>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90)[clamp(m, 0, 9)]; }
  }
  wi_start();
}
fn skylump() {
  var n = 1; if (G.commercial != 0) { if (G.map >= 21) { n = 3; } else if (G.map >= 12) { n = 2; } } else if (G.episode >= 1 && G.episode <= 4) { n = G.episode; }
  G.skytex = texfind(vec2<u32>(0x00594B53u | (u32(48 + n) << 24u), 0u));
}
fn zerocmds() { for (var i = 0; i < 4; i++) { G.pl[i].fwd = 0; G.pl[i].side = 0; G.pl[i].turn = 0; G.pl[i].buttons = 0; } }

fn gstep() -> bool { // false: nothing to do until the host goes on
  switch (pc) {
    case GA_boot: {
      let gf = P.v[PV_GAMEFLAGS]; G.showmsg = 1; G.sfxvol = P.v[PV_SFXVOL]; G.musvol = 8; G.mousesens = 5; G.setvsize = P.v[PV_BLOCKS]; G.setdetail = P.v[PV_DETAIL]; G.needsize = 1; G.st_fire = -1; G.st_pal = -1; G.lastvphase = 3; G.oldphase = -1;
      G.phase = 3; G.lastphase = 3; G.am_follow = 1; G.am_lastmap = -1; G.am_lastep = -1; G.skullc = 10; G.quickslot = -1; G.menulast[3] = 2; G.pl[0].ingame = 1; G.pagelump = -1; G.hu_text = -1; G.hu_title = -1; G.seq = -1; G.d_map = 1; G.ceilline = -1;
      G.nomon = gf & 1; G.respawnparm = (gf >> 1u) & 1; G.fastparm = (gf >> 2u) & 1; if ((gf & 16) != 0) { G.deathmatch = 2; } else if ((gf & 8) != 0) { G.deathmatch = 1; } G.timelimit = P.v[PV_TIMELIMIT]; G.netgame = (gf >> 5u) & 1;
      pc = GA_tic;
      if (P.v[PV_START] == 2) { G.action = ACTN_PLAYDEMO; G.pagelump = -2; }
      else if (P.v[PV_START] == 1) { a0 = P.v[PV_SKILL]; a1 = P.v[PV_EPI]; a2 = P.v[PV_MAP]; call(GA_initnew, GA_tic); }
      else if (P.v[PV_START] == 3) { G.action = ACTN_LOADGAME; G.loadslot = P.v[PV_SKILL]; }
      else { G.demoseq = -1; G.advancedemo = 1; }
    }
    case GA_tic: {
      if (G.seq != P.v[PV_SEQ]) { G.seq = P.v[PV_SEQ]; G.ticsleft = P.v[PV_TICS]; G.evi = G.evdone - P.v[PV_EVFIRST]; G.hashcount = 0; G.frames = 0; }
      if (G.quit != 0 || (G.ticsleft <= 0 && G.evi >= P.v[PV_NEV])) { return false; }
      if (G.evi < P.v[PV_NEV]) { let e = G.evi * 4; G.evi += 1; G.evdone += 1; respond(P.ev[e], P.ev[e + 1], P.ev[e + 2], P.ev[e + 3]); break; }
      G.ticsleft -= 1; G.menutic += 1; G.skullc -= 1; if (G.skullc <= 0) { G.skullw ^= 1; G.skullc = 8; }
      if (G.quitwait > 0) { G.quitwait -= 1; if (G.quitwait == 0) { G.quit = 1; return false; } }
      if (P.v[PV_EXITAT] != 0 && G.gametic == P.v[PV_EXITAT] && G.phase == 0) { G.action = ACTN_COMPLETED; }
      makecmd(); if (G.advancedemo != 0) { pc = GA_advance; break; }
      push(0); pc = GA_reborn;
    }
    case GA_advance: {
      G.pl[G.consolep].pst = 0; G.advancedemo = 0; G.usergame = 0; G.paused = 0; G.action = 0; let n = select(6, 7, G.ultimate != 0); G.demoseq = (G.demoseq + 1) % n; let s = G.demoseq;
      if ((s & 1) != 0 || s == 6) { G.action = ACTN_PLAYDEMO; let k = u32(select(s / 2, 3, s == 6)); G.pagelump = findlump(vec2<u32>(0x4F4D4544u, 49u + k)); }
      else {
        G.phase = 3; let long = s == 0 || (s == 4 && G.commercial != 0); G.pagetic = select(200, select(170, 385, G.commercial != 0), long);
        G.pagelump = findlump(select(select("CREDIT", "HELP2", s == 4 && G.ultimate == 0), "TITLEPIC", long));
      }
      push(0); pc = GA_reborn;
    }
    case GA_reborn: {
      let p = top(0); if (p == 4) { sp -= 1; pc = GA_act; break; } stk[sp - 1] = p + 1;
      if (G.pl[p].ingame != 0 && G.pl[p].pst == 2) { if (G.netgame == 0) { G.action = ACTN_LOADLEVEL; } else { a0 = p; call(PC_reborn, GA_reborn1); } }
    }
    case GA_reborn1: { if (G.st_first == 1) { st_start(); } pc = GA_reborn; }
    case GA_act: {
      switch (G.action) {
        case ACTN_NONE: { push(0); pc = GA_cmds; }
        case ACTN_LOADLEVEL: { call(GA_loadlevel, GA_act); }
        case ACTN_NEWGAME: { G.demoplay = 0; G.netgame = 0; G.deathmatch = 0; for (var i = 1; i < 4; i++) { G.pl[i].ingame = 0; } G.respawnparm = 0; G.fastparm = 0; G.nomon = 0; G.consolep = 0; G.pl[0].ingame = 1; a0 = G.d_skill; a1 = G.d_episode; a2 = G.d_map; call(GA_initnew, GA_act); }
        case ACTN_LOADGAME: { if (P.v[PV_SAVESEQ] != G.loadslot + 1) { O[8] = u32(G.loadslot + 1); return false; } G.action = 0; O[8] = 0u;
          let q = P.v[PV_SAVEOFF]; let v = $"version 109"; var ok = P.v[PV_SAVELEN] > 50; for (var i = 0; i < 16; i++) { var c = 0; if (i < v.y) { c = i32(T[T_CHARS + ((v.x + i) >> 2u)] >> (u32((v.x + i) & 3) * 8u)) & 255; } if (wb(q + 24 + i) != c) { ok = false; } }
          if (!ok) { break; } for (var p = 0; p < 4; p++) { G.pl[p].ingame = i32(wb(q + 43 + p) != 0); } a0 = wb(q + 40); a1 = wb(q + 41); a2 = wb(q + 42); call(GA_initnew, GA_unsave);
        }
        case ACTN_SAVEGAME: { G.action = 0; call(SAVEPC, GA_saved); }
        case ACTN_PLAYDEMO: { pc = GA_playdemo; }
        case ACTN_COMPLETED: { completed(); }
        case ACTN_VICTORY: { startfinale(); }
        case ACTN_WORLDDONE: { G.map = G.wi_next + 1; G.viewactive = 1; call(GA_loadlevel, GA_act); }
        default: { G.action = 0; }
      }
    }
    case GA_unsave: { let q = P.v[PV_SAVEOFF]; G.leveltime = (wb(q + 47) << 16u) | (wb(q + 48) << 8u) | wb(q + 49); call(UNSAVEPC, GA_unsave1); }
    case GA_unsave1: { if (G.st_first == 1) { st_start(); } pc = GA_act; }
    case GA_saved: { if (P.v[PV_SAVEACK] != i32(O[12])) { return false; } say(TX_game_saved); pc = GA_act; }
    case GA_playdemo: {
      var q = 0; var e = 0;
      if (G.pagelump == -2) { if (P.v[PV_DEMOLEN] > 0) { q = P.v[PV_DEMOOFF]; e = q + P.v[PV_DEMOLEN]; } else { let l = findlump(vec2<u32>(u32(P.v[PV_NAME0]), u32(P.v[PV_NAME1]))); if (l < 0) { fail(71, 0); return false; } q = lpos(l); e = q + llen(l); } }
      else { if (G.pagelump < 0) { fail(71, 1); return false; } q = lpos(G.pagelump); e = q + llen(G.pagelump); }
      if (wb(q) != 109) { fail(70, wb(q)); return false; }
      G.deathmatch = wb(q + 4); G.respawnparm = wb(q + 5); G.fastparm = wb(q + 6); G.nomon = wb(q + 7); G.consolep = wb(q + 8); for (var i = 0; i < 4; i++) { G.pl[i].ingame = i32(wb(q + 9 + i) != 0); }
      G.netgame = i32(G.pl[1].ingame != 0 || (P.v[PV_GAMEFLAGS] & 32) != 0); G.demopos = q + 13; G.demoend = e;
      a0 = wb(q + 1); a1 = wb(q + 2); a2 = wb(q + 3); call(GA_initnew, GA_demo1);
    }
    case GA_demo1: { G.usergame = 0; G.demoplay = 1; pc = GA_act; }
    case GA_initnew: { // skill episode map
      var s = min(a0, 4); var e = a1; var m = max(a2, 1); G.paused = 0;
      if (G.ultimate != 0) { if (e == 0) { e = 4; } } else { e = clamp(e, 1, 3); } if (G.shareware != 0) { e = min(e, 1); }
      if (G.commercial == 0) { m = min(m, 9); }
      rndx = 0; G.drnd = 0; G.respawnm = i32(s == 4 || G.respawnparm != 0); G.fast = G.fastparm;
      if (G.fastparm != 0 || (s == 4 && G.skill != 4)) { for (var i = 477; i <= 489; i++) { G.states[i].tics = G.states[i].tics >> 1u; } G.mspeed[MT_baron_shot] = 20 * FU; G.mspeed[MT_cacodemon_shot] = 20 * FU; G.mspeed[MT_imp_shot] = 20 * FU; }
      else if (s != 4 && G.skill == 4) { for (var i = 477; i <= 489; i++) { G.states[i].tics = G.states[i].tics << 1u; } G.mspeed[MT_baron_shot] = 15 * FU; G.mspeed[MT_cacodemon_shot] = 10 * FU; G.mspeed[MT_imp_shot] = 10 * FU; }
      for (var i = 0; i < 4; i++) { G.pl[i].pst = 2; }
      G.usergame = 1; G.demoplay = 0; G.amactive = 0; G.viewactive = 1; G.episode = e; G.map = m; G.skill = s; skylump(); pc = GA_loadlevel;
    }
    case GA_loadlevel: {
      G.phase = 0; G.wipe = 1; G.action = 0;
      for (var i = 0; i < 4; i++) { if (G.pl[i].ingame != 0 && G.pl[i].pst == 1) { G.pl[i].pst = 2; } for (var k = 0; k < 4; k++) { G.pl[i].frags[k] = 0; } G.pl[i].turbo = 0; }
      a0 = 0; call(LOADPC, GA_loaded);
    }
    case GA_loaded: {
      if (G.st_first == 1) { st_start(); } G.displayp = G.consolep; G.action = 0; for (var i = 0; i < 256; i++) { G.keys[i] = 0; } G.mbtn = 0; G.mdx = 0; G.mdy = 0; G.sendpause = 0; G.sendsave = 0; G.paused = 0; ret(0);
    }
    case GA_cmds: {
      let p = top(0); if (p == 4) { sp -= 1; pc = GA_special; break; } stk[sp - 1] = p + 1; if (G.pl[p].ingame == 0) { break; }
      if (p == G.consolep) { G.pl[p].fwd = G.c_fwd; G.pl[p].side = G.c_side; G.pl[p].turn = G.c_turn; G.pl[p].buttons = G.c_btn; } else { G.pl[p].fwd = 0; G.pl[p].side = 0; G.pl[p].turn = 0; G.pl[p].buttons = 0; }
      if (G.demoplay != 0) {
        let q = G.demopos; var f = 128; if (q < G.demoend) { f = wb(q); }
        if (f == 128) {
          if ((P.v[PV_FLAGS] & 16) != 0) { G.quit = 1; sp -= 1; pc = GA_tic; return false; }
          G.demoplay = 0; G.netgame = 0; G.deathmatch = 0; for (var i = 1; i < 4; i++) { G.pl[i].ingame = 0; } G.respawnparm = 0; G.fastparm = 0; G.nomon = 0; G.consolep = 0; G.advancedemo = 1;
        } else { G.pl[p].fwd = (f << 24u) >> 24u; G.pl[p].side = (wb(q + 1) << 24u) >> 24u; G.pl[p].turn = (wb(q + 2) << 24u) >> 16u; G.pl[p].buttons = wb(q + 3); G.demopos = q + 4; }
      }
      if (G.pl[p].fwd > 50) { G.pl[p].turbo = 1; }
      if ((G.gametic & 31) == 0 && ((G.gametic >> 5u) & 3) == p && G.pl[p].turbo != 0) { // "Green:  is turbo!"
        tstart(CUSTOM); tadd(CUSTOM, TX_chat_player_0 + p); let o = G.txo[TX_turbo]; for (var j = 2; j < G.txl[TX_turbo]; j++) { tput(CUSTOM, G.heap[o + j]); } say(CUSTOM); G.pl[p].turbo = 0;
      }
    }
    case GA_special: {
      for (var p = 0; p < 4; p++) { let b = G.pl[p].buttons; if (G.pl[p].ingame == 0 || (b & 128) == 0) { continue; } if ((b & 3) == 1) { G.paused ^= 1; } else if ((b & 3) == 2) { G.savebusy = (b >> 2u) & 7; G.action = ACTN_SAVEGAME; } }
      switch (G.phase) {
        case 0: { pc = GA_afterlevel; if (G.paused == 0 && !(G.menu != 0 && G.netgame == 0 && G.demoplay == 0 && G.pl[G.consolep].viewz != 1)) { pc = PC_level; } }
        case 1: { wi_tick(); pc = GA_ticend; } case 2: { f_tick(); pc = GA_ticend; }
        default: { G.pagetic -= 1; if (G.pagetic < 0) { G.advancedemo = 1; } pc = GA_ticend; }
      }
    }
    case GA_afterlevel: {
      if (G.am_stopped != 0) { G.am_stopped = 0; cheatkey(0); }
      if ((P.v[PV_FLAGS] & 2) == 0 && G.sqn > 0) { call(SNDPC, GA_afterlevel2); break; }
      pc = GA_afterlevel2;
    }
    case GA_afterlevel2: { if ((P.v[PV_FLAGS] & 2) == 0) { st_tick(); am_tick(); hu_tick(); } pc = GA_ticend; }
    case GA_ticend: {
      G.gametic += 1; pc = GA_ticend2;
      if (G.phase == 0 && (P.v[PV_FLAGS] & 1) != 0) { call(HASHPC, GA_ticend2); }
    }
    case GA_ticend2: {
      pc = GA_tic; if ((P.v[PV_FLAGS] & 2) != 0 || G.gametic == 1) { break; }
      if ((P.v[PV_FLAGS] & 4) != 0 || G.ticsleft <= 0) { call(DRAWPC, GA_tic); }
    }
    default: { fail(41, pc); return false; }
  }
  return true;
}
@compute @workgroup_size(1)
fn main() {
  O[2] = u32(G.error); O[3] = u32(G.errarg);
  if (G.pc == 0 || G.pc >= 500 || G.error != 0) { return; }
  restore(); var n = P.v[PV_STEPS];
  while (pc < 500 && n > 0 && G.error == 0) { n -= 1; let go = gstep(); if (sqn > 0) { sndflush(); } if (!go) { break; } }
  save(); O[0] = u32(G.hashcount); O[1] = u32(G.quit); O[2] = u32(G.error); O[3] = u32(G.errarg); O[4] = u32(G.gametic); O[5] = u32(G.ticsleft); O[6] = u32(G.seq); O[7] = u32(pc); O[9] = u32(G.frames); O[15] = u32(G.evdone);
}
