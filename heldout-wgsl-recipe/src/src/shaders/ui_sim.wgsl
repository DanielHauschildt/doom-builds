// ui_sim.wgsl — game side of chapter 10: status bar face, messages, automap state, cheats (chapter 01 §9),
// menus, intermission and finale logic. The drawers live in ui_draw.wgsl and read the state from U.

const K_RIGHT: i32 = 0xae; const K_LEFT: i32 = 0xac; const K_UP: i32 = 0xad; const K_DOWN: i32 = 0xaf;
const K_ESC: i32 = 27; const K_ENTER: i32 = 13; const K_TAB: i32 = 9; const K_BACK: i32 = 127;
const K_F1: i32 = 0xbb; const K_F11: i32 = 0xd7;

fn ui_msg(t: i32) { G.players[G.consoleplayer].message = t; }
// variable message text in G.dynmsg
fn dm_clear() { G.dynmsg_len = 0; }
fn dm_c(c: i32) { if (G.dynmsg_len < 80) { G.dynmsg[G.dynmsg_len] = c; G.dynmsg_len = G.dynmsg_len + 1; } }
fn dm_hex(v: u32) {
  var started = false;
  for (var i = 7; i >= 0; i--) {
    let d = i32((v >> (u32(i) * 4u)) & 15u);
    if (d != 0 || started || i == 0) { started = true; dm_c(select(87 + d, 48 + d, d < 10)); }
  }
}

fn UI_Init() {
  U[U_FIRECOUNT] = -1; U[U_FACECOUNT] = 0; U[U_FACEPRIO] = 0; U[U_FACE] = 0;
  U[U_STFB] = select(G.consoleplayer, 0, G.demoplayback != 0 || arg(A_PLAYDEMO) != 0);
  U[M_SKULLTIC] = 10; U[M_ITEM + 2] = 2;
  U[AM_FOLLOW] = 1; U[AM_LASTMAP] = -1; U[AM_MARKN] = 0;
  for (var i = 0; i < 10; i++) { U[AM_MARKS + i * 2] = MININT; }
  U[WI_PTRSEEN] = 0;
}

// ---------------------------------------------------------------- status bar (chapter 10 §1.4) and messages (§2)
fn UI_LevelStart() {
  let p = G.consoleplayer;
  U[U_FACE] = 0; U[U_OLDHEALTH] = -1;
  for (var i = 0; i < 9; i++) { U[U_OLDWEAP + i] = G.players[p].weaponowned[i]; }
  for (var i = 0; i < 3; i++) { U[U_KEYS + i] = -1; }
  U[U_MSG_ON] = 0; U[U_MSG_LEN] = 0; U[U_MSG_PROT] = 0; U[U_MSG_PRIO] = 0;
  G.players[p].message = -1;
  U[U_DRAWN_PAL] = -1;
}

fn ST_Ticker() {
  let p = G.consoleplayer;
  let rnd = M_Random_raw();
  let pl = G.players[p];
  // keys and frags
  for (var i = 0; i < 3; i++) {
    var k = select(-1, i, pl.cards[i] != 0);
    if (pl.cards[i + 3] != 0) { k = i + 3; }
    U[U_KEYS + i] = k;
  }
  var fr = 0;
  for (var i = 0; i < 4; i++) { if (i != p) { fr = fr + pl.frags[i]; } }
  U[U_FRAGS] = fr - pl.frags[p];
  // the face
  var prio = U[U_FACEPRIO]; var face = U[U_FACE]; var cnt = U[U_FACECOUNT];
  let health = pl.health;
  let pain = 8 * ((100 - min(health, 100)) * 5 / 101);
  if (prio < 10 && health == 0) { prio = 9; face = 41; cnt = 1; }
  if (prio < 9 && pl.bonuscount != 0) {
    var grin = false;
    for (var i = 0; i < 9; i++) {
      if (U[U_OLDWEAP + i] != pl.weaponowned[i]) { grin = true; U[U_OLDWEAP + i] = pl.weaponowned[i]; }
    }
    if (grin) { prio = 8; cnt = 70; face = pain + 6; }
  }
  let m = pl.mo;
  if (prio < 8 && pl.damagecount != 0 && pl.attacker != -1 && pl.attacker != m) {
    prio = 7; cnt = 35;
    if (health - U[U_OLDHEALTH] > 20) { face = pain + 5; }
    else {
      let bad = PointToAngle2(mo[m].x, mo[m].y, mo[pl.attacker].x, mo[pl.attacker].y);
      var diff = 0u; var right = false;
      if (bad > mo[m].angle) { diff = bad - mo[m].angle; right = diff > 0x80000000u; }
      else { diff = mo[m].angle - bad; right = diff <= 0x80000000u; }
      face = pain;
      if (diff < 0x20000000u) { face = face + 7; } else if (right) { face = face + 3; } else { face = face + 4; }
    }
  }
  if (prio < 7 && pl.damagecount != 0) {
    cnt = 35;
    if (health - U[U_OLDHEALTH] > 20) { prio = 7; face = pain + 5; } else { prio = 6; face = pain + 7; }
  }
  if (prio < 6) {
    if (pl.attackdown != 0) {
      if (U[U_FIRECOUNT] == -1) { U[U_FIRECOUNT] = 70; }
      else {
        U[U_FIRECOUNT] = U[U_FIRECOUNT] - 1;
        if (U[U_FIRECOUNT] == 0) { prio = 5; face = pain + 7; cnt = 1; U[U_FIRECOUNT] = 1; }
      }
    } else { U[U_FIRECOUNT] = -1; }
  }
  if (prio < 5 && ((pl.cheats & CF_GODMODE) != 0 || pl.powers[pw_invulnerability] != 0)) { prio = 4; face = 40; cnt = 1; }
  if (cnt == 0) { face = pain + rnd % 3; cnt = 17; prio = 0; }
  U[U_FACECOUNT] = cnt - 1; U[U_FACE] = face; U[U_FACEPRIO] = prio;
  U[U_OLDHEALTH] = health;
}

fn HU_Ticker() {
  if (U[U_MSG_COUNT] > 0) {
    U[U_MSG_COUNT] = U[U_MSG_COUNT] - 1;
    if (U[U_MSG_COUNT] == 0) { U[U_MSG_ON] = 0; U[U_MSG_PROT] = 0; }
  }
  let p = G.consoleplayer;
  let t = G.players[p].message;
  if ((G.cfg_show_messages != 0 || U[U_MSG_PRIO] != 0) && t != -1 && (U[U_MSG_PROT] == 0 || U[U_MSG_PRIO] != 0)) {
    var n = 0;
    if (t == -2) { n = min(G.dynmsg_len, 80); } else { n = min(txt_len(t), 80); }
    for (var i = 0; i < n; i++) {
      var c = 0;
      if (t == -2) { c = G.dynmsg[i]; } else { c = txt_char(t, i); }
      U[U_MSG + i] = c;
    }
    U[U_MSG_LEN] = n; U[U_MSG_ON] = 1; U[U_MSG_COUNT] = 140;
    U[U_MSG_PROT] = U[U_MSG_PRIO]; U[U_MSG_PRIO] = 0;
    G.players[p].message = -1;
  }
}

