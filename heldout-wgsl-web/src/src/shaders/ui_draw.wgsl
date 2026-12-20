// ui_draw.wgsl — one thread, before the 3D view: border frame, automap (spec 10 §3.5–3.7), status bar (§1.2–1.5),
// intermission (§5.3–5.7) and finale (§6) over the background of the parallel pass. GPLv2.

// ---------------------------------------------------------------- view border frame into the pattern (09 §14.1)
fn fill_back_frame() {
  let l = gs.ui.view_x; let t = gs.ui.view_y; let r = gs.ui.view_x + gs.ui.view_w; let b = gs.ui.view_y + gs.ui.view_h;
  for (var x = l; x < r; x += 8) { draw_g(x, t - 8, G_BRDR_T, TG_BACK); }
  for (var x = l; x < r; x += 8) { draw_g(x, b, G_BRDR_B, TG_BACK); }
  for (var y = t; y < b; y += 8) { draw_g(l - 8, y, G_BRDR_L, TG_BACK); }
  for (var y = t; y < b; y += 8) { draw_g(r, y, G_BRDR_R, TG_BACK); }
  draw_g(l - 8, t - 8, G_BRDR_TL, TG_BACK); draw_g(r, t - 8, G_BRDR_TR, TG_BACK);
  draw_g(l - 8, b, G_BRDR_BL, TG_BACK); draw_g(r, b, G_BRDR_BR, TG_BACK);
}

