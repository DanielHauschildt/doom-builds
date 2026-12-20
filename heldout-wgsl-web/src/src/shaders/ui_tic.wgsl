// ui_tic.wgsl — tic part C: requests of the simulation, status bar / automap / message tickers, intermission and
// finale tickers, the game clock (spec 10 §1.4, §2.2, §3.4, §5.2, §6.1, §6.3; spec 01 §3.1 step 7-8). GPLv2.

// ---------------------------------------------------------------- status bar (spec 10 §1.4)
fn st_start() {
  let p = local_player();
  gs.ui.st_firsttime = 1; gs.ui.st_statusbaron = 1; gs.ui.st_faceindex = 0; gs.ui.st_oldhealth = -1;
  gs.ui.st_palette = -1; scr.palette = 0;
  for (var i = 0; i < 9; i++) { gs.ui.st_oldweaponsowned[i] = gs.players[p].weaponowned[i]; }
  for (var i = 0; i < 3; i++) { gs.ui.st_keyboxes[i] = -1; gs.ui.st_old_keys[i] = -1; }
  for (var i = 0; i < 6; i++) { gs.ui.st_old_arms[i] = -1; }
  gs.ui.st_old_face = -1; gs.ui.st_old_armsbg = -1;
}
fn st_pain_offset(p: i32) -> i32 {
  var h = gs.players[p].health; if (h > 100) { h = 100; }
  if (h != gs.ui.st_painhealth) { gs.ui.st_lastcalc = 8 * (((100 - h) * 5) / 101); gs.ui.st_painhealth = h; }
  return gs.ui.st_lastcalc;
}
fn st_update_face(p: i32) {
  let pl = gs.players[p];
  if (gs.ui.st_priority < 10) {
    if (pl.health == 0) { gs.ui.st_priority = 9; gs.ui.st_faceindex = 41; gs.ui.st_facecount = 1; }
  }
  if (gs.ui.st_priority < 9) {
    if (pl.bonuscount != 0) {
      var grin = false;
      for (var i = 0; i < 9; i++) {
        if (gs.ui.st_oldweaponsowned[i] != pl.weaponowned[i]) { grin = true; gs.ui.st_oldweaponsowned[i] = pl.weaponowned[i]; }
      }
      if (grin) { gs.ui.st_priority = 8; gs.ui.st_facecount = 70; gs.ui.st_faceindex = st_pain_offset(p) + 6; }
    }
  }
  if (gs.ui.st_priority < 8) {
    if (pl.damagecount != 0 && pl.attacker >= 0 && pl.attacker != pl.mo) {
      gs.ui.st_priority = 7;
      if (pl.health - gs.ui.st_oldhealth > 20) {
        gs.ui.st_facecount = 35; gs.ui.st_faceindex = st_pain_offset(p) + 5;
      } else {
        let mo = pl.mo; let a = pl.attacker;
        var ma = 0u; var bx = 0; var by = 0; var mx = 0; var my = 0;
        if (mo >= 0) { ma = gs.mobjs[mo].angle; mx = gs.mobjs[mo].x; my = gs.mobjs[mo].y; }
        bx = gs.mobjs[a].x; by = gs.mobjs[a].y;
        let bad = point_to_angle2(mx, my, bx, by);
        var diff = 0u; var turn_a = false;
        if (bad > ma) { diff = bad - ma; turn_a = diff > ANG180; } else { diff = ma - bad; turn_a = diff <= ANG180; }
        gs.ui.st_facecount = 35; gs.ui.st_faceindex = st_pain_offset(p);
        if (diff < ANG45) { gs.ui.st_faceindex += 7; }
        else if (turn_a) { gs.ui.st_faceindex += 3; }
        else { gs.ui.st_faceindex += 4; }
      }
    }
  }
  if (gs.ui.st_priority < 7) {
    if (pl.damagecount != 0) {
      if (pl.health - gs.ui.st_oldhealth > 20) { gs.ui.st_priority = 7; gs.ui.st_facecount = 35; gs.ui.st_faceindex = st_pain_offset(p) + 5; }
      else { gs.ui.st_priority = 6; gs.ui.st_facecount = 35; gs.ui.st_faceindex = st_pain_offset(p) + 7; }
    }
  }
  if (gs.ui.st_priority < 6) {
    if (pl.attackdown != 0) {
      if (gs.ui.st_lastattackdown == -1) { gs.ui.st_lastattackdown = 70; }
      else {
        gs.ui.st_lastattackdown -= 1;
        if (gs.ui.st_lastattackdown == 0) {
          gs.ui.st_priority = 5; gs.ui.st_faceindex = st_pain_offset(p) + 7; gs.ui.st_facecount = 1; gs.ui.st_lastattackdown = 1;
        }
      }
    } else { gs.ui.st_lastattackdown = -1; }
  }
  if (gs.ui.st_priority < 5) {
    if ((pl.cheats & CF_GODMODE) != 0 || pl.powers[PW_INVULNERABILITY] != 0) {
      gs.ui.st_priority = 4; gs.ui.st_faceindex = 40; gs.ui.st_facecount = 1;
    }
  }
  if (gs.ui.st_facecount == 0) {
    gs.ui.st_faceindex = st_pain_offset(p) + (gs.ui.st_randomnumber % 3);
    gs.ui.st_facecount = 17; gs.ui.st_priority = 0;
  }
  gs.ui.st_facecount -= 1;
}
fn st_ticker() {
  let p = local_player();
  snd_flush();
  gs.ui.st_randomnumber = m_random();
  // keys, frags, face
  for (var i = 0; i < 3; i++) {
    gs.ui.st_keyboxes[i] = select(-1, i, gs.players[p].cards[i] != 0);
    if (gs.players[p].cards[i + 3] != 0) { gs.ui.st_keyboxes[i] = i + 3; }
  }
  st_update_face(p);
  var f = 0;
  for (var i = 0; i < 4; i++) { if (i != p) { f += gs.players[p].frags[i]; } else { f -= gs.players[p].frags[i]; } }
  gs.ui.st_fragscount = f;
  gs.ui.st_oldhealth = gs.players[p].health;
}