// ---------------------------------------------------------------- automap (§3)
fn am_ftom(x: i32) -> i32 { return FixedMul(x << 16u, U[AM_ISCALE]); }
fn am_mtof(x: i32) -> i32 { return FixedMul(x, U[AM_SCALE]) >> 16u; }
fn am_player() -> i32 {
  if (G.playeringame[G.consoleplayer] != 0) { return G.consoleplayer; }
  for (var i = 0; i < 4; i++) { if (G.playeringame[i] != 0) { return i; } }
  return 0;
}
fn am_newscale() {
  U[AM_X] = U[AM_X] + U[AM_W] / 2; U[AM_Y] = U[AM_Y] + U[AM_H] / 2;
  U[AM_W] = am_ftom(320); U[AM_H] = am_ftom(168);
  U[AM_X] = U[AM_X] - U[AM_W] / 2; U[AM_Y] = U[AM_Y] - U[AM_H] / 2;
}
fn am_setscale(s: i32) { U[AM_SCALE] = s; U[AM_ISCALE] = FixedDiv(FRACUNIT, s); }
fn am_moveloc() {
  if (U[AM_PANX] != 0 || U[AM_PANY] != 0) { U[AM_FOLLOW] = 0; U[AM_OLDLX] = 0x7fffffff; }
  U[AM_X] = U[AM_X] + U[AM_PANX]; U[AM_Y] = U[AM_Y] + U[AM_PANY];
  let hw = U[AM_W] / 2; let hh = U[AM_H] / 2;
  if (U[AM_X] + hw > U[AM_MAXX]) { U[AM_X] = U[AM_MAXX] - hw; } else if (U[AM_X] + hw < U[AM_MINX]) { U[AM_X] = U[AM_MINX] - hw; }
  if (U[AM_Y] + hh > U[AM_MAXY]) { U[AM_Y] = U[AM_MAXY] - hh; } else if (U[AM_Y] + hh < U[AM_MINY]) { U[AM_Y] = U[AM_MINY] - hh; }
}
fn AM_Start() {
  if (U[AM_LASTMAP] != G.gamemap || U[AM_LASTEP] != G.gameepisode) {
    for (var i = 0; i < 10; i++) { U[AM_MARKS + i * 2] = MININT; }
    U[AM_MARKN] = 0;
    var minx = 0x7fffffff; var maxx = -0x7fffffff; var miny = 0x7fffffff; var maxy = -0x7fffffff;
    for (var i = 0; i < G.numvertexes; i++) {
      let v = vertexes[i];
      if (v.x < minx) { minx = v.x; } else if (v.x > maxx) { maxx = v.x; }
      if (v.y < miny) { miny = v.y; } else if (v.y > maxy) { maxy = v.y; }
    }
    U[AM_MINX] = minx; U[AM_MAXX] = maxx; U[AM_MINY] = miny; U[AM_MAXY] = maxy;
    let a = FixedDiv(320 << 16u, maxx - minx); let b = FixedDiv(168 << 16u, maxy - miny);
    U[AM_MINSC] = min(a, b); U[AM_MAXSC] = 344064;
    var s = FixedDiv(U[AM_MINSC], 45875);
    if (s > U[AM_MAXSC]) { s = U[AM_MINSC]; }
    am_setscale(s);
    U[AM_LASTMAP] = G.gamemap; U[AM_LASTEP] = G.gameepisode;
  }
  G.automapactive = 1;
  U[AM_OLDLX] = 0x7fffffff; U[AM_PANX] = 0; U[AM_PANY] = 0; U[AM_ZOOM] = FRACUNIT;
  U[AM_W] = am_ftom(320); U[AM_H] = am_ftom(168);
  let m = G.players[am_player()].mo;
  U[AM_X] = mo[m].x - U[AM_W] / 2; U[AM_Y] = mo[m].y - U[AM_H] / 2;
  am_moveloc();
  U[AM_SAVEX] = U[AM_X]; U[AM_SAVEY] = U[AM_Y]; U[AM_SAVEW] = U[AM_W]; U[AM_SAVEH] = U[AM_H];
}
fn AM_Stop() { G.automapactive = 0; U[U_FEED] = 1; }

fn AM_Ticker() {
  if (G.automapactive == 0) { return; }
  let m = G.players[am_player()].mo;
  if (U[AM_FOLLOW] != 0 && (U[AM_OLDLX] != mo[m].x || U[AM_OLDLY] != mo[m].y)) {
    U[AM_X] = am_ftom(am_mtof(mo[m].x)) - U[AM_W] / 2;
    U[AM_Y] = am_ftom(am_mtof(mo[m].y)) - U[AM_H] / 2;
    U[AM_OLDLX] = mo[m].x; U[AM_OLDLY] = mo[m].y;
  }
  if (U[AM_ZOOM] != FRACUNIT) {
    let s = FixedMul(U[AM_SCALE], U[AM_ZOOM]);
    am_setscale(clamp(s, U[AM_MINSC], U[AM_MAXSC]));
    am_newscale();
  }
  if (U[AM_PANX] != 0 || U[AM_PANY] != 0) { am_moveloc(); }
}