// ---------------------------------------------------------------- automap
fn am_put(x: i32, y: i32, c: u32) { if (x >= 0 && x < 320 && y >= 0 && y < 168) { scr.pix[y * 320 + x] = c; } }
fn cxmtof(x: i32) -> i32 { return mtof(x - gs.ui.m_x); }
fn cymtof(y: i32) -> i32 { return 168 - mtof(y - gs.ui.m_y); }
fn outcode(x: i32, y: i32) -> i32 {
  var o = 0;
  if (y < 0) { o |= 8; } else if (y >= 168) { o |= 4; }
  if (x < 0) { o |= 1; } else if (x >= 320) { o |= 2; }
  return o;
}
fn am_mline(max_: i32, may: i32, mbx: i32, mby: i32, color: u32) {
  var o1 = 0; var o2 = 0;
  if (may > gs.ui.m_y2) { o1 = 8; } else if (may < gs.ui.m_y) { o1 = 4; }
  if (mby > gs.ui.m_y2) { o2 = 8; } else if (mby < gs.ui.m_y) { o2 = 4; }
  if ((o1 & o2) != 0) { return; }
  if (max_ < gs.ui.m_x) { o1 |= 1; } else if (max_ > gs.ui.m_x2) { o1 |= 2; }
  if (mbx < gs.ui.m_x) { o2 |= 1; } else if (mbx > gs.ui.m_x2) { o2 |= 2; }
  if ((o1 & o2) != 0) { return; }
  var ax = cxmtof(max_); var ay = cymtof(may); var bx = cxmtof(mbx); var by = cymtof(mby);
  o1 = outcode(ax, ay); o2 = outcode(bx, by);
  if ((o1 & o2) != 0) { return; }
  for (var g = 0; g < 8; g++) {
    if ((o1 | o2) == 0) { break; }
    var outside = o2; if (o1 != 0) { outside = o1; }
    var tx = 0; var ty = 0;
    if ((outside & 8) != 0) {
      let dy = ay - by; let dx = bx - ax; if (dy == 0) { return; }
      tx = ax + (dx * ay) / dy; ty = 0;
    } else if ((outside & 4) != 0) {
      let dy = ay - by; let dx = bx - ax; if (dy == 0) { return; }
      tx = ax + (dx * (ay - 168)) / dy; ty = 167;
    } else if ((outside & 2) != 0) {
      let dy = by - ay; let dx = bx - ax; if (dx == 0) { return; }
      ty = ay + (dy * (319 - ax)) / dx; tx = 319;
    } else {
      let dy = by - ay; let dx = bx - ax; if (dx == 0) { return; }
      ty = ay + (dy * (-ax)) / dx; tx = 0;
    }
    if (outside == o1) { ax = tx; ay = ty; o1 = outcode(ax, ay); } else { bx = tx; by = ty; o2 = outcode(bx, by); }
    if ((o1 & o2) != 0) { return; }
  }
  if ((o1 | o2) != 0) { return; }
  // pixels
  let dx = bx - ax; let ddx = 2 * iabs(dx); let sx = select(1, -1, dx < 0);
  let dy = by - ay; let ddy = 2 * iabs(dy); let sy = select(1, -1, dy < 0);
  var x = ax; var y = ay;
  if (ddx > ddy) {
    var d = ddy - ddx / 2;
    for (var k = 0; k < 400; k++) {
      am_put(x, y, color);
      if (x == bx) { return; }
      if (d >= 0) { y += sy; d -= ddx; }
      x += sx; d += ddy;
    }
  } else {
    var d = ddx - ddy / 2;
    for (var k = 0; k < 400; k++) {
      am_put(x, y, color);
      if (y == by) { return; }
      if (d >= 0) { x += sx; d -= ddy; }
      y += sy; d += ddx;
    }
  }
}
fn rot(p: vec2<i32>, a: u32) -> vec2<i32> {
  if (a == 0u) { return p; }
  let f = ang_fine(a);
  let c = finecosine(f); let s = finesine(f);
  return vec2<i32>(fixmul(p.x, c) - fixmul(p.y, s), fixmul(p.x, s) + fixmul(p.y, c));
}
// line k of a shape: 0..6 arrow, 7..22 arrow with the cheat, 23..25 object (spec 10 §3.6)
fn shape_line(k: i32) -> vec4<i32> {
  var t = array<vec4<i32>, 26>(
    vec4(-1048576, 0, 1198372, 0), vec4(1198372, 0, 599186, 299593), vec4(1198372, 0, 599186, -299593),
    vec4(-1048576, 0, -1348168, 299593), vec4(-1048576, 0, -1348168, -299593), vec4(-748983, 0, -1048576, 299593),
    vec4(-748983, 0, -1048576, -299593),
    vec4(-1048576, 0, 1198372, 0), vec4(1198372, 0, 599186, 199728), vec4(1198372, 0, 599186, -199728),
    vec4(-1048576, 0, -1348168, 199728), vec4(-1048576, 0, -1348168, -199728), vec4(-748983, 0, -1048576, 199728),
    vec4(-748983, 0, -1048576, -199728), vec4(-599186, 0, -599186, -199728), vec4(-599186, -199728, -399458, -199728),
    vec4(-399458, -199728, -399458, 299593), vec4(-199728, 0, -199728, -199728), vec4(-199728, -199728, 0, -199728),
    vec4(0, -199728, 0, 299593), vec4(199728, 299593, 199728, -171196), vec4(199728, -171196, 237177, -208645),
    vec4(237177, -208645, 319565, -171196),
    vec4(-524288, -734000, 1048576, 0), vec4(1048576, 0, -524288, 734000), vec4(-524288, 734000, -524288, -734000));
  return t[clamp(k, 0, 25)];
}
fn shape_at(k: i32, m: i32) -> vec4<i32> {
  let l = shape_line(k); let ang = gs.mobjs[m].angle;
  let a = rot(l.xy, ang); let b = rot(l.zw, ang);
  return vec4<i32>(a.x + gs.mobjs[m].x, a.y + gs.mobjs[m].y, b.x + gs.mobjs[m].x, b.y + gs.mobjs[m].y);
}
fn wall_color(i: i32, cheating: i32, pl: i32) -> i32 {
  let l = gs.lines[i];
  if (cheating != 0 || (l.flags & ML_MAPPED) != 0) {
    if ((l.flags & ML_DONTDRAW) != 0 && cheating == 0) { return -1; }
    if (l.back < 0) { return 176; }
    if (l.special == 39) { return 184; }
    if ((l.flags & ML_SECRET) != 0) { return 176; }
    if (gs.sectors[l.back].floorh != gs.sectors[l.front].floorh) { return 64; }
    if (gs.sectors[l.back].ceilh != gs.sectors[l.front].ceilh) { return 231; }
    if (cheating != 0) { return 96; }
    return -1;
  }
  if (gs.players[pl].powers[PW_ALLMAP] != 0 && (l.flags & ML_DONTDRAW) == 0) { return 99; }
  return -1;
}
// all lines of the automap in drawing order, through one line routine
fn am_drawer() {
  let blk = 128 << 16u;
  var gx = gs.ui.m_x; let r = (gx - lvl.bmaporgx) % blk; if (r != 0) { gx += blk - r; }
  var gy = gs.ui.m_y; let ry = (gy - lvl.bmaporgy) % blk; if (ry != 0) { gy += blk - ry; }
  let cheating = gs.ui.am_cheating; let pl = gs.ui.am_plr;
  var ph = select(2, 0, gs.ui.am_grid != 0);
  var idx = 0; var sub = 0; var sec = 0; var th = -1;
  for (var it = 0; it < 400000; it++) {
    var ln = vec4<i32>(0); var color = -1;
    if (ph == 0) {          // grid, vertical
      if (gx >= gs.ui.m_x + gs.ui.m_w) { ph = 1; continue; }
      ln = vec4<i32>(gx, gs.ui.m_y, gx, gs.ui.m_y + gs.ui.m_h); color = 104; gx += blk;
    } else if (ph == 1) {   // grid, horizontal
      if (gy >= gs.ui.m_y + gs.ui.m_h) { ph = 2; continue; }
      ln = vec4<i32>(gs.ui.m_x, gy, gs.ui.m_x + gs.ui.m_w, gy); color = 104; gy += blk;
    } else if (ph == 2) {   // walls
      if (idx >= min(lvl.numlines, MAXLINES)) { ph = 3; idx = 0; sub = 0; continue; }
      color = wall_color(idx, cheating, pl);
      ln = vec4<i32>(gs.lines[idx].v1x, gs.lines[idx].v1y, gs.lines[idx].v2x, gs.lines[idx].v2y); idx++;
    } else if (ph == 3) {   // players: idx = player, sub = line of the shape
      if (idx >= 4) { ph = select(5, 4, cheating == 2); continue; }
      var show = true; var c = 209; var first = 0; var n = 7;
      if (gs.g.netgame == 0) {
        show = idx == pl; if (cheating != 0) { first = 7; n = 16; }
      } else {
        if (gs.g.deathmatch != 0 && gs.g.singledemo == 0 && idx != pl) { show = false; }
        if (gs.g.playeringame[idx] == 0) { show = false; }
        var cols = array<i32, 4>(112, 96, 64, 176); c = cols[idx];
        if (gs.players[idx].powers[PW_INVISIBILITY] != 0) { c = 246; }
      }
      let mo = gs.players[idx].mo;
      if (!show || mo < 0 || sub >= n) { idx++; sub = 0; continue; }
      ln = shape_at(first + sub, mo); color = c; sub++;
    } else if (ph == 4) {   // things, by sector lists
      if (th < 0) {
        if (sec >= min(lvl.numsectors, MAXSECTORS)) { ph = 5; continue; }
        th = gs.sectors[sec].thinglist; sec++; sub = 0; continue;
      }
      ln = shape_at(23 + sub, th); color = 112; sub++;
      if (sub == 3) { sub = 0; th = gs.mobjs[th].snext; }
    } else { break; }
    if (color >= 0) { am_mline(ln.x, ln.y, ln.z, ln.w, u32(color)); }
  }
  // 6. crosshair, 7. marks
  scr.pix[84 * 320 + 160] = 96u;
  for (var i = 0; i < 10; i++) {
    if (gs.ui.marks_x[i] == -1) { continue; }
    let fx = cxmtof(gs.ui.marks_x[i]); let fy = cymtof(gs.ui.marks_y[i]);
    if (fx >= 0 && fx <= 315 && fy >= 0 && fy <= 162) { draw_g(fx, fy, G_AMMNUM0 + i, TG_PIX); }
  }
}

