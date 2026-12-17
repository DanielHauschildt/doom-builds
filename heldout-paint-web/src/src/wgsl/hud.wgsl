// The list of what is drawn on the screen of 320 x 200: status bar, texts, menus, intermission, finale (chapter 10), and the palette
var<private> dn: i32; var<private> fa: array<i32, 3>;
fn item(k: i32, x: i32, y: i32, a: i32, b: i32, c: i32) { if (dn >= DLN) { return; } let q = DLB + dn * 6; dn++; g[q] = k; g[q + 1] = x; g[q + 2] = y; g[q + 3] = a; g[q + 4] = b; g[q + 5] = c; }
fn patch_at(p: i32, x: i32, y: i32, k: i32) { item(k, x - ws(p + 4), y - ws(p + 6), p, ws(p), ws(p + 2)); }
fn P(n: vec2<i32>, x: i32, y: i32) { item(16, x, y, n.x, n.y, 0); }      // the name is looked up at the end: calls cost a lot of compile time
fn look_up() { for (var i = 0; i < dn; i++) { let q = DLB + i * 6; let k = g[q]; if (k < 16) { continue; } var p = g[q + 3]; g[q] = 1; if (k == 16) { let l = lump(vec2(p, g[q + 4])); g[q + 4] = 0; if (l < 0) { continue; } p = lpos(l); } g[q + 1] -= ws(p + 4); g[q + 2] -= ws(p + 6); g[q + 3] = p; g[q + 4] = ws(p); g[q + 5] = ws(p + 2); } }
fn pw(n: vec2<i32>) -> i32 { let l = lump(n); if (l < 0) { return 0; } return ws(lpos(l)); }
fn phh(n: vec2<i32>) -> i32 { let l = lump(n); if (l < 0) { return 0; } return ws(lpos(l) + 2); }
fn full(n: vec2<i32>) { P(n, 0, 0); }
// ---- texts
fn chr(c0: i32, x: i32, y: i32) -> i32 { let c = upc(c0); if (c < 33 || c > 95) { return x + 4; } let p = g[FONT + c - 33]; if (p == 0) { return x + 4; } let w = ws(p); if (x + w > 320) { return 400; } item(17, x, y, p, 0, 0); return x + w; }
fn dec(v: i32, x0: i32, y: i32) -> i32 { var x = x0; var d = 1; while (v / d >= 10) { d *= 10; } for (; d > 0; d /= 10) { x = chr(48 + (v / d) % 10, x, y); } return x; }
fn hex(v: i32, x0: i32, y: i32) -> i32 { var x = x0; var on = false; for (var i = 7; i >= 0; i--) { let d = (v >> (u32(i) * 4u)) & 15; if (d != 0 || i == 0) { on = true; } if (on) { x = chr(select(48 + d, 87 + d, d > 9), x, y); } } return x; }
fn desc(q: i32, x0: i32, y: i32) -> i32 { var x = x0; for (var i = 0; i < g[q]; i++) { x = chr(g[q + 1 + i], x, y); } return x; }
fn txt(t: i32, x0: i32, y0: i32, most: i32, step: i32) -> i32 {
  var x = x0; var y = y0; var a = 0; let n = min(txlen(t), most);
  for (var i = 0; i < n; i++) { let c = txc(t, i); if (c == 10) { x = x0; y += step; continue; } if (x >= 400) { break; }
    if (c == 37 && i + 1 < txlen(t)) { let d = txc(t, i + 1); if (d == 120) { x = hex(fa[a], x, y); a++; i++; continue; } if (d == 115) { x = desc(SAVD + (g[U_QSLOT] - 1) * 25, x, y); i++; continue; } }
    x = chr(c, x, y); }
  return x;
}
fn linew(t: i32, from0: i32) -> i32 { var w = 0; for (var i = from0; i < txlen(t); i++) { let c = txc(t, i); if (c == 10) { break; } if (c == 37 && txc(t, i + 1) == 115) { let q = SAVD + (g[U_QSLOT] - 1) * 25; for (var k = 0; k < g[q]; k++) { w += chw(g[q + 1 + k]); } i++; continue; } w += chw(c); } return w; }
fn lines_of(t: i32) -> i32 { var n = 1; for (var i = 0; i < txlen(t); i++) { if (txc(t, i) == 10) { n++; } } return n; }
fn centered(t: i32, y0: i32, step: i32) -> i32 {
  var y = y0; var i = 0; let n = txlen(t);
  loop { var x = 160 - linew(t, i) / 2; while (i < n) { let c = txc(t, i); i++; if (c == 10) { break; } if (c == 37 && i < n) { if (txc(t, i) == 115) { x = desc(SAVD + (g[U_QSLOT] - 1) * 25, x, y); i++; continue; } } x = chr(c, x, y); } y += step; if (i >= n) { break; } }
  return y;
}
fn declen(v: i32) -> i32 { var n = 1; var d = v; while (d >= 10) { d /= 10; n++; } return n; }
// ---- numbers with graphics, ending at x
fn num(x0: i32, y: i32, v0: i32, places: i32, base: vec2<i32>, at: i32, minus: vec2<i32>) -> i32 {
  if (v0 == 1994) { return x0; } var v = abs(v0); if (v0 < 0 && places == 2) { v = min(v, 9); } if (v0 < 0 && places == 3) { v = min(v, 99); }
  let w = pw(base); var x = x0; for (var i = 0; i < select(places, 9, places <= 0); i++) { x -= w; P(nth(base, at, v % 10), x, y); v /= 10; if (v == 0) { break; } } if (v0 < 0) { P(minus, x - 8, y); x -= 8; } return x;
}
fn winum(x: i32, y: i32, v: i32) -> i32 { return num(x, y, v, 0, N"WINUM0", 5, N"WIMINUS"); }
fn percent(x: i32, y: i32, v: i32) { if (v < 0) { return; } P(N"WIPCNT", x, y); let r = winum(x, y, v); }
fn two(x: i32, y: i32, v: i32) -> i32 { let w = pw(N"WINUM0"); P(nth(N"WINUM0", 5, v % 10), x - w, y); P(nth(N"WINUM0", 5, (v / 10) % 10), x - 2 * w, y); return x - 2 * w; }
fn witime(x0: i32, y: i32, v: i32) {
  if (v < 0) { return; } if (v > 3599) { P(N"WISUCKS", x0 - pw(N"WISUCKS"), y); return; }
  var x = two(x0, y, v % 60); x -= pw(N"WICOLON"); P(N"WICOLON", x, y); if (v >= 60) { x = two(x, y, v / 60); }
}
// ---- status bar (section 1)
fn status_bar() {
  let p = local(); let stn = N"STTNUM0"; let sm = N"STYSNUM0"; let mi = N"STTMINUS"; let none = vec2(0, 0); var r = 0;
  if (lump(N"STBAR") >= 0) { P(N"STBAR", 0, 168); } else { P(N"STMBARL", 0, 168); P(N"STMBARR", 104, 168); }
  if (g[G_NET] != 0) { P(N"STFB0", 143, 168); }
  r = num(44, 171, g[p + P_AMMO], 3, stn, 6, mi);
  let order = array<i32, 4>(0, 1, 3, 2); for (var i = 0; i < 4; i++) { r = num(288, 173 + i * 6, g[p + P_AMMO + order[i]], 3, sm, 7, none); r = num(314, 173 + i * 6, g[p + P_MAXA + order[i]], 3, sm, 7, none); }
  P(N"STTPRCNT", 90, 171); r = num(90, 171, g[p + P_HEALTH], 3, stn, 6, mi); P(N"STTPRCNT", 221, 171); r = num(221, 171, g[p + P_ARMOR], 3, stn, 6, mi);
  if (g[G_DM] == 0) { P(N"STARMS", 104, 168); for (var i = 0; i < 6; i++) { let own = g[p + P_OWN + i + 1] != 0 && (i != 5 || g[p + P_METER] >= 100); P(nth(select(N"STGNUM2", N"STYSNUM2", own), select(6, 7, own), i), 111 + (i % 3) * 12, 172 + (i / 3) * 10); } }
  else { var f = 0; let me = g[G_CONSOLE]; for (var i = 0; i < 4; i++) { f += select(1, -1, i == me) * g[p + P_FRAGS + i]; } r = num(138, 171, f, 2, stn, 6, mi); }
  let k = g[U_FACE] & 15; let l = g[U_FACE] >> 4u; var fn2 = N"STFST00"; var at = 5;
  switch (k) { case 0, 1, 2: { fn2 = nth(fn2, 6, k); } case 3: { fn2 = N"STFTR00"; } case 4: { fn2 = N"STFTL00"; } case 5: { fn2 = N"STFOUCH0"; at = 7; } case 6: { fn2 = N"STFEVL0"; at = 6; } case 7: { fn2 = N"STFKILL0"; at = 7; } case 8: { fn2 = N"STFGOD0"; at = -1; } default: { fn2 = N"STFDEAD0"; at = -1; } }
  if (at >= 0) { fn2 = nth(fn2, at, l); } P(fn2, 143, 168);
  for (var i = 0; i < 3; i++) { if (g[p + P_KEYS + i + 3] != 0) { P(nth(N"STKEYS0", 6, i + 3), 239, 171 + i * 10); } else if (g[p + P_KEYS + i] != 0) { P(nth(N"STKEYS0", 6, i), 239, 171 + i * 10); } }
}
fn border() {
  let b = g[G_BLOCKS]; let w = b * 32; let h = (168 * b / 10) & ~7; let l = (320 - w) / 2; let t = (168 - h) / 2; let f = lpos(select(lump(N"FLOOR7_2"), lump(N"GRNROCK"), g[G_EDITION] == 3));
  item(3, 0, 0, f, 320, t); item(3, 0, t + h, f, 320, 168 - t - h); item(3, 0, t, f, l, h); item(3, l + w, t, f, 320 - l - w, h);
  for (var x = l; x <= l + w - 8; x += 8) { P(N"BRDR_T", x, t - 8); P(N"BRDR_B", x, t + h); } for (var y = t; y <= t + h - 8; y += 8) { P(N"BRDR_L", l - 8, y); P(N"BRDR_R", l + w, y); }
  P(N"BRDR_TL", l - 8, t - 8); P(N"BRDR_TR", l + w, t - 8); P(N"BRDR_BL", l - 8, t + h); P(N"BRDR_BR", l + w, t + h);
}
fn hudline(t: i32, v: i32, y: i32, pct: bool) {
  var w = linew(t, 0) + 4; var d = v; loop { w += chw(48 + d % 10); d /= 10; if (d == 0) { break; } } if (pct) { w += chw(37); }
  var x = txt(t, 319 - w, y, 99, 9); x = dec(v, x + 4, y); if (pct) { x = chr(37, x, y); }
}
fn level() {
  let amap = g[G_AMAP] != 0; let view = g[G_VIEW]; let p = local(); let mo = g[p + P_MO]; var r = 0;
  if (amap) { item(5, 0, 0, 0, 320, 168); } else if (view == 0 && g[G_BLOCKS] < 10) { border(); }
  if (amap || view > 0 || g[G_BLOCKS] < 11) { status_bar(); }
  if (g[U_MSGON] != 0 && g[U_MSGTX] >= 0) { fa = array<i32, 3>(g[mo + M_ANG], g[mo + M_X], g[mo + M_Y]); r = txt(g[U_MSGTX], 0, 0, 80, 9); if (g[U_MSGTX] == TX_MARKED_SPOT) { r = dec(g[U_MSGN], r + 4, 0); } }
  let hy = select(0, 8, r > 240);      // below a long message
  if (amap) { var t = TX_TITLE_MAP01 + g[G_MAP] - 1; if (g[G_EDITION] != 3) { t = select(TX_TITLE_E1M1 + (g[G_EPISODE] - 1) * 9 + g[G_MAP] - 1, TX_TITLE_EPISODE_5, g[G_EPISODE] > 4); } if (g[G_EDITION] != 3 || g[G_MAP] <= 32) { r = txt(t, 0, 160, 80, 9); } }
  hudline(TX_V_PAINT, g[G_NY] * 100 / max(g[G_NIN], 1), hy, true); hudline(TX_V_LEFT, g[G_LEFT], hy + 8, false); hudline(TX_V_STORM, g[p + P_METER], hy + 16, false);
  if (g[G_COUNTDOWN] >= 0) { r = centered(TX_V_ALL_CLEAR, 56, 9); r = centered(TX_V_HOLD_USE_TO_LEAVE, 66, 9); }
}
// ---- intermission (section 5)
const SPOTS = array<i32, 54>(185, 164, 148, 143, 69, 122, 209, 102, 116, 89, 166, 55, 71, 56, 135, 29, 71, 24, 254, 25, 97, 50, 188, 64, 128, 78, 214, 92, 133, 130, 208, 136, 148, 140, 235, 158, 156, 168, 48, 154, 174, 95, 265, 75, 130, 48, 279, 23, 198, 48, 140, 25, 281, 136);
const APOS = array<i32, 52>(224, 104, 184, 160, 112, 136, 72, 112, 88, 96, 64, 48, 192, 40, 136, 16, 80, 16, 64, 24, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 128, 136, 192, 144, 128, 136, 0, 0, 104, 168, 40, 136, 160, 96, 104, 80, 120, 32, 40, 0);
fn mapname(m: i32) -> vec2<i32> { if (g[G_EDITION] == 3) { return nth(nth(N"CWILV00", 5, (m - 1) / 10), 6, (m - 1) % 10); } return nth(nth(N"WILV00", 4, g[G_EPISODE] - 1), 5, m - 1); }
fn mid(n: vec2<i32>, y: i32) { P(n, (320 - pw(n)) / 2, y); }
fn fits(n: vec2<i32>, x: i32, y: i32) -> bool { let l = lump(n); if (l < 0) { return false; } let p = lpos(l); let a = x - ws(p + 4); let b = y - ws(p + 6); return a >= 0 && b >= 0 && a + ws(p) < 320 && b + ws(p + 2) < 200; }
fn finished() { let m = mapname(g[G_LASTMAP]); if (g[G_EDITION] == 3 && g[G_LASTMAP] == 33) { mid(N"WIF", 2); return; } mid(m, 2); mid(N"WIF", 2 + 5 * phh(m) / 4); }
fn inter() {
  let e = g[G_EPISODE]; let d2 = g[G_EDITION] == 3; let w = WIV + g[G_CONSOLE] * 8; let ph = g[U_WIPH];
  if (d2 || e > 3) { full(N"INTERPIC"); } else { full(nth(N"WIMAP0", 5, e - 1));
    for (var i = 0; i < select(select(6, 9, e == 2), 10, e == 1); i++) { let a = g[U_WAN + i]; if (a < 0) { continue; } let q = (e - 1) * 20 + i * 2; P(nth(nth(nth(N"WIA00000", 3, e - 1), 5, select(i, 4, e == 2 && i == 8)), 7, a), APOS[q], APOS[q + 1]); } }
  if (ph == 1) {
    let mode = g[U_WIMODE]; let wn = pw(N"WINUM0"); finished();
    if (mode == 0) {
      let h = 3 * phh(N"WINUM0") / 2; P(N"WIOSTK", 50, 50); percent(270, 50, g[w]); P(N"WIOSTI", 50, 50 + h); percent(270, 50 + h, g[w + 1]); P(N"WISCRT2", 50, 50 + 2 * h); percent(270, 50 + 2 * h, g[w + 2]);
      let r = txt(TX_V_PAINTED, 50, 50 + 3 * h + 3, 99, 9); percent(270, 50 + 3 * h, g[U_WIP]); P(N"WITIME", 16, 168); witime(144, 168, g[U_WIT]); if (d2 || e < 4) { P(N"WIPAR", 176, 168); witime(304, 168, g[U_WIPAR]); }
    } else if (mode == 1) {
      let L = 32 + pw(N"STFST01") / 2 + select(32, 0, g[U_WIFR] != 0); let pc = pw(N"WIPCNT"); P(N"WIOSTK", L + 64 - pw(N"WIOSTK"), 50); P(N"WIOSTI", L + 128 - pw(N"WIOSTI"), 50); P(N"WIOSTS", L + 192 - pw(N"WIOSTS"), 50); if (g[U_WIFR] != 0) { P(N"WIFRGS", L + 256 - pw(N"WIFRGS"), 50); }
      var y = 50 + phh(N"WIOSTK"); for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let b = nth(N"STPB0", 4, i); P(b, L - pw(b), y); if (i == g[G_CONSOLE]) { P(N"STFST01", L - pw(b), y); } let v = WIV + i * 8; percent(L + 64 - pc, y + 10, g[v]); percent(L + 128 - pc, y + 10, g[v + 1]); percent(L + 192 - pc, y + 10, g[v + 2]); if (g[U_WIFR] != 0) { let r = winum(L + 256, y + 10, g[v + 4]); } y += 33; }
      var x = txt(TX_V_PAINTED, 120, 190, 99, 9); x = dec(max(g[U_WIP], 0), x + 4, 190); x = chr(37, x, 190);
    } else {
      P(N"WIMSTT", 269 - pw(N"WIMSTT") / 2, 45); P(N"WIKILRS", 10, 100); P(N"WIVCTMS", 5, 50);
      for (var i = 0; i < 4; i++) { if (g[pofs(i) + P_IN] == 0) { continue; } let x = 82 + 40 * i; let y = 68 + 33 * i; let b = nth(N"STPB0", 4, i); let hw = pw(b) / 2; P(b, x - hw, 35); P(b, 42 - hw, y); if (i == g[G_CONSOLE]) { P(N"STFDEAD0", x - hw, 35); P(N"STFST01", 42 - hw, y); }
        for (var k = 0; k < 4; k++) { if (g[pofs(k) + P_IN] != 0) { let r = num(82 + 40 * k + wn, y + 10, g[WIV + i * 8 + k], 2, N"WINUM0", 5, N"WIMINUS"); } } let r = num(269 + wn, y + 10, g[WIV + i * 8 + 4], 2, N"WINUM0", 5, N"WIMINUS"); }
    }
    return;
  }
  if (!d2 && e <= 3) {
    let last = select(g[G_LASTMAP], g[G_NEXTMAP] - 1, g[G_LASTMAP] == 9); for (var m = 1; m <= last; m++) { let q = (e - 1) * 18 + (m - 1) * 2; if (fits(N"WISPLAT", SPOTS[q], SPOTS[q + 1])) { P(N"WISPLAT", SPOTS[q], SPOTS[q + 1]); } }
    let q9 = (e - 1) * 18 + 16; if (g[local() + P_DIDSEC] != 0 && fits(N"WISPLAT", SPOTS[q9], SPOTS[q9 + 1])) { P(N"WISPLAT", SPOTS[q9], SPOTS[q9 + 1]); }
    if (ph == 3 || g[U_WIPTR] != 0) { let q = (e - 1) * 18 + (g[G_NEXTMAP] - 1) * 2; if (fits(N"WIURH0", SPOTS[q], SPOTS[q + 1])) { P(N"WIURH0", SPOTS[q], SPOTS[q + 1]); } else if (fits(N"WIURH1", SPOTS[q], SPOTS[q + 1])) { P(N"WIURH1", SPOTS[q], SPOTS[q + 1]); } }
  }
  if (!(d2 && g[G_NEXTMAP] == 31)) { let m = mapname(g[G_NEXTMAP]); mid(N"WIENTER", 2); mid(m, 2 + 5 * phh(m) / 4); }
}
fn finale() {
  let e = g[G_EPISODE]; let t = g[U_FTEXT];
  if (g[U_FST] == 0) {
    var f = N"FLOOR4_8"; let m = g[G_MAP];
    if (g[G_EDITION] != 3) { switch (e) { case 1: {} case 2: { f = N"SFLR6_1"; } case 3: { f = N"MFLR8_4"; } default: { f = N"MFLR8_3"; } } }
    else { switch (m) { case 6: { f = N"SLIME16"; } case 11: { f = N"RROCK14"; } case 20: { f = N"RROCK07"; } case 30: { f = N"RROCK17"; } case 15: { f = N"RROCK13"; } default: { f = N"RROCK19"; } } }
    let l = lump(f); if (l >= 0) { item(3, 0, 0, lpos(l), 320, 200); } let r = txt(t, 10, 10, max((g[U_FCNT] - 10) / 3, 0), 11); return;
  }
  if (g[U_FST] == 2) {
    full(N"BOSSBACK"); let r = centered(TX_CAST_ZOMBIEMAN + g[U_CAN], 180, 9); let s = g[U_CAS]; let fq = SPRF + (g[SPRB + stf(s, 0) * 2] + (stf(s, 1) & 0x7fff)) * 9; let lf = g[fq + 1]; patch_at(lpos(lf & 0xffff), 160, 170, select(1, 2, (lf >> 16u) != 0)); return;
  }
  switch (e) { case 1: { full(select(N"HELP2", N"CREDIT", g[G_EDITION] == 2)); } case 2: { full(N"VICTORY2"); } case 4: { full(N"ENDPIC"); }
    case 3: { let s = clamp(320 - (g[U_FCNT] - 230) / 2, 0, 320); for (var i = 0; i < 2; i++) { let l = lump(select(N"PFUB1", N"PFUB2", i == 0)); if (l >= 0) { let p = lpos(l); item(1, i * 320 - s, 0, p, ws(p), ws(p + 2)); } } if (g[U_FCNT] >= 1130) { P(nth(N"END0", 3, clamp((g[U_FCNT] - 1180) / 5, 0, 6)), 108, 68); } }
    default: {} }
}
// ---- menus (section 4)
fn slider(x: i32, y: i32, n: i32, v: i32) { P(N"M_THERML", x, y); for (var k = 0; k < n; k++) { P(N"M_THERMM", x + 8 + 8 * k, y); } P(N"M_THERMR", x + 8 + 8 * n, y); P(N"M_THERMO", x + 8 + 8 * v, y); }
fn menu() {
  let m = g[G_MENU]; let sk = nth(N"M_SKULL1", 7, g[U_SKULL]); let i = g[U_ITEM];
  if (g[U_ASK] != 0) { let t = g[U_ASKT]; let quit = g[U_ASKW] == 3; let n = lines_of(t) + select(0, 1 + lines_of(TX_QUIT_ENDING), quit); let y = centered(t, 100 - n * 7 / 2, 7); if (quit) { let r = centered(TX_QUIT_ENDING, y + 7, 7); } return; }
  var x = 0; var y = 0; let d2 = g[G_EDITION] == 3;
  switch (m) {
    case 1: { x = 97; y = select(64, 72, d2); P(N"M_DOOM", 94, 2); P(N"M_NGAME", x, y); P(N"M_OPTION", x, y + 16); P(N"M_LOADG", x, y + 32); P(N"M_SAVEG", x, y + 48); if (!d2) { P(N"M_RDTHIS", x, y + 64); } P(N"M_QUITG", x, y + select(80, 64, d2)); if (d2 && i == 5) { y -= 16; } }
    case 2: { x = 48; y = 63; P(N"M_EPISOD", 54, 38); for (var k = 0; k < select(3, 4, g[G_EDITION] == 2); k++) { P(nth(N"M_EPI1", 5, k), x, y + 16 * k); } }
    case 3: { x = 48; y = 63; P(N"M_NEWG", 96, 14); P(N"M_SKILL", 54, 38); P(N"M_JKILL", x, y); P(N"M_ROUGH", x, y + 16); P(N"M_HURT", x, y + 32); P(N"M_ULTRA", x, y + 48); P(N"M_NMARE", x, y + 64); }
    case 4: { x = 60; y = 37; P(N"M_OPTTTL", 108, 15); P(N"M_ENDGAM", x, y); P(N"M_MESSG", x, y + 16); P(select(N"M_MSGON", N"M_MSGOFF", g[U_NOMSG] != 0), 180, 53); P(N"M_DETAIL", x, y + 32); P(select(N"M_GDHIGH", N"M_GDLOW", g[G_DETAIL] != 0), 235, 69); P(N"M_SCRNSZ", x, y + 48); slider(60, 101, 9, g[G_BLOCKS] - 3); P(N"M_MSENS", x, y + 80); slider(60, 133, 10, g[U_SENS]); P(N"M_SVOL", x, y + 112); }
    case 5: { x = 80; y = 64; P(N"M_SVOL", 60, 38); P(N"M_SFXVOL", x, y); slider(80, 80, 16, g[U_SFXV]); P(N"M_MUSVOL", x, y + 32); slider(80, 112, 16, g[U_MUSV]); }
    case 6, 7: { x = 80; y = 54; P(select(N"M_LOADG", N"M_SAVEG", m == 7), 72, 28); for (var s = 0; s < 6; s++) { let yy = y + 16 * s; P(N"M_LSLEFT", 72, yy + 7); for (var k = 0; k < 24; k++) { P(N"M_LSCNTR", 80 + 8 * k, yy + 7); } P(N"M_LSRGHT", 272, yy + 7);
        if (m == 7 && g[U_EDIT] == s + 1) { var r = desc(EDITB, 80, yy); r = chr(95, r, yy); } else if (g[SAVD + s * 25] > 0) { let r = desc(SAVD + s * 25, 80, yy); } else { let r = txt(TX_EMPTY_SLOT, 80, yy, 24, 9); } } }
    case 8: { full(select(select(N"HELP2", N"HELP1", g[G_EDITION] == 2), N"HELP", d2)); P(sk, select(select(248, 298, g[G_EDITION] == 2), 298, d2), select(select(180, 170, g[G_EDITION] == 2), 160, d2)); return; }
    default: { full(N"HELP1"); P(sk, 298, 170); return; }
  }
  P(sk, x - 32, y - 5 + 16 * i);
}
fn palette() {
  var n = 0; var blue = 0; let p = local();
  if (g[G_PHASE] == 1) { var r = g[p + P_RED]; if (g[p + P_POW + 1] != 0) { r = max(r, 12 - (g[p + P_POW + 1] >> 6u)); }
    if (r > 0) { let k = min((r + 7) >> 3u, 7) + 1; if (g[p + P_RED] >= r) { blue = k; } else { n = k; blue = k; } n = 0; } else if (g[p + P_BONUS] != 0) { n = min((g[p + P_BONUS] + 7) >> 3u, 3) + 9; } else if (g[p + P_POW + 3] > 128 || (g[p + P_POW + 3] & 8) != 0) { n = 13; } }
  let q = g[U_PLAY] + n * 768; let gm = T_GAMMA + g[U_GAMMA] * 256; let want = vec3(8, 40, 255);
  for (var i = 0; i < 256; i++) { var c = vec3(wb(q + i * 3), wb(q + i * 3 + 1), wb(q + i * 3 + 2)); if (blue > 0) { c += (want - c) * blue / 9; } pic[SPCT + i] = u32((g[gm + c.x] & 252) | ((g[gm + c.y] & 252) << 8u) | ((g[gm + c.z] & 252) << 16u)); }
}
@compute @workgroup_size(1) fn main() {
  dn = 0;
  switch (g[G_PHASE]) { case 0: { full(select(select(N"HELP2", N"CREDIT", g[U_PAGE] == 1), N"TITLEPIC", g[U_PAGE] == 0)); } case 1: { level(); } case 2: { inter(); } default: { finale(); } }
  if (g[G_PAUSED] != 0) { let v = g[G_VIEW] == 0 && g[G_PHASE] == 1; let wd = select(320, min(g[G_BLOCKS] * 32, 320), v); let top = select(0, (168 - ((168 * g[G_BLOCKS] / 10) & ~7)) / 2, v && g[G_BLOCKS] < 10 && g[G_AMAP] == 0); P(N"M_PAUSE", (320 - wd) / 2 + (wd - 68) / 2, top + 4); }
  if (g[G_MENU] != 0) { menu(); }
  look_up(); g[U_DLN] = dn; palette();
}