fn AM_Responder(ev: vec4<i32>) -> bool {
  let k = ev.y;
  if (G.automapactive == 0) {
    if (ev.x == EV_KEYDOWN && k == K_TAB) { AM_Start(); G.viewactive = 0; return true; }
    return false;
  }
  if (ev.x == EV_KEYUP) {
    if (U[AM_FOLLOW] == 0) {
      if (k == K_RIGHT || k == K_LEFT) { U[AM_PANX] = 0; }
      if (k == K_UP || k == K_DOWN) { U[AM_PANY] = 0; }
    }
    if (k == 0x3d || k == 0x2d) { U[AM_ZOOM] = FRACUNIT; }
    return false;
  }
  if (ev.x != EV_KEYDOWN) { return false; }
  var rc = true;
  let fol = U[AM_FOLLOW] != 0;
  let inc = am_ftom(4);
  switch (k) {
    case 0xae: { if (!fol) { U[AM_PANX] = inc; } else { rc = false; } }
    case 0xac: { if (!fol) { U[AM_PANX] = -inc; } else { rc = false; } }
    case 0xad: { if (!fol) { U[AM_PANY] = inc; } else { rc = false; } }
    case 0xaf: { if (!fol) { U[AM_PANY] = -inc; } else { rc = false; } }
    case 0x2d: { U[AM_ZOOM] = 64250; }
    case 0x3d: { U[AM_ZOOM] = 66846; }
    case 9: { U[AM_OVER] = 0; G.viewactive = 1; AM_Stop(); }
    case 0x30: {
      U[AM_OVER] = 1 - U[AM_OVER];
      if (U[AM_OVER] != 0) {
        U[AM_SAVEX] = U[AM_X]; U[AM_SAVEY] = U[AM_Y]; U[AM_SAVEW] = U[AM_W]; U[AM_SAVEH] = U[AM_H];
        am_setscale(U[AM_MINSC]); am_newscale();
      } else {
        U[AM_W] = U[AM_SAVEW]; U[AM_H] = U[AM_SAVEH];
        if (!fol) { U[AM_X] = U[AM_SAVEX]; U[AM_Y] = U[AM_SAVEY]; }
        else { let m = G.players[am_player()].mo; U[AM_X] = mo[m].x - U[AM_W] / 2; U[AM_Y] = mo[m].y - U[AM_H] / 2; }
        am_setscale(FixedDiv(320 << 16u, U[AM_W]));
      }
    }
    case 0x66: { U[AM_FOLLOW] = select(1, 0, fol); U[AM_OLDLX] = 0x7fffffff; ui_msg(select(TXT_FOLLOW_MODE_ON, TXT_FOLLOW_MODE_OFF, fol)); }
    case 0x67: { U[AM_GRID] = 1 - U[AM_GRID]; ui_msg(select(TXT_GRID_OFF, TXT_GRID_ON, U[AM_GRID] != 0)); }
    case 0x6d: {
      dm_clear();
      for (var i = 0; i < txt_len(TXT_MARKED_SPOT); i++) { dm_c(txt_char(TXT_MARKED_SPOT, i)); }
      dm_c(32); dm_c(48 + U[AM_MARKN]); ui_msg(-2);
      U[AM_MARKS + U[AM_MARKN] * 2] = U[AM_X] + U[AM_W] / 2; U[AM_MARKS + U[AM_MARKN] * 2 + 1] = U[AM_Y] + U[AM_H] / 2;
      U[AM_MARKN] = (U[AM_MARKN] + 1) % 10;
    }
    case 0x63: { for (var i = 0; i < 10; i++) { U[AM_MARKS + i * 2] = MININT; } U[AM_MARKN] = 0; ui_msg(TXT_MARKS_CLEARED); }
    default: { rc = false; }
  }
  return rc;
}

// ---------------------------------------------------------------- cheats (chapter 01 §9)
// progress of cheat c with key k; true when complete (for idmus and idclev after the two extra keys)
fn cht(c: i32, k: i32) -> bool {
  let b = DR_CHEATS + c * 16; let L = D[b];
  var p = U[U_CHEAT + c];
  if (p >= L) {
    U[U_CHEATARG + p - L] = k; p = p + 1;
    if (p == L + 2) { U[U_CHEAT + c] = 0; return true; }
    U[U_CHEAT + c] = p; return false;
  }
  if (k == D[b + 1 + p]) { p = p + 1; } else { p = 0; }
  if (p == L && c != 0 && c != 14) { U[U_CHEAT + c] = 0; return true; }
  U[U_CHEAT + c] = p; return false;
}

fn do_cheat(c: i32) {
  let p = G.consoleplayer;
  let m = G.players[p].mo;
  let a = U[U_CHEATARG] - 48; let b = U[U_CHEATARG + 1] - 48;
  switch (c) {
    case 2: {
      G.players[p].cheats = G.players[p].cheats ^ CF_GODMODE;
      if ((G.players[p].cheats & CF_GODMODE) != 0) {
        if (m != -1) { mo[m].health = 100; }
        G.players[p].health = 100; ui_msg(TXT_CHEAT_GOD_MODE_ON);
      } else { ui_msg(TXT_CHEAT_GOD_MODE_OFF); }
    }
    case 3, 4: {
      G.players[p].armorpoints = 200; G.players[p].armortype = 2;
      for (var i = 0; i < 9; i++) { G.players[p].weaponowned[i] = 1; }
      for (var i = 0; i < 4; i++) { G.players[p].ammo[i] = G.players[p].maxammo[i]; }
      if (c == 3) { for (var i = 0; i < 6; i++) { G.players[p].cards[i] = 1; } ui_msg(TXT_CHEAT_WEAPONS_AND_KEYS); }
      else { ui_msg(TXT_CHEAT_WEAPONS); }
    }
    case 0: {
      var n = 0; var ok = false;
      if (G.gamemode == GM_COMMERCIAL || G.gameversion < EXE_ULTIMATE) { n = 10 * a + b; ok = n <= 35; n = MUS_RUNNIN + n - 1; }
      else { n = 9 * (a - 1) + (b - 1); ok = n <= 31; n = MUS_E1M1 + n; }
      if (ok) { ui_msg(TXT_CHEAT_MUSIC); S_ChangeMusic(n, 1); } else { ui_msg(TXT_CHEAT_NO_SUCH_MUSIC); }
    }
    case 5, 6: {
      G.players[p].cheats = G.players[p].cheats ^ CF_NOCLIP;
      ui_msg(select(TXT_CHEAT_NO_CLIPPING_OFF, TXT_CHEAT_NO_CLIPPING_ON, (G.players[p].cheats & CF_NOCLIP) != 0));
    }
    case 7, 8, 9, 10, 11, 12: {
      let i = c - 7;
      if (G.players[p].powers[i] == 0) { P_GivePower(p, i); }
      else if (i != pw_strength) { G.players[p].powers[i] = 1; }
      else { G.players[p].powers[i] = 0; }
      ui_msg(TXT_CHEAT_POWER_UP_TOGGLED);
    }
    case 13: { ui_msg(TXT_CHEAT_POWER_UP_LIST); }
    case 1: { G.players[p].weaponowned[7] = 1; G.players[p].powers[0] = 1; ui_msg(TXT_CHEAT_CHAINSAW); }
    case 15: {
      dm_clear();
      var n = 0;
      let t = TXT_CHEAT_POSITION;
      for (var i = 0; i < txt_len(t); i++) {
        let ch = txt_char(t, i);
        if (ch == 37 && i + 1 < txt_len(t) && txt_char(t, i + 1) == 120) {
          var v = mo[m].angle;
          if (n == 1) { v = bitcast<u32>(mo[m].x); } else if (n == 2) { v = bitcast<u32>(mo[m].y); }
          dm_hex(v); n = n + 1; i = i + 1;
        } else { dm_c(ch); }
      }
      ui_msg(-2);
    }
    default: {
      // idclev
      var ep = 1; var map = 0;
      if (G.gamemode == GM_COMMERCIAL) { map = a * 10 + b; if (map < 1 || map > 40) { return; } }
      else {
        ep = a; map = b;
        let maxep = select(3, 4, G.gameversion >= EXE_ULTIMATE);
        if (ep < 1 || ep > maxep || map < 1 || map > 9) { return; }
      }
      ui_msg(TXT_CHEAT_CHANGING_LEVEL);
      G_DeferedInitNew(G.gameskill, ep, map);
    }
  }
}

