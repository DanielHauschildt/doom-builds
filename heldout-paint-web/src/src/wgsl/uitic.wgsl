// After each tic of the game: sounds, face, messages, automap, intermission, finale, title pages (chapters 01, 10, 11)
//!enum U_ 700 WAN*10 WAT*10 FOWN*9 LASTI*10
// ---- intermission (chapter 10, section 5). U_WIPH 1 numbers 2 map 3 end
const PARS1 = array<i32, 27>(30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135);
const PARS2 = array<i32, 32>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30);
fn par_of(e: i32, m: i32) -> i32 {
  if (g[G_EDITION] == 3) { if (m > 32) { return -168538955 / 35; } return PARS2[m - 1]; }
  if (e == 4) { return PARS2[clamp(m, 1, 9)]; } if (e < 1 || e > 3) { return 0; } return PARS1[(e - 1) * 9 + m - 1];
}
fn wi_anims() {        // set up: episodes 1 and 3 draw
  for (var i = 0; i < 10; i++) { g[U_WAN + i] = -1; g[U_WAT + i] = 0; }
  let e = g[G_EPISODE]; if (g[G_EDITION] == 3 || e > 3) { return; }
  if (e == 1) { for (var i = 0; i < 10; i++) { g[U_WAT + i] = g[U_WICLK] + 1 + rnd2() % 11; } }
  if (e == 2) { for (var i = 0; i < 9; i++) { g[U_WAT + i] = g[U_WICLK] + 1; } }
  if (e == 3) { for (var i = 0; i < 6; i++) { g[U_WAT + i] = g[U_WICLK] + 1 + rnd2() % select(11, 8, i == 5); } }
}
fn wi_anim_tic() {
  let e = g[G_EPISODE]; if (g[G_EDITION] == 3 || e > 3) { return; }
  let n = select(select(6, 9, e == 2), 10, e == 1);
  for (var i = 0; i < n; i++) {
    if (g[U_WICLK] != g[U_WAT + i]) { continue; }
    if (e == 2) { let a = g[U_WAN + i];
      if (i < 7) { if (g[G_NEXTMAP] == i + 2) { g[U_WAN + i] = 0; } }
      else if (i == 8) { if (g[G_NEXTMAP] == 9) { g[U_WAN + i] = 0; } }
      else if (g[G_NEXTMAP] == 9 && g[U_WIPH] != 1) { g[U_WAN + i] = min(a + 1, 2); g[U_WAT + i] = g[U_WICLK] + 11; }
    } else { g[U_WAN + i] = (g[U_WAN + i] + 1) % 3; g[U_WAT + i] = g[U_WICLK] + select(11, 8, e == 3 && i == 5); }
  }
}
fn wi_start() {
  g[U_WIPH] = 1; g[U_WICLK] = 0; g[U_WIHURRY] = 0; g[U_WIST] = 1; g[U_WIPAUSE] = 35; g[U_WIT] = -1; g[U_WIPAR] = -1;
  g[U_WIGT] = g[G_CLOCK] / 35; g[U_WIGP] = par_of(g[G_EPISODE], g[G_LASTMAP]); g[U_WIP] = -1; g[U_WIGPA] = g[G_NY] * 100 / max(g[G_NIN], 1);
  g[U_WIMODE] = select(select(0, 1, g[G_NET] != 0), 2, g[G_DM] != 0); g[U_WIFR] = 0; var sum = 0;
  for (var i = 0; i < 4; i++) { let p = pofs(i); let w = WIV + i * 8; let s = select(0, -1, g[U_WIMODE] == 0);
    for (var k = 0; k < 8; k++) { g[w + k] = s; g[w + 32 + k] = 0; }
    g[w + 32] = g[p + P_KILLS] * 100 / max(g[G_TOTKILL], 1); g[w + 33] = g[p + P_ITEMS] * 100 / max(g[G_TOTITEM], 1); g[w + 34] = g[p + P_SECRETS] * 100 / max(g[G_TOTSECRET], 1);
    var f = 0; for (var k = 0; k < 4; k++) { let v = g[p + P_FRAGS + k]; if (g[pofs(k) + P_IN] != 0) { if (k == i) { f -= v; } else { f += v; } } if (g[U_WIMODE] == 2) { g[w + 32 + k] = v; } }
    g[w + 36] = f; if (g[p + P_IN] != 0) { sum += f; } }
  if (g[U_WIMODE] == 1) { g[U_WIP] = 0; sum += g[U_WIFRL]; g[U_WIFR] = select(0, 1, sum != 0); g[U_WIFRL] = g[U_WIFR]; }
  wi_anims();
}
fn wi_all() { for (var i = 0; i < 4; i++) { for (var k = 0; k < 8; k++) { g[WIV + i * 8 + k] = g[WIV + 32 + i * 8 + k]; } } g[U_WIT] = g[U_WIGT]; g[U_WIPAR] = g[U_WIGP]; g[U_WIP] = g[U_WIGPA]; ui_sound(sfx_barexp); }
fn wi_next() {
  g[U_WIHURRY] = 0;
  if (g[G_EDITION] == 3) { g[U_WIPH] = 3; g[U_WICNT] = 10; } else { g[U_WIPH] = 2; g[U_WICNT] = 140; wi_anims(); }
}
fn wi_numbers() {
  let mode = g[U_WIMODE]; let last = select(12, 4, mode == 2);       // 12 the wait
  if (g[U_WIHURRY] != 0 && g[U_WIST] != last) { g[U_WIHURRY] = 0; wi_all(); g[U_WIST] = last; }
  let st = g[U_WIST]; let beat = (g[U_WICLK] & 3) == 0;
  if (st == last) { if (g[U_WIHURRY] != 0) { if (mode != 2) { ui_sound(sfx_sgcock); } wi_next(); } return; }
  if ((st & 1) == 1) { g[U_WIPAUSE] -= 1; if (g[U_WIPAUSE] == 0) { g[U_WIST] = st + 1; g[U_WIPAUSE] = 35; } return; }
  if (beat) { ui_sound(sfx_pistol); }
  if (mode == 2) {
    var moved = false; for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let w = WIV + i * 8;
      for (var k = 0; k < 4; k++) { if (g[pofs(k) + P_IN] != 0 && g[w + k] != g[w + 32 + k]) { g[w + k] = clamp(g[w + k] + select(1, -1, g[w + 32 + k] < 0), -99, 99); moved = true; } } g[w + 4] = clamp(g[w + 36], -99, 99); }
    if (!moved) { ui_sound(sfx_barexp); g[U_WIST] = 3; } return;
  }
  if (st <= 6) {         // 2 kills 4 items 6 secrets
    let k = st / 2 - 1; var more = false;
    for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0 || (mode == 0 && i != g[G_CONSOLE])) { continue; } let w = WIV + i * 8 + k; g[w] += 2; if (g[w] >= g[w + 32]) { g[w] = g[w + 32]; } else { more = true; } }
    if (!more) { ui_sound(sfx_barexp); g[U_WIST] = st + 1; } return;
  }
  if (st == 8) { g[U_WIP] += 2; if (g[U_WIP] >= g[U_WIGPA]) { g[U_WIP] = g[U_WIGPA]; ui_sound(sfx_barexp); g[U_WIST] = select(9, 11, mode == 1 && g[U_WIFR] == 0); } return; }
  if (mode == 1) { var more = false; for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let w = WIV + i * 8 + 4; g[w] += 1; if (g[w] >= g[w + 32]) { g[w] = g[w + 32]; } else { more = true; } } if (!more) { ui_sound(sfx_pldeth); g[U_WIST] = 11; } return; }
  g[U_WIT] = min(g[U_WIT] + 3, g[U_WIGT]); g[U_WIPAR] = min(g[U_WIPAR] + 3, g[U_WIGP]);
  if (g[U_WIT] >= g[U_WIGT] && g[U_WIPAR] >= g[U_WIGP]) { ui_sound(sfx_barexp); g[U_WIST] = 11; }
}
fn world_done() {
  if (g[G_SECRETEXIT] != 0) { g[local() + P_DIDSEC] = 1; }
  if (g[G_EDITION] == 3) { let m = g[G_LASTMAP]; if (m == 6 || m == 11 || m == 20 || m == 30 || (g[G_SECRETEXIT] != 0 && (m == 15 || m == 31))) { g[G_PHASE] = 3; finale_start(); return; } }
  g[G_ACTION] = GA_WORLDDONE;
}
fn intermission() {
  g[U_WICLK] += 1;
  for (var i = 0; i < 4; i++) { let p = pofs(i); if (g[p + P_IN] == 0) { continue; } let b = g[p + P_CB];
    if ((b & 1) != 0) { if (g[p + P_ATKDN] == 0) { g[U_WIHURRY] = 1; } g[p + P_ATKDN] = 1; } else { g[p + P_ATKDN] = 0; }
    if ((b & 2) != 0) { if (g[p + P_USEDN] == 0) { g[U_WIHURRY] = 1; } g[p + P_USEDN] = 1; } else { g[p + P_USEDN] = 0; } }
  wi_anim_tic();
  switch (g[U_WIPH]) {
    case 1: { wi_numbers(); }
    case 2: { g[U_WICNT] -= 1; if (g[U_WICNT] == 0 || g[U_WIHURRY] != 0) { g[U_WIPH] = 3; g[U_WICNT] = 10; g[U_WIHURRY] = 0; g[U_WIPTR] = 1; } else { g[U_WIPTR] = select(0, 1, (g[U_WICNT] & 31) < 20); } }
    default: { g[U_WICNT] -= 1; if (g[U_WICNT] == 0) { world_done(); } }
  }
}
// ---- finale (section 6). U_FST 0 text 1 picture 2 cast
fn finale_text() -> i32 {
  if (g[G_EDITION] != 3) { return TX_FINALE_E1 + clamp(g[G_EPISODE], 1, 4) - 1; }
  switch (g[G_MAP]) { case 6: { return TX_FINALE_MAP06; } case 11: { return TX_FINALE_MAP11; } case 20: { return TX_FINALE_MAP20; } case 30: { return TX_FINALE_MAP30; } case 15: { return TX_FINALE_MAP15; } default: { return TX_FINALE_MAP31; } }
}
fn finale_start() { g[G_AMAP] = 0; g[U_FST] = 0; g[U_FCNT] = 0; g[U_FTEXT] = finale_text(); g[U_FEND] = 0; }
const CAST = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER);
const CASTS = array<i32, 60>(154, sfx_dshtgn, 185, sfx_pistol, 218, sfx_shotgn, 256, sfx_vilatk, 336, sfx_skeswg, 338, sfx_skepch, 340, sfx_skeatk, 377, sfx_firsht, 380, sfx_firsht, 383, sfx_firsht,
  417, sfx_shotgn, 418, sfx_shotgn, 419, sfx_shotgn, 454, sfx_claw, 486, sfx_sgtatk, 505, sfx_firsht, 538, sfx_firsht, 567, sfx_firsht, 590, sfx_sklatk, 616, sfx_shotgn, 617, sfx_shotgn, 648, sfx_plasma, 685, sfx_rlaunc, 687, sfx_rlaunc, 689, sfx_rlaunc, 710, sfx_sklatk, 0, 0, 0, 0, 0, 0, 0, 0);