// ---------------------------------------------------------------- status bar
fn st_num(x: i32, y: i32, v: i32, width: i32, base: i32) {
  let w = gw(base); let h = gh(base);
  var num = v; let neg = num < 0;
  if (neg) {
    if (width == 2 && num < -9) { num = -9; } else if (width == 3 && num < -99) { num = -99; }
    num = -num;
  }
  copy_bg(x - width * w, y, width * w, h);
  if (num == 1994) { return; }
  var cx = x;
  if (num == 0) { draw_g(cx - w, y, base, TG_PIX); }
  var nd = width;
  for (var k = 0; k < 8; k++) {
    if (num == 0 || nd == 0) { break; }
    nd -= 1; cx -= w; draw_g(cx, y, base + num % 10, TG_PIX); num /= 10;
  }
  if (neg) { draw_g_opt(cx - 8, y, G_STTMINUS, TG_PIX); }
}
// multiple-graphic widget: field of the old graphic restored from the empty bar, then the new one
fn st_multicon(x: i32, y: i32, g_new: i32, g_old: i32, changed: bool, refresh: bool) -> bool {
  if (!(changed || refresh)) { return false; }
  if (g_old >= 0) {
    let l = g_lump(g_old);
    if (l >= 0) { copy_bg(x - patch_lo(l), y - patch_to(l), patch_w(l), patch_h(l)); }
  }
  draw_g(x, y, g_new, TG_PIX);
  return true;
}
fn arms_g(i: i32, owned: i32) -> i32 { return select(G_STGNUM0, G_STYSNUM0, owned != 0) + i + 2; }
fn st_draw_widgets(refresh: bool) {
  let p = local_player();
  let on = gs.ui.st_statusbaron != 0;
  let armson = on && gs.g.deathmatch == 0; let fragson = on && gs.g.deathmatch != 0;
  if (!on) { return; }
  let pl = gs.players[p];
  let am = wi_ammo(pl.readyweapon);
  var ready = 1994; if (am != AM_NOAMMO) { ready = pl.ammo[clamp(am, 0, 3)]; }
  st_num(44, 171, ready, 3, G_STTNUM0);
  var ay = array<i32, 4>(173, 179, 191, 185);
  for (var i = 0; i < 4; i++) { st_num(288, ay[i], pl.ammo[i], 3, G_STYSNUM0); st_num(314, ay[i], pl.maxammo[i], 3, G_STYSNUM0); }
  if (refresh) { draw_g(90, 171, G_STTPRCNT, TG_PIX); }
  st_num(90, 171, pl.health, 3, G_STTNUM0);
  if (refresh) { draw_g(221, 171, G_STTPRCNT, TG_PIX); }
  st_num(221, 171, pl.armorpoints, 3, G_STTNUM0);
  // arms panel
  if (armson) {
    if (gs.ui.st_old_armsbg != 1 || refresh) { draw_g(104, 168, G_STARMS, TG_PIX); gs.ui.st_old_armsbg = 1; }
    for (var i = 0; i < 6; i++) {
      let v = select(0, 1, pl.weaponowned[i + 1] != 0);
      let old = gs.ui.st_old_arms[i];
      var og = -1; if (old >= 0) { og = arms_g(i, old); }
      if (st_multicon(111 + (i % 3) * 12, 172 + (i / 3) * 10, arms_g(i, v), og, old != v, refresh)) { gs.ui.st_old_arms[i] = v; }
    }
  }
  // face
  let fi = gs.ui.st_faceindex;
  if (fi != -1) {
    var og = -1; if (gs.ui.st_old_face >= 0) { og = G_STFST00 + gs.ui.st_old_face; }
    if (st_multicon(143, 168, G_STFST00 + fi, og, gs.ui.st_old_face != fi, refresh)) { gs.ui.st_old_face = fi; }
  }
  // keys
  for (var i = 0; i < 3; i++) {
    let k = gs.ui.st_keyboxes[i];
    if (k == -1) { continue; }
    var og = -1; if (gs.ui.st_old_keys[i] >= 0) { og = G_STKEYS0 + gs.ui.st_old_keys[i]; }
    if (st_multicon(239, 171 + 10 * i, G_STKEYS0 + k, og, gs.ui.st_old_keys[i] != k, refresh)) { gs.ui.st_old_keys[i] = k; }
  }
  if (fragson) { st_num(138, 171, gs.ui.st_fragscount, 2, G_STTNUM0); }
}
fn st_palette() {
  let pl = gs.players[local_player()];
  var cnt = pl.damagecount;
  if (pl.powers[PW_STRENGTH] != 0) { let bzc = 12 - (pl.powers[PW_STRENGTH] >> 6u); if (bzc > cnt) { cnt = bzc; } }
  var pal = 0;
  if (cnt != 0) { pal = (cnt + 7) >> 3u; if (pal >= 8) { pal = 7; } pal += 1; }
  else if (pl.bonuscount != 0) { pal = (pl.bonuscount + 7) >> 3u; if (pal >= 4) { pal = 3; } pal += 9; }
  else if (pl.powers[PW_IRONFEET] > 4 * 32 || (pl.powers[PW_IRONFEET] & 8) != 0) { pal = 13; }
  if (pal != gs.ui.st_palette) { gs.ui.st_palette = pal; scr.palette = pal; }
}
fn st_drawer() {
  let fs = gs.ui.view_h == 200;
  gs.ui.st_statusbaron = select(0, 1, !fs || gs.ui.automapactive != 0);
  if (gs.ui.redrawsbar != 0) { gs.ui.st_firsttime = 1; }
  st_palette();
  if (gs.ui.st_firsttime != 0) {
    gs.ui.st_firsttime = 0;
    if (gs.ui.st_statusbaron != 0) {
      if (g_lump(G_STBAR) >= 0) { draw_g(0, 168, G_STBAR, TG_BG); }
      else { draw_g(0, 168, G_STMBARL, TG_BG); draw_g(104, 168, G_STMBARR, TG_BG); }
      if (gs.g.netgame != 0) { draw_g(143, 168, G_STFB0, TG_BG); }
      copy_bg(0, 168, 320, 32);
    }
    st_draw_widgets(true);
  } else {
    st_draw_widgets(false);
  }
}