// ---------------------------------------------------------------- messages (spec 10 §2)
fn hu_start() {
  gs.ui.message_on = 0; gs.ui.msg_priority = 0; gs.ui.msg_nottobe = 0; gs.ui.chat_on = 0;
  gs.ui.hu_msglen = 0; gs.ui.chat_len = 0;
  for (var i = 0; i < 4; i++) { gs.ui.chat_inlen[i] = 0; }
  // map title
  var t = -1;
  if (commercial()) { if (gs.g.gamemap >= 1 && gs.g.gamemap <= 32) { t = TXT_TITLE_MAP01 + gs.g.gamemap - 1; } }
  else if (gs.g.gameepisode == 5) { t = TXT_TITLE_EPISODE_5; }
  else if (gs.g.gameepisode >= 1 && gs.g.gameepisode <= 4 && gs.g.gamemap >= 1 && gs.g.gamemap <= 9) {
    t = TXT_TITLE_E1M1 + (gs.g.gameepisode - 1) * 9 + gs.g.gamemap - 1;
  }
  gs.ui.hu_titlelen = 0;
  if (t >= 0) { for (var i = 0; i < min(text_len(t), 80); i++) { gs.ui.hu_title[i] = text_char(t, i); gs.ui.hu_titlelen = i + 1; } }
}
fn hm_add(c: i32) { if (gs.ui.hu_msglen < 80) { gs.ui.hu_msg[gs.ui.hu_msglen] = c; gs.ui.hu_msglen += 1; } }
fn hm_text(t: i32) { for (var i = 0; i < min(text_len(t), 200); i++) { hm_add(text_char(t, i)); } }
fn hm_dec(v: i32) {
  var digits: array<i32, 12>; var n = 0; var u = u32(iabs(v));
  if (v < 0) { hm_add(45); }
  for (var k = 0; k < 11; k++) { digits[n] = i32(u % 10u); n++; u = u / 10u; if (u == 0u) { break; } }
  for (var k = n - 1; k >= 0; k--) { hm_add(48 + digits[k]); }
}
fn hm_hex(v: i32) {
  var digits: array<i32, 8>; var n = 0; var u = u32(v);
  for (var k = 0; k < 8; k++) { digits[n] = i32(u & 15u); n++; u = u >> 4u; if (u == 0u) { break; } }
  for (var k = n - 1; k >= 0; k--) { let d = digits[k]; hm_add(select(87 + d, 48 + d, d < 10)); }
}
// text with %s %d %x filled in
fn hm_format(t: i32, a0: i32, a1: i32, a2: i32, s: i32) {
  var args = array<i32, 3>(a0, a1, a2); var ai = 0;
  let n = min(text_len(t), 200);
  for (var i = 0; i < n; i++) {
    let c = text_char(t, i);
    if (c == 37 && i + 1 < n) {
      let k = text_char(t, i + 1);
      if (k == 100) { hm_dec(args[min(ai, 2)]); ai++; i++; continue; }
      if (k == 120) { hm_hex(args[min(ai, 2)]); ai++; i++; continue; }
      if (k == 115) { if (s >= 0) { hm_text(s); } i++; continue; }
    }
    hm_add(c);
  }
}
// the waiting message of the local player becomes the line (HUlib_addMessageToSText)
fn hu_take_message(p: i32) -> bool {
  let m = gs.players[p].message;
  gs.ui.hu_msglen = 0;
  if (m >= 0) { hm_format(m, gs.players[p].msgarg[0], gs.players[p].msgarg[1], gs.players[p].msgarg[2], -1); return true; }
  switch (m) {
    case -2: { hm_format(TXT_CHEAT_POSITION, gs.players[p].msgarg[0], gs.players[p].msgarg[1], gs.players[p].msgarg[2], -1); }
    case -3: { hm_format(TXT_TURBO, 0, 0, 0, TXT_CHAT_PLAYER_0 + clamp(gs.players[p].msgarg[0], 0, 3)); }
    case -4: {   // "Player n left the game" (spec 01 §10.5)
      var a = array<i32, 7>(80, 108, 97, 121, 101, 114, 32); for (var i = 0; i < 7; i++) { hm_add(a[i]); }
      hm_dec(gs.players[p].msgarg[0]);
      var b = array<i32, 14>(32, 108, 101, 102, 116, 32, 116, 104, 101, 32, 103, 97, 109, 101); for (var i = 0; i < 14; i++) { hm_add(b[i]); }
    }
    case -5: { hm_text(TXT_SCREENSHOT); }
    case -6: { hm_text(TXT_GAMMA_0 + clamp(gs.players[p].msgarg[0], 0, 4)); }
    case -20: { hm_text(TXT_MARKED_SPOT); hm_add(32); hm_dec(gs.players[p].msgarg[0]); }
    case -21: { for (var i = 0; i < gs.ui.hu_extralen; i++) { hm_add(gs.ui.hu_extra[i]); } }
    default: { return false; }
  }
  return true;
}
fn hu_ticker() {
  let p = local_player();
  if (gs.ui.message_counter != 0) {
    gs.ui.message_counter -= 1;
    if (gs.ui.message_counter == 0) { gs.ui.message_on = 0; gs.ui.msg_nottobe = 0; }
  }
  if (gs.ui.showmessages != 0 || gs.ui.msg_priority != 0) {
    let m = gs.players[p].message;
    if (m != -1 && (gs.ui.msg_nottobe == 0 || gs.ui.msg_priority != 0)) {
      hu_take_message(p);
      gs.players[p].message = -1;
      gs.ui.message_on = 1; gs.ui.message_counter = 140;
      gs.ui.msg_nottobe = gs.ui.msg_priority; gs.ui.msg_priority = 0;
    }
  }
  // receiving chat (spec 10 §2.5)
  if (gs.g.netgame != 0) {
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      var c = gs.players[i].cmd_chat;
      if (i != p && c != 0) {
        if (c <= 5) { gs.ui.chat_dest[i] = c; }
        else {
          if (c >= 97 && c <= 122) { c -= 32; }
          if (c >= 32 && c <= 95) { if (gs.ui.chat_inlen[i] < 80) { gs.ui.chat_in[i * 80 + gs.ui.chat_inlen[i]] = c; gs.ui.chat_inlen[i] += 1; } }
          else if (c == 127) { if (gs.ui.chat_inlen[i] > 0) { gs.ui.chat_inlen[i] -= 1; } }
          else if (c == 13) {
            if (gs.ui.chat_inlen[i] != 0 && (gs.ui.chat_dest[i] == p + 1 || gs.ui.chat_dest[i] == 5)) {
              gs.ui.hu_msglen = 0; hm_text(TXT_CHAT_PLAYER_0 + i);
              for (var k = 0; k < gs.ui.chat_inlen[i]; k++) { hm_add(gs.ui.chat_in[i * 80 + k]); }
              gs.ui.msg_nottobe = 1; gs.ui.message_on = 1; gs.ui.message_counter = 140;
              s_start(-1, select(SFX_TINK, SFX_RADIO, commercial()));
            }
            gs.ui.chat_inlen[i] = 0;
          }
        }
        gs.players[i].cmd_chat = 0;
      }
    }
  }
}