// chapter 01 §9.3: the key goes to the cheats in this order; groups 0 and 2 are "first only"
fn ST_Cheats(k: i32) {
  if (G.netgame != 0) { return; }
  let order = array<i32, 15>(2, 4, 3, 0, select(6, 5, G.gamemission == 0), 7, 8, 9, 10, 11, 12, 13, 1, 15, 14);
  var hit0 = false; var hit2 = false;
  for (var j = 0; j < 15; j++) {
    if (j < 14 && G.gameskill == 4) { continue; }
    if ((j < 5 && hit0) || (j >= 11 && j < 14 && hit2)) { continue; }
    let c = order[j];
    if (cht(c, k)) {
      if (j < 5) { hit0 = true; }
      if (j >= 11 && j < 14) { hit2 = true; }
      do_cheat(c);
    }
  }
}

// chapter 01 §2.2 step 4: chat, cheats, automap (only called in a level)
fn UI_Responders(ev: vec4<i32>) -> bool {
  if (ev.x == EV_KEYDOWN && ev.y == K_ENTER) { U[U_MSG_ON] = 1; U[U_MSG_COUNT] = 140; return true; }
  if (ev.x == EV_KEYDOWN) {
    for (var ps = 0; ps < 2; ps++) {
      if (ps == 0 && U[U_FEED] == 0) { continue; }
      U[U_FEED] = 0;
      ST_Cheats(select(0, ev.y, ps == 1));
    }
    if (G.automapactive != 0 && G.deathmatch == 0 && cht(16, ev.y)) {
      U[AM_CHEAT] = (U[AM_CHEAT] + 1) % 3;
      if (ev.y == K_TAB) { U[AM_OVER] = 0; G.viewactive = 1; AM_Stop(); }
      return false;
    }
  }
  return AM_Responder(ev);
}


fn UI_LevelTickers() {
  S_FlushQueue();
  ST_Ticker();
  AM_Ticker();
  HU_Ticker();
}

// ---------------------------------------------------------------- menus (§4)
fn menu_n(m: i32) -> i32 {
  switch (m) {
    case 0: { return select(6, 5, G.gamemode == GM_COMMERCIAL); }
    case 1: { return select(3, 4, G.gameversion >= EXE_ULTIMATE); }
    case 2: { return 5; }
    case 3: { return 8; }
    case 4: { return 4; }
    case 5, 6: { return 6; }
    default: { return 1; }
  }
}
// -1 empty, 0 can't be chosen, 1 normal, 2 slider
fn menu_status(m: i32, i: i32) -> i32 {
  if (m == 3) { if (i == 4 || i == 6) { return -1; } if (i == 3 || i == 5) { return 2; } }
  if (m == 4) { if (i == 1 || i == 3) { return -1; } return 2; }
  if (m == 5 || m == 6) { return 0; }
  return 1;
}
fn menu_letter(m: i32, i: i32) -> i32 {
  switch (m) {
    case 0: { let a = array<i32, 6>(110, 111, 108, 115, 114, 113); var j = i; if (G.gamemode == GM_COMMERCIAL && i >= 4) { j = i + 1; } return a[j]; }
    case 1: { let a = array<i32, 4>(107, 116, 105, 116); return a[i]; }
    case 2: { let a = array<i32, 5>(105, 104, 104, 117, 110); return a[i]; }
    case 3: { let a = array<i32, 8>(101, 109, 103, 115, 0, 109, 0, 115); return a[i]; }
    case 4: { let a = array<i32, 4>(115, 0, 109, 0); return a[i]; }
    case 5, 6: { return 49 + i; }
    default: { return 0; }
  }
}
fn menu_prev(m: i32) -> i32 {
  switch (m) {
    case 1, 3, 5, 6: { return 0; }
    case 2: { return select(1, 0, G.gamemode == GM_COMMERCIAL); }
    case 4: { return 3; }
    case 7: { return select(0, -1, G.gameversion >= EXE_ULTIMATE); }
    case 8: { return 7; }
    default: { return -1; }
  }
}
fn help_pages() -> i32 { return select(1, 2, G.gamemode != GM_COMMERCIAL && G.gameversion < EXE_ULTIMATE); }

// note (q = false) or question with the text t; act = what yes does
fn m_note(t: i32, q: bool, act: i32) {
  U[M_MSGTXT] = t; U[M_MSGTYPE] = select(1, 2, q); U[M_MSGACT] = act;
  G.menuactive = 1;
}
fn m_setmenu(m: i32) { U[M_CUR] = m; U[M_ON] = U[M_ITEM + m]; }
fn M_StartControlPanel() {
  if (G.menuactive != 0) { return; }
  G.menuactive = 1; m_setmenu(0);
}
fn m_close() { G.menuactive = 0; }
fn m_quit() {
  let t = select(TXT_QUIT_DOOM_I_0, TXT_QUIT_DOOM_II_0, G.gamemode == GM_COMMERCIAL) + G.gametic % 8;
  m_note(t, true, 3);
}
fn m_endgame() {
  if (G.usergame == 0) { S_StartSound(-1, SFX_OOF); return; }
  if (G.netgame != 0) { m_note(TXT_NOTE_END_NETWORK_GAME, false, 0); return; }
  m_note(TXT_ASK_END_GAME, true, 2);
}
fn m_messages() {
  G.cfg_show_messages = 1 - G.cfg_show_messages;
  ui_msg(select(TXT_MESSAGES_OFF, TXT_MESSAGES_ON, G.cfg_show_messages != 0));
  U[U_MSG_PRIO] = 1;
}
fn m_detail() { G.cfg_detail = 1 - G.cfg_detail; ui_msg(select(TXT_HIGH_DETAIL, TXT_LOW_DETAIL, G.cfg_detail != 0)); }
fn m_save() {
  if (G.usergame == 0) { m_note(TXT_NOTE_SAVE_WITHOUT_GAME, false, 0); return; }
  if (G.gamestate != GS_LEVEL) { return; }
  m_setmenu(6);
}
fn m_load() { if (G.netgame != 0) { m_note(TXT_NOTE_LOAD_IN_NETWORK_GAME, false, 0); return; } m_setmenu(5); }