// ---------------------------------------------------------------- intermission
fn wi_lname(m: i32) -> i32 {
  if (commercial()) { return G_CWILV00 + clamp(m, 0, 32); }
  return G_WILV00 + clamp(gs.ui.wi_epsd, 0, 2) * 9 + clamp(m, 0, 8);
}
fn wi_num(x0: i32, y: i32, n0: i32, digits0: i32) -> i32 {
  let fw = gw(G_WINUM0);
  var n = n0; var digits = digits0; var x = x0;
  if (digits < 0) {
    if (n == 0) { digits = 1; } else { digits = 0; var t = n; for (var k = 0; k < 12; k++) { if (t == 0) { break; } t /= 10; digits++; } }
  }
  let neg = n < 0; if (neg) { n = -n; }
  if (n == 1994) { return 0; }
  for (var k = 0; k < 12; k++) { if (digits == 0) { break; } digits--; x -= fw; draw_g(x, y, G_WINUM0 + n % 10, TG_PIX); n /= 10; }
  if (neg) { x -= 8; draw_g_opt(x, y, G_WIMINUS, TG_PIX); }
  return x;
}
fn wi_percent(x: i32, y: i32, p: i32) { if (p < 0) { return; } draw_g(x, y, G_WIPCNT, TG_PIX); wi_num(x, y, p, -1); }
fn wi_time(x0: i32, y: i32, t: i32) {
  if (t < 0) { return; }
  var x = x0;
  if (t <= 61 * 59) {
    var div = 1;
    for (var k = 0; k < 4; k++) {
      let n = (t / div) % 60;
      x = wi_num(x, y, n, 2) - gw(G_WICOLON);
      div *= 60;
      if (div == 60 || t / div != 0) { draw_g(x, y, G_WICOLON, TG_PIX); }
      if (t / div == 0) { break; }
    }
  } else { draw_g(x - gw(G_WISUCKS), y, G_WISUCKS, TG_PIX); }
}
fn wi_draw_lf() {
  var y = 2;
  let last = gs.g.wm_last;
  if (!commercial() || last < 32) {
    let g = wi_lname(last);
    draw_g((320 - gw(g)) / 2, y, g, TG_PIX);
    y += (5 * gh(g)) / 4;
    draw_g((320 - gw(G_WIF)) / 2, y, G_WIF, TG_PIX);
  } else if (last == 32) {
    draw_g((320 - gw(G_WIF)) / 2, y, G_WIF, TG_PIX);
  } else { fatal(302, last, 0); }
}
fn wi_draw_el() {
  let g = wi_lname(gs.g.wm_next);
  draw_g((320 - gw(G_WIENTER)) / 2, 2, G_WIENTER, TG_PIX);
  draw_g((320 - gw(g)) / 2, 2 + (5 * gh(g)) / 4, g, TG_PIX);
}
fn lnode(e: i32, n: i32) -> vec2<i32> {
  var t = array<vec2<i32>, 27>(
    vec2(185, 164), vec2(148, 143), vec2(69, 122), vec2(209, 102), vec2(116, 89), vec2(166, 55), vec2(71, 56), vec2(135, 29), vec2(71, 24),
    vec2(254, 25), vec2(97, 50), vec2(188, 64), vec2(128, 78), vec2(214, 92), vec2(133, 130), vec2(208, 136), vec2(148, 140), vec2(235, 158),
    vec2(156, 168), vec2(48, 154), vec2(174, 95), vec2(265, 75), vec2(130, 48), vec2(279, 23), vec2(198, 48), vec2(140, 25), vec2(281, 136));
  return t[clamp(e, 0, 2) * 9 + clamp(n, 0, 8)];
}
fn fits(g: i32, p: vec2<i32>) -> bool {
  let l = g_lump(g); if (l < 0) { return false; }
  let left = p.x - patch_lo(l); let top = p.y - patch_to(l);
  return left >= 0 && left + patch_w(l) < 320 && top >= 0 && top + patch_h(l) < 200;
}
fn wi_draw_on_lnode(n: i32, splat: bool) {
  let p = lnode(gs.ui.wi_epsd, n);
  if (splat) { if (fits(G_WISPLAT, p)) { draw_g(p.x, p.y, G_WISPLAT, TG_PIX); } return; }
  if (fits(G_WIURH0, p)) { draw_g(p.x, p.y, G_WIURH0, TG_PIX); } else if (fits(G_WIURH1, p)) { draw_g(p.x, p.y, G_WIURH1, TG_PIX); }
}
fn anim_pos(e: i32, j: i32) -> vec2<i32> {
  if (e == 0) {
    var t = array<vec2<i32>, 10>(vec2(224, 104), vec2(184, 160), vec2(112, 136), vec2(72, 112), vec2(88, 96), vec2(64, 48), vec2(192, 40), vec2(136, 16), vec2(80, 16), vec2(64, 24));
    return t[clamp(j, 0, 9)];
  }
  if (e == 1) { if (j == 7) { return vec2(192, 144); } return vec2(128, 136); }
  var t = array<vec2<i32>, 6>(vec2(104, 168), vec2(40, 136), vec2(160, 96), vec2(104, 80), vec2(120, 32), vec2(40, 0));
  return t[clamp(j, 0, 5)];
}
fn anim_g(e: i32, j: i32, c: i32) -> i32 {
  if (e == 0) { return G_WIA00000 + j * 3 + c; }
  if (e == 1) { if (j == 7) { return G_WIA10700 + c; } if (j == 8) { return G_WIA10400; } return G_WIA10000 + j; }
  return G_WIA20000 + j * 3 + c;
}
fn wi_draw_anims() {
  if (commercial() || gs.ui.wi_epsd > 2) { return; }
  let e = gs.ui.wi_epsd;
  let n = select(select(6, 9, e == 1), 10, e == 0);
  for (var j = 0; j < n; j++) {
    let c = gs.ui.anim_ctr[j];
    if (c >= 0) { let p = anim_pos(e, j); draw_g(p.x, p.y, anim_g(e, j, c), TG_PIX); }
  }
}
fn wi_draw_show_next_loc() {
  wi_draw_anims();
  if (!commercial()) {
    if (gs.ui.wi_epsd > 2) { wi_draw_el(); return; }
    var last = gs.g.wm_last; if (last == 8) { last = gs.g.wm_next - 1; }
    for (var i = 0; i <= min(last, 8); i++) { wi_draw_on_lnode(i, true); }
    if (gs.g.wm_didsecret != 0) { wi_draw_on_lnode(8, true); }
    if (gs.ui.snl_pointeron != 0) { wi_draw_on_lnode(gs.g.wm_next, false); }
  }
  if (!commercial() || gs.g.wm_next != 30) { wi_draw_el(); }
}
fn wi_draw_stats() {
  let me = gs.ui.wi_me;
  let lh = (3 * gh(G_WINUM0)) / 2;
  wi_draw_anims(); wi_draw_lf();
  draw_g(50, 50, G_WIOSTK, TG_PIX); wi_percent(270, 50, gs.ui.cnt_kills[0]);
  draw_g(50, 50 + lh, G_WIOSTI, TG_PIX); wi_percent(270, 50 + lh, gs.ui.cnt_items[0]);
  draw_g(50, 50 + 2 * lh, G_WISCRT2, TG_PIX); wi_percent(270, 50 + 2 * lh, gs.ui.cnt_secret[0]);
  draw_g(16, 168, G_WITIME, TG_PIX); wi_time(144, 168, gs.ui.cnt_time);
  if (gs.ui.wi_epsd < 3) { draw_g(176, 168, G_WIPAR, TG_PIX); wi_time(304, 168, gs.ui.cnt_par); }
  _ = me;
}
fn wi_draw_netgame_stats() {
  let pw = gw(G_WIPCNT);
  let L = 32 + gw(G_STFST00 + 1) / 2 + select(32, 0, gs.ui.wi_dofrags != 0);
  wi_draw_anims(); wi_draw_lf();
  draw_g(L + 64 - gw(G_WIOSTK), 50, G_WIOSTK, TG_PIX);
  var items = G_WIOSTI; if (g_lump(G_WIOBJ) >= 0) { items = G_WIOBJ; }
  draw_g(L + 128 - gw(items), 50, items, TG_PIX);
  draw_g(L + 192 - gw(G_WIOSTS), 50, G_WIOSTS, TG_PIX);
  if (gs.ui.wi_dofrags != 0) { draw_g(L + 256 - gw(G_WIFRGS), 50, G_WIFRGS, TG_PIX); }
  var y = 50 + gh(G_WIOSTK);
  for (var i = 0; i < 4; i++) {
    if (gs.g.playeringame[i] == 0) { continue; }
    let pg = G_STPB0 + i;
    draw_g(L - gw(pg), y, pg, TG_PIX);
    if (i == gs.ui.wi_me) { draw_g(L - gw(pg), y, G_STFST00 + 1, TG_PIX); }
    wi_percent(L + 64 - pw, y + 10, gs.ui.cnt_kills[i]);
    wi_percent(L + 128 - pw, y + 10, gs.ui.cnt_items[i]);
    wi_percent(L + 192 - pw, y + 10, gs.ui.cnt_secret[i]);
    if (gs.ui.wi_dofrags != 0) { wi_num(L + 256, y + 10, gs.ui.cnt_frags[i], -1); }
    y += 33;
  }
}
fn wi_draw_dm_stats() {
  wi_draw_anims(); wi_draw_lf();
  draw_g(269 - gw(G_WIMSTT) / 2, 45, G_WIMSTT, TG_PIX);
  draw_g(10, 100, G_WIKILRS, TG_PIX);
  draw_g(5, 50, G_WIVCTMS, TG_PIX);
  for (var i = 0; i < 4; i++) {
    let x = 82 + 40 * i; let y = 68 + 33 * i;
    if (gs.g.playeringame[i] != 0) {
      let pg = G_STPB0 + i;
      draw_g(x - gw(pg) / 2, 35, pg, TG_PIX);
      draw_g(42 - gw(pg) / 2, y, pg, TG_PIX);
      if (i == gs.ui.wi_me) { draw_g(x - gw(pg) / 2, 35, G_STFDEAD0, TG_PIX); draw_g(42 - gw(pg) / 2, y, G_STFST00 + 1, TG_PIX); }
    }
  }
  let w = gw(G_WINUM0);
  for (var i = 0; i < 4; i++) {
    let y = 78 + 33 * i;
    if (gs.g.playeringame[i] == 0) { continue; }
    for (var j = 0; j < 4; j++) {
      if (gs.g.playeringame[j] != 0) { wi_num(82 + 40 * j + w, y, gs.ui.dm_frags[i * 4 + j], 2); }
    }
    wi_num(269 + w, y, gs.ui.dm_totals[i], 2);
  }
}
fn wi_drawer() {
  switch (gs.ui.wi_state) {
    case 0: { if (gs.g.deathmatch != 0) { wi_draw_dm_stats(); } else if (gs.g.netgame != 0) { wi_draw_netgame_stats(); } else { wi_draw_stats(); } }
    case 1: { wi_draw_show_next_loc(); }
    default: { gs.ui.snl_pointeron = 1; wi_draw_show_next_loc(); }
  }
}