// ---------------------------------------------------------------- automap (spec 10 §3.2, §3.4)
fn am_ticker() {
  if (gs.ui.automapactive == 0) { return; }
  let mo = gs.players[gs.ui.am_plr].mo;
  if (gs.ui.am_follow != 0 && mo >= 0) {
    let px = gs.mobjs[mo].x; let py = gs.mobjs[mo].y;
    if (gs.ui.oldloc_x != px || gs.ui.oldloc_y != py) {
      gs.ui.m_x = ftom(mtof(px)) - gs.ui.m_w / 2; gs.ui.m_y = ftom(mtof(py)) - gs.ui.m_h / 2;
      gs.ui.m_x2 = gs.ui.m_x + gs.ui.m_w; gs.ui.m_y2 = gs.ui.m_y + gs.ui.m_h;
      gs.ui.oldloc_x = px; gs.ui.oldloc_y = py;
    }
  }
  if (gs.ui.ftom_zoommul != 65536) {
    gs.ui.scale_mtof = fixmul(gs.ui.scale_mtof, gs.ui.mtof_zoommul);
    gs.ui.scale_ftom = fixdiv(65536, gs.ui.scale_mtof);
    if (gs.ui.scale_mtof < gs.ui.min_scale_mtof) { gs.ui.scale_mtof = gs.ui.min_scale_mtof; gs.ui.scale_ftom = fixdiv(65536, gs.ui.scale_mtof); }
    else if (gs.ui.scale_mtof > gs.ui.max_scale_mtof) { gs.ui.scale_mtof = gs.ui.max_scale_mtof; gs.ui.scale_ftom = fixdiv(65536, gs.ui.scale_mtof); }
    am_activate_new_scale();
  }
  if (gs.ui.paninc_x != 0 || gs.ui.paninc_y != 0) {
    gs.ui.am_follow = 0; gs.ui.oldloc_x = MAXINT;
    gs.ui.m_x += gs.ui.paninc_x; gs.ui.m_y += gs.ui.paninc_y;
    if (gs.ui.m_x + gs.ui.m_w / 2 > gs.ui.am_max_x) { gs.ui.m_x = gs.ui.am_max_x - gs.ui.m_w / 2; }
    else if (gs.ui.m_x + gs.ui.m_w / 2 < gs.ui.am_min_x) { gs.ui.m_x = gs.ui.am_min_x - gs.ui.m_w / 2; }
    if (gs.ui.m_y + gs.ui.m_h / 2 > gs.ui.am_max_y) { gs.ui.m_y = gs.ui.am_max_y - gs.ui.m_h / 2; }
    else if (gs.ui.m_y + gs.ui.m_h / 2 < gs.ui.am_min_y) { gs.ui.m_y = gs.ui.am_min_y - gs.ui.m_h / 2; }
    gs.ui.m_x2 = gs.ui.m_x + gs.ui.m_w; gs.ui.m_y2 = gs.ui.m_y + gs.ui.m_h;
  }
}