// the item's effect; ch = slider direction (0 less, 1 more) or the item
fn m_choose(m: i32, it: i32, ch: i32) {
  switch (m) {
    case 0: {
      var j = it; if (G.gamemode == GM_COMMERCIAL && it >= 4) { j = it + 1; }
      switch (j) {
        case 0: {
          if (G.netgame != 0 && G.demoplayback == 0) { m_note(TXT_NOTE_NEW_GAME_IN_NETWORK_GAME, false, 0); }
          else if (G.gamemode == GM_COMMERCIAL) { m_setmenu(2); } else { m_setmenu(1); }
        }
        case 1: { m_setmenu(3); }
        case 2: { m_load(); }
        case 3: { m_save(); }
        case 4: { m_setmenu(7); U[M_ON] = 0; }
        default: { m_quit(); }
      }
    }
    case 1: {
      if (G.gamemode == GM_SHAREWARE && it != 0) { m_note(TXT_NOTE_SHAREWARE, false, 0); m_setmenu(7); }
      else { U[M_EPI] = it; m_setmenu(2); }
    }
    case 2: {
      if (it == 4) { m_note(TXT_ASK_NIGHTMARE, true, 1); }
      else { G_DeferedInitNew(it, U[M_EPI] + 1, 1); m_close(); }
    }
    case 3: {
      switch (it) {
        case 0: { m_endgame(); }
        case 1: { m_messages(); }
        case 2: { m_detail(); }
        case 3: {
          if (ch == 0 && G.cfg_screenblocks > 3) { G.cfg_screenblocks = G.cfg_screenblocks - 1; }
          if (ch == 1 && G.cfg_screenblocks < 11) { G.cfg_screenblocks = G.cfg_screenblocks + 1; }
          U[U_FORCE_BORDER] = 3;
        }
        case 5: {
          if (ch == 0 && G.cfg_mouse_sens > 0) { G.cfg_mouse_sens = G.cfg_mouse_sens - 1; }
          if (ch == 1 && G.cfg_mouse_sens < 9) { G.cfg_mouse_sens = G.cfg_mouse_sens + 1; }
        }
        default: { m_setmenu(4); }
      }
    }
    case 4: {
      if (it == 0) {
        if (ch == 0 && G.cfg_sfx_vol > 0) { G.cfg_sfx_vol = G.cfg_sfx_vol - 1; }
        if (ch == 1 && G.cfg_sfx_vol < 15) { G.cfg_sfx_vol = G.cfg_sfx_vol + 1; }
      } else {
        if (ch == 0 && G.cfg_mus_vol > 0) { G.cfg_mus_vol = G.cfg_mus_vol - 1; }
        if (ch == 1 && G.cfg_mus_vol < 15) { G.cfg_mus_vol = G.cfg_mus_vol + 1; }
      }
    }
    case 7: { if (help_pages() == 2) { m_setmenu(8); } else { m_setmenu(0); } }
    case 8: { m_setmenu(0); }
    case 9: {
      // quick save and quick load (§4.4); saving is not implemented, so no slot is ever remembered
      if (it == 0) {
        if (G.usergame == 0) { S_StartSound(-1, SFX_OOF); } else if (G.gamestate == GS_LEVEL) { M_StartControlPanel(); m_setmenu(6); }
      } else { m_note(select(TXT_NOTE_NO_QUICKSAVE_SLOT, TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME, G.netgame != 0), false, 0); }
    }
    default: {}
  }
}

fn M_Responder(ev: vec4<i32>) -> bool {
  if (ev.x != EV_KEYDOWN) { return false; }
  let k = ev.y;
  // a note or question (§4.5)
  if (U[M_MSGTYPE] != 0) {
    if (U[M_MSGTYPE] == 2 && !(k == 32 || k == 110 || k == 121 || k == K_ESC)) { return false; }
    let act = U[M_MSGACT];
    U[M_MSGTYPE] = 0;
    var quit = false;
    if (k == 121) {
      if (act == 1) { G_DeferedInitNew(4, U[M_EPI] + 1, 1); }
      if (act == 2) { U[M_ITEM + U[M_CUR]] = U[M_ON]; D_StartTitle(); }
      if (act == 3) {
        quit = true;
        if (G.netgame != 0) { G.quitting = 1; }
        else {
          let s1 = array<i32, 8>(SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK);
          let s2 = array<i32, 8>(SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK);
          let i = (G.gametic >> 2u) & 7;
          S_StartSound(-1, select(s1[i], s2[i], G.gamemode == GM_COMMERCIAL));
          U[M_QUITTIC] = 53;
        }
      }
    }
    G.menuactive = 0;
    if (!quit) { S_StartSound(-1, SFX_SWTCHX); }
    return true;
  }
  // the effect to run at the end: menu, item, choice; and the sounds before and after it
  var cm = -1; var ci = 0; var cc = 0;
  var s_before = 0; var s_after = 0;
  if (G.menuactive == 0) {
    // function keys (§4.4)
    switch (k) {
      case 0x2d, 0x3d: {
        if (G.automapactive != 0) { return false; }
        cm = 3; ci = 3; cc = select(0, 1, k == 0x3d); s_after = SFX_STNMOV;
      }
      case 0xbb: { M_StartControlPanel(); m_setmenu(7); U[M_ON] = 0; U[M_HELPF1] = 1; s_after = SFX_SWTCHN; }
      case 0xbc: { M_StartControlPanel(); s_before = SFX_SWTCHN; cm = 0; ci = 3; }
      case 0xbd: { M_StartControlPanel(); s_before = SFX_SWTCHN; cm = 0; ci = 2; }
      case 0xbe: { M_StartControlPanel(); m_setmenu(4); U[M_ON] = 0; s_after = SFX_SWTCHN; }
      case 0xbf: { cm = 3; ci = 2; s_after = SFX_SWTCHN; }
      case 0xc0: { s_before = SFX_SWTCHN; cm = 9; ci = 0; }
      case 0xc1: { s_before = SFX_SWTCHN; cm = 3; ci = 0; }
      case 0xc2: { cm = 3; ci = 1; s_after = SFX_SWTCHN; }
      case 0xc3: { s_before = SFX_SWTCHN; cm = 9; ci = 1; }
      case 0xc4: { s_before = SFX_SWTCHN; cm = 0; ci = 5; }
      case 0xd7: {
        G.cfg_gamma = (G.cfg_gamma + 1) % 5; ui_msg(TXT_GAMMA_0 + G.cfg_gamma); U[U_DRAWN_PAL] = -2;
        return true;
      }
      case 27: { M_StartControlPanel(); s_after = SFX_SWTCHN; }
      default: { return false; }
    }
    if (cm == 0 && G.gamemode == GM_COMMERCIAL && ci == 5) { ci = 4; }
  } else {
    // keys in a menu (§4.2)
    let m = U[M_CUR];
    let n = menu_n(m);
    var it = U[M_ON];
    switch (k) {
      case 0xaf, 0xad: {
        loop {
          if (k == 0xaf) { it = (it + 1) % n; } else { it = (it + n - 1) % n; }
          S_StartSound(-1, SFX_PSTOP);
          if (menu_status(m, it) != -1) { break; }
        }
        U[M_ON] = it;
      }
      case 0xac, 0xae: {
        if (menu_status(m, it) == 2) { s_before = SFX_STNMOV; cm = m; ci = it; cc = select(0, 1, k == 0xae); }
      }
      case 13: {
        let st = menu_status(m, it);
        if (st > 0) {
          U[M_ITEM + m] = it;
          cm = m; ci = it; cc = 1;
          s_after = select(SFX_PISTOL, SFX_STNMOV, st == 2);
        }
      }
      case 27: { U[M_ITEM + m] = it; m_close(); s_after = SFX_SWTCHX; }
      case 127: {
        U[M_ITEM + m] = it;
        var pv = menu_prev(m);
        if (m == 7 && U[M_HELPF1] != 0 && G.gameversion >= EXE_FINAL) { pv = -1; }
        if (pv >= 0) { m_setmenu(pv); s_after = SFX_SWTCHN; }
      }
      default: {
        for (var j = 1; j <= n; j++) {
          let i = (it + j) % n;
          if (menu_letter(m, i) == k && k != 0) { U[M_ON] = i; S_StartSound(-1, SFX_PSTOP); return true; }
        }
        return false;
      }
    }
  }
  if (s_before != 0) { S_StartSound(-1, s_before); }
  if (cm >= 0) { m_choose(cm, ci, cc); }
  if (s_after != 0) { S_StartSound(-1, s_after); }
  return true;
}