// ---------------------------------------------------------------- finale
fn f_text_write() {
  var count = (gs.ui.f_count - 10) / 3; if (count < 0) { count = 0; }
  let t = gs.ui.f_text;
  let n = text_len(t);
  var cx = 10; var cy = 10;
  for (var i = 0; i < min(count, n); i++) {
    let c = toupper(text_char(t, i));
    if (c == 10) { cx = 10; cy += 11; continue; }
    if (c < 33 || c > 95) { cx += 4; continue; }
    let w = gw(font_g(c));
    if (cx + w > 320) { break; }
    draw_g(cx, cy, font_g(c), TG_PIX);
    cx += w;
  }
}
fn f_cast_drawer() {
  // name
  let t = TXT_CAST_ZOMBIEMAN + gs.ui.cast_num;
  let w = string_width(t, 0, text_len(t));
  var cx = 160 - w / 2;
  for (var i = 0; i < min(text_len(t), 64); i++) {
    let c = toupper(text_char(t, i));
    if (c < 33 || c > 95) { cx += 4; continue; }
    draw_g(cx, 180, font_g(c), TG_PIX); cx += gw(font_g(c));
  }
  // sprite picture, view for angle 0
  let st = gs.ui.cast_state;
  let spr = st_sprite(st); let fr = st_frame(st) & 0x7fff;
  let sh = hdr(H_SPRITES);
  if (fr >= tab[sh + 2 * spr]) { fatal(303, spr, fr); return; }
  let fb = tab[sh + 2 * spr + 1] + fr * 17;
  let lump = tab[fb + 1]; let flip = tab[fb + 9] != 0;
  draw_lump(160, 170, hdr(H_FIRSTSPRITELUMP) + lump, TG_PIX, flip, -1 - lump);
}
fn f_drawer() {
  if (gs.ui.f_stage == 2) { f_cast_drawer(); return; }
  if (gs.ui.f_stage == 0) { f_text_write(); return; }
  if (gs.g.gameepisode == 3 && gs.ui.f_count >= 1130) {
    if (gs.ui.f_count < 1180) { draw_g((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, G_END0, TG_PIX); gs.ui.f_laststage = 0; return; }
    var stage = (gs.ui.f_count - 1180) / 5; if (stage > 6) { stage = 6; }
    if (stage > gs.ui.f_laststage) { s_start(-1, SFX_PISTOL); snd_flush(); gs.ui.f_laststage = stage; }
    draw_g((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, G_END0 + stage, TG_PIX);
  }
}

@compute @workgroup_size(1) fn main() {
  if (gs.g.error != 0 || gs.ui.wipe != 0 || gs.ui.started == 0) { return; }
  if (gs.ui.j_backfill != 0) { fill_back_frame(); }
  switch (gs.g.gamestate) {
    case 0: {
      if (gs.g.gametic != 0) {
        if (gs.ui.automapactive != 0) { am_drawer(); }
        st_drawer();
        gs.ui.fullscreen = select(0, 1, gs.ui.view_h == 200);
      }
    }
    case 1: { wi_drawer(); }
    case 2: { f_drawer(); }
    default: {}
  }
  ui_flush();
}