// ---------------------------------------------------------------- intermission (spec 10 §5)
const WI_STATCOUNT: i32 = 0; const WI_SHOWNEXTLOC: i32 = 1; const WI_NOSTATE: i32 = -1;
fn wi_anim_count(e: i32) -> i32 { if (e == 0) { return 10; } if (e == 1) { return 9; } if (e == 2) { return 6; } return 0; }
fn wi_anim_period(e: i32, j: i32) -> i32 { if (e == 2 && j == 5) { return 8; } if (e == 1 && j < 7) { return 8; } if (e == 1 && j == 8) { return 8; } return 11; }
fn wi_anim_n(e: i32, j: i32) -> i32 { if (e == 1 && j != 7) { return 1; } return 3; }
fn wi_init_anims() {
  if (commercial() || gs.ui.wi_epsd > 2) { return; }
  let e = gs.ui.wi_epsd;
  for (var j = 0; j < wi_anim_count(e); j++) {
    gs.ui.anim_ctr[j] = -1;
    if (e == 1) { gs.ui.anim_next[j] = gs.ui.wi_bcnt + 1; }
    else { snd_flush(); gs.ui.anim_next[j] = gs.ui.wi_bcnt + 1 + (m_random() % wi_anim_period(e, j)); }
  }
}
fn wi_update_anims() {
  if (commercial() || gs.ui.wi_epsd > 2) { return; }
  let e = gs.ui.wi_epsd;
  for (var j = 0; j < wi_anim_count(e); j++) {
    if (gs.ui.wi_bcnt == gs.ui.anim_next[j]) {
      if (e != 1) {
        gs.ui.anim_ctr[j] += 1; if (gs.ui.anim_ctr[j] >= 3) { gs.ui.anim_ctr[j] = 0; }
        gs.ui.anim_next[j] = gs.ui.wi_bcnt + wi_anim_period(e, j);
      } else {
        var lvl = j + 1; if (j >= 7) { lvl = 8; }
        if (!(gs.ui.wi_state == WI_STATCOUNT && j == 7) && gs.g.wm_next == lvl) {
          gs.ui.anim_ctr[j] += 1; if (gs.ui.anim_ctr[j] == wi_anim_n(e, j)) { gs.ui.anim_ctr[j] -= 1; }
          gs.ui.anim_next[j] = gs.ui.wi_bcnt + wi_anim_period(e, j);
        }
      }
    }
  }
}
fn wi_frag_sum(p: i32) -> i32 {
  var f = 0;
  for (var i = 0; i < 4; i++) { if (gs.g.playeringame[i] != 0 && i != p) { f += gs.g.wm_frags[p * 4 + i]; } }
  return f - gs.g.wm_frags[p * 4 + p];
}
fn wi_start() {
  gs.ui.wi_accel = 0; gs.ui.wi_cnt = 0; gs.ui.wi_bcnt = 0; gs.ui.wi_me = gs.g.wm_pnum;
  gs.ui.wi_maxkills = select(gs.g.wm_maxkills, 1, gs.g.wm_maxkills == 0);
  gs.ui.wi_maxitems = select(gs.g.wm_maxitems, 1, gs.g.wm_maxitems == 0);
  gs.ui.wi_maxsecret = select(gs.g.wm_maxsecret, 1, gs.g.wm_maxsecret == 0);
  gs.ui.wi_epsd = gs.g.wm_epsd;
  if (hdr(H_GAMEMODE) != 2 && gs.ui.wi_epsd > 2) { gs.ui.wi_epsd -= 3; }
  gs.ui.st_palette = -1; scr.palette = 0;
  gs.ui.wi_state = WI_STATCOUNT;
  if (gs.g.deathmatch != 0) {
    gs.ui.dm_state = 1; gs.ui.cnt_pause = 35;
    for (var i = 0; i < 4; i++) { for (var j = 0; j < 4; j++) { gs.ui.dm_frags[i * 4 + j] = 0; } gs.ui.dm_totals[i] = 0; }
  } else if (gs.g.netgame != 0) {
    gs.ui.ng_state = 1; gs.ui.cnt_pause = 35;
    var d = 0;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      gs.ui.cnt_kills[i] = 0; gs.ui.cnt_items[i] = 0; gs.ui.cnt_secret[i] = 0; gs.ui.cnt_frags[i] = 0;
      d += wi_frag_sum(i);
    }
    gs.ui.wi_dofrags = select(0, 1, gs.ui.wi_dofrags + d != 0);
  } else {
    gs.ui.sp_state = 1;
    gs.ui.cnt_kills[0] = -1; gs.ui.cnt_items[0] = -1; gs.ui.cnt_secret[0] = -1; gs.ui.cnt_time = -1; gs.ui.cnt_par = -1;
    gs.ui.cnt_pause = 35;
  }
  wi_init_anims();
}
fn wi_init_no_state() { gs.ui.wi_state = WI_NOSTATE; gs.ui.wi_accel = 0; gs.ui.wi_cnt = 10; }
fn wi_init_show_next_loc() { gs.ui.wi_state = WI_SHOWNEXTLOC; gs.ui.wi_accel = 0; gs.ui.wi_cnt = 140; wi_init_anims(); }
fn wi_next_phase() { if (commercial()) { wi_init_no_state(); } else { wi_init_show_next_loc(); } }
fn pct(v: i32, m: i32) -> i32 { return (v * 100) / m; }