fn M_Ticker() {
  U[M_SKULLTIC] = U[M_SKULLTIC] - 1;
  if (U[M_SKULLTIC] <= 0) { U[M_SKULL] = 1 - U[M_SKULL]; U[M_SKULLTIC] = 8; }
  if (U[M_QUITTIC] > 0) { U[M_QUITTIC] = U[M_QUITTIC] - 1; if (U[M_QUITTIC] == 0) { G.quitting = 1; } }
  if (G.menuactive == 0) { U[M_HELPF1] = 0; }
}

// ---------------------------------------------------------------- intermission (§5)
fn wi_frag_sum(i: i32) -> i32 {
  var f = 0;
  for (var j = 0; j < 4; j++) { if (G.playeringame[j] != 0 && j != i) { f = f + G.wm_frags[i * 4 + j]; } }
  return f - G.wm_frags[i * 4 + i];
}
fn wi_goal(i: i32, w: i32) -> i32 {
  let v = G.wm_plyr[i];
  switch (w) {
    case 0: { return v.x * 100 / max(G.wm_maxkills, 1); }
    case 1: { return v.y * 100 / max(G.wm_maxitems, 1); }
    case 2: { return v.z * 100 / max(G.wm_maxsecret, 1); }
    default: { return v.w / 35; }
  }
}
fn WI_Start() {
  U[WI_CNT] = 0; U[WI_BCNT] = 0; U[WI_ACCEL] = 0; U[WI_STATE] = 0; U[WI_SP] = 1; U[WI_PAUSE] = 35;
  if (G.wm_maxkills == 0) { G.wm_maxkills = 1; }
  if (G.wm_maxitems == 0) { G.wm_maxitems = 1; }
  if (G.gamemode != GM_RETAIL && G.wm_epsd > 2) { G.wm_epsd = G.wm_epsd - 3; }
  for (var i = 0; i < 4; i++) {
    U[WI_COOP + i * 4] = 0; U[WI_COOP + i * 4 + 1] = 0; U[WI_COOP + i * 4 + 2] = 0; U[WI_COOP + i * 4 + 3] = 0;
    for (var j = 0; j < 5; j++) { U[WI_DM + i * 5 + j] = 0; }
  }
  if (G.deathmatch == 0 && G.netgame == 0) {
    U[WI_CK] = -1; U[WI_CI] = -1; U[WI_CS] = -1; U[WI_CT] = -1; U[WI_CP] = -1;
  }
  if (G.deathmatch == 0 && G.netgame != 0) {
    var s = U[WI_FRAGSHOWN];
    for (var i = 0; i < 4; i++) { if (G.playeringame[i] != 0) { s = s + wi_frag_sum(i); } }
    U[WI_DOFRAGS] = select(0, 1, s != 0); U[WI_FRAGSHOWN] = U[WI_DOFRAGS];
  }
  U[WI_ANIMREQ] = 1;
}
fn wi_next_phase() {
  U[WI_ACCEL] = 0;
  if (G.gamemode == GM_COMMERCIAL) { U[WI_STATE] = 2; U[WI_CNT] = 10; }
  else { U[WI_STATE] = 1; U[WI_CNT] = 140; U[WI_ANIMREQ] = 1; }
}
fn wi_anim_n() -> i32 {
  if (G.gamemode == GM_COMMERCIAL || G.wm_epsd > 2) { return 0; }
  let a = array<i32, 3>(10, 9, 6); return a[G.wm_epsd];
}
fn wi_anim_period(i: i32) -> i32 { if (G.wm_epsd == 2 && i == 5) { return 8; } return 11; }
fn wi_anim_pics(i: i32) -> i32 { if (G.wm_epsd == 1 && i != 7) { return 1; } return 3; }

