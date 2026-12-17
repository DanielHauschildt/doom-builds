// Input before each tic: menus, cheats, automap keys, title loop, the player's command (chapters 01 and 10, views section 4)
const K_RIGHT = 0xae; const K_LEFT = 0xac; const K_UP = 0xad; const K_DOWN = 0xaf; const K_ESC = 27; const K_ENTER = 13; const K_TAB = 9; const K_BACK = 0x7f; const K_PAUSE = 0xff;
const K_CTRL = 0x9d; const K_SHIFT = 0xb6; const K_ALT = 0xb8; const K_F1 = 0xbb; const K_F11 = 0xd7; const K_F12 = 0xd8;
// menus: 1 main 2 episode 3 skill 4 options 5 sound 6 load 7 save 8 and 9 help pages
const MN = array<i32, 10>(0, 6, 4, 5, 8, 4, 6, 6, 1, 1);
const MPREV = array<i32, 10>(0, 0, 1, 2, 1, 4, 1, 1, 1, 8);
// letters of the items, 0 for an empty one
const ML = array<i32, 80>(0, 0, 0, 0, 0, 0, 0, 0, 110, 111, 108, 115, 114, 113, 0, 0, 107, 116, 105, 116, 0, 0, 0, 0, 105, 104, 104, 117, 110, 0, 0, 0, 101, 109, 103, 115, 0, 109, 0, 115, 115, 0, 109, 0, 0, 0, 0, 0, 49, 50, 51, 52, 53, 54, 0, 0, 49, 50, 51, 52, 53, 54, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0);
fn d2() -> bool { return g[G_EDITION] == 3; }
fn letter(m: i32, i: i32) -> i32 { if (m == 1 && i == 4 && d2()) { return 0; } if (m == 2 && i == 3 && g[G_EDITION] != 2) { return 0; } return ML[m * 8 + i]; }
fn menu_to(m: i32) { g[G_MENU] = m; g[U_ITEM] = g[U_LASTI + m]; }
fn menu_off() { g[G_MENU] = 0; g[U_ASK] = 0; }
fn note(t: i32) { g[U_ASK] = 1; g[U_ASKT] = t; g[U_ASKW] = 0; g[G_MENU] = max(g[G_MENU], 1); }
fn ask(t: i32, what: i32) { g[U_ASK] = 2; g[U_ASKT] = t; g[U_ASKW] = what; g[G_MENU] = max(g[G_MENU], 1); }   // what: 1 nightmare 2 end 3 quit 4 quick save 5 quick load
fn new_game(sk: i32, e: i32, m: i32) { g[G_NSKILL] = sk; g[G_NEPI] = e; g[G_NMAP] = m; g[G_ACTION] = GA_NEWGAME; }
fn priority(t: i32) { tell(t); g[U_MSGPRI] = 1; }
fn toggle_messages() { g[U_NOMSG] ^= 1; priority(select(TX_MESSAGES_ON, TX_MESSAGES_OFF, g[U_NOMSG] != 0)); }
fn toggle_detail() { g[G_DETAIL] ^= 1; tell(select(TX_HIGH_DETAIL, TX_LOW_DETAIL, g[G_DETAIL] != 0)); }
fn slide(m: i32, i: i32, d: i32) {
  if (m == 4 && i == 3) { g[G_BLOCKS] = clamp(g[G_BLOCKS] + d, 3, 11); } if (m == 4 && i == 5) { g[U_SENS] = clamp(g[U_SENS] + d, 0, 9); }
  if (m == 5 && i == 0) { g[U_SFXV] = clamp(g[U_SFXV] + d, 0, 15); } if (m == 5 && i == 2) { g[U_MUSV] = clamp(g[U_MUSV] + d, 0, 15); }
}
fn is_slider(m: i32, i: i32) -> bool { return (m == 4 && (i == 3 || i == 5)) || (m == 5 && (i == 0 || i == 2)); }
fn do_load(slot: i32) { g[U_LOADREQ] = slot + 1; menu_off(); }
fn do_save(slot: i32) { g[U_SAVEASK] = slot + 1; menu_off(); }
fn item_new() { if (g[G_NET] != 0 && g[G_DEMO] == 0) { note(TX_NOTE_NEW_GAME_IN_NETWORK_GAME); } else { menu_to(select(2, 3, d2())); } }
fn item_load() { if (g[G_NET] != 0) { note(TX_NOTE_LOAD_IN_NETWORK_GAME); } else { menu_to(6); } }
fn item_save() { if (g[G_USERGAME] == 0 || g[G_DEMO] != 0) { note(TX_NOTE_SAVE_WITHOUT_GAME); } else if (g[G_PHASE] == 1) { menu_to(7); } }
fn item_end() { if (g[G_USERGAME] == 0 || g[G_DEMO] != 0) { ui_sound(sfx_oof); } else if (g[G_NET] != 0) { note(TX_NOTE_END_NETWORK_GAME); } else { ask(TX_ASK_END_GAME, 2); } }
fn item_quit() { ask(select(TX_QUIT_DOOM_I_0, TX_QUIT_DOOM_II_0, d2()) + (g[G_GAMECLOCK] & 7), 3); }
fn choose(m: i32, i: i32) {
  switch (m) {
    case 1: { switch (i) { case 0: { item_new(); } case 1: { menu_to(4); } case 2: { item_load(); } case 3: { item_save(); } case 4: { menu_to(8); } default: { item_quit(); } } }
    case 2: { if (g[G_EDITION] == 0 && i > 0) { note(TX_NOTE_SHAREWARE); } else { g[U_EPI] = i + 1; menu_to(3); } }
    case 3: { if (i == 4) { ask(TX_ASK_NIGHTMARE, 1); } else { new_game(i, select(g[U_EPI], 1, d2()), 1); menu_off(); } }
    case 4: { switch (i) { case 0: { item_end(); } case 1: { toggle_messages(); } case 2: { toggle_detail(); } case 7: { menu_to(5); } default: {} } }
    case 6: { if (g[SAVD + i * 25] > 0) { do_load(i); } }
    case 7: { g[U_EDIT] = i + 1; for (var k = 0; k < 25; k++) { g[EDITB + k] = g[SAVD + i * 25 + k]; } if (g[EDITB] < 0) { g[EDITB] = 0; } }
    case 8: { if (g[G_EDITION] < 2) { menu_to(9); } else { menu_to(1); } }
    case 9: { menu_to(1); }
    default: {}
  }
}
fn answer(yes: bool) {
  if (yes) { switch (g[U_ASKW]) { case 1: { new_game(4, select(g[U_EPI], 1, d2()), 1); } case 2: { g[U_TSTEP] = 0; g[G_TITLENEXT] = 1; } case 3: { g[U_QUITLIVE] = 1; } case 4: { do_save(g[U_QSLOT] - 1); } case 5: { do_load(g[U_QSLOT] - 1); } default: {} } }
  menu_off(); ui_sound(sfx_swtchx);
}
fn stepitem(d: i32) { let m = g[G_MENU]; let n = MN[m]; for (var k = 0; k < 8; k++) { g[U_ITEM] = (g[U_ITEM] + d + n) % n; ui_sound(sfx_pstop); if (letter(m, g[U_ITEM]) != 0) { break; } } }
fn edit_key(c0: i32) {
  let c = upc(c0); let n = g[EDITB]; let slot = g[U_EDIT] - 1;
  if (c0 == K_ENTER) { for (var k = 0; k < 25; k++) { g[SAVD + slot * 25 + k] = g[EDITB + k]; } g[U_EDIT] = 0; if (n > 0) { if (g[U_QWAIT] != 0) { g[U_QSLOT] = slot + 1; g[U_QWAIT] = 0; } do_save(slot); } return; }
  if (c0 == K_ESC) { g[U_EDIT] = 0; return; }
  if (c0 == K_BACK) { g[EDITB] = max(n - 1, 0); return; }
  var w = 0; for (var i = 0; i < n; i++) { w += chw(g[EDITB + 1 + i]); }
  if (c >= 32 && c <= 95 && n < 23 && w < 176) { g[EDITB + 1 + n] = c; g[EDITB] = n + 1; }
}
// true when the menu has used the key
fn menu_key(c: i32) -> bool {
  if (g[U_EDIT] != 0) { edit_key(c); return true; }
  if (g[U_ASK] == 1) { answer(false); return true; }
  if (g[U_ASK] == 2) { if (c == 121 || c == 110 || c == 32 || c == K_ESC) { answer(c == 121); return true; } return false; }
  let m = g[G_MENU];
  if (m == 0) {
    switch (c) {
      case 45, 61: { if (g[G_AMAP] != 0 || (g[G_PHASE] == 1 && g[G_VIEW] >= 2)) { return false; } g[G_BLOCKS] = clamp(g[G_BLOCKS] + select(1, -1, c == 45), 3, 11); ui_sound(sfx_stnmov); }
      case 0xbb: { menu_to(8); ui_sound(sfx_swtchn); }
      case 0xbc: { ui_sound(sfx_swtchn); menu_to(1); item_save(); }
      case 0xbd: { ui_sound(sfx_swtchn); menu_to(1); item_load(); }
      case 0xbe: { menu_to(5); g[U_ITEM] = 0; ui_sound(sfx_swtchn); }
      case 0xbf: { toggle_detail(); ui_sound(sfx_swtchn); }
      case 0xc0: { ui_sound(sfx_swtchn); if (g[G_USERGAME] == 0 || g[G_DEMO] != 0) { ui_sound(sfx_oof); } else if (g[G_PHASE] == 1) { if (g[U_QSLOT] == 0) { menu_to(7); g[U_QWAIT] = 1; } else { ask(TX_ASK_QUICKSAVE, 4); } } }
      case 0xc1: { ui_sound(sfx_swtchn); item_end(); }
      case 0xc2: { toggle_messages(); ui_sound(sfx_swtchn); }
      case 0xc3: { ui_sound(sfx_swtchn); if (g[G_NET] != 0) { note(TX_NOTE_QUICKLOAD_IN_NETWORK_GAME); } else if (g[U_QSLOT] == 0) { note(TX_NOTE_NO_QUICKSAVE_SLOT); } else { ask(TX_ASK_QUICKLOAD, 5); } }
      case 0xc4: { ui_sound(sfx_swtchn); item_quit(); }
      case 0xd7: { g[U_GAMMA] = (g[U_GAMMA] + 1) % 5; tell(TX_GAMMA_0 + g[U_GAMMA]); }
      case 27: { menu_to(1); ui_sound(sfx_swtchn); }
      default: { return false; }
    }
    return true;
  }
  let i = g[U_ITEM];
  switch (c) {
    case 0xaf: { stepitem(1); } case 0xad: { stepitem(-1); }
    case 0xac, 0xae: { if (is_slider(m, i)) { ui_sound(sfx_stnmov); slide(m, i, select(1, -1, c == K_LEFT)); } }
    case 13: { g[U_LASTI + m] = i; if (is_slider(m, i)) { slide(m, i, 1); ui_sound(sfx_stnmov); } else if (letter(m, i) != 0 && !(m == 6 && g[SAVD + i * 25] <= 0)) { choose(m, i); ui_sound(sfx_pistol); } }
    case 27: { g[U_LASTI + m] = i; menu_off(); ui_sound(sfx_swtchx); }
    case 0x7f: { g[U_LASTI + m] = i; if (m > 1) { menu_to(select(MPREV[m], 1, m == 3 && d2())); ui_sound(sfx_swtchn); } }
    default: { for (var k = 1; k <= MN[m]; k++) { let j = (i + k) % MN[m]; if (letter(m, j) == c) { g[U_ITEM] = j; ui_sound(sfx_pstop); return true; } } return false; }
  }
  return true;
}
// ---- cheats (chapter 01, section 9)
fn power(i: i32) {
  let p = local(); let w = p + P_POW + i; let mo = g[p + P_MO];
  if (g[w] != 0) { g[w] = select(1, 0, i == 1); }
  else { switch (i) { case 0: { g[w] = 1050; } case 1: { g[p + P_HEALTH] = max(g[p + P_HEALTH], 100); g[mo + M_HEALTH] = g[p + P_HEALTH]; g[w] = 1; } case 2: { g[w] = 2100; g[mo + M_FLAGS] |= MF_SHADOW; } case 3: { g[w] = 2100; } case 4: { g[w] = 1; } default: { g[w] = 4200; } } }
  tell(TX_CHEAT_POWER_UP_TOGGLED);
}
fn cheats(c: i32) {
  if (g[G_NET] != 0) { return; } let p = local(); let mo = g[p + P_MO];
  if (g[G_SKILL] != 4) {
    var first = -1; for (var k = 0; k < 4; k++) { if (cheat_key(k, c)) { first = k; break; } }
    if (first < 0 && cheat_key(select(4, 14, d2()), c)) { first = 4; }
    switch (first) {
      case 0: { g[p + P_CHEATS] ^= 2; if ((g[p + P_CHEATS] & 2) != 0) { g[p + P_HEALTH] = 100; g[mo + M_HEALTH] = 100; tell(TX_CHEAT_GOD_MODE_ON); } else { tell(TX_CHEAT_GOD_MODE_OFF); } }
      case 1, 2: { g[p + P_ARMOR] = 200; g[p + P_ATYPE] = 2; for (var i = 0; i < 9; i++) { g[p + P_OWN + i] = 1; } g[p + P_AMMO] = g[p + P_MAXA]; if (first == 2) { for (var i = 0; i < 6; i++) { g[p + P_KEYS + i] = 1; } } tell(select(TX_CHEAT_WEAPONS, TX_CHEAT_WEAPONS_AND_KEYS, first == 2)); }
      case 3: { tell(TX_CHEAT_MUSIC); }
      case 4: { g[p + P_CHEATS] ^= 1; tell(select(TX_CHEAT_NO_CLIPPING_OFF, TX_CHEAT_NO_CLIPPING_ON, (g[p + P_CHEATS] & 1) != 0)); }
      default: {}
    }
    for (var k = 0; k < 6; k++) { if (cheat_key(5 + k, c)) { power(k); } }
    if (cheat_key(11, c)) { tell(TX_CHEAT_POWER_UP_LIST); }
    else if (cheat_key(12, c)) { g[p + P_OWN + 7] = 1; g[p + P_POW] = 1; tell(TX_CHEAT_CHAINSAW); }
    else if (cheat_key(13, c)) { tell(TX_CHEAT_POSITION); }
  }
  if (cheat_key(15, c)) {
    let a = g[U_CHA] - 48; let b = g[U_CHB] - 48; var e = 1; var m = a * 10 + b; var ok = a >= 0 && a <= 9 && b >= 0 && b <= 9;
    var n = vec2(0x3050414d + (a << 24u), 48 + b); if (!d2()) { e = a; m = b; n = vec2(0x304d3045 + (a << 8u) + (b << 24u), 0); ok = ok && e >= 1 && m >= 1; }
    if (ok && m >= 1) { if (lump(n) >= 0) { tell(TX_CHEAT_CHANGING_LEVEL); new_game(g[G_SKILL], e, m); } }
  }
}
// ---- automap keys (chapter 10, section 3.3)
fn amap_key(c: i32) -> bool {
  if (g[G_AMAP] == 0) { if (c == K_TAB) { am_open(); return true; } return false; }
  if (g[G_DM] == 0) { // iddt
    let want = (0x74646469 >> (u32(g[U_IDDT]) * 8u)) & 255; if (c == want) { g[U_IDDT] += 1; if (g[U_IDDT] == 4) { g[U_IDDT] = 0; g[U_ACHEAT] = (g[U_ACHEAT] + 1) % 3; return false; } } else { g[U_IDDT] = 0; } }
  switch (c) {
    case 9: { g[U_ABIG] = 0; am_close(); }
    case 0xae, 0xac: { if (g[U_ANOFOLLOW] == 0) { return false; } g[U_APANX] = select(-1, 1, c == K_RIGHT) * am_px(4); }
    case 0xad, 0xaf: { if (g[U_ANOFOLLOW] == 0) { return false; } g[U_APANY] = select(-1, 1, c == K_UP) * am_px(4); }
    case 61: { g[U_AZOOM] = 1; } case 45: { g[U_AZOOM] = -1; }
    case 48: { g[U_ABIG] ^= 1; if (g[U_ABIG] != 0) { g[U_AOX] = g[U_AX]; g[U_AOY] = g[U_AY]; g[U_AOW] = g[U_AW]; am_rescale(g[U_AMINS]); }
      else { g[U_ASC] = div(320 * U, g[U_AOW]); g[U_AISC] = div(U, g[U_ASC]); am_size(); g[U_AX] = g[U_AOX]; g[U_AY] = g[U_AOY]; if (g[U_ANOFOLLOW] == 0) { let mo = g[local() + P_MO]; g[U_AX] = g[mo + M_X] - g[U_AW] / 2; g[U_AY] = g[mo + M_Y] - g[U_AH] / 2; } } }
    case 102: { g[U_ANOFOLLOW] ^= 1; g[U_AFX] = IMAX; tell(select(TX_FOLLOW_MODE_ON, TX_FOLLOW_MODE_OFF, g[U_ANOFOLLOW] != 0)); }
    case 103: { g[U_AGRID] ^= 1; tell(select(TX_GRID_OFF, TX_GRID_ON, g[U_AGRID] != 0)); }
    case 109: { let n = g[U_AMARK]; tell(TX_MARKED_SPOT); g[U_MSGARG] = n; let q = MARKS + n * 3; g[q] = 1; g[q + 1] = g[U_AX] + g[U_AW] / 2; g[q + 2] = g[U_AY] + g[U_AH] / 2; g[U_AMARK] = (n + 1) % 10; }
    case 99: { for (var i = 0; i < 10; i++) { g[MARKS + i * 3] = 0; } g[U_AMARK] = 0; tell(TX_MARKS_CLEARED); }
    default: { return false; }
  }
  return true;
}
fn key_down(c: i32) {
  if (menu_key(c)) { return; }
  if (g[G_PHASE] == 1 && c == K_F12) { for (var k = 0; k < 4; k++) { g[G_VIEWPL] = (g[G_VIEWPL] + 1) & 3; if (g[pofs(g[G_VIEWPL]) + P_IN] != 0 || g[G_VIEWPL] == g[G_CONSOLE]) { break; } } return; }
  if (g[G_PHASE] == 1 && c == K_BACK && g[G_MENU] == 0) { g[G_VIEW] = (g[G_VIEW] + 1) & 3; g[U_CAMRESET] = 1; return; }
  if ((g[G_DEMO] != 0 || g[G_PHASE] == 0) && g[G_DEMOONCE] == 0 && g[G_ACTION] == 0) { menu_to(1); ui_sound(sfx_swtchn); return; }
  if (g[G_PHASE] == 1) {
    cheats(c); if (amap_key(c)) { return; }
    if (c == K_ENTER) { if (g[U_MSGTX] >= 0) { g[U_MSGON] = 1; g[U_MSGCNT] = 140; } return; }
    if ((c == 45 || c == 61) && g[G_VIEW] >= 2 && g[G_MENU] == 0) { g[U_ZOOM] = clamp(g[U_ZOOM] + select(1, -1, c == 45), -1, 1); return; }
  }
  if (g[G_PHASE] == 3 && g[U_FST] == 2) { if (g[U_CADIE] == 0) { let t = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER)[g[U_CAN]];
      g[U_CADIE] = 1; g[U_CAS] = ti(t, TI_DEATH); g[U_CAT] = stf(g[U_CAS], 2); g[U_CAF] = 0; g[U_CAATK] = 0; if (t == MT_PLAYER) { ui_sound(ti(t, TI_DEATHSND)); } } return; }
  if (c == K_PAUSE) { g[U_PAUSEASK] = 1; return; }
  if (c == K_CTRL && g[U_AIMM] != 0 && g[U_MREST] >= 70) { g[U_AIMM] = 0; }
  g[KEYB + (c & 255)] = 1;
}
fn held(c: i32) -> bool { return g[KEYB + c] != 0; }
// ---- the title loop (chapter 01, section 7)
fn title_step() {
  g[G_TITLENEXT] = 0; let p = local(); g[p + P_LIFE] = 0; g[G_PAUSED] = 0; g[G_USERGAME] = 0; g[G_ACTION] = 0; g[G_DEMO] = 0;
  let s = g[U_TSTEP]; let n = select(6, 7, g[G_EDITION] == 2); g[U_TSTEP] = (s + 1) % n;
  if ((s & 1) == 0 && s < 6) {
    g[G_PHASE] = 0; g[G_AMAP] = 0; g[U_PAGET] = select(select(200, 170, s == 0), select(200, 385, s != 2), d2());
    g[U_PAGE] = select(0, 1, s == 2); if (s == 4 && !d2()) { g[U_PAGE] = select(2, 1, g[G_EDITION] == 2); }
  } else { let l = lump(nth(N"DEMO1", 4, select((s - 1) / 2, 3, s == 6))); if (l < 0) { g[G_TITLENEXT] = 1; return; } g[G_DEMOPOS] = lpos(l); g[G_DE] = lpos(l) + lsize(l); g[G_ACTION] = GA_PLAYDEMO; }
}
// ---- the command (chapter 01, section 2.5)
fn can_choose(p: i32, w: i32) -> bool {
  if (g[p + P_OWN + w] == 0 || (w == 8 && !d2()) || ((w == 5 || w == 6) && g[G_EDITION] == 0) || (w == 6 && g[p + P_METER] < 100)) { return false; }
  return !(w == 0 && g[p + P_OWN + 7] != 0 && g[p + P_POW + 1] == 0);
}
fn aim_angle() -> i32 {           // where the pointer asks the player to look; 1 for nowhere new
  let mo = g[local() + P_MO]; var e = 0.0; var n = 0.0; let z = 1.0 + 0.5 * f32(g[U_ZOOM]); let o = g[U_PTHIT];
  if (o != 0 && g[o] == K_MOBJ) { e = f32((g[o + M_X] - g[mo + M_X]) >> 8u) / 256.0; n = f32((g[o + M_Y] - g[mo + M_Y]) >> 8u) / 256.0; }
  else { let a = f32(g[U_PTX] - 320) / z; let b = f32(168 - g[U_PTY]) / z; if (g[G_VIEW] == 2) { e = 0.8 * a + 1.6 * b; n = 1.6 * b - 0.8 * a; } else { e = a / 0.75; n = b / 0.75; } }
  if (e * e + n * n < 256.0) { return 1; }
  return r2a(i32(e * 256.0) << 8u, i32(n * 256.0) << 8u);
}
fn command() {
  let p = local(); let mo = g[p + P_MO]; let run = held(K_SHIFT); let mb = g[U_MB]; let strafe = held(K_ALT);
  var f = 0; var s = 0; var t = 0; var b = 0; let fw = select(25, 50, run); let sd = select(24, 40, run);
  var up = held(K_UP); var dn = held(K_DOWN); var le = held(K_LEFT); var ri = held(K_RIGHT); let top = g[G_VIEW] >= 2 && g[G_VIEWPL] == g[G_CONSOLE] && g[G_PHASE] == 1 && mo != 0;
  var sl = held(44); var sr = held(46); up = up || held(119); dn = dn || held(115); sl = sl || held(97); sr = sr || held(100);
  if (top) {
    le = le || sl; ri = ri || sr; let body = g[mo + M_ANG]; var want = body; let base = select(ANG90, ANG45, g[G_VIEW] == 2 && g[G_AMAP] == 0); var mv = 0; var go = false;
    let x = select(0, 1, ri) - select(0, 1, le); let y = select(0, 1, up) - select(0, 1, dn);
    if (x != 0 || y != 0) { go = true; mv = base - r2a(y * U, x * U); if (x == 0 && y < 0) { mv = base + ANG180; } }
    if (g[U_AIMM] != 0) { let a = aim_angle(); if (a != 1) { want = a; } } else if (go && !strafe) { want = mv; }
    t = (want - body) >> 16u; if (g[U_REC] != 0) { t = (t + 128) & ~255; }
    if (go) { let rel = mv - (body + (t << 16u)); let sz = select(25, 50, run); f = mul(sz * U, fcos(rel)); s = -mul(sz * U, fsin(rel)); f = (f + 32768) >> 16u; s = clamp((s + 32768) >> 16u, -40, 40); }
    g[U_MDX] = 0; g[U_MDY] = 0;
  } else {
    if (le || ri) { g[U_TURNH] += 1; } else { g[U_TURNH] = 0; }
    let tv = select(select(640, 1280, run), 320, g[U_TURNH] < 6);
    if (strafe) { if (ri) { s += sd; } if (le) { s -= sd; } } else { if (ri) { t -= tv; } if (le) { t += tv; } }
    if (up) { f += fw; } if (dn) { f -= fw; } if (sr) { s += sd; } if (sl) { s -= sd; }
    if ((mb & 4) != 0) { f += fw; }
    f += g[U_MDY]; if (strafe) { s += g[U_MDX] * 2; } else { t -= g[U_MDX] * 8; } g[U_MDX] = 0; g[U_MDY] = 0;
    f = clamp(f, -50, 50); s = clamp(s, -50, 50);
    if (g[U_REC] != 0) { t = (t + 128) & ~255; }
  }
  if (held(K_CTRL) || (mb & 1) != 0) { b |= 1; } if (held(32)) { b |= 2; g[U_DCN] = 0; } if (held(99) || (mb & 2) != 0) { b |= 64; }
  if (g[U_NEXTW] != 0) {
    if (g[G_PHASE] == 1) { let ord = array<i32, 9>(0, 7, 1, 2, 8, 3, 4, 5, 6); var w = g[p + P_PEND]; if (w == 10) { w = g[p + P_READY]; } var at = 0; for (var i = 0; i < 9; i++) { if (ord[i] == w) { at = i; } }
      for (var i = 0; i < 9; i++) { at = (at + g[U_NEXTW] + 9) % 9; if (can_choose(p, ord[at])) { break; } } let n = ord[at]; b |= 4 | (select(select(n, 0, n == 7), 2, n == 8) << 3u); }
    g[U_NEXTW] = 0;
  } else { for (var k = 0; k < 8; k++) { if (held(49 + k)) { b |= 4 | (k << 3u); break; } } }
  // double click of the mouse button for forward (not in views 2 and 3)
  if (!top) { let now = select(0, 1, (mb & 4) != 0); if (now != g[U_DCB] && g[U_DCT] > 1) { g[U_DCB] = now; if (now != 0) { g[U_DCN] += 1; } if (g[U_DCN] == 2) { b |= 2; g[U_DCN] = 0; } else { g[U_DCT] = 0; } } else { g[U_DCT] += 1; if (g[U_DCT] > 20) { g[U_DCN] = 0; g[U_DCB] = 0; } } }
  if (g[U_PAUSEASK] != 0) { b = 129; } if (g[U_SAVEASK] != 0) { b = 130 + (g[U_SAVEASK] - 1) * 4; } g[U_PAUSEASK] = 0; g[U_SAVEASK] = 0;
  g[G_CMDF] = f; g[G_CMDS] = s; g[G_CMDT] = t; g[G_CMDB] = b;
}
fn release_all() { for (var i = 0; i < 256; i++) { g[KEYB + i] = 0; } g[U_MB] = 0; g[U_MDX] = 0; g[U_MDY] = 0; g[U_NEXTW] = 0; }
// ---- a player for tests (-bot): 1 fights, 2 fights and leaves, 3 stands still, 4 gives up now and then, 5 shoots the walls
fn botrnd() -> i32 { g[U_BOTR] = g[U_BOTR] * 1103515245 + 12345; return (g[U_BOTR] >> 16u) & 32767; }
fn bot() {
  let p = local(); let mo = g[p + P_MO]; let k = g[G_BOT]; let t = g[U_BOTT]; g[U_BOTT] = t + 1; var f = 0; var s = 0; var tu = 0; var b = 0;
  if (g[G_PHASE] != 1) { b = select(0, 1, t % 60 == 0); }
  else if (k == 3) { b = 0; } else if (k == 4 && t % 500 < 80) { b = 66; }
  else {
    var best = 0; var bd = IMAX;
    for (var o = g[G_HEAD]; o != 0; o = g[o + M_TNEXT]) { if (g[o] == K_MOBJ && (g[o + M_FLAGS] & MF_SHOOTABLE) != 0 && g[o + M_PLAYER] == 0 && ((ti(g[o + M_TYPE], TI_FLAGS) & MF_COUNTKILL) != 0 || g[o + M_TYPE] == MT_LOST_SOUL)) { let d = adist(g[o + M_X] - g[mo + M_X], g[o + M_Y] - g[mo + M_Y]); if (d < bd) { bd = d; best = o; } } }
    let moved = adist(g[mo + M_X] - g[U_BOTX], g[mo + M_Y] - g[U_BOTY]); g[U_BOTX] = g[mo + M_X]; g[U_BOTY] = g[mo + M_Y];
    if (g[U_BOTW] > 0) { g[U_BOTW] -= 1; f = 50; tu = g[U_BOTA] * 256; if ((t & 7) == 0) { b |= 2; } if ((t & 15) < 8) { b |= 1; } }
    else if (best != 0) { let a = (r2a(g[best + M_X] - g[mo + M_X], g[best + M_Y] - g[mo + M_Y]) - g[mo + M_ANG]) >> 16u; tu = (clamp(a, -2560, 2560) + 128) & ~255; f = select(50, -20, bd < 100 * U && g[p + P_READY] != 0 && g[p + P_READY] != 7); s = select(-24, 24, (t / 40) % 2 == 0); if (abs(a) < 1200) { b |= 1; }
      if (moved < 2 * U && (t & 7) == 0) { g[U_BOTW] = 10 + botrnd() % 30; g[U_BOTA] = botrnd() % 9 - 4; b |= 2; } }
    else if (k == 2 && g[G_COUNTDOWN] >= 0) { b = 2; } else { f = 25; tu = (botrnd() % 5 - 2) * 256; }
    if (k == 5) { b |= 1; }
    if (g[p + P_AMMO] < 60) { g[U_BOTD] = 1; } if (g[p + P_AMMO] > 180) { g[U_BOTD] = 0; } if (g[U_BOTD] != 0 || t % 700 < 60) { b = (b & ~1) | 64; }
    if (g[p + P_METER] == 100 && (t & 63) == 0) { b |= 4 | (6 << 3u); } else if (t % 300 == 299) { b |= 4 | ((botrnd() % 8) << 3u); }
  }
  g[G_CMDF] = f; g[G_CMDS] = s; g[G_CMDT] = tu; g[G_CMDB] = b;
}
@compute @workgroup_size(1) fn main() {
  if (g[G_INIT] != 4 || g[G_LOADREQ] != 0 || g[G_FATAL] != 0 || g[G_QUIT] != 0 || g[G_TICDONE] != 0 || g[U_INDONE] != 0 || g[G_RUN] <= 0 || g[G_SP] > STACK || g[U_LOADREQ] != 0 || g[U_MELTING] != 0 || (g[G_SAVEREQ] != 0 && g[U_LIVE] != 0)) { return; }
  g[U_INDONE] = 1;
  if (g[U_UIINIT] == 0) {
    g[U_UIINIT] = 1; g[U_SFXV] = 8; g[U_MUSV] = 8; g[U_SENS] = 5; g[U_PTX] = 320; g[U_PTY] = 100; g[U_SKULLT] = 10; g[U_MSGTX] = -1; g[U_LASTI + 3] = 2; g[U_DCT] = 0; g[U_BOTR] = g[G_BOT] * 7919;
    for (var i = 0; i < 63; i++) { let c = i + 33; let l = lump(nth(nth(nth(N"STCFN000", 5, c / 100), 6, (c / 10) % 10), 7, c % 10)); g[FONT + i] = select(0, lpos(l), l >= 0); }
  }
  if (g[U_LOADED] != 0) { // a saved game has just been put back
    g[U_LOADED] = 0; g[G_RND] = 0; g[G_RND2] = 0; g[G_WMN] = 0; g[G_WIPE] = 1; g[G_SNDRESET] = 1; g[G_LEVELNO] += 1; g[G_PAUSED] = 0; g[G_AMAP] = 0; g[G_DEMO] = 0; g[G_USERGAME] = 1; g[G_ACTION] = 0; g[G_TITLENEXT] = 0; g[G_VIEWPL] = g[G_CONSOLE]; g[G_SAVEREQ] = 0;
    for (var i = 0; i < g[G_NUMLINES]; i++) { g[g[G_LINES] + i * LS + L_SPLAT] = 0; } menu_off(); release_all();
  }
  if (g[U_SAVED] != 0) { g[U_SAVED] = 0; tell(TX_GAME_SAVED); }
  if (g[G_LEVELNO] != g[U_INLEV]) { g[U_INLEV] = g[G_LEVELNO]; release_all(); }
  g[U_MREST] += 1; if (g[U_MWAIT] > 0) { g[U_MWAIT] -= 1; }
  for (var i = 0; i < 64 && g[U_EVT] != g[U_EVH]; i++) {
    let e = EVQ + (g[U_EVT] & 63) * 4; g[U_EVT] += 1;
    switch (g[e]) {
      case 0: { key_down(g[e + 1]); }
      case 1: { let c = g[e + 1]; if (c == K_LEFT || c == K_RIGHT) { g[U_APANX] = 0; } if (c == K_UP || c == K_DOWN) { g[U_APANY] = 0; } if (c == 45 || c == 61) { g[U_AZOOM] = 0; } g[KEYB + (c & 255)] = 0; }
      case 2: {
        let old = g[U_MB]; let bt = g[e + 1]; let dx = g[e + 2]; let dy = g[e + 3]; let fresh = bt & ~old;
        if (g[G_MENU] != 0) { g[U_MB] = bt;
          if (g[U_ASK] == 1 && fresh != 0) { answer(false); continue; }
          if (g[U_MWAIT] == 0 && g[U_ASK] == 0 && g[U_EDIT] == 0) { g[U_MMX] += dx; g[U_MMY] += dy;
            if ((fresh & 2) != 0) { let x = menu_key(K_BACK); g[U_MWAIT] = 15; } else if ((fresh & 1) != 0) { let x = menu_key(K_ENTER); g[U_MWAIT] = 15; }
            else if (abs(g[U_MMX]) > 30) { let x = menu_key(select(K_LEFT, K_RIGHT, g[U_MMX] > 0)); g[U_MWAIT] = 5; g[U_MMX] = 0; } else if (abs(g[U_MMY]) > 30) { let x = menu_key(select(K_DOWN, K_UP, g[U_MMY] > 0)); g[U_MWAIT] = 5; g[U_MMY] = 0; } }
          continue; }
        if ((g[G_DEMO] != 0 || g[G_PHASE] == 0) && g[G_DEMOONCE] == 0) { g[U_MB] = bt; if (fresh != 0) { menu_to(1); ui_sound(sfx_swtchn); g[U_MWAIT] = 15; } continue; }
        g[U_MB] = bt; let sn = g[U_SENS] + 5;
        if (g[G_VIEW] >= 2) { g[U_PTX] = clamp(g[U_PTX] + dx * sn / 10, 0, 639); g[U_PTY] = clamp(g[U_PTY] - dy * sn / 10, 0, 335); if (dx != 0 || dy != 0 || fresh != 0) { g[U_AIMM] = 1; g[U_MREST] = 0; } }
        else { g[U_MDX] += dx * sn / 10; g[U_MDY] += dy * sn / 10; }
      }
      case 3: { g[U_NEXTW] = g[e + 1]; }
      default: { release_all(); }
    }
  }
  if (g[G_AMAP0] != 0 && g[G_PHASE] == 1 && g[G_AMAP] == 0 && g[G_CLOCK] > 2) { am_open(); }
  if (g[G_TITLENEXT] != 0) { title_step(); }
  if (g[G_BOT] != 0) { bot(); } else { command(); }
}
