// Shared by input, the screen's tic and drawing: display draws, starting sounds (chapter 11), names and texts
fn rnd2() -> i32 { let i = (g[G_RND2] + 1) & 255; g[G_RND2] = i; return g[T_RND + i]; }
fn pofs(i: i32) -> i32 { return PL + i * PLS; }
fn nth(v: vec2<i32>, at: i32, d: i32) -> vec2<i32> { if (at < 4) { return vec2(v.x + (d << (u32(at) * 8u)), v.y); } return vec2(v.x, v.y + (d << (u32(at - 4) * 8u))); }
fn local() -> i32 { return pofs(g[G_CONSOLE]); }
// volume, direction, audible
fn hear(sx: i32, sy: i32, lx: i32, ly: i32, la: i32) -> vec3<i32> {
  let v0 = g[U_SFXV] * 8; let d = adist(lx - sx, ly - sy); let far = g[G_MAP] == 8;
  if (!far && d > 1200 * U) { return vec3(0, 0, 0); }
  let a = r2a(sx - lx, sy - ly); var an = a - la; if (u32(a) <= u32(la)) { an -= 1; }
  let dir = 128 - (mul(96 * U, fsin(an)) >> 16u);
  var v = v0;
  if (d >= 200 * U) { let n = (1200 * U - min(d, 1200 * U)) >> 16u; if (far) { v = 15 + (v0 - 15) * n / 1000; } else { v = v0 * n / 1000; } }
  return vec3(v, dir, select(0, 1, v > 0));
}
fn stop_src(src: i32) { for (var c = 0; c < 8; c++) { let q = CHN + c * 12; if (g[q + 1] != 0 && g[q] == src) { g[q + 1] = 0; return; } } }
fn start_sound(src: i32, id: i32, sx: i32, sy: i32, lx: i32, ly: i32, la: i32, listener: i32) {
  if (id < 1 || id > 108 || g[G_NODRAW] != 0) { return; }
  var r = vec3(g[U_SFXV] * 8, 128, 1);
  if (src != 0 && src != listener) { r = hear(sx, sy, lx, ly, la); if (sx == lx && sy == ly) { r.y = 128; } }
  if (r.z == 0) { return; }
  if (id != sfx_itemup && id != sfx_tink) { let x = rnd2(); }
  stop_src(src);
  var c = -1; for (var i = 0; i < 8; i++) { if (g[CHN + i * 12 + 1] == 0) { c = i; break; } }
  if (c < 0) { for (var i = 0; i < 8; i++) { if (g[T_SNDPRI + g[CHN + i * 12 + 1]] >= g[T_SNDPRI + id]) { c = i; break; } } }
  if (c < 0) { return; }
  let q = CHN + c * 12; g[q] = src; g[q + 1] = id; g[q + 2] = r.x; g[q + 3] = r.y; g[q + 4] = 0; g[q + 5] = 0; g[q + 6] = 0; g[q + 7] = U;
  let l = lump(vec2(g[T_SNDNAME + id * 2], g[T_SNDNAME + id * 2 + 1])); if (l < 0) { return; }
  let p = lpos(l); let n = wi(p + 4); if (lsize(l) < 8 || (ws(p) & 0xffff) != 3 || n > lsize(l) - 8 || n <= 48) { return; }
  g[q + 5] = n - 32; g[q + 6] = p + 8 + 16; g[q + 7] = i32(f32(ws(p + 2) & 0xffff) / 11025.0 * 65536.0);
}
fn ui_sound(id: i32) { let n = min(g[UIQ], 62); g[UIQ + 1 + n] = id; g[UIQ] = n + 1; }
fn tell(t: i32) { g[local() + P_MSG] = t + 1; }
fn txlen(t: i32) -> i32 { return g[T_TEXT + t * 5 + 1]; }
fn txc(t: i32, i: i32) -> i32 { let p = g[T_TEXT + t * 5] + i; return (g[T_TEXTB + (p >> 2u)] >> (u32(p & 3) * 8u)) & 255; }
fn chw(c0: i32) -> i32 { let c = upc(c0); if (c < 33 || c > 95) { return 4; } return ws(g[FONT + c - 33]); }
// ---- automap: the window (chapter 10, section 3)
fn am_px(n: i32) -> i32 { return mul(n * U, g[U_AISC]); }        // pixels in units
fn am_size() { g[U_AW] = am_px(320); g[U_AH] = am_px(168); }
fn am_rescale(s: i32) { g[U_ASC] = s; g[U_AISC] = div(U, s); g[U_AX] += g[U_AW] / 2; g[U_AY] += g[U_AH] / 2; am_size(); g[U_AX] -= g[U_AW] / 2; g[U_AY] -= g[U_AH] / 2; }
fn am_limit() {
  let hx = g[U_AW] / 2; let hy = g[U_AH] / 2;
  if (g[U_AX] + hx > g[U_AX1]) { g[U_AX] = g[U_AX1] - hx; } else if (g[U_AX] + hx < g[U_AX0]) { g[U_AX] = g[U_AX0] - hx; }
  if (g[U_AY] + hy > g[U_AY1]) { g[U_AY] = g[U_AY1] - hy; } else if (g[U_AY] + hy < g[U_AY0]) { g[U_AY] = g[U_AY0] - hy; }
}
fn am_open() {
  let pl = local(); let mo = g[pl + P_MO];
  if (g[U_AMAPNO] != g[G_MAP] + 100 * g[G_EPISODE]) {
    g[U_AMAPNO] = g[G_MAP] + 100 * g[G_EPISODE]; for (var i = 0; i < 10; i++) { g[MARKS + i * 3] = 0; } g[U_AMARK] = 0;
    g[U_AX0] = g[G_MINX]; g[U_AX1] = g[G_MAXX]; g[U_AY0] = g[G_MINY]; g[U_AY1] = g[G_MAXY];
    g[U_AMINS] = min(div(320 * U, g[U_AX1] - g[U_AX0]), div(168 * U, g[U_AY1] - g[U_AY0])); g[U_ASC] = div(g[U_AMINS], 45875);
    if (g[U_ASC] > 344064) { g[U_ASC] = g[U_AMINS]; } g[U_AISC] = div(U, g[U_ASC]);
  }
  g[U_APANX] = 0; g[U_APANY] = 0; g[U_AZOOM] = 0; am_size(); g[U_AX] = g[mo + M_X] - g[U_AW] / 2; g[U_AY] = g[mo + M_Y] - g[U_AH] / 2; am_limit();
  g[U_AOX] = g[U_AX]; g[U_AOY] = g[U_AY]; g[U_AOW] = g[U_AW]; g[U_AFX] = IMAX; g[G_AMAP] = 1;
}
fn am_close() { g[G_AMAP] = 0; for (var i = 0; i < 16; i++) { cheat_key(i, 0); } }
// one key for one cheat; true when it is complete. The two keys that idclev and idmus take are kept.
fn cheat_key(k: i32, c: i32) -> bool {
  let q = G_CHEATCODE + k * 12; let n = g[q + 11]; let at = G_CHEATPOS + k; let p = g[at]; let extra = select(0, 2, k == 3 || k == 15);
  if (p < n) { if (g[q + p] == c) { g[at] = p + 1; } else { g[at] = 0; } }
  else { g[U_CHA] = g[U_CHB]; g[U_CHB] = c; g[at] = p + 1; }
  if (g[at] == n + extra) { g[at] = 0; return true; }
  return false;
}