fn WI_Ticker() {
  S_FlushQueue();
  for (var ps = 0; ps < 2; ps++) {
    if (U[WI_ANIMREQ] != 0) {
      U[WI_ANIMREQ] = 0;
      for (var i = 0; i < wi_anim_n(); i++) {
        U[WI_ANIM + i * 2] = -1;
        if (G.wm_epsd == 1) { U[WI_ANIM + i * 2 + 1] = U[WI_BCNT] + 1; }
        else { U[WI_ANIM + i * 2 + 1] = U[WI_BCNT] + 1 + M_Random() % wi_anim_period(i); }
      }
    }
    if (ps == 1) { break; }
    let bcnt = U[WI_BCNT] + 1; U[WI_BCNT] = bcnt;
    if (bcnt == 1) { S_ChangeMusic(select(MUS_INTER, MUS_DM2INT, G.gamemode == GM_COMMERCIAL), 1); }
    for (var i = 0; i < 4; i++) {
      if (G.playeringame[i] == 0) { continue; }
      let b = G.players[i].cmd_buttons;
      if ((b & BT_ATTACK) != 0) { if (G.players[i].attackdown == 0) { U[WI_ACCEL] = 1; } G.players[i].attackdown = 1; }
      else { G.players[i].attackdown = 0; }
      if ((b & BT_USE) != 0) { if (G.players[i].usedown == 0) { U[WI_ACCEL] = 1; } G.players[i].usedown = 1; }
      else { G.players[i].usedown = 0; }
    }
    // animations
    for (var i = 0; i < wi_anim_n(); i++) {
      if (bcnt != U[WI_ANIM + i * 2 + 1]) { continue; }
      let per = wi_anim_period(i);
      if (G.wm_epsd != 1) {
        var c = U[WI_ANIM + i * 2] + 1; if (c >= wi_anim_pics(i)) { c = 0; }
        U[WI_ANIM + i * 2] = c; U[WI_ANIM + i * 2 + 1] = bcnt + per;
      } else {
        let data = select(i + 1, 8, i >= 7);
        if (!(U[WI_STATE] == 0 && i == 7) && G.wm_next == data) {
          var c = U[WI_ANIM + i * 2] + 1; if (c == wi_anim_pics(i)) { c = c - 1; }
          U[WI_ANIM + i * 2] = c; U[WI_ANIM + i * 2 + 1] = bcnt + per;
        }
      }
    }
    let st = U[WI_STATE];
    if (st == 1) {
      U[WI_CNT] = U[WI_CNT] - 1;
      if (U[WI_CNT] == 0 || U[WI_ACCEL] != 0) { U[WI_STATE] = 2; U[WI_CNT] = 10; U[WI_ACCEL] = 0; }
      else { U[WI_PTRSEEN] = select(0, 1, (U[WI_CNT] & 31) < 20); }
    } else if (st == 2) {
      U[WI_PTRSEEN] = 1;
      U[WI_CNT] = U[WI_CNT] - 1;
      if (U[WI_CNT] == 0) { G_WorldDone(); }
    } else {
      // statistics
      let me = G.wm_pnum;
      var sp = U[WI_SP];
      let dm = G.deathmatch != 0; let coop = !dm && G.netgame != 0;
      let waitst = select(10, 4, dm);
      if (U[WI_ACCEL] != 0 && sp != waitst) {
        U[WI_ACCEL] = 0;
        if (dm) {
          for (var i = 0; i < 4; i++) {
            if (G.playeringame[i] == 0) { continue; }
            for (var j = 0; j < 4; j++) { if (G.playeringame[j] != 0) { U[WI_DM + i * 5 + j] = G.wm_frags[i * 4 + j]; } }
            U[WI_DM + i * 5 + 4] = wi_frag_sum(i);
          }
        } else if (coop) {
          for (var i = 0; i < 4; i++) {
            if (G.playeringame[i] == 0) { continue; }
            for (var w = 0; w < 3; w++) { U[WI_COOP + i * 4 + w] = wi_goal(i, w); }
            if (U[WI_DOFRAGS] != 0) { U[WI_COOP + i * 4 + 3] = wi_frag_sum(i); }
          }
        } else {
          U[WI_CK] = wi_goal(me, 0); U[WI_CI] = wi_goal(me, 1); U[WI_CS] = wi_goal(me, 2); U[WI_CT] = wi_goal(me, 3);
          if (G.wm_epsd < 3) { U[WI_CP] = G.wm_partime / 35; }
        }
        S_StartSound(-1, SFX_BAREXP);
        sp = waitst;
      }
      let pistol = (bcnt & 3) == 0;
      if (sp == waitst) {
        if (U[WI_ACCEL] != 0) {
          S_StartSound(-1, select(SFX_SGCOCK, SFX_SLOP, dm));
          wi_next_phase();
        }
      } else if ((sp & 1) != 0) {
        U[WI_PAUSE] = U[WI_PAUSE] - 1;
        if (U[WI_PAUSE] == 0) { sp = sp + 1; U[WI_PAUSE] = 35; }
      } else if (dm) {
        if (pistol) { S_StartSound(-1, SFX_PISTOL); }
        var still = false;
        for (var i = 0; i < 4; i++) {
          if (G.playeringame[i] == 0) { continue; }
          for (var j = 0; j < 4; j++) {
            let g = G.wm_frags[i * 4 + j];
            if (G.playeringame[j] != 0 && U[WI_DM + i * 5 + j] != g) {
              var v = U[WI_DM + i * 5 + j] + select(1, -1, g < 0);
              U[WI_DM + i * 5 + j] = clamp(v, -99, 99); still = true;
            }
          }
          U[WI_DM + i * 5 + 4] = clamp(wi_frag_sum(i), -99, 99);
        }
        if (!still) { S_StartSound(-1, SFX_BAREXP); sp = sp + 1; }
      } else if (coop) {
        if (pistol) { S_StartSound(-1, SFX_PISTOL); }
        var still = false;
        let w = sp / 2 - 1;
        for (var i = 0; i < 4; i++) {
          if (G.playeringame[i] == 0) { continue; }
          if (w < 3) {
            let g = wi_goal(i, w);
            let v = U[WI_COOP + i * 4 + w] + 2;
            if (v >= g) { U[WI_COOP + i * 4 + w] = g; } else { U[WI_COOP + i * 4 + w] = v; still = true; }
          } else {
            let g = wi_frag_sum(i);
            let v = U[WI_COOP + i * 4 + 3] + 1;
            if (v >= g) { U[WI_COOP + i * 4 + 3] = g; } else { U[WI_COOP + i * 4 + 3] = v; still = true; }
          }
        }
        if (!still) {
          S_StartSound(-1, select(SFX_BAREXP, SFX_PLDETH, w == 3));
          sp = sp + 1;
          if (w == 2 && U[WI_DOFRAGS] == 0) { sp = sp + 2; }
        }
      } else {
        if (sp < 8) {
          let w = sp / 2 - 1;
          let v = U[WI_CK + w] + 2;
          if (pistol) { S_StartSound(-1, SFX_PISTOL); }
          let g = wi_goal(me, w);
          if (v >= g) { U[WI_CK + w] = g; S_StartSound(-1, SFX_BAREXP); sp = sp + 1; } else { U[WI_CK + w] = v; }
        } else {
          if (pistol) { S_StartSound(-1, SFX_PISTOL); }
          U[WI_CT] = U[WI_CT] + 3;
          if (U[WI_CT] >= wi_goal(me, 3)) { U[WI_CT] = wi_goal(me, 3); }
          U[WI_CP] = U[WI_CP] + 3;
          if (U[WI_CP] >= G.wm_partime / 35) {
            U[WI_CP] = G.wm_partime / 35;
            if (U[WI_CT] >= wi_goal(me, 3)) { S_StartSound(-1, SFX_BAREXP); sp = sp + 1; }
          }
        }
      }
      if (U[WI_STATE] == 0) { U[WI_SP] = sp; }
    }
  }
}