fn cast_start() { g[G_WIPE] = 1; g[U_FST] = 2; g[U_CAN] = 0; g[U_CAS] = ti(CAST[0], TI_SEE); g[U_CAT] = stf(g[U_CAS], 2); g[U_CADIE] = 0; g[U_CAF] = 0; g[U_CAMEL] = 0; g[U_CAATK] = 0; }
fn cast_tic() {
  g[U_CAT] -= 1; if (g[U_CAT] > 0) { return; }
  let s = g[U_CAS]; var endatk = false;
  if (stf(s, 2) == -1 || stf(s, 4) == 0) {
    let n = (g[U_CAN] + 1) % 17; g[U_CAN] = n; g[U_CADIE] = 0; let t = CAST[n]; ui_sound(ti(t, TI_SEESND)); g[U_CAS] = ti(t, TI_SEE); g[U_CAF] = 0;
  } else if (s == 154) { endatk = true; }
  else { let n = stf(s, 4); g[U_CAS] = n; g[U_CAF] += 1; for (var i = 0; i < 26; i++) { if (CASTS[i * 2] == n) { ui_sound(CASTS[i * 2 + 1]); } } }
  let t = CAST[g[U_CAN]];
  if (!endatk) {
    if (g[U_CAF] == 12) { g[U_CAATK] = 1; let m = g[U_CAMEL]; g[U_CAMEL] = 1 - m; var a = ti(t, select(TI_MISSILE, TI_MELEE, m != 0)); if (a == 0) { a = ti(t, select(TI_MELEE, TI_MISSILE, m != 0)); } g[U_CAS] = a; }
    if (g[U_CAATK] != 0 && (g[U_CAF] == 24 || g[U_CAS] == ti(t, TI_SEE))) { endatk = true; }
  }
  if (endatk) { g[U_CAATK] = 0; g[U_CAF] = 0; g[U_CAS] = ti(t, TI_SEE); }
  g[U_CAT] = stf(g[U_CAS], 2); if (g[U_CAT] == -1) { g[U_CAT] = 15; }
}
fn finale() {
  if (g[G_EDITION] == 3 && g[U_FCNT] > 50) { var b = 0; for (var i = 0; i < 4; i++) { b |= g[pofs(i) + P_CB]; } if (b != 0) { if (g[G_MAP] == 30) { cast_start(); } else { g[G_ACTION] = GA_WORLDDONE; } } }
  g[U_FCNT] += 1; if (g[U_FST] == 2) { cast_tic(); return; } if (g[G_EDITION] == 3) { return; }
  if (g[U_FST] == 0 && g[U_FCNT] > 3 * txlen(g[U_FTEXT]) + 250) { g[U_FCNT] = 0; g[U_FST] = 1; g[G_WIPE] = 1; }
  if (g[U_FST] == 1 && g[G_EPISODE] == 3 && g[U_FCNT] >= 1180) { let n = min((g[U_FCNT] - 1180) / 5, 6); if (n > g[U_FEND]) { g[U_FEND] = n; ui_sound(sfx_pistol); } }
}
// ---- the face (section 1.4): U_FACE 0-2 straight 3 turned A 4 turned B 5 ouch 6 grin 7 rage 8 god 9 dead, plus 16 x pain level
fn set_face(k: i32, rank: i32, time: i32) { g[U_FACE] = k + 16 * ((100 - min(g[local() + P_HEALTH], 100)) * 5 / 101); g[U_FRANK] = rank; g[U_FTIME] = time; }
fn face() {
  let p = local(); let mo = g[p + P_MO]; let r = rnd2(); let hp = g[p + P_HEALTH];
  if (g[U_FMO] != mo || g[U_FLEV] != g[G_LEVELNO]) { g[U_FMO] = mo; g[U_FLEV] = g[G_LEVELNO]; g[U_FACE] = 0; g[U_FOLD] = -1; for (var i = 0; i < 9; i++) { g[U_FOWN + i] = g[p + P_OWN + i]; } g[U_MSGON] = 0; g[U_MSGPROT] = 0; g[U_MSGPRI] = 0; }
  if (g[U_FRANK] < 10 && hp == 0) { set_face(9, 9, 1); }
  if (g[U_FRANK] < 9 && g[p + P_BONUS] != 0) { var d = false; for (var i = 0; i < 9; i++) { if (g[U_FOWN + i] != g[p + P_OWN + i]) { d = true; g[U_FOWN + i] = g[p + P_OWN + i]; } } if (d) { set_face(6, 8, 70); } }
  let up = hp - g[U_FOLD] > 20; let at = g[p + P_ATTACKER];
  if (g[U_FRANK] < 8 && g[p + P_RED] != 0 && at != 0 && at != mo) {
    var k = 5;
    if (!up) { let a = u32(r2a(g[at + M_X] - g[mo + M_X], g[at + M_Y] - g[mo + M_Y])); let b = u32(g[mo + M_ANG]); var d = 0u; var right = false;
      if (a > b) { d = a - b; right = d > 0x80000000u; } else { d = b - a; right = d <= 0x80000000u; } k = select(select(4, 3, right), 7, d < 0x20000000u); }
    set_face(k, 7, 35);
  }
  if (g[U_FRANK] < 7 && g[p + P_RED] != 0) { if (up) { set_face(5, 7, 35); } else { set_face(7, 6, 35); } }
  if (g[U_FRANK] < 6) { if (g[p + P_ATKDN] != 0) { if (g[U_FFIRE] == 0) { g[U_FFIRE] = 71; } else { g[U_FFIRE] -= 1; if (g[U_FFIRE] == 1) { set_face(7, 5, 1); g[U_FFIRE] = 2; } } } else { g[U_FFIRE] = 0; } }   // counts one more than the spec, 0 is none
  if (g[U_FRANK] < 5 && ((g[p + P_CHEATS] & 2) != 0 || g[p + P_POW] != 0)) { set_face(8, 4, 1); }
  if (g[U_FTIME] == 0) { set_face(r % 3, 0, 17); }
  g[U_FTIME] -= 1; g[U_FOLD] = hp;
}
fn messages() {
  let p = local();
  if (g[U_MSGCNT] != 0) { g[U_MSGCNT] -= 1; if (g[U_MSGCNT] == 0) { g[U_MSGON] = 0; g[U_MSGPROT] = 0; } }
  if (g[U_NOMSG] == 0 || g[U_MSGPRI] != 0) { if (g[p + P_MSG] != 0 && (g[U_MSGPROT] == 0 || g[U_MSGPRI] != 0)) { g[U_MSGTX] = g[p + P_MSG] - 1; g[U_MSGN] = g[U_MSGARG]; g[p + P_MSG] = 0; g[U_MSGON] = 1; g[U_MSGCNT] = 140; g[U_MSGPROT] = g[U_MSGPRI]; g[U_MSGPRI] = 0; } }
}
fn automap_tic() {
  let mo = g[local() + P_MO];
  if (g[U_ANOFOLLOW] == 0 && (g[U_AFX] != g[mo + M_X] || g[U_AFY] != g[mo + M_Y])) {
    g[U_AX] = am_px(mul(g[mo + M_X], g[U_ASC]) >> 16u) - g[U_AW] / 2; g[U_AY] = am_px(mul(g[mo + M_Y], g[U_ASC]) >> 16u) - g[U_AH] / 2; g[U_AFX] = g[mo + M_X]; g[U_AFY] = g[mo + M_Y];
  }
  if (g[U_AZOOM] != 0) { am_rescale(clamp(mul(g[U_ASC], select(64250, 66846, g[U_AZOOM] > 0)), g[U_AMINS], 344064)); }
  if (g[U_APANX] != 0 || g[U_APANY] != 0) { g[U_ANOFOLLOW] = 1; g[U_AFX] = IMAX; g[U_AX] += g[U_APANX]; g[U_AY] += g[U_APANY]; am_limit(); }
}
fn queued() { for (var i = 0; i < g[UIQ]; i++) { start_sound(0, g[UIQ + 1 + i], 0, 0, 0, 0, 0, -1); } g[UIQ] = 0; }
@compute @workgroup_size(1) fn main() {
  if (g[G_TICDONE] != 1) { return; } g[G_TICDONE] = 2;
  // the sounds of this tic, in order; places and listener are those of the moment they began
  if (g[U_PICS] != 0) { g[U_PICS] = 0; for (var c = 0; c < 8; c++) { let q = CHN + c * 12; if (g[q + 1] != 0) { g[q + 4] += (g[q + 7] * 315) >> 10u; if ((g[q + 4] >> 6u) >= g[q + 5]) { g[q + 1] = 0; } } } }
  if (g[G_SNDRESET] != 0) { g[G_SNDRESET] = 0; for (var c = 0; c < 8; c++) { g[CHN + c * 12 + 1] = 0; } }
  queued();
  for (var i = 0; i < g[G_SNDN]; i++) { let q = SNDQ + i * 8; if (g[q + 1] == 0) { stop_src(g[q]); } else { start_sound(g[q], g[q + 1], g[q + 2], g[q + 3], g[q + 4], g[q + 5], g[q + 6], g[q + 7]); } }
  g[G_SNDN] = 0;
  switch (g[G_PHASE]) {
    case 0: { g[U_PAGET] -= 1; if (g[U_PAGET] < 0) { g[G_TITLENEXT] = 1; } }
    case 1: { if (g[G_NODRAW] == 0) { face(); if (g[G_AMAP] != 0) { automap_tic(); } } messages(); }
    case 2: { if (g[G_WISTART] != 0) { g[G_WISTART] = 0; wi_start(); } intermission(); }
    default: { if (g[G_FINSTART] != 0) { g[G_FINSTART] = 0; finale_start(); } finale(); }
  }
  g[U_SKULL] = select(g[U_SKULL], 1 - g[U_SKULL], g[U_SKULLT] <= 1); g[U_SKULLT] = select(g[U_SKULLT] - 1, 8, g[U_SKULLT] <= 1);
  if (g[G_NODRAW] != 0) { return; } queued();
  // volumes follow the positions now
  let l = g[local() + P_MO];
  for (var c = 0; c < 8; c++) { let q = CHN + c * 12; let s = g[q]; if (g[q + 1] == 0 || s == 0 || s == l || g[G_PHASE] != 1) { continue; }
    var x = 0; var y = 0; if (s >= POOL && s < HEAP) { x = g[s + M_X]; y = g[s + M_Y]; } else { x = g[s + C_SOX]; y = g[s + C_SOY]; }
    let r = hear(x, y, g[l + M_X], g[l + M_Y], g[l + M_ANG]); if (r.z == 0) { g[q + 1] = 0; } else { g[q + 2] = r.x; g[q + 3] = r.y; } }
  // does this tic get a picture, and does it begin with a melt
  if (g[G_GAMECLOCK] == 0 && g[G_DEMOONCE] != 0) { return; }
  g[U_PICS] = 1; g[U_PICNO] += 1; g[U_MELTNOW] = 0;
  if (g[G_WIPE] != 0 || g[G_PHASE] != g[U_LASTKIND]) {
    g[U_MELTNOW] = 1; g[U_LASTKIND] = g[G_PHASE]; g[G_WIPE] = 0;
    var v = -(rnd2() & 15); g[MELT] = v; for (var i = 1; i < 320; i++) { v = clamp(v + rnd2() % 3 - 1, -15, 0); if (i < 160) { g[MELT + i] = v; } }
  }
}