fn wi_update_stats() {
  let me = gs.ui.wi_me;
  let gk = pct(gs.g.wm_skills[me], gs.ui.wi_maxkills); let gi = pct(gs.g.wm_sitems[me], gs.ui.wi_maxitems);
  let gsc = pct(gs.g.wm_ssecret[me], gs.ui.wi_maxsecret); let gt = gs.g.wm_stime[me] / 35; let gp = gs.g.wm_partime / 35;
  if (gs.ui.wi_accel != 0 && gs.ui.sp_state != 10) {
    gs.ui.wi_accel = 0;
    gs.ui.cnt_kills[0] = gk; gs.ui.cnt_items[0] = gi; gs.ui.cnt_secret[0] = gsc; gs.ui.cnt_time = gt;
    if (gs.g.wm_partime != -1) { gs.ui.cnt_par = gp; }
    s_start(-1, SFX_BAREXP); gs.ui.sp_state = 10;
  }
  let st = gs.ui.sp_state;
  if (st == 2) {
    gs.ui.cnt_kills[0] += 2; if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    if (gs.ui.cnt_kills[0] >= gk) { gs.ui.cnt_kills[0] = gk; s_start(-1, SFX_BAREXP); gs.ui.sp_state += 1; }
  } else if (st == 4) {
    gs.ui.cnt_items[0] += 2; if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    if (gs.ui.cnt_items[0] >= gi) { gs.ui.cnt_items[0] = gi; s_start(-1, SFX_BAREXP); gs.ui.sp_state += 1; }
  } else if (st == 6) {
    gs.ui.cnt_secret[0] += 2; if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    if (gs.ui.cnt_secret[0] >= gsc) { gs.ui.cnt_secret[0] = gsc; s_start(-1, SFX_BAREXP); gs.ui.sp_state += 1; }
  } else if (st == 8) {
    if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    gs.ui.cnt_time += 3; if (gs.ui.cnt_time >= gt) { gs.ui.cnt_time = gt; }
    gs.ui.cnt_par += 3;
    if (gs.ui.cnt_par >= gp) {
      gs.ui.cnt_par = gp;
      if (gs.ui.cnt_time >= gt) { s_start(-1, SFX_BAREXP); gs.ui.sp_state += 1; }
    }
  } else if (st == 10) {
    if (gs.ui.wi_accel != 0) { s_start(-1, SFX_SGCOCK); wi_next_phase(); }
  } else if ((st & 1) != 0) {
    gs.ui.cnt_pause -= 1;
    if (gs.ui.cnt_pause == 0) { gs.ui.sp_state += 1; gs.ui.cnt_pause = 35; }
  }
}
fn wi_update_netgame_stats() {
  if (gs.ui.wi_accel != 0 && gs.ui.ng_state != 10) {
    gs.ui.wi_accel = 0;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      gs.ui.cnt_kills[i] = pct(gs.g.wm_skills[i], gs.ui.wi_maxkills); gs.ui.cnt_items[i] = pct(gs.g.wm_sitems[i], gs.ui.wi_maxitems);
      gs.ui.cnt_secret[i] = pct(gs.g.wm_ssecret[i], gs.ui.wi_maxsecret);
      if (gs.ui.wi_dofrags != 0) { gs.ui.cnt_frags[i] = wi_frag_sum(i); }
    }
    s_start(-1, SFX_BAREXP); gs.ui.ng_state = 10;
  }
  let st = gs.ui.ng_state;
  if (st == 2 || st == 4 || st == 6) {
    if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    var still = false;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      if (st == 2) {
        let g = pct(gs.g.wm_skills[i], gs.ui.wi_maxkills); gs.ui.cnt_kills[i] += 2;
        if (gs.ui.cnt_kills[i] >= g) { gs.ui.cnt_kills[i] = g; } else { still = true; }
      } else if (st == 4) {
        let g = pct(gs.g.wm_sitems[i], gs.ui.wi_maxitems); gs.ui.cnt_items[i] += 2;
        if (gs.ui.cnt_items[i] >= g) { gs.ui.cnt_items[i] = g; } else { still = true; }
      } else {
        let g = pct(gs.g.wm_ssecret[i], gs.ui.wi_maxsecret); gs.ui.cnt_secret[i] += 2;
        if (gs.ui.cnt_secret[i] >= g) { gs.ui.cnt_secret[i] = g; } else { still = true; }
      }
    }
    if (!still) {
      s_start(-1, SFX_BAREXP);
      if (st == 6) { gs.ui.ng_state += 1 + 2 * select(1, 0, gs.ui.wi_dofrags != 0); } else { gs.ui.ng_state += 1; }
    }
  } else if (st == 8) {
    if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    var still = false;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      gs.ui.cnt_frags[i] += 1;
      let f = wi_frag_sum(i);
      if (gs.ui.cnt_frags[i] >= f) { gs.ui.cnt_frags[i] = f; } else { still = true; }
    }
    if (!still) { s_start(-1, SFX_PLDETH); gs.ui.ng_state += 1; }
  } else if (st == 10) {
    if (gs.ui.wi_accel != 0) { s_start(-1, SFX_SGCOCK); wi_next_phase(); }
  } else if ((st & 1) != 0) {
    gs.ui.cnt_pause -= 1;
    if (gs.ui.cnt_pause == 0) { gs.ui.ng_state += 1; gs.ui.cnt_pause = 35; }
  }
}
fn wi_update_dm_stats() {
  if (gs.ui.wi_accel != 0 && gs.ui.dm_state != 4) {
    gs.ui.wi_accel = 0;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      for (var j = 0; j < 4; j++) { if (gs.g.playeringame[j] != 0) { gs.ui.dm_frags[i * 4 + j] = gs.g.wm_frags[i * 4 + j]; } }
      gs.ui.dm_totals[i] = wi_frag_sum(i);
    }
    s_start(-1, SFX_BAREXP); gs.ui.dm_state = 4;
  }
  let st = gs.ui.dm_state;
  if (st == 2) {
    if ((gs.ui.wi_bcnt & 3) == 0) { s_start(-1, SFX_PISTOL); }
    var still = false;
    for (var i = 0; i < 4; i++) {
      if (gs.g.playeringame[i] == 0) { continue; }
      for (var j = 0; j < 4; j++) {
        if (gs.g.playeringame[j] == 0) { continue; }
        let k = i * 4 + j;
        if (gs.ui.dm_frags[k] != gs.g.wm_frags[k]) {
          if (gs.g.wm_frags[k] < 0) { gs.ui.dm_frags[k] -= 1; } else { gs.ui.dm_frags[k] += 1; }
          gs.ui.dm_frags[k] = clamp(gs.ui.dm_frags[k], -99, 99);
          still = true;
        }
      }
      gs.ui.dm_totals[i] = clamp(wi_frag_sum(i), -99, 99);
    }
    if (!still) { s_start(-1, SFX_BAREXP); gs.ui.dm_state += 1; }
  } else if (st == 4) {
    if (gs.ui.wi_accel != 0) { s_start(-1, SFX_SLOP); wi_next_phase(); }
  } else if ((st & 1) != 0) {
    gs.ui.cnt_pause -= 1;
    if (gs.ui.cnt_pause == 0) { gs.ui.dm_state += 1; gs.ui.cnt_pause = 35; }
  }
}
fn wi_ticker() {
  gs.ui.wi_bcnt += 1;
  if (gs.ui.wi_bcnt == 1) { gs.g.req_music = select(MUS_INTER, MUS_DM2INT, commercial()) + 0x10000; }
  // buttons (spec 10 §5.2 step 2)
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] == 0) { continue; }
    let b = gs.players[i].cmd_buttons;
    if ((b & BT_ATTACK) != 0) { if (gs.players[i].attackdown == 0) { gs.ui.wi_accel = 1; } gs.players[i].attackdown = 1; }
    else { gs.players[i].attackdown = 0; }
    if ((b & BT_USE) != 0) { if (gs.players[i].usedown == 0) { gs.ui.wi_accel = 1; } gs.players[i].usedown = 1; }
    else { gs.players[i].usedown = 0; }
  }
  switch (gs.ui.wi_state) {
    case 0: {
      wi_update_anims();
      if (gs.g.deathmatch != 0) { wi_update_dm_stats(); } else if (gs.g.netgame != 0) { wi_update_netgame_stats(); } else { wi_update_stats(); }
    }
    case 1: {
      wi_update_anims();
      gs.ui.wi_cnt -= 1;
      if (gs.ui.wi_cnt == 0 || gs.ui.wi_accel != 0) { wi_init_no_state(); }
      else { gs.ui.snl_pointeron = select(0, 1, (gs.ui.wi_cnt & 31) < 20); }
    }
    default: {
      wi_update_anims();
      gs.ui.wi_cnt -= 1;
      if (gs.ui.wi_cnt == 0) {
        if (g_world_done()) { f_start_finale(); }
      }
    }
  }
}