// ---------------------------------------------------------------- finale (§6)
fn F_StartFinale() {
  G.gameaction = ga_nothing; G.gamestate = GS_FINALE; G.viewactive = 0; G.automapactive = 0;
  U[F_STAGE] = 0; U[F_COUNT] = 0; U[F_LASTEND] = 0;
  var k = 0;
  var t = 0;
  if (G.gamemode == GM_COMMERCIAL) {
    S_ChangeMusic(MUS_READ_M, 1);
    switch (G.gamemap) {
      case 6: { k = 4; } case 11: { k = 5; } case 20: { k = 6; } case 30: { k = 7; } case 15: { k = 8; } default: { k = 9; }
    }
    var base = TXT_FINALE_MAP06;
    if (G.gamemission == 2) { base = TXT_FINALE_PLUTONIA_MAP06; } else if (G.gamemission == 3) { base = TXT_FINALE_TNT_MAP06; }
    t = base + k - 4;
  } else {
    S_ChangeMusic(MUS_VICTOR, 1);
    k = clamp(G.gameepisode, 1, 4) - 1;
    t = TXT_FINALE_E1 + k;
  }
  U[F_TEXT] = t;
  let names = array<u32, 20>(
    0x4f4f4c46u, 0x385f3452u, 0x524c4653u, 0x315f36u, 0x52464c4du, 0x345f38u, 0x52464c4du, 0x335f38u,
    0x4d494c53u, 0x363145u, 0x434f5252u, 0x34314bu, 0x434f5252u, 0x37304bu, 0x434f5252u, 0x37314bu,
    0x434f5252u, 0x33314bu, 0x434f5252u, 0x39314bu);
  let d0 = D[DR_BGFLAT + k * 2]; let d1 = D[DR_BGFLAT + k * 2 + 1];
  if (d0 != 0) { U[F_FLAT0] = d0; U[F_FLAT1] = d1; }
  else { U[F_FLAT0] = bitcast<i32>(names[k * 2]); U[F_FLAT1] = bitcast<i32>(names[k * 2 + 1]); }
}

fn cast_enter(s: i32) { U[F_CASTSTATE] = s; }
fn F_Ticker() {
  if (G.gamemode == GM_COMMERCIAL && U[F_COUNT] > 50) {
    var pressed = false;
    for (var i = 0; i < 4; i++) { if (G.players[i].cmd_buttons != 0) { pressed = true; } }
    if (pressed) {
      if (G.gamemap == 30) {
        // the cast begins
        G.wipegamestate = -1;
        U[F_CASTNUM] = 0; U[F_CASTDEATH] = 0; U[F_STAGE] = 2; U[F_CASTFRAMES] = 0; U[F_CASTMELEE] = 0; U[F_CASTATTACK] = 0;
        let s = info(cast_type(0), MI_SEESTATE);
        U[F_CASTSTATE] = s; U[F_CASTTICS] = st_tics(s);
        S_ChangeMusic(MUS_EVIL, 1);
      } else { G.gameaction = ga_worlddone; }
    }
  }
  U[F_COUNT] = U[F_COUNT] + 1;
  if (U[F_STAGE] == 2) {
    U[F_CASTTICS] = U[F_CASTTICS] - 1;
    if (U[F_CASTTICS] > 0) { return; }
    var s = U[F_CASTSTATE];
    let t0 = cast_type(U[F_CASTNUM]);
    var stopattack = false;
    if (st_tics(s) == -1 || st_next(s) == 0) {
      let n = (U[F_CASTNUM] + 1) % CAST_N;
      U[F_CASTNUM] = n; U[F_CASTDEATH] = 0;
      let t = cast_type(n);
      if (info(t, MI_SEESOUND) != 0) { S_StartSound(-1, info(t, MI_SEESOUND)); }
      s = info(t, MI_SEESTATE); U[F_CASTFRAMES] = 0;
    } else if (s == 154) {
      stopattack = true;
    } else {
      s = st_next(s); U[F_CASTFRAMES] = U[F_CASTFRAMES] + 1;
      var sfx = 0;
      switch (s) {
        case 154: { sfx = SFX_DSHTGN; }
        case 185: { sfx = SFX_PISTOL; }
        case 218: { sfx = SFX_SHOTGN; }
        case 256: { sfx = SFX_VILATK; }
        case 336: { sfx = SFX_SKESWG; }
        case 338: { sfx = SFX_SKEPCH; }
        case 340: { sfx = SFX_SKEATK; }
        case 377, 380, 383: { sfx = SFX_FIRSHT; }
        case 417, 418, 419: { sfx = SFX_SHOTGN; }
        case 454: { sfx = SFX_CLAW; }
        case 486: { sfx = SFX_SGTATK; }
        case 505, 538, 567: { sfx = SFX_FIRSHT; }
        case 590: { sfx = SFX_SKLATK; }
        case 616, 617: { sfx = SFX_SHOTGN; }
        case 648: { sfx = SFX_PLASMA; }
        case 685, 687, 689: { sfx = SFX_RLAUNC; }
        case 710: { sfx = SFX_SKLATK; }
        default: {}
      }
      if (sfx != 0) { S_StartSound(-1, sfx); }
    }
    let t = cast_type(U[F_CASTNUM]);
    if (!stopattack) {
      if (U[F_CASTFRAMES] == 12) {
        U[F_CASTATTACK] = 1;
        if (U[F_CASTMELEE] != 0) { s = info(t, MI_MELEESTATE); } else { s = info(t, MI_MISSILESTATE); }
        U[F_CASTMELEE] = 1 - U[F_CASTMELEE];
        if (s == 0) { if (U[F_CASTMELEE] != 0) { s = info(t, MI_MELEESTATE); } else { s = info(t, MI_MISSILESTATE); } }
      }
      if (U[F_CASTATTACK] != 0 && (U[F_CASTFRAMES] == 24 || s == info(t, MI_SEESTATE))) { stopattack = true; }
    }
    if (stopattack) { U[F_CASTATTACK] = 0; U[F_CASTFRAMES] = 0; s = info(t, MI_SEESTATE); }
    U[F_CASTSTATE] = s;
    var tics = st_tics(s); if (tics == -1) { tics = 15; }
    U[F_CASTTICS] = tics;
    return;
  }
  if (G.gamemode == GM_COMMERCIAL) { return; }
  if (U[F_STAGE] == 0 && U[F_COUNT] > txt_len(U[F_TEXT]) * 3 + 250) {
    U[F_COUNT] = 0; U[F_STAGE] = 1; G.wipegamestate = -1;
    if (G.gameepisode == 3) { S_StartMusic(MUS_BUNNY); }
  }
  // end pictures of episode 3: the sound of each new picture (§6.2)
  if (U[F_STAGE] == 1 && G.gameepisode == 3 && U[F_COUNT] >= 1180) {
    let st = min((U[F_COUNT] - 1180) / 5, 6);
    if (st > U[F_LASTEND]) { S_StartSound(-1, SFX_PISTOL); U[F_LASTEND] = st; }
  }
}

fn F_Responder(ev: vec4<i32>) -> bool {
  if (U[F_STAGE] != 2 || ev.x != EV_KEYDOWN) { return false; }
  if (U[F_CASTDEATH] != 0) { return true; }
  U[F_CASTDEATH] = 1;
  let t = cast_type(U[F_CASTNUM]);
  let s = info(t, MI_DEATHSTATE);
  U[F_CASTSTATE] = s; U[F_CASTTICS] = st_tics(s); U[F_CASTFRAMES] = 0; U[F_CASTATTACK] = 0;
  if (info(t, MI_DEATHSOUND) != 0) { S_StartSound(-1, info(t, MI_DEATHSOUND)); }
  return true;
}