// ---------------------------------------------------------------- finale (spec 10 §6)
fn f_start_finale() {
  gs.g.gameaction = GA_NOTHING; gs.g.gamestate = GS_FINALE; gs.g.viewactive = 0; gs.ui.automapactive = 0;
  gs.ui.st_palette = -1; scr.palette = 0;
  if (commercial()) {
    gs.g.req_music = MUS_READ_M + 0x10000;
    switch (gs.g.gamemap) {
      case 11: { gs.ui.f_text = TXT_FINALE_MAP11; gs.ui.f_flat = G_RROCK14; }
      case 20: { gs.ui.f_text = TXT_FINALE_MAP20; gs.ui.f_flat = G_RROCK07; }
      case 30: { gs.ui.f_text = TXT_FINALE_MAP30; gs.ui.f_flat = G_RROCK17; }
      case 15: { gs.ui.f_text = TXT_FINALE_MAP15; gs.ui.f_flat = G_RROCK13; }
      case 31: { gs.ui.f_text = TXT_FINALE_MAP31; gs.ui.f_flat = G_RROCK19; }
      default: { gs.ui.f_text = TXT_FINALE_MAP06; gs.ui.f_flat = G_SLIME16; }
    }
  } else {
    gs.g.req_music = MUS_VICTOR + 0x10000;
    switch (gs.g.gameepisode) {
      case 2: { gs.ui.f_text = TXT_FINALE_E2; gs.ui.f_flat = G_SFLR6_1; }
      case 3: { gs.ui.f_text = TXT_FINALE_E3; gs.ui.f_flat = G_MFLR8_4; }
      case 4: { gs.ui.f_text = TXT_FINALE_E4; gs.ui.f_flat = G_MFLR8_3; }
      default: { gs.ui.f_text = TXT_FINALE_E1; gs.ui.f_flat = G_FLOOR4_8; }
    }
  }
  gs.ui.f_stage = 0; gs.ui.f_count = 0;
}
fn cast_type(n: i32) -> i32 {
  var t = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT,
    MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER);
  return t[clamp(n, 0, 16)];
}
fn f_start_cast() {
  gs.ui.wipegamestate = -1;
  gs.ui.cast_num = 0;
  gs.ui.cast_state = mi(cast_type(0), MI_SEESTATE);
  gs.ui.cast_tics = st_tics(gs.ui.cast_state);
  gs.ui.cast_death = 0; gs.ui.f_stage = 2; gs.ui.cast_frames = 0; gs.ui.cast_onmelee = 0; gs.ui.cast_attacking = 0;
  gs.g.req_music = MUS_EVIL + 0x10000;
}
fn cast_sound(st: i32) -> i32 {
  switch (st) {
    case 154: { return SFX_DSHTGN; } case 185: { return SFX_PISTOL; } case 218: { return SFX_SHOTGN; } case 256: { return SFX_VILATK; }
    case 336: { return SFX_SKESWG; } case 338: { return SFX_SKEPCH; } case 340: { return SFX_SKEATK; }
    case 377, 380, 383: { return SFX_FIRSHT; } case 417, 418, 419: { return SFX_SHOTGN; } case 454: { return SFX_CLAW; }
    case 486: { return SFX_SGTATK; } case 505, 538, 567: { return SFX_FIRSHT; } case 590: { return SFX_SKLATK; }
    case 616, 617: { return SFX_SHOTGN; } case 648: { return SFX_PLASMA; } case 685, 687, 689: { return SFX_RLAUNC; }
    case 710: { return SFX_SKLATK; }
    default: {}
  }
  return 0;
}
fn f_cast_ticker() {
  gs.ui.cast_tics -= 1;
  if (gs.ui.cast_tics > 0) { return; }
  var t = cast_type(gs.ui.cast_num);
  var stop = false;
  if (st_tics(gs.ui.cast_state) == -1 || st_next(gs.ui.cast_state) == 0) {
    gs.ui.cast_num += 1; if (gs.ui.cast_num > 16) { gs.ui.cast_num = 0; }
    gs.ui.cast_death = 0;
    t = cast_type(gs.ui.cast_num);
    if (mi(t, MI_SEESOUND) != 0) { s_start(-1, mi(t, MI_SEESOUND)); }
    gs.ui.cast_state = mi(t, MI_SEESTATE); gs.ui.cast_frames = 0;
  } else {
    if (gs.ui.cast_state == S_PLAYER_ATTACK_1) { stop = true; }
    else {
      let st = st_next(gs.ui.cast_state);
      gs.ui.cast_state = st; gs.ui.cast_frames += 1;
      let sfx = cast_sound(st);
      if (sfx != 0) { s_start(-1, sfx); }
    }
  }
  if (!stop && gs.ui.cast_frames == 12) {
    gs.ui.cast_attacking = 1;
    if (gs.ui.cast_onmelee != 0) { gs.ui.cast_state = mi(t, MI_MELEESTATE); } else { gs.ui.cast_state = mi(t, MI_MISSILESTATE); }
    gs.ui.cast_onmelee ^= 1;
    if (gs.ui.cast_state == 0) {
      if (gs.ui.cast_onmelee != 0) { gs.ui.cast_state = mi(t, MI_MELEESTATE); } else { gs.ui.cast_state = mi(t, MI_MISSILESTATE); }
    }
  }
  if (stop || (gs.ui.cast_attacking != 0 && (gs.ui.cast_frames == 24 || gs.ui.cast_state == mi(t, MI_SEESTATE)))) {
    gs.ui.cast_attacking = 0; gs.ui.cast_frames = 0; gs.ui.cast_state = mi(t, MI_SEESTATE);
  }
  gs.ui.cast_tics = st_tics(gs.ui.cast_state);
  if (gs.ui.cast_tics == -1) { gs.ui.cast_tics = 15; }
}
fn f_ticker() {
  if (commercial() && gs.ui.f_count > 50) {
    var any = false;
    for (var i = 0; i < 4; i++) { if (gs.players[i].cmd_buttons != 0) { any = true; } }
    if (any) { if (gs.g.gamemap == 30) { f_start_cast(); } else { g_finale_done(); } }
  }
  gs.ui.f_count += 1;
  if (gs.ui.f_stage == 2) { f_cast_ticker(); return; }
  if (commercial()) { return; }
  if (gs.ui.f_stage == 0 && gs.ui.f_count > text_len(gs.ui.f_text) * 3 + 250) {
    gs.ui.f_count = 0; gs.ui.f_stage = 1; gs.ui.wipegamestate = -1;
    if (gs.g.gameepisode == 3) { gs.g.req_music = MUS_BUNNY + 0x10000; }
  }
}

// ---------------------------------------------------------------- tic part C
@compute @workgroup_size(1) fn main() {
  // part C of a tic, once the simulation machine has finished it (sim_entry.wgsl)
  if (gs.g.error != 0 || gs.m.tphase != 2 || gs.m.running != 0) { return; }
  gs.m.tphase = 0;
  gs.m.tdone += 1;
  if (gs.g.req_amstop != 0) {
    gs.g.req_amstop = 0;
    // a new game closes the map without feeding the cheats (they get the key at the next opening)
    if (gs.ui.automapactive != 0) { am_close(gs.g.req_ststart == 0); }
  }
  if (gs.g.req_ststart != 0) { gs.g.req_ststart = 0; st_start(); }
  if (gs.g.req_hustart != 0) { gs.g.req_hustart = 0; hu_start(); }
  if (gs.g.req_wipe != 0) { gs.g.req_wipe = 0; gs.ui.wipegamestate = -1; }
  if (gs.g.req_wistart != 0) { gs.g.req_wistart = 0; wi_start(); }
  if (gs.g.req_fstart != 0) { gs.g.req_fstart = 0; f_start_finale(); }
  switch (gs.g.gamestate) {
    case 0: { st_ticker(); am_ticker(); hu_ticker(); }
    case 1: { wi_ticker(); }
    case 2: { f_ticker(); }
    default: {}
  }
  gs.g.gametic += 1;
  io.gametic = gs.g.gametic;
  snd_flush();
}
